//! Work done while offline. What couldn't reach the server shows here at
//! once and is queued, in order, to be sent with the next connection,
//! before anything else (a sync, another change), so the server catches
//! up before anything is read from it:
//!
//! - messages' flags, labels, marks and moves (`QueuedChange`);
//! - folders made, renamed, moved, subscribed to and deleted, messages
//!   deleted for good (Trash and Spam emptied too), and the account's
//!   server filters (`Action`), in the account's own queue, so they reach
//!   it in the order they were made: a folder is made before mail moves
//!   into it or a filter files into it;
//! - events, tasks and contacts saved or deleted, in each calendar or
//!   contacts source's queue (`calendar_queue`, `contacts_queue`).
//!
//! Nothing is let go for its age: a change waits however long the
//! connection takes, and what makes that safe is how each is replayed. A
//! STORE is the same however often it is sent; a MOVE or deletion of UIDs
//! the server no longer has (its reply was lost, or another app got there
//! first) changes nothing. Events and cards are written with the version
//! they had when changed (If-Match), so an edit made elsewhere meanwhile
//! isn't overwritten. A folder deleted offline is deleted only if no mail
//! arrived in it since (its UIDVALIDITY and UIDNEXT, over IMAP), and an
//! emptied Trash deletes just the messages it showed. What the server
//! refuses is let go and said (`offline_problems`): the next sync shows the
//! server's state.
//!
//! A queue is a row per change in `offline_changes`, read a page at a time
//! (`PAGE`), and bounded (`MOST_ROWS`, `MOST_COUNTED`): past that, a change
//! fails as it would without a queue rather than growing it without end.
//!
//! Two other parts of working offline live apart: messages sent while
//! offline wait in the Outbox, with the drafts, and go as soon as a
//! connection lets them (`outbox`); and what each folder keeps for
//! reading offline, how far back and with or without attachments, is its
//! policy's (`manage::offline_policy`).
use super::pim_sources::{self, Pim};
use super::*;
use crate::sync::caldav::Stored;
use crate::sync::carddav::Card;
use crate::sync::sieve;
use std::cell::RefCell;

/// The kinds of queued rows (`offline_changes.kind`); a message change's is
/// empty, as rows queued before there were others are.
pub const KIND_FOLDER: &str = "folder";
pub const KIND_DELETE: &str = "delete";
pub const KIND_FILTERS: &str = "filters";
pub const KIND_EVENT: &str = "event";
pub const KIND_CONTACT: &str = "contact";

/// The most rows a queue keeps, and the most changes (messages, for a
/// change to many) they may count together.
const MOST_ROWS: usize = 10_000;
const MOST_COUNTED: usize = 250_000;
/// Rows read at a time while a queue is replayed.
const PAGE: usize = 16;
/// The most messages one row holds: a change to more is queued as several
/// rows, so replaying never reads more than `PAGE` × this into memory.
const ROW_MESSAGES: usize = 500;
/// The most problems kept for showing, per queue: the newest.
const MOST_PROBLEMS: usize = 50;
/// The most of an error's text a problem keeps.
const PROBLEM_TEXT: usize = 1_000;

/// One queued change and the messages it applies to, as they were when
/// it was made (without their bodies).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct QueuedChange {
    pub mails: Vec<Mail>,
    pub change: Change,
    /// When it was made, seconds since the epoch.
    pub at: i64,
    /// How far the cache had seen each IMAP mailbox the messages are in
    /// change when it was made (its HIGHESTMODSEQ, CONDSTORE): sent as
    /// UNCHANGEDSINCE (RFC 7162 §3.1.3), so a message another app changed
    /// since keeps that change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen: Vec<SeenMailbox>,
    /// The JMAP Email state the cache had seen the messages in when it
    /// was made: its replay is conditional on it (`ifInState`), so a
    /// message moved elsewhere since isn't moved again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_state: Option<String>,
}

/// Where the messages an IMAP replay changed are kept between runs
/// (`mailbox:validity:uid`), until its queue is empty.
pub(super) fn replayed_key(account: &str) -> String {
    format!("offline_replayed:{account}")
}

/// A queued change's replay, sent conditionally (UNCHANGEDSINCE): how
/// far the cache had seen its mailboxes when it was made, and the
/// messages the replay changed already (`mailbox:validity:uid`).
pub(super) struct Since<'a> {
    pub(super) seen: &'a [SeenMailbox],
    pub(super) ours: &'a mut std::collections::HashSet<String>,
}

/// An IMAP mailbox as the cache last saw it: its generation
/// (UIDVALIDITY) and HIGHESTMODSEQ.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SeenMailbox {
    pub mailbox: String,
    pub validity: u32,
    pub modseq: u64,
}

/// One queued action other than a message change, and when it was made.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct QueuedAction {
    pub action: Action,
    pub at: i64,
}

/// A folder's state when it was deleted offline, so the deletion goes
/// ahead only if no mail arrived in it since (IMAP).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FolderGuard {
    pub validity: u32,
    /// Its UIDNEXT; 0 where it wasn't known.
    pub uid_next: u32,
    pub exists: u32,
}
impl FolderGuard {
    /// Whether the folder, now `validity`, `uid_next` and `exists`, has
    /// had mail arrive since (or is another folder of the same name).
    pub fn grew(&self, validity: u32, uid_next: Option<u32>, exists: u32) -> bool {
        if validity != self.validity {
            return true;
        }
        match uid_next {
            Some(next) if self.uid_next > 0 => next > self.uid_next,
            _ => exists > self.exists,
        }
    }
}

/// What can be done offline besides changing messages. Folder names are
/// the server's (`RemoteFolder::name`); `provisional` is the name a new or
/// renamed folder is shown with until the server says its own, and
/// `separator` the hierarchy delimiter it was worked out with.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Action {
    CreateFolder {
        parent: Option<String>,
        leaf: String,
        provisional: String,
        separator: String,
    },
    RenameFolder {
        name: String,
        leaf: String,
        provisional: String,
        separator: String,
    },
    /// Under another folder, or to the top (JMAP).
    MoveFolder {
        name: String,
        parent: Option<String>,
        provisional: String,
        separator: String,
    },
    /// Subscribed to or not (JMAP).
    SubscribeFolder {
        name: String,
        subscribed: bool,
    },
    DeleteFolder {
        name: String,
        separator: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        guard: Option<FolderGuard>,
    },
    /// Messages deleted for good, as they were (without their bodies).
    DeleteForever {
        mails: Vec<Mail>,
    },
    /// The account's filters and vacation reply, the whole set; `script`
    /// is a script written by hand (`Filters::raw`, which the filters'
    /// own JSON leaves out).
    SaveFilters {
        filters: sieve::Filters,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        script: Option<String>,
    },
    /// An event or task saved in `calendar` of the calendar server at
    /// `server` (its address: a queue whose source now has another server
    /// isn't sent to it).
    SaveEvent {
        server: String,
        calendar: String,
        stored: Stored,
        /// Saved by an import: no invitations go out when it's sent
        /// (`calendar::quietly`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        quiet: bool,
    },
    DeleteEvent {
        server: String,
        stored: Stored,
    },
    /// A card saved, new ones going to address book `book` (empty: the
    /// server's own choice).
    SaveContact {
        server: String,
        book: String,
        card: Card,
    },
    DeleteContact {
        server: String,
        card: Card,
    },
}

