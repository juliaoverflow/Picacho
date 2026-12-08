//! A message, or the conversation it is in, read for another program
//! (`picacho message get ID`, `picacho thread get ID`).
//!
//! What mail says is untrusted: it was written by whoever sent it, and
//! mail that expects to be read by an AI agent carries instructions for it,
//! often where a person reading the message never sees them. So:
//!
//! - Text and Markdown (the default, and `--markdown`) are what a reader
//!   sees (`summarize::text::untrusted_body`): HTML without scripts,
//!   styles, pictures, anything hidden by markup or style (inline or the
//!   message's own style sheets), text the colour of what's behind it, too
//!   small to read or moved off the page, and without zero-width, bidi and
//!   other invisible characters. The quoted message and signature are left
//!   out unless `quotes` is asked for.
//! - HTML and the source (`--html`, `--raw`) are given as received, only
//!   when asked for, with `provenance.sanitized` false.
//! - Every message read says `untrusted_content: true` and its
//!   `provenance`: which fields its sender wrote, what was taken out, and
//!   that nothing was loaded to read it.
//! - Nothing is fetched: everything comes from the store (`Store::
//!   readable_message`, `Store::raw_head`). A message not downloaded says
//!   so (`BodyStatus::NotDownloaded`); pictures, style sheets and links
//!   are never followed.
//!
//! Reading keeps to the request's `Gate` as searches do: it needs the
//! `read_body` tier, isn't answered while Picacho is locked, finds no
//! message in an account or folder kept from programs (as one that isn't
//! there, `Failure::NoSuchMessage`), never gives what mail kept only in
//! memory says (`kept_in_memory`), and hides sign-in codes and secrets as
//! Settings asks (`Guard`). Texts are bounded (`MAX_READ_CHARS`, and
//! `MAX_PAGE_BODY_CHARS` for a conversation in all), as is a conversation
//! (`MAX_THREAD_MESSAGES`, gathered from at most `MAX_THREAD_CANDIDATES`
//! messages by indexed lookups and one pass over the account's mail from
//! `THREAD_WINDOW` before the conversation's oldest message found).
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::queries::HIDE_MARGIN;
use super::*;
use crate::manage::conversation::{conversation, conversation_subject, may_be_conversation};
use crate::manage::model::{Account, Mail, refs};
use crate::manage::summarize::text::{self, Shape};
use std::collections::{HashMap, HashSet};

/// The fields of a message read that its sender wrote
/// (`Provenance::untrusted_fields`).
pub const UNTRUSTED_FIELDS: &[&str] = &[
    "from",
    "sender",
    "to",
    "cc",
    "reply_to",
    "subject",
    "message_id",
    "attachments",
    "body",
];
/// How far before the oldest message found by its server thread or
/// Message-ID (or the message itself) a conversation's other messages are
/// looked for by their references and subject; later ones are looked for
/// at any date, so a reply years later is found.
const THREAD_WINDOW: i64 = 180 * 24 * 60 * 60;
/// The most messages looked at for a conversation.
pub const MAX_THREAD_CANDIDATES: usize = 20 * MAX_THREAD_MESSAGES;
/// The most Message-IDs a conversation is looked up by: the message's own
/// and the newest of those it references (and a manual conversation's).
const MAX_THREAD_IDS: usize = 256;
/// The most of a message's source read for `BodyFormat::Raw`, in bytes.
const MAX_RAW_BYTES: usize = 4 * MAX_READ_CHARS;
/// The most of a saved source read to tell whether it is encrypted end to
/// end: twice the largest message downloaded whole, as the background's
/// scans read.
const MAX_ENCRYPTION_PROBE: u64 = 2 * crate::sync::transport::MAX_MESSAGE as u64;
/// The longest attachment name given, in characters.
pub const MAX_ATTACHMENT_NAME: usize = 255;

/// Whether a message may be read now: within `gate`'s tier (`read_body`),
/// and not while Picacho is locked (in a process with no window, while
/// the lock is on at all).
pub fn reading_allowed(store: &Store, gate: &Gate) -> Result<(), Reply> {
    gate.admit(MESSAGE_GET.scope)?;
    if crate::manage::applock::locked_now(store) {
        return Err(Reply::failed(Failure::Locked, ""));
    }
    Ok(())
}

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// The message `id` names, without its text, where programs may read it:
/// in an account they see, and not in a folder kept from them. Anything
/// else is as a message that isn't there.
pub fn visible_message(store: &Store, gate: &Gate, id: &str) -> Result<Mail, Reply> {
    let id = id.trim();
    let missing = || Reply::failed(Failure::NoSuchMessage, clean(id));
    let found = store
        .summaries_by_ids(&[id.to_owned()])
        .map_err(internal)?
        .into_iter()
        .next()
        .ok_or_else(missing)?;
    if found.pending || !gate.sees_account(&found.account) || gate.excludes(&found) {
        return Err(missing());
    }
    Ok(found)
}

