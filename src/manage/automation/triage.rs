//! Triage for other programs (`picacho message mark`, `message move`,
//! `message archive`, `message trash`, `message snooze`, `message undo`):
//! messages marked read or unread, starred or unstarred, moved, archived,
//! moved to Trash and snoozed, a batch at a time (`MAX_TRIAGE_IDS`), as
//! the window's own commands do, then put back as they were on asking.
//!
//! Each is done in the answering process through its `Backend`
//! (`Host::backend`: `Backend::triage`, `Backend::snooze`), with no window
//! opened for it; a window running lists the mail as it is now
//! (`Host::mail_changed`). Nothing is deleted for good: Trash is a folder
//! like the others, and a message in Trash moved there again stays.
//!
//! They keep to the request's `Gate` as reading does: they need the
//! `triage_and_drafts` tier, aren't answered while Picacho is locked, and
//! every message must be one programs may read (in an account they see,
//! not in a folder kept from them), or the whole request is refused as
//! `Failure::NoSuchMessage` naming the first that isn't, before anything
//! is done. Mail isn't moved into a folder kept from programs
//! (`Failure::Scope`, naming it), nor to a folder its account doesn't
//! have (`Failure::BadRequest`, `to`). A message already as asked is
//! `unchanged`: nothing is done to it, and an undo leaves it alone.
//!
//! What changed is kept, by a random token, for `UNDO_FOR` (at most
//! `UNDO_KEPT` commands, `UNDO_KEPT_BYTES` together:
//! `Store::save_undo`): each mark's message ids, a move's rows as they
//! were, a snooze's rows as they were with the snoozes it replaced.
//! `message undo TOKEN` puts each back once: marks the other way, moves
//! back with `Backend::undo_triage` as the window's Undo does, snoozes with
//! `Backend::undo_snooze` (the mail back in the folder it was in, read or
//! unread and pinned as it was, and a message snoozed before keeping its
//! earlier time). Each message put back says the id it has now where the
//! move gave it another (`TriagedMessage::new_id`), as the triage's answer
//! does. What couldn't be put back (a server's error, a folder kept from
//! programs now, an account they no longer see) stays kept for another try
//! until the token expires; the rest is done meanwhile.
//!
//! A dry run checks everything doing it would and answers with its plan
//! (`Reply::DryRun::plan`): what would change and what is already as
//! asked, with no token.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::*;
use crate::manage::backend::{Backend, Change, Moved, Snoozed};
use crate::manage::model::{Account, Folder, Mail, Mailbox};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// The version of what an undo token keeps (`Journal`).
const JOURNAL_VERSION: u32 = 1;

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// Whether mail may be triaged now: within `gate`'s tier
/// (`triage_and_drafts`), and not while Picacho is locked.
pub fn triage_allowed(store: &Store, gate: &Gate) -> Result<(), Reply> {
    gate.admit(MESSAGE_MARK.scope)?;
    if crate::manage::applock::locked_now(store) {
        return Err(Reply::failed(Failure::Locked, ""));
    }
    Ok(())
}

/// The backend `host` triages with.
fn backend_of(host: &dyn Host) -> Result<&Backend, Reply> {
    host.backend()
        .ok_or_else(|| Reply::failed(Failure::Unavailable, ""))
}

/// What a triage command does to its messages.
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Mark {
        read: Option<bool>,
        starred: Option<bool>,
    },
    /// To the folder as asked (`MoveRequest::to`).
    Move(String),
    Archive,
    Trash,
    Snooze(i64),
}

/// The ids and what to do of a triage command; `None` for other requests
/// (an undo among them).
fn kind_of(request: &Request) -> Option<(&[String], Kind)> {
    Some(match request {
        Request::MessageMark(m) => (
            &m.ids,
            Kind::Mark {
                read: m.read,
                starred: m.starred,
            },
        ),
        Request::MessageMove(m) => (&m.ids, Kind::Move(m.to.clone())),
        Request::MessageArchive(m) => (&m.ids, Kind::Archive),
        Request::MessageTrash(m) => (&m.ids, Kind::Trash),
        Request::MessageSnooze(s) => (&s.ids, Kind::Snooze(s.until)),
        _ => return None,
    })
}

