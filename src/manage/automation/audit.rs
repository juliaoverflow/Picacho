//! What programs and AI agents asked Picacho (Settings → Privacy → Agent
//! Activity): one `AuditEntry` per request answered over the socket, or by
//! the command line itself: when, in which profile, from which client
//! (`Client`: the command line or an MCP server), the command (the
//! operation's name, which is also the MCP tool's), the account it named,
//! and how it ended (`status_of`: `ok`, `partial`, `dry_run`, or the
//! failure's code).
//!
//! Never what was searched for, a message's subject, text or recipients,
//! files attached, nor idempotency keys: only what says who asked for
//! what, so the log holds nothing more than the account list does.
//!
//! The log is in the profile's database (`audit_store.rs`, the
//! `automation_audit` table, encrypted with the mail), kept to the newest
//! `AUDIT_KEPT` entries, and never synced. Unread counts the command line
//! gives from the widgets' snapshot while Picacho isn't running don't open
//! the database: they are noted in a small file beside it
//! (`PENDING_FILE`, bounded by `MAX_PENDING_BYTES`, this user's alone),
//! which the database takes in the next time anything is recorded or the
//! log is read (`with_pending`). So are the requests the socket's listener
//! refuses before they reach a `Host` (`note_refused`, `note_unreadable`):
//! unreadable, too many at once, cancelled before they started. The file
//! is locked while it's written and while it's taken in, and emptied only
//! once the database holds what it had, so nothing noted is lost between.
//!
//! Each entry keeps the profile's id with its name, so the log names a
//! profile renamed since as it's called now (`audit_log`).
use super::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The most entries the log keeps: the newest.
pub const AUDIT_KEPT: usize = 1000;
/// Beside the database: entries noted without opening it.
pub const PENDING_FILE: &str = "automation-audit.pending";
/// The largest `PENDING_FILE` written or read: beyond it, nothing more is
/// noted until the database takes them in.
const MAX_PENDING_BYTES: u64 = 64 * 1024;
/// The longest line of `PENDING_FILE` read: anything longer was not
/// written by Picacho.
const MAX_PENDING_LINE: usize = 2048;
/// The longest profile name kept, in characters (`profiles::MAX_NAME`).
const MAX_PROFILE_CHARS: usize = crate::manage::profiles::MAX_NAME;
/// The longest account kept, in characters (an address's length).
const MAX_ACCOUNT_CHARS: usize = MAX_ACCOUNT;

/// The command of a request that couldn't be read (or a session refused
/// before any request): no operation's.
pub const UNKNOWN_COMMAND: &str = "unknown";
/// The longest profile id kept (`profiles::valid_id`'s).
const MAX_PROFILE_ID: usize = 96;

/// Statuses that aren't a failure's code.
const OK: &str = "ok";
/// A check some accounts failed.
const PARTIAL: &str = "partial";
/// Checked, and not done (`Asked::dry_run`).
const DRY_RUN: &str = "dry_run";

/// One request, as the log keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    /// When it was answered (Unix seconds).
    pub at: i64,
    /// The profile's name, as it was then; empty where Picacho has no
    /// profiles (phones) or the data folder is none of them.
    #[serde(default)]
    pub profile: String,
    /// The profile's id (`profiles::Profile::id`), which a rename keeps;
    /// empty where `profile` is.
    #[serde(default)]
    pub profile_id: String,
    #[serde(default)]
    pub client: Client,
    /// The operation (`search`): the command typed, the MCP tool called;
    /// `UNKNOWN_COMMAND` for a request that couldn't be read.
    pub command: String,
    /// The account it named: its address where it is one of Picacho's,
    /// otherwise what was asked for (cleaned, cut short). Empty when it
    /// named none (every account programs see).
    #[serde(default)]
    pub account: String,
    /// `ok`, `partial` (some accounts failed), `dry_run`, or a failure's
    /// code (`Failure::code`: `scope`, `paused`…).
    pub status: String,
}

impl AuditEntry {
    /// Whether it was done, wholly or in part (or would have been).
    pub fn succeeded(&self) -> bool {
        matches!(self.status.as_str(), OK | PARTIAL | DRY_RUN)
    }

    /// Within the limits, or `None` for one Picacho couldn't have written
    /// (a command or status it doesn't know): read from `PENDING_FILE`,
    /// which anything running as this user can write.
    pub fn bounded(mut self) -> Option<Self> {
        if (self.command != UNKNOWN_COMMAND && operation(&self.command).is_none())
            || !status_known(&self.status)
        {
            return None;
        }
        self.at = self.at.max(0);
        self.profile = cut(&clean(self.profile.trim()), MAX_PROFILE_CHARS);
        if self.profile_id.len() > MAX_PROFILE_ID
            || !self
                .profile_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            self.profile_id.clear();
        }
        self.account = cut(&clean(self.account.trim()), MAX_ACCOUNT_CHARS);
        Some(self)
    }
}