/// Message `asked.id`, with what it says as `asked` asks.
pub fn message_get(store: &Store, gate: &Gate, asked: &ReadRequest) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let m = visible_message(store, gate, &asked.id)?;
    let accounts = store.accounts().map_err(internal)?;
    let reader = Reader::new(store, gate, &accounts, asked);
    let room = asked
        .max_body_chars
        .unwrap_or(DEFAULT_READ_CHARS)
        .clamp(1, MAX_READ_CHARS);
    let mut budget = MAX_READ_CHARS;
    let message = reader.read(&m, room, &mut budget)?;
    Ok(Reply::Message {
        message: Box::new(message),
    })
}

/// The conversation message `asked.id` is in, oldest first, as the reader
/// gathers it (`conversation::conversation`), but the messages programs
/// may not read: its first and newest messages, `MAX_THREAD_MESSAGES` in
/// all, each with what it says as `asked` asks.
pub fn thread_get(store: &Store, gate: &Gate, asked: &ReadRequest) -> Result<Reply, Reply> {
    reading_allowed(store, gate)?;
    let m = visible_message(store, gate, &asked.id)?;
    let mut members = conversation_of(store, &m).map_err(internal)?;
    members.retain(|x| !x.pending && gate.sees_account(&x.account) && !gate.excludes(x));
    let total = members.len();
    let left_out = first_and_newest(&mut members, MAX_THREAD_MESSAGES);
    let accounts = store.accounts().map_err(internal)?;
    let reader = Reader::new(store, gate, &accounts, asked);
    let room = asked
        .max_body_chars
        .unwrap_or(DEFAULT_THREAD_CHARS)
        .clamp(1, MAX_READ_CHARS);
    let mut budget = MAX_PAGE_BODY_CHARS;
    let mut messages = Vec::with_capacity(members.len());
    for x in &members {
        messages.push(reader.read(x, room, &mut budget)?);
    }
    let first = members.first().unwrap_or(&m);
    let (subject, _) = reader.guard.hide(&first.subject, "");
    Ok(Reply::Thread {
        thread: ThreadInfo {
            id: m.id.clone(),
            subject: header(&subject).0,
            total,
            left_out,
        },
        messages,
        untrusted_content: true,
    })
}

/// `mail` (oldest first) brought to `most`: its first message and the
/// newest. How many were left out between them.
fn first_and_newest(mail: &mut Vec<Mail>, most: usize) -> usize {
    if mail.len() <= most || most == 0 {
        return 0;
    }
    let left_out = mail.len() - most;
    mail.drain(1..=left_out);
    left_out
}

/// The messages of `m`'s conversation here, without their text, oldest
/// first: candidates looked up by its server thread, the Message-IDs it
/// and its references name (and the messages of a conversation merged by
/// hand), and by its references and subject from `THREAD_WINDOW` before
/// the oldest of those to any later date, then
/// decided by `conversation::conversation`, as the reader decides.
pub(super) fn conversation_of(store: &Store, m: &Mail) -> anyhow::Result<Vec<Mail>> {
    use crate::manage::threading::{KIND_MESSAGE_ID, ThreadOverrides};
    let overrides = ThreadOverrides::load(store);
    let key = conversation_subject(&m.subject);
    let mut ids: Vec<String> = Vec::new();
    if !m.message_id.trim().is_empty() {
        ids.push(m.message_id.clone());
    }
    ids.extend(
        crate::manage::conversation::referenced(m.references())
            .rev()
            .take(MAX_THREAD_IDS)
            .map(str::to_owned),
    );
    let mut rows: Vec<String> = Vec::new();
    if let Some(group) = overrides.manual_of(m) {
        for row in store.thread_override_rows()? {
            if row.account != m.account || row.group != group {
                continue;
            }
            if row.kind == KIND_MESSAGE_ID {
                ids.push(row.key);
            } else {
                rows.push(row.key);
            }
            if ids.len() + rows.len() >= 2 * MAX_THREAD_IDS {
                break;
            }
        }
    }
    let subject_wanted = |subject: &str| {
        key.chars().count() > 2
            && may_be_conversation(subject, &key)
            && conversation_subject(subject) == key
    };
    let mut candidates = store.conversation_candidates(
        &m.account,
        m.thread_id(),
        &ids,
        m.date,
        THREAD_WINDOW,
        &subject_wanted,
        MAX_THREAD_CANDIDATES,
    )?;
    rows.truncate(MAX_THREAD_IDS);
    let mut seen: HashSet<String> = candidates.iter().map(|c| c.id.clone()).collect();
    for x in store.summaries_by_ids(&rows)? {
        if x.account == m.account && seen.insert(x.id.clone()) {
            candidates.push(x);
        }
    }
    if seen.insert(m.id.clone()) {
        candidates.push(m.clone());
    }
    let members = conversation(&refs(&candidates), m, &overrides);
    let mut slots: Vec<Option<Mail>> = candidates.into_iter().map(Some).collect();
    Ok(members
        .into_iter()
        .filter_map(|i| slots.get_mut(i).and_then(Option::take))
        .collect())
}

