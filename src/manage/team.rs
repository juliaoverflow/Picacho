//! Team inboxes: a folder several people answer from (support@, billing@),
//! shared through the server by IMAP ACL, a shared JMAP account, an
//! Exchange or Gmail delegated mailbox, or one sign-in the team shares.
//! A folder is a team inbox once someone turns it on here (`set_team_folder`);
//! everything else lives on the server, so teammates see it in their own
//! Picacho without setting anything up together.
//!
//! - Status and assignee are labels on the conversation's messages in the
//!   folder (IMAP and JMAP keywords, Gmail labels, Exchange categories), as
//!   the person set them: `$TeamWaiting`, `$TeamResolved`, and
//!   `$TeamAssignee=<address>`. Every message of the conversation gets the
//!   same ones (`set_thread_state`); a message that came after them without
//!   any reopens a conversation that was waiting or resolved
//!   (`thread_state`), written back as it's opened (`carry_thread_state`)
//!   and, for the folder's newest mail, now and then (`carry_team_folder`).
//! - Internal notes on a conversation never go in mail. Where the IMAP
//!   server has METADATA (RFC 5464) each conversation's notes are a shared
//!   annotation on the folder (`/shared/vendor/tech.pinal.picacho/team-notes/<thread>`),
//!   which everyone with access to the folder reads. On IMAP servers
//!   without it, they're a read message in the team folder itself
//!   (`share_folder_notes`), marked `$TeamNotes` and left out of Picacho's
//!   list. Elsewhere (or where the folder takes no keywords) they're a
//!   shared list in Picacho's folder of the account (`shared`, `notes`):
//!   shared with the team where the team signs in to the same mailbox (a
//!   shared JMAP account, one support@ sign-in), else with the person's own
//!   other computers alone.
//! - Who is replying: while a reply to a team conversation is open, an
//!   annotation on the folder names who and until when
//!   (`/shared/vendor/tech.pinal.picacho/replying/<thread>`, kept fresh
//!   every `REPLYING_REFRESH_MS`, stale after `REPLYING_FOR_MS`); without
//!   METADATA, a `$TeamReplying=<address>` label on the conversation's newest
//!   message, taken off as the reply closes (and at the next start, should
//!   Picacho have quit before); a teammate can take off one left behind
//!   (`clear_replying`).
use super::shared::{GONE_FOR_MS, Gone, ListKind, Stampable, Stamped, now_ms};
use super::*;
use crate::sync::imap_session::ImapError;

pub const WAITING: &str = "$TeamWaiting";
pub const RESOLVED: &str = "$TeamResolved";
pub const ASSIGNEE: &str = "$TeamAssignee=";
pub const REPLYING: &str = "$TeamReplying=";
/// Marks the message holding a team folder's internal notes, where the
/// folder keeps them itself (IMAP without METADATA).
pub const NOTES_KEYWORD: &str = "$TeamNotes";
/// The note kind of that message.
const NOTES_KIND: &str = "team-notes";
/// The most of a team folder's newest messages looked at for conversations
/// to reopen.
const CARRY_ROWS: usize = 500;
/// How often a team folder's notes message is read when nothing changed.
const FOLDER_NOTES_EVERY_MS: i64 = 2 * 60 * 1000;
/// The most notes messages read in a folder (two computers may each have
/// left one), and the largest.
const MOST_FOLDER_NOTES: usize = 10;
const MAX_FOLDER_NOTE: u32 = 1024 * 1024;
/// The longest address kept in a label, encoded: JMAP keywords are at most
/// 255 octets, and some IMAP servers take less.
const MAX_ENCODED: usize = 200;
/// The longest internal note, in octets.
pub const MAX_NOTE_BYTES: usize = 4 * 1024;
/// The most a conversation's notes may take, as JSON: inside one
/// annotation (`shared::METADATA_MAX`).
const MAX_THREAD_NOTES_BYTES: usize = 48 * 1024;
/// The most an account's notes may take together, kept as a list.
const MOST_NOTES_BYTES: usize = 2 * 1024 * 1024;
/// The longest conversation key (a Message-ID is at most a header line).
const MAX_THREAD: usize = 998;
/// The most people listed as replying to one conversation.
const MAX_REPLYING: usize = 32;
const NOTES_ENTRY: &str = "/shared/vendor/tech.pinal.picacho/team-notes/";
const REPLYING_ENTRY: &str = "/shared/vendor/tech.pinal.picacho/replying/";
/// Where `shared` would keep the list on a server with METADATA: never
/// used, since those servers keep notes on the folder instead.
const LIST_ENTRY: &str = "/private/vendor/tech.pinal.picacho/team-notes";
/// How long a mark saying someone is replying holds without being renewed.
pub const REPLYING_FOR_MS: i64 = 3 * 60 * 1000;
/// How often an open reply renews its mark.
pub const REPLYING_REFRESH_MS: i64 = 60 * 1000;
const FOLDERS: &str = "team_folders";
const MEMBER: &str = "team_member";
/// Labels this computer put on messages saying the person is replying,
/// to take off again should Picacho quit with the reply open.
const MARKS: &str = "team_replying_marks";

static NOTES: Mutex<()> = Mutex::new(());
/// When each team folder's notes message was last read: (account, folder).
static FOLDER_SHARED: Mutex<Vec<((String, String), i64)>> = Mutex::new(Vec::new());

