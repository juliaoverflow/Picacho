//! The encrypted database's key kept wrapped by security keys
//! (Settings → Privacy → Local database), for devices whose keychain opens
//! with the session (or that have no fingerprint reader to guard it).
//!
//! Each key set up adds an entry beside the database (`FILE`): its
//! credential (`fido_secret`), and the database key encrypted
//! (AES-256-GCM) with a key derived (HKDF-SHA-256) from what that security
//! key works out for the file's salt with its `hmac-secret`. Only that
//! security key can work it out again; the file holds nothing that opens
//! the database without one. Once the first entry is written and read
//! back, the keychain's copy of the key is removed (`vault::forget_keychain_copy`),
//! and removing the last entry puts the key back there first
//! (`vault::save_key`, which also removes this file).
//!
//! While it is on, the database opens only once a security key has
//! unwrapped its key in that process (`open`, which `vault` keeps the key
//! from), so Picacho can't check mail in the background before its window
//! has been opened and unlocked. The entries' names and credentials aren't
//! secret; each entry's ciphertext is bound to its id and credential.
use super::vault::{self, DatabaseKey, KeyStore};
use crate::sync::fido_secret::{Candidate, Derived, Enrolled};
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;
use zeroize::Zeroizing;

/// Beside the database: its key, wrapped by each security key set up.
pub const FILE: &str = "mail.sqlite3.securitykeys";
/// The most security keys kept, and so asked about at once.
pub const MOST_KEYS: usize = crate::sync::fido_secret::MOST_KEYS;
/// The longest file read: a few hundred bytes a key.
const MOST_BYTES: u64 = 64 * 1024;
/// The longest name a key is given.
const MOST_NAME: usize = 64;
/// The longest credential ID (CTAP 2.1 §6.1).
const MOST_CREDENTIAL: usize = 1023;
const VERSION: u32 = 1;
/// HKDF's info for the key-encryption key, and the AEAD's context.
const KEK_INFO: &str = "picacho/v1/database-kek";
const AAD: &str = "picacho/v1/database-key";

/// The file's contents.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct WrappedKeys {
    version: u32,
    /// What every key works out its secret of (32 bytes).
    salt: String,
    keys: Vec<WrappedKey>,
    /// The keychain's copy of the key has been removed: until then (a
    /// switch cut short), opening removes it (`opened`).
    #[serde(default)]
    keychain_cleared: bool,
}

/// One security key's entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct WrappedKey {
    id: String,
    name: String,
    credential: String,
    /// Whether the key verified its user when set up (`Candidate`).
    uv: bool,
    nonce: String,
    wrapped: String,
    /// When it was set up (Unix seconds).
    added: i64,
}

/// A security key set up, as Settings lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyInfo {
    pub id: String,
    pub name: String,
    pub added: i64,
}

/// What unlocking asks a security key: the salt, and the credentials set up.
pub struct Unlock {
    pub salt: [u8; 32],
    pub candidates: Vec<Candidate>,
}

/// The file's contents can't be what Picacho wrote: the key can't be
/// unwrapped from it, and no retry helps.
fn damaged() -> anyhow::Error {
    anyhow::Error::new(vault::KeyProblem::Wrong)
        .context(t!("manage-vault-keys-the-file-is-damaged"))
}

fn decode_exact<const N: usize>(text: &str) -> Option<[u8; N]> {
    B64.decode(text).ok()?.try_into().ok()
}

impl WrappedKeys {
    fn new(salt: [u8; 32]) -> Self {
        Self {
            version: VERSION,
            salt: B64.encode(salt),
            keys: Vec::new(),
            keychain_cleared: false,
        }
    }

    fn salt(&self) -> Result<[u8; 32]> {
        decode_exact(&self.salt).ok_or_else(damaged)
    }