/// The messages `ids` name, in that order, where programs may read each
/// (`reading::visible_message`, read in one look at the store); the first
/// that isn't is as a message that isn't there.
pub fn visible_messages(store: &Store, gate: &Gate, ids: &[String]) -> Result<Vec<Mail>, Reply> {
    let mut found: HashMap<String, Mail> = store
        .summaries_by_ids(ids)
        .map_err(internal)?
        .into_iter()
        .map(|m| (m.id.clone(), m))
        .collect();
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        match found.remove(id) {
            Some(m) if !m.pending && gate.sees_account(&m.account) && !gate.excludes(&m) => {
                out.push(m)
            }
            _ => return Err(Reply::failed(Failure::NoSuchMessage, clean(id))),
        }
    }
    Ok(out)
}

/// The change that moves mail to `to` (a folder's key as `folders` gives
/// it, or a server folder's name) in account `a`, if it has that folder
/// and mail can be moved there; else the reply saying why not.
fn destination(store: &Store, gate: &Gate, a: &Account, to: &str) -> Result<Change, Reply> {
    let bad = || Reply::failed(Failure::BadRequest, "to");
    let change = match to.to_ascii_lowercase().as_str() {
        "inbox" => Change::Move(Folder::Inbox),
        "archive" => Change::Move(Folder::Archive),
        "junk" | "spam" => Change::Move(Folder::Junk),
        "trash" => Change::Move(Folder::Trash),
        // Not where triage puts mail: assembled from other folders, or
        // what's sent and written.
        "sent" | "drafts" | "starred" | "all" | "other" => return Err(bad()),
        _ => {
            if !Backend::can_manage_folders(a) {
                return Err(bad());
            }
            let asked = to.strip_prefix("remote:").unwrap_or(to);
            let folders = store.folders(&a.id);
            let name = folders
                .iter()
                .find(|f| f.name == asked)
                .or_else(|| {
                    folders
                        .iter()
                        .find(|f| crate::sync::transport::decode_name(&f.name) == asked)
                })
                .map(|f| f.name.clone())
                .ok_or_else(bad)?;
            Change::MoveTo(name)
        }
    };
    let key = key_of(&change);
    if gate.excludes_mailbox(&a.id, &key) {
        return Err(Reply::failed(Failure::Scope, clean(&key)));
    }
    Ok(change)
}

/// The key of the folder `change` moves mail to (`Mailbox::key`).
fn key_of(change: &Change) -> String {
    match change {
        Change::Move(folder) => Mailbox::Standard(*folder).key(),
        Change::MoveTo(name) => Mailbox::Remote(name.clone()).key(),
        _ => String::new(),
    }
}

/// `m` as a triage answer describes it (`TriagedMessage`): as it is now.
fn described(m: &Mail) -> TriagedMessage {
    TriagedMessage {
        id: m.id.clone(),
        account: m.account.to_string(),
        mailbox: clean(&m.mailbox().key()),
        unread: m.unread,
        starred: m.starred,
        new_id: None,
    }
}

/// Messages of one account to change in one way (`change`; `None`:
/// snoozed).
struct Group {
    account: Account,
    change: Option<Change>,
    mails: Vec<Mail>,
}

/// What a triage command would do, checked: its groups, the ids already
/// as asked, and where its mail goes.
struct Plan {
    groups: Vec<Group>,
    unchanged: Vec<String>,
    to: Option<String>,
    until: Option<i64>,
}

/// The messages of `groups`, each once, in the order asked for (`order`).
fn affected_of<'a>(
    groups: impl IntoIterator<Item = &'a Group>,
    order: &[String],
) -> Vec<TriagedMessage> {
    let mut by_id: HashMap<&str, &Mail> = HashMap::new();
    for g in groups {
        for m in &g.mails {
            by_id.entry(m.id.as_str()).or_insert(m);
        }
    }
    order
        .iter()
        .filter_map(|id| by_id.get(id.as_str()).map(|m| described(m)))
        .collect()
}

