//! Moving an account's mail to another account, server to server (Settings
//! → Backup & Sync → Move Mail): every message of the folders chosen, read
//! from the source over IMAP and added to the other account as imports are
//! (`archive::import_one`, `import_batch`), keeping its read, starred and
//! replied marks and when it arrived (INTERNALDATE).
//!
//! A move is kept in the store (`store_mail_moves.rs`) as it goes: each
//! folder's UIDVALIDITY and the highest UID handled, and what each message
//! was copied as (`key_of`: its Message-ID, or a digest of its Date, From
//! and Subject). A move that stopped (Stop, a lost connection, the app
//! closing) takes up where it was. A message already in the destination
//! folder, by its key, is left out, so running a move again copies
//! nothing twice.
//!
//! Gmail keeps one message under many labels, each a folder over IMAP: a
//! copy goes to each label's folder, and All Mail and Trash (`catch_all`)
//! go last, leaving out what another folder already copied, so archived
//! mail (in All Mail alone) lands in Archive once.
//!
//! Servers that limit requests (`[THROTTLED]`, HTTP 429) or drop the
//! connection are waited for and asked again (`Pace`).
//!
//! Asked to, a move copies the server filters last
//! (`mail_move_filters.rs`), into the folders the mail went to.
use super::archive::{Imported, MAX_IMPORT, ServerMarks, into_crlf};
use super::changed_uids::Followed;
use super::*;
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

/// Messages whose headers one FETCH asks for, and that are handled
/// between two saves of a move.
const HEADS: usize = 200;
/// Message sources one FETCH asks for at most, by count and bytes.
const BODIES: usize = 50;
const BODY_BYTES: usize = 8 * 1024 * 1024;
/// UIDs whose keys one FETCH of a destination folder asks for.
const LISTING: usize = 1_000;
/// Messages of a destination folder cached here read at most, for one
/// whose server can't be asked (`keys_in`).
const CACHED: usize = 500_000;
/// Messages a destination folder refuses, none added, before the folder
/// is given up on (until the move is resumed).
const REFUSALS: usize = 5;
const KEY_FIELDS: &str = "BODY.PEEK[HEADER.FIELDS (MESSAGE-ID DATE FROM SUBJECT)]";

/// A source folder, as offered and as a move keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFolder {
    /// Its name on the source server.
    pub remote: String,
    /// Its names from the top, for the folder made on the destination.
    pub path: Vec<String>,
    /// A standard mailbox, which goes to the destination's own.
    pub standard: Option<Folder>,
    /// Gmail's All Mail and Trash: what another folder of the move copied
    /// is left out.
    #[serde(default)]
    pub catch_all: bool,
    /// A label (Proton's, Tuta's) rather than where its messages are:
    /// moved before the folders, and moving takes nothing out of it (the
    /// folder its message is in does).
    #[serde(default)]
    pub tag: bool,
}
impl SourceFolder {
    pub fn label(&self) -> String {
        match self.standard {
            Some(folder) => folder.label().to_owned(),
            None => self.path.join("/"),
        }
    }
}

/// How one folder of a move went.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderMove {
    pub folder: SourceFolder,
    /// The source folder's UIDVALIDITY when it was last read, and the
    /// highest UID handled since: a move that stopped takes up there.
    #[serde(default)]
    pub validity: u32,
    #[serde(default)]
    pub after: u32,
    /// Messages copied, already there, and left out (too large, refused).
    #[serde(default)]
    pub copied: usize,
    #[serde(default)]
    pub already: usize,
    #[serde(default)]
    pub skipped: usize,
    #[serde(default)]
    pub finished: bool,
    /// Why it stopped short, the last time it ran.
    #[serde(default)]
    pub error: Option<String>,
}

/// A move of mail out of one account into another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailMove {
    /// Account ids.
    pub from: String,
    pub to: String,
    /// Each message copied (or found already there) is removed from the
    /// source: deleted, or on Gmail its label taken off (All Mail's go to
    /// Trash).
    pub remove: bool,
    /// In the order they're moved: the catch-alls last.
    pub folders: Vec<FolderMove>,
    /// When it was started (seconds).
    pub started: i64,
    /// The old account's server filters, added to the new one's once the
    /// folders are moved; `None` where they weren't asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<FiltersMove>,
}
impl MailMove {
    pub fn finished(&self) -> bool {
        self.folders.iter().all(|f| f.finished) && self.filters.as_ref().is_none_or(|f| f.done)
    }
    pub fn copied(&self) -> usize {
        self.folders.iter().map(|f| f.copied).sum()
    }
    pub fn already(&self) -> usize {
        self.folders.iter().map(|f| f.already).sum()
    }
    pub fn skipped(&self) -> usize {
        self.folders.iter().map(|f| f.skipped).sum()
    }
    pub fn first_error(&self) -> Option<String> {
        self.folders
            .iter()
            .find_map(|f| {
                f.error
                    .as_ref()
                    .map(|e| format!("{}: {e}", f.folder.label()))
            })
            .or_else(|| {
                let e = self.filters.as_ref()?.error.as_ref()?;
                Some(t!("manage-mail-move-filters-failed", error = e.as_str()))
            })
    }
}