    /// Whether every part is what Picacho writes, within bounds.
    fn check(&self) -> Result<()> {
        ensure!(self.version == VERSION, damaged());
        self.salt()?;
        ensure!(self.keys.len() <= MOST_KEYS, damaged());
        let mut ids = std::collections::HashSet::new();
        for k in &self.keys {
            let credential = B64.decode(&k.credential).map_err(|_| damaged())?;
            ensure!(
                !credential.is_empty() && credential.len() <= MOST_CREDENTIAL,
                damaged()
            );
            ensure!(decode_exact::<12>(&k.nonce).is_some(), damaged());
            // 32 bytes of key and 16 of tag.
            ensure!(decode_exact::<48>(&k.wrapped).is_some(), damaged());
            ensure!(
                !k.id.is_empty() && k.id.len() <= 64 && ids.insert(k.id.as_str()),
                damaged()
            );
            ensure!(k.name.chars().count() <= MOST_NAME, damaged());
        }
        Ok(())
    }

    fn list(&self) -> Vec<KeyInfo> {
        self.keys
            .iter()
            .map(|k| KeyInfo {
                id: k.id.clone(),
                name: k.name.clone(),
                added: k.added,
            })
            .collect()
    }

    fn candidates(&self) -> Vec<Candidate> {
        self.keys
            .iter()
            .filter_map(|k| {
                Some(Candidate {
                    credential_id: B64.decode(&k.credential).ok()?,
                    user_verified: k.uv,
                })
            })
            .collect()
    }

    /// The key-encryption key from a security key's secret.
    fn kek(output: &[u8; 32]) -> Zeroizing<[u8; 32]> {
        super::crypto::hkdf(output, KEK_INFO)
    }

    /// What an entry's ciphertext is bound to.
    fn aad(id: &str, credential: &[u8]) -> Vec<u8> {
        let mut aad = Vec::with_capacity(AAD.len() + id.len() + credential.len() + 2);
        aad.extend_from_slice(AAD.as_bytes());
        aad.push(0);
        aad.extend_from_slice(id.as_bytes());
        aad.push(0);
        aad.extend_from_slice(credential);
        aad
    }

    fn add(&mut self, name: &str, enrolled: &Enrolled, key: &DatabaseKey, now: i64) -> Result<()> {
        ensure!(
            self.keys.len() < MOST_KEYS,
            t!("manage-vault-keys-at-most", most = MOST_KEYS)
        );
        let credential = B64.encode(&enrolled.credential_id);
        ensure!(
            !self.keys.iter().any(|k| k.credential == credential),
            t!("manage-vault-keys-already-set-up")
        );
        ensure!(
            !enrolled.credential_id.is_empty() && enrolled.credential_id.len() <= MOST_CREDENTIAL,
            damaged()
        );
        let id = uuid::Uuid::new_v4().to_string();
        let nonce: [u8; 12] = rand::random();
        let kek = Self::kek(&enrolled.output);
        let cipher = Aes256Gcm::new_from_slice(kek.as_ref()).expect("32-byte key");
        let wrapped = cipher
            .encrypt(
                &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                Payload {
                    msg: &key.raw()[..],
                    aad: &Self::aad(&id, &enrolled.credential_id),
                },
            )
            .map_err(|_| anyhow::anyhow!(t!("manage-vault-keys-couldnt-wrap")))?;
        self.keys.push(WrappedKey {
            id,
            name: clean_name(name).unwrap_or_default(),
            credential,
            uv: enrolled.user_verified,
            nonce: B64.encode(nonce),
            wrapped: B64.encode(wrapped),
            added: now,
        });
        Ok(())
    }

    /// The database key, from the entry of the credential that answered.
    fn unwrap(&self, credential_id: &[u8], output: &[u8; 32]) -> Result<DatabaseKey> {
        let credential = B64.encode(credential_id);
        let entry = self
            .keys
            .iter()
            .find(|k| k.credential == credential)
            .with_context(|| t!("fido-secret-this-security-key-isnt-set-up"))?;
        let nonce: [u8; 12] = decode_exact(&entry.nonce).ok_or_else(damaged)?;
        let wrapped = B64.decode(&entry.wrapped).map_err(|_| damaged())?;
        let kek = Self::kek(output);
        let cipher = Aes256Gcm::new_from_slice(kek.as_ref()).expect("32-byte key");
        let plain = Zeroizing::new(
            cipher
                .decrypt(
                    &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                    Payload {
                        msg: &wrapped,
                        aad: &Self::aad(&entry.id, credential_id),
                    },
                )
                // Another secret than when it was set up: the key was
                // reset, or asked another way (a PIN added or removed).
                .map_err(|_| anyhow::anyhow!(t!("manage-vault-keys-didnt-unwrap")))?,
        );
        DatabaseKey::from_raw(&plain)
    }
}