/// What doing a triage command (`ids`, `kind`) would come to, checked as
/// doing it checks: the tier and the lock, every message one programs may
/// read, its account, where its mail would go.
fn plan(host: &dyn Host, gate: &Gate, ids: &[String], kind: &Kind) -> Result<Plan, Reply> {
    let store = host.store();
    triage_allowed(store, gate)?;
    backend_of(host)?;
    let mails = visible_messages(store, gate, ids)?;
    let accounts = store.accounts().map_err(internal)?;
    let mut groups: Vec<Group> = Vec::new();
    let mut unchanged = Vec::new();
    let mut destinations: HashMap<String, Change> = HashMap::new();
    let mut to = None;
    let mut until = None;
    if let Kind::Snooze(at) = kind {
        if !snooze_time_ok(*at, chrono::Utc::now().timestamp()) {
            return Err(Reply::failed(Failure::BadRequest, "until"));
        }
        until = Some(*at);
    }
    for m in mails {
        let a = accounts
            .iter()
            .find(|a| a.id == m.account)
            .ok_or_else(|| Reply::failed(Failure::NoSuchMessage, clean(&m.id)))?;
        let changes: Vec<Option<Change>> = match kind {
            Kind::Mark { read, starred } => read
                .map(Change::Read)
                .into_iter()
                .chain(starred.map(Change::Star))
                .filter(|c| !c.shown_by(&m))
                .map(Some)
                .collect(),
            Kind::Move(_) | Kind::Archive | Kind::Trash => {
                let change = match destinations.get(&a.id) {
                    Some(change) => change.clone(),
                    None => {
                        let change = match kind {
                            Kind::Move(asked) => destination(store, gate, a, asked)?,
                            Kind::Archive => destination(store, gate, a, "archive")?,
                            _ => destination(store, gate, a, "trash")?,
                        };
                        destinations.insert(a.id.clone(), change.clone());
                        change
                    }
                };
                // Accounts' folders are named alike: the first says where.
                to.get_or_insert_with(|| clean(&key_of(&change)));
                if change.moved_already(&m) {
                    Vec::new()
                } else {
                    vec![Some(change)]
                }
            }
            Kind::Snooze(_) => {
                Backend::snoozable(a, &m)
                    .map_err(|e| Reply::failed(Failure::BadRequest, clean(&format!("{e:#}"))))?;
                vec![None]
            }
        };
        if changes.is_empty() {
            unchanged.push(m.id.clone());
            continue;
        }
        for change in changes {
            match groups
                .iter_mut()
                .find(|g| g.account.id == a.id && g.change == change)
            {
                Some(g) => g.mails.push(m.clone()),
                None => groups.push(Group {
                    account: a.clone(),
                    change,
                    mails: vec![m.clone()],
                }),
            }
        }
    }
    Ok(Plan {
        groups,
        unchanged,
        to,
        until,
    })
}

/// The reply a triage command's (or an undo's) outcome is given in.
fn reply_for(request: &Request, triaged: Triaged) -> Reply {
    let triaged = Box::new(triaged);
    match request {
        Request::MessageMark(_) => Reply::Marked(triaged),
        Request::MessageMove(_) => Reply::Moved(triaged),
        Request::MessageArchive(_) => Reply::Archived(triaged),
        Request::MessageTrash(_) => Reply::Trashed(triaged),
        Request::MessageSnooze(_) => Reply::Snoozed(triaged),
        _ => Reply::Undone(triaged),
    }
}

/// What a dry run of a triage command (or an undo) answers: everything
/// doing it would check, then its plan. `None` for other requests.
pub(super) fn plan_triage(
    host: &dyn Host,
    gate: &Gate,
    request: &Request,
) -> Option<Result<Reply, Reply>> {
    if let Request::MessageUndo(u) = request {
        return Some(plan_undo(host, gate, u).map(|(_, triaged)| Reply::DryRun {
            request: Box::new(request.clone()),
            plan: Some(Box::new(triaged)),
            event: None,
            task: None,
            tasks: None,
        }));
    }
    let (ids, kind) = kind_of(request)?;
    Some(plan(host, gate, ids, &kind).map(|p| Reply::DryRun {
        request: Box::new(request.clone()),
        plan: Some(Box::new(Triaged {
            affected: affected_of(&p.groups, ids),
            unchanged: p.unchanged.clone(),
            failed: Vec::new(),
            to: p.to.clone(),
            until: p.until,
            undo: None,
        })),
        event: None,
        task: None,
        tasks: None,
    }))
}

