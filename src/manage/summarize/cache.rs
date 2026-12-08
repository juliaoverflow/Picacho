//! Summaries kept, so mail is summarized once per model and language.
//!
//! A summary is kept under a `Key`: what was summarized (`Subject`: a
//! message by its Message-ID, a thread by its id and its latest message's
//! Message-ID, a digest by its day and latest Message-ID, each in its
//! account), who summarized it and the version of the model they ran
//! (`super::model_version`: Qwen3's file, the system's model's version),
//! the language it is written in, and `prompt::VERSION`. With it goes a
//! `fingerprint` of the text the model read, checked on reading: a message
//! whose text changed (downloaded in full, or another message claiming its
//! Message-ID) is summarized again rather than shown another's summary.
//!
//! While a long thread is summarized chunk by chunk, each chunk's summary
//! is kept too (`Key::part`, with a `part_fingerprint` of the chunk), so a
//! summary stopped part way (the person stopped it, or the system ended
//! a background pass) goes on from the next chunk; they go once the
//! thread's summary is written (`remove`).
//!
//! Where it is kept:
//! - Summaries of mail that may reach the disk go in the store's
//!   `summaries` table (`store_summaries.rs`), bounded and least recently
//!   used first out.
//! - Summaries of encrypted mail (`super::memory_only`) only ever go in
//!   memory (`MEMORY_ENTRIES` at most, least recently used out), and are
//!   never read from or written to the disk, whatever the disk holds.
use super::Service;
use super::prompt::{Kind, VERSION};
use super::text::Prepared;
use crate::manage::model::Mail;
use crate::manage::store::Store;
use anyhow::Result;
use chrono::NaiveDate;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Mutex;

/// Summaries kept in memory at most.
pub const MEMORY_ENTRIES: usize = 256;

/// What a summary is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    kind: Kind,
    account: String,
    /// The message's Message-ID, the thread's id or the digest's day.
    id: String,
    /// The latest message's Message-ID (a thread's, a digest's).
    latest: String,
}

/// A message's Message-ID, or its id in the store where it has none.
fn message_key(mail: &Mail) -> String {
    let message_id = mail.message_id.trim();
    if message_id.is_empty() {
        format!("id:{}", mail.id)
    } else {
        message_id.to_owned()
    }
}

impl Subject {
    /// `mail`, by its Message-ID.
    pub fn message(mail: &Mail) -> Subject {
        Subject {
            kind: Kind::Message,
            account: mail.account.to_string(),
            id: message_key(mail),
            latest: String::new(),
        }
    }

    /// A thread's `mails`, by its id (the server's thread id, else its
    /// first message's Message-ID) and its latest message's Message-ID;
    /// `None` for no mail.
    pub fn thread(mails: &[Mail]) -> Option<Subject> {
        Self::thread_of(&mails.iter().collect::<Vec<_>>())
    }

    /// `thread`, of messages held elsewhere.
    pub fn thread_of(mails: &[&Mail]) -> Option<Subject> {
        let first = mails.iter().min_by_key(|m| m.date)?;
        let latest = mails.iter().max_by_key(|m| m.date)?;
        let id = mails
            .iter()
            .map(|m| m.thread_id())
            .find(|t| !t.is_empty())
            .map(|t| format!("thread:{t}"))
            .unwrap_or_else(|| message_key(first));
        Some(Subject {
            kind: Kind::Thread,
            account: latest.account.to_string(),
            id,
            latest: message_key(latest),
        })
    }