/// A security key's name as typed, made fit to keep: trimmed, without
/// control characters, at most `MOST_NAME` characters; `None` if nothing
/// is left.
pub fn clean_name(name: &str) -> Option<String> {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(MOST_NAME)
        .collect();
    let cleaned = cleaned.trim_end().to_owned();
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Whether the database in `dir` has its key wrapped by security keys.
pub fn is_on(dir: &Path) -> bool {
    dir.join(FILE).exists()
}

/// The file in `dir`, read and checked; `None` without one.
fn load(dir: &Path) -> Result<Option<WrappedKeys>> {
    let path = dir.join(FILE);
    let file = match crate::sys::fs::File::open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| t!("manage-vault-keys-couldnt-read")),
    };
    let mut text = String::new();
    file.take(MOST_BYTES + 1)
        .read_to_string(&mut text)
        .with_context(|| t!("manage-vault-keys-couldnt-read"))?;
    ensure!(text.len() as u64 <= MOST_BYTES, damaged());
    let keys: WrappedKeys = serde_json::from_str(&text).map_err(|_| damaged())?;
    keys.check()?;
    ensure!(!keys.keys.is_empty(), damaged());
    Ok(Some(keys))
}

/// Writes the file in `dir` whole, readable by this user alone.
fn save(dir: &Path, keys: &WrappedKeys) -> Result<()> {
    keys.check()?;
    super::profiles::write_private(&dir.join(FILE), &serde_json::to_vec_pretty(keys)?)
        .with_context(|| t!("manage-vault-keys-couldnt-save"))
}

/// Removes the file in `dir` (the key is kept in the keychain again, or
/// the database is no longer encrypted).
pub(super) fn discard(dir: &Path) -> Result<()> {
    match crate::sys::fs::remove_file(dir.join(FILE)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| t!("manage-vault-keys-couldnt-remove")),
    }
}

/// Checks that the file in `dir` can be read (`vault::load_key`), and
/// whether the keychain's copy of the key is known to be gone.
pub(super) fn check_file(dir: &Path) -> Result<bool> {
    Ok(load(dir)?.ok_or_else(damaged)?.keychain_cleared)
}

/// Removes the keychain's copy of the key of the database in `dir`, which
/// a switch cut short left (`keychain_cleared` unset), and notes it gone.
/// Asked only then: a locked keychain isn't asked to open at every start.
pub(super) fn clear_keychain(dir: &Path, keys: &dyn KeyStore) -> Result<()> {
    let Some(mut wrapped) = load(dir)? else {
        return Ok(());
    };
    if wrapped.keychain_cleared {
        return Ok(());
    }
    vault::forget_keychain_copy(dir, keys)?;
    wrapped.keychain_cleared = true;
    save(dir, &wrapped)
}

/// The security keys set up for the database in `dir`.
pub fn list(dir: &Path) -> Result<Vec<KeyInfo>> {
    Ok(load(dir)?.map(|k| k.list()).unwrap_or_default())
}

/// The salt a key being set up works its secret out of: the file's, or a
/// new one for the first key.
pub fn salt_for_new_key(dir: &Path) -> Result<[u8; 32]> {
    match load(dir)? {
        Some(keys) => keys.salt(),
        None => Ok(rand::random()),
    }
}

/// What unlocking the database in `dir` asks a security key.
pub fn unlock_request(dir: &Path) -> Result<Unlock> {
    let keys = load(dir)?.ok_or_else(damaged)?;
    Ok(Unlock {
        salt: keys.salt()?,
        candidates: keys.candidates(),
    })
}