/// `text` cut to `most` characters.
fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => text[..end].to_owned(),
        None => text.to_owned(),
    }
}

/// Whether `status` is one `status_of` gives.
fn status_known(status: &str) -> bool {
    matches!(status, OK | PARTIAL | DRY_RUN) || Failure::ALL.iter().any(|f| f.code() == status)
}

/// How `reply` ended, as the log says it.
pub fn status_of(reply: &Reply) -> String {
    match reply {
        Reply::Failed { error, .. } => error.code(),
        Reply::DryRun { .. } => DRY_RUN.to_owned(),
        Reply::Synced { accounts }
            if accounts
                .iter()
                .any(|a| matches!(a.outcome, SyncOutcome::Failed { .. })) =>
        {
            PARTIAL.to_owned()
        }
        // Some messages couldn't be changed (or put back), or some action
        // items couldn't be added as tasks.
        reply if reply.partial() => PARTIAL.to_owned(),
        _ => OK.to_owned(),
    }
}

/// The account `request` names, as asked and cut to what the log keeps
/// (`None`: every account).
pub fn named_account(request: &Request) -> Option<String> {
    match request {
        Request::Unread { account } | Request::Sync { account } => account.as_deref(),
        Request::Search(s) => s.account.as_deref(),
        Request::Compose(c) => c.from.as_deref(),
        Request::Folders(f) => f.account.as_deref(),
        Request::DigestShow(d) => d.account.as_deref(),
        Request::Ask(a) => a.account.as_deref(),
        Request::Find(f) => f.account.as_deref(),
        Request::ParcelsList(l) | Request::ReceiptsList(l) => l.account.as_deref(),
        Request::TripsList(t) => t.account.as_deref(),
        Request::DraftCreate(d) => d.from.as_deref(),
        Request::DraftList(l) => l.account.as_deref(),
        Request::CalendarFreebusy(f) => f.account.as_deref(),
        // Calendars, events and contacts aren't accounts, nor are what
        // events and searches say.
        Request::CalendarList(_)
        | Request::CalendarEvents(_)
        | Request::CalendarEventCreate(_)
        | Request::CalendarEventUpdate(_)
        | Request::ContactsSearch(_)
        | Request::ContactsGet(_) => None,
        // Nor are task lists, or what tasks say.
        Request::TasksList(_) | Request::TasksAdd(_) | Request::TasksComplete(_) => None,
        // A message's or draft's id (or link) says nothing of what it
        // says, but isn't an account either: the log keeps it out.
        Request::DraftUpdate(_) | Request::DraftDelete(_) | Request::Open(_) => None,
        // Nor messages' ids, nor where they went, nor an undo token.
        Request::MessageMark(_)
        | Request::MessageMove(_)
        | Request::MessageArchive(_)
        | Request::MessageTrash(_)
        | Request::MessageSnooze(_)
        | Request::MessageUndo(_) => None,
        Request::Lock {}
        | Request::Hello {}
        | Request::Status {}
        | Request::Accounts(_)
        | Request::Workspaces(_)
        | Request::MessageGet(_)
        | Request::ThreadGet(_)
        | Request::AttachmentList(_)
        | Request::AttachmentSave(_)
        | Request::SummaryGet(_)
        | Request::ActionItemsExtract(_) => None,
    }
    .map(str::trim)
    .filter(|key| !key.is_empty())
    .map(|key| cut(key, MAX_ACCOUNT_CHARS))
}

/// The entry for a request `client` made for `command`, naming `account`
/// (as the log says it), answered with `reply` now, in the profile whose
/// folder is `dir`.
pub fn entry(
    dir: &Path,
    client: Client,
    command: &str,
    account: String,
    reply: &Reply,
) -> AuditEntry {
    let (profile_id, profile) = profile_of(dir);
    AuditEntry {
        at: chrono::Utc::now().timestamp(),
        profile,
        profile_id,
        client,
        command: command.to_owned(),
        account,
        status: status_of(reply),
    }
}

/// What the log says of the account `named`: its address where it is one
/// of `store`'s accounts (whether or not programs see it: the log is the
/// person's), else what was asked for.
fn account_text(store: &Store, named: Option<&str>) -> String {
    let Some(key) = named else {
        return String::new();
    };
    // Looked up only when a request names one; what's beyond a limit was
    // refused, and is kept cut short.
    if key.len() <= MAX_ACCOUNT
        && let Ok(accounts) = store.accounts()
        && let Some(a) = find_account(&accounts, key)
    {
        return a.email.clone();
    }
    key.to_owned()
}