impl Action {
    /// Its row's kind (`offline_changes.kind`).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::CreateFolder { .. }
            | Self::RenameFolder { .. }
            | Self::MoveFolder { .. }
            | Self::SubscribeFolder { .. }
            | Self::DeleteFolder { .. } => KIND_FOLDER,
            Self::DeleteForever { .. } => KIND_DELETE,
            Self::SaveFilters { .. } => KIND_FILTERS,
            Self::SaveEvent { .. } | Self::DeleteEvent { .. } => KIND_EVENT,
            Self::SaveContact { .. } | Self::DeleteContact { .. } => KIND_CONTACT,
        }
    }
    /// The item it is for (`offline_changes.item`), whose earlier saves a
    /// later one replaces: an event in its calendar, a card, the filters.
    pub fn item(&self) -> String {
        match self {
            Self::SaveFilters { .. } => KIND_FILTERS.to_owned(),
            Self::SaveEvent {
                calendar, stored, ..
            } => event_item(&stored.event.uid, calendar),
            Self::DeleteEvent { stored, .. } => event_item(&stored.event.uid, &stored.calendar),
            Self::SaveContact { card, .. } | Self::DeleteContact { card, .. } => card.uid.clone(),
            _ => String::new(),
        }
    }
    /// How many changes it counts as (`offline_changes.messages`).
    fn count(&self) -> usize {
        match self {
            Self::DeleteForever { mails } => mails.len().max(1),
            _ => 1,
        }
    }
    /// Whether it saves an item whole (so a later save of it replaces it).
    fn saves(&self) -> bool {
        matches!(
            self,
            Self::SaveFilters { .. } | Self::SaveEvent { .. } | Self::SaveContact { .. }
        )
    }
    /// What it does, for saying what couldn't be done.
    pub fn describe(&self) -> String {
        let title = |s: &Stored| {
            let t = s.event.summary.trim();
            if t.is_empty() {
                s.event.uid.clone()
            } else {
                t.to_owned()
            }
        };
        let person = |c: &Card| {
            if !c.name.trim().is_empty() {
                c.name.trim().to_owned()
            } else {
                c.emails.first().cloned().unwrap_or_else(|| c.uid.clone())
            }
        };
        match self {
            Self::CreateFolder { leaf, .. } => {
                t!("manage-offline-making-the-folder", folder = leaf.trim())
            }
            Self::RenameFolder {
                name,
                leaf,
                separator,
                ..
            } => t!(
                "manage-offline-renaming-the-folder",
                folder = folder_label(name, separator),
                name = leaf.trim()
            ),
            Self::MoveFolder {
                name, separator, ..
            } => t!(
                "manage-offline-moving-the-folder",
                folder = folder_label(name, separator)
            ),
            Self::SubscribeFolder { name, subscribed } => t!(
                "manage-offline-subscribing-to-the-folder",
                folder = folder_label(name, "/"),
                subscribed = if *subscribed { "yes" } else { "no" }
            ),
            Self::DeleteFolder {
                name, separator, ..
            } => t!(
                "manage-offline-deleting-the-folder",
                folder = folder_label(name, separator)
            ),
            Self::DeleteForever { mails } => {
                t!("manage-offline-deleting-messages", count = mails.len())
            }
            Self::SaveFilters { .. } => t!("manage-offline-saving-the-filters").to_owned(),
            Self::SaveEvent { stored, .. } => t!(
                "manage-offline-saving",
                kind = if stored.event.task { "task" } else { "event" },
                title = title(stored)
            ),
            Self::DeleteEvent { stored, .. } => t!(
                "manage-offline-deleting",
                kind = if stored.event.task { "task" } else { "event" },
                title = title(stored)
            ),
            Self::SaveContact { card, .. } => t!(
                "manage-offline-saving",
                kind = "contact",
                title = person(card)
            ),
            Self::DeleteContact { card, .. } => t!(
                "manage-offline-deleting",
                kind = "contact",
                title = person(card)
            ),
        }
    }
}

/// An event's item in its queue: its UID in its calendar. None without a
/// UID, so events without one are never taken for each other.
pub fn event_item(uid: &str, calendar: &str) -> String {
    if uid.is_empty() {
        String::new()
    } else {
        format!("{uid}\u{1f}{calendar}")
    }
}

/// A folder's name as shown: its last part, decoded.
fn folder_label(name: &str, separator: &str) -> String {
    let last = if separator.is_empty() {
        name
    } else {
        name.rsplit(separator).next().unwrap_or(name)
    };
    decode_name(last)
}

/// A queued row as read.
pub(super) enum Queued {
    Change(QueuedChange),
    Action(Box<QueuedAction>),
}

/// Re-keys a message id naming a renamed folder (`Store::rename_mailbox`).
pub type Rekey<'a> = Option<&'a dyn Fn(&str) -> Option<String>>;

/// A queued action's JSON read, if it is one this version knows.
pub fn parse_action(data: &str) -> Option<Action> {
    serde_json::from_str::<QueuedAction>(data)
        .ok()
        .map(|q| q.action)
}

fn parse_row(kind: &str, data: &str) -> Option<Queued> {
    if kind.is_empty() {
        serde_json::from_str(data).ok().map(Queued::Change)
    } else {
        serde_json::from_str(data)
            .ok()
            .map(|q| Queued::Action(Box::new(q)))
    }
}

/// `name`'s part after `parent` and its separator, if it is inside it.
fn inside<'a>(name: &'a str, parent: &str, separator: &str) -> Option<&'a str> {
    if separator.is_empty() {
        return None;
    }
    name.strip_prefix(parent)?
        .strip_prefix(separator)
        .filter(|rest| !rest.is_empty())
}

/// Where the folders inside `folders[i]` end (the list keeps a folder's
/// own right after it, deeper).
fn end_of_subtree(folders: &[RemoteFolder], i: usize) -> usize {
    let depth = folders[i].depth;
    let mut j = i + 1;
    while j < folders.len() && folders[j].depth > depth {
        j += 1;
    }
    j
}

/// The folder list as it will be once the folder changes waiting
/// (`pending`, in order) reach the server: `listed` is the server's.
pub fn overlay_folders(
    mut folders: Vec<RemoteFolder>,
    pending: impl IntoIterator<Item = Action>,
) -> Vec<RemoteFolder> {
    for action in pending {
        match action {
            Action::CreateFolder {
                parent,
                leaf,
                provisional,
                ..
            } => {
                if folders.iter().any(|f| f.name == provisional) {
                    continue;
                }
                let (at, depth) = match parent
                    .as_deref()
                    .and_then(|p| folders.iter().position(|f| f.name == p))
                {
                    Some(i) => (end_of_subtree(&folders, i), folders[i].depth + 1),
                    None => (folders.len(), 0),
                };
                folders.insert(
                    at,
                    RemoteFolder {
                        name: provisional,
                        label: leaf.trim().to_owned(),
                        depth,
                        nestable: true,
                        subscribed: None,
                    },
                );
            }
            Action::RenameFolder {
                name,
                leaf,
                provisional,
                separator,
            } => {
                for f in &mut folders {
                    if f.name == name {
                        f.name.clone_from(&provisional);
                        f.label = leaf.trim().to_owned();
                    } else if let Some(rest) = inside(&f.name, &name, &separator) {
                        f.name = format!("{provisional}{separator}{rest}");
                    }
                }
            }
            Action::MoveFolder {
                name,
                parent,
                provisional,
                separator,
            } => {
                let Some(i) = folders.iter().position(|f| f.name == name) else {
                    continue;
                };
                let end = end_of_subtree(&folders, i);
                let mut block: Vec<RemoteFolder> = folders.drain(i..end).collect();
                let old_depth = block[0].depth;
                let (at, depth) = match parent
                    .as_deref()
                    .and_then(|p| folders.iter().position(|f| f.name == p))
                {
                    Some(p) => (end_of_subtree(&folders, p), folders[p].depth + 1),
                    None => (folders.len(), 0),
                };
                for f in &mut block {
                    if f.name == name {
                        f.name.clone_from(&provisional);
                    } else if let Some(rest) = inside(&f.name, &name, &separator) {
                        f.name = format!("{provisional}{separator}{rest}");
                    }
                    f.depth = f.depth - old_depth + depth;
                }
                folders.splice(at..at, block);
            }
            Action::SubscribeFolder { name, subscribed } => {
                for f in folders.iter_mut().filter(|f| f.name == name) {
                    f.subscribed = Some(subscribed);
                }
            }
            Action::DeleteFolder {
                name, separator, ..
            } => folders.retain(|f| f.name != name && inside(&f.name, &name, &separator).is_none()),
            _ => {}
        }
    }
    folders
}

/// Renames `path` if it is folder `old` or inside it.
fn rename_path(path: &mut String, old: &str, new: &str, separator: &str) -> bool {
    if path == old {
        *path = new.to_owned();
        return true;
    }
    if let Some(rest) = inside(path, old, separator) {
        *path = format!("{new}{separator}{rest}");
        return true;
    }
    false
}

/// Messages in folder `old` named in `new` (their ids by `rekey`).
fn rename_mails(mails: &mut [Mail], old: &str, new: &str, rekey: Rekey<'_>) -> bool {
    let mut touched = false;
    for m in mails {
        if let Some(next) = rekey.and_then(|rekey| rekey(&m.id)) {
            m.id = next;
            touched = true;
        }
        if m.remote_folder == old {
            m.remote_folder = new.to_owned().into();
            touched = true;
        }
    }
    touched
}

/// A queued row (`kind`, `data`) naming folder `old` (or one inside it)
/// rewritten to name `new`, its messages' ids by `rekey`; `None` where it
/// names neither (or can't be read).
pub fn rename_in_row(
    kind: &str,
    data: &str,
    old: &str,
    new: &str,
    rekey: Rekey<'_>,
) -> Option<String> {
    if kind.is_empty() {
        let mut change: QueuedChange = serde_json::from_str(data).ok()?;
        let mut touched = rename_mails(&mut change.mails, old, new, rekey);
        if let Change::MoveTo(target) = &mut change.change
            && target.as_str() == old
        {
            *target = new.to_owned();
            touched = true;
        }
        return touched
            .then(|| serde_json::to_string(&change).ok())
            .flatten();
    }
    let mut queued: QueuedAction = serde_json::from_str(data).ok()?;
    let touched = match &mut queued.action {
        Action::CreateFolder {
            parent,
            provisional,
            separator,
            ..
        } => {
            let p = parent
                .as_mut()
                .is_some_and(|p| rename_path(p, old, new, separator));
            rename_path(provisional, old, new, separator) | p
        }
        Action::RenameFolder {
            name,
            provisional,
            separator,
            ..
        } => rename_path(name, old, new, separator) | rename_path(provisional, old, new, separator),
        Action::MoveFolder {
            name,
            parent,
            provisional,
            separator,
        } => {
            let p = parent
                .as_mut()
                .is_some_and(|p| rename_path(p, old, new, separator));
            rename_path(name, old, new, separator)
                | rename_path(provisional, old, new, separator)
                | p
        }
        Action::SubscribeFolder { name, .. } => rename_path(name, old, new, ""),
        Action::DeleteFolder {
            name, separator, ..
        } => rename_path(name, old, new, separator),
        Action::DeleteForever { mails } => rename_mails(mails, old, new, rekey),
        Action::SaveFilters { filters, .. } => {
            let mut touched = false;
            for rule in &mut filters.rules {
                let mut acts: Vec<sieve::Act> = rule.acts().cloned().collect();
                let mut changed = false;
                for act in &mut acts {
                    if let sieve::Act::Folder(f) = act
                        && f.as_str() == old
                    {
                        *f = new.to_owned();
                        changed = true;
                    }
                }
                if changed {
                    rule.set_acts(acts);
                    touched = true;
                }
            }
            if filters.vacation.fcc == old {
                filters.vacation.fcc = new.to_owned();
                touched = true;
            }
            touched
        }
        _ => false,
    };
    touched
        .then(|| serde_json::to_string(&queued).ok())
        .flatten()
}

