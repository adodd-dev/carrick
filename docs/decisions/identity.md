# Keep a stable identity on this computer

Skiet creates an Ed25519 key pair for the current operating system user
on first launch. Renaming the computer in Skiet only changes its display
name. The six groups shown as a fingerprint are the first 12 bytes of
the SHA-256 digest of the public key. They help people recognise a device.
Matching a fingerprint alone does not establish trust.

Using the computer name as an identifier would break pairing on a rename
and confuse two computers with the same name. A private key file would
also travel with ordinary profile copies. Use the system credential store
so copying the profile alone cannot copy the device identity.

Keep the private seed in Windows Credential Manager with local persistence,
the macOS login keychain or the Linux desktop's Secret Service. There is
no plaintext fallback. Other software running as the same user may be
able to read those credentials. This design assumes the account is secure.

Store a format version, full public key and chosen name in the user's local Skiet data
directory. Lock the directory's identity record during setup and renaming.
Write the credential first and read it back before saving the profile.
If setup stops between writes, reuse the existing key. If the profile
exists but its key is missing or different, stop and explain the problem.
Replacing it automatically could make a familiar name refer to a new
device. If both records are removed, the next launch is a fresh setup.

The transfer protocol, pairing process and release signing keys are
separate decisions.