/// Records that `client` asked for `command` (naming the account `named`)
/// and was answered `reply`, in `store`'s log. A log that can't be written
/// doesn't keep the answer from the program: it is said in the log file.
pub fn record_answer(
    store: &Store,
    client: Client,
    command: &str,
    named: Option<&str>,
    reply: &Reply,
) {
    let account = account_text(store, named);
    record(store, entry(&store.path, client, command, account, reply));
}

/// Records `entry` in `store`'s log, with those noted meanwhile without
/// it (`PENDING_FILE`).
pub fn record(store: &Store, entry: AuditEntry) {
    let recorded = with_pending(&store.path, |mut entries| {
        entries.extend(entry.bounded());
        store.record_audit(&entries)
    });
    if let Err(e) = recorded {
        eprintln!("Picacho: couldn't record a program's request: {e:#}");
    }
}

/// The newest `most` entries of `store`'s log, newest first, with those
/// noted without it taken in first, each profile named as it's called now.
pub fn audit_log(store: &Store, most: usize) -> anyhow::Result<Vec<AuditEntry>> {
    with_pending(&store.path, |pending| store.record_audit(&pending))?;
    let mut entries = store.audit_entries(most)?;
    // Tests never read this computer's profiles.
    if !cfg!(test)
        && entries.iter().any(|e| !e.profile_id.is_empty())
        && let Some(registry) = crate::manage::profiles::Registry::load()
    {
        name_profiles(&mut entries, |id| registry.get(id).map(|p| p.name));
    }
    Ok(entries)
}

/// Names each entry's profile as `current` says it's called now (by its
/// id), where it still is one.
pub fn name_profiles(entries: &mut [AuditEntry], current: impl Fn(&str) -> Option<String>) {
    let mut known: std::collections::HashMap<String, Option<String>> = Default::default();
    for e in entries.iter_mut().filter(|e| !e.profile_id.is_empty()) {
        let name = known
            .entry(e.profile_id.clone())
            .or_insert_with(|| current(&e.profile_id).map(|n| cut(&clean(&n), MAX_PROFILE_CHARS)));
        if let Some(name) = name {
            e.profile.clone_from(name);
        }
    }
}

/// Forgets `store`'s log, and what was noted without it.
pub fn clear_audit_log(store: &Store) -> anyhow::Result<()> {
    with_pending(&store.path, |_| store.clear_audit())
}

/// Notes `entry` beside the database in `dir` without opening it: the
/// command line counting unread mail from the widgets' snapshot, and the
/// socket's refusals. Nothing is noted once `MAX_PENDING_BYTES` are
/// waiting.
pub fn record_pending(dir: &Path, entry: AuditEntry) -> std::io::Result<()> {
    use std::io::Write as _;
    let Some(entry) = entry.bounded() else {
        return Ok(());
    };
    let mut line = serde_json::to_vec(&entry)?;
    line.push(b'\n');
    let mut opts = crate::sys::fs::OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        // Only this user.
        opts.mode(0o600);
    }
    no_follow(&mut opts);
    let mut file = opts.open(dir.join(PENDING_FILE))?;
    if !file.metadata()?.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    // Not while it's being taken in (`with_pending`), nor beside another
    // process's line.
    file.lock()?;
    if file.metadata()?.len().saturating_add(line.len() as u64) > MAX_PENDING_BYTES {
        return Ok(());
    }
    file.write_all(&line)
}

/// What the log keeps of who asked for what (`Asker::of`), kept apart
/// from the request so it can be noted once the request is gone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asker {
    client: Client,
    command: &'static str,
    account: String,
}

impl Asker {
    pub fn of(asked: &Asked) -> Self {
        Self {
            client: asked.client,
            command: asked.request.operation().command,
            account: named_account(&asked.request).unwrap_or_default(),
        }
    }

    /// Notes that the socket's listener refused the request with `reply`
    /// before a `Host` answered it (too many at once, cancelled before it
    /// started, a failure while answering), beside the database in `dir`.
    /// Best effort.
    pub fn note(&self, dir: &Path, reply: &Reply) {
        let entry = entry(dir, self.client, self.command, self.account.clone(), reply);
        let _ = record_pending(dir, entry);
    }
}

/// `Asker::note` for `asked`.
pub fn note_refused(dir: &Path, asked: &Asked, reply: &Reply) {
    Asker::of(asked).note(dir, reply);
}

/// Notes that the socket's listener refused request `json` with `reply`
/// before a `Host` answered it: as `note_refused` where it can be read,
/// else as `note_unreadable`. `picacho`: the peer runs this same program
/// (`from_peer`).
pub fn note_refused_json(dir: &Path, json: &str, reply: &Reply, picacho: bool) {
    match parse(json) {
        Ok(asked) => note_refused(dir, &from_peer(asked, picacho), reply),
        Err(_) => note_unreadable(dir, Some(json), reply, picacho),
    }
}