    /// The digest of `day` in `scope` (an account's id, or "" for every
    /// account), whose latest message is `latest`.
    pub fn digest(scope: &str, day: NaiveDate, latest: &Mail) -> Subject {
        Subject {
            kind: Kind::Digest,
            account: scope.to_owned(),
            id: day.format("%Y-%m-%d").to_string(),
            latest: message_key(latest),
        }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn account(&self) -> &str {
        &self.account
    }
}

/// Where a summary is kept: a digest of its subject, the service and its
/// model's version, the language and `prompt::VERSION`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key([u8; 32]);

impl Key {
    pub fn new(subject: &Subject, service: Service, version: &str, language: &str) -> Key {
        let mut hash = Sha256::new();
        // Each part with its length, so no two lists of parts run together
        // into the same bytes.
        for part in [
            "picacho-summary",
            &VERSION.to_string(),
            subject.kind.id(),
            &subject.account,
            &subject.id,
            &subject.latest,
            service.id(),
            version,
            language,
        ] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part.as_bytes());
        }
        Key(hash.finalize().into())
    }

    /// Where the summary of chunk `part` of `of` is kept while `subject`'s
    /// summary is written by `service` running `version`, in `language`.
    pub fn part(
        subject: &Subject,
        service: Service,
        version: &str,
        language: &str,
        part: usize,
        of: usize,
    ) -> Key {
        let mut hash = Sha256::new();
        for part in [
            "picacho-summary-part",
            &VERSION.to_string(),
            subject.kind.id(),
            &subject.account,
            &subject.id,
            &subject.latest,
            service.id(),
            version,
            language,
            &part.to_string(),
            &of.to_string(),
        ] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part.as_bytes());
        }
        Key(hash.finalize().into())
    }

    /// Where the daily digest's line `part` ("item", "overview") of what
    /// had `fingerprint` (`part_fingerprint` of what the model read) is
    /// kept, written by `service` running `version`, in `language`: a
    /// thread's line is written once, whichever digests it's in.
    pub fn digest_part(
        part: &str,
        fingerprint: &[u8; 32],
        service: Service,
        version: &str,
        language: &str,
    ) -> Key {
        let mut hash = Sha256::new();
        for piece in [
            "picacho-digest-part",
            &VERSION.to_string(),
            part,
            service.id(),
            version,
            language,
        ] {
            hash.update((piece.len() as u64).to_le_bytes());
            hash.update(piece.as_bytes());
        }
        hash.update(fingerprint);
        Key(hash.finalize().into())
    }

    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// A digest of what the model reads of `prepared`.
pub fn fingerprint(prepared: &Prepared) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update((prepared.left_out as u64).to_le_bytes());
    for chunk in &prepared.chunks {
        hash.update((chunk.len() as u64).to_le_bytes());
        hash.update(chunk.as_bytes());
    }
    hash.finalize().into()
}

/// A digest of one chunk the model reads (`Key::part`'s).
pub fn part_fingerprint(chunk: &str) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"part");
    hash.update((chunk.len() as u64).to_le_bytes());
    hash.update(chunk.as_bytes());
    hash.finalize().into()
}

/// A summary in memory: what it summarized, who wrote it, the summary,
/// and when it was last used (`Memory::tick`).
struct Remembered {
    fingerprint: [u8; 32],
    service: Service,
    summary: String,
    used: u64,
}

#[derive(Default)]
struct Memory {
    entries: HashMap<Key, Remembered>,
    tick: u64,
}

static MEMORY: Mutex<Option<Memory>> = Mutex::new(None);

fn memory<T>(f: impl FnOnce(&mut Memory) -> T) -> T {
    let mut guard = MEMORY.lock().unwrap_or_else(|e| e.into_inner());
    f(guard.get_or_insert_with(Memory::default))
}

/// The summary kept under `key` of mail that had `fingerprint`, and who
/// wrote it: from memory, then (unless `memory_only`) the disk.
pub fn get(
    store: &Store,
    key: &Key,
    fingerprint: &[u8; 32],
    memory_only: bool,
) -> Option<(String, Service)> {
    let remembered = memory(|m| {
        m.tick += 1;
        let tick = m.tick;
        let entry = m.entries.get_mut(key)?;
        if entry.fingerprint != *fingerprint {
            return None;
        }
        entry.used = tick;
        Some((entry.summary.clone(), entry.service))
    });
    if remembered.is_some() || memory_only {
        return remembered;
    }
    match store.cached_summary(key.bytes(), fingerprint) {
        Ok(Some((summary, service))) => Some((summary, Service::from_id(&service)?)),
        Ok(None) => None,
        Err(e) => {
            eprintln!("Picacho: couldn't read a kept summary: {e:#}");
            None
        }
    }
}

/// What is kept under `key`, whatever it summarized: its summary, who
/// wrote it, and whether it is kept in memory only (encrypted mail's). For
/// the daily digest, which combines threads' summaries without reading
/// their mail again; the key itself names the thread's latest message.
pub fn peek(store: &Store, key: &Key) -> Option<(String, Service, bool)> {
    let remembered = memory(|m| {
        m.tick += 1;
        let tick = m.tick;
        let entry = m.entries.get_mut(key)?;
        entry.used = tick;
        Some((entry.summary.clone(), entry.service))
    });
    if let Some((summary, service)) = remembered {
        return Some((summary, service, true));
    }
    match store.kept_summary(key.bytes()) {
        Ok(Some((summary, service))) => Some((summary, Service::from_id(&service)?, false)),
        Ok(None) => None,
        Err(e) => {
            eprintln!("Picacho: couldn't read a kept summary: {e:#}");
            None
        }
    }
}