/// Where a conversation stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Status {
    #[default]
    Unassigned,
    Assigned,
    Waiting,
    Resolved,
}

impl Status {
    pub const ALL: [Status; 4] = [
        Status::Unassigned,
        Status::Assigned,
        Status::Waiting,
        Status::Resolved,
    ];
}

/// A conversation's status and who has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadState {
    pub status: Status,
    /// The teammate's address, lowercase.
    pub assignee: Option<String>,
    /// Waiting or resolved until a newer message came.
    pub reopened: bool,
}

impl ThreadState {
    /// `status` with `assignee` (kept for Assigned, Waiting and Resolved;
    /// none for Unassigned).
    pub fn new(status: Status, assignee: Option<String>) -> Self {
        let assignee = match status {
            Status::Unassigned => None,
            _ => assignee.map(|a| a.to_lowercase()),
        };
        let status = match (status, &assignee) {
            (Status::Assigned, None) => Status::Unassigned,
            (status, _) => status,
        };
        Self {
            status,
            assignee,
            reopened: false,
        }
    }
}

/// A folder used as a team inbox.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TeamFolder {
    pub account: String,
    /// `Mailbox::key`.
    pub mailbox: String,
}

/// Who the person is to their team.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    /// Lowercase.
    pub address: String,
}

/// An internal note on a conversation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TeamNote {
    /// `<thread hash>.<uuid>`: what a removal is kept by, and which
    /// conversation's annotation it belongs in.
    pub id: String,
    /// The conversation (`thread_key`).
    pub thread: String,
    /// The team folder it was written in (`Mailbox::key`): a folder that
    /// keeps notes itself keeps only its own.
    #[serde(default)]
    pub folder: String,
    /// Who wrote it: their address, and name.
    pub author: String,
    #[serde(default)]
    pub name: String,
    pub text: String,
    /// When it was written (milliseconds since the epoch).
    pub at: i64,
    #[serde(default)]
    pub changed: i64,
}

impl Stampable for TeamNote {
    fn key(&self) -> &str {
        &self.id
    }
    fn changed(&self) -> i64 {
        self.changed
    }
}

/// Someone replying to a conversation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Replying {
    /// Their address, lowercase.
    pub who: String,
    #[serde(default)]
    pub name: String,
    /// Until when the mark holds (milliseconds since the epoch); 0 for a
    /// label, which says nothing of when.
    #[serde(default)]
    pub until: i64,
}

/// Whether `label` is one of the team workflow's, not a person's label.
pub fn is_team_label(label: &str) -> bool {
    starts_with_ignore_case(label, ASSIGNEE)
        || starts_with_ignore_case(label, REPLYING)
        || label.eq_ignore_ascii_case(WAITING)
        || label.eq_ignore_ascii_case(RESOLVED)
        || label.eq_ignore_ascii_case(NOTES_KEYWORD)
}

/// Whether a message is a team folder's notes message, kept out of lists.
pub fn is_notes_message<S: AsRef<str>>(labels: &[S]) -> bool {
    labels
        .iter()
        .any(|l| l.as_ref().eq_ignore_ascii_case(NOTES_KEYWORD))
}

/// The mailbox `Mailbox::key` names.
pub fn mailbox_of_key(key: &str) -> Option<Mailbox> {
    match key.strip_prefix("remote:") {
        Some(name) => Some(Mailbox::Remote(name.to_owned())),
        None => Folder::ALL
            .into_iter()
            .find(|f| f.key() == key)
            .map(Mailbox::Standard),
    }
}

fn starts_with_ignore_case(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len()
        && s.is_char_boundary(prefix.len())
        && s[..prefix.len()].eq_ignore_ascii_case(prefix)
}

/// An address as a label's part: lowercase, each byte outside
/// `[a-z0-9.@_+-]` as `=XX` (IMAP keywords are atoms; JMAP lowercases them).
pub fn encode_address(address: &str) -> Option<String> {
    let address = address.trim().to_lowercase();
    if !address.contains('@') {
        return None;
    }
    let mut out = String::new();
    for b in address.bytes() {
        if b.is_ascii_lowercase() || b.is_ascii_digit() || b".@_+-".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("={b:02X}"));
        }
    }
    (out.len() <= MAX_ENCODED).then_some(out)
}

/// `encode_address` undone; `None` for what it can't have written.
pub fn decode_address(encoded: &str) -> Option<String> {
    let bytes = encoded.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'=' {
            let hex = encoded.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i].to_ascii_lowercase());
            i += 1;
        }
    }
    let address = String::from_utf8(out).ok()?;
    (address.contains('@') && !address.chars().any(char::is_control)).then_some(address)
}

/// The labels saying `state`.
pub fn labels_for(state: &ThreadState) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(a) = state.assignee.as_deref().and_then(encode_address) {
        out.push(format!("{ASSIGNEE}{a}"));
    }
    match state.status {
        Status::Waiting => out.push(WAITING.to_owned()),
        Status::Resolved => out.push(RESOLVED.to_owned()),
        _ => {}
    }
    out
}

