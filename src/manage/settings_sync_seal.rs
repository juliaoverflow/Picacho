//! Settings Sync's encryption: what Picacho keeps on the server for the
//! encrypted groups (and, once a passphrase is set, every group) is sealed
//! with a key only the person's computers have.
//!
//! - **The key** comes from a passphrase typed on each computer: Argon2id
//!   (64 MiB, three passes, as backups use) over the passphrase, salted
//!   with the sync account's address (as Bitwarden salts with the
//!   address), so every computer derives the same key without asking the
//!   server; HKDF-SHA256 then splits it into the sealing key and a key id.
//!   Only the derived keys are kept, in the system keychain (the store's
//!   `KeyStore`), under a name kept among the preferences (`KEY_NAME`).
//! - **A sealed list** is `PICACHO-SYNC1.<key id>.<nonce>.<sealed>`
//!   (base64url): the list's JSON, deflated, sealed with AES-256-GCM under
//!   a random 96-bit nonce, the list's name its additional data, so one
//!   list can't stand in for another.
//! - **Reading** is careful with what the server holds: its length is
//!   bounded before anything is decoded, and so is what it inflates to. A
//!   key id this computer doesn't have is a wrong (or changed) passphrase;
//!   one it has whose seal doesn't open is a damaged list. Either stops
//!   sharing (`SyncProblem`), so nothing is ever written over what can't
//!   be read.
//! - **Changing the passphrase** keeps the key before it, for reading
//!   only: lists still sealed with it are opened, then written again with
//!   the new one (`Opened::stale`).
use super::*;
use crate::manage::crypto::{self, KdfParams};
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use base64::Engine as _;
use std::io::Read as _;
use zeroize::Zeroizing;

/// What a sealed list starts with: the format and its version.
const MAGIC: &str = "PICACHO-SYNC1";
/// The preference holding the name of the keychain entry with the keys
/// (never the keys).
pub(super) const KEY_NAME: &str = "settings_sync_key";
/// Raised whenever the keys change, so another process (the background
/// one) reads them again.
const KEY_REVISION: &str = "settings_sync_key_revision";
/// The shortest passphrase taken.
pub const MIN_PASSPHRASE: usize = 10;
/// The longest passphrase taken (Argon2 takes any length; a bound keeps
/// pasted files out).
const MAX_PASSPHRASE: usize = 1024;
/// The longest sealed list read, and the most it may inflate to.
const MAX_SEALED: usize = 12 * 1024 * 1024;
const MAX_PLAIN: u64 = 16 * 1024 * 1024;
/// The key's derivation: the floor `crypto::argon2` accepts.
const KDF_MEMORY_KIB: u32 = 64 * 1024;
const KDF_ITERATIONS: u32 = 3;
const KDF_PARALLELISM: u32 = 1;
const NONCE: usize = 12;
const TAG: usize = 16;
const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// Why encrypted settings can't be shared now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncProblem {
    /// Settings are encrypted (here, or by another computer) and this
    /// computer has no passphrase for them.
    NeedsPassphrase,
    /// They're sealed with a passphrase other than this computer's: wrong,
    /// or changed on another computer.
    WrongPassphrase,
    /// They're sealed with this computer's key, but don't open: changed
    /// on the server.
    Damaged,
}

impl std::fmt::Display for SyncProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NeedsPassphrase => t!("manage-settings-sync-needs-passphrase"),
            Self::WrongPassphrase => t!("manage-settings-sync-wrong-passphrase"),
            Self::Damaged => t!("manage-settings-sync-damaged"),
        })
    }
}

impl std::error::Error for SyncProblem {}

/// The `SyncProblem` behind `error`, if that's why sharing stopped.
pub(super) fn problem_of(error: &anyhow::Error) -> Option<SyncProblem> {
    error
        .chain()
        .find_map(|e| e.downcast_ref::<SyncProblem>().copied())
}