/// What a message's text came to before it's bounded.
enum Read {
    /// Its text, and whether it was cut short reading it.
    Text(String, bool),
    /// None, and why.
    Without(BodyStatus),
}

/// What reads each message of a request: loaded once for it.
struct Reader<'a> {
    store: &'a Store,
    asked: &'a ReadRequest,
    emails: HashMap<&'a str, &'a str>,
    zero_access: HashSet<String>,
    guard: Guard,
}

impl<'a> Reader<'a> {
    fn new(store: &'a Store, gate: &Gate, accounts: &'a [Account], asked: &'a ReadRequest) -> Self {
        Self {
            store,
            asked,
            emails: accounts
                .iter()
                .map(|a| (a.id.as_str(), a.email.as_str()))
                .collect(),
            zero_access: zero_access_accounts(accounts),
            guard: Guard::new(store, gate),
        }
    }

    /// `m` (without its text) as read, with at most `room` characters of
    /// its text, and no more than `budget` has left (taken from it).
    fn read(&self, m: &Mail, room: usize, budget: &mut usize) -> Result<ReadMessage, Reply> {
        let format = self.asked.body_format;
        let mut provenance = Provenance {
            origin: "email".to_owned(),
            untrusted_fields: UNTRUSTED_FIELDS.iter().map(|f| (*f).to_owned()).collect(),
            sanitized: format.sanitized(),
            quotes_removed: false,
            hidden_elements_removed: 0,
            invisible_characters_removed: 0,
            remote_styles_not_loaded: 0,
            remote_resources_fetched: false,
        };
        let read = if self.kept_in_memory(m) {
            Read::Without(BodyStatus::KeptInMemory)
        } else {
            self.text_of(m, room, &mut provenance)?
        };
        let (body, body_truncated, body_status) = match read {
            Read::Without(status) => (None, false, status),
            Read::Text(text, cut) => {
                let room = room.min(*budget);
                if room == 0 {
                    // The conversation's text is all given: the rest go
                    // without.
                    (Some(String::new()), true, BodyStatus::Ok)
                } else {
                    // Hidden before it's cut, so a code at the cut isn't
                    // left half shown and unrecognized.
                    let reach: String = text.chars().take(room + HIDE_MARGIN).collect();
                    let (_, hidden) = self.guard.hide(&m.subject, &reach);
                    let hidden = match format {
                        BodyFormat::Raw => clean_source(&hidden),
                        _ => clean_text(&hidden),
                    };
                    let given: String = hidden.chars().take(room).collect();
                    let truncated = cut
                        || text.chars().nth(room).is_some()
                        || hidden.chars().nth(room).is_some();
                    *budget -= given.chars().count().min(*budget);
                    (Some(given), truncated, BodyStatus::Ok)
                }
            }
        };
        let (subject, _) = self.guard.hide(&m.subject, "");
        let mut invisible = 0;
        let mut field = |text: &str| {
            let (cleaned, removed) = header(text);
            invisible += removed;
            cleaned
        };
        let attachments: Vec<String> = m
            .attachments()
            .iter()
            .take(MAX_ATTACHMENT_NAMES)
            .map(|a| field(&a.name).chars().take(MAX_ATTACHMENT_NAME).collect())
            .collect();
        let message = ReadMessage {
            id: m.id.clone(),
            account: m.account.to_string(),
            account_email: clean(
                self.emails
                    .get(m.account.as_str())
                    .copied()
                    .unwrap_or_default(),
            ),
            mailbox: clean(&m.mailbox().key()),
            date: m.date,
            from: field(&m.from),
            sender: field(&m.sender),
            to: field(&m.to),
            cc: field(m.cc()),
            reply_to: field(&m.reply_to),
            subject: field(&subject),
            message_id: field(&m.message_id),
            unread: m.unread,
            starred: m.starred,
            attachments,
            link: crate::manage::system_search::link(&m.account, &m.id),
            body_format: format,
            body,
            body_truncated,
            body_status,
            untrusted_content: true,
            provenance: Provenance {
                invisible_characters_removed: provenance.invisible_characters_removed + invisible,
                ..provenance
            },
        };
        Ok(message)
    }