/// What a message's labels say of its conversation; `None` where they say
/// nothing (no status or assignee label).
pub fn state_of_labels<S: AsRef<str>>(labels: &[S]) -> Option<ThreadState> {
    let mut assignee = None;
    let (mut waiting, mut resolved) = (false, false);
    let mut any = false;
    for l in labels {
        let l = l.as_ref();
        if starts_with_ignore_case(l, ASSIGNEE) {
            any = true;
            if assignee.is_none() {
                assignee = decode_address(&l[ASSIGNEE.len()..]);
            }
        } else if l.eq_ignore_ascii_case(WAITING) {
            (any, waiting) = (true, true);
        } else if l.eq_ignore_ascii_case(RESOLVED) {
            (any, resolved) = (true, true);
        }
    }
    if !any {
        return None;
    }
    // Two teammates at once: resolved says the most.
    let status = if resolved {
        Status::Resolved
    } else if waiting {
        Status::Waiting
    } else if assignee.is_some() {
        Status::Assigned
    } else {
        Status::Unassigned
    };
    Some(ThreadState {
        status,
        assignee,
        reopened: false,
    })
}

/// A conversation's state from its messages in the team folder: what the
/// newest with status labels says, reopened (Assigned, else Unassigned)
/// where a newer message came without them while it was waiting or
/// resolved.
pub fn thread_state(messages: &[&Mail]) -> ThreadState {
    let Some((date, mut state)) = messages
        .iter()
        .filter_map(|m| state_of_labels(m.labels()).map(|s| (m.date, s)))
        .max_by_key(|(date, _)| *date)
    else {
        return ThreadState::default();
    };
    let newer = messages
        .iter()
        .any(|m| m.date > date && state_of_labels(m.labels()).is_none());
    if newer && matches!(state.status, Status::Waiting | Status::Resolved) {
        state.status = if state.assignee.is_some() {
            Status::Assigned
        } else {
            Status::Unassigned
        };
        state.reopened = true;
    }
    state
}

/// The people marked as replying on a message's labels.
pub fn replying_in_labels<S: AsRef<str>>(labels: &[S]) -> Vec<String> {
    labels
        .iter()
        .map(AsRef::as_ref)
        .filter(|l| starts_with_ignore_case(l, REPLYING))
        .filter_map(|l| decode_address(&l[REPLYING.len()..]))
        .collect()
}

/// A conversation's key, the same for every teammate: the first message
/// it references (its first), else the message's own Message-ID, in angle
/// brackets; a message without either, its id here (which isn't shared).
pub fn thread_key(m: &Mail) -> String {
    let root = m
        .references()
        .split_whitespace()
        .find(|r| r.trim_matches(['<', '>']).contains('@'))
        .unwrap_or(m.message_id.as_str())
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    if root.is_empty() || root.len() > MAX_THREAD {
        format!("id:{}", m.id)
    } else {
        format!("<{root}>")
    }
}

/// Whether a conversation key can be shared with the team.
pub fn shareable(thread: &str) -> bool {
    thread.starts_with('<') && thread.len() <= MAX_THREAD
}

/// The folder a message is in, as `Mailbox::key` names it.
pub fn mailbox_key_of(m: &Mail) -> String {
    if m.folder == Folder::Other {
        Mailbox::Remote(m.remote_folder.to_string()).key()
    } else {
        Mailbox::Standard(m.folder).key()
    }
}

/// A conversation's name in annotations: hex of its key's SHA-256, cut.
pub fn thread_hash(thread: &str) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(thread.as_bytes())
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A note typed, as it's kept: trimmed, without control characters but
/// line breaks and tabs; `None` when empty. Too long is an error.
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
        t!("team-note-too-long", most = MAX_NOTE_BYTES / 1024)
    );
    Ok(Some(text.to_owned()))
}

/// `typed` as a member: `Name <address>` or an address. `None` when there's
/// no address in it.
pub fn parse_member(typed: &str) -> Option<Member> {
    let typed = typed.trim();
    let (name, address) = match typed.rsplit_once('<') {
        Some((name, rest)) => (
            name.trim().trim_matches('"').trim(),
            rest.trim_end_matches('>'),
        ),
        None => ("", typed),
    };
    let address = crate::manage::compose_rules::normalize_address(address)?;
    encode_address(&address)?;
    Some(Member {
        name: name.chars().filter(|c| !c.is_control()).take(100).collect(),
        address,
    })
}

/// Whether a note or removal read from elsewhere can be kept.
fn sound(n: &TeamNote) -> bool {
    !n.id.is_empty()
        && n.id.len() <= 80
        && shareable(&n.thread)
        && n.text.len() <= MAX_NOTE_BYTES
        && n.author.len() <= 320
        && n.name.len() <= 400
        && n.folder.len() <= 1000
}

/// What a folder that keeps notes itself holds: its own notes, and every
/// removal (ids only, gone after `GONE_FOR_MS`).
fn of_folder(list: &Stamped<TeamNote>, folder: &str) -> Stamped<TeamNote> {
    let mut out = Stamped {
        entries: list
            .entries
            .iter()
            .filter(|n| n.folder == folder)
            .cloned()
            .collect(),
        gone: list.gone.clone(),
    };
    out.normalize();
    out
}

/// The part of `list` belonging to conversation `thread` (by its hash).
fn of_thread(list: &Stamped<TeamNote>, thread: &str) -> Stamped<TeamNote> {
    let prefix = format!("{}.", thread_hash(thread));
    let mut out = Stamped {
        entries: list
            .entries
            .iter()
            .filter(|n| n.thread == thread)
            .cloned()
            .collect(),
        gone: list
            .gone
            .iter()
            .filter(|g| g.message_id.starts_with(&prefix))
            .cloned()
            .collect(),
    };
    out.normalize();
    out
}