/// A key lists are sealed with, and its id.
#[derive(Clone)]
pub(super) struct SealKey {
    id: [u8; 8],
    key: Zeroizing<[u8; 32]>,
}

impl std::fmt::Debug for SealKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SealKey")
            .field("id", &hex(&self.id))
            .finish_non_exhaustive()
    }
}

impl SealKey {
    /// Its id, as sealed lists name it.
    pub(super) fn id(&self) -> String {
        hex(&self.id)
    }
    /// From the derived master key.
    pub(super) fn from_master(master: &[u8; 32]) -> Self {
        let key = crypto::hkdf(master, "picacho settings sync v1 seal");
        let named = crypto::hkdf(master, "picacho settings sync v1 key id");
        let mut id = [0u8; 8];
        id.copy_from_slice(&named[..8]);
        Self { id, key }
    }
    /// As kept in the keychain: `<id>:<key>`, hexadecimal.
    fn to_text(&self) -> Zeroizing<String> {
        let mut out = Zeroizing::new(String::with_capacity(16 + 1 + 64));
        out.push_str(&hex(&self.id));
        out.push(':');
        for b in self.key.iter() {
            out.push(char::from_digit(u32::from(b >> 4), 16).unwrap_or('0'));
            out.push(char::from_digit(u32::from(b & 15), 16).unwrap_or('0'));
        }
        out
    }
    fn from_text(text: &str) -> Option<Self> {
        let (id, key) = text.trim().split_once(':')?;
        let id: [u8; 8] = unhex(id)?.try_into().ok()?;
        let bytes = Zeroizing::new(unhex(key)?);
        let mut key = Zeroizing::new([0u8; 32]);
        if bytes.len() != 32 {
            return None;
        }
        key.copy_from_slice(&bytes);
        Some(Self { id, key })
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// The salt of the sync account's key: its address, as the same text on
/// every computer.
fn salt(email: &str) -> [u8; 16] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"picacho settings sync v1 salt\0");
    h.update(email.trim().to_lowercase().as_bytes());
    let digest = h.finalize();
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

/// Whether `passphrase` may seal settings: long enough, and not absurdly
/// long.
pub(super) fn check_passphrase(passphrase: &str) -> Result<()> {
    let n = passphrase.chars().count();
    ensure!(
        n >= MIN_PASSPHRASE,
        t!(
            "manage-settings-sync-passphrase-too-short",
            min = MIN_PASSPHRASE
        )
    );
    ensure!(
        passphrase.len() <= MAX_PASSPHRASE,
        t!("manage-settings-sync-passphrase-too-long")
    );
    Ok(())
}

/// The key `passphrase` makes for sync account `email` (a fraction of a
/// second: Argon2id, as it should be slow).
pub(super) fn derive(passphrase: &str, email: &str) -> Result<SealKey> {
    check_passphrase(passphrase)?;
    let kdf = KdfParams {
        alg: "argon2id".into(),
        memory_kib: KDF_MEMORY_KIB,
        iterations: KDF_ITERATIONS,
        parallelism: KDF_PARALLELISM,
        salt: String::new(),
    };
    let master = crypto::argon2(passphrase, &salt(email), &kdf)?;
    Ok(SealKey::from_master(&master))
}

/// The keys of the data directory: the one written with, and the one
/// before it (after a change of passphrase), read with only.
#[derive(Clone, Debug, Default)]
pub(super) struct Keys {
    pub current: Option<SealKey>,
    pub previous: Option<SealKey>,
}

impl Keys {
    fn to_text(&self) -> Zeroizing<String> {
        let mut out = Zeroizing::new(String::from("v1"));
        for k in [&self.current, &self.previous].into_iter().flatten() {
            out.push(';');
            out.push_str(&k.to_text());
        }
        out
    }
    fn from_text(text: &str) -> Self {
        let mut parts = text.split(';');
        if parts.next() != Some("v1") {
            return Self::default();
        }
        let current = parts.next().and_then(SealKey::from_text);
        let previous = parts.next().and_then(SealKey::from_text);
        Self { current, previous }
    }
    fn find(&self, id: &[u8]) -> Option<(&SealKey, bool)> {
        if let Some(k) = self.current.as_ref().filter(|k| k.id == id) {
            return Some((k, false));
        }
        self.previous
            .as_ref()
            .filter(|k| k.id == id)
            .map(|k| (k, true))
    }
}

/// The keys as last read, by data directory, with the key revision then:
/// the keychain isn't asked at every sync.
type Cached = Vec<(std::path::PathBuf, String, Keys)>;
static CACHE: Mutex<Cached> = Mutex::new(Vec::new());

fn revision(store: &Store) -> String {
    store.preference(KEY_REVISION).unwrap_or_default()
}

/// The keys kept for `store`'s data directory (none: no passphrase set).
pub(super) fn keys(store: &Store) -> Result<Keys> {
    let rev = revision(store);
    {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, r, keys)) = cache.iter().find(|(p, _, _)| *p == store.path)
            && *r == rev
        {
            return Ok(keys.clone());
        }
    }
    let keys = match store.preference(KEY_NAME) {
        Some(name) => store
            .key_store()
            .load(&name)?
            .map(|text| Keys::from_text(text.as_str()))
            .unwrap_or_default(),
        None => Keys::default(),
    };
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|(p, _, _)| *p != store.path);
    cache.push((store.path.clone(), rev, keys.clone()));
    Ok(keys)
}

