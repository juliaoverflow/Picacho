//! Gmail's push notifications. Gmail pushes only to a Cloud Pub/Sub topic
//! of the Google Cloud project whose OAuth client watches the mailbox
//! (`users.watch`), and its notifications say only which address changed
//! (`emailAddress`, `historyId`). So unlike the rest of the relay, this
//! keeps state: for each address, the endpoints registered for it, kept
//! until they expire (`LIFETIME` after their last registration; the app
//! registers again every few hours). A Pub/Sub push subscription posts to
//! `/v1/gmail` with the relay's secret, and each endpoint for the address
//! gets a bare "check the account".
//!
//! What's kept says nothing readable: addresses only as an HMAC under a
//! key derived from the relay's seal key, endpoints sealed as they are in
//! their URLs. With `RELAY_STATE_DIR`, it's written to `gmail.json` there
//! (a moment after it changes) and read at start; otherwise it lasts until
//! the relay stops. One relay instance serves Gmail's pushes.
use crate::seal::derive;
use base64::Engine as _;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// How long an endpoint is kept after it was last registered: Gmail's
/// watch lasts seven days; the app registers again long before.
pub const LIFETIME: u64 = 8 * 24 * 3600;
/// Endpoints kept per address (an address on several devices).
const MOST_PER_ACCOUNT: usize = 16;
/// Addresses kept at most.
const MOST_ACCOUNTS: usize = 500_000;
/// The longest address taken (RFC 5321's path limit).
pub const MAX_ADDRESS: usize = 254;
/// The largest Pub/Sub push read.
pub const MAX_PUSH: usize = 64 * 1024;

type Key = [u8; 32];

/// One endpoint kept for an address: its sealed token, and when it's
/// dropped (Unix seconds).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Entry {
    token: String,
    expires: u64,
}

/// Whether `address` looks like an email address worth keeping.
pub fn valid_address(address: &str) -> bool {
    let address = address.trim();
    (3..=MAX_ADDRESS).contains(&address.len())
        && address.contains('@')
        && !address.starts_with('@')
        && !address.ends_with('@')
        && address.bytes().all(|b| b.is_ascii_graphic())
}

/// The address a Pub/Sub push names: its message's `data`, base64 JSON
/// with `emailAddress`.
pub fn address_of(push: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(push).ok()?;
    let data = v["message"]["data"].as_str()?;
    let data = base64::engine::general_purpose::STANDARD
        .decode(data)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(data))
        .ok()?;
    let note: serde_json::Value = serde_json::from_slice(&data).ok()?;
    let address = note["emailAddress"].as_str()?;
    valid_address(address).then(|| address.trim().to_ascii_lowercase())
}

/// The relay's Gmail settings and what it keeps.
pub struct Gmail {
    /// The Pub/Sub topic apps have Gmail push to
    /// (`projects/<project>/topics/<topic>`).
    pub topic: String,
    /// What the push subscription's URL carries (`?secret=`).
    secret: String,
    /// The keys addresses are kept under: the current seal key's first,
    /// then older ones' (so rotating keeps what was registered).
    keys: Vec<Key>,
    kept: Mutex<HashMap<Key, Vec<Entry>>>,
    path: Option<PathBuf>,
    dirty: AtomicBool,
}

impl Gmail {
    pub fn new(
        topic: String,
        secret: String,
        seal_key: &[u8; 32],
        old_seal_keys: &[[u8; 32]],
        state_dir: Option<PathBuf>,
    ) -> Result<Self, String> {
        let keys = std::iter::once(seal_key)
            .chain(old_seal_keys)
            .map(|k| derive(k, b"picacho-push-relay gmail address key"))
            .collect();
        let path = state_dir.map(|d| d.join("gmail.json"));
        let kept = match &path {
            Some(p) => match std::fs::read(p) {
                Ok(bytes) => read_state(&bytes)
                    .ok_or_else(|| format!("{}: not the relay's Gmail state", p.display()))?,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => HashMap::new(),
                Err(e) => return Err(format!("{}: {e}", p.display())),
            },
            None => HashMap::new(),
        };
        Ok(Self {
            topic,
            secret,
            keys,
            kept: Mutex::new(kept),
            path,
            dirty: AtomicBool::new(false),
        })
    }