/// What an undo token keeps: the steps that put back what was done.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Journal {
    v: u32,
    steps: Vec<Step>,
}

/// One account's part of what was done, as put back.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Step {
    /// Marks: `change` (the other way) puts them back.
    Mark {
        account: String,
        change: Change,
        messages: Vec<TriagedMessage>,
    },
    /// Moved: each row as it was, and the move.
    Move {
        account: String,
        moved: Vec<MovedRow>,
        messages: Vec<TriagedMessage>,
    },
    /// Snoozed: each row as it was and its move to the Snoozed folder
    /// (`moved`), their Message-IDs, and the snoozes some had before
    /// (`previous`), which they keep again.
    Snooze {
        account: String,
        message_ids: Vec<String>,
        moved: Vec<MovedRow>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        previous: Vec<Snoozed>,
        messages: Vec<TriagedMessage>,
    },
}

impl Step {
    fn account(&self) -> &str {
        match self {
            Step::Mark { account, .. }
            | Step::Move { account, .. }
            | Step::Snooze { account, .. } => account,
        }
    }

    fn messages(&self) -> &[TriagedMessage] {
        match self {
            Step::Mark { messages, .. }
            | Step::Move { messages, .. }
            | Step::Snooze { messages, .. } => messages,
        }
    }

    /// The rows as they were before a move or a snooze (none for marks).
    fn moved(&self) -> &[MovedRow] {
        match self {
            Step::Mark { .. } => &[],
            Step::Move { moved, .. } | Step::Snooze { moved, .. } => moved,
        }
    }

    /// The step kept to the messages whose ids `keep` says (as they were
    /// before), and the rest: each `None` when it has none.
    fn split(self, keep: impl Fn(&str) -> bool) -> (Option<Step>, Option<Step>) {
        let part = |step: &Step, wanted: bool| -> Option<Step> {
            let ids: HashSet<&str> = step
                .messages()
                .iter()
                .map(|m| m.id.as_str())
                .filter(|id| keep(id) == wanted)
                .collect();
            if ids.is_empty() {
                return None;
            }
            let messages: Vec<TriagedMessage> = step
                .messages()
                .iter()
                .filter(|m| ids.contains(m.id.as_str()))
                .cloned()
                .collect();
            let moved: Vec<MovedRow> = step
                .moved()
                .iter()
                .filter(|m| ids.contains(m.before.id.as_str()))
                .cloned()
                .collect();
            Some(match step {
                Step::Mark {
                    account, change, ..
                } => Step::Mark {
                    account: account.clone(),
                    change: change.clone(),
                    messages,
                },
                Step::Move { account, .. } => Step::Move {
                    account: account.clone(),
                    moved,
                    messages,
                },
                Step::Snooze {
                    account, previous, ..
                } => {
                    let message_ids: Vec<String> = moved
                        .iter()
                        .map(|m| m.before.message_id.trim().to_owned())
                        .collect();
                    Step::Snooze {
                        account: account.clone(),
                        previous: previous
                            .iter()
                            .filter(|p| message_ids.contains(&p.message_id))
                            .cloned()
                            .collect(),
                        message_ids,
                        moved,
                        messages,
                    }
                }
            })
        };
        let kept = part(&self, true);
        let rest = part(&self, false);
        (kept, rest)
    }
}

/// A moved message's row as it was (`backend::Moved`, written down).
#[derive(Clone, Debug, Serialize, Deserialize)]
struct MovedRow {
    before: Mail,
    change: Change,
    pinned_here: bool,
}

impl MovedRow {
    fn of(m: &Mail, change: &Change, pins: &crate::manage::pins::LocalPins) -> Self {
        Self {
            before: m.clone(),
            change: change.clone(),
            pinned_here: pins.has(&m.id),
        }
    }

    fn moved(&self) -> Moved {
        Moved {
            before: self.before.clone(),
            change: self.change.clone(),
            pinned_here: self.pinned_here,
        }
    }
}

/// The change that puts back `change` done to `m`: the mark it had.
fn reverse(change: &Change, m: &Mail) -> Option<Change> {
    match change {
        Change::Read(_) => Some(Change::Read(!m.unread)),
        Change::Star(_) => Some(Change::Star(m.starred)),
        _ => None,
    }
}