/// Keeps `keys` for `store`'s data directory, in the keychain.
pub(super) fn save_keys(store: &Store, keys: &Keys) -> Result<()> {
    let name = match store.preference(KEY_NAME) {
        Some(name) if !name.is_empty() => name,
        _ => {
            let name = format!("picacho-settings-sync-{}", uuid::Uuid::new_v4().simple());
            store.set_preference(KEY_NAME, &name)?;
            name
        }
    };
    store.key_store().save(&name, &keys.to_text())?;
    bump(store)
}

/// Forgets the keys of `store`'s data directory.
pub(super) fn forget_keys(store: &Store) -> Result<()> {
    if let Some(name) = store.preference(KEY_NAME) {
        store.key_store().delete(&name)?;
        store.remove_preference(KEY_NAME)?;
    }
    bump(store)
}

fn bump(store: &Store) -> Result<()> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|(p, _, _)| *p != store.path);
    drop(cache);
    store.set_preference(KEY_REVISION, &uuid::Uuid::new_v4().simple().to_string())
}

/// The additional data of list `list`'s seal.
fn aad(list: &str) -> Vec<u8> {
    let mut out = b"picacho settings sync v1\0".to_vec();
    out.extend_from_slice(list.as_bytes());
    out
}

/// List `list`'s text (`json`) sealed with `key`.
pub(super) fn seal(key: &SealKey, list: &str, json: &str) -> Result<String> {
    use flate2::{Compression, write::DeflateEncoder};
    use std::io::Write as _;
    let mut deflate =
        DeflateEncoder::new(Vec::with_capacity(json.len() / 3), Compression::default());
    deflate.write_all(json.as_bytes())?;
    let packed = Zeroizing::new(deflate.finish()?);
    let nonce_bytes: [u8; NONCE] = rand::random();
    let cipher = Aes256Gcm::new_from_slice(key.key.as_ref()).expect("32-byte key");
    let aad = aad(list);
    let sealed = cipher
        .encrypt(
            &Nonce::try_from(&nonce_bytes[..]).expect("12 bytes"),
            Payload {
                msg: &packed,
                aad: &aad,
            },
        )
        .map_err(|_| anyhow::anyhow!(t!("manage-settings-sync-couldnt-seal")))?;
    Ok(format!(
        "{MAGIC}.{}.{}.{}",
        hex(&key.id),
        B64.encode(nonce_bytes),
        B64.encode(sealed)
    ))
}