    /// Whether `given` is the push subscription's secret (in constant time).
    pub fn secret_matches(&self, given: &str) -> bool {
        let (a, b) = (given.as_bytes(), self.secret.as_bytes());
        a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }

    fn key_under(key: &Key, address: &str) -> Key {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any length");
        mac.update(address.trim().to_ascii_lowercase().as_bytes());
        mac.finalize().into_bytes().into()
    }

    /// Keeps `token` for `address` until `LIFETIME` from `now`. `false`
    /// when there's no room for another address.
    pub fn add(&self, address: &str, token: &str, now: u64) -> bool {
        let key = Self::key_under(&self.keys[0], address);
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        if !kept.contains_key(&key) && kept.len() >= MOST_ACCOUNTS {
            prune(&mut kept, now);
            if kept.len() >= MOST_ACCOUNTS {
                return false;
            }
        }
        let entries = kept.entry(key).or_default();
        entries.retain(|e| e.token != token && e.expires > now);
        entries.push(Entry {
            token: token.to_owned(),
            expires: now + LIFETIME,
        });
        if entries.len() > MOST_PER_ACCOUNT {
            entries.sort_by_key(|e| std::cmp::Reverse(e.expires));
            entries.truncate(MOST_PER_ACCOUNT);
        }
        self.dirty.store(true, Ordering::Release);
        true
    }

    /// Drops `token` for `address`.
    pub fn remove(&self, address: &str, token: &str) {
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        for key in &self.keys {
            let key = Self::key_under(key, address);
            if let Some(entries) = kept.get_mut(&key) {
                entries.retain(|e| e.token != token);
                if entries.is_empty() {
                    kept.remove(&key);
                }
                self.dirty.store(true, Ordering::Release);
            }
        }
    }

    /// The endpoints kept for `address` that haven't expired.
    pub fn endpoints(&self, address: &str, now: u64) -> Vec<String> {
        let kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let mut out: Vec<String> = Vec::new();
        for key in &self.keys {
            if let Some(entries) = kept.get(&Self::key_under(key, address)) {
                for e in entries.iter().filter(|e| e.expires > now) {
                    if !out.contains(&e.token) {
                        out.push(e.token.clone());
                    }
                }
            }
        }
        out
    }

    /// Writes what's kept, if it changed (and there's somewhere to), with
    /// what expired dropped.
    pub fn save(&self, now: u64) -> Result<(), String> {
        let Some(path) = &self.path else {
            // Nothing written, but what expired still goes.
            prune(
                &mut self.kept.lock().unwrap_or_else(|e| e.into_inner()),
                now,
            );
            return Ok(());
        };
        if !self.dirty.swap(false, Ordering::AcqRel) {
            return Ok(());
        }
        // A copy taken under the lock; written out without it, so
        // registrations and pushes don't wait for the JSON.
        let snapshot = {
            let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
            prune(&mut kept, now);
            kept.clone()
        };
        let temporary = path.with_extension("json.new");
        let written = (|| {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let file = options.open(&temporary)?;
            // Written as it's made, not built whole in memory first.
            let mut out = std::io::BufWriter::new(file);
            write_state(&snapshot, &mut out)?;
            let file = out
                .into_inner()
                .map_err(std::io::IntoInnerError::into_error)?;
            file.sync_all()?;
            std::fs::rename(&temporary, path)
        })();
        drop(snapshot);
        written.map_err(|e| {
            self.dirty.store(true, Ordering::Release);
            format!("{}: {e}", path.display())
        })
    }
}

fn prune(kept: &mut HashMap<Key, Vec<Entry>>, now: u64) {
    kept.retain(|_, entries| {
        entries.retain(|e| e.expires > now);
        !entries.is_empty()
    });
}

#[derive(serde::Serialize, serde::Deserialize)]
struct State {
    v: u8,
    accounts: HashMap<String, Vec<Entry>>,
}

/// Writes `kept` as `State` to `out`, from borrows: no copy of the entries,
/// nor the whole JSON, held at once.
fn write_state(kept: &HashMap<Key, Vec<Entry>>, out: impl std::io::Write) -> std::io::Result<()> {
    struct Accounts<'a>(&'a HashMap<Key, Vec<Entry>>);
    impl serde::Serialize for Accounts<'_> {
        fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.collect_map(self.0.iter().map(|(k, v)| {
                let hex: String = k.iter().map(|b| format!("{b:02x}")).collect();
                (hex, v)
            }))
        }
    }
    #[derive(serde::Serialize)]
    struct StateRef<'a> {
        v: u8,
        accounts: Accounts<'a>,
    }
    serde_json::to_writer(
        out,
        &StateRef {
            v: 1,
            accounts: Accounts(kept),
        },
    )
    .map_err(std::io::Error::other)
}