/// Unwraps the key of the database in `dir` with what a security key
/// worked out, and keeps it for this process (so `Store::open` opens it).
pub fn open(dir: &Path, derived: &Derived) -> Result<()> {
    let keys = load(dir)?.ok_or_else(damaged)?;
    let key = keys.unwrap(&derived.credential_id, &derived.output)?;
    vault::remember_unlocked(dir, &key, true);
    Ok(())
}

/// Adds the key just set up (`enrolled`, its secret of `salt`) for the
/// database in `dir`, whose key is `key`, under `name`. The first one
/// takes the key out of the keychain (`keys`), once the file is written
/// and read back. Returns the keys set up.
pub fn add(
    dir: &Path,
    keys: &dyn KeyStore,
    key: &DatabaseKey,
    salt: &[u8; 32],
    enrolled: &Enrolled,
    name: &str,
) -> Result<Vec<KeyInfo>> {
    ensure!(
        vault::is_encrypted(&dir.join(vault::DATABASE_FILE))?,
        t!("manage-vault-keys-encrypt-first")
    );
    let mut wrapped = match load(dir)? {
        Some(w) => w,
        None => WrappedKeys::new(*salt),
    };
    // Another salt: the file changed while the key was being set up.
    ensure!(
        wrapped.salt()? == *salt,
        t!("manage-vault-keys-changed-meanwhile")
    );
    wrapped.add(name, enrolled, key, chrono::Utc::now().timestamp())?;
    // Kept in memory first, so this process opens the database whatever
    // happens below.
    vault::remember_unlocked(dir, key, false);
    save(dir, &wrapped)?;
    // Read back and unwrapped, before the keychain's copy goes.
    let back = load(dir)?.ok_or_else(damaged)?;
    let unwrapped = back.unwrap(&enrolled.credential_id, &enrolled.output)?;
    if **unwrapped.raw() != **key.raw() {
        bail!(damaged());
    }
    // The keychain's copy goes (once: later keys find it gone), and that
    // is noted.
    clear_keychain(dir, keys)?;
    Ok(back.list())
}

/// Names the security key `id` of the database in `dir` `name`. Returns
/// the keys set up.
pub fn rename(dir: &Path, id: &str, name: &str) -> Result<Vec<KeyInfo>> {
    let name = clean_name(name).with_context(|| t!("applock-keys-name-it"))?;
    let mut wrapped = load(dir)?.ok_or_else(damaged)?;
    let key = wrapped
        .keys
        .iter_mut()
        .find(|k| k.id == id)
        .with_context(|| t!("fido-secret-this-security-key-isnt-set-up"))?;
    key.name = name;
    save(dir, &wrapped)?;
    Ok(wrapped.list())
}

