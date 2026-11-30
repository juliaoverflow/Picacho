//! Local Folders' encryption: message files (and what the index keeps of
//! them) sealed with a key of Local Folders' own, kept in the keychain.
//!
//! A file is sealed while the database is encrypted (so turning on
//! Settings → Privacy's encryption covers Local Folders too), and always
//! when it holds mail whose own encryption was opened to keep it (Pinal
//! Mail's zero-access encryption: its plaintext is never kept readable on
//! disk, as the cache never keeps it). Turning the database's encryption
//! on or off converts the other files a batch at a time (`local_upkeep`,
//! from the window's and the background's housekeeping); until it's done
//! both kinds are read, and `SEALED_PREFERENCE` says what every file was
//! last brought to.
//!
//! A sealed file is `MAGIC`, a flags byte (`ZERO_ACCESS`), the first 8
//! bytes of the key's SHA-256 (to tell a file sealed with another key, a
//! tree copied from elsewhere, from a damaged one), a 12-byte nonce, and
//! the message encrypted with AES-256-GCM, the header its additional data.
//! The key isn't derived from the database's, so a tree kept elsewhere
//! (another disk) and a database switching encryption don't depend on each
//! other. Sealed files keep Maildir's names (their marks), but other apps
//! can't read them.
use super::*;
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use base64::Engine as _;
use zeroize::Zeroizing;

/// What a sealed file starts with.
pub(super) const MAGIC: &[u8; 15] = b"PICACHO-LOCAL1\n";
/// Flags: the message's own encryption was opened to keep it; it stays
/// sealed whatever the database's encryption.
pub(super) const ZERO_ACCESS: u8 = 1;
const FINGERPRINT: usize = 8;
const HEADER: usize = MAGIC.len() + 1 + FINGERPRINT;
const NONCE: usize = 12;
const TAG: usize = 16;
/// What sealing adds to a file.
pub(super) const OVERHEAD: u64 = (HEADER + NONCE + TAG) as u64;
/// The preference naming the key's keychain entry.
pub const KEY_PREFERENCE: &str = "local_folders_key";
/// The preference saying what every file was last brought to (`on`:
/// sealed, else plain).
pub const SEALED_PREFERENCE: &str = "local_folders_sealed";
/// What a sealed index row's data starts with, before base64.
pub(super) const SEALED_ROW: &str = "sealed:";

type Key = Zeroizing<[u8; 32]>;

/// Each store's key once read, by its data directory.
static KEYS: Mutex<Vec<(PathBuf, Key)>> = Mutex::new(Vec::new());

fn hex(bytes: &[u8]) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(bytes.len() * 2));
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn unhex(text: &str) -> Option<Key> {
    let text = text.trim();
    if text.len() != 64 {
        return None;
    }
    let mut key = Zeroizing::new([0u8; 32]);
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(key)
}

fn fingerprint(key: &[u8; 32]) -> [u8; FINGERPRINT] {
    let digest = <sha2::Sha256 as sha2::Digest>::digest(key);
    digest[..FINGERPRINT].try_into().expect("8 bytes")
}

/// Whether `data` (a file's start or whole) is sealed.
pub(super) fn is_sealed(data: &[u8]) -> bool {
    data.starts_with(MAGIC)
}

/// A sealed file's flags.
pub(super) fn flags(data: &[u8]) -> u8 {
    if is_sealed(data) {
        data.get(MAGIC.len()).copied().unwrap_or(0)
    } else {
        0
    }
}

fn seal_with(key: &[u8; 32], flags: u8, plain: &[u8]) -> Result<Vec<u8>> {
    let mut header = Vec::with_capacity(HEADER);
    header.extend_from_slice(MAGIC);
    header.push(flags);
    header.extend_from_slice(&fingerprint(key));
    let nonce: [u8; NONCE] = rand::random();
    let cipher = Aes256Gcm::new_from_slice(key).expect("32-byte key");
    let sealed = cipher
        .encrypt(
            &Nonce::try_from(&nonce[..]).expect("12 bytes"),
            Payload {
                msg: plain,
                aad: &header,
            },
        )
        .map_err(|_| anyhow::anyhow!(t!("manage-sealed-files-couldnt-encrypt-a-file")))?;
    let mut out = header;
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

fn open_with(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        data.len() as u64 >= OVERHEAD && is_sealed(data),
        t!("manage-sealed-files-an-encrypted-file-is-damaged")
    );
    let header = &data[..HEADER];
    ensure!(
        header[MAGIC.len() + 1..] == fingerprint(key),
        t!("local-folders-other-key")
    );
    let (nonce, sealed) = data[HEADER..].split_at(NONCE);
    let cipher = Aes256Gcm::new_from_slice(key).expect("32-byte key");
    cipher
        .decrypt(
            &Nonce::try_from(nonce).expect("12 bytes"),
            Payload {
                msg: sealed,
                aad: header,
            },
        )
        .map_err(|_| anyhow::anyhow!(t!("manage-sealed-files-an-encrypted-file-is-damaged")))
}