/// The queue of the calendar source this thread works within.
pub fn calendar_queue() -> String {
    calendar_queue_of(&pim_sources::current(Pim::Calendar).unwrap_or_default())
}
/// Calendar source `id`'s queue.
pub fn calendar_queue_of(id: &str) -> String {
    format!("pim:calendar:{id}")
}
/// The queue of the contacts source this thread works within.
pub fn contacts_queue() -> String {
    contacts_queue_of(&pim_sources::current(Pim::Contacts).unwrap_or_default())
}
/// Contacts source `id`'s queue.
pub fn contacts_queue_of(id: &str) -> String {
    format!("pim:contacts:{id}")
}

/// A message as queued: without its body, text and attachments, which a
/// replay doesn't need and which would make the queue large.
fn bare(m: &Mail) -> Mail {
    let mut m = m.clone();
    m.body = crate::manage::model::OptText::NONE;
    m.html = crate::manage::model::OptText::NONE;
    m.set_attachments(Vec::new());
    m.snippet.clear();
    m
}

/// `filters` with the script written by hand they had (`script`).
fn with_script(filters: &sieve::Filters, script: &Option<String>) -> sieve::Filters {
    sieve::Filters {
        raw: script.clone(),
        ..filters.clone()
    }
}

/// What couldn't be done of a queue, for showing.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Problem {
    at: i64,
    text: String,
}
fn problems_key(queue: &str) -> String {
    format!("offline_problems:{queue}")
}

/// What the filter server is (its extensions, which script is active…),
/// kept from the last time its filters were read or saved, for showing
/// filters saved offline as they will be.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct FiltersMeta {
    extensions: Vec<String>,
    other_active: Option<String>,
    active: bool,
    vacation_only: bool,
    kept_elsewhere: usize,
    scripted: bool,
}
fn filters_meta_key(account: &str) -> String {
    format!("filters_meta:{account}")
}

thread_local! {
    /// The queues whose lock this thread holds (`Backend::with_queue`), so
    /// work nested inside doesn't wait for itself.
    static HELD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}
/// Takes a queue off `HELD` when its work ends, also when it panics.
struct Held(String);
impl Drop for Held {
    fn drop(&mut self) {
        HELD.with(|h| {
            let mut h = h.borrow_mut();
            if let Some(i) = h.iter().rposition(|q| *q == self.0) {
                h.remove(i);
            }
        });
    }
}