/// Removes the security key `id` from the database in `dir`, whose key is
/// `key`; the last one puts the key back in the keychain (`keys`) first.
/// Returns the keys left.
pub fn remove(
    dir: &Path,
    keys: &dyn KeyStore,
    key: &DatabaseKey,
    id: &str,
) -> Result<Vec<KeyInfo>> {
    let Some(mut wrapped) = load(dir)? else {
        return Ok(Vec::new());
    };
    wrapped.keys.retain(|k| k.id != id);
    if wrapped.keys.is_empty() {
        // `save_key` removes the file once the keychain has the key.
        vault::save_key(dir, keys, key)?;
        return Ok(Vec::new());
    }
    save(dir, &wrapped)?;
    Ok(wrapped.list())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::vault::{KeyProblem, MemoryKeys, key_problem};
    use crate::sync::fido_secret::testing::SoftKey;

    fn temp_dir() -> std::path::PathBuf {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-vault-keys-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An encrypted database's directory: a file that isn't SQLite's, and
    /// its key in the keychain.
    fn encrypted_dir(keys: &MemoryKeys) -> (std::path::PathBuf, DatabaseKey) {
        let dir = temp_dir();
        crate::sys::fs::write(dir.join(vault::DATABASE_FILE), [7u8; 64]).unwrap();
        let key = DatabaseKey::random();
        vault::save_key(&dir, keys, &key).unwrap();
        (dir, key)
    }

    #[test]
    fn a_wrapped_key_opens_only_with_a_key_set_up() {
        let keys = MemoryKeys::default();
        let (dir, key) = encrypted_dir(&keys);
        assert!(!is_on(&dir));
        let salt = salt_for_new_key(&dir).unwrap();
        let first = SoftKey::new(1);
        let enrolled = first.enroll(&salt, None).unwrap();
        let listed = add(&dir, &keys, &key, &salt, &enrolled, "Blue key").unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Blue key");
        assert!(is_on(&dir));
        // The keychain no longer has it; this process does.
        let name = crate::sys::fs::read_to_string(dir.join(vault::KEY_NAME_FILE)).unwrap();
        assert!(keys.load(&name).unwrap().is_none());
        assert_eq!(**vault::load_key(&dir, &keys).unwrap().raw(), **key.raw());
        // Another process (forgotten here) needs a key.
        vault::forget_unlocked(&dir);
        let needed = vault::load_key(&dir, &keys).unwrap_err();
        assert!(vault::security_key_needed(&needed));
        assert_eq!(key_problem(&needed), None);
        // The same salt: a second key joins it.
        assert_eq!(salt_for_new_key(&dir).unwrap(), salt);
        let second = SoftKey::new(2);
        let enrolled2 = second.enroll(&salt, None).unwrap();
        add(&dir, &keys, &key, &salt, &enrolled2, "Spare").unwrap();
        vault::forget_unlocked(&dir);
        // Unlocking with either.
        let request = unlock_request(&dir).unwrap();
        assert_eq!(request.candidates.len(), 2);
        for k in [&first, &second] {
            let derived = k.derive(&request.salt, &request.candidates, None).unwrap();
            open(&dir, &derived).unwrap();
            assert!(vault::take_fresh_unlock(&dir), "counted once");
            assert!(!vault::take_fresh_unlock(&dir));
            assert_eq!(**vault::load_key(&dir, &keys).unwrap().raw(), **key.raw());
            vault::forget_unlocked(&dir);
        }
        // A key with the right credential but another secret doesn't.
        let mut impostor = SoftKey::new(1);
        impostor.secret = [9; 32];
        let derived = impostor
            .derive(&request.salt, &request.candidates, None)
            .unwrap();
        assert!(open(&dir, &derived).is_err());
        // Nor a key set up for none of them.
        assert!(
            SoftKey::new(3)
                .derive(&request.salt, &request.candidates, None)
                .is_err()
        );
        // The same key twice isn't added again.
        assert!(add(&dir, &keys, &key, &salt, &enrolled, "Again").is_err());
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_keychain_copy_left_by_a_switch_cut_short_goes_on_opening() {
        let keys = MemoryKeys::default();
        let (dir, key) = encrypted_dir(&keys);
        let salt = salt_for_new_key(&dir).unwrap();
        let a = SoftKey::new(1).enroll(&salt, None).unwrap();
        add(&dir, &keys, &key, &salt, &a, "A").unwrap();
        assert!(load(&dir).unwrap().unwrap().keychain_cleared);
        // As if the switch stopped before the keychain's copy went.
        let name = crate::sys::fs::read_to_string(dir.join(vault::KEY_NAME_FILE)).unwrap();
        keys.save(&name, "left behind").unwrap();
        let mut wrapped = load(&dir).unwrap().unwrap();
        wrapped.keychain_cleared = false;
        save(&dir, &wrapped).unwrap();
        assert_eq!(**vault::load_key(&dir, &keys).unwrap().raw(), **key.raw());
        assert!(keys.load(&name).unwrap().is_none());
        assert!(load(&dir).unwrap().unwrap().keychain_cleared);
        vault::forget_unlocked(&dir);
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keys_are_named_within_bounds() {
        assert_eq!(clean_name("  Blue\u{7}key \n").as_deref(), Some("Bluekey"));
        assert_eq!(clean_name(" \t "), None);
        assert_eq!(
            clean_name(&"é".repeat(100)).map(|n| n.chars().count()),
            Some(MOST_NAME)
        );
        let keys = MemoryKeys::default();
        let (dir, key) = encrypted_dir(&keys);
        let salt = salt_for_new_key(&dir).unwrap();
        let a = SoftKey::new(1).enroll(&salt, None).unwrap();
        let listed = add(&dir, &keys, &key, &salt, &a, "A").unwrap();
        let renamed = rename(&dir, &listed[0].id, "  Keyring key ").unwrap();
        assert_eq!(renamed[0].name, "Keyring key");
        assert_eq!(list(&dir).unwrap()[0].name, "Keyring key");
        assert!(rename(&dir, &listed[0].id, "   ").is_err());
        assert!(rename(&dir, "nobody", "B").is_err());
        vault::forget_unlocked(&dir);
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn removing_the_last_key_puts_the_key_back_in_the_keychain() {
        let keys = MemoryKeys::default();
        let (dir, key) = encrypted_dir(&keys);
        let salt = salt_for_new_key(&dir).unwrap();
        let a = SoftKey::new(1).enroll(&salt, None).unwrap();
        let b = SoftKey::new(2).enroll(&salt, None).unwrap();
        add(&dir, &keys, &key, &salt, &a, "A").unwrap();
        let listed = add(&dir, &keys, &key, &salt, &b, "B").unwrap();
        let left = remove(&dir, &keys, &key, &listed[0].id).unwrap();
        assert_eq!(left.len(), 1);
        assert!(is_on(&dir));
        let left = remove(&dir, &keys, &key, &left[0].id).unwrap();
        assert!(left.is_empty());
        assert!(!is_on(&dir));
        vault::forget_unlocked(&dir);
        // In the keychain again: opened without a security key.
        assert_eq!(**vault::load_key(&dir, &keys).unwrap().raw(), **key.raw());
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_damaged_file_says_so_and_offers_starting_over() {
        let keys = MemoryKeys::default();
        let (dir, _key) = encrypted_dir(&keys);
        for text in [
            "not json".to_owned(),
            r#"{"version":1,"salt":"AAAA","keys":[]}"#.to_owned(),
            r#"{"version":2,"salt":"","keys":[]}"#.to_owned(),
            "x".repeat(MOST_BYTES as usize + 10),
        ] {
            crate::sys::fs::write(dir.join(FILE), text).unwrap();
            let e = vault::load_key(&dir, &keys).unwrap_err();
            assert_eq!(key_problem(&e), Some(KeyProblem::Wrong));
        }
        // Start Over takes it aside with the database.
        let aside = vault::move_aside(&dir).unwrap();
        assert!(!is_on(&dir));
        let mut moved = aside.into_os_string();
        moved.push(".securitykeys");
        assert!(std::path::PathBuf::from(moved).exists());
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn keys_go_to_the_unencrypted_database_only_once_encrypted() {
        let keys = MemoryKeys::default();
        let dir = temp_dir();
        let salt = [1; 32];
        let enrolled = SoftKey::new(1).enroll(&salt, None).unwrap();
        assert!(add(&dir, &keys, &DatabaseKey::random(), &salt, &enrolled, "A").is_err());
        assert!(!is_on(&dir));
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn forgetting_the_key_removes_its_wrapped_copies_too() {
        let keys = MemoryKeys::default();
        let (dir, key) = encrypted_dir(&keys);
        let salt = salt_for_new_key(&dir).unwrap();
        let a = SoftKey::new(1).enroll(&salt, None).unwrap();
        add(&dir, &keys, &key, &salt, &a, "A").unwrap();
        vault::forget_key(&dir, &keys).unwrap();
        assert!(!is_on(&dir));
        assert!(!vault::take_fresh_unlock(&dir));
        crate::sys::fs::remove_dir_all(dir).unwrap();
    }
}