/// The summary kept under `key` of mail that had `fingerprint`, who wrote
/// it, and whether it is kept in memory only (encrypted mail's): `get`,
/// saying where it was found, for a reader that must never give what is
/// kept in memory only.
pub fn find(store: &Store, key: &Key, fingerprint: &[u8; 32]) -> Option<(String, Service, bool)> {
    let remembered = memory(|m| {
        let entry = m.entries.get(key)?;
        (entry.fingerprint == *fingerprint).then(|| (entry.summary.clone(), entry.service))
    });
    if let Some((summary, service)) = remembered {
        return Some((summary, service, true));
    }
    match store.cached_summary(key.bytes(), fingerprint) {
        Ok(Some((summary, service))) => Some((summary, Service::from_id(&service)?, false)),
        Ok(None) => None,
        Err(e) => {
            eprintln!("Picacho: couldn't read a kept summary: {e:#}");
            None
        }
    }
}

/// Whether anything is kept under `key`, in memory or on disk, whatever
/// it summarized: a look before the mail is read (`get` then checks it).
pub fn contains(store: &Store, key: &Key) -> bool {
    memory(|m| m.entries.contains_key(key)) || store.has_summary(key.bytes()).unwrap_or(false)
}

/// Keeps `summary`, by `service`, of `subject`'s mail that had
/// `fingerprint`: in memory only where `memory_only`, else on disk.
pub fn put(
    store: &Store,
    subject: &Subject,
    key: &Key,
    fingerprint: &[u8; 32],
    service: Service,
    summary: &str,
    memory_only: bool,
) -> Result<()> {
    put_keyed(
        store,
        &subject.account,
        key,
        fingerprint,
        service,
        summary,
        memory_only,
    )
}

/// `put`, for what isn't a `Subject`'s summary (the daily digest's lines),
/// kept with `account` (whose removal forgets it; "" for every account).
pub fn put_keyed(
    store: &Store,
    account: &str,
    key: &Key,
    fingerprint: &[u8; 32],
    service: Service,
    summary: &str,
    memory_only: bool,
) -> Result<()> {
    if !memory_only {
        // A summary once in memory (the mail was encrypted then) is
        // replaced by this one there too.
        memory(|m| m.entries.remove(key));
        return store.keep_summary(key.bytes(), account, fingerprint, service.id(), summary);
    }
    memory(|m| {
        m.tick += 1;
        let used = m.tick;
        if m.entries.len() >= MEMORY_ENTRIES && !m.entries.contains_key(key) {
            let oldest = m
                .entries
                .iter()
                .min_by_key(|(_, e)| e.used)
                .map(|(k, _)| *k);
            if let Some(oldest) = oldest {
                m.entries.remove(&oldest);
            }
        }
        m.entries.insert(
            *key,
            Remembered {
                fingerprint: *fingerprint,
                service,
                summary: summary.to_owned(),
                used,
            },
        );
    });
    Ok(())
}

/// Forgets what is kept under `keys`: in memory, and (unless
/// `memory_only`) on disk.
pub fn remove(store: &Store, keys: &[Key], memory_only: bool) -> Result<()> {
    if keys.is_empty() {
        return Ok(());
    }
    memory(|m| {
        for key in keys {
            m.entries.remove(key);
        }
    });
    if memory_only {
        return Ok(());
    }
    let bytes: Vec<[u8; 32]> = keys.iter().map(|k| k.0).collect();
    store.forget_summary_keys(&bytes)
}

/// Forgets the summaries kept in memory (those of encrypted mail).
pub fn forget_memory() {
    *MEMORY.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Forgets every summary kept, in memory and on disk, and the digests
/// made of them.
pub fn forget(store: &Store) -> Result<()> {
    forget_memory();
    // Digests made of them too (the store's go with its summaries).
    super::digest::forget_memory();
    store.forget_summaries(None)
}

/// Summaries kept in memory now.
pub fn remembered() -> usize {
    memory(|m| m.entries.len())
}

#[cfg(test)]
#[path = "cache_tests.rs"]
pub(crate) mod tests;
