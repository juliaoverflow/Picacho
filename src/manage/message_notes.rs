//! The person's own notes on single messages, for every kind of account:
//! a line or a few beside a message in the reader ("call back Tuesday"),
//! never sent to anyone.
//!
//! A note is kept on this computer by the message's Message-ID (`key`),
//! so it follows the message from folder to folder, and is shared with the
//! account's other computers through its own server as a list (`shared`):
//! a private annotation on the inbox where an IMAP server has METADATA,
//! and otherwise a note in Picacho's folder (the Gmail and Microsoft APIs,
//! Exchange, JMAP, Proton, zero-access Pinal Mail, IMAP without METADATA).
//! POP3 accounts, and messages kept in Local Folders, have no server to
//! share through: their notes stay on this computer. Sharing can be turned
//! off, keeping every note on this computer alone (`set_message_notes_shared`).
//!
//! Where an IMAP server keeps notes on messages itself (ANNOTATE, RFC
//! 5257), the note is that annotation, which other mail apps see too: read
//! from the server as the message is opened (and kept here to show while
//! it can't be reached), and written there. A note written while that
//! server can't be reached goes in the shared list meanwhile (an empty one
//! saying the note was removed), and reaches the annotation the next time
//! the message is opened.
use super::shared::{GONE_FOR_MS, Gone, ListKind, Stampable, Stamped, now_ms};
use super::*;

/// The longest note, in octets: a few paragraphs.
pub const MAX_NOTE_BYTES: usize = 8 * 1024;
/// The most an account's notes may take together (octets of keys and
/// text): written out as the shared list (in ASCII, up to three times
/// that), they stay inside the longest list read (`shared::MAX_LIST`).
const MOST_NOTES_BYTES: usize = 2 * 1024 * 1024;
/// The longest note read from a server's own annotation: what another
/// app wrote may be longer than Picacho's own.
const MAX_SERVER_NOTE: usize = 64 * 1024;
/// The longest key: a Message-ID is at most a header line.
const MAX_KEY: usize = 998;
/// Where the list is kept on servers with METADATA.
const ENTRY: &str = "/private/vendor/tech.pinal.picacho/message-notes";
/// The preference turning sharing off ("0").
const SHARED: &str = "message_notes_shared";

/// Held while the list here is read, merged and written back.
static NOTES: Mutex<()> = Mutex::new(());

/// A message's note, as shared.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MessageNote {
    /// The message's key (`note_key`): its Message-ID.
    pub message_id: String,
    /// The note; empty where it was removed while the annotation it
    /// belongs in couldn't be written (ANNOTATE).
    pub text: String,
    /// When it last changed, on any computer (milliseconds since the epoch).
    #[serde(default)]
    pub changed: i64,
}

impl Stampable for MessageNote {
    fn key(&self) -> &str {
        &self.message_id
    }
    fn changed(&self) -> i64 {
        self.changed
    }
}

fn state_key(account: &str) -> String {
    format!("message_notes_synced:{account}")
}
fn annotate_key(account: &str) -> String {
    format!("message_notes_annotate:{account}")
}
/// `text` no longer than `most` octets, cut at a character.
fn bounded(text: &str, most: usize) -> String {
    let mut at = text.len().min(most);
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    text[..at].to_owned()
}
/// Whether a key and note read from another computer can be kept.
fn sound(key: &str, text: &str) -> bool {
    !key.is_empty() && key.len() <= MAX_KEY && text.len() <= MAX_NOTE_BYTES
}
fn load_list(b: &Backend, account: &str) -> Stamped<MessageNote> {
    let mut list = Stamped {
        entries: b
            .store
            .message_note_entries(account)
            .into_iter()
            .map(|(message_id, text, changed)| MessageNote {
                message_id,
                text,
                changed,
            })
            .collect(),
        gone: b
            .store
            .message_notes_gone(account)
            .into_iter()
            .map(|(message_id, at)| Gone { message_id, at })
            .collect(),
    };
    list.normalize();
    list
}
fn store_list(b: &Backend, account: &str, list: &Stamped<MessageNote>) -> Result<()> {
    let entries: Vec<(String, String, i64)> = list
        .entries
        .iter()
        .filter(|n| sound(&n.message_id, &n.text))
        .map(|n| (n.message_id.clone(), n.text.clone(), n.changed))
        .collect();
    let gone: Vec<(String, i64)> = list
        .gone
        .iter()
        .filter(|g| sound(&g.message_id, ""))
        .map(|g| (g.message_id.clone(), g.at))
        .collect();
    b.store.replace_message_notes(account, &entries, &gone)
}
/// Refuses a list from another computer that's no list of notes.
fn check_list(_: &Backend, list: &Stamped<MessageNote>) -> Result<()> {
    ensure!(
        list.entries.iter().all(|n| sound(&n.message_id, &n.text)),
        t!("manage-message-notes-the-shared-notes-cant-be-read")
    );
    Ok(())
}

