//! The answers given to idempotency keys again (`Replays`), and what a
//! key is compared by (`digest`). Answered keys are kept in the store too
//! (`automation_replays`, `replay_store.rs`), so a retry that reaches
//! another process (the window after the command line answered itself, or
//! Picacho started again) still isn't done twice.
use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// The SHA-256 of `request` as written, with how it's answered: what an
/// idempotency key is compared by.
pub(super) fn digest(request: &Request, non_interactive: bool) -> [u8; 32] {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    hasher.update(serde_json::to_vec(request).unwrap_or_default());
    hasher.update([u8::from(non_interactive)]);
    hasher.finalize().into()
}

/// The answers given to idempotency keys, in this process: at most
/// `MAX_REPLAYS`, each for `REPLAY_FOR`, and in the store given to
/// `begin_in`. Answers that say the change wasn't made (`Reply::Failed`)
/// aren't kept, so asking again tries again. Whether a key is still being
/// answered is known to this process alone: only one Picacho answers a
/// data directory at a time.
pub struct Replays {
    entries: Mutex<HashMap<String, Replay>>,
}

pub(super) struct Replay {
    digest: [u8; 32],
    at: Instant,
    /// `None` while the first request is still being answered.
    reply: Option<Reply>,
}

/// What `Replays::begin` found.
pub enum Begun<'a> {
    /// A new key: do it, then `Pending::finish`.
    Fresh(Pending<'a>),
    /// Done before: its answer.
    Replay(Reply),
    /// The first request with the key is still being answered.
    InProgress,
    /// The key was given with another request.
    Reused,
    /// The store couldn't say whether the key was answered before: not
    /// done, rather than perhaps done twice.
    Unknown(String),
}

/// A key being answered: forgotten if dropped unfinished (the request
/// panicked), so asking again tries again.
pub struct Pending<'a> {
    replays: &'a Replays,
    /// Where the answer is kept beyond this process.
    store: Option<&'a Store>,
    key: String,
    digest: [u8; 32],
    /// When it began, in Unix seconds.
    unix: i64,
    finished: bool,
}

impl Pending<'_> {
    /// Keeps `reply` for the key, unless it says nothing was done: in the
    /// store first, so no other process does it again once this one's
    /// answer is out.
    pub fn finish(mut self, reply: &Reply) {
        self.finished = true;
        let failed = matches!(reply, Reply::Failed { .. });
        if !failed
            && let Some(store) = self.store
            && let Ok(json) = serde_json::to_string(reply)
            && json.len() <= MAX_KEPT_REPLAY
        {
            let expires = self.unix.saturating_add(REPLAY_FOR.as_secs() as i64);
            if let Err(e) = store.save_replay(&self.key, &self.digest, self.unix, expires, &json) {
                eprintln!("Picacho: couldn't keep an idempotency key's answer: {e:#}");
            }
        }
        let mut entries = self.replays.lock();
        if failed {
            entries.remove(&self.key);
        } else if let Some(entry) = entries.get_mut(&self.key) {
            entry.reply = Some(reply.clone());
        }
    }
}

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        if !self.finished {
            self.replays.lock().remove(&self.key);
        }
    }
}

impl Default for Replays {
    fn default() -> Self {
        Self::new()
    }
}

impl Replays {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// The process's: the one host answering here uses it.
    pub(super) fn global() -> &'static Replays {
        static REPLAYS: std::sync::OnceLock<Replays> = std::sync::OnceLock::new();
        REPLAYS.get_or_init(Replays::new)
    }

    pub(super) fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Replay>> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Starts answering `key` for a request of `digest` at `now`, or says
    /// why not, in this process alone.
    #[cfg(test)]
    pub fn begin(&self, key: &str, digest: [u8; 32], now: Instant) -> Begun<'_> {
        self.begin_in(None, key, digest, (now, 0))
    }

    /// Starts answering `key` for a request of `digest` at `now` (the
    /// process's clock, and Unix seconds), or says why not: from what this
    /// process remembers, else from what `store` kept.
    pub fn begin_in<'a>(
        &'a self,
        store: Option<&'a Store>,
        key: &str,
        digest: [u8; 32],
        (now, unix): (Instant, i64),
    ) -> Begun<'a> {
        let mut entries = self.lock();
        entries.retain(|_, e| now.saturating_duration_since(e.at) < REPLAY_FOR);
        if let Some(entry) = entries.get(key) {
            return match (&entry.reply, entry.digest == digest) {
                (_, false) => Begun::Reused,
                (Some(reply), true) => Begun::Replay(reply.clone()),
                (None, true) => Begun::InProgress,
            };
        }
        // Held while the store is asked, so two requests with the key
        // can't both find nothing there.
        if let Some(store) = store {
            match store.replay_entry(key, unix) {
                Ok(None) => {}
                Ok(Some((kept, _))) if kept[..] != digest[..] => return Begun::Reused,
                Ok(Some((_, json))) => {
                    return match serde_json::from_str::<Reply>(&json) {
                        Ok(reply) => Begun::Replay(reply),
                        // Kept by a newer Picacho, in words this one
                        // doesn't know: done, so not done again.
                        Err(e) => Begun::Unknown(format!("{e:#}")),
                    };
                }
                Err(e) => return Begun::Unknown(format!("{e:#}")),
            }
        }
        if entries.len() >= MAX_REPLAYS {
            // The oldest answered key goes; keys being answered stay (at
            // most a few: the socket answers four requests at once).
            let oldest = entries
                .iter()
                .filter(|(_, e)| e.reply.is_some())
                .min_by_key(|(_, e)| e.at)
                .map(|(k, _)| k.clone());
            match oldest {
                Some(oldest) => {
                    entries.remove(&oldest);
                }
                None => return Begun::InProgress,
            }
        }
        entries.insert(
            key.to_owned(),
            Replay {
                digest,
                at: now,
                reply: None,
            },
        );
        Begun::Fresh(Pending {
            replays: self,
            store,
            key: key.to_owned(),
            digest,
            unix,
            finished: false,
        })
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.lock().len()
    }
}