/// How far a running move has got, for the window to show.
#[derive(Debug, Default)]
pub struct MoveProgress {
    /// The folder being moved (its index in `MailMove::folders`).
    pub folder: AtomicUsize,
    /// Of its messages, how many were handled, and how many there are.
    pub handled: AtomicUsize,
    pub total: AtomicUsize,
    /// The folders are done and the filters are being copied.
    pub filters: AtomicBool,
}

/// How long to wait before asking a server again after it limited
/// requests or dropped the connection: `first`, doubling up to `longest`,
/// for at most `tries` tries in all.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub first: Duration,
    pub longest: Duration,
    pub tries: u32,
}
impl Pace {
    /// About two hours of waiting at most before a folder is given up on
    /// (until the move is resumed).
    pub const SERVERS: Self = Self {
        first: Duration::from_secs(30),
        longest: Duration::from_secs(15 * 60),
        tries: 12,
    };
}

/// A move stopped by its Stop.
#[derive(Debug)]
struct Stopped;
impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("manage-mail-move-stopped"))
    }
}
impl std::error::Error for Stopped {}

/// Refuses to take mail out of an account for copies in `to` where that
/// leaves parts of a message out: nothing here compares them.
fn may_remove(remove: bool, to: &Account) -> Result<()> {
    ensure!(
        !remove || !(to.graph() || to.tuta()),
        t!(
            "manage-mail-move-originals-stay",
            service = to.service_label()
        )
    );
    Ok(())
}

fn stopped(error: &anyhow::Error) -> bool {
    error.chain().any(|c| c.is::<Stopped>())
}

/// Waits `pause`, or until `cancel`: false when cancelled.
fn rest(cancel: &AtomicBool, pause: Duration) -> bool {
    let until = web_time::Instant::now() + pause;
    while web_time::Instant::now() < until {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        crate::sys::thread::sleep(
            until
                .saturating_duration_since(web_time::Instant::now())
                .min(Duration::from_millis(200)),
        );
    }
    !cancel.load(Ordering::Relaxed)
}

/// Runs `op`, again after a wait while the server limits requests or
/// can't be reached (see `Pace`).
fn paced<T>(cancel: &AtomicBool, pace: Pace, mut op: impl FnMut() -> Result<T>) -> Result<T> {
    let mut pause = pace.first;
    let mut tries = 1;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped.into());
        }
        match op() {
            Ok(v) => return Ok(v),
            Err(e)
                if tries < pace.tries
                    && (crate::sync::transport::throttled(&e) || crate::sync::retry::later(&e)) =>
            {
                if !rest(cancel, pause) {
                    return Err(Stopped.into());
                }
                pause = (pause * 2).min(pace.longest);
                tries += 1;
            }
            Err(e) => return Err(e),
        }
    }
}

/// What a message is told apart by: `m:` and its Message-ID, else `h:`
/// and a digest of its Date, From and Subject as written; `None` where it
/// has none of them (it is always copied).
pub(super) fn key_of(header: &[u8]) -> Option<String> {
    use mailparse::MailHeaderMap as _;
    use sha2::{Digest as _, Sha256};
    let (headers, _) = mailparse::parse_headers(header).ok()?;
    if let Some(key) = headers
        .get_first_value("Message-ID")
        .and_then(|v| message_id_key(&v))
    {
        return Some(key);
    }
    let fields: Vec<String> = ["Date", "From", "Subject"]
        .iter()
        .map(|name| {
            headers
                .get_first_value(name)
                .unwrap_or_default()
                .trim()
                .to_owned()
        })
        .collect();
    if fields.iter().all(String::is_empty) {
        return None;
    }
    let digest = Sha256::digest(fields.join("\n").as_bytes());
    Some(format!(
        "h:{}",
        digest
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    ))
}

/// `key_of`'s key for a Message-ID, with or without its angle brackets.
pub(super) fn message_id_key(value: &str) -> Option<String> {
    let value = value.trim();
    let inner = match (value.find('<'), value.rfind('>')) {
        (Some(start), Some(end)) if end > start + 1 => &value[start + 1..end],
        _ => value,
    };
    let inner = inner.trim();
    (!inner.is_empty()
        && inner.len() + 2 <= super::store::MAIL_MOVE_KEY_BYTES
        && !inner.chars().any(char::is_control))
    .then(|| format!("m:{inner}"))
}

/// The folders of a source server a move offers, standard ones first:
/// Drafts aren't moved (Picacho keeps them apart), nor Gmail's own views
/// (Starred, Important).
fn source_folders(names: &[Name], provider: Provider) -> Vec<SourceFolder> {
    let gmail = provider == Provider::Gmail;
    let mut out: Vec<SourceFolder> = Vec::new();
    for folder in [
        Folder::Inbox,
        Folder::Sent,
        Folder::Archive,
        Folder::Junk,
        Folder::Trash,
    ] {
        let Ok(remote) = resolve_in(names, provider, folder) else {
            continue;
        };
        if out.iter().any(|f| f.remote == remote) {
            continue;
        }
        out.push(SourceFolder {
            remote,
            path: vec![folder.label().to_owned()],
            standard: Some(folder),
            catch_all: gmail && matches!(folder, Folder::Archive | Folder::Trash),
            tag: false,
        });
    }
    for custom in custom_folders(names) {
        if out.iter().any(|f| f.remote == custom.name) {
            continue;
        }
        let delimiter = names
            .iter()
            .find(|n| n.name == custom.name)
            .and_then(|n| n.delimiter().map(str::to_owned));
        let mut parts: Vec<&str> = match &delimiter {
            Some(d) => custom.name.split(d.as_str()).collect(),
            None => vec![custom.name.as_str()],
        };
        if parts.len() > 1 && parts[0].eq_ignore_ascii_case("INBOX") {
            parts.remove(0);
        }
        let path: Vec<String> = parts
            .iter()
            .map(|p| decode_name(p))
            .filter(|p| !p.trim().is_empty())
            .collect();
        if path.is_empty() {
            continue;
        }
        out.push(SourceFolder {
            remote: custom.name,
            path,
            standard: None,
            catch_all: false,
            tag: false,
        });
    }
    out
}