/// The step that puts back `group`, done: a snooze's needs the folder it
/// went to and the snoozes its messages had before (`snoozed`).
fn step_of(
    group: &Group,
    pins: &crate::manage::pins::LocalPins,
    snoozed: Option<(&str, Vec<Snoozed>)>,
) -> Option<Step> {
    let account = group.account.id.clone();
    let messages: Vec<TriagedMessage> = group.mails.iter().map(described).collect();
    match &group.change {
        None => {
            let (folder, previous) = snoozed?;
            let change = Change::MoveTo(folder.to_owned());
            Some(Step::Snooze {
                account,
                message_ids: group
                    .mails
                    .iter()
                    .map(|m| m.message_id.trim().to_owned())
                    .collect(),
                moved: group
                    .mails
                    .iter()
                    .map(|m| MovedRow::of(m, &change, pins))
                    .collect(),
                previous,
                messages,
            })
        }
        Some(change) if change.moves() => Some(Step::Move {
            account,
            moved: group
                .mails
                .iter()
                .map(|m| MovedRow::of(m, change, pins))
                .collect(),
            messages,
        }),
        // Every message of a group had the same mark before.
        Some(change) => Some(Step::Mark {
            account,
            change: reverse(change, group.mails.first()?)?,
            messages,
        }),
    }
}

/// The snoozes `mails` of account `a` have now that snoozing them again
/// would replace: each one's whose message waits in its Snoozed folder
/// still (an entry left of a message moved out by hand is no snooze).
fn snoozes_of(backend: &Backend, a: &Account, mails: &[Mail]) -> Vec<Snoozed> {
    backend
        .snoozed(&a.id)
        .into_iter()
        .filter(|s| {
            mails.iter().any(|m| {
                m.message_id.trim() == s.message_id
                    && m.folder == Folder::Other
                    && m.remote_folder == s.folder
            })
        })
        .collect()
}

/// The id message `m` (as it was) has now in the folder `key`, where it
/// isn't its own: a move gave it another (an IMAP message's new UID, as
/// the server said, an Exchange item's new id). `None` where its row is
/// there under its own id, or no row there is known yet.
fn id_in(store: &Store, m: &Mail, key: &str) -> Option<String> {
    if let Ok(Some(row)) = store.message(&m.id)
        && row.mailbox().key() == key
    {
        return None;
    }
    let message_id = m.message_id.trim();
    if message_id.is_empty() {
        return None;
    }
    store
        .copies_of(&m.account, message_id)
        .ok()?
        .into_iter()
        .find(|c| c.id != m.id && c.mailbox().key() == key)
        .map(|c| c.id)
}