fn notes_key(account: &str) -> String {
    format!("team_notes:{account}")
}
fn state_key(account: &str) -> String {
    format!("team_notes_synced:{account}")
}
fn metadata_key(account: &str) -> String {
    format!("team_metadata:{account}")
}

fn load_list(b: &Backend, account: &str) -> Stamped<TeamNote> {
    let mut list: Stamped<TeamNote> = b
        .store
        .preference(&notes_key(account))
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    list.entries.retain(sound);
    list.normalize();
    list
}
fn store_list(b: &Backend, account: &str, list: &Stamped<TeamNote>) -> Result<()> {
    let mut list = list.clone();
    list.entries.retain(sound);
    list.gone.retain(|g| g.message_id.len() <= 80);
    if list.is_empty() {
        return b.store.remove_preference(&notes_key(account));
    }
    b.store
        .set_preference(&notes_key(account), &serde_json::to_string(&list)?)
}
fn check_list(_: &Backend, list: &Stamped<TeamNote>) -> Result<()> {
    ensure!(
        list.entries.iter().all(sound),
        t!("team-notes-cant-be-read")
    );
    Ok(())
}

/// Internal notes kept as a list (servers without METADATA).
pub(crate) static TEAM_NOTES_LIST: ListKind<TeamNote> = ListKind {
    note: "team-notes",
    entry: LIST_ENTRY,
    gone_entry: None,
    state_key,
    load: load_list,
    store: store_list,
    guard: &NOTES,
    always_lock: false,
    codec: None,
    check: Some(check_list),
    every: 2 * 60,
};

/// Reads an annotation's value on a folder.
fn read_entry(c: &mut Connection, folder: &str, entry: &str) -> Result<Option<String>> {
    let wire = c.wire(folder);
    let values = get_metadata(&mut c.session, &wire, &[entry])?;
    Ok(values
        .into_iter()
        .find(|(e, _)| e.eq_ignore_ascii_case(entry))
        .and_then(|(_, v)| v)
        .filter(|v| v.len() <= super::shared::METADATA_MAX))
}

fn write_entry(c: &mut Connection, folder: &str, entry: &str, value: Option<&str>) -> Result<bool> {
    let wire = c.wire(folder);
    c.set_metadata(&wire, entry, value)
}