/// A folder's name as one the destination takes: no separators, no
/// control characters, not too long.
fn folder_leaf(name: &str) -> String {
    let leaf: String = name
        .trim()
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .take(120)
        .collect();
    if leaf.trim().is_empty() {
        "-".to_owned()
    } else {
        leaf
    }
}

/// Moves running in this process, by source account.
static RUNNING: std::sync::LazyLock<Mutex<HashSet<String>>> =
    std::sync::LazyLock::new(Default::default);

struct Running(String);
impl Running {
    fn start(id: &str) -> Result<Self> {
        ensure!(
            RUNNING.lock().unwrap().insert(id.to_owned()),
            t!("manage-mail-move-already-running")
        );
        Ok(Self(id.to_owned()))
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.lock().unwrap().remove(&self.0);
    }
}

/// What a move runs with.
struct Run<'a> {
    from: &'a Account,
    to: &'a Account,
    /// The destination takes many messages in one command.
    batching: bool,
    progress: &'a MoveProgress,
    cancel: &'a AtomicBool,
    pace: Pace,
}

/// A source message as listed: its id there (a UID, over IMAP), what tells
/// it apart (`key_of`), its marks, when it arrived and its size.
pub(super) struct Listed {
    pub(super) id: String,
    pub(super) key: Option<String>,
    pub(super) marks: ServerMarks,
    pub(super) at: Option<i64>,
    /// `None` where the server doesn't say (Tuta).
    pub(super) size: Option<u64>,
    pub(super) draft: bool,
    /// Kept in another mailbox too (JMAP): moving takes it out of this
    /// one only.
    pub(super) shared: bool,
    /// Where its source is, where its id doesn't say (zero-access Pinal
    /// Mail's blob).
    pub(super) blob: Option<String>,
}

/// Reads the sources of listed messages: by id.
type Fetch<'a> = dyn FnMut(&[&Listed]) -> Result<HashMap<String, Vec<u8>>> + 'a;

/// Where a folder's messages go on the destination.
struct Target {
    mailbox: Mailbox,
    /// The keys of what it has already.
    have: HashSet<String>,
    /// Messages it refused this time.
    refused: usize,
}

impl Backend {
    fn account_by_id(&self, id: &str) -> Result<Account> {
        self.store
            .accounts()?
            .into_iter()
            .find(|a| a.id == id)
            .with_context(|| t!("manage-mail-move-account-gone"))
    }

    /// Whether mail can be moved out of `a`: IMAP, and the APIs of Gmail,
    /// Microsoft 365, Exchange, JMAP, Proton, Tuta and zero-access Pinal
    /// Mail. Not POP3: nothing is kept on the server.
    pub fn can_move_out(a: &Account) -> bool {
        a.zero_access()
            || a.imap()
            || a.gmail_api()
            || a.graph()
            || a.ews()
            || a.provider == Provider::Jmap
            || a.provider == Provider::Proton
            || a.tuta()
    }