/// A new undo token: 128 random bits, as letters and digits.
fn new_token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// Does a triage command (or an undo) as `request` asks, where `host`
/// runs.
pub fn triage(host: &dyn Host, gate: &Gate, request: &Request) -> Result<Reply, Reply> {
    if let Request::MessageUndo(u) = request {
        return undo(host, gate, u).map(|t| reply_for(request, t));
    }
    let Some((ids, kind)) = kind_of(request) else {
        return Err(Reply::failed(Failure::BadRequest, ""));
    };
    let store = host.store();
    let plan = plan(host, gate, ids, &kind)?;
    let backend = backend_of(host)?;
    // Pins kept on this computer, which a move (a snooze's too) takes
    // along for its undo, as the window's Undo does: read once, and only
    // for moves.
    let pins = if plan
        .groups
        .iter()
        .any(|g| g.change.as_ref().is_none_or(Change::moves))
    {
        crate::manage::pins::LocalPins::load(store)
    } else {
        Default::default()
    };
    let mut steps = Vec::new();
    let mut failed: Vec<TriageFailure> = Vec::new();
    let mut done: Vec<&Group> = Vec::new();
    let mut new_ids: HashMap<String, String> = HashMap::new();
    let mut changed_accounts: Vec<String> = Vec::new();
    for group in &plan.groups {
        // Where its mail went, and (a snooze's) the snoozes it replaced.
        let result: anyhow::Result<(Option<String>, Option<Vec<Snoozed>>)> =
            match (&group.change, plan.until) {
                (Some(change), _) => backend
                    .triage(&group.account, &group.mails, change.clone())
                    .map(|()| (change.moves().then(|| key_of(change)), None)),
                (None, Some(until)) => {
                    let previous = snoozes_of(backend, &group.account, &group.mails);
                    backend
                        .snooze(&group.account, &group.mails, until)
                        .map(|folder| {
                            // Other computers show them snoozed too (best
                            // effort: shared again later).
                            let _ = backend.share_snoozed(&group.account, true);
                            (Some(folder), Some(previous))
                        })
                }
                (None, None) => Ok((None, None)),
            };
        match result {
            Ok((to, previous)) => {
                let snoozed = match (&previous, &to) {
                    (Some(previous), Some(folder)) => Some((folder.as_str(), previous.clone())),
                    _ => None,
                };
                if let Some(step) = step_of(group, &pins, snoozed) {
                    steps.push(step);
                }
                // A snooze's folder is a server folder's name.
                let key = match (&to, previous.is_some()) {
                    (Some(folder), true) => Some(Mailbox::Remote(folder.clone()).key()),
                    (to, _) => to.clone(),
                };
                if let Some(key) = key {
                    for m in &group.mails {
                        if let Some(id) = id_in(store, m, &key) {
                            new_ids.insert(m.id.clone(), id);
                        }
                    }
                }
                done.push(group);
            }
            Err(e) => failed.push(TriageFailure {
                account: group.account.id.clone(),
                ids: group.mails.iter().map(|m| m.id.clone()).collect(),
                error: clean(&format!("{e:#}")),
            }),
        }
        if !changed_accounts.contains(&group.account.id) {
            changed_accounts.push(group.account.id.clone());
        }
    }
    let undo = keep_undo(store, steps);
    if !changed_accounts.is_empty() {
        host.mail_changed(&changed_accounts);
    }
    let mut affected = affected_of(done, ids);
    for m in &mut affected {
        m.new_id = new_ids.remove(&m.id);
    }
    Ok(reply_for(
        request,
        Triaged {
            affected,
            unchanged: plan.unchanged,
            failed,
            to: plan.to,
            until: plan.until,
            undo,
        },
    ))
}

/// Keeps `steps` to be undone under a new token, which it returns (with
/// when it expires); `None` when nothing was done, or it couldn't be kept
/// (what was done stays done).
fn keep_undo(store: &Store, steps: Vec<Step>) -> Option<UndoInfo> {
    if steps.is_empty() {
        return None;
    }
    let journal = Journal {
        v: JOURNAL_VERSION,
        steps,
    };
    let data = match serde_json::to_string(&journal) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Picacho: couldn't keep a program's change to undo: {e:#}");
            return None;
        }
    };
    let now = chrono::Utc::now().timestamp();
    let token = new_token();
    let expires_at = now + UNDO_FOR;
    if let Err(e) = store.save_undo(&token, now, expires_at, &data) {
        eprintln!("Picacho: couldn't keep a program's change to undo: {e:#}");
        return None;
    }
    Some(UndoInfo {
        token,
        expires_at,
        command: MESSAGE_UNDO.command.to_owned(),
    })
}

/// The tokens being undone now, in this process: one undo at a time each.
static UNDOING: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// Holds a token while it's undone; let go when dropped.
struct Undoing(String);

impl Undoing {
    /// `token`, unless it's being undone already.
    fn hold(token: &str) -> Option<Self> {
        let mut undoing = UNDOING.lock().unwrap_or_else(|e| e.into_inner());
        undoing
            .get_or_insert_with(HashSet::new)
            .insert(token.to_owned())
            .then(|| Self(token.to_owned()))
    }
}

impl Drop for Undoing {
    fn drop(&mut self) {
        let mut undoing = UNDOING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(set) = undoing.as_mut() {
            set.remove(&self.0);
        }
    }
}

/// What undoing a token would do, as it can be now.
struct UndoPlan {
    /// What may be put back now.
    doable: Vec<Step>,
    /// Messages that would go back to folders kept from programs now:
    /// kept for later (if the folder is shown again), and said as failed.
    held: Vec<Step>,
    /// Steps of accounts programs don't see now: kept, and never said.
    hidden: Vec<Step>,
}

