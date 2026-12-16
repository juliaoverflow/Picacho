//! The mail a summary reads, as Picacho has it: a message's text (as
//! listed, as saved here, or read from the server as opening it would),
//! which of a conversation's messages are read, and whether what is
//! written of them may reach the disk (`keep_in_memory`).
//!
//! The reader (`display/summarize.rs`) and summaries written as mail
//! arrives (`ahead`) read mail the same way, so a summary written ahead of
//! time is the one the reader finds: the same messages, the same text,
//! the same fingerprint.
//!
//! Written ahead of time (`Reading::Ahead`), nothing is decrypted that the
//! person hasn't opened: mail encrypted end to end (OpenPGP, S/MIME) is
//! read only where this process already decrypted it, and is otherwise
//! summarized once the person opens it (where a security key may ask for
//! its PIN). Mail a mailbox keeps encrypted (an encrypted Pinal mailbox,
//! Proton) is opened with the account's own keys, as checking mail does.
use super::memory_only;
use crate::manage::backend::Backend;
use crate::manage::crypto::Protection;
use crate::manage::model::{Account, Mail, Provider, Service as AccountService};

/// A conversation's messages read at most: its first and the newest
/// (`text::thread` reads no more than its first and newest within
/// `text::MAX_CHUNKS` chunks, so the rest would only be downloaded to be
/// left out).
pub const THREAD_READS: usize = 24;

/// Who reads the mail, which decides what may be done to get its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The person asked for the summary: the text is downloaded and
    /// decrypted as opening the message would.
    Asked,
    /// Written ahead of time, as mail arrives: downloaded where `fetch`,
    /// never decrypted end to end.
    Ahead { fetch: bool },
}

/// Whether `m` has its text here.
pub fn has_text(m: &Mail) -> bool {
    m.body.is_some() || m.html.is_some()
}

/// Whether `text` holds an OpenPGP message still encrypted.
fn armored(text: &str) -> bool {
    text.contains("-----BEGIN PGP MESSAGE-----")
}

/// Whether `m`'s text, as it is, is ciphertext: an armored body, or the
/// parts encryption leaves (PGP/MIME's, S/MIME's) listed as attachments.
pub fn ciphertext(m: &Mail) -> bool {
    m.body.as_deref().is_some_and(armored)
        || m.html.as_deref().is_some_and(armored)
        || m.attachments()
            .iter()
            .any(|f| crate::sync::transport::encrypted_part(&f.mime, Some(&f.name)))
}

/// Whether `a`'s mailbox keeps its mail encrypted at the provider (a
/// zero-access or encrypted Pinal mailbox, Proton, Tuta): what it writes
/// of it stays in memory. Asks the keychain for Pinal's (one that can't be read
/// counts as encrypted): off the window's thread.
pub fn zero_access(b: &Backend, a: &Account) -> bool {
    a.provider == Provider::Proton
        || a.tuta()
        || a.zero_access()
        || (a.service == AccountService::Pinal && b.maybe_encrypted(a))
}

/// Whether `m`'s summary must stay in memory (`summarize::memory_only`):
/// kept encrypted by its mailbox (`zero_access`: Pinal's, Proton's,
/// Tuta's), or
/// encrypted end to end (OpenPGP, S/MIME) and decrypted only here. Reads
/// its saved source: off the window's thread.
pub fn keep_in_memory(b: &Backend, m: &Mail, zero_access: bool) -> bool {
    let protection = if zero_access {
        Protection::Pinal
    } else {
        Protection::None
    };
    let end_to_end = m.body.as_deref().is_some_and(armored)
        || m.html.as_deref().is_some_and(armored)
        || match b.store.raw(&m.id) {
            Ok(Some(raw)) => crate::manage::crypto::is_encrypted(&raw),
            Ok(None) => false,
            // Unknown: kept in memory.
            Err(_) => true,
        };
    memory_only(protection, end_to_end)
}

/// `m` with its text: as the list has it, else as saved here (decrypted
/// where this process decrypted it), else read from the server as opening
/// it would (`Reading::Asked`, or `Ahead` with `fetch`). Without its text
/// where none of those has it, and, written ahead of time, where its text
/// would need decrypting end to end.
pub fn readable(b: &Backend, m: Mail, account: Option<&Account>, reading: Reading) -> Mail {
    let ahead = matches!(reading, Reading::Ahead { .. });
    let usable = |m: &Mail| has_text(m) && !(ahead && ciphertext(m));
    if usable(&m) {
        return m;
    }
    let saved = b.store.message(&m.id).ok().flatten().unwrap_or(m);
    let saved = b.with_readable(vec![saved]).remove(0);
    if usable(&saved) {
        return saved;
    }
    let fetch = match reading {
        Reading::Asked => true,
        Reading::Ahead { fetch } => {
            fetch
                && !ciphertext(&saved)
                && match b.store.raw(&saved.id) {
                    // Saved encrypted: decrypted only by the account's own
                    // keys (a mailbox kept encrypted), never end to end.
                    Ok(Some(raw)) => {
                        !crate::manage::crypto::is_encrypted(&raw)
                            || account.is_some_and(|a| zero_access(b, a))
                    }
                    Ok(None) => true,
                    Err(_) => false,
                }
        }
    };
    let read = match account.filter(|_| fetch).map(|a| b.read(a, &saved)) {
        Some(Ok(read)) => read,
        _ => saved,
    };
    if usable(&read) {
        read
    } else {
        Mail {
            body: crate::manage::model::OptText::NONE,
            html: crate::manage::model::OptText::NONE,
            ..read
        }
    }
}

/// Of a conversation's messages, oldest first, those a summary reads: all
/// of them up to `THREAD_READS`, else the first and the newest.
pub fn thread_reads<T>(mut mails: Vec<T>) -> Vec<T> {
    if mails.len() > THREAD_READS {
        let newest = mails.split_off(mails.len() - (THREAD_READS - 1));
        mails.truncate(1);
        mails.extend(newest);
    }
    mails
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