    /// The folders a move out of `from` can take, as its server lists them.
    pub fn mail_move_folders(&self, from: &Account) -> Result<Vec<SourceFolder>> {
        ensure!(
            Self::can_move_out(from),
            t!("manage-mail-move-source-unsupported")
        );
        if !from.imap() {
            return self.api_folders(from);
        }
        let lock = self.account_lock(&from.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(from, |c| {
            let names = c.names(true)?.to_vec();
            Ok(source_folders(&names, from.provider))
        })
    }

    /// Every move kept, finished or not.
    pub fn mail_moves(&self) -> Vec<MailMove> {
        self.store
            .mail_moves()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, data)| serde_json::from_str(&data).ok())
            .collect()
    }

    fn save_mail_move(&self, job: &MailMove) -> Result<()> {
        self.store
            .save_mail_move(&job.from, &serde_json::to_string(job)?)
    }

    /// Forgets the move out of account `from` (finished or not) and what
    /// it copied.
    pub fn forget_mail_move(&self, from: &str) -> Result<()> {
        ensure!(
            !RUNNING.lock().unwrap().contains(from),
            t!("manage-mail-move-already-running")
        );
        self.store.forget_mail_move(from)
    }

    /// Sets up a move of `folders` of `from` into `to`, to be run with
    /// `run_mail_move`. A finished move out of `from` is replaced; one
    /// still under way must be resumed or forgotten first.
    pub fn start_mail_move(
        &self,
        from: &Account,
        to: &Account,
        folders: Vec<SourceFolder>,
        remove: bool,
        filters: bool,
    ) -> Result<MailMove> {
        ensure!(
            from.id != to.id,
            t!("manage-archive-these-messages-are-already-in-this")
        );
        ensure!(
            Self::can_move_out(from),
            t!("manage-mail-move-source-unsupported")
        );
        ensure!(
            Self::can_manage_folders(to),
            t!("manage-mail-move-destination-keeps-nothing")
        );
        may_remove(remove, to)?;
        ensure!(!folders.is_empty(), t!("manage-mail-move-no-folders"));
        ensure!(
            !filters || Self::can_move_filters(from, to),
            t!("manage-mail-move-filters-unsupported")
        );
        if let Some(kept) = self.store.mail_move(&from.id)? {
            let unfinished = serde_json::from_str::<MailMove>(&kept)
                .map(|m| !m.finished())
                .unwrap_or(false);
            ensure!(!unfinished, t!("manage-mail-move-under-way"));
            self.forget_mail_move(&from.id)?;
        }
        // Labels first (moving takes nothing out of them), the catch-alls
        // last, All Mail before Trash: a message moved out goes to Trash.
        let mut first = folders;
        first.sort_by_key(|f| match (f.tag, f.catch_all) {
            (true, _) => 0,
            (false, false) => 1,
            (false, true) if f.standard != Some(Folder::Trash) => 2,
            _ => 3,
        });
        let job = MailMove {
            from: from.id.clone(),
            to: to.id.clone(),
            remove,
            folders: first
                .into_iter()
                .map(|folder| FolderMove {
                    folder,
                    validity: 0,
                    after: 0,
                    copied: 0,
                    already: 0,
                    skipped: 0,
                    finished: false,
                    error: None,
                })
                .collect(),
            started: chrono::Utc::now().timestamp(),
            filters: filters.then(FiltersMove::default),
        };
        self.save_mail_move(&job)?;
        Ok(job)
    }

    /// Runs (or takes up) the move out of account `from` until it is
    /// done, stopped by `cancel`, or each folder left has failed (why is
    /// kept with it). Returns the move as it stands; `Err` only where it
    /// couldn't run at all.
    pub fn run_mail_move(
        &self,
        from: &str,
        progress: &MoveProgress,
        cancel: &AtomicBool,
        pace: Pace,
    ) -> Result<MailMove> {
        let _running = Running::start(from)?;
        let kept = self
            .store
            .mail_move(from)?
            .with_context(|| t!("manage-mail-move-nothing-kept"))?;
        let mut job: MailMove = serde_json::from_str(&kept)?;
        let source = self.account_by_id(&job.from)?;
        let target = self.account_by_id(&job.to)?;
        ensure!(
            Self::can_move_out(&source),
            t!("manage-mail-move-source-unsupported")
        );
        may_remove(job.remove, &target)?;
        let mut folders = self.destination_folders(&target)?;
        let run = Run {
            from: &source,
            to: &target,
            batching: self.multiappend(&target),
            progress,
            cancel,
            pace,
        };
        let mut stopped_early = false;
        for i in 0..job.folders.len() {
            if job.folders[i].finished {
                continue;
            }
            if cancel.load(Ordering::Relaxed) {
                stopped_early = true;
                break;
            }
            progress.folder.store(i, Ordering::Relaxed);
            progress.handled.store(0, Ordering::Relaxed);
            progress.total.store(0, Ordering::Relaxed);
            let result = self.move_folder(&run, &mut job, i, &mut folders);
            match result {
                Ok(()) => {
                    job.folders[i].finished = true;
                    job.folders[i].error = None;
                }
                Err(e) if stopped(&e) => {
                    self.save_mail_move(&job)?;
                    stopped_early = true;
                    break;
                }
                Err(e) => job.folders[i].error = Some(format!("{e:#}")),
            }
            self.save_mail_move(&job)?;
        }
        // After the folders, which the rules may file into.
        if !stopped_early
            && !cancel.load(Ordering::Relaxed)
            && let Some(pending) = job.filters.as_mut().filter(|f| !f.done)
        {
            progress.filters.store(true, Ordering::Relaxed);
            *pending = match self.move_filters(&source, &target, &mut folders) {
                Ok(moved) => moved,
                Err(e) => FiltersMove {
                    error: Some(format!("{e:#}")),
                    ..FiltersMove::default()
                },
            };
            progress.filters.store(false, Ordering::Relaxed);
            self.save_mail_move(&job)?;
        }
        Ok(job)
    }

    /// The destination's folders as its server lists them now, or (where
    /// it can't be asked) as last listed here.
    fn destination_folders(&self, to: &Account) -> Result<Vec<RemoteFolder>> {
        let lock = self.account_lock(&to.id);
        let _operation = lock.lock().unwrap();
        if to.imap() {
            return self.with_imap(to, |c| Ok(custom_folders(c.names(true)?)));
        }
        Ok(self
            .api_destination_folders(to)?
            .unwrap_or_else(|| self.store.folders(&to.id)))
    }

    /// Whether the destination takes many messages in one command.
    fn multiappend(&self, to: &Account) -> bool {
        if !to.imap() {
            return false;
        }
        let lock = self.account_lock(&to.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(to, |c| Ok(c.extensions()?.multiappend))
            .unwrap_or(false)
    }

    /// Where `folder`'s messages go on `to`, made where missing: its own
    /// standard mailbox, else the same names from the top. A standard
    /// mailbox an IMAP server hasn't (and won't make) becomes a folder of
    /// its name.
    fn move_target(
        &self,
        to: &Account,
        folder: &SourceFolder,
        folders: &mut Vec<RemoteFolder>,
    ) -> Result<Mailbox> {
        if let Some(standard) = folder.standard {
            if !to.imap() {
                return Ok(Mailbox::Standard(standard));
            }
            let lock = self.account_lock(&to.id);
            let _operation = lock.lock().unwrap();
            let found = self.with_imap(to, |c| c.standard_folder(to.provider, standard));
            if found.is_ok() {
                return Ok(Mailbox::Standard(standard));
            }
        }
        let mut parent: Option<String> = None;
        for (depth, name) in folder.path.iter().enumerate() {
            let leaf = folder_leaf(name);
            let find = |folders: &[RemoteFolder], parent: &Option<String>| {
                folders
                    .iter()
                    .find(|f| {
                        f.depth == depth
                            && f.label == leaf
                            && parent
                                .as_ref()
                                .is_none_or(|p| f.name.len() > p.len() && f.name.starts_with(p))
                    })
                    .map(|f| f.name.clone())
            };
            let name = match find(folders, &parent) {
                Some(name) => name,
                None => {
                    let change = self.create_remote_folder(to, parent.as_deref(), &leaf)?;
                    *folders = change.folders;
                    find(folders, &parent).context(t!("manage-importers-no-folder"))?
                }
            };
            parent = Some(name);
        }
        Ok(parent.map_or(Mailbox::Standard(Folder::Inbox), Mailbox::Remote))
    }

    /// The keys of the messages `to` keeps in `mailbox`: asked of its
    /// server (IMAP, JMAP, Gmail's API, Microsoft's, Proton), else of what
    /// is cached here (Tuta, zero-access Pinal Mail).
    fn keys_in(&self, to: &Account, mailbox: &Mailbox) -> Result<HashSet<String>> {
        let lock = self.account_lock(&to.id);
        let _operation = lock.lock().unwrap();
        if to.imap() {
            return self.with_imap(to, |c| {
                let remote = remote_name(c.names(false)?, to, mailbox)?;
                let selected = c.select(&remote)?;
                let mut keys = HashSet::new();
                if selected.exists == 0 {
                    return Ok(keys);
                }
                let mut uids: Vec<u32> = c.uid_search("ALL")?.into_iter().collect();
                uids.sort_unstable();
                for chunk in uids.chunks(LISTING) {
                    let rows = c.fetch_rows(&uid_ranges(chunk), &format!("(UID {KEY_FIELDS})"))?;
                    keys.extend(rows.iter().filter_map(|r| key_of(r.header.as_deref()?)));
                }
                Ok(keys)
            });
        }
        if to.provider == Provider::Jmap && !to.zero_access() {
            return self.with_jmap(to, |s| {
                let places = self.jmap_places(to, s, false)?;
                let id = super::jmap::mailbox_id(&places, mailbox)?;
                Ok(s.message_ids_in(&id)?
                    .iter()
                    .filter_map(|m| message_id_key(m))
                    .collect())
            });
        }
        if let Some(keys) = self.api_keys_in(to, mailbox)? {
            return Ok(keys);
        }
        Ok(self
            .store
            .newest(&to.id, mailbox.clone(), CACHED)?
            .iter()
            .filter_map(|m| message_id_key(&m.message_id))
            .collect())
    }

    /// The readable source of a message read from `a`: Pinal Mail's own
    /// encryption opened, as `portable` does.
    fn source_to_copy(&self, a: &Account, raw: Vec<u8>) -> Result<Vec<u8>> {
        if a.service != Service::Pinal {
            return Ok(raw);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        Ok(self.plaintext(a, raw)?.1)
    }

    /// Moves folder `i` of the move, from where it stopped.
    fn move_folder(
        &self,
        run: &Run<'_>,
        job: &mut MailMove,
        i: usize,
        folders: &mut Vec<RemoteFolder>,
    ) -> Result<()> {
        let (from, to) = (run.from, run.to);
        let folder = job.folders[i].folder.clone();
        let remote = folder.remote.clone();
        let mailbox = paced(run.cancel, run.pace, || {
            self.move_target(to, &folder, folders)
        })?;
        let mut target = Target {
            have: paced(run.cancel, run.pace, || self.keys_in(to, &mailbox))?,
            mailbox,
            refused: 0,
        };
        target
            .have
            .extend(self.store.mail_move_keys(&from.id, Some(&remote))?);
        let elsewhere = if folder.catch_all {
            self.store.mail_move_keys(&from.id, None)?
        } else {
            HashSet::new()
        };
        if from.imap() {
            self.move_imap_folder(run, job, i, &mut target, &elsewhere)
        } else {
            self.move_api_folder(run, job, i, &mut target, &elsewhere)
        }
    }

    /// An IMAP folder: by UID, from the highest handled.
    fn move_imap_folder(
        &self,
        run: &Run<'_>,
        job: &mut MailMove,
        i: usize,
        target: &mut Target,
        elsewhere: &HashSet<String>,
    ) -> Result<()> {
        let from = run.from;
        let remote = job.folders[i].folder.remote.clone();
        let after = job.folders[i].after;
        let (validity, total, mut uids, followed) = paced(run.cancel, run.pace, || {
            let lock = self.account_lock(&from.id);
            let _operation = lock.lock().unwrap();
            self.with_imap(from, |c| {
                let selected = c.select(&remote)?;
                if selected.exists == 0 {
                    return Ok((selected.validity, 0, Vec::new(), Followed::default()));
                }
                let followed = Followed::new(c, &selected)?;
                let after = if selected.uids_change { 0 } else { after };
                let all = c.uid_search("ALL")?.len();
                let uids: Vec<u32> = c
                    .uid_search(&format!("UID {}:*", after.saturating_add(1)))?
                    .into_iter()
                    .collect();
                Ok((selected.validity, all, uids, followed))
            })
        })?;
        let state = &mut job.folders[i];
        if state.validity != validity {
            // The server numbered this folder afresh: read it all again
            // (what's there already is left out by its key).
            state.validity = validity;
            state.after = 0;
        }
        let after = state.after;
        uids.retain(|&uid| uid > after);
        uids.sort_unstable();
        run.progress.total.store(total, Ordering::Relaxed);
        run.progress
            .handled
            .store(total.saturating_sub(uids.len()), Ordering::Relaxed);
        // Other work on the account may select other folders in between,
        // which gives some folders' messages other UIDs.
        let followed = std::cell::RefCell::new(followed);
        let fetch = |uids: &[u32], items: &str| {
            paced(run.cancel, run.pace, || {
                let lock = self.account_lock(&from.id);
                let _operation = lock.lock().unwrap();
                self.with_imap(from, |c| {
                    let selected = c.selected(&remote)?;
                    let now = followed.borrow_mut().now(c, &selected, uids)?;
                    if now.is_empty() {
                        return Ok(Vec::new());
                    }
                    let there: Vec<u32> = now.iter().map(|(_, uid)| *uid).collect();
                    let listed: HashMap<u32, u32> =
                        now.into_iter().map(|(listed, uid)| (uid, listed)).collect();
                    let mut rows = c.fetch_rows(&uid_ranges(&there), items)?;
                    rows.retain_mut(|r| {
                        let uid = listed.get(&r.uid);
                        r.uid = uid.copied().unwrap_or_default();
                        uid.is_some()
                    });
                    Ok(rows)
                })
            })
        };
        for chunk in uids.chunks(HEADS) {
            if run.cancel.load(Ordering::Relaxed) {
                return Err(Stopped.into());
            }
            let rows = fetch(
                chunk,
                &format!("(UID FLAGS INTERNALDATE RFC822.SIZE {KEY_FIELDS})"),
            )?;
            let mut rows: HashMap<u32, crate::sync::transport::Row> =
                rows.into_iter().map(|r| (r.uid, r)).collect();
            // In UID order; those removed from the server meanwhile are gone.
            let listed: Vec<Listed> = chunk
                .iter()
                .filter_map(|uid| rows.remove(uid))
                .map(|row| Listed {
                    id: row.uid.to_string(),
                    key: row.header.as_deref().and_then(key_of),
                    marks: ServerMarks {
                        read: row.seen(),
                        answered: row.answered(),
                        flagged: row.flagged(),
                    },
                    at: row.internal_date,
                    size: row.size.map(u64::from),
                    draft: row
                        .flags
                        .iter()
                        .flatten()
                        .any(|f| f.eq_ignore_ascii_case("\\Draft")),
                    shared: false,
                    blob: None,
                })
                .collect();
            let handled =
                self.move_listed(run, job, i, &listed, target, elsewhere, &mut |wanted| {
                    let uids: Vec<u32> = wanted.iter().filter_map(|l| l.id.parse().ok()).collect();
                    Ok(fetch(&uids, "(UID BODY.PEEK[])")?
                        .into_iter()
                        .filter_map(|r| Some((r.uid.to_string(), r.header?)))
                        .collect())
                })?;
            if job.remove && !handled.is_empty() {
                let folder = job.folders[i].folder.clone();
                let uids: Vec<u32> = handled.iter().filter_map(|id| id.parse().ok()).collect();
                paced(run.cancel, run.pace, || {
                    self.remove_moved(from, &folder, &mut followed.borrow_mut(), &uids)
                })?;
            }
            let state = &mut job.folders[i];
            state.after = chunk.last().copied().unwrap_or(state.after);
            self.save_mail_move(job)?;
            run.progress
                .handled
                .fetch_add(chunk.len(), Ordering::Relaxed);
        }
        Ok(())
    }

    /// A folder of an account reached through its API: every message
    /// listed, those handled before left out.
    fn move_api_folder(
        &self,
        run: &Run<'_>,
        job: &mut MailMove,
        i: usize,
        target: &mut Target,
        elsewhere: &HashSet<String>,
    ) -> Result<()> {
        let from = run.from;
        let folder = job.folders[i].folder.clone();
        let done = self.store.mail_move_done(&from.id, &folder.remote)?;
        let (mut ids, mut prelisted) = paced(run.cancel, run.pace, || self.api_ids(from, &folder))?;
        let total = ids.len();
        ids.retain(|id| !done.contains(id));
        run.progress.total.store(total, Ordering::Relaxed);
        run.progress
            .handled
            .store(total - ids.len(), Ordering::Relaxed);
        for chunk in ids.chunks(HEADS) {
            if run.cancel.load(Ordering::Relaxed) {
                return Err(Stopped.into());
            }
            let listed: Vec<Listed> = if chunk.iter().all(|id| prelisted.contains_key(id)) {
                chunk.iter().filter_map(|id| prelisted.remove(id)).collect()
            } else {
                paced(run.cancel, run.pace, || {
                    self.api_listed(from, &folder, chunk)
                })?
            };
            let handled =
                self.move_listed(run, job, i, &listed, target, elsewhere, &mut |wanted| {
                    paced(run.cancel, run.pace, || self.api_sources(from, wanted))
                })?;
            if job.remove && !handled.is_empty() {
                let gone: Vec<&Listed> =
                    listed.iter().filter(|l| handled.contains(&l.id)).collect();
                paced(run.cancel, run.pace, || {
                    self.api_remove(from, &folder, &gone)
                })?;
            }
            self.store
                .note_mail_move_done(&from.id, &folder.remote, chunk)?;
            self.save_mail_move(job)?;
            run.progress
                .handled
                .fetch_add(chunk.len(), Ordering::Relaxed);
        }
        Ok(())
    }

    /// Moves the messages `listed` of folder `i`, their sources read with
    /// `fetch` (by id). Returns the ids of those copied or there already.
    #[allow(clippy::too_many_arguments)]
    fn move_listed(
        &self,
        run: &Run<'_>,
        job: &mut MailMove,
        i: usize,
        listed: &[Listed],
        target: &mut Target,
        elsewhere: &HashSet<String>,
        fetch: &mut Fetch<'_>,
    ) -> Result<Vec<String>> {
        let from = run.from;
        let remote = job.folders[i].folder.remote.clone();
        // Copied or there already: removed from the source when moving.
        let mut handled: Vec<String> = Vec::new();
        // Accounted for in this folder (there already counts: a catch-all
        // leaves it out too).
        let mut keys: Vec<String> = Vec::new();
        let there = |key: &Option<String>, target: &Target| {
            key.as_ref()
                .is_some_and(|k| target.have.contains(k) || elsewhere.contains(k))
        };
        let mut wanted: Vec<&Listed> = Vec::new();
        for l in listed {
            let state = &mut job.folders[i];
            if l.draft || l.size.unwrap_or(0) as usize > MAX_IMPORT {
                state.skipped += 1;
                continue;
            }
            if there(&l.key, target) {
                state.already += 1;
                handled.push(l.id.clone());
                keys.extend(l.key.clone());
                continue;
            }
            wanted.push(l);
        }
        // Sources in groups of `BODIES` messages or `BODY_BYTES`.
        let mut groups: Vec<Vec<&Listed>> = Vec::new();
        let mut bytes = 0usize;
        for l in wanted {
            let size = l.size.unwrap_or(0) as usize;
            match groups.last_mut() {
                Some(g) if g.len() < BODIES && bytes + size <= BODY_BYTES => {
                    g.push(l);
                    bytes += size;
                }
                _ => {
                    groups.push(vec![l]);
                    bytes = size;
                }
            }
        }
        for group in groups {
            let mut sources = fetch(&group)?;
            let mut taken: Vec<(String, Option<String>)> = Vec::new();
            let mut items: Vec<Imported> = Vec::new();
            for l in group {
                let Some(raw) = sources.remove(&l.id) else {
                    continue;
                };
                let raw = match self.source_to_copy(from, raw) {
                    Ok(raw) if raw.len() <= MAX_IMPORT => into_crlf(raw),
                    _ => {
                        job.folders[i].skipped += 1;
                        continue;
                    }
                };
                // Listed without what tells it apart (Tuta lists no
                // headers): told by its source now.
                let key = l.key.clone().or_else(|| key_of(&raw));
                if l.key.is_none() && there(&key, target) {
                    job.folders[i].already += 1;
                    handled.push(l.id.clone());
                    keys.extend(key);
                    continue;
                }
                taken.push((l.id.clone(), key));
                items.push(Imported::of_server(raw, l.marks, l.at));
            }
            let item_keys: Vec<Option<String>> = taken.iter().map(|(_, k)| k.clone()).collect();
            let (added, refusal) = self.add_messages(run, target, &items, &item_keys)?;
            let state = &mut job.folders[i];
            for ((id, key), ok) in taken.into_iter().zip(added) {
                if !ok {
                    state.skipped += 1;
                    target.refused += 1;
                    continue;
                }
                state.copied += 1;
                handled.push(id);
                if let Some(k) = key {
                    target.have.insert(k.clone());
                    keys.push(k);
                }
            }
            // The destination refuses this folder (or it is gone), not a
            // message here and there: said once rather than for each.
            if state.copied == 0
                && target.refused >= REFUSALS
                && let Some(e) = refusal
            {
                self.store.note_mail_move_keys(&from.id, &remote, &keys)?;
                return Err(e);
            }
        }
        self.store.note_mail_move_keys(&from.id, &remote, &keys)?;
        Ok(handled)
    }

    /// Adds `items` (told apart by `keys`) to the target folder: in one
    /// command where the server takes many (all or none), else one at a
    /// time. Says which were added, and the first refusal.
    fn add_messages(
        &self,
        run: &Run<'_>,
        target: &mut Target,
        items: &[Imported],
        keys: &[Option<String>],
    ) -> Result<(Vec<bool>, Option<anyhow::Error>)> {
        if items.is_empty() {
            return Ok((Vec::new(), None));
        }
        let mut added = vec![false; items.len()];
        if run.batching && items.len() > 1 {
            let mailbox = target.mailbox.clone();
            match self.paced_add(run, target, keys, || {
                self.import_batch(run.to, &mailbox, items)
            }) {
                Ok(()) => return Ok((vec![true; items.len()], None)),
                Err(e) if stopped(&e) => return Err(e),
                // Part of it went in before the rest failed (a server
                // saving fewer per command, RFC 9738): not added twice.
                Err(e)
                    if e.downcast_ref::<super::connection::PartlyAppended>()
                        .is_some() =>
                {
                    let count = e
                        .downcast_ref::<super::connection::PartlyAppended>()
                        .map_or(0, |p| p.added);
                    for slot in added.iter_mut().take(count) {
                        *slot = true;
                    }
                    if crate::sync::retry::later(&e) {
                        self.refresh_have(run, target);
                        for (n, key) in keys.iter().enumerate().skip(count) {
                            added[n] = key.as_ref().is_some_and(|k| target.have.contains(k));
                        }
                    }
                }
                // The batch may have been kept before the connection
                // dropped: what the folder now has isn't added again.
                Err(e) if crate::sync::retry::later(&e) => {
                    self.refresh_have(run, target);
                    for (n, key) in keys.iter().enumerate() {
                        added[n] = key.as_ref().is_some_and(|k| target.have.contains(k));
                    }
                }
                Err(_) => {}
            }
        }
        let mut refusal = None;
        for (n, item) in items.iter().enumerate() {
            if added[n] {
                continue;
            }
            let mailbox = target.mailbox.clone();
            let key = std::slice::from_ref(&keys[n]);
            match self.paced_add(run, target, key, || self.import_one(run.to, &mailbox, item)) {
                Ok(()) => added[n] = true,
                Err(e) if stopped(&e) => return Err(e),
                Err(e) => {
                    refusal.get_or_insert(e);
                }
            }
        }
        Ok((added, refusal))
    }

    /// `paced` for adding messages: where the connection dropped while
    /// adding (the server may have kept them before it did), the target
    /// folder is asked again before trying again, and if it has them now
    /// they were added.
    fn paced_add(
        &self,
        run: &Run<'_>,
        target: &mut Target,
        keys: &[Option<String>],
        mut op: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let mut pause = run.pace.first;
        let mut tries = 1;
        loop {
            if run.cancel.load(Ordering::Relaxed) {
                return Err(Stopped.into());
            }
            let e = match op() {
                Ok(()) => return Ok(()),
                Err(e) => e,
            };
            let unsure = crate::sync::retry::later(&e);
            // What was added already isn't tried again (the caller adds
            // the rest one at a time).
            let partly = e
                .downcast_ref::<super::connection::PartlyAppended>()
                .is_some();
            if partly
                || tries >= run.pace.tries
                || !(unsure || crate::sync::transport::throttled(&e))
            {
                return Err(e);
            }
            if !rest(run.cancel, pause) {
                return Err(Stopped.into());
            }
            pause = (pause * 2).min(run.pace.longest);
            tries += 1;
            if unsure && keys.iter().any(Option::is_some) {
                self.refresh_have(run, target);
                if keys.iter().flatten().any(|k| target.have.contains(k)) {
                    return Ok(());
                }
            }
        }
    }

    /// Asks the target folder again what it has (best effort: the next
    /// try says whether the server is back).
    fn refresh_have(&self, run: &Run<'_>, target: &mut Target) {
        if let Ok(have) = self.keys_in(run.to, &target.mailbox) {
            target.have.extend(have);
        }
    }

    /// Takes the messages `uids` out of `folder` of `a` once copied: on
    /// Gmail, All Mail's go to Trash and the others' labels come off
    /// (their message stays in All Mail until that is moved too);
    /// elsewhere they are deleted.
    fn remove_moved(
        &self,
        a: &Account,
        folder: &SourceFolder,
        followed: &mut Followed,
        uids: &[u32],
    ) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            let selected = c.selected(&folder.remote)?;
            let there = followed.now(c, &selected, uids)?;
            let there: Vec<u32> = there.into_iter().map(|(_, uid)| uid).collect();
            c.require_writable(t!("manage-connection-remove-messages"))?;
            if a.provider == Provider::Gmail && folder.standard == Some(Folder::Archive) {
                let trash = c.standard_folder(a.provider, Folder::Trash)?;
                let trash = c.mailbox(&trash)?;
                c.selected(&folder.remote)?;
                for chunk in there.chunks(HEADS) {
                    c.heard(&format!("UID MOVE {} {trash}", uid_ranges(chunk)))?;
                }
                return Ok(());
            }
            for chunk in there.chunks(HEADS) {
                c.erase(chunk)?;
            }
            followed.removed(uids);
            Ok(())
        })
    }
}

#[path = "mail_move_api.rs"]
mod mail_move_api;
#[path = "mail_move_filters.rs"]
mod mail_move_filters;
pub use mail_move_filters::FiltersMove;
#[cfg(test)]
#[path = "mail_move_filters_tests.rs"]
mod mail_move_filters_tests;
#[cfg(test)]
#[path = "mail_move_tests.rs"]
mod mail_move_tests;
