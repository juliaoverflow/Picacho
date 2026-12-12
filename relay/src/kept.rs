//! Registrations the relay keeps across restarts because it holds a
//! connection for them (`proton`, `tuta`): a JSON list in `RELAY_STATE_DIR`,
//! each entry encrypted (AES-256-GCM) under a key derived from the seal
//! key, so the file says nothing of the devices without it. Keys rotate as
//! the seal key does: entries open with the current key or an older one,
//! and are written with the current one.
use crate::seal::derive;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use std::path::{Path, PathBuf};

/// One kind of kept registrations: its file and keys.
pub struct Keeper {
    /// The current key first.
    keys: Vec<[u8; 32]>,
    path: PathBuf,
}

impl Keeper {
    /// Entries in `file` of `state_dir`, under keys derived with `label`.
    pub fn new(
        state_dir: &Path,
        file: &str,
        label: &[u8],
        seal_key: &[u8; 32],
        old_seal_keys: &[[u8; 32]],
    ) -> Self {
        Self {
            keys: std::iter::once(seal_key)
                .chain(old_seal_keys)
                .map(|k| derive(k, label))
                .collect(),
            path: state_dir.join(file),
        }
    }

    /// The entries written, still sealed; none before the first write.
    pub fn read(&self) -> Result<Vec<String>, String> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| format!("{}: not the relay's state", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(format!("{}: {e}", self.path.display())),
        }
    }

    /// An entry opened, if a configured key opens it.
    pub fn open<T: serde::de::DeserializeOwned>(&self, blob: &str) -> Option<T> {
        let bytes = B64.decode(blob).ok()?;
        if bytes.len() < 12 + 16 {
            return None;
        }
        let nonce = Nonce::from(<[u8; 12]>::try_from(&bytes[..12]).ok()?);
        self.keys.iter().find_map(|key| {
            let plain = Aes256Gcm::new_from_slice(key)
                .ok()?
                .decrypt(&nonce, &bytes[12..])
                .ok()?;
            serde_json::from_slice(&plain).ok()
        })
    }

    /// An entry sealed with the current key.
    pub fn seal<T: serde::Serialize>(&self, entry: &T) -> Option<String> {
        let mut nonce = [0u8; 12];
        aws_lc_rs::rand::fill(&mut nonce).ok()?;
        let plain = serde_json::to_vec(entry).ok()?;
        let sealed = Aes256Gcm::new_from_slice(&self.keys[0])
            .ok()?
            .encrypt(&Nonce::from(nonce), plain.as_slice())
            .ok()?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&sealed);
        Some(B64.encode(out))
    }

    /// Writes `blobs` in place of what was there: to a file readable by the
    /// relay's user only, synced, then renamed over the old one.
    pub fn write(&self, blobs: &[String]) -> Result<(), String> {
        let json = serde_json::to_string(blobs).expect("JSON of strings");
        let temporary = self.path.with_extension("json.new");
        let written = (|| {
            use std::io::Write as _;
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let mut file = options.open(&temporary)?;
            file.write_all(json.as_bytes())?;
            file.sync_all()?;
            std::fs::rename(&temporary, &self.path)
        })();
        written.map_err(|e| format!("{}: {e}", self.path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_open_with_the_keys_they_were_sealed_with() {
        let dir = std::env::temp_dir().join(format!("relay-kept-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let old = Keeper::new(&dir, "k.json", b"label", &[1; 32], &[]);
        let blob = old.seal(&vec!["secret".to_owned()]).unwrap();
        assert!(!blob.contains("secret"));
        old.write(std::slice::from_ref(&blob)).unwrap();
        // Rotated: the old key still opens what it sealed.
        let rotated = Keeper::new(&dir, "k.json", b"label", &[2; 32], &[[1; 32]]);
        let read = rotated.read().unwrap();
        assert_eq!(rotated.open::<Vec<String>>(&read[0]).unwrap(), ["secret"]);
        // Another label (another kind's file) doesn't.
        let other = Keeper::new(&dir, "k.json", b"other", &[1; 32], &[]);
        assert!(other.open::<Vec<String>>(&blob).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }
}