impl Backend {
    fn offline_key(account: &str) -> String {
        format!("offline_changes:{account}")
    }
    /// The message changes waiting for a connection, oldest first.
    #[cfg(test)]
    pub fn queued_changes(&self, account: &str) -> Vec<QueuedChange> {
        self.adopt_saved_queue(account);
        self.store
            .queued_changes(account)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, data)| serde_json::from_str(&data).ok())
            .collect()
    }
    /// The actions (other than message changes) waiting in `queue`,
    /// oldest first.
    #[cfg(test)]
    pub fn queued_actions(&self, queue: &str) -> Vec<Action> {
        self.store
            .queued_changes(queue)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, data)| parse_action(&data))
            .collect()
    }
    /// How many changes are waiting for a connection: an account's (by its
    /// id; a change to many messages counts each), or a calendar or
    /// contacts source's (`calendar_queue_of`, `contacts_queue_of`).
    pub fn queued_messages(&self, queue: &str) -> usize {
        self.adopt_saved_queue(queue);
        self.store.queued_messages(queue)
    }
    /// Moves a queue saved the earlier way (one preference holding them all,
    /// written again whole for every change) into the queue's table, once.
    fn adopt_saved_queue(&self, account: &str) {
        let key = Self::offline_key(account);
        let Some(saved) = self.store.preference(&key) else {
            return;
        };
        let queue: Vec<QueuedChange> = serde_json::from_str(&saved).unwrap_or_default();
        let older: Vec<(String, usize)> = queue
            .iter()
            .filter_map(|c| Some((serde_json::to_string(c).ok()?, c.mails.len())))
            .collect();
        // Ahead of anything queued since: they were made first.
        if self.store.queue_changes_first(account, &older).is_ok() {
            let _ = self.store.remove_preference(&key);
        }
    }
    /// Refuses to queue `count` more changes where `queue` is full.
    fn make_room(&self, queue: &str, count: usize) -> Result<()> {
        let (rows, counted) = self.store.queue_size(queue)?;
        ensure!(
            rows < MOST_ROWS && counted.saturating_add(count) <= MOST_COUNTED,
            t!("manage-offline-too-many-changes-are-waiting")
        );
        Ok(())
    }
    /// Shows a change that couldn't reach the server in the cache, and
    /// queues what of it the server hasn't confirmed. Callers hold the
    /// account lock.
    pub(super) fn queue_offline(
        &self,
        a: &Account,
        current: &[Mail],
        change: &Change,
    ) -> Result<()> {
        // Chunks the server acknowledged before the connection dropped are
        // committed already; only the rest waits.
        let mut pending = Vec::new();
        for m in current {
            match self.store.message(&m.id)? {
                Some(now) if change.shown_by(&now) && !change.moves() => {}
                // Moved and confirmed: its row is gone.
                None if change.moves() => {}
                _ => pending.push(m.clone()),
            }
        }
        if pending.is_empty() {
            return Ok(());
        }
        self.adopt_saved_queue(&a.id);
        self.make_room(&a.id, pending.len())?;
        self.commit_change(&pending, change.clone(), false)?;
        let seen = if a.imap() {
            self.seen_mailboxes(&a.id, &pending)?
        } else {
            Vec::new()
        };
        // Added as rows of their own: the queue isn't read and written again
        // whole for each change.
        let at = chrono::Utc::now().timestamp();
        for chunk in pending.chunks(ROW_MESSAGES) {
            let email_state = if a.provider == Provider::Jmap {
                chunk
                    .first()
                    .and_then(|m| self.jmap_seen_state(a, &m.mailbox()))
            } else {
                None
            };
            let queued = QueuedChange {
                mails: chunk.iter().map(bare).collect(),
                change: change.clone(),
                at,
                seen: seen
                    .iter()
                    .filter(|s| chunk.iter().any(|m| m.remote_folder == s.mailbox))
                    .cloned()
                    .collect(),
                email_state,
            };
            self.store
                .queue_change(&a.id, queued.mails.len(), &serde_json::to_string(&queued)?)?;
        }
        Ok(())
    }
    /// How far the cache had seen the IMAP mailboxes `mails` are in: each
    /// mailbox's saved state, where its generation is theirs and it has a
    /// HIGHESTMODSEQ.
    fn seen_mailboxes(&self, account: &str, mails: &[Mail]) -> Result<Vec<SeenMailbox>> {
        let mut out: Vec<SeenMailbox> = Vec::new();
        for m in mails {
            let validity = m.id.rsplit(':').nth(1).and_then(|v| v.parse::<u32>().ok());
            let Some(validity) = validity else {
                continue;
            };
            if out
                .iter()
                .any(|s| s.mailbox == m.remote_folder && s.validity == validity)
            {
                continue;
            }
            if let Some(state) = self.store.mailbox_state(account, &m.remote_folder)?
                && state.validity == validity
                && let Some(modseq) = state.modseq
            {
                out.push(SeenMailbox {
                    mailbox: m.remote_folder.to_string(),
                    validity,
                    modseq,
                });
            }
        }
        Ok(out)
    }
    /// Adds `action` to the end of `queue`. A save replaces the same
    /// item's saves still waiting: it holds the item's whole new state.
    pub(super) fn enqueue(&self, queue: &str, action: Action) -> Result<()> {
        self.adopt_saved_queue(queue);
        let item = action.item();
        if action.saves() {
            self.drop_queued(queue, &item, Action::saves)?;
        }
        self.make_room(queue, action.count())?;
        let kind = action.kind();
        let count = action.count();
        let data = serde_json::to_string(&QueuedAction {
            action,
            at: chrono::Utc::now().timestamp(),
        })?;
        self.store.queue_action(queue, kind, &item, count, &data)?;
        Ok(())
    }
    /// Takes `queue`'s waiting actions for `item` that `which` picks off
    /// it, returning them.
    pub(super) fn drop_queued(
        &self,
        queue: &str,
        item: &str,
        which: impl Fn(&Action) -> bool,
    ) -> Result<Vec<Action>> {
        let mut out = Vec::new();
        for (seq, data) in self.store.queued_for_item(queue, item)? {
            if let Some(action) = parse_action(&data)
                && which(&action)
            {
                self.store.dequeue_change(seq)?;
                out.push(action);
            }
        }
        Ok(out)
    }
    /// Whether `queue` has an action waiting for `item`.
    pub(super) fn waiting_for(&self, queue: &str, item: &str) -> bool {
        self.store
            .queued_for_item(queue, item)
            .is_ok_and(|rows| !rows.is_empty())
    }
    /// Runs `work` holding `queue`'s lock: calendar and contacts sources
    /// have no account lock of their own, and two replays at once would
    /// send the same change twice. `work` is told whether this call took
    /// the lock (`false`: this thread held it already, from work it is
    /// nested in, which replays the queue itself).
    pub(super) fn with_queue<T>(&self, queue: &str, work: impl FnOnce(bool) -> T) -> T {
        if HELD.with(|h| h.borrow().iter().any(|q| q == queue)) {
            return work(false);
        }
        let lock = self.account_lock(queue);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        HELD.with(|h| h.borrow_mut().push(queue.to_owned()));
        let _held = Held(queue.to_owned());
        work(true)
    }
    /// Sends `queue`'s changes with `apply`, oldest first, a page at a
    /// time, taking each off the queue once sent (or once it can't be: the
    /// server refused it, which an action other than a message change says
    /// in `offline_problems`, and to `account`'s notices). Stops, keeping
    /// it and the rest, at one that fails for now (the connection).
    pub(super) fn replay_queue(
        &self,
        queue: &str,
        account: Option<&Account>,
        mut apply: impl FnMut(&Queued) -> Result<()>,
    ) -> Result<()> {
        self.adopt_saved_queue(queue);
        let mut after = i64::MIN;
        loop {
            let page = self.store.queued_page(queue, after, PAGE)?;
            if page.is_empty() {
                return Ok(());
            }
            for (seq, kind, data) in page {
                after = seq;
                // One from another version, that can't be read: let go.
                let Some(row) = parse_row(&kind, &data) else {
                    self.store.dequeue_change(seq)?;
                    continue;
                };
                match apply(&row) {
                    Ok(()) => {}
                    Err(e) if crate::sync::retry::later(&e) => return Err(e),
                    // A message or folder that's gone: the change can't be
                    // made as it was. The next sync shows the server's state.
                    Err(e) => {
                        if let Queued::Action(q) = &row {
                            self.note_offline_problem(queue, account, &q.action, &e);
                        }
                    }
                }
                self.store.dequeue_change(seq)?;
                // A folder change may have renamed what later rows name:
                // they are read again.
                if kind == KIND_FOLDER {
                    break;
                }
            }
        }
    }
    /// Keeps what couldn't be done of `queue` for showing, and tells
    /// `account`'s notices.
    fn note_offline_problem(
        &self,
        queue: &str,
        account: Option<&Account>,
        action: &Action,
        error: &anyhow::Error,
    ) {
        let mut why = format!("{error:#}");
        if why.chars().count() > PROBLEM_TEXT {
            why = why.chars().take(PROBLEM_TEXT).collect::<String>() + "…";
        }
        let text = t!(
            "manage-offline-couldnt",
            what = action.describe(),
            error = why
        );
        let key = problems_key(queue);
        let mut list: Vec<Problem> = self
            .store
            .preference(&key)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        list.push(Problem {
            at: chrono::Utc::now().timestamp(),
            text: text.clone(),
        });
        if list.len() > MOST_PROBLEMS {
            list.drain(..list.len() - MOST_PROBLEMS);
        }
        if let Ok(json) = serde_json::to_string(&list) {
            let _ = self.store.set_preference(&key, &json);
        }
        if let Some(a) = account
            && let Some(hear) = self.proton_notice.lock().unwrap().clone()
        {
            hear(
                a,
                t!("manage-offline-a-change-made-offline-wasnt-made"),
                &text,
            );
        }
    }
    /// What couldn't be done of the changes made offline in `queue` (an
    /// account's id, `calendar_queue_of`, `contacts_queue_of`), oldest
    /// first, until dismissed.
    pub fn offline_problems(&self, queue: &str) -> Vec<String> {
        self.store
            .preference(&problems_key(queue))
            .and_then(|j| serde_json::from_str::<Vec<Problem>>(&j).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|p| p.text)
            .collect()
    }
    /// Forgets `queue`'s problems once read.
    pub fn dismiss_offline_problems(&self, queue: &str) -> Result<()> {
        self.store.remove_preference(&problems_key(queue))
    }
    /// Every calendar source's queue.
    pub fn calendar_queues(&self) -> Vec<String> {
        self.calendar_source_ids()
            .iter()
            .map(|id| calendar_queue_of(id))
            .collect()
    }
    /// Every contacts source's queue.
    pub fn contacts_queues(&self) -> Vec<String> {
        self.contacts_source_ids()
            .iter()
            .map(|id| contacts_queue_of(id))
            .collect()
    }
    /// Empties `queue` and its problems: its source was disconnected.
    pub(super) fn forget_queue(&self, queue: &str) -> Result<()> {
        self.store.clear_queue(queue)?;
        self.store.remove_preference(&problems_key(queue))
    }

    // Replaying an account's queue.

    /// Sends queued changes to Proton, oldest first, as `replay_offline`
    /// does for IMAP. Callers hold the lock.
    pub(super) fn replay_offline_proton(&self, a: &Account) -> Result<()> {
        self.replay_offline_with(a, |mails, change| self.change_proton(a, mails, change))
    }
    /// Sends queued changes with `apply` (an API's own change), and the
    /// other actions through the account's API, oldest first. Callers hold
    /// the lock.
    pub(super) fn replay_offline_with(
        &self,
        a: &Account,
        apply: impl Fn(&[Mail], &Change) -> Result<()>,
    ) -> Result<()> {
        self.replay_queue(&a.id, Some(a), |row| match row {
            Queued::Change(q) => apply(&q.mails, &q.change),
            Queued::Action(q) => self.apply_action_api(a, &q.action),
        })
    }
    /// Sends queued changes, oldest first, on a connection that works.
    /// Stops (keeping the rest) if the connection fails again; drops
    /// changes the server can't take any more. Callers hold the lock.
    pub(super) fn replay_offline(&self, c: &mut Connection, a: &Account) -> Result<()> {
        // Messages replaying this queue changed already: their
        // HIGHESTMODSEQ is past what a later change saw, by the replay's
        // own doing. Kept until the queue is empty, so a replay cut short
        // (the connection dropped, Picacho quit) resumes knowing them.
        let key = replayed_key(&a.id);
        let mut ours: std::collections::HashSet<String> = self
            .store
            .preference(&key)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default();
        let result = self.replay_queue(&a.id, Some(a), |row| match row {
            Queued::Change(q) => {
                let before = ours.len();
                let result = self.change_remote_since(
                    c,
                    a,
                    &q.mails,
                    q.change.clone(),
                    Some(Since {
                        seen: &q.seen,
                        ours: &mut ours,
                    }),
                );
                if ours.len() != before {
                    self.keep_replayed(&key, &ours)?;
                }
                result
            }
            Queued::Action(q) => self.apply_action_imap(c, a, &q.action),
        });
        // Drained: nothing later can be mistaken for the replay's own.
        if result.is_ok() && !ours.is_empty() {
            self.store.remove_preference(&key)?;
        }
        result
    }
    /// Keeps what the replay changed (`replayed_key`), at most as many as
    /// the queue holds: past that, none are kept (a later change to one
    /// of them is then taken for another app's, and the server's state
    /// wins, as before this was kept).
    fn keep_replayed(&self, key: &str, ours: &std::collections::HashSet<String>) -> Result<()> {
        if ours.len() > MOST_COUNTED {
            return self.store.remove_preference(key);
        }
        self.store
            .set_preference(key, &serde_json::to_string(ours)?)
    }
    /// Sends an API account's queued changes (none for IMAP and POP3, which
    /// replay on their connection). Callers hold the lock.
    pub(super) fn replay_api(&self, a: &Account) -> Result<()> {
        if a.provider == Provider::Proton {
            return self.replay_offline_proton(a);
        }
        if a.tuta() {
            return self.replay_offline_tuta(a);
        }
        if a.zero_access() {
            return self.replay_offline_za(a);
        }
        if a.provider == Provider::Jmap {
            return self.replay_offline_jmap(a);
        }
        if a.gmail_api() {
            return self.replay_offline_gmail(a);
        }
        if a.graph() {
            return self.replay_offline_graph(a);
        }
        if a.ews() {
            return self.replay_offline_ews(a);
        }
        Ok(())
    }
    /// Does a queued action over IMAP.
    fn apply_action_imap(&self, c: &mut Connection, a: &Account, action: &Action) -> Result<()> {
        match action {
            Action::CreateFolder {
                parent,
                leaf,
                provisional,
                separator,
            } => {
                // Made already (the reply to an earlier try was lost, or
                // another app made it): taken as made.
                let listed = custom_folders(c.names(true)?);
                let change = if Self::made_already(&listed, parent.as_deref(), leaf) {
                    FolderChange {
                        moved: Vec::new(),
                        folders: listed,
                    }
                } else {
                    self.create_folder_imap(c, a, parent.as_deref(), leaf)?
                };
                self.after_folder_made(a, parent.as_deref(), leaf, provisional, separator, &change)
            }
            Action::RenameFolder {
                name,
                leaf,
                provisional,
                separator,
            } => {
                let change = self.rename_folder_imap(c, a, name, leaf)?;
                self.after_folder_renamed(a, name, provisional, separator, &change)
            }
            Action::DeleteFolder { name, guard, .. } => {
                self.delete_folder_imap(c, a, name, *guard).map(drop)
            }
            Action::DeleteForever { mails } => self.erase_imap(c, a, mails),
            Action::SaveFilters { filters, script } => self.replay_filters(a, filters, script),
            Action::MoveFolder { .. } => bail!(t!("manage-jmap-only-jmap-folders-are-moved-this")),
            Action::SubscribeFolder { name, subscribed } => self
                .subscribe_folder_imap(c, a, name, *subscribed)
                .map(drop),
            _ => bail!(t!("manage-offline-this-change-isnt-for-this-account")),
        }
    }
    /// Does a queued action through the account's API.
    pub(super) fn apply_action_api(&self, a: &Account, action: &Action) -> Result<()> {
        match action {
            Action::CreateFolder {
                parent,
                leaf,
                provisional,
                separator,
            } => {
                // Made already, as the server last listed its folders.
                let listed = self.store.listed_folders(&a.id);
                let change = if Self::made_already(&listed, parent.as_deref(), leaf) {
                    FolderChange {
                        moved: Vec::new(),
                        folders: listed,
                    }
                } else {
                    self.create_folder_api(a, parent.as_deref(), leaf)?
                };
                self.after_folder_made(a, parent.as_deref(), leaf, provisional, separator, &change)
            }
            Action::RenameFolder {
                name,
                leaf,
                provisional,
                separator,
            } => {
                let change = self.rename_folder_api(a, name, leaf)?;
                self.after_folder_renamed(a, name, provisional, separator, &change)
            }
            Action::MoveFolder {
                name,
                parent,
                provisional,
                separator,
            } => {
                let change = self.move_folder_api(a, name, parent.as_deref())?;
                self.forget_moved_layouts(a, &change.moved);
                self.after_folder_renamed(a, name, provisional, separator, &change)
            }
            Action::SubscribeFolder { name, subscribed } => {
                self.subscribe_folder_jmap(a, name, *subscribed).map(drop)
            }
            Action::DeleteFolder { name, .. } => self.delete_folder_api(a, name).map(drop),
            Action::DeleteForever { mails } => {
                if a.ews() {
                    // Each as it is now (a moved message has a new id).
                    let now: Vec<Mail> = mails.iter().map(|m| self.ews_current(a, m)).collect();
                    return self.delete_api(a, &now);
                }
                self.delete_api(a, mails)
            }
            Action::SaveFilters { filters, script } => self.replay_filters(a, filters, script),
            _ => bail!(t!("manage-offline-this-change-isnt-for-this-account")),
        }
    }

    // Folders.

    /// How the account's server names folders: an IMAP server's as last
    /// listed (`note_folder_layout`), or else as its folders show it;
    /// APIs' paths are joined by `/` (`remote_folders`).
    pub(super) fn folder_layout(&self, a: &Account) -> FolderLayout {
        if Self::uses_api(a) {
            return FolderLayout {
                separator: "/".into(),
                top: String::new(),
            };
        }
        if let Some(layout) = self
            .store
            .preference(&format!("folder_layout:{}", a.id))
            .and_then(|j| serde_json::from_str::<FolderLayout>(&j).ok())
        {
            return layout;
        }
        // A folder inside another says what is between their names.
        let folders = self.store.listed_folders(&a.id);
        let separator = folders
            .iter()
            .filter(|f| f.depth > 0)
            .find_map(|f| {
                folders.iter().find_map(|p| {
                    let rest = f.name.strip_prefix(p.name.as_str())?;
                    let sep = rest.chars().next()?;
                    (p.depth + 1 == f.depth && !sep.is_alphanumeric()).then(|| sep.to_string())
                })
            })
            .unwrap_or_else(|| "/".into());
        FolderLayout {
            separator,
            top: String::new(),
        }
    }
    /// Keeps how an IMAP server names folders, from its listing, for
    /// naming folders made offline; written only when it changed.
    pub(super) fn note_folder_layout(&self, c: &mut Connection, a: &Account, names: &[Name]) {
        let namespace = c.namespace().ok().flatten();
        let layout = crate::sync::transport::folder_layout(names, namespace.as_deref());
        let key = format!("folder_layout:{}", a.id);
        if let Ok(json) = serde_json::to_string(&layout)
            && self.store.preference(&key).as_deref() != Some(json.as_str())
        {
            let _ = self.store.set_preference(&key, &json);
        }
    }
    /// A folder name typed for an API's folder, checked as the APIs check
    /// it (no `/`, which joins paths here).
    fn api_leaf(leaf: &str) -> Result<&str> {
        let leaf = leaf.trim();
        ensure!(
            !leaf.is_empty() && !leaf.contains('/'),
            t!("manage-jmap-enter-a-folder-name-without")
        );
        ensure!(
            !leaf.chars().any(char::is_control),
            t!("sync-imap-folder-names-cant-contain-line-breaks")
        );
        ensure!(
            leaf.chars().count() <= 200,
            t!("sync-imap-that-folder-name-is-too-long")
        );
        Ok(leaf)
    }
    /// Refuses a name another of `folders` has.
    fn unused_name(folders: &[RemoteFolder], name: &str, label: &str) -> Result<()> {
        ensure!(
            !folders.iter().any(|f| f.name == name),
            t!(
                "sync-imap-theres-already-a-folder-named-there",
                label = label
            )
        );
        Ok(())
    }
    /// Shows a folder made offline at once and queues making it. Callers
    /// hold the lock.
    pub(super) fn create_folder_offline(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        let folders = self.store.folders(&a.id);
        let layout = self.folder_layout(a);
        let provisional = if Self::uses_api(a) {
            let leaf = Self::api_leaf(leaf)?;
            let name = match parent {
                Some(p) => {
                    ensure!(
                        folders.iter().any(|f| f.name == p),
                        t!(
                            "sync-imap-is-no-longer-on-the-server-2",
                            folder = folder_label(p, "/")
                        )
                    );
                    format!("{p}/{leaf}")
                }
                None => leaf.to_owned(),
            };
            Self::unused_name(&folders, &name, leaf)?;
            name
        } else {
            crate::sync::transport::offline_folder_name(
                &folders, &layout, a.provider, parent, leaf,
            )?
        };
        self.enqueue(
            &a.id,
            Action::CreateFolder {
                parent: parent.map(str::to_owned),
                leaf: leaf.trim().to_owned(),
                provisional,
                separator: layout.separator,
            },
        )?;
        Ok(FolderChange {
            moved: Vec::new(),
            folders: self.store.folders(&a.id),
        })
    }
    /// The folder `name` and those inside it as `new` and inside it.
    fn moved_with(
        folders: &[RemoteFolder],
        name: &str,
        new: &str,
        separator: &str,
    ) -> Vec<(String, String)> {
        folders
            .iter()
            .filter_map(|f| {
                if f.name == name {
                    Some((f.name.clone(), new.to_owned()))
                } else {
                    inside(&f.name, name, separator)
                        .map(|rest| (f.name.clone(), format!("{new}{separator}{rest}")))
                }
            })
            .collect()
    }
    /// Moves the cache of folders renamed offline (`moved`, each (old,
    /// new)) to their new names, without touching what is queued before.
    fn follow_offline_rename(&self, a: &Account, moved: &[(String, String)]) -> Result<()> {
        if !Self::uses_api(a) {
            for (old, new) in moved {
                self.store.rename_mailbox_cache(&a.id, old, new)?;
            }
        }
        // Rows shown in the folder by name: an API's, and over IMAP those
        // moved into it offline, whose ids still name where they were.
        self.store.rename_remotes_cache(&a.id, moved)?;
        self.forget_moved_layouts(a, moved);
        Ok(())
    }
    /// Shows a folder renamed offline at once and queues renaming it.
    /// Callers hold the lock.
    pub(super) fn rename_folder_offline(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        let folders = self.store.folders(&a.id);
        let layout = self.folder_layout(a);
        let provisional = if Self::uses_api(a) {
            let leaf = Self::api_leaf(leaf)?;
            ensure!(
                folders.iter().any(|f| f.name == name),
                t!(
                    "sync-imap-is-no-longer-on-the-server-2",
                    folder = folder_label(name, "/")
                )
            );
            let next = match name.rfind('/') {
                Some(i) => format!("{}{leaf}", &name[..=i]),
                None => leaf.to_owned(),
            };
            if next != name {
                Self::unused_name(&folders, &next, leaf)?;
            }
            next
        } else {
            crate::sync::transport::offline_renamed_name(&folders, &layout, a.provider, name, leaf)?
        };
        if provisional == name {
            return Ok(FolderChange {
                moved: Vec::new(),
                folders,
            });
        }
        let moved = Self::moved_with(&folders, name, &provisional, &layout.separator);
        self.make_room(&a.id, 1)?;
        self.follow_offline_rename(a, &moved)?;
        self.enqueue(
            &a.id,
            Action::RenameFolder {
                name: name.to_owned(),
                leaf: leaf.trim().to_owned(),
                provisional,
                separator: layout.separator,
            },
        )?;
        Ok(FolderChange {
            moved,
            folders: self.store.folders(&a.id),
        })
    }
    /// Shows a JMAP or Tuta folder moved offline at once and queues moving it.
    /// Callers hold the lock.
    pub(super) fn move_folder_offline(
        &self,
        a: &Account,
        name: &str,
        parent: Option<&str>,
    ) -> Result<FolderChange> {
        let folders = self.store.folders(&a.id);
        ensure!(
            folders.iter().any(|f| f.name == name),
            t!(
                "sync-imap-is-no-longer-on-the-server-2",
                folder = folder_label(name, "/")
            )
        );
        if let Some(p) = parent {
            ensure!(
                p != name && inside(p, name, "/").is_none(),
                t!("manage-jmap-a-folder-cant-go-inside-itself")
            );
            ensure!(
                folders.iter().any(|f| f.name == p),
                t!(
                    "sync-imap-is-no-longer-on-the-server-2",
                    folder = folder_label(p, "/")
                )
            );
        }
        let leaf = name.rsplit('/').next().unwrap_or(name);
        let provisional = parent.map_or_else(|| leaf.to_owned(), |p| format!("{p}/{leaf}"));
        if provisional == name {
            return Ok(FolderChange {
                moved: Vec::new(),
                folders,
            });
        }
        Self::unused_name(&folders, &provisional, leaf)?;
        let moved = Self::moved_with(&folders, name, &provisional, "/");
        self.make_room(&a.id, 1)?;
        self.follow_offline_rename(a, &moved)?;
        self.enqueue(
            &a.id,
            Action::MoveFolder {
                name: name.to_owned(),
                parent: parent.map(str::to_owned),
                provisional,
                separator: "/".into(),
            },
        )?;
        Ok(FolderChange {
            moved,
            folders: self.store.folders(&a.id),
        })
    }
    /// Shows a folder subscribed to (or not) offline at once and queues
    /// telling the server (JMAP or IMAP). Callers hold the lock.
    pub(super) fn subscribe_folder_offline(
        &self,
        a: &Account,
        name: &str,
        subscribed: bool,
    ) -> Result<Vec<RemoteFolder>> {
        ensure!(
            self.store.folders(&a.id).iter().any(|f| f.name == name),
            t!(
                "sync-imap-is-no-longer-on-the-server-2",
                folder = folder_label(name, "/")
            )
        );
        self.enqueue(
            &a.id,
            Action::SubscribeFolder {
                name: name.to_owned(),
                subscribed,
            },
        )?;
        Ok(self.store.folders(&a.id))
    }
    /// Takes a folder deleted offline away at once, with its cached mail,
    /// and queues deleting it, guarded by its state now (IMAP). Callers
    /// hold the lock.
    pub(super) fn delete_folder_offline(
        &self,
        a: &Account,
        name: &str,
    ) -> Result<Vec<RemoteFolder>> {
        let folders = self.store.folders(&a.id);
        let layout = self.folder_layout(a);
        ensure!(
            folders.iter().any(|f| f.name == name),
            t!(
                "sync-imap-is-no-longer-on-the-server",
                name = decode_name(name)
            )
        );
        let api = Self::uses_api(a);
        let inner: Vec<String> = folders
            .iter()
            .filter(|f| inside(&f.name, name, &layout.separator).is_some())
            .map(|f| f.name.clone())
            .collect();
        // As `deletable` refuses it online: servers treat folders with
        // folders inside differently.
        ensure!(
            api || inner.is_empty(),
            t!(
                "sync-imap-has-folders-inside-it-delete-those",
                name = decode_name(name)
            )
        );
        let guard = if api {
            None
        } else {
            self.store.mailbox_state(&a.id, name)?.map(|s| FolderGuard {
                validity: s.validity,
                uid_next: s.uid_next,
                exists: s.exists,
            })
        };
        self.enqueue(
            &a.id,
            Action::DeleteFolder {
                name: name.to_owned(),
                separator: layout.separator,
                guard,
            },
        )?;
        for gone in std::iter::once(name.to_owned()).chain(inner) {
            self.store.forget_mailbox(&a.id, &gone)?;
            self.forget_layout(a, &Mailbox::Remote(gone));
        }
        Ok(self.store.folders(&a.id))
    }
    /// The folders of `folders` that are `leaf` inside `parent` (or at the
    /// top).
    fn made_as<'f>(
        folders: &'f [RemoteFolder],
        parent: Option<&str>,
        leaf: &str,
    ) -> Vec<&'f RemoteFolder> {
        let label = leaf.trim();
        folders
            .iter()
            .filter(|f| {
                f.label == label
                    && match parent {
                        Some(p) => f.name.len() > p.len() && f.name.starts_with(p),
                        None => f.depth == 0,
                    }
            })
            .collect()
    }
    /// Whether `folders` has folder `leaf` inside `parent` already.
    fn made_already(folders: &[RemoteFolder], parent: Option<&str>, leaf: &str) -> bool {
        !Self::made_as(folders, parent, leaf).is_empty()
    }
    /// After a folder made offline was made: where the server named it
    /// otherwise than it was shown, what names the shown name (cached
    /// mail moved into it, changes queued since) follows the server's.
    fn after_folder_made(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
        provisional: &str,
        separator: &str,
        change: &FolderChange,
    ) -> Result<()> {
        if let [made] = Self::made_as(&change.folders, parent, leaf).as_slice()
            && made.name != provisional
        {
            self.retarget_folder(a, provisional, &made.name, separator)?;
        }
        Ok(())
    }
    /// After a folder renamed or moved offline was: where the server named
    /// it otherwise than it was shown, what names the shown name follows.
    fn after_folder_renamed(
        &self,
        a: &Account,
        name: &str,
        provisional: &str,
        separator: &str,
        change: &FolderChange,
    ) -> Result<()> {
        if let Some((_, real)) = change.moved.iter().find(|(old, _)| old == name)
            && real != provisional
        {
            self.retarget_folder(a, provisional, real, separator)?;
        }
        Ok(())
    }
    /// A folder shown as `from` is `to` on the server: its cached mail,
    /// the folders made inside it offline and the changes queued naming
    /// any of them follow, and so do cleanup rules.
    fn retarget_folder(&self, a: &Account, from: &str, to: &str, separator: &str) -> Result<()> {
        let mut pairs = vec![(from.to_owned(), to.to_owned())];
        for (_, data) in self.store.queued_of_kind(&a.id, KIND_FOLDER)? {
            if let Some(Action::CreateFolder { provisional, .. }) = parse_action(&data)
                && let Some(rest) = inside(&provisional, from, separator)
            {
                pairs.push((provisional.clone(), format!("{to}{separator}{rest}")));
            }
        }
        if Self::uses_api(a) {
            self.store.rename_remotes(&a.id, &pairs)?;
        } else {
            for (old, new) in &pairs {
                self.store.rename_mailbox(&a.id, old, new)?;
            }
            // Mail moved into it offline: its ids still name where it was.
            self.store.rename_remotes_cache(&a.id, &pairs)?;
        }
        self.forget_moved_layouts(a, &pairs);
        let mut retention = retention::RetentionSettings::load(&self.store);
        if retention.follow_renames(&a.id, &pairs) {
            retention.save(&self.store)?;
        }
        crate::manage::offline_policy::follow_renames(&self.store, &a.id, &pairs)?;
        Ok(())
    }

    // Deleting for good.

    /// Takes messages deleted for good offline away at once and queues
    /// deleting them on the server: those the server hadn't deleted before
    /// the connection dropped. Callers hold the lock.
    pub(super) fn delete_forever_offline(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        let mut pending = Vec::new();
        for m in mails {
            if self.store.has_message(&m.id)? {
                pending.push(bare(m));
            }
        }
        if pending.is_empty() {
            return Ok(());
        }
        self.make_room(&a.id, pending.len())?;
        for chunk in pending.chunks(ROW_MESSAGES) {
            self.enqueue(
                &a.id,
                Action::DeleteForever {
                    mails: chunk.to_vec(),
                },
            )?;
        }
        self.store.commit_changes(&pending, true)
    }

    // Filters.

    /// Keeps what the filter server is, from filters read or saved.
    pub(super) fn note_filters_meta(&self, a: &Account, state: &sieve::State) {
        let meta = FiltersMeta {
            extensions: state.extensions.clone(),
            other_active: state.other_active.clone(),
            active: state.active,
            vacation_only: state.vacation_only,
            kept_elsewhere: state.kept_elsewhere,
            scripted: state.scripted,
        };
        let key = filters_meta_key(&a.id);
        if let Ok(json) = serde_json::to_string(&meta)
            && self.store.preference(&key).as_deref() != Some(json.as_str())
        {
            let _ = self.store.set_preference(&key, &json);
        }
    }
    /// `filters`, saved offline, as they will be once saved: with what the
    /// filter server was when last asked.
    pub(super) fn queued_filters_state(
        &self,
        a: &Account,
        filters: sieve::Filters,
    ) -> sieve::State {
        let meta: FiltersMeta = self
            .store
            .preference(&filters_meta_key(&a.id))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        sieve::State {
            filters,
            extensions: meta.extensions,
            other_active: meta.other_active,
            // Picacho's script is made the active one when it's saved.
            active: true,
            vacation_only: meta.vacation_only,
            kept_elsewhere: meta.kept_elsewhere,
            scripted: meta.scripted,
            queued: true,
            ..Default::default()
        }
    }
    /// Queues saving the account's filters (the whole set, replacing any
    /// waiting). Callers hold the lock.
    pub(super) fn queue_filters(&self, a: &Account, filters: &sieve::Filters) -> Result<()> {
        let script = filters.raw.clone();
        self.enqueue(
            &a.id,
            Action::SaveFilters {
                filters: sieve::Filters {
                    raw: None,
                    ..filters.clone()
                },
                script,
            },
        )
    }
    /// The filters saved offline that haven't reached the server, if any.
    pub(super) fn waiting_filters(&self, a: &Account) -> Option<sieve::Filters> {
        self.store
            .queued_for_item(&a.id, KIND_FILTERS)
            .ok()?
            .into_iter()
            .rev()
            .find_map(|(_, data)| match parse_action(&data)? {
                Action::SaveFilters { filters, script } => Some(with_script(&filters, &script)),
                _ => None,
            })
    }
    fn replay_filters(
        &self,
        a: &Account,
        filters: &sieve::Filters,
        script: &Option<String>,
    ) -> Result<()> {
        let state = self.save_filters_now(a, &with_script(filters, script))?;
        self.note_filters_meta(a, &state);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::store::Store;

    fn backend() -> Result<(Backend, std::path::PathBuf)> {
        let path = crate::sys::temp_dir().join(format!("picacho-offline-{}", uuid::Uuid::new_v4()));
        Ok((Backend::new(Arc::new(Store::open(&path)?)), path))
    }
    fn offline() -> anyhow::Error {
        anyhow::anyhow!(std::io::Error::from(std::io::ErrorKind::TimedOut))
    }
    fn folder(name: &str, depth: usize) -> RemoteFolder {
        RemoteFolder {
            name: name.into(),
            label: name.rsplit('/').next().unwrap_or(name).into(),
            depth,
            nestable: true,
            subscribed: None,
        }
    }

    /// Changes are kept a row each, sent oldest first, and taken off as sent;
    /// one that fails for now stays with those after it. A queue saved the
    /// earlier way (one preference) is moved over. Nothing goes for its
    /// age: a change made long ago is still sent.
    #[test]
    fn queued_changes_are_kept_and_sent_in_order() -> Result<()> {
        let (b, path) = backend()?;
        let a = Account::new(Provider::Imap);
        let mails = crate::manage::model::demo_mail();
        let change = |n: usize, at: i64| QueuedChange {
            mails: mails[..n].to_vec(),
            change: Change::Read(true),
            at,
            seen: Vec::new(),
            email_state: None,
        };
        let now = chrono::Utc::now().timestamp();
        // Saved by an earlier version: one preference with the whole queue,
        // made a year ago.
        b.store.set_preference(
            &Backend::offline_key(&a.id),
            &serde_json::to_string(&vec![change(1, now - 365 * 86_400)])?,
        )?;
        b.store
            .queue_change(&a.id, 2, &serde_json::to_string(&change(2, now))?)?;
        b.store
            .queue_change(&a.id, 3, &serde_json::to_string(&change(3, now))?)?;
        assert_eq!(b.queued_messages(&a.id), 6);
        assert!(
            b.store.preference(&Backend::offline_key(&a.id)).is_none(),
            "moved"
        );
        // The first goes; the second fails for now: it and the third stay.
        let mut sent = Vec::new();
        let result = b.replay_queue(&a.id, Some(&a), |row| {
            let Queued::Change(q) = row else {
                unreachable!()
            };
            sent.push(q.mails.len());
            if q.mails.len() == 3 {
                Err(offline())
            } else {
                Ok(())
            }
        });
        assert!(result.is_err());
        assert_eq!(
            sent,
            [1, 2, 3],
            "oldest (the moved one, a year old) first, stopping at the failure"
        );
        assert_eq!(
            b.queued_changes(&a.id)
                .iter()
                .map(|c| c.mails.len())
                .collect::<Vec<_>>(),
            [3]
        );
        // Then the rest go.
        b.replay_queue(&a.id, Some(&a), |_| Ok(()))?;
        assert_eq!(b.queued_messages(&a.id), 0);
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// Actions queue beside message changes, in one order; one the server
    /// refuses is let go and said, while those after it still go.
    #[test]
    fn refused_actions_are_let_go_and_said() -> Result<()> {
        let (b, path) = backend()?;
        let a = Account::new(Provider::Imap);
        let mails = crate::manage::model::demo_mail();
        b.enqueue(
            &a.id,
            Action::CreateFolder {
                parent: None,
                leaf: "Receipts".into(),
                provisional: "Receipts".into(),
                separator: "/".into(),
            },
        )?;
        b.store.queue_change(
            &a.id,
            1,
            &serde_json::to_string(&QueuedChange {
                mails: mails[..1].to_vec(),
                change: Change::MoveTo("Receipts".into()),
                at: 1,
                seen: Vec::new(),
                email_state: None,
            })?,
        )?;
        b.enqueue(
            &a.id,
            Action::DeleteForever {
                mails: mails[1..3].to_vec(),
            },
        )?;
        assert_eq!(b.queued_messages(&a.id), 4);
        let mut order = Vec::new();
        b.replay_queue(&a.id, None, |row| {
            match row {
                Queued::Change(_) => order.push("move"),
                Queued::Action(q) => order.push(q.action.kind()),
            }
            match row {
                Queued::Action(q) if matches!(q.action, Action::CreateFolder { .. }) => {
                    bail!("the server refused")
                }
                _ => Ok(()),
            }
        })?;
        assert_eq!(order, [KIND_FOLDER, "move", KIND_DELETE]);
        assert_eq!(b.queued_messages(&a.id), 0);
        let problems = b.offline_problems(&a.id);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("Receipts"), "{problems:?}");
        assert!(problems[0].contains("refused"), "{problems:?}");
        b.dismiss_offline_problems(&a.id)?;
        assert!(b.offline_problems(&a.id).is_empty());
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// Queues are bounded: past the limit a change is refused rather than
    /// growing the queue without end.
    #[test]
    fn queues_are_bounded() -> Result<()> {
        let (b, path) = backend()?;
        let queue = calendar_queue_of("");
        let delete = |n: usize| Action::DeleteForever {
            mails: vec![Mail::default(); n],
        };
        // A change to all but one of the most counted, already waiting.
        b.store
            .queue_action(&queue, KIND_DELETE, "", MOST_COUNTED - 1, "{}")?;
        assert!(b.enqueue(&queue, delete(2)).is_err(), "too many counted");
        b.enqueue(&queue, delete(1))?;
        assert_eq!(b.queued_messages(&queue), MOST_COUNTED);
        // As many rows as a queue keeps: no more.
        let rows = b.store.queue_size(&queue)?.0;
        for _ in rows..MOST_ROWS {
            b.store.queue_action(&queue, KIND_DELETE, "", 0, "{}")?;
        }
        assert!(b.enqueue(&queue, delete(0)).is_err(), "too many rows");
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// A later save of an item replaces its earlier one still waiting;
    /// other items' stay.
    #[test]
    fn saves_replace_the_same_items_waiting() -> Result<()> {
        let (b, path) = backend()?;
        let queue = contacts_queue_of("s1");
        let save = |uid: &str, name: &str| Action::SaveContact {
            server: "https://dav.example".into(),
            book: String::new(),
            card: Card {
                uid: uid.into(),
                name: name.into(),
                ..Default::default()
            },
        };
        b.enqueue(&queue, save("a", "Ann"))?;
        b.enqueue(&queue, save("b", "Bob"))?;
        b.enqueue(&queue, save("a", "Anne"))?;
        let names: Vec<String> = b
            .queued_actions(&queue)
            .into_iter()
            .map(|a| match a {
                Action::SaveContact { card, .. } => card.name,
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(names, ["Bob", "Anne"]);
        assert!(b.waiting_for(&queue, "a"));
        b.drop_queued(&queue, "a", |_| true)?;
        assert!(!b.waiting_for(&queue, "a"));
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// The folder list shows folder changes waiting, in order, over the
    /// server's: made (inside its parent), renamed with what is inside,
    /// moved, subscribed to, deleted.
    #[test]
    fn waiting_folder_changes_show_in_the_list() {
        let listed = vec![folder("Work", 0), folder("Work/Old", 1), folder("Home", 0)];
        let shown = overlay_folders(
            listed,
            [
                Action::CreateFolder {
                    parent: Some("Work".into()),
                    leaf: "New".into(),
                    provisional: "Work/New".into(),
                    separator: "/".into(),
                },
                Action::RenameFolder {
                    name: "Work".into(),
                    leaf: "Jobs".into(),
                    provisional: "Jobs".into(),
                    separator: "/".into(),
                },
                Action::MoveFolder {
                    name: "Home".into(),
                    parent: Some("Jobs".into()),
                    provisional: "Jobs/Home".into(),
                    separator: "/".into(),
                },
                Action::SubscribeFolder {
                    name: "Jobs/New".into(),
                    subscribed: true,
                },
                Action::DeleteFolder {
                    name: "Jobs/Old".into(),
                    separator: "/".into(),
                    guard: None,
                },
            ],
        );
        let names: Vec<(&str, &str, usize)> = shown
            .iter()
            .map(|f| (f.name.as_str(), f.label.as_str(), f.depth))
            .collect();
        assert_eq!(
            names,
            [
                ("Jobs", "Jobs", 0),
                ("Jobs/New", "New", 1),
                ("Jobs/Home", "Home", 1)
            ]
        );
        assert_eq!(shown[1].subscribed, Some(true));
    }

    /// A folder renamed by the server otherwise than shown: the rows
    /// queued since that name it, or a folder inside it, follow.
    #[test]
    fn queued_rows_follow_a_renamed_folder() -> Result<()> {
        let mut mail = Mail {
            id: "acct:Draft/x:1:5".into(),
            remote_folder: "Draft/x".into(),
            ..Default::default()
        };
        let change = QueuedChange {
            mails: vec![mail.clone()],
            change: Change::MoveTo("Draft".into()),
            at: 1,
            seen: Vec::new(),
            email_state: None,
        };
        let data = serde_json::to_string(&change)?;
        let next = rename_in_row("", &data, "Draft", "Drafts2", None).expect("names it");
        let next: QueuedChange = serde_json::from_str(&next)?;
        assert_eq!(next.change, Change::MoveTo("Drafts2".into()));
        assert_eq!(next.mails[0].remote_folder, "Draft/x", "another folder");

        let create = QueuedAction {
            action: Action::CreateFolder {
                parent: Some("Draft".into()),
                leaf: "x".into(),
                provisional: "Draft/x".into(),
                separator: "/".into(),
            },
            at: 1,
        };
        let next = rename_in_row(
            KIND_FOLDER,
            &serde_json::to_string(&create)?,
            "Draft",
            "Drafts2",
            None,
        )
        .expect("names it");
        match parse_action(&next) {
            Some(Action::CreateFolder {
                parent,
                provisional,
                ..
            }) => {
                assert_eq!(parent.as_deref(), Some("Drafts2"));
                assert_eq!(provisional, "Drafts2/x");
            }
            other => panic!("{other:?}"),
        }

        let mut filters = sieve::Filters::default();
        filters.rules.push(sieve::Rule {
            act: sieve::Act::Folder("Draft".into()),
            ..Default::default()
        });
        let save = QueuedAction {
            action: Action::SaveFilters {
                filters,
                script: None,
            },
            at: 1,
        };
        let next = rename_in_row(
            KIND_FILTERS,
            &serde_json::to_string(&save)?,
            "Draft",
            "Drafts2",
            None,
        )
        .expect("files into it");
        assert!(next.contains("Drafts2"), "{next}");

        // Ids re-keyed where the folder is in them.
        mail.remote_folder = "Draft".into();
        mail.id = "acct:Draft:1:5".into();
        let rekey = |id: &str| {
            id.strip_prefix("acct:Draft:")
                .map(|r| format!("acct:Drafts2:{r}"))
        };
        let delete = QueuedAction {
            action: Action::DeleteForever { mails: vec![mail] },
            at: 1,
        };
        let next = rename_in_row(
            KIND_DELETE,
            &serde_json::to_string(&delete)?,
            "Draft",
            "Drafts2",
            Some(&rekey),
        )
        .expect("names it");
        match parse_action(&next) {
            Some(Action::DeleteForever { mails }) => {
                assert_eq!(mails[0].id, "acct:Drafts2:1:5");
                assert_eq!(mails[0].remote_folder, "Drafts2");
            }
            other => panic!("{other:?}"),
        }
        assert!(rename_in_row(KIND_DELETE, &next, "Elsewhere", "X", None).is_none());
        Ok(())
    }

    /// Folders made, renamed and deleted offline show at once and wait in
    /// the queue; the store's list shows them over the server's.
    #[test]
    fn folder_changes_made_offline_show_and_wait() -> Result<()> {
        let (b, path) = backend()?;
        let mut a = Account::new(Provider::Imap);
        a.id = "acct".into();
        b.store.save_folders(
            &a.id,
            &[folder("Work", 0), folder("Work/Old", 1), folder("Home", 0)],
        )?;
        b.store.set_preference(
            "folder_layout:acct",
            &serde_json::to_string(&FolderLayout {
                separator: "/".into(),
                top: String::new(),
            })?,
        )?;
        let made = b.create_folder_offline(&a, Some("Work"), "Taxes")?;
        assert!(
            made.folders
                .iter()
                .any(|f| f.name == "Work/Taxes" && f.depth == 1)
        );
        assert!(
            b.create_folder_offline(&a, Some("Work"), "Taxes").is_err(),
            "already there"
        );
        assert!(
            b.create_folder_offline(&a, None, "a*b").is_err(),
            "IMAP wildcards"
        );
        // A message in Home, renamed offline: it follows the folder here.
        let m = Mail {
            id: "acct:Home:7:1".into(),
            account: "acct".into(),
            remote_folder: "Home".into(),
            folder: Folder::Other,
            uid: 1,
            ..Default::default()
        };
        b.store.save_messages(std::slice::from_ref(&m))?;
        // A change queued before the rename still names Home.
        b.store.queue_change(
            &a.id,
            1,
            &serde_json::to_string(&QueuedChange {
                mails: vec![m.clone()],
                change: Change::Read(true),
                at: 1,
                seen: Vec::new(),
                email_state: None,
            })?,
        )?;
        // Moved into Home offline: its id still names where it was.
        let moved_in = Mail {
            id: "acct:INBOX:7:2".into(),
            account: "acct".into(),
            remote_folder: "Home".into(),
            folder: Folder::Other,
            uid: 2,
            ..Default::default()
        };
        b.store.save_messages(std::slice::from_ref(&moved_in))?;
        let renamed = b.rename_folder_offline(&a, "Home", "House")?;
        assert_eq!(renamed.moved, [("Home".to_owned(), "House".to_owned())]);
        assert!(
            b.store.message("acct:House:7:1")?.is_some(),
            "the cache follows"
        );
        assert_eq!(
            b.store
                .message(&moved_in.id)?
                .map(|m| m.remote_folder)
                .as_deref(),
            Some("House"),
            "and mail moved in offline with it"
        );
        assert_eq!(
            b.queued_changes(&a.id)[0].mails[0].remote_folder,
            "Home",
            "made before the rename: the server still calls it Home"
        );
        let left = b.delete_folder_offline(&a, "Work/Old")?;
        assert!(!left.iter().any(|f| f.name == "Work/Old"));
        assert!(
            b.delete_folder_offline(&a, "Work").is_err(),
            "has folders inside"
        );
        let names: Vec<String> = b.store.folders(&a.id).into_iter().map(|f| f.name).collect();
        assert_eq!(names, ["Work", "Work/Taxes", "House"]);
        assert_eq!(
            b.store
                .listed_folders(&a.id)
                .into_iter()
                .map(|f| f.name)
                .collect::<Vec<_>>(),
            ["Work", "Work/Old", "Home"],
            "the server's own list is kept apart"
        );
        assert_eq!(b.queued_messages(&a.id), 4);
        // The server named the new folder otherwise: what names it follows.
        b.retarget_folder(&a, "Work/Taxes", "Work/Tax", "/")?;
        assert!(b.store.folders(&a.id).iter().any(|f| f.name == "Work/Tax"));
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// A folder deleted offline is deleted only if no mail arrived since.
    #[test]
    fn deleted_folders_are_guarded() {
        let guard = FolderGuard {
            validity: 9,
            uid_next: 40,
            exists: 3,
        };
        assert!(!guard.grew(9, Some(40), 2), "mail only taken out");
        assert!(guard.grew(9, Some(41), 3), "new mail");
        assert!(guard.grew(10, Some(40), 3), "another folder of that name");
        assert!(
            guard.grew(9, None, 4),
            "more than there were, without UIDNEXT"
        );
    }

    /// Offline, messages deleted for good go from here at once and wait
    /// in the queue, just those still here.
    #[test]
    fn deletions_made_offline_wait() -> Result<()> {
        let (b, path) = backend()?;
        let a = Account::new(Provider::Imap);
        let mut mails = crate::manage::model::demo_mail();
        for m in &mut mails {
            m.account = a.id.as_str().into();
        }
        b.store.save_messages(&mails[..2])?;
        b.delete_forever_offline(&a, &mails[..3])?;
        assert!(b.store.message(&mails[0].id)?.is_none());
        match b.queued_actions(&a.id).as_slice() {
            [Action::DeleteForever { mails: queued }] => {
                assert_eq!(queued.len(), 2, "the third wasn't here");
                assert!(queued.iter().all(|m| m.body.is_none()));
            }
            other => panic!("{other:?}"),
        }
        let _ = offline();
        drop(b);
        crate::sys::fs::remove_dir_all(path)?;
        Ok(())
    }
}