impl Backend {
    /// The folders used as team inboxes on this computer.
    pub fn team_folders(&self) -> Vec<TeamFolder> {
        self.store
            .preference(FOLDERS)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    /// Uses `mailbox` of `account` as a team inbox, or stops.
    pub fn set_team_folder(&self, account: &str, mailbox: &Mailbox, on: bool) -> Result<()> {
        let folder = TeamFolder {
            account: account.to_owned(),
            mailbox: mailbox.key(),
        };
        let mut folders = self.team_folders();
        folders.retain(|f| *f != folder);
        if on {
            folders.push(folder);
        }
        if folders.is_empty() {
            self.store.remove_preference(FOLDERS)
        } else {
            self.store
                .set_preference(FOLDERS, &serde_json::to_string(&folders)?)
        }
    }
    /// What the person set as who they are to their team, as typed.
    pub fn team_member_setting(&self) -> String {
        self.store.preference(MEMBER).unwrap_or_default()
    }
    /// Sets who the person is to their team (empty: each account's own
    /// name and address).
    pub fn set_team_member(&self, typed: &str) -> Result<()> {
        if typed.trim().is_empty() {
            return self.store.remove_preference(MEMBER);
        }
        ensure!(
            parse_member(typed).is_some(),
            t!("team-member-not-an-address")
        );
        self.store.set_preference(MEMBER, typed.trim())
    }
    /// Who the person is to the team working in `a`'s folders: as set,
    /// else the account's own name and address.
    pub fn team_member(&self, a: &Account) -> Member {
        parse_member(&self.team_member_setting()).unwrap_or_else(|| Member {
            name: a.name.clone(),
            address: a.email.trim().to_lowercase(),
        })
    }

    /// Sets a conversation's status and assignee on its messages in the
    /// team folder (`thread`, all of account `a`).
    pub fn set_thread_state(
        &self,
        a: &Account,
        thread: &[Mail],
        state: &ThreadState,
    ) -> Result<()> {
        if let Some(who) = &state.assignee {
            ensure!(
                encode_address(who).is_some(),
                t!("team-member-not-an-address")
            );
        }
        let wanted = labels_for(state);
        // Each label taken off or put on, with the messages it changes.
        let mut changes: Vec<(String, bool, Vec<Mail>)> = Vec::new();
        let mut add = |label: &str, on: bool, m: &Mail| match changes
            .iter_mut()
            .find(|(l, o, _)| l.eq_ignore_ascii_case(label) && *o == on)
        {
            Some((_, _, ms)) => ms.push(m.clone()),
            None => changes.push((label.to_owned(), on, vec![m.clone()])),
        };
        for m in thread.iter().filter(|m| !m.pending) {
            for l in m.labels() {
                let stale = (starts_with_ignore_case(l, ASSIGNEE)
                    || l.eq_ignore_ascii_case(WAITING)
                    || l.eq_ignore_ascii_case(RESOLVED))
                    && !wanted.iter().any(|w| w.eq_ignore_ascii_case(l));
                if stale {
                    add(l, false, m);
                }
            }
            for w in &wanted {
                if !m.labels().iter().any(|l| l.eq_ignore_ascii_case(w)) {
                    add(w, true, m);
                }
            }
        }
        // Off first: a teammate reading in between sees less, not both.
        changes.sort_by_key(|(_, on, _)| *on);
        for (label, on, mails) in changes {
            self.change_many(a, &mails, Change::Label(label, on))?;
        }
        Ok(())
    }

    /// Writes a reopened conversation's state back to its messages (and
    /// gives newer ones the assignee), so every teammate's list says it.
    /// Returns whether anything changed.
    pub fn carry_thread_state(&self, a: &Account, thread: &[Mail]) -> Result<bool> {
        let refs: Vec<&Mail> = thread.iter().collect();
        let state = thread_state(&refs);
        if state.status == Status::Unassigned && state.assignee.is_none() && !state.reopened {
            return Ok(false);
        }
        let wanted = labels_for(&state);
        let same = thread.iter().filter(|m| !m.pending).all(|m| {
            let team: Vec<&SharedStr> = m
                .labels()
                .iter()
                .filter(|l| {
                    is_team_label(l)
                        && !starts_with_ignore_case(l, REPLYING)
                        && !l.eq_ignore_ascii_case(NOTES_KEYWORD)
                })
                .collect();
            team.len() == wanted.len()
                && wanted
                    .iter()
                    .all(|w| team.iter().any(|l| l.eq_ignore_ascii_case(w)))
        });
        if same {
            return Ok(false);
        }
        self.set_thread_state(a, thread, &state)?;
        Ok(true)
    }

    /// Whether `a`'s team notes and replying marks go in annotations on the
    /// folder (IMAP with METADATA that takes shared ones).
    fn team_metadata(&self, a: &Account) -> Result<bool> {
        if !a.imap() || self.store.preference(&metadata_key(&a.id)).as_deref() == Some("0") {
            return Ok(false);
        }
        self.with_imap(a, |c| Ok(c.extensions()?.metadata))
    }
    fn refuse_team_metadata(&self, a: &Account) {
        let _ = self.store.set_preference(&metadata_key(&a.id), "0");
    }

    /// A conversation's notes as kept here, oldest first.
    pub fn team_notes_here(&self, account: &str, thread: &str) -> Vec<TeamNote> {
        let mut notes: Vec<TeamNote> = load_list(self, account)
            .entries
            .into_iter()
            .filter(|n| n.thread == thread)
            .collect();
        notes.sort_by(|x, y| x.at.cmp(&y.at).then_with(|| x.id.cmp(&y.id)));
        notes
    }

    /// Merges `theirs` into the notes kept here; returns the merged list.
    fn merge_team_notes(
        &self,
        account: &str,
        theirs: Stamped<TeamNote>,
    ) -> Result<Stamped<TeamNote>> {
        let _held = NOTES.lock().unwrap_or_else(|e| e.into_inner());
        let ours = load_list(self, account);
        let merged = ours.clone().merge(theirs, now_ms());
        if merged != ours {
            store_list(self, account, &merged)?;
        }
        Ok(merged)
    }

    /// Reads conversation `thread`'s notes from the server and merges them
    /// with those here; `m` is one of its messages in the team folder.
    /// Where they're kept as a list, it's shared when due (`force`: now).
    pub fn read_team_notes(
        &self,
        a: &Account,
        m: &Mail,
        thread: &str,
        force: bool,
    ) -> Result<Vec<TeamNote>> {
        if shareable(thread) {
            self.share_thread_notes(a, m, thread, force)?;
        }
        Ok(self.team_notes_here(&a.id, thread))
    }

    /// Adds a note to conversation `thread`, and shares it.
    pub fn add_team_note(
        &self,
        a: &Account,
        m: &Mail,
        thread: &str,
        text: &str,
    ) -> Result<Vec<TeamNote>> {
        let Some(text) = clean_note(text)? else {
            return Ok(self.team_notes_here(&a.id, thread));
        };
        let me = self.team_member(a);
        let now = now_ms();
        let note = TeamNote {
            id: format!("{}.{}", thread_hash(thread), uuid::Uuid::new_v4().simple()),
            thread: thread.to_owned(),
            folder: mailbox_key_of(m),
            author: me.address,
            name: me.name,
            text,
            at: now,
            changed: now,
        };
        {
            let _held = NOTES.lock().unwrap_or_else(|e| e.into_inner());
            let mut list = load_list(self, &a.id);
            let thread_size = serde_json::to_string(&of_thread(&list, thread))?.len();
            ensure!(
                thread_size + note.text.len() + 200 <= MAX_THREAD_NOTES_BYTES,
                t!("team-too-many-notes")
            );
            ensure!(
                serde_json::to_string(&list)?.len() + note.text.len() <= MOST_NOTES_BYTES,
                t!("team-too-many-notes")
            );
            list.entries.push(note);
            store_list(self, &a.id, &list)?;
        }
        if shareable(thread) {
            self.share_thread_notes(a, m, thread, true)?;
        }
        Ok(self.team_notes_here(&a.id, thread))
    }

    /// Removes one of conversation `thread`'s notes (by `id`), and shares
    /// that.
    pub fn remove_team_note(
        &self,
        a: &Account,
        m: &Mail,
        thread: &str,
        id: &str,
    ) -> Result<Vec<TeamNote>> {
        {
            let _held = NOTES.lock().unwrap_or_else(|e| e.into_inner());
            let mut list = load_list(self, &a.id);
            list.entries.retain(|n| n.id != id);
            let now = now_ms();
            list.gone
                .retain(|g| g.message_id != id && g.at > now - GONE_FOR_MS);
            list.gone.push(Gone {
                message_id: id.to_owned(),
                at: now,
            });
            store_list(self, &a.id, &list)?;
        }
        if shareable(thread) {
            self.share_thread_notes(a, m, thread, true)?;
        }
        Ok(self.team_notes_here(&a.id, thread))
    }

    /// Shares conversation `thread`'s notes: through its folder's
    /// annotation (read, merged, written back where it differs), else as
    /// the account's list.
    fn share_thread_notes(&self, a: &Account, m: &Mail, thread: &str, force: bool) -> Result<()> {
        if !Backend::shares_lists(a) {
            return Ok(());
        }
        if !(self.team_metadata(a)? && !m.remote_folder.is_empty()) {
            if a.imap()
                && !m.remote_folder.is_empty()
                && self.share_folder_notes(a, &m.remote_folder, &mailbox_key_of(m), force)?
            {
                return Ok(());
            }
            self.sync_list(a, &TEAM_NOTES_LIST, force)?;
            return Ok(());
        }
        let entry = format!("{NOTES_ENTRY}{}", thread_hash(thread));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let folder = m.remote_folder.to_string();
        let raw = self.with_imap(a, |c| read_entry(c, &folder, &entry))?;
        let mut theirs: Stamped<TeamNote> = raw
            .as_deref()
            .and_then(|r| serde_json::from_str(r).ok())
            .unwrap_or_default();
        // Only this conversation's, and only what could be kept.
        theirs.entries.retain(|n| n.thread == thread && sound(n));
        theirs.normalize();
        let merged = of_thread(&self.merge_team_notes(&a.id, theirs.clone())?, thread);
        if merged == theirs {
            return Ok(());
        }
        let json = super::notes::ascii_json(&serde_json::to_string(&merged)?);
        let value = (!merged.is_empty()).then_some(json.as_str());
        let kept = self.with_imap(a, |c| write_entry(c, &folder, &entry, value))?;
        if !kept {
            // The server keeps no shared annotations here after all.
            self.refuse_team_metadata(a);
            drop(_operation);
            return self.share_thread_notes(a, m, thread, true);
        }
        Ok(())
    }

    /// Shares a team folder's notes through a read message in the folder
    /// itself (IMAP without METADATA): every notes message found there
    /// merged with the notes here, and, where that differs from what the
    /// folder holds, a new one put in and the old ones removed. Read again
    /// only every `FOLDER_NOTES_EVERY_MS` unless `force`. False where the
    /// folder can't keep it (no new keywords, read-only): the caller keeps
    /// the notes elsewhere.
    fn share_folder_notes(
        &self,
        a: &Account,
        folder: &str,
        key: &str,
        force: bool,
    ) -> Result<bool> {
        let now = now_ms();
        let place = (a.id.clone(), folder.to_owned());
        {
            let mut shared = FOLDER_SHARED.lock().unwrap_or_else(|e| e.into_inner());
            let last = shared.iter().find(|(p, _)| *p == place).map(|(_, at)| *at);
            if !force && last.is_some_and(|at| now - at < FOLDER_NOTES_EVERY_MS) {
                return Ok(true);
            }
            shared.retain(|(p, _)| *p != place);
            shared.truncate(255);
            shared.push((place, now));
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let selected = c.select(folder)?;
            if !selected.keeps(NOTES_KEYWORD) || selected.read_only {
                return Ok(false);
            }
            let marked = format!(
                "HEADER {} {}",
                super::notes::NOTE_HEADER,
                quote(NOTES_KIND)?
            );
            let mut uids: Vec<u32> = match c.uid_search(&marked) {
                Ok(found) => found.into_iter().collect(),
                Err(ImapError::No(_) | ImapError::Bad(_)) => c
                    .uid_search(&format!("KEYWORD {NOTES_KEYWORD}"))?
                    .into_iter()
                    .collect(),
                Err(e) => return Err(e.into()),
            };
            uids.sort_unstable();
            let uids: Vec<u32> = uids.into_iter().rev().take(MOST_FOLDER_NOTES).collect();
            let mut theirs = Stamped::default();
            let mut read = Vec::new();
            if !uids.is_empty() {
                let small: Vec<u32> =
                    uid_fetch_rows(&mut c.session, &uid_ranges(&uids), "(UID RFC822.SIZE)")?
                        .into_iter()
                        .filter(|r| r.size.is_some_and(|s| s <= MAX_FOLDER_NOTE))
                        .map(|r| r.uid)
                        .collect();
                if !small.is_empty() {
                    let fetched = c
                        .session
                        .uid_fetch(uid_ranges(&small), "(UID BODY.PEEK[])")?;
                    for f in fetched.iter() {
                        let (Some(uid), Some(raw)) = (f.uid, f.body()) else {
                            continue;
                        };
                        let Some(data) = super::notes::note_data(raw, NOTES_KIND) else {
                            continue;
                        };
                        let mut list: Stamped<TeamNote> =
                            serde_json::from_str(&data).unwrap_or_default();
                        // What another computer wrote here is this folder's.
                        list.entries.retain(sound);
                        for n in &mut list.entries {
                            n.folder = key.to_owned();
                        }
                        theirs = theirs.merge(list, now);
                        read.push(uid);
                    }
                }
            }
            theirs.normalize();
            let merged = of_folder(&self.merge_team_notes(&a.id, theirs.clone())?, key);
            if merged == theirs && read.len() <= 1 {
                return Ok(true);
            }
            if merged.is_empty() && read.is_empty() {
                return Ok(true);
            }
            let raw =
                super::notes::note_message(NOTES_KIND, &a.email, &serde_json::to_string(&merged)?);
            let wire = c.wire(folder);
            c.append_heard(
                &wire,
                &raw,
                &[
                    imap_types::flag::Flag::Seen,
                    imap_types::flag::Flag::Keyword(imap_types::core::Atom::unvalidated(
                        NOTES_KEYWORD,
                    )),
                ],
            )?;
            if !read.is_empty() {
                c.select(folder)?;
                // Left where they can't be removed: read and merged again.
                let _ = c.erase(&read);
            }
            Ok(true)
        })
    }