/// Opens list `list`'s sealed text with `keys`.
pub(super) fn open(keys: &Keys, list: &str, text: &str) -> Result<shared::Opened> {
    let text = text.trim();
    // An empty value or note is no list yet.
    if text.is_empty() {
        return Ok(shared::Opened {
            json: String::new(),
            stale: false,
        });
    }
    ensure!(text.len() <= MAX_SEALED, SyncProblem::Damaged);
    let mut parts = text.split('.');
    let (Some(magic), Some(id), Some(nonce), Some(sealed), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        // Not sealed at all: a computer without the passphrase wrote it in
        // the clear, or it's damaged. Never taken, never written over.
        bail!(SyncProblem::Damaged);
    };
    ensure!(magic == MAGIC, SyncProblem::Damaged);
    let id = unhex(id).filter(|id| id.len() == 8);
    let Some(id) = id else {
        bail!(SyncProblem::Damaged);
    };
    let Some((key, stale)) = keys.find(&id) else {
        bail!(SyncProblem::WrongPassphrase);
    };
    let nonce: [u8; NONCE] = B64
        .decode(nonce)
        .ok()
        .and_then(|n| n.try_into().ok())
        .ok_or(SyncProblem::Damaged)?;
    let sealed = B64.decode(sealed).map_err(|_| SyncProblem::Damaged)?;
    ensure!(sealed.len() >= TAG, SyncProblem::Damaged);
    let cipher = Aes256Gcm::new_from_slice(key.key.as_ref()).expect("32-byte key");
    let aad = aad(list);
    let packed = Zeroizing::new(
        cipher
            .decrypt(
                &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                Payload {
                    msg: &sealed,
                    aad: &aad,
                },
            )
            .map_err(|_| SyncProblem::Damaged)?,
    );
    let mut json = Vec::new();
    flate2::read::DeflateDecoder::new(packed.as_slice())
        .take(MAX_PLAIN + 1)
        .read_to_end(&mut json)
        .map_err(|_| SyncProblem::Damaged)?;
    ensure!(json.len() as u64 <= MAX_PLAIN, SyncProblem::Damaged);
    let json = String::from_utf8(json).map_err(|_| SyncProblem::Damaged)?;
    Ok(shared::Opened { json, stale })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8) -> SealKey {
        SealKey::from_master(&[byte; 32])
    }

    #[test]
    fn a_sealed_list_opens_with_its_key_alone() {
        let k = key(1);
        let keys = Keys {
            current: Some(k.clone()),
            previous: None,
        };
        let json = r#"{"entries":[{"key":"theme","value":"dark","changed":5}],"gone":[]}"#;
        let sealed = seal(&k, "encrypted-settings", json).unwrap();
        assert!(sealed.starts_with("PICACHO-SYNC1.") && sealed.is_ascii());
        assert!(!sealed.contains("dark"));
        let opened = open(&keys, "encrypted-settings", &sealed).unwrap();
        assert_eq!(opened.json, json);
        assert!(!opened.stale);
        // Another list's name: it doesn't open.
        let e = open(&keys, "encrypted-junk-filter", &sealed).unwrap_err();
        assert_eq!(problem_of(&e), Some(SyncProblem::Damaged));
        // Another passphrase's key: wrong, not damaged.
        let other = Keys {
            current: Some(key(2)),
            previous: None,
        };
        let e = open(&other, "encrypted-settings", &sealed).unwrap_err();
        assert_eq!(problem_of(&e), Some(SyncProblem::WrongPassphrase));
        // The key before the passphrase changed: read, and to be rewritten.
        let changed = Keys {
            current: Some(key(2)),
            previous: Some(k.clone()),
        };
        let opened = open(&changed, "encrypted-settings", &sealed).unwrap();
        assert!(opened.stale);
        // Changed on the server, or not sealed at all: damaged.
        let mut tampered = sealed.clone().into_bytes();
        let last = tampered.len() - 2;
        tampered[last] = if tampered[last] == b'A' { b'B' } else { b'A' };
        let tampered = String::from_utf8(tampered).unwrap();
        for bad in [
            tampered.as_str(),
            json,
            "PICACHO-SYNC1.zz.yy.xx",
            "a.b.c.d.e",
        ] {
            let e = open(&keys, "encrypted-settings", bad).unwrap_err();
            assert_eq!(problem_of(&e), Some(SyncProblem::Damaged), "{bad}");
        }
        // Each seal has its own nonce.
        assert_ne!(seal(&k, "encrypted-settings", json).unwrap(), sealed);
    }

    #[test]
    fn what_inflates_past_the_bound_is_refused() {
        use flate2::{Compression, write::DeflateEncoder};
        use std::io::Write as _;
        let k = key(3);
        let keys = Keys {
            current: Some(k.clone()),
            previous: None,
        };
        // A bomb: a few KB inflating past `MAX_PLAIN`.
        let mut deflate = DeflateEncoder::new(Vec::new(), Compression::best());
        let zeros = vec![b' '; 1024 * 1024];
        for _ in 0..=(MAX_PLAIN / zeros.len() as u64) {
            deflate.write_all(&zeros).unwrap();
        }
        let packed = deflate.finish().unwrap();
        let nonce: [u8; NONCE] = [7; NONCE];
        let cipher = Aes256Gcm::new_from_slice(k.key.as_ref()).unwrap();
        let sealed = cipher
            .encrypt(
                &Nonce::try_from(&nonce[..]).expect("12 bytes"),
                Payload {
                    msg: &packed,
                    aad: &aad("l"),
                },
            )
            .unwrap();
        let text = format!(
            "{MAGIC}.{}.{}.{}",
            hex(&k.id),
            B64.encode(nonce),
            B64.encode(sealed)
        );
        let e = open(&keys, "l", &text).unwrap_err();
        assert_eq!(problem_of(&e), Some(SyncProblem::Damaged));
    }

    #[test]
    fn keys_are_kept_by_name_and_read_back() {
        let dir = crate::sys::temp_dir().join(format!("picacho-seal-{}", uuid::Uuid::new_v4()));
        let store =
            Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))
                .unwrap();
        assert!(keys(&store).unwrap().current.is_none());
        let saved = Keys {
            current: Some(key(4)),
            previous: Some(key(5)),
        };
        save_keys(&store, &saved).unwrap();
        let name = store.preference(KEY_NAME).unwrap();
        assert!(name.starts_with("picacho-settings-sync-"));
        let back = keys(&store).unwrap();
        assert_eq!(back.current.unwrap().id(), key(4).id());
        assert_eq!(back.previous.unwrap().id(), key(5).id());
        // Nothing secret among the preferences.
        assert!(!name.contains(&key(4).id()));
        forget_keys(&store).unwrap();
        assert!(keys(&store).unwrap().current.is_none());
        assert!(store.preference(KEY_NAME).is_none());
        assert!(Keys::from_text("v2;00").current.is_none());
        assert!(SealKey::from_text("0011:22").is_none());
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_same_passphrase_makes_the_same_key_for_the_same_account() {
        let a = derive("correct horse battery", "Me@Example.com ").unwrap();
        let b = derive("correct horse battery", "me@example.com").unwrap();
        assert_eq!(a.id(), b.id());
        assert_eq!(*a.key, *b.key);
        let c = derive("correct horse battery", "you@example.com").unwrap();
        assert_ne!(a.id(), c.id());
        assert!(derive("short", "me@example.com").is_err());
        assert!(check_passphrase(&"x".repeat(MAX_PASSPHRASE + 1)).is_err());
    }
}