impl Backend {
    /// Local Folders' key: read from the keychain once; made (and kept
    /// there, read back before it's used) with `create`, else `None` while
    /// there is none.
    pub(super) fn local_key(&self, create: bool) -> Result<Option<Key>> {
        let store_path = self.store.path.clone();
        {
            let keys = KEYS.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((_, key)) = keys.iter().find(|(p, _)| *p == store_path) {
                return Ok(Some(key.clone()));
            }
        }
        let keys = self.store.key_store();
        let key = match self
            .store
            .preference(KEY_PREFERENCE)
            .filter(|n| !n.is_empty())
        {
            Some(name) => {
                let text = keys
                    .load(&name)?
                    .with_context(|| t!("local-folders-key-missing"))?;
                unhex(&text).with_context(|| t!("local-folders-key-missing"))?
            }
            None if create => {
                let key: Key = Zeroizing::new(rand::random());
                let name = format!("local-folders-key:{}", uuid::Uuid::new_v4());
                let text = hex(&*key);
                keys.save(&name, &text)
                    .with_context(|| t!("local-folders-key-not-saved"))?;
                // Files may come to depend on it alone: read back first.
                let back = keys.load(&name)?;
                if back.as_deref().map(|s| s.as_str()) != Some(text.as_str()) {
                    let _ = keys.delete(&name);
                    bail!(t!("local-folders-key-not-saved"));
                }
                self.store.set_preference(KEY_PREFERENCE, &name)?;
                key
            }
            None => return Ok(None),
        };
        let mut cache = KEYS.lock().unwrap_or_else(|e| e.into_inner());
        cache.retain(|(p, _)| *p != store_path);
        cache.push((store_path, key.clone()));
        Ok(Some(key))
    }

    /// Whether new files are sealed (unless their mail asks for it): while
    /// the database is encrypted.
    pub(super) fn local_seals(&self) -> bool {
        self.store.encrypted()
    }

    /// `raw` as written to a file: sealed while the database is encrypted
    /// or `zero_access` says it must be, else as it is.
    pub(super) fn local_bytes(&self, raw: &[u8], zero_access: bool) -> Result<Vec<u8>> {
        if !zero_access && !self.local_seals() {
            return Ok(raw.to_vec());
        }
        let key = self.local_key(true)?.context("key")?;
        seal_with(&key, if zero_access { ZERO_ACCESS } else { 0 }, raw)
    }

    /// A file's contents, opened where sealed, with whether it must stay
    /// sealed (`ZERO_ACCESS`).
    pub(super) fn local_open(&self, data: Vec<u8>) -> Result<(Vec<u8>, bool)> {
        if !is_sealed(&data) {
            return Ok((data, false));
        }
        let key = self
            .local_key(false)?
            .with_context(|| t!("local-folders-other-key"))?;
        let zero = flags(&data) & ZERO_ACCESS != 0;
        Ok((open_with(&key, &data)?, zero))
    }

    /// The file at `path` read whole, opened where sealed: at most `limit`
    /// bytes of message (an error past that).
    pub(super) fn local_read(&self, path: &Path, limit: u64) -> Result<(Vec<u8>, bool)> {
        let data = read_file(path, limit + OVERHEAD, true)?;
        let (plain, zero) = self.local_open(data)?;
        ensure!(
            plain.len() as u64 <= limit,
            t!("local-folders-message-too-large")
        );
        Ok((plain, zero))
    }

    /// An index row's data for `summary`: sealed as its file is.
    pub(super) fn row_data(&self, summary: &Summary, sealed: bool) -> Result<String> {
        let json = serde_json::to_string(summary)?;
        if !sealed {
            return Ok(json);
        }
        let key = self.local_key(true)?.context("key")?;
        let data = seal_with(&key, 0, json.as_bytes())?;
        Ok(format!(
            "{SEALED_ROW}{}",
            base64::engine::general_purpose::STANDARD.encode(data)
        ))
    }

    /// What an index row's data says, opened where sealed.
    pub(super) fn row_summary(&self, data: &str) -> Option<Summary> {
        match data.strip_prefix(SEALED_ROW) {
            None => serde_json::from_str(data).ok(),
            Some(sealed) => {
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(sealed)
                    .ok()?;
                let key = self.local_key(false).ok()??;
                let json = open_with(&key, &bytes).ok()?;
                serde_json::from_slice(&json).ok()
            }
        }
    }

    /// Whether files are still to be brought to the database's encryption.
    pub fn local_seal_pending(&self) -> bool {
        let done = self.store.preference(SEALED_PREFERENCE).as_deref() == Some("on");
        done != self.local_seals()
    }