    /// The server name of a team folder of `a` (`Mailbox::key`), for IMAP.
    fn team_folder_name(&self, a: &Account, key: &str) -> Result<Option<String>> {
        match mailbox_of_key(key) {
            Some(Mailbox::Remote(name)) => Ok(Some(name)),
            Some(Mailbox::Standard(f)) if !f.is_virtual() => self
                .with_imap(a, |c| c.standard_folder(a.provider, f))
                .map(Some),
            _ => Ok(None),
        }
    }

    /// Shares the notes kept as a list when due: the window's look now and
    /// then. Returns whether any changed here.
    pub fn share_team_notes(&self, a: &Account) -> Result<bool> {
        let folders: Vec<TeamFolder> = self
            .team_folders()
            .into_iter()
            .filter(|f| f.account == a.id)
            .collect();
        if folders.is_empty() || !Backend::shares_lists(a) || self.team_metadata(a)? {
            return Ok(false);
        }
        let before = load_list(self, &a.id).fingerprint();
        let mut elsewhere = !a.imap();
        if a.imap() {
            for f in &folders {
                let kept = match self.team_folder_name(a, &f.mailbox)? {
                    Some(name) => self.share_folder_notes(a, &name, &f.mailbox, false)?,
                    None => false,
                };
                elsewhere |= !kept;
            }
        }
        if elsewhere {
            self.sync_list(a, &TEAM_NOTES_LIST, false)?;
        }
        Ok(load_list(self, &a.id).fingerprint() != before)
    }