/// Why `held` isn't put back, by account: the folders are kept from
/// programs.
fn held_failures(held: &[Step]) -> Vec<TriageFailure> {
    held.iter()
        .map(|s| TriageFailure {
            account: s.account().to_owned(),
            ids: s.messages().iter().map(|m| m.id.clone()).collect(),
            error: t!("cli-scope-folder").to_owned(),
        })
        .collect()
}

/// The messages of `steps`, each once, in their order.
fn messages_of(steps: &[Step]) -> Vec<TriagedMessage> {
    let mut all: Vec<TriagedMessage> = Vec::new();
    for m in steps.iter().flat_map(|s| s.messages()) {
        if !all.iter().any(|a| a.id == m.id) {
            all.push(m.clone());
        }
    }
    all
}

/// What undoing `asked` would put back, checked as undoing it checks: the
/// tier and the lock, a token kept and not expired, its accounts still
/// ones programs see, and mail going back only to folders programs may
/// read (the rest held back, `UndoPlan::held`). A token not kept (never
/// given, expired, undone, or only of accounts programs no longer see,
/// whose steps are kept but never said) is `Failure::BadRequest` naming
/// `token`.
fn plan_undo(
    host: &dyn Host,
    gate: &Gate,
    asked: &UndoRequest,
) -> Result<(UndoPlan, Triaged), Reply> {
    let store = host.store();
    triage_allowed(store, gate)?;
    backend_of(host)?;
    let gone = || Reply::failed(Failure::BadRequest, "token");
    let now = chrono::Utc::now().timestamp();
    let data = store
        .undo_entry(&asked.token, now)
        .map_err(internal)?
        .ok_or_else(gone)?;
    let journal: Journal = serde_json::from_str(&data).map_err(|_| gone())?;
    if journal.v != JOURNAL_VERSION {
        return Err(gone());
    }
    let accounts = store.accounts().map_err(internal)?;
    let mut plan = UndoPlan {
        doable: Vec::new(),
        held: Vec::new(),
        hidden: Vec::new(),
    };
    for step in journal.steps {
        if !gate.sees_account(step.account()) || !accounts.iter().any(|a| a.id == step.account()) {
            plan.hidden.push(step);
            continue;
        }
        // Where each message goes back to (marks stay where they are, and
        // are looked at as they're put back).
        let excluded: HashSet<String> = step
            .moved()
            .iter()
            .filter(|m| gate.excludes(&m.before))
            .map(|m| m.before.id.clone())
            .collect();
        let (doable, held) = step.split(|id| !excluded.contains(id));
        plan.doable.extend(doable);
        plan.held.extend(held);
    }
    if plan.doable.is_empty() && plan.held.is_empty() {
        return Err(gone());
    }
    let triaged = Triaged {
        affected: messages_of(&plan.doable),
        failed: held_failures(&plan.held),
        ..Triaged::default()
    };
    Ok((plan, triaged))
}

/// Puts back what the triage command `asked.token` names did: each step
/// once. What couldn't be put back (a server that didn't answer, a folder
/// kept from programs now, an account they don't see now) is kept for
/// another try until the token expires; once everything is, the token is
/// forgotten.
fn undo(host: &dyn Host, gate: &Gate, asked: &UndoRequest) -> Result<Triaged, Reply> {
    let _held =
        Undoing::hold(&asked.token).ok_or_else(|| Reply::failed(Failure::InProgress, ""))?;
    let store = host.store();
    let (plan, _) = plan_undo(host, gate, asked)?;
    let backend = backend_of(host)?;
    let accounts = store.accounts().map_err(internal)?;
    let mut affected: Vec<TriagedMessage> = Vec::new();
    let mut unchanged: Vec<String> = Vec::new();
    let mut failed: Vec<TriageFailure> = held_failures(&plan.held);
    let mut remaining: Vec<Step> = plan.held;
    remaining.extend(plan.hidden);
    let mut changed_accounts: Vec<String> = Vec::new();
    for step in plan.doable {
        let Some(a) = accounts.iter().find(|a| a.id == step.account()) else {
            continue;
        };
        match undo_step(store, gate, backend, a, &step, &mut unchanged) {
            Ok(back) => {
                for m in back {
                    if !affected.iter().any(|x| x.id == m.id) {
                        affected.push(m);
                    }
                }
            }
            Err(e) => {
                failed.push(TriageFailure {
                    account: a.id.clone(),
                    ids: step.messages().iter().map(|m| m.id.clone()).collect(),
                    error: clean(&format!("{e:#}")),
                });
                remaining.push(step);
            }
        }
        if !changed_accounts.contains(&a.id) {
            changed_accounts.push(a.id.clone());
        }
    }
    let kept = if remaining.is_empty() {
        store.remove_undo(&asked.token)
    } else {
        serde_json::to_string(&Journal {
            v: JOURNAL_VERSION,
            steps: remaining,
        })
        .map_err(anyhow::Error::from)
        .and_then(|data| store.update_undo(&asked.token, &data))
    };
    if let Err(e) = kept {
        eprintln!("Picacho: couldn't note a program's undo: {e:#}");
    }
    if !changed_accounts.is_empty() {
        host.mail_changed(&changed_accounts);
    }
    unchanged.retain(|id| !affected.iter().any(|m| &m.id == id));
    unchanged.dedup();
    Ok(Triaged {
        affected,
        unchanged,
        failed,
        to: None,
        until: None,
        undo: None,
    })
}