    /// Brings up to `budget` files to the database's encryption (sealing
    /// them, or opening those that needn't stay sealed), stopping early
    /// when `stop` says so. Returns whether there is more to do. Notes once
    /// every file is as wanted; a file that couldn't be converted keeps it
    /// pending, and the first error is returned after the rest were tried.
    pub fn local_upkeep(&self, budget: usize, stop: &dyn Fn() -> bool) -> Result<bool> {
        if !self.local_seal_pending() {
            return Ok(false);
        }
        let wanted = self.local_seals();
        let root = self.local_root();
        if !real_dir(&root) {
            // Nothing there yet (or a chosen location that's gone): what's
            // made from now on is written as wanted.
            if !self.local_root_chosen() {
                self.store
                    .set_preference(SEALED_PREFERENCE, if wanted { "on" } else { "off" })?;
            }
            return Ok(false);
        }
        let mut converted = 0;
        let mut first_error = None;
        for dir in tree_dirs(&root) {
            for f in files(&dir) {
                if stop() || converted >= budget {
                    return Ok(true);
                }
                let mut head = [0u8; HEADER];
                let read = std::fs::File::open(&f.path)
                    .and_then(|mut file| std::io::Read::read(&mut file, &mut head))
                    .unwrap_or(0);
                let head = &head[..read];
                let sealed = is_sealed(head);
                let keep_sealed = flags(head) & ZERO_ACCESS != 0;
                let convert = if wanted {
                    !sealed
                } else {
                    sealed && !keep_sealed
                };
                if !convert {
                    continue;
                }
                match self.reseal(&dir, &f) {
                    Ok(()) => converted += 1,
                    Err(e) => {
                        first_error.get_or_insert(e);
                    }
                }
            }
        }
        if let Some(e) = first_error {
            return Err(e);
        }
        self.store
            .set_preference(SEALED_PREFERENCE, if wanted { "on" } else { "off" })?;
        Ok(false)
    }

    /// Writes the file `f` of the folder at `dir` again as the database's
    /// encryption wants it (beside itself, synced, then renamed over it),
    /// its index row following.
    fn reseal(&self, dir: &Path, f: &Found) -> Result<()> {
        let _tree = tree();
        let (plain, zero) = self.local_read(&f.path, crate::manage::store::MAX_SOURCE)?;
        let bytes = self.local_bytes(&plain, zero)?;
        let sealed = is_sealed(&bytes);
        make_maildir(dir)?;
        let tmp = dir.join("tmp").join(format!(
            "{}.{}.convert",
            f.unique,
            uuid::Uuid::new_v4().simple()
        ));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let written = (|| -> std::io::Result<()> {
            use std::io::Write as _;
            let mut file = options.open(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            std::fs::rename(&tmp, &f.path)
        })();
        if let Err(e) = written {
            let _ = std::fs::remove_file(&tmp);
            return Err(e).with_context(|| t!("local-folders-couldnt-write", path = dir.display()));
        }
        if let Some(parent) = f.path.parent() {
            sync_dir(parent);
        }
        let key = dir_key(dir);
        if let Some(row) = self.store.local_index_row(&key, &f.unique)?
            && let Some(summary) = self.row_summary(&row.data)
            && let Some(mut next) = row_for(&f.unique, &f.path, row.date, "")
        {
            next.data = self.row_data(&summary, sealed)?;
            self.store.update_local_index(&key, &[next], &[])?;
        }
        Ok(())
    }
}

/// Every folder directory of the tree at `root`, at most `MAX_FOLDERS`.
fn tree_dirs(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> =
        children(root).into_iter().map(|(_, d)| (d, 1)).collect();
    while let Some((dir, depth)) = stack.pop() {
        if out.len() >= MAX_FOLDERS {
            break;
        }
        if depth < MAX_DEPTH {
            stack.extend(children(&dir).into_iter().map(|(_, d)| (d, depth + 1)));
        }
        out.push(dir);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn sealed_data_opens_only_with_its_key() {
        let key = Zeroizing::new([7u8; 32]);
        let other = Zeroizing::new([8u8; 32]);
        let sealed = seal_with(&key, ZERO_ACCESS, b"Subject: hi\r\n\r\nx").unwrap();
        assert!(is_sealed(&sealed) && flags(&sealed) == ZERO_ACCESS);
        assert_eq!(sealed.len() as u64, 16 + OVERHEAD);
        assert_eq!(open_with(&key, &sealed).unwrap(), b"Subject: hi\r\n\r\nx");
        assert_eq!(
            open_with(&other, &sealed).unwrap_err().to_string(),
            t!("local-folders-other-key")
        );
        // The flags are covered: unsetting ZERO_ACCESS breaks it.
        let mut tampered = sealed.clone();
        tampered[MAGIC.len()] = 0;
        assert!(open_with(&key, &tampered).is_err());
        assert_eq!(unhex(&hex(&*key)).as_deref(), Some(&*key));
        assert!(unhex("xyz").is_none());
    }
}