    /// Writes back the state of every conversation among a team folder's
    /// newest `CARRY_ROWS` messages that a newer message reopened, or whose
    /// newer messages lack its labels. Returns whether any changed.
    pub fn carry_team_folder(&self, a: &Account, key: &str) -> Result<bool> {
        let Some(mailbox) = mailbox_of_key(key) else {
            return Ok(false);
        };
        let mut threads: HashMap<String, Vec<Mail>> = HashMap::new();
        for m in self.store.newest_summaries(&a.id, mailbox, CARRY_ROWS)? {
            if !m.pending && !is_notes_message(m.labels()) {
                threads.entry(thread_key(&m)).or_default().push(m);
            }
        }
        let mut changed = false;
        for messages in threads.into_values() {
            if messages
                .iter()
                .any(|m| state_of_labels(m.labels()).is_some())
            {
                changed |= self.carry_thread_state(a, &messages)?;
            }
        }
        Ok(changed)
    }

    /// Takes every replying label off conversation `thread`'s messages:
    /// for a mark left behind by a teammate's Picacho that quit.
    pub fn clear_replying(&self, a: &Account, messages: &[Mail]) -> Result<()> {
        let mut labels: Vec<(String, Vec<Mail>)> = Vec::new();
        for m in messages {
            let Some(m) = self.store.message(&m.id)? else {
                continue;
            };
            for l in m.labels() {
                if !starts_with_ignore_case(l, REPLYING) {
                    continue;
                }
                match labels.iter_mut().find(|(x, _)| x.as_str() == &**l) {
                    Some((_, ms)) => ms.push(m.clone()),
                    None => labels.push((l.to_string(), vec![m.clone()])),
                }
            }
        }
        for (label, mails) in labels {
            self.change_many(a, &mails, Change::Label(label, false))?;
        }
        Ok(())
    }