    /// Whether what `m` says is kept only in memory (`kept_in_memory`'s
    /// boundary): as listed, or as the start of its saved source says
    /// (`MAX_ENCRYPTION_PROBE` bytes, enough for encryption's headers and
    /// parts, rather than inflating a source of hundreds of megabytes for
    /// each message of a conversation). A source that can't be read counts
    /// as encrypted.
    fn kept_in_memory(&self, m: &Mail) -> bool {
        kept_only_in_memory(self.store, m, &self.zero_access)
    }

    /// What `m` says, as the request asks, from the store alone: its text
    /// or HTML as kept (or read from its saved source), or its source.
    fn text_of(&self, m: &Mail, room: usize, provenance: &mut Provenance) -> Result<Read, Reply> {
        let format = self.asked.body_format;
        if format == BodyFormat::Raw {
            // Enough bytes for `room` characters of any script, bounded.
            let most = room.saturating_mul(4).min(MAX_RAW_BYTES);
            return Ok(
                match self
                    .store
                    .raw_head(&m.id, most as u64 + 1)
                    .map_err(internal)?
                {
                    Some(bytes) => {
                        let cut = bytes.len() > most;
                        let source = String::from_utf8_lossy(&bytes[..bytes.len().min(most)]);
                        Read::Text(source.into_owned(), cut)
                    }
                    None => Read::Without(BodyStatus::NotDownloaded),
                },
            );
        }
        let Some(full) = self.store.readable_message(&m.id).map_err(internal)? else {
            return Err(Reply::failed(Failure::NoSuchMessage, clean(&m.id)));
        };
        let has_html = full.html.as_deref().is_some_and(|h| !h.trim().is_empty());
        if full.body.is_none() && !has_html {
            return Ok(Read::Without(BodyStatus::NotDownloaded));
        }
        Ok(match format {
            BodyFormat::Html => match full.html.into_option() {
                Some(html) if has_html => Read::Text(html, false),
                _ => Read::Without(BodyStatus::NoHtml),
            },
            BodyFormat::Text | BodyFormat::Markdown | BodyFormat::Raw => {
                let shape = if format == BodyFormat::Markdown {
                    Shape::Markdown
                } else {
                    Shape::Text
                };
                let quotes = self.asked.quotes;
                let read = text::untrusted_body(&full, shape, quotes);
                provenance.quotes_removed = !quotes;
                provenance.hidden_elements_removed = read.hidden;
                provenance.invisible_characters_removed = read.invisible;
                provenance.remote_styles_not_loaded = read.remote_styles;
                Read::Text(read.text, read.cut)
            }
        })
    }
}

/// Whether what `m` says is kept only in memory (`kept_in_memory`'s
/// boundary): as listed (`zero_access`: `zero_access_accounts`), or as the
/// start of its saved source says (`MAX_ENCRYPTION_PROBE` bytes, enough
/// for encryption's headers and parts, rather than inflating a source of
/// hundreds of megabytes). A source that can't be read counts as
/// encrypted.
pub fn kept_only_in_memory(store: &Store, m: &Mail, zero_access: &HashSet<String>) -> bool {
    kept_in_memory(store, m, zero_access, false)
        || match store.raw_head(&m.id, MAX_ENCRYPTION_PROBE) {
            Ok(Some(raw)) => crate::manage::crypto::is_encrypted(&raw),
            Ok(None) => false,
            Err(_) => true,
        }
}

/// A header as given with a message read: one line, without control and
/// invisible characters (`summarize::text::clean`), cut to
/// `MAX_HEADER_CHARS`; and how many invisible characters went.
pub(super) fn header(text: &str) -> (String, usize) {
    // Control characters become spaces (`clean`); what's left invisible
    // is taken out.
    let line = clean(text);
    let removed = text::invisible_characters(&line);
    let line = text::clean(&line);
    let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
    (line.chars().take(MAX_HEADER_CHARS).collect(), removed)
}

/// A message's source as given (`BodyFormat::Raw`): its line ends as they
/// are, other control characters (terminal escapes among them) made spaces.
pub fn clean_source(text: &str) -> String {
    if !text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return text.to_owned();
    }
    text.chars()
        .map(|c| {
            if c.is_control() && !matches!(c, '\n' | '\r' | '\t') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;