/// `messages` of `step` that `back` names (by their ids before), each with
/// the id it has now where it has another; the rest go to `unchanged`.
fn put_back(
    store: &Store,
    step: &Step,
    back: &[String],
    unchanged: &mut Vec<String>,
) -> Vec<TriagedMessage> {
    let mut out = Vec::new();
    for m in step.messages() {
        if !back.contains(&m.id) {
            unchanged.push(m.id.clone());
            continue;
        }
        let mut m = m.clone();
        m.new_id = step
            .moved()
            .iter()
            .find(|r| r.before.id == m.id)
            .and_then(|r| id_in(store, &r.before, &r.before.mailbox().key()));
        out.push(m);
    }
    out
}

/// Puts back `step` of account `a`: the messages put back, as they are
/// again. Messages already back as they were, or no longer where
/// programs may reach them (or where the command put them), go to
/// `unchanged`.
fn undo_step(
    store: &Store,
    gate: &Gate,
    backend: &Backend,
    a: &Account,
    step: &Step,
    unchanged: &mut Vec<String>,
) -> anyhow::Result<Vec<TriagedMessage>> {
    match step {
        Step::Mark {
            change, messages, ..
        } => {
            let ids: Vec<String> = messages.iter().map(|m| m.id.clone()).collect();
            let rows: HashMap<String, Mail> = store
                .summaries_by_ids(&ids)?
                .into_iter()
                .map(|m| (m.id.clone(), m))
                .collect();
            let mut now = Vec::new();
            let mut back = Vec::new();
            for m in messages {
                match rows.get(&m.id) {
                    Some(row)
                        if row.account == a.id
                            && gate.sees_account(&row.account)
                            && !gate.excludes(row)
                            && !change.shown_by(row) =>
                    {
                        now.push(row.clone());
                        back.push(m.clone());
                    }
                    _ => unchanged.push(m.id.clone()),
                }
            }
            if !now.is_empty() {
                backend.triage(a, &now, change.clone())?;
            }
            Ok(back)
        }
        Step::Move { moved, .. } => {
            let moved: Vec<Moved> = moved
                .iter()
                .filter(|m| m.before.account == a.id && m.change.moves())
                .map(MovedRow::moved)
                .collect();
            let back = backend.undo_triage(a, &moved)?;
            Ok(put_back(store, step, &back, unchanged))
        }
        Step::Snooze {
            message_ids,
            moved,
            previous,
            ..
        } => {
            let rows: Vec<Moved> = moved
                .iter()
                .filter(|m| m.before.account == a.id && m.change.moves())
                .map(MovedRow::moved)
                .collect();
            let mut back = backend.undo_snooze(a, &rows, message_ids, previous)?;
            // Snoozed before: never moved, back to the time it had.
            back.extend(
                moved
                    .iter()
                    .filter(|m| {
                        previous
                            .iter()
                            .any(|p| p.message_id == m.before.message_id.trim())
                    })
                    .map(|m| m.before.id.clone()),
            );
            // As it was here: so on other computers too.
            let _ = backend.share_snoozed(a, true);
            Ok(put_back(store, step, &back, unchanged))
        }
    }
}

#[cfg(test)]
#[path = "triage_tests.rs"]
mod tests;
