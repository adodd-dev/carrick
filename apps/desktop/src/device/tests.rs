use super::*;

#[test]
fn setup_and_rename_keep_the_original_key() {
    let dir = tempfile::tempdir().unwrap();
    let store = test_store(dir.path());
    let first = store.open().unwrap();
    let fingerprint = first.fingerprint();
    assert_eq!(fingerprint.split(' ').count(), 6);
    assert!(first.name.is_none());
    let restarted = store.open().unwrap();
    assert_eq!(restarted.fingerprint(), fingerprint);
    let saved = restarted.save("  Study PC  ").unwrap();
    assert_eq!(saved.name.as_deref(), Some("Study PC"));
    let other_window = store.open().unwrap();
    saved.save("Büro").unwrap();
    assert!(matches!(other_window.save("Old"), Err(Error::Changed)));
    let loaded = store.open().unwrap();
    assert_eq!(loaded.name.as_deref(), Some("Büro"));
    assert_eq!(loaded.fingerprint(), fingerprint);
    let second = tempfile::tempdir().unwrap();
    assert_ne!(
        test_store(second.path()).open().unwrap().fingerprint(),
        fingerprint
    );
}

#[test]
fn invalid_names_never_replace_a_saved_name() {
    let dir = tempfile::tempdir().unwrap();
    let store = test_store(dir.path());
    let device = store.open().unwrap().save(&"é".repeat(32)).unwrap();
    for name in [" ", "a\nb", "a\u{202e}b", &"a".repeat(33)] {
        assert!(matches!(device.save(name), Err(Error::Name)));
    }
    assert_eq!(store.open().unwrap().name, device.name);
}

#[test]
fn existing_profile_never_regenerates_a_missing_or_different_key() {
    let dir = tempfile::tempdir().unwrap();
    let store = test_store(dir.path());
    let saved = store.open().unwrap().save("Laptop").unwrap();
    store.entry.delete_credential().unwrap();
    assert!(matches!(store.open(), Err(Error::Key)));
    assert!(matches!(saved.save("Replacement"), Err(Error::Key)));
    assert!(matches!(
        store.entry.get_secret(),
        Err(keyring_core::Error::NoEntry)
    ));
    for secret in [vec![1, 2], vec![1; 32]] {
        store.entry.set_secret(&secret).unwrap();
        assert!(matches!(store.open(), Err(Error::Key)));
        assert_eq!(store.entry.get_secret().unwrap(), secret);
    }
}

#[test]
fn a_busy_or_locked_store_does_not_start_setup() {
    let dir = tempfile::tempdir().unwrap();
    let store = test_store(dir.path());
    let guard = store.lock().unwrap();
    assert!(matches!(store.open(), Err(Error::Busy)));
    drop(guard);
    let credential: &keyring_core::mock::Cred = store.entry.as_any().downcast_ref().unwrap();
    credential.set_error(keyring_core::Error::Invalid(
        "store".into(),
        "locked".into(),
    ));
    assert!(matches!(store.open(), Err(Error::Locked)));
    assert!(!dir.path().join("device").exists());
}

#[test]
fn recover_an_interrupted_first_launch_and_refuse_a_broken_profile() {
    let dir = tempfile::tempdir().unwrap();
    let store = test_store(dir.path());
    let first = store.open().unwrap();
    let profile = dir.path().join("device");
    std::fs::remove_file(&profile).unwrap();
    assert_eq!(store.open().unwrap().fingerprint(), first.fingerprint());
    std::fs::write(&profile, "truncated").unwrap();
    assert!(matches!(store.open(), Err(Error::Profile)));
    assert_eq!(std::fs::read_to_string(&profile).unwrap(), "truncated");
}