fn read_state(bytes: &[u8]) -> Option<HashMap<Key, Vec<Entry>>> {
    let state: State = serde_json::from_slice(bytes).ok()?;
    if state.v != 1 {
        return None;
    }
    state
        .accounts
        .into_iter()
        .map(|(k, v)| {
            if k.len() != 64 {
                return None;
            }
            let mut key = [0u8; 32];
            for (i, byte) in key.iter_mut().enumerate() {
                *byte = u8::from_str_radix(k.get(i * 2..i * 2 + 2)?, 16).ok()?;
            }
            Some((key, v))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gmail(dir: Option<PathBuf>) -> Gmail {
        Gmail::new(
            "projects/p/topics/gmail".into(),
            "s3cret-s3cret-s3cret".into(),
            &[1; 32],
            &[],
            dir,
        )
        .unwrap()
    }

    #[test]
    fn endpoints_are_kept_by_address_until_they_expire() {
        let g = gmail(None);
        assert!(g.add("Someone@Gmail.com", "t1", 100));
        assert!(g.add("someone@gmail.com ", "t2", 200));
        // Registering again extends, doesn't add.
        assert!(g.add("someone@gmail.com", "t1", 300));
        let mut found = g.endpoints("SOMEONE@gmail.com", 400);
        found.sort();
        assert_eq!(found, ["t1", "t2"]);
        assert_eq!(g.endpoints("other@gmail.com", 400), Vec::<String>::new());
        assert_eq!(g.endpoints("someone@gmail.com", 200 + LIFETIME), ["t1"]);
        g.remove("someone@gmail.com", "t1");
        assert_eq!(g.endpoints("someone@gmail.com", 400), ["t2"]);
        for i in 0..(MOST_PER_ACCOUNT + 4) {
            g.add("many@gmail.com", &format!("m{i}"), 1000 + i as u64);
        }
        let many = g.endpoints("many@gmail.com", 2000);
        assert_eq!(many.len(), MOST_PER_ACCOUNT);
        assert!(!many.contains(&"m0".to_owned()));
        assert!(g.secret_matches("s3cret-s3cret-s3cret"));
        assert!(!g.secret_matches("s3cret-s3cret-s3creT"));
        assert!(!g.secret_matches(""));
    }

    #[test]
    fn whats_kept_survives_a_restart_and_says_nothing() {
        let dir = std::env::temp_dir().join(format!("relay-gmail-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let g = gmail(Some(dir.clone()));
        g.add("someone@gmail.com", "sealed-token", 100);
        g.save(100).unwrap();
        let text = std::fs::read_to_string(dir.join("gmail.json")).unwrap();
        assert!(!text.contains("someone") && !text.contains("gmail.com"));
        let again = gmail(Some(dir.clone()));
        assert_eq!(again.endpoints("someone@gmail.com", 200), ["sealed-token"]);
        // A rotated seal key still finds it.
        let rotated = Gmail::new(
            "t".into(),
            "s".into(),
            &[2; 32],
            &[[1; 32]],
            Some(dir.clone()),
        )
        .unwrap();
        assert_eq!(
            rotated.endpoints("someone@gmail.com", 200),
            ["sealed-token"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn pubsub_pushes_are_read() {
        let data = base64::engine::general_purpose::STANDARD
            .encode(r#"{"emailAddress":"User@Gmail.com","historyId":9876543210}"#);
        let push = serde_json::json!({
            "message": { "data": data, "messageId": "1", "publishTime": "2026-12-03T00:00:00Z" },
            "subscription": "projects/p/subscriptions/relay",
        });
        assert_eq!(
            address_of(push.to_string().as_bytes()).as_deref(),
            Some("user@gmail.com")
        );
        assert_eq!(address_of(b"{}"), None);
        assert_eq!(address_of(br#"{"message":{"data":"!!"}}"#), None);
        assert!(valid_address("a@b.c"));
        assert!(!valid_address("no-at-sign"));
        assert!(!valid_address("a b@c.d"));
    }
}