/// The notes on an account's messages, as they're shared (`shared`).
pub(crate) static MESSAGE_NOTES_LIST: ListKind<MessageNote> = ListKind {
    note: "message-notes",
    entry: ENTRY,
    gone_entry: None,
    state_key,
    load: load_list,
    store: store_list,
    guard: &NOTES,
    always_lock: false,
    codec: None,
    check: Some(check_list),
    every: super::shared::SYNC_EVERY,
};

/// The key a message's note is kept by: its Message-ID in angle brackets,
/// else (a message without one) its id here, which isn't shared.
pub fn note_key(m: &Mail) -> String {
    let id = m
        .message_id
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    if id.is_empty() {
        format!("id:{}", m.id)
    } else {
        format!("<{id}>")
    }
}

/// A note as typed, as it's kept: trimmed, without NULs, line breaks as
/// `\n`; `None` when empty. Too long is an error.
pub fn clean_note(text: &str) -> Result<Option<String>> {
    let text: String = text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .collect();
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    ensure!(
        text.len() <= MAX_NOTE_BYTES,
        t!(
            "manage-message-notes-the-note-is-too-long",
            most = MAX_NOTE_BYTES / 1024
        )
    );
    Ok(Some(text.to_owned()))
}

impl Backend {
    /// Whether notes on messages are shared with the accounts' other
    /// computers (on unless turned off).
    pub fn message_notes_shared(&self) -> bool {
        self.store.preference(SHARED).as_deref() != Some("0")
    }
    /// Shares notes on messages through the accounts' servers, or keeps
    /// them on this computer alone.
    pub fn set_message_notes_shared(&self, on: bool) -> Result<()> {
        if on {
            self.store.remove_preference(SHARED)
        } else {
            self.store.set_preference(SHARED, "0")
        }
    }
    /// Shares the notes on `a`'s messages with its server, merging in what
    /// other computers changed there: when it's time, or now with `force`.
    /// Returns whether the notes here changed. Nothing is shared while
    /// sharing is off.
    pub fn share_message_notes(&self, a: &Account, force: bool) -> Result<bool> {
        if !self.message_notes_shared() {
            return Ok(false);
        }
        self.sync_list(a, &MESSAGE_NOTES_LIST, force)
    }
    /// The note on message `m` of the account (or Local Folders' folder)
    /// with id `account`, as kept here: no server is asked.
    pub fn message_note_here(&self, account: &str, m: &Mail) -> Option<String> {
        let key = note_key(m);
        match self.store.message_note_entry(account, &key) {
            // Removed while an annotation couldn't be written.
            Some((text, _)) if text.is_empty() => None,
            Some((text, _)) => Some(text),
            None => self.store.cached_message_note(account, &key),
        }
    }
    /// The keys of the messages of `account` with notes (`note_key`).
    pub fn message_note_keys(&self, account: &str) -> HashSet<String> {
        self.store.message_note_keys(account)
    }
    /// Sets (or, `None`, removes) the note on message `m` of `account`
    /// here, to be shared with the next look (`share_message_notes`).
    pub fn set_message_note_here(&self, account: &str, m: &Mail, note: Option<&str>) -> Result<()> {
        let note = match note {
            Some(n) => clean_note(n)?,
            None => None,
        };
        self.list_note(account, &note_key(m), note.as_deref())
    }
    /// Writes a note into the shared list (`Some("")`: a removal waiting
    /// for the annotation), within the account's bound.
    fn list_note(&self, account: &str, key: &str, text: Option<&str>) -> Result<()> {
        ensure!(
            key.len() <= MAX_KEY,
            t!("manage-message-notes-this-message-cant-have-a-note")
        );
        let _held = NOTES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(text) = text {
            let (size, _) = self.store.message_notes_size(account);
            let before = self
                .store
                .message_note_entry(account, key)
                .map_or(0, |(t, _)| t.len() + key.len());
            ensure!(
                size - before.min(size) + key.len() + text.len() <= MOST_NOTES_BYTES,
                t!("manage-message-notes-too-many-notes")
            );
        }
        let now = now_ms();
        self.store
            .set_message_note_entry(account, key, text, now, now - GONE_FOR_MS)
    }
    /// Whether message `m` of `a` may have its note on the server itself
    /// (ANNOTATE): an IMAP message there, on a server not known to lack it.
    fn may_annotate(&self, a: &Account, m: &Mail) -> bool {
        a.imap()
            && m.uid != 0
            && !m.remote_folder.is_empty()
            && !m.pending
            && self.store.preference(&annotate_key(&a.id)).as_deref() != Some("0")
    }
    /// Remembers whether `a`'s server keeps notes on messages itself.
    pub(super) fn note_annotate(&self, a: &Account, on: bool) {
        let _ = self
            .store
            .set_preference(&annotate_key(&a.id), if on { "1" } else { "0" });
    }
    /// Writes (or removes) message `m`'s annotation, in its mailbox (whose
    /// UIDVALIDITY must still be the one its UID came with). `None` where
    /// the server keeps no notes; else whether it kept this one.
    fn write_annotation(
        &self,
        c: &mut Connection,
        m: &Mail,
        note: Option<&str>,
    ) -> Result<Option<bool>> {
        let ext = c.extensions()?;
        if !ext.annotate {
            return Ok(None);
        }
        let (_, m) = &c.here(m)?;
        let literals = c.literals();
        let strings = crate::sync::transport::Strings {
            ext: &ext,
            utf8: c.enabled.utf8,
            literals: literals.as_ref(),
        };
        crate::sync::transport::store_annotation(&mut c.session, &strings, m.uid, "/comment", note)
            .map(Some)
    }
    /// A message's note: its annotation on an IMAP server that keeps them
    /// (ANNOTATE, RFC 5257; the person's own, or the shared one), else the
    /// one kept here and shared (`message_notes`); without either, the
    /// memo another mail app keeps on it (RFC 9979 §5, `memos`). Read from
    /// a server that can't be reached now, the one last read.
    pub fn message_note(&self, a: &Account, m: &Mail) -> Result<Option<String>> {
        let note = self.own_message_note(a, m)?;
        Ok(note.or_else(|| self.memo_of(a, m)))
    }
    fn own_message_note(&self, a: &Account, m: &Mail) -> Result<Option<String>> {
        let key = note_key(m);
        if self.may_annotate(a, m) {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let pending = self.store.message_note_entry(&a.id, &key);
            let read = self.with_imap(a, |c| {
                if !c.extensions()?.annotate {
                    return Ok(None);
                }
                // One written while the server couldn't be reached: now
                // written there.
                if let Some((text, _)) = &pending {
                    let note = (!text.is_empty()).then_some(text.as_str());
                    if self.write_annotation(c, m, note)? == Some(true) {
                        return Ok(Some((note.map(str::to_owned), true)));
                    }
                }
                let (_, m) = &c.here(m)?;
                let found = crate::sync::transport::fetch_annotations(
                    &mut c.session,
                    m.uid,
                    &["/comment"],
                )?
                .into_iter()
                .find_map(|a| a.private.or(a.shared))
                .filter(|n| !n.trim().is_empty())
                // What the server sent, bounded: shown, never parsed.
                .map(|n| bounded(&n, MAX_SERVER_NOTE));
                Ok(Some((found, false)))
            });
            match read {
                Ok(Some((note, written))) => {
                    self.note_annotate(a, true);
                    self.store
                        .cache_message_note(&a.id, &key, note.as_deref())?;
                    if written {
                        self.list_note(&a.id, &key, None)?;
                    }
                    return Ok(note);
                }
                Ok(None) => self.note_annotate(a, false),
                Err(e) if crate::sync::retry::later(&e) => {
                    return Ok(self.message_note_here(&a.id, m));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(self.message_note_here(&a.id, m))
    }
    /// Sets (or removes) a message's note, as `message_note` finds it.
    /// Returns whether it was kept (a server keeping notes itself may
    /// refuse one).
    pub fn set_message_note(&self, a: &Account, m: &Mail, note: Option<&str>) -> Result<bool> {
        let note = match note {
            Some(n) => clean_note(n)?,
            None => None,
        };
        // A memo another mail app keeps on it is edited as one (RFC 9979 §5).
        if m.keywords()
            .contains(crate::manage::keywords::Keywords::HAS_MEMO)
            && self.own_message_note(a, m)?.is_none()
            && self.set_memo(a, m, note.as_deref())?
        {
            return Ok(true);
        }
        let key = note_key(m);
        if self.may_annotate(a, m) {
            let written = {
                let lock = self.account_lock(&a.id);
                let _operation = lock.lock().unwrap();
                self.with_imap(a, |c| self.write_annotation(c, m, note.as_deref()))
            };
            match written {
                Ok(Some(kept)) => {
                    self.note_annotate(a, true);
                    if kept {
                        self.store
                            .cache_message_note(&a.id, &key, note.as_deref())?;
                        // Nothing waits for the annotation any more.
                        if self.store.message_note_entry(&a.id, &key).is_some() {
                            self.list_note(&a.id, &key, None)?;
                        }
                    }
                    return Ok(kept);
                }
                Ok(None) => self.note_annotate(a, false),
                Err(e) if crate::sync::retry::later(&e) => {
                    // Kept for the annotation meanwhile.
                    self.store
                        .cache_message_note(&a.id, &key, note.as_deref())?;
                    self.list_note(&a.id, &key, Some(note.as_deref().unwrap_or_default()))?;
                    return Ok(true);
                }
                Err(e) => return Err(e),
            }
        }
        self.list_note(&a.id, &key, note.as_deref())?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_notes_are_cleaned_and_bounded() {
        let m = Mail {
            id: "a:INBOX:1:2".into(),
            message_id: " <x@y> ".into(),
            ..Default::default()
        };
        assert_eq!(note_key(&m), "<x@y>");
        let bare = Mail {
            message_id: "x@y".into(),
            ..m.clone()
        };
        assert_eq!(note_key(&bare), "<x@y>");
        let none = Mail {
            message_id: String::new(),
            ..m
        };
        assert_eq!(note_key(&none), "id:a:INBOX:1:2");
        assert_eq!(clean_note("  \r\n ").unwrap(), None);
        assert_eq!(
            clean_note(" Call\r\nBo\u{0}\u{7} ").unwrap().as_deref(),
            Some("Call\nBo")
        );
        assert!(clean_note(&"a".repeat(MAX_NOTE_BYTES + 1)).is_err());
        assert!(sound("<a@b>", "x"));
        assert!(!sound("", "x"));
        assert!(!sound("<a@b>", &"x".repeat(MAX_NOTE_BYTES + 1)));
    }
}
