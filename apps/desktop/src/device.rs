//! Local identity. Private key bytes stay out of the profile and the window.
use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::PathBuf,
    sync::Arc,
};

use ed25519_dalek::SigningKey;
use icu_properties::{
    CodePointSetData,
    props::{BidiControl, DefaultIgnorableCodePoint},
};
use keyring_core::{CredentialStore, Entry};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error {
    Busy,
    Locked,
    Key,
    Profile,
    Disk,
    Random,
    Changed,
    Name,
}

const PROFILE_VERSION: &[u8] = b"Skiet 1\n";

type Profile = ([u8; 32], Option<String>);

struct Store {
    dir: PathBuf,
    entry: Entry,
}

#[derive(Clone)]
pub struct Device {
    store: Arc<Store>,
    public: [u8; 32],
    pub name: Option<String>,
}

pub fn data_folder() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| dir.join("Skiet"))
}

pub fn load() -> Result<Device, Error> {
    let dir = data_folder().ok_or(Error::Disk)?;
    let entry = system_entry("Skiet").map_err(|_| Error::Locked)?;
    Arc::new(Store { dir, entry }).open()
}

fn system_entry(service: &str) -> keyring_core::Result<Entry> {
    #[cfg(windows)]
    let store: Arc<CredentialStore> = windows_native_keyring_store::Store::new()?;
    #[cfg(target_os = "macos")]
    let store: Arc<CredentialStore> = apple_native_keyring_store::keychain::Store::new()?;
    #[cfg(target_os = "linux")]
    let store: Arc<CredentialStore> = zbus_secret_service_keyring_store::Store::new()?;

    let options = if cfg!(windows) {
        std::collections::HashMap::from([("persistence", "Local")])
    } else {
        Default::default()
    };
    Entry::new_in_store_with_modifiers(&store, service, "device-identity", &options)
}

#[cfg(test)]
fn test_store(path: &std::path::Path) -> Arc<Store> {
    let store: Arc<CredentialStore> = keyring_core::mock::Store::new().unwrap();
    Arc::new(Store {
        dir: path.to_owned(),
        entry: Entry::new_in_store(&store, "test", "device").unwrap(),
    })
}

fn validate(name: &str) -> Result<&str, Error> {
    let name = name.trim();
    let invisible = CodePointSetData::new::<DefaultIgnorableCodePoint>();
    let direction = CodePointSetData::new::<BidiControl>();
    // Some writing systems need joiners between letters. Keep those while
    // rejecting names made entirely of spaces and invisible characters.
    if name.chars().count() > 32
        || !name
            .chars()
            .any(|c| !c.is_whitespace() && !invisible.contains(c))
        || name.chars().any(|c| {
            c.is_control()
                || direction.contains(c)
                || matches!(c, '\u{200b}' | '\u{feff}' | '\u{2028}' | '\u{2029}')
        })
    {
        return Err(Error::Name);
    }
    Ok(name)
}

impl Device {
    pub fn display_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| {
            gethostname::gethostname()
                .to_string_lossy()
                .chars()
                .take(32)
                .collect()
        })
    }

    pub fn fingerprint(&self) -> String {
        Sha256::digest(self.public)[..12]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| format!("{:02X}{:02X}", pair[0], pair[1]))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn save(&self, name: &str) -> Result<Self, Error> {
        let name = validate(name)?;
        let _guard = self.store.lock()?;
        let (public, saved) = self.store.profile()?.ok_or(Error::Changed)?;
        if public != self.public || saved != self.name {
            return Err(Error::Changed);
        }
        if self.store.read_key()? != Some(self.public) {
            return Err(Error::Key);
        }
        self.store.write_profile(&public, name)?;
        Ok(Self {
            name: Some(name.to_owned()),
            ..self.clone()
        })
    }
}

impl Store {
    fn lock(&self) -> Result<File, Error> {
        fs::create_dir_all(&self.dir).map_err(|_| Error::Disk)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .read(true)
            .open(self.dir.join("device.lock"))
            .map_err(|_| Error::Disk)?;
        file.try_lock().map_err(|err| match err {
            fs::TryLockError::WouldBlock => Error::Busy,
            fs::TryLockError::Error(_) => Error::Disk,
        })?;
        Ok(file)
    }

    fn open(self: &Arc<Self>) -> Result<Device, Error> {
        let _guard = self.lock()?;
        let profile = self.profile()?;
        let key = self.read_key()?;
        let (public, name) = match profile {
            Some((public, name)) if key == Some(public) => (public, name),
            Some(_) => return Err(Error::Key),
            None => {
                // A previous launch may have stopped after storing the key.
                let public = match key {
                    Some(public) => public,
                    None => self.create_key()?,
                };
                self.write_profile(&public, "")?;
                (public, None)
            }
        };
        Ok(Device {
            store: self.clone(),
            public,
            name,
        })
    }

    fn read_key(&self) -> Result<Option<[u8; 32]>, Error> {
        let bytes = match self.entry.get_secret() {
            Ok(bytes) => Zeroizing::new(bytes),
            Err(keyring_core::Error::NoEntry) => return Ok(None),
            Err(_) => return Err(Error::Locked),
        };
        let seed = bytes.as_slice().try_into().map_err(|_| Error::Key)?;
        Ok(Some(
            SigningKey::from_bytes(seed).verifying_key().to_bytes(),
        ))
    }

    fn create_key(&self) -> Result<[u8; 32], Error> {
        let mut seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *seed).map_err(|_| Error::Random)?;
        let public = SigningKey::from_bytes(&seed).verifying_key().to_bytes();
        self.entry.set_secret(&*seed).map_err(|_| Error::Locked)?;
        if self.read_key()? != Some(public) {
            return Err(Error::Key);
        }
        Ok(public)
    }

    // The version precedes the 32-byte public key and the UTF-8 name,
    // empty until setup finishes. The fingerprint is only a display label.
    fn profile(&self) -> Result<Option<Profile>, Error> {
        let file = match File::open(self.dir.join("device")) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(Error::Disk),
        };
        let mut bytes = Vec::new();
        file.take(PROFILE_VERSION.len() as u64 + 32 + 32 * 4 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Disk)?;
        let bytes = bytes.strip_prefix(PROFILE_VERSION).ok_or(Error::Profile)?;
        let (public, rest) = bytes.split_first_chunk::<32>().ok_or(Error::Profile)?;
        let name = std::str::from_utf8(rest).map_err(|_| Error::Profile)?;
        if !name.is_empty() && validate(name) != Ok(name) {
            return Err(Error::Profile);
        }
        Ok(Some((*public, (!name.is_empty()).then(|| name.to_owned()))))
    }

    fn write_profile(&self, public: &[u8; 32], name: &str) -> Result<(), Error> {
        let mut file = tempfile::NamedTempFile::new_in(&self.dir).map_err(|_| Error::Disk)?;
        file.write_all(PROFILE_VERSION).map_err(|_| Error::Disk)?;
        file.write_all(public).map_err(|_| Error::Disk)?;
        file.write_all(name.as_bytes()).map_err(|_| Error::Disk)?;
        file.as_file().sync_all().map_err(|_| Error::Disk)?;
        file.persist(self.dir.join("device"))
            .map_err(|_| Error::Disk)?;
        Ok(())
    }
}

#[cfg(test)]
pub fn test_device(path: &std::path::Path) -> Device {
    test_store(path).open().unwrap()
}

#[cfg(test)]
impl Device {
    pub fn reopen(&self) -> Self {
        self.store.open().unwrap()
    }
}