/// Notes that the socket's listener refused a request it couldn't read
/// (`json`, where there was one) with `reply`, beside the database in
/// `dir`: its command and client where they can be told, never anything
/// else of it; `Client::Other` where the peer doesn't run this same
/// program (`picacho` false). Best effort.
pub fn note_unreadable(dir: &Path, json: Option<&str>, reply: &Reply, picacho: bool) {
    let value = json
        .filter(|j| j.len() as u64 <= MAX_UNREADABLE_JSON)
        .and_then(|j| serde_json::from_str::<serde_json::Value>(j).ok());
    let command = value
        .as_ref()
        .and_then(|v| v.pointer("/request/command")?.as_str())
        .and_then(operation)
        .map_or(UNKNOWN_COMMAND, |o| o.command);
    let client = match value.as_ref().and_then(|v| v.get("client")?.as_str()) {
        _ if !picacho => Client::Other,
        Some("mcp") => Client::Mcp,
        Some("other") => Client::Other,
        _ => Client::Cli,
    };
    let _ = record_pending(dir, entry(dir, client, command, String::new(), reply));
}

/// The longest unreadable request looked into for its command
/// (`note_unreadable`): a new message's, with room.
const MAX_UNREADABLE_JSON: u64 = 2 * 1024 * 1024;

/// Takes the entries noted beside the database in `dir`
/// (`record_pending`) and hands them to `take`; once it has kept them, the
/// file is emptied. The file is locked throughout, so a line noted
/// meanwhile waits for it, then starts the emptied file; should `take`
/// fail, they're there for the next time. With nothing noted, `take` gets
/// none. Lines that aren't entries Picacho could have written are left
/// out (bounded: at most `MAX_PENDING_BYTES`, lines of `MAX_PENDING_LINE`).
fn with_pending<T>(
    dir: &Path,
    take: impl FnOnce(Vec<AuditEntry>) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    use std::io::{BufRead as _, Read as _, Seek as _};
    let path = dir.join(PENDING_FILE);
    // Usually there's nothing noted: a look at the folder, nothing more.
    if !crate::sys::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.len() > 0) {
        return take(Vec::new());
    }
    let mut opts = crate::sys::fs::OpenOptions::new();
    opts.read(true).write(true);
    no_follow(&mut opts);
    let Ok(mut file) = opts.open(&path) else {
        return take(Vec::new());
    };
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return take(Vec::new());
    }
    file.lock()?;
    let mut entries = Vec::new();
    {
        let reader = std::io::BufReader::new((&file).take(MAX_PENDING_BYTES));
        for line in reader.split(b'\n').map_while(Result::ok) {
            if line.len() > MAX_PENDING_LINE {
                continue;
            }
            if let Some(entry) = serde_json::from_slice::<AuditEntry>(&line)
                .ok()
                .and_then(AuditEntry::bounded)
            {
                entries.push(entry);
            }
        }
    }
    entries.truncate(AUDIT_KEPT);
    let taken = take(entries)?;
    file.set_len(0)?;
    file.rewind()?;
    Ok(taken)
}

/// Opens what `opts` open never through a link put in the file's place,
/// where the system says so.
fn no_follow(opts: &mut crate::sys::fs::OpenOptions) {
    #[cfg(any(
        target_os = "linux",
        target_os = "freebsd",
        target_os = "android",
        target_os = "macos"
    ))]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "freebsd",
        target_os = "android",
        target_os = "macos"
    )))]
    let _ = opts;
}

/// The id and name of the profile whose folder is `dir`
/// (`profiles::Registry`), read once per folder and process; empty where
/// it is none of them.
pub fn profile_of(dir: &Path) -> (String, String) {
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};
    // Tests never read this computer's profiles.
    if cfg!(test) {
        return Default::default();
    }
    static PROFILES: OnceLock<Mutex<HashMap<PathBuf, (String, String)>>> = OnceLock::new();
    let profiles = PROFILES.get_or_init(Default::default);
    if let Some(found) = profiles.lock().unwrap_or_else(|e| e.into_inner()).get(dir) {
        return found.clone();
    }
    let found = crate::manage::profiles::Registry::load()
        .and_then(|r| r.of_path(dir))
        .map(|p| (p.id, cut(&clean(&p.name), MAX_PROFILE_CHARS)))
        .unwrap_or_default();
    let mut profiles = profiles.lock().unwrap_or_else(|e| e.into_inner());
    // A handful of folders at most in a process; bounded all the same.
    if profiles.len() < 16 {
        profiles.insert(dir.to_owned(), found.clone());
    }
    found
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