    /// Who else is replying to conversation `thread` now: `messages` are
    /// its messages in the team folder (newest last or in any order).
    pub fn replying_now(
        &self,
        a: &Account,
        messages: &[Mail],
        thread: &str,
    ) -> Result<Vec<Replying>> {
        let me = self.team_member(a).address;
        let mut out: Vec<Replying> = Vec::new();
        let Some(newest) = messages
            .iter()
            .filter(|m| !m.pending)
            .max_by_key(|m| m.date)
        else {
            return Ok(out);
        };
        if shareable(thread) && self.team_metadata(a)? && !newest.remote_folder.is_empty() {
            let entry = format!("{REPLYING_ENTRY}{}", thread_hash(thread));
            let folder = newest.remote_folder.to_string();
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let raw = self.with_imap(a, |c| read_entry(c, &folder, &entry))?;
            let now = now_ms();
            out.extend(
                raw.as_deref()
                    .and_then(|r| serde_json::from_str::<Vec<Replying>>(r).ok())
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|r| r.until > now && r.who != me && r.who.len() <= 320)
                    .take(MAX_REPLYING),
            );
        }
        for m in messages {
            for who in replying_in_labels(m.labels()) {
                if who != me && !out.iter().any(|r| r.who == who) && out.len() < MAX_REPLYING {
                    out.push(Replying {
                        who,
                        name: String::new(),
                        until: 0,
                    });
                }
            }
        }
        for r in &mut out {
            r.name = r
                .name
                .chars()
                .filter(|c| !c.is_control())
                .take(100)
                .collect();
        }
        Ok(out)
    }

    /// Says (or stops saying) that the person is replying to conversation
    /// `thread`; said again within `REPLYING_REFRESH_MS` while it holds.
    pub fn set_replying(
        &self,
        a: &Account,
        messages: &[Mail],
        thread: &str,
        on: bool,
    ) -> Result<()> {
        let me = self.team_member(a);
        let Some(newest) = messages
            .iter()
            .filter(|m| !m.pending)
            .max_by_key(|m| m.date)
        else {
            return Ok(());
        };
        if shareable(thread) && self.team_metadata(a)? && !newest.remote_folder.is_empty() {
            let entry = format!("{REPLYING_ENTRY}{}", thread_hash(thread));
            let folder = newest.remote_folder.to_string();
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let kept = self.with_imap(a, |c| {
                let now = now_ms();
                let mut list: Vec<Replying> = read_entry(c, &folder, &entry)?
                    .as_deref()
                    .and_then(|r| serde_json::from_str(r).ok())
                    .unwrap_or_default();
                list.retain(|r| r.until > now && r.who != me.address);
                list.truncate(MAX_REPLYING - 1);
                if on {
                    list.push(Replying {
                        who: me.address.clone(),
                        name: me.name.clone(),
                        until: now + REPLYING_FOR_MS,
                    });
                }
                let json = super::notes::ascii_json(&serde_json::to_string(&list)?);
                write_entry(
                    c,
                    &folder,
                    &entry,
                    (!list.is_empty()).then_some(json.as_str()),
                )
            })?;
            if kept {
                return Ok(());
            }
            self.refuse_team_metadata(a);
        }
        let Some(encoded) = encode_address(&me.address) else {
            return Ok(());
        };
        let label = format!("{REPLYING}{encoded}");
        // As the store has them now: the label may have come since they
        // were read.
        let fresh: Vec<Mail> = messages
            .iter()
            .map(|m| {
                self.store
                    .message(&m.id)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| m.clone())
            })
            .collect();
        let messages = fresh.as_slice();
        let newest = messages
            .iter()
            .find(|m| m.id == newest.id)
            .unwrap_or(newest);
        let mut marks = self.replying_marks();
        if on {
            if newest
                .labels()
                .iter()
                .any(|l| l.eq_ignore_ascii_case(&label))
            {
                return Ok(());
            }
            marks.retain(|(_, id, _)| *id != newest.id);
            marks.push((a.id.clone(), newest.id.clone(), label.clone()));
            self.save_replying_marks(&marks)?;
            self.change_many(a, std::slice::from_ref(newest), Change::Label(label, true))
        } else {
            let marked: Vec<Mail> = messages
                .iter()
                .filter(|m| m.labels().iter().any(|l| l.eq_ignore_ascii_case(&label)))
                .cloned()
                .collect();
            marks.retain(|(_, id, _)| !messages.iter().any(|m| m.id == *id));
            self.save_replying_marks(&marks)?;
            if marked.is_empty() {
                return Ok(());
            }
            // The label as the server spells it (JMAP lowercases).
            let spelled = marked[0]
                .labels()
                .iter()
                .find(|l| l.eq_ignore_ascii_case(&label))
                .map_or(label, |l| l.to_string());
            self.change_many(a, &marked, Change::Label(spelled, false))
        }
    }

    fn replying_marks(&self) -> Vec<(String, String, String)> {
        self.store
            .preference(MARKS)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save_replying_marks(&self, marks: &[(String, String, String)]) -> Result<()> {
        if marks.is_empty() {
            self.store.remove_preference(MARKS)
        } else {
            self.store
                .set_preference(MARKS, &serde_json::to_string(marks)?)
        }
    }

    /// Takes off the replying labels left from before (Picacho quit with a
    /// reply open), for `accounts`. Marks of accounts not reachable now
    /// stay for the next time.
    pub fn clear_replying_marks(&self, accounts: &[Account]) -> Result<()> {
        let mut left = Vec::new();
        for (account, id, label) in self.replying_marks() {
            let Some(a) = accounts.iter().find(|a| a.id == account) else {
                continue;
            };
            let Some(m) = self.store.message(&id)? else {
                continue;
            };
            let Some(spelled) = m
                .labels()
                .iter()
                .find(|l| l.eq_ignore_ascii_case(&label))
                .map(|l| l.to_string())
            else {
                continue;
            };
            if self
                .change_many(a, &[m], Change::Label(spelled, false))
                .is_err()
            {
                left.push((account, id, label));
            }
        }
        self.save_replying_marks(&left)
    }
}

#[cfg(test)]
#[path = "team_tests.rs"]
mod tests;
