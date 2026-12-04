//! Local Folders: a tree of mail folders on this computer that belongs to
//! no account, for keeping mail apart from any server — archiving an IMAP
//! account's old mail here before removing it from the server, keeping
//! what a closed account held, or filing mail from several accounts
//! together.
//!
//! The tree is plain directories under one root (`Local Folders` in the
//! data directory unless another location is chosen, `ROOT_PREFERENCE`):
//! each folder a directory holding Maildir's `cur`, `new` and `tmp`, its
//! subfolders directories beside them (Dovecot's `fs` layout), so the
//! tree reads as folders in a file manager and as Maildirs in mutt,
//! notmuch, Thunderbird or a backup tool. One file per message, exactly as
//! it was delivered, its marks in the file's name (`:2,FRS`; `!2,` on
//! Windows), so nothing beside the files needs keeping: what the store
//! keeps of them (`Store::local_index`) is a cache, trusted only while a
//! file's size and time are unchanged.
//!
//! Mail is copied in by Maildir's delivery (written into `tmp`, synced,
//! renamed into `cur`, the folder's directory synced), and only once a
//! message's file is there is the message removed from its server, when
//! that was asked for; a message whose Message-ID the folder already has
//! counts as kept, so archiving again after an interruption neither
//! duplicates nor loses anything. Pinal Mail's own encryption is opened
//! first, as exports do, since nothing else could read it.
//!
//! Names are checked before they become directories (`check_name`): no
//! separators, controls, dots first, Maildir's own `cur`/`new`/`tmp`, or
//! names Windows reserves; at most `MAX_DEPTH` levels. Walks never follow
//! links, are bounded (`MAX_FOLDERS`, `MAX_LISTED`), and read at most
//! `SUMMARY_BYTES` of a file to list it and `store::MAX_SOURCE` to open it.
//! Files are sealed while the database is encrypted, and always for mail
//! whose own encryption was opened to keep it (`local_folders_seal.rs`).
//!
//! Deleting moves messages and folders into `Trash`, a folder at the top
//! like any other (made when first needed); deleting there, or emptying
//! it, is for good. Archiving a mailbox lists it whole on its server first
//! (`list_whole_mailbox`), not only the mail Picacho had listed.
use super::archive::{Imported, MboxMessage, crlf, read_mail_path, write_mbox_message};
use super::mail_files::maildir_status;
use super::*;
use crate::manage::maildir;
use crate::manage::store::LocalIndexRow;
use serde::{Deserialize, Serialize};
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

#[path = "local_folders_seal.rs"]
mod seal;
use seal::is_sealed;

/// The tree's folder inside the data directory, unless another is chosen.
pub const DIR: &str = "Local Folders";
/// The preference naming another location for the tree (an absolute path).
pub const ROOT_PREFERENCE: &str = "local_folders_root";
/// How deep folders nest.
pub const MAX_DEPTH: usize = 16;
/// The longest folder name, in bytes (file systems allow 255).
pub const MAX_NAME: usize = 120;
/// The most folders a walk of the tree lists.
const MAX_FOLDERS: usize = 10_000;
/// The most messages one folder lists.
const MAX_LISTED: usize = 250_000;
/// The most of a file read to list it (its headers and the start of its
/// text, for the snippet).
const SUMMARY_BYTES: u64 = 1024 * 1024;
/// Rows written to the index at a time while a folder is first read.
const INDEX_BATCH: usize = 1_000;
/// The Trash's name: the folder at the top of that name (case aside).
pub const TRASH: &str = "Trash";
/// How many messages one server search lists while a mailbox is listed
/// whole for archiving.
const PAGE: usize = 2_000;
/// The search that finds everything before a day (`before:` that day).
fn before_query(day: chrono::NaiveDate) -> String {
    format!("before:{}", day.format("%Y-%m-%d"))
}
/// Messages copied before those copied are removed from their server, so
/// an interruption leaves little copied but not yet removed.
const CHUNK: usize = 50;

/// The file marking a location chosen for the tree.
const MARKER: &str = ".picacho-local-folders";
const MARKER_TEXT: &str =
    "This folder holds Picacho's Local Folders: one Maildir folder per mail folder.\n";

/// Serializes changes to the tree's shape and deliveries into it: a
/// folder renamed while mail is delivered into it would otherwise be made
/// again under its old name.
static TREE: Mutex<()> = Mutex::new(());

fn tree() -> std::sync::MutexGuard<'static, ()> {
    TREE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether `name` is reserved by Windows for a device (`CON`, `NUL.txt`…),
/// which no folder there may be called.
fn windows_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ((upper.starts_with("COM") || upper.starts_with("LPT"))
        && upper.len() == 4
        && upper.as_bytes()[3].is_ascii_digit())
}

/// A folder name as it may be used, trimmed; or why it can't.
pub fn check_name(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(!name.is_empty(), t!("local-folders-enter-a-name"));
    ensure!(
        name.len() <= MAX_NAME,
        t!("local-folders-name-too-long", max = MAX_NAME)
    );
    ensure!(
        !name
            .chars()
            .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)),
        t!("local-folders-name-characters")
    );
    ensure!(
        !name.starts_with('.') && !name.ends_with('.'),
        t!("local-folders-name-dots")
    );
    ensure!(
        !["cur", "new", "tmp"]
            .iter()
            .any(|r| name.eq_ignore_ascii_case(r))
            && !windows_reserved(name),
        t!("local-folders-name-reserved", name = name)
    );
    Ok(name.to_owned())
}

/// A folder's place in the tree: its name and its parents', from the top.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FolderPath(Vec<String>);

impl FolderPath {
    /// The folder of these names, each checked.
    pub fn new<S: AsRef<str>>(parts: &[S]) -> Result<Self> {
        ensure!(!parts.is_empty(), t!("local-folders-enter-a-name"));
        ensure!(
            parts.len() <= MAX_DEPTH,
            t!("local-folders-too-deep", max = MAX_DEPTH)
        );
        let parts = parts
            .iter()
            .map(|p| check_name(p.as_ref()))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self(parts))
    }
    /// Its names joined by `/`, which no name holds: a key for it.
    pub fn key(&self) -> String {
        self.0.join("/")
    }
    /// Its names, from the top.
    pub fn parts(&self) -> &[String] {
        &self.0
    }
    /// Its own name.
    pub fn name(&self) -> &str {
        self.0.last().map(String::as_str).unwrap_or_default()
    }
    /// How many folders it's inside of (0 at the top).
    pub fn depth(&self) -> usize {
        self.0.len().saturating_sub(1)
    }
    /// The folder it's in, if it isn't at the top.
    pub fn parent(&self) -> Option<Self> {
        (self.0.len() > 1).then(|| Self(self.0[..self.0.len() - 1].to_vec()))
    }
    /// A folder named `name` inside it.
    pub fn child(&self, name: &str) -> Result<Self> {
        let mut parts = self.0.clone();
        parts.push(name.to_owned());
        Self::new(&parts)
    }
    /// Whether it is `other` or inside it.
    pub fn is_within(&self, other: &Self) -> bool {
        self.0.starts_with(&other.0)
    }
    /// How it's shown: its names joined as the interface joins places.
    pub fn label(&self) -> String {
        self.0.join(" › ")
    }
    /// Its directory under `root`.
    pub fn dir(&self, root: &Path) -> PathBuf {
        let mut dir = root.to_path_buf();
        for part in &self.0 {
            dir.push(part);
        }
        dir
    }
}

/// A folder of the tree, with how many messages it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFolder {
    pub path: FolderPath,
    pub count: usize,
    pub unread: usize,
    /// Whether it has folders inside it.
    pub has_children: bool,
    /// Whether it is the Trash, or inside it.
    pub trash: bool,
    pub in_trash: bool,
}

/// What a message's file says of it, read once and kept in the index.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub from: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sender: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub to: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subject: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub snippet: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message_id: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub attachments: bool,
}

impl Summary {
    fn of(m: &Mail) -> Self {
        // Bounded as rows are: what a list shows.
        let cut = |s: &str, n: usize| s.chars().take(n).collect::<String>();
        Self {
            from: cut(&m.from, 512),
            sender: cut(&m.sender, 512),
            to: cut(&m.to, 512),
            subject: cut(&m.subject, 1024),
            snippet: cut(&m.snippet, 300),
            message_id: cut(m.message_id.trim(), 998),
            attachments: m.has_attachments,
        }
    }
}

/// A message in a local folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalMessage {
    pub folder: FolderPath,
    /// Its file's unique name (before the marks): its key in the folder.
    pub unique: String,
    pub size: u64,
    pub date: i64,
    pub read: bool,
    pub starred: bool,
    pub answered: bool,
    pub summary: Summary,
}

/// The id a local message is shown with.
pub fn mail_id(folder: &FolderPath, unique: &str) -> String {
    format!("local:{}/{unique}", folder.key())
}

/// What copying mail into Local Folders, or out of them, did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalOutcome {
    /// Messages copied.
    pub done: usize,
    /// Messages the folder had already (by Message-ID), not copied again.
    pub already: usize,
    /// Messages left out: unavailable, too large, or refused.
    pub skipped: usize,
    /// The ids of the messages removed from where they were (their server,
    /// or the local folder they were restored from).
    pub removed: Vec<String>,
    /// Stopped before every message was done.
    pub stopped: bool,
    /// Messages the server has that couldn't be listed (a day holding
    /// more than a search lists), so weren't archived.
    pub unlisted: usize,
    /// The server couldn't be reached: only mail on this computer was
    /// archived.
    pub offline: bool,
}

/// Where deleted local mail went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deleted {
    /// Into the Trash (this many messages).
    ToTrash(usize),
    /// Deleted for good (this many messages).
    ForGood(usize),
}

/// A message file found in a folder.
struct Found {
    unique: String,
    name: String,
    path: PathBuf,
    in_new: bool,
    size: u64,
    mtime: i64,
}

impl Found {
    fn status(&self) -> super::archive::MboxStatus {
        maildir_status(&self.name, self.in_new)
    }
}

/// The text a directory is kept under in the index.
fn dir_key(dir: &Path) -> String {
    dir.to_string_lossy().into_owned()
}

/// Whether `path` is a directory itself, not a link to one.
fn real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// Whether `folder` is a directory under `root` with no link on the way:
/// each of its directories is a directory itself (a link inside the tree
/// could lead anywhere, and the tree's folders may be deleted).
fn real_tree_dir(root: &Path, folder: &FolderPath) -> bool {
    let mut dir = root.to_path_buf();
    folder.parts().iter().all(|part| {
        dir.push(part);
        real_dir(&dir)
    })
}

/// The folder directories the index was last pruned to (`local_folders`):
/// pruned again only once the folders change, since pruning reads every
/// directory the index keeps.
static PRUNED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// The message files of the folder at `dir` (`cur`, then `new`), at most
/// `MAX_LISTED`, a unique name once. Links and hidden files are passed
/// over.
fn files(dir: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (sub, in_new) in [("cur", false), ("new", true)] {
        let Ok(entries) = std::fs::read_dir(dir.join(sub)) else {
            continue;
        };
        for entry in entries.flatten() {
            if out.len() >= MAX_LISTED {
                return out;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let unique = maildir::unique_part(&name).to_owned();
            if unique.is_empty() || !seen.insert(unique.clone()) {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            out.push(Found {
                unique,
                name,
                path: entry.path(),
                in_new,
                size: meta.len(),
                mtime,
            });
        }
    }
    out
}

/// The files of `uniques` in the folder at `dir`, by unique name.
fn locate(dir: &Path, uniques: &[String]) -> HashMap<String, Found> {
    let wanted: HashSet<&str> = uniques.iter().map(String::as_str).collect();
    files(dir)
        .into_iter()
        .filter(|f| wanted.contains(f.unique.as_str()))
        .map(|f| (f.unique.clone(), f))
        .collect()
}

/// Reads at most `limit` bytes of the file at `path`; `whole` refuses a
/// longer one rather than cutting it.
fn read_file(path: &Path, limit: u64, whole: bool) -> Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    ensure!(
        !whole || size <= limit,
        t!("local-folders-message-too-large")
    );
    let mut raw = Vec::with_capacity(size.min(limit) as usize);
    file.take(limit + u64::from(whole)).read_to_end(&mut raw)?;
    ensure!(
        !whole || raw.len() as u64 <= limit,
        t!("local-folders-message-too-large")
    );
    Ok(raw)
}

/// An account with no servers, to read files as messages with.
fn reader_account() -> Account {
    let mut a = Account::new(Provider::Imap);
    a.id = String::new();
    a
}

/// What a message's source says, for its folder's list: its date (`mtime`
/// where the message has none) and summary.
fn summary_of(raw: &[u8], cut_short: bool, mtime: i64, reader: &Account) -> (i64, Summary) {
    match crate::sync::mime::parse_message_summary(raw, reader, "", Folder::Inbox, "", 0) {
        Ok(m) => {
            let mut summary = Summary::of(&m);
            // Its attachments may lie past what was read.
            if cut_short
                && !summary.attachments
                && mailparse::parse_headers(raw).is_ok_and(|(headers, _)| {
                    use mailparse::MailHeaderMap as _;
                    headers.get_first_value("Content-Type").is_some_and(|v| {
                        v.trim().to_ascii_lowercase().starts_with("multipart/mixed")
                    })
                })
            {
                summary.attachments = true;
            }
            (if m.date > 0 { m.date } else { mtime }, summary)
        }
        Err(_) => (mtime, Summary::default()),
    }
}

/// A source's Message-ID, as `Summary::of` keeps it (trimmed, bounded).
fn header_message_id(raw: &[u8]) -> String {
    use mailparse::MailHeaderMap as _;
    mailparse::parse_headers(raw)
        .ok()
        .and_then(|(headers, _)| headers.get_first_value("Message-ID"))
        .map(|v| v.trim().chars().take(998).collect())
        .unwrap_or_default()
}

/// `flags` with `flag` on or off, in Maildir's order (ASCII), other apps'
/// flags kept.
fn with_flag(flags: &str, flag: char, on: bool) -> String {
    let mut set: Vec<char> = flags.chars().filter(|&c| c != flag).collect();
    if on {
        set.push(flag);
    }
    set.sort_unstable();
    set.dedup();
    set.into_iter().collect()
}

/// The marks part of a file's name (after `:2,` or `!2,`).
fn flags_of(name: &str) -> &str {
    name.rsplit_once(":2,")
        .or_else(|| name.rsplit_once("!2,"))
        .map(|(_, f)| f)
        .unwrap_or("")
}

/// Syncs the directory at `dir`, so a rename into it outlasts a crash
/// (best effort: some file systems can't).
fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// Makes a folder's `cur`, `new` and `tmp` where missing (a folder made
/// by another app may lack some), readable by this user alone.
fn make_maildir(dir: &Path) -> Result<()> {
    for sub in ["cur", "new", "tmp"] {
        let path = dir.join(sub);
        if !real_dir(&path) {
            crate::manage::paths::create_private(&path)
                .with_context(|| t!("local-folders-couldnt-write", path = dir.display()))?;
        }
    }
    Ok(())
}

/// Writes `raw` (as it goes on disk: `Backend::local_deliver` seals it)
/// into the folder at `dir` as Maildir delivers, with
/// `flags`: into `tmp` under a new unique name, synced, renamed into
/// `cur`, and `cur` synced (with `sync_cur`; a caller delivering many
/// syncs it once for them, `sync_dir`). The folder must exist. Returns
/// the file's unique name and path.
fn deliver(dir: &Path, raw: &[u8], flags: &str, sync_cur: bool) -> Result<(String, PathBuf)> {
    ensure!(
        real_dir(dir),
        t!("local-folders-folder-missing", path = dir.display())
    );
    make_maildir(dir)?;
    let unique = format!(
        "{}.{}.picacho",
        chrono::Utc::now().timestamp(),
        uuid::Uuid::new_v4().simple()
    );
    let tmp = dir.join("tmp").join(&unique);
    let cur = dir
        .join("cur")
        .join(format!("{unique}{}{flags}", maildir::INFO));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = (|| -> std::io::Result<()> {
        let mut file = options.open(&tmp)?;
        file.write_all(raw)?;
        file.sync_all()?;
        std::fs::rename(&tmp, &cur)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e).with_context(|| t!("local-folders-couldnt-write", path = dir.display()));
    }
    if sync_cur {
        sync_dir(&dir.join("cur"));
    }
    Ok((unique, cur))
}

/// A folder name made from one another app gave (a Thunderbird folder, a
/// PST's, a file's): characters a name can't hold become `_`, dots and
/// spaces at its ends go, it's cut to `MAX_NAME` bytes, and a name Maildir
/// or Windows keeps for itself gets `_` before it. `None` when nothing is
/// left of it.
pub fn name_from(name: &str) -> Option<String> {
    let mapped: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trim = |s: &str| -> String {
        s.trim_matches(|c: char| c.is_whitespace() || c == '.')
            .to_owned()
    };
    let cut = |s: &str| -> String {
        let mut end = s.len().min(MAX_NAME);
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        trim(&s[..end])
    };
    let mut out = cut(&trim(&mapped));
    if out.is_empty() {
        return None;
    }
    if ["cur", "new", "tmp"]
        .iter()
        .any(|r| out.eq_ignore_ascii_case(r))
        || windows_reserved(&out)
    {
        out = cut(&format!("_{out}"));
    }
    check_name(&out).ok().filter(|checked| *checked == out)
}

/// What `Backend::import_feed_into_local` did.
#[derive(Debug, Default)]
pub struct FeedImport {
    pub outcome: LocalOutcome,
    /// Of those delivered, how many the files marked deleted (mbox's
    /// Status D, Thunderbird's expunged but not yet compacted): kept
    /// anyway, without the mark, as their app hadn't removed them.
    pub marked_deleted: usize,
    /// Why a message couldn't be written, which ended it.
    pub first_error: Option<anyhow::Error>,
    /// Why the files' reading ended before their end (a damaged file).
    pub read_error: Option<anyhow::Error>,
}

/// The index row for a file just written, with its row's `data`.
fn row_for(unique: &str, path: &Path, date: i64, data: &str) -> Option<LocalIndexRow> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    Some(LocalIndexRow {
        name: unique.to_owned(),
        size: meta.len() as i64,
        mtime,
        date,
        data: data.to_owned(),
    })
}

impl Backend {
    /// Writes `raw` into the folder at `dir` (`deliver`), sealed while the
    /// database is encrypted or `zero_access` asks. Returns its unique
    /// name, path and whether it was sealed.
    fn local_deliver(
        &self,
        dir: &Path,
        raw: &[u8],
        flags: &str,
        zero_access: bool,
    ) -> Result<(String, PathBuf, bool)> {
        self.local_deliver_with(dir, raw, flags, zero_access, true)
    }

    /// `local_deliver`, `cur` synced only with `sync_cur`.
    fn local_deliver_with(
        &self,
        dir: &Path,
        raw: &[u8],
        flags: &str,
        zero_access: bool,
        sync_cur: bool,
    ) -> Result<(String, PathBuf, bool)> {
        let bytes = self.local_bytes(raw, zero_access)?;
        let sealed = is_sealed(&bytes);
        let (unique, path) = deliver(dir, &bytes, flags, sync_cur)?;
        Ok((unique, path, sealed))
    }

    /// What the file `f` holds, for its folder's list: its date, summary
    /// and whether it is sealed. Reads at most `SUMMARY_BYTES` of a plain
    /// file; a sealed one is opened whole.
    fn summarize(&self, f: &Found, reader: &Account) -> (i64, Summary, bool) {
        let Ok(head) = read_file(&f.path, SUMMARY_BYTES, false) else {
            return (f.mtime, Summary::default(), false);
        };
        if !is_sealed(&head) {
            let cut_short = f.size > head.len() as u64;
            let (date, summary) = summary_of(&head, cut_short, f.mtime, reader);
            return (date, summary, false);
        }
        match self.local_read(&f.path, crate::manage::store::MAX_SOURCE) {
            Ok((raw, _)) => {
                let (date, summary) = summary_of(&raw, false, f.mtime, reader);
                (date, summary, true)
            }
            Err(_) => (f.mtime, Summary::default(), true),
        }
    }

    /// The Trash's place: the folder at the top called `Trash` (case
    /// aside), whether or not it's there yet.
    fn trash_of(root: &Path) -> FolderPath {
        let name = children(root)
            .into_iter()
            .map(|(name, _)| name)
            .find(|name| name.eq_ignore_ascii_case(TRASH))
            .unwrap_or_else(|| TRASH.to_owned());
        FolderPath(vec![name])
    }

    /// The Trash's place.
    pub fn local_trash(&self) -> Result<FolderPath> {
        Ok(Self::trash_of(&self.local_root_ready()?))
    }

    /// Where the tree is: the location chosen, else `Local Folders` in
    /// the data directory.
    pub fn local_root(&self) -> PathBuf {
        self.store
            .preference(ROOT_PREFERENCE)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| self.store.path.join(DIR))
    }

    /// Whether the tree is in another location than the data directory.
    pub fn local_root_chosen(&self) -> bool {
        self.store
            .preference(ROOT_PREFERENCE)
            .is_some_and(|p| Path::new(&p).is_absolute())
    }

    /// The tree's root, made if it's the default one and missing. A
    /// location chosen elsewhere (a removable disk) is never made: its
    /// absence is reported instead.
    fn local_root_ready(&self) -> Result<PathBuf> {
        let root = self.local_root();
        if real_dir(&root) {
            return Ok(root);
        }
        ensure!(
            !self.local_root_chosen(),
            t!("local-folders-location-unavailable", path = root.display())
        );
        crate::manage::paths::create_private(&root)
            .with_context(|| t!("local-folders-couldnt-write", path = root.display()))?;
        Ok(root)
    }

    /// Keeps the tree in `path` from now on (made if missing), or in the
    /// data directory again with `None`. Folders already in the old
    /// location stay there. A location holding the data directory, or
    /// inside the Maildir tree that keeps accounts' mail, is refused: its
    /// other folders would be taken for mail folders.
    pub fn set_local_root(&self, path: Option<&Path>) -> Result<PathBuf> {
        let Some(path) = path else {
            self.store.set_preference(ROOT_PREFERENCE, "")?;
            self.forget_other_roots();
            return Ok(self.local_root());
        };
        ensure!(
            path.is_absolute(),
            t!("local-folders-location-not-absolute")
        );
        ensure!(
            !path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir)),
            t!("local-folders-location-not-absolute")
        );
        let data = std::fs::canonicalize(&self.store.path).unwrap_or(self.store.path.clone());
        let maildir = self.store.maildir_root();
        let maildir = std::fs::canonicalize(maildir).unwrap_or(maildir.to_path_buf());
        // Checked as typed before anything is made, and again once resolved.
        let overlaps = |p: &Path| {
            p.parent().is_none()
                || data.starts_with(p)
                || p.starts_with(&maildir)
                || p.starts_with(self.store.maildir_root())
        };
        ensure!(!overlaps(path), t!("local-folders-location-overlaps"));
        if !path.exists() {
            crate::manage::paths::create_private(path)
                .with_context(|| t!("local-folders-couldnt-write", path = path.display()))?;
        }
        ensure!(real_dir(path), t!("local-folders-location-not-a-folder"));
        let chosen = std::fs::canonicalize(path)?;
        ensure!(!overlaps(&chosen), t!("local-folders-location-overlaps"));
        // Its folders are offered for deleting: only a folder meant for
        // mail may be the tree (never a home folder's Documents).
        ensure!(
            holds_only_mail(&chosen),
            t!("local-folders-location-not-empty")
        );
        let marker = chosen.join(MARKER);
        if !marker.exists() {
            std::fs::write(&marker, MARKER_TEXT)
                .with_context(|| t!("local-folders-couldnt-write", path = chosen.display()))?;
        }
        self.store
            .set_preference(ROOT_PREFERENCE, &chosen.to_string_lossy())?;
        self.forget_other_roots();
        Ok(chosen)
    }

    /// Forgets the index of folders outside the tree's current root.
    fn forget_other_roots(&self) {
        let root = dir_key(&self.local_root());
        let prefix = format!("{root}{}", std::path::MAIN_SEPARATOR);
        let Ok(rows) = self.store.local_index_dirs() else {
            return;
        };
        let keep: HashSet<String> = rows
            .into_iter()
            .filter(|d| d.starts_with(&prefix))
            .collect();
        let _ = self.store.keep_local_index(&keep);
    }

    /// Every folder of the tree, each before the folders inside it, names
    /// in alphabetical order (case aside), with how many messages each
    /// holds and how many are unread. The index of folders gone is
    /// forgotten.
    pub fn local_folders(&self) -> Result<Vec<LocalFolder>> {
        let root = self.local_root_ready()?;
        let mut out: Vec<LocalFolder> = Vec::new();
        // Depth first, children in name order: a stack of (path, dir),
        // pushed in reverse.
        let mut stack: Vec<(FolderPath, PathBuf)> = children(&root)
            .into_iter()
            .rev()
            .filter_map(|(name, dir)| Some((FolderPath::new(&[name]).ok()?, dir)))
            .collect();
        while let Some((path, dir)) = stack.pop() {
            if out.len() >= MAX_FOLDERS {
                break;
            }
            let (mut count, mut unread) = (0, 0);
            for f in files(&dir) {
                count += 1;
                if !f.status().read {
                    unread += 1;
                }
            }
            let inside = if path.parts().len() < MAX_DEPTH {
                children(&dir)
            } else {
                Vec::new()
            };
            let has_children = !inside.is_empty();
            for (name, child) in inside.into_iter().rev() {
                if let Ok(p) = path.child(&name) {
                    stack.push((p, child));
                }
            }
            out.push(LocalFolder {
                path,
                count,
                unread,
                has_children,
                trash: false,
                in_trash: false,
            });
        }
        // The Trash and what's in it, last.
        let trash = Self::trash_of(&root);
        for f in &mut out {
            f.in_trash = f.path.is_within(&trash);
            f.trash = f.path == trash;
        }
        let (mut out, binned): (Vec<LocalFolder>, Vec<LocalFolder>) =
            out.into_iter().partition(|f| !f.in_trash);
        out.extend(binned);
        let keep: HashSet<String> = out.iter().map(|f| dir_key(&f.path.dir(&root))).collect();
        if out.len() < MAX_FOLDERS {
            let mut pruned = PRUNED.lock().unwrap_or_else(|e| e.into_inner());
            if pruned.as_ref() != Some(&keep) && self.store.keep_local_index(&keep).is_ok() {
                *pruned = Some(keep);
            }
        }
        Ok(out)
    }

    /// The directory of an existing folder.
    fn local_dir(&self, folder: &FolderPath) -> Result<PathBuf> {
        let root = self.local_root_ready()?;
        // Checked again: a path may have come from anywhere.
        let folder = FolderPath::new(folder.parts())?;
        ensure!(
            real_tree_dir(&root, &folder),
            t!("local-folders-folder-missing", path = folder.label())
        );
        Ok(folder.dir(&root))
    }

    /// Makes a folder `name` inside `parent` (at the top for `None`).
    pub fn create_local_folder(
        &self,
        parent: Option<&FolderPath>,
        name: &str,
    ) -> Result<FolderPath> {
        let path = match parent {
            Some(p) => p.child(name)?,
            None => FolderPath::new(&[name])?,
        };
        let root = self.local_root_ready()?;
        let _tree = tree();
        if let Some(p) = parent {
            ensure!(
                real_tree_dir(&root, p),
                t!("local-folders-folder-missing", path = p.label())
            );
        }
        let dir = path.dir(&root);
        ensure!(
            std::fs::symlink_metadata(&dir).is_err() && !name_taken(&dir),
            t!("local-folders-folder-exists", name = path.name())
        );
        crate::manage::paths::create_private(&dir)
            .with_context(|| t!("local-folders-couldnt-write", path = dir.display()))?;
        make_maildir(&dir)?;
        Ok(path)
    }

    /// Makes `path` and the folders it's inside where missing.
    pub fn ensure_local_folder(&self, path: &FolderPath) -> Result<()> {
        let root = self.local_root_ready()?;
        let path = FolderPath::new(path.parts())?;
        let _tree = tree();
        let mut dir = root;
        for part in path.parts() {
            dir.push(part);
            match std::fs::symlink_metadata(&dir) {
                Ok(m) if m.is_dir() => {}
                Ok(_) => bail!(t!("local-folders-folder-exists", name = part.clone())),
                Err(_) => {
                    crate::manage::paths::create_private(&dir)
                        .with_context(|| t!("local-folders-couldnt-write", path = dir.display()))?;
                }
            }
            make_maildir(&dir)?;
        }
        Ok(())
    }

    /// Renames a folder, its messages and folders going with it.
    pub fn rename_local_folder(&self, path: &FolderPath, name: &str) -> Result<FolderPath> {
        let renamed = match path.parent() {
            Some(p) => p.child(name)?,
            None => FolderPath::new(&[name])?,
        };
        self.relocate_local_folder(path, renamed)
    }

    /// Moves a folder inside another (to the top for `None`), with its
    /// messages and folders; never into itself or one of its own.
    pub fn move_local_folder(
        &self,
        path: &FolderPath,
        into: Option<&FolderPath>,
    ) -> Result<FolderPath> {
        let moved = match into {
            Some(p) => {
                ensure!(
                    !p.is_within(path),
                    t!("local-folders-cant-move-into-itself")
                );
                p.child(path.name())?
            }
            None => FolderPath::new(&[path.name()])?,
        };
        // Its deepest folder must stay within the depth allowed.
        let root = self.local_root_ready()?;
        let below = depth_below(&path.dir(&root), MAX_DEPTH);
        ensure!(
            moved.parts().len() + below <= MAX_DEPTH,
            t!("local-folders-too-deep", max = MAX_DEPTH)
        );
        self.relocate_local_folder(path, moved)
    }

    fn relocate_local_folder(&self, from: &FolderPath, to: FolderPath) -> Result<FolderPath> {
        if *from == to {
            return Ok(to);
        }
        let root = self.local_root_ready()?;
        ensure!(
            *from != Self::trash_of(&root),
            t!("local-folders-trash-stays")
        );
        let _tree = tree();
        let (old, new) = (from.dir(&root), to.dir(&root));
        ensure!(
            real_tree_dir(&root, from),
            t!("local-folders-folder-missing", path = from.label())
        );
        if let Some(parent) = to.parent() {
            ensure!(
                real_tree_dir(&root, &parent),
                t!("local-folders-folder-missing", path = parent.label())
            );
        }
        // A rename only changing case is allowed (on file systems that
        // ignore case it names the same folder), unless a folder of
        // exactly the new name is there too; nothing may replace a folder.
        let case_only =
            from.parent() == to.parent() && from.name().to_lowercase() == to.name().to_lowercase();
        let exact = new
            .parent()
            .is_some_and(|p| children(p).iter().any(|(name, _)| name == to.name()));
        ensure!(
            if case_only {
                !exact
            } else {
                std::fs::symlink_metadata(&new).is_err() && !name_taken(&new)
            },
            t!("local-folders-folder-exists", name = to.name())
        );
        std::fs::rename(&old, &new)
            .with_context(|| t!("local-folders-couldnt-write", path = old.display()))?;
        self.store
            .move_local_index(&dir_key(&old), &dir_key(&new), std::path::MAIN_SEPARATOR)?;
        Ok(to)
    }

    /// Deletes a folder with its messages and folders: into the Trash
    /// (under a name of its own there, returned), or for good when it's in
    /// the Trash already. The Trash itself is emptied instead
    /// (`empty_local_trash`).
    pub fn delete_local_folder(&self, path: &FolderPath) -> Result<(Deleted, Option<FolderPath>)> {
        let root = self.local_root_ready()?;
        let path = FolderPath::new(path.parts())?;
        let trash = Self::trash_of(&root);
        ensure!(path != trash, t!("local-folders-trash-stays"));
        if path.is_within(&trash) {
            return Ok((Deleted::ForGood(self.erase_local_folder(&path)?), None));
        }
        ensure!(
            real_tree_dir(&root, &path),
            t!("local-folders-folder-missing", path = path.label())
        );
        let count = count_below(&path.dir(&root));
        self.ensure_local_folder(&trash)?;
        // A name of its own in the Trash: "Name", then "Name 2"…
        let taken: Vec<String> = children(&trash.dir(&root))
            .into_iter()
            .map(|(n, _)| n.to_lowercase())
            .collect();
        let name = (1..1000)
            .map(|i| {
                if i == 1 {
                    path.name().to_owned()
                } else {
                    format!("{} {i}", path.name())
                }
            })
            .find(|n| !taken.contains(&n.to_lowercase()) && check_name(n).is_ok())
            .with_context(|| t!("local-folders-folder-exists", name = path.name()))?;
        let to = trash.child(&name)?;
        let below = depth_below(&path.dir(&root), MAX_DEPTH);
        ensure!(
            to.parts().len() + below <= MAX_DEPTH,
            t!("local-folders-too-deep", max = MAX_DEPTH)
        );
        let moved = self.relocate_local_folder(&path, to)?;
        Ok((Deleted::ToTrash(count), Some(moved)))
    }

    /// Deletes a folder with its messages and folders, for good. Returns
    /// how many messages went.
    fn erase_local_folder(&self, path: &FolderPath) -> Result<usize> {
        let root = self.local_root_ready()?;
        let _tree = tree();
        let dir = path.dir(&root);
        ensure!(
            real_tree_dir(&root, path),
            t!("local-folders-folder-missing", path = path.label())
        );
        let count = count_below(&dir);
        // `remove_dir_all` removes links themselves, never what they point to.
        std::fs::remove_dir_all(&dir)
            .with_context(|| t!("local-folders-couldnt-delete", path = dir.display()))?;
        self.store
            .forget_local_index(&dir_key(&dir), std::path::MAIN_SEPARATOR)?;
        Ok(count)
    }

    /// Deletes everything in the Trash for good. Returns how many messages
    /// went.
    pub fn empty_local_trash(&self) -> Result<usize> {
        let root = self.local_root_ready()?;
        let trash = Self::trash_of(&root);
        if !real_tree_dir(&root, &trash) {
            return Ok(0);
        }
        let count = self.erase_local_folder(&trash)?;
        self.ensure_local_folder(&trash)?;
        Ok(count)
    }

    /// Deletes local messages: into the Trash, or for good when they're
    /// in the Trash (or one of its folders) already.
    pub fn delete_local(&self, folder: &FolderPath, uniques: &[String]) -> Result<Deleted> {
        let trash = self.local_trash()?;
        if folder.is_within(&trash) {
            return Ok(Deleted::ForGood(
                self.delete_local_messages(folder, uniques)?,
            ));
        }
        self.ensure_local_folder(&trash)?;
        let moved = self.transfer_local(folder, uniques, &trash, false)?;
        Ok(Deleted::ToTrash(moved.done))
    }

    /// The messages of a folder, newest first. Files not read before (or
    /// changed since) are read now, at most `SUMMARY_BYTES` each, and kept
    /// in the index; the rows of files gone are forgotten.
    pub fn local_messages(&self, folder: &FolderPath) -> Result<Vec<LocalMessage>> {
        let mut out = Vec::new();
        self.walk_local(folder, |f, date, summary| {
            let status = f.status();
            out.push(LocalMessage {
                folder: folder.clone(),
                unique: f.unique.clone(),
                size: f.size,
                date,
                read: status.read,
                starred: status.flagged,
                answered: status.answered,
                summary,
            });
        })?;
        out.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.unique.cmp(&b.unique)));
        Ok(out)
    }

    /// The Message-IDs a folder's messages have, read as `local_messages`
    /// reads them but keeping nothing else: what copies into it are
    /// matched against, without every message's summary held at once.
    fn local_message_ids(&self, folder: &FolderPath) -> Result<HashSet<String>> {
        let mut ids = HashSet::new();
        self.walk_local(folder, |_, _, summary| {
            if !summary.message_id.is_empty() {
                ids.insert(summary.message_id);
            }
        })?;
        Ok(ids)
    }

    /// Hands each message file of a folder to `each` with its date and
    /// summary: from the index while its size and time are unchanged,
    /// otherwise read now (at most `SUMMARY_BYTES`) and indexed, a batch
    /// at a time. The rows of files gone are forgotten.
    fn walk_local(
        &self,
        folder: &FolderPath,
        mut each: impl FnMut(&Found, i64, Summary),
    ) -> Result<()> {
        let dir = self.local_dir(folder)?;
        let key = dir_key(&dir);
        let found = files(&dir);
        let mut known: HashMap<String, LocalIndexRow> = self
            .store
            .local_index(&key)?
            .into_iter()
            .map(|r| (r.name.clone(), r))
            .collect();
        let reader = reader_account();
        let mut fresh: Vec<LocalIndexRow> = Vec::new();
        for f in &found {
            let kept = known.remove(&f.unique).and_then(|r| {
                (r.size == f.size as i64 && r.mtime == f.mtime)
                    .then(|| self.row_summary(&r.data).map(|s| (r.date, s)))
                    .flatten()
            });
            let (date, summary) = match kept {
                Some(kept) => kept,
                None => {
                    let (date, summary, sealed) = self.summarize(f, &reader);
                    if let Ok(data) = self.row_data(&summary, sealed) {
                        fresh.push(LocalIndexRow {
                            name: f.unique.clone(),
                            size: f.size as i64,
                            mtime: f.mtime,
                            date,
                            data,
                        });
                    }
                    if fresh.len() >= INDEX_BATCH {
                        self.store.update_local_index(&key, &fresh, &[])?;
                        fresh.clear();
                    }
                    (date, summary)
                }
            };
            each(f, date, summary);
        }
        // Rows left are of files gone, unless the listing stopped short.
        let gone: Vec<String> = if found.len() < MAX_LISTED {
            known.into_keys().collect()
        } else {
            Vec::new()
        };
        self.store.update_local_index(&key, &fresh, &gone)
    }

    /// A local message read whole, to show; marked read when it wasn't.
    pub fn open_local_message(&self, folder: &FolderPath, unique: &str) -> Result<Mail> {
        let dir = self.local_dir(folder)?;
        let f = locate(&dir, &[unique.to_owned()])
            .remove(unique)
            .with_context(|| t!("local-folders-message-missing"))?;
        let (raw, _) = self.local_read(&f.path, crate::manage::store::MAX_SOURCE)?;
        let reader = reader_account();
        // OpenPGP and S/MIME mail opens with your own keys, which belong
        // to no account (signatures checked too).
        let raw = self
            .plaintext_of(&reader, None, &raw)
            .map(|(_, readable)| readable)
            .unwrap_or(raw);
        let mut m = crate::sync::mime::parse_message(
            &raw,
            &reader,
            &mail_id(folder, unique),
            Folder::Inbox,
            "",
            0,
        )?;
        let status = f.status();
        m.starred = status.flagged;
        m.answered = status.answered;
        m.unread = false;
        if !status.read {
            self.mark_local(folder, &[unique.to_owned()], Some(true), None)?;
        }
        Ok(m)
    }

    /// The source of a local message, exactly as kept.
    pub fn local_source(&self, folder: &FolderPath, unique: &str) -> Result<Vec<u8>> {
        let dir = self.local_dir(folder)?;
        let f = locate(&dir, &[unique.to_owned()])
            .remove(unique)
            .with_context(|| t!("local-folders-message-missing"))?;
        Ok(self
            .local_read(&f.path, crate::manage::store::MAX_SOURCE)?
            .0)
    }

    /// The decoded contents of a local message's attachment (`part`, as
    /// `Attachment::part` numbers it), opened as the message is.
    pub fn local_attachment(
        &self,
        folder: &FolderPath,
        unique: &str,
        part: usize,
    ) -> Result<Vec<u8>> {
        let raw = self.local_source(folder, unique)?;
        let raw = self
            .plaintext_of(&reader_account(), None, &raw)
            .map(|(_, readable)| readable)
            .unwrap_or(raw);
        let parsed = mailparse::parse_mail(&raw)?;
        let mut leaves = Vec::new();
        crate::sync::mime::collect_leaves(&parsed, &mut leaves);
        Ok(leaves
            .get(part)
            .with_context(|| t!("manage-backend-attachment-not-found"))?
            .get_body_raw()?)
    }

    /// Marks local messages read or unread, starred or not, renaming their
    /// files (into `cur`, as Maildir does once a message was seen).
    /// Returns how many changed.
    pub fn mark_local(
        &self,
        folder: &FolderPath,
        uniques: &[String],
        read: Option<bool>,
        starred: Option<bool>,
    ) -> Result<usize> {
        let dir = self.local_dir(folder)?;
        let _tree = tree();
        let mut changed = 0;
        for (_, f) in locate(&dir, uniques) {
            let mut flags = flags_of(&f.name).to_owned();
            if let Some(read) = read {
                flags = with_flag(&flags, 'S', read);
            }
            if let Some(starred) = starred {
                flags = with_flag(&flags, 'F', starred);
            }
            let to = dir
                .join("cur")
                .join(format!("{}{}{flags}", f.unique, maildir::INFO));
            if to == f.path {
                continue;
            }
            std::fs::rename(&f.path, &to)
                .with_context(|| t!("local-folders-couldnt-write", path = f.path.display()))?;
            changed += 1;
        }
        if changed > 0 {
            sync_dir(&dir.join("cur"));
        }
        Ok(changed)
    }

    /// Deletes local messages for good. Returns how many went.
    pub fn delete_local_messages(&self, folder: &FolderPath, uniques: &[String]) -> Result<usize> {
        let dir = self.local_dir(folder)?;
        let _tree = tree();
        let mut gone = Vec::new();
        for (unique, f) in locate(&dir, uniques) {
            match std::fs::remove_file(&f.path) {
                Ok(()) => gone.push(unique),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => gone.push(unique),
                Err(e) => {
                    self.store.update_local_index(&dir_key(&dir), &[], &gone)?;
                    return Err(e).with_context(|| {
                        t!("local-folders-couldnt-delete", path = f.path.display())
                    });
                }
            }
        }
        self.store.update_local_index(&dir_key(&dir), &[], &gone)?;
        Ok(gone.len())
    }

    /// Moves (or, with `keep`, copies) local messages into another local
    /// folder, keeping their marks.
    pub fn transfer_local(
        &self,
        from: &FolderPath,
        uniques: &[String],
        to: &FolderPath,
        keep: bool,
    ) -> Result<LocalOutcome> {
        ensure!(from != to, t!("local-folders-already-there"));
        let (source, target) = (self.local_dir(from)?, self.local_dir(to)?);
        let mut outcome = LocalOutcome::default();
        let mut gone = Vec::new();
        // A file moved keeps its size and time: its row goes with it.
        let mut rows: HashMap<String, LocalIndexRow> = if keep {
            HashMap::new()
        } else {
            self.store
                .local_index(&dir_key(&source))?
                .into_iter()
                .map(|r| (r.name.clone(), r))
                .collect()
        };
        let mut carried = Vec::new();
        for (unique, f) in locate(&source, uniques) {
            let flags = flags_of(&f.name).to_owned();
            let result = (|| -> Result<()> {
                let _tree = tree();
                if !keep {
                    make_maildir(&target)?;
                    let dest = target
                        .join("cur")
                        .join(format!("{unique}{}{flags}", maildir::INFO));
                    // The same name in the folder: the file itself moves.
                    let taken = !locate(&target, std::slice::from_ref(&unique)).is_empty();
                    if !taken && std::fs::rename(&f.path, &dest).is_ok() {
                        sync_dir(&target.join("cur"));
                        carried.extend(rows.remove(&unique));
                        return Ok(());
                    }
                }
                // Copied (or moving across disks): delivered anew, sealed
                // as it was if it must stay so.
                let (raw, zero) = self.local_read(&f.path, crate::manage::store::MAX_SOURCE)?;
                self.local_deliver(&target, &raw, &flags, zero)?;
                if !keep {
                    std::fs::remove_file(&f.path)?;
                }
                Ok(())
            })();
            match result {
                Ok(()) => {
                    outcome.done += 1;
                    if !keep {
                        outcome.removed.push(unique.clone());
                        gone.push(unique);
                    }
                }
                Err(_) => outcome.skipped += 1,
            }
        }
        self.store
            .update_local_index(&dir_key(&target), &carried, &[])?;
        self.store
            .update_local_index(&dir_key(&source), &[], &gone)?;
        Ok(outcome)
    }

    /// Copies messages of `a` into the local folder `to`, each exactly as
    /// delivered (Pinal Mail's opened, and then kept sealed: its plaintext
    /// is never left readable on disk), with its read, starred, answered
    /// and draft marks. With `remove`, each message whose file is written
    /// (or that the folder already had, by Message-ID) is then removed
    /// from the server: deleted for good, or on Gmail moved to its Trash.
    /// Removal follows each `CHUNK` copied, so an interruption leaves at
    /// most one chunk copied but not removed.
    pub fn copy_to_local(
        &self,
        a: &Account,
        mails: &[Mail],
        to: &FolderPath,
        remove: bool,
        cancel: &AtomicBool,
    ) -> Result<LocalOutcome> {
        ensure!(
            mails.iter().all(|m| m.account == a.id),
            t!("manage-archive-message-belongs-to-another-account")
        );
        let dir = self.local_dir(to)?;
        let key = dir_key(&dir);
        // What the folder has already, by Message-ID.
        let mut kept = self.local_message_ids(to)?;
        let mut outcome = LocalOutcome::default();
        let mut first_error = None;
        // `portable` opens Pinal Mail's own encryption.
        let zero_access = a.service == Service::Pinal;
        for chunk in mails.chunks(CHUNK) {
            if cancel.load(Ordering::Relaxed) {
                outcome.stopped = true;
                break;
            }
            let mut copied: Vec<Mail> = Vec::new();
            let mut rows = Vec::new();
            for m in chunk {
                if m.pending {
                    outcome.skipped += 1;
                    continue;
                }
                if cancel.load(Ordering::Relaxed) {
                    outcome.stopped = true;
                    break;
                }
                let message_id = m.message_id.trim().to_owned();
                if !message_id.is_empty() && kept.contains(&message_id) {
                    outcome.already += 1;
                    copied.push(m.clone());
                    continue;
                }
                let flags =
                    maildir::flags(!m.unread, m.starred, m.answered, m.folder == Folder::Drafts);
                let raw = match self.portable(a, m) {
                    Ok(raw) => raw,
                    Err(e) => {
                        outcome.skipped += 1;
                        first_error.get_or_insert(e);
                        continue;
                    }
                };
                // The source's own (a listing may lack it, or give one of
                // the server's making): what the folder is matched by.
                let mut summary = Summary::of(m);
                let found = header_message_id(&raw);
                let message_id = if found.is_empty() { message_id } else { found };
                if !message_id.is_empty() && kept.contains(&message_id) {
                    outcome.already += 1;
                    copied.push(m.clone());
                    continue;
                }
                summary.message_id = message_id.clone();
                let written = {
                    let _tree = tree();
                    self.local_deliver(&dir, &raw, &flags, zero_access)
                };
                match written {
                    Ok((unique, path, sealed)) => {
                        outcome.done += 1;
                        if let Ok(data) = self.row_data(&summary, sealed)
                            && let Some(row) = row_for(&unique, &path, m.date, &data)
                        {
                            rows.push(row);
                        }
                        if !message_id.is_empty() {
                            kept.insert(message_id);
                        }
                        copied.push(m.clone());
                    }
                    Err(e) => {
                        outcome.skipped += 1;
                        first_error.get_or_insert(e);
                    }
                }
            }
            self.store.update_local_index(&key, &rows, &[])?;
            if remove && !copied.is_empty() {
                let ids: Vec<String> = copied.iter().map(|m| m.id.clone()).collect();
                self.remove_copied(a, copied)?;
                outcome.removed.extend(ids);
            }
            if outcome.stopped {
                break;
            }
        }
        match first_error {
            Some(e) if outcome.done == 0 && outcome.already == 0 => Err(e),
            _ => Ok(outcome),
        }
    }

    /// Copies a whole mailbox of `a` (its messages dated before `before`
    /// where given) into the local folder `to`, made where missing,
    /// oldest first, as `copy_to_local`: every message the server has
    /// (`list_whole_mailbox`), not only those listed here. Removing them
    /// from the server isn't offered for mailboxes made of others
    /// (Starred, All Mail) or Drafts.
    pub fn archive_to_local(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        to: &FolderPath,
        before: Option<i64>,
        remove: bool,
        cancel: &AtomicBool,
    ) -> Result<LocalOutcome> {
        ensure!(
            !remove || !(mailbox.folder().is_virtual() || mailbox.folder() == Folder::Drafts),
            t!("local-folders-cant-remove-from-mailbox")
        );
        self.ensure_local_folder(to)?;
        let listed = self.list_whole_mailbox(a, mailbox, before, cancel);
        let (mut mails, unlisted, offline) = match listed {
            Ok((mails, unlisted)) => (mails, unlisted, false),
            // Unreachable: what's here can still be kept, but nothing is
            // removed from a server whose mail couldn't all be seen.
            Err(_) if !remove && !cancel.load(Ordering::Relaxed) => {
                (self.cached_before(a, mailbox, before)?, 0, true)
            }
            Err(e) => return Err(e),
        };
        mails.sort_by_key(|m| m.date);
        let mut outcome = self.copy_to_local(a, &mails, to, remove, cancel)?;
        outcome.unlisted = unlisted;
        outcome.offline = offline;
        Ok(outcome)
    }

    /// The messages of `mailbox` listed here, dated before `before`.
    fn cached_before(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        before: Option<i64>,
    ) -> Result<Vec<Mail>> {
        Ok(self
            .store
            .summaries(&a.id, mailbox.clone())?
            .into_iter()
            .filter(|m| !m.pending && before.is_none_or(|b| m.date < b))
            .collect())
    }

    /// Every message of `mailbox` on its server dated before `before`
    /// (all for `None`), with those listed here, and how many the server
    /// has that couldn't be listed. The server is searched a page at a
    /// time, newest first, each page `before:` the day after the previous
    /// page's oldest (two days' overlap, for servers counting days in
    /// another time zone, the overlap counted once); a stretch of two days
    /// holding more than a page is left out and counted. POP3 (all its
    /// mail is here) and Drafts (synced whole) are what's here.
    pub fn list_whole_mailbox(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        before: Option<i64>,
        cancel: &AtomicBool,
    ) -> Result<(Vec<Mail>, usize)> {
        let cached = self.cached_before(a, mailbox, before)?;
        if a.provider == Provider::Pop3 || mailbox.folder() == Folder::Drafts {
            return Ok((cached, 0));
        }
        let day = |ts: i64| {
            use chrono::TimeZone as _;
            chrono::Local
                .timestamp_opt(ts, 0)
                .earliest()
                .map(|t| t.date_naive())
        };
        // The cutoff's day included; the exact time is checked after.
        let mut until = match before.and_then(day) {
            Some(d) => d + chrono::Days::new(1),
            None => chrono::NaiveDate::from_ymd_opt(2100, 1, 1).expect("a date"),
        };
        let mut found: HashMap<String, Mail> = HashMap::new();
        let mut total = None;
        loop {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let page = self.search_server(a, mailbox, &before_query(until), PAGE)?;
            total.get_or_insert(page.total);
            let full = page.mails.len() >= PAGE;
            let oldest = page.mails.iter().map(|m| m.date).filter(|&d| d > 0).min();
            for m in page.mails {
                found.entry(m.id.clone()).or_insert(m);
            }
            let Some(next) = full
                .then_some(oldest)
                .flatten()
                .and_then(day)
                .map(|d| d + chrono::Days::new(2))
            else {
                break;
            };
            // No progress: two days hold more than a page.
            if next >= until {
                break;
            }
            until = next;
        }
        let unlisted = total.unwrap_or(0).saturating_sub(found.len());
        for m in cached {
            found.entry(m.id.clone()).or_insert(m);
        }
        let mails = found
            .into_values()
            .filter(|m| !m.pending && before.is_none_or(|b| m.date < b))
            .collect();
        Ok((mails, unlisted))
    }

    /// Adds local messages to `mailbox` of `a` as imports are (IMAP
    /// APPEND, JMAP Email/import…), with their marks. With `remove`, each
    /// one added is deleted from its local folder. Starred adds starred
    /// mail to the inbox, All Mail to Archive.
    pub fn restore_from_local(
        &self,
        folder: &FolderPath,
        uniques: &[String],
        a: &Account,
        mailbox: &Mailbox,
        remove: bool,
        cancel: &AtomicBool,
    ) -> Result<LocalOutcome> {
        let (target, star) = match mailbox {
            Mailbox::Standard(Folder::Starred) => (Mailbox::Standard(Folder::Inbox), true),
            Mailbox::Standard(Folder::All) => (Mailbox::Standard(Folder::Archive), false),
            other => (other.clone(), false),
        };
        ensure!(
            !matches!(target, Mailbox::Standard(Folder::Drafts | Folder::Other)),
            t!("manage-archive-mail-cant-be-moved-into-this")
        );
        let dir = self.local_dir(folder)?;
        let mut outcome = LocalOutcome::default();
        let mut gone = Vec::new();
        let mut first_error = None;
        let mut found: Vec<Found> = locate(&dir, uniques).into_values().collect();
        found.sort_by(|x, y| x.unique.cmp(&y.unique));
        for f in found {
            if cancel.load(Ordering::Relaxed) {
                outcome.stopped = true;
                break;
            }
            let mut status = f.status();
            status.flagged |= star;
            status.deleted = false;
            let result = self
                .local_read(&f.path, super::archive::MAX_IMPORT as u64)
                .and_then(|(raw, _)| {
                    let item = Imported::from(MboxMessage {
                        raw: crlf(&raw),
                        received: None,
                        status: Some(status),
                    });
                    self.import_one(a, &target, &item)
                });
            match result {
                Ok(()) => {
                    outcome.done += 1;
                    if remove {
                        let _tree = tree();
                        match std::fs::remove_file(&f.path) {
                            Ok(()) => {
                                outcome.removed.push(f.unique.clone());
                                gone.push(f.unique);
                            }
                            Err(e) => {
                                first_error.get_or_insert(anyhow::Error::from(e).context(t!(
                                    "local-folders-couldnt-delete",
                                    path = f.path.display()
                                )));
                            }
                        }
                    }
                }
                Err(e) => {
                    outcome.skipped += 1;
                    first_error.get_or_insert(e);
                }
            }
        }
        self.store.update_local_index(&dir_key(&dir), &[], &gone)?;
        match first_error {
            Some(e) if outcome.done == 0 => Err(e),
            _ => Ok(outcome),
        }
    }

    /// Adds the messages in files (mbox, `.eml`, `.msg`, `.emlx`, Maildir
    /// and Apple Mail folders) to a local folder, with the marks the files
    /// give them.
    /// A message whose Message-ID the folder has already is counted as
    /// there already, not added again, so importing the same files twice
    /// (or again after an interruption) duplicates nothing.
    pub fn import_into_local(
        &self,
        paths: &[PathBuf],
        to: &FolderPath,
        cancel: &AtomicBool,
    ) -> Result<LocalOutcome> {
        let mut unread_files: Option<anyhow::Error> = None;
        let mut too_large = 0;
        let done = self.import_feed_into_local(to, cancel, &mut |add| {
            for path in paths {
                match read_mail_path(path, add) {
                    Ok(n) => too_large += n,
                    Err(e) if cancel.load(Ordering::Relaxed) => return Err(e),
                    Err(e) => {
                        unread_files.get_or_insert(e);
                    }
                }
            }
            Ok(())
        })?;
        let mut outcome = done.outcome;
        outcome.skipped += too_large;
        match done.read_error.or(done.first_error).or(unread_files) {
            Some(e) if outcome.done == 0 && outcome.already == 0 && !outcome.stopped => Err(e),
            _ => Ok(outcome),
        }
    }

    /// Delivers the messages `feed` hands over (`None` for one left out)
    /// into the local folder `to`, with the marks the files give them
    /// (read where they say nothing). One whose Message-ID the folder has
    /// already, or that came earlier in this import, is counted as there
    /// already instead. Each message delivered is indexed as it's written,
    /// so listing the folder needn't read it again; rows are written and
    /// the folder's `cur` synced every `CHUNK` messages rather than for
    /// each (a crash loses at most those renames, and importing again
    /// brings them back without duplicating the rest). A stop asked for
    /// through `cancel` ends it early (`stopped`), and an error reading the
    /// files ends it (`read_error`), as does a message that couldn't be
    /// written (`first_error`), each with what was done kept.
    pub(crate) fn import_feed_into_local(
        &self,
        to: &FolderPath,
        cancel: &AtomicBool,
        feed: &mut super::archive::Feed<'_>,
    ) -> Result<FeedImport> {
        let dir = self.local_dir(to)?;
        let key = dir_key(&dir);
        let cur = dir.join("cur");
        // What the folder has already, by Message-ID.
        let mut kept = self.local_message_ids(to)?;
        let reader = reader_account();
        let mut done = FeedImport::default();
        let mut rows: Vec<LocalIndexRow> = Vec::new();
        // Delivered since `cur` was last synced.
        let mut unsynced = 0usize;
        let flush = |rows: &mut Vec<LocalIndexRow>, unsynced: &mut usize| -> Result<()> {
            if *unsynced > 0 {
                sync_dir(&cur);
                *unsynced = 0;
            }
            let taken = std::mem::take(rows);
            self.store.update_local_index(&key, &taken, &[])
        };
        let mut add = |found: Option<MboxMessage>| -> Result<()> {
            if cancel.load(Ordering::Relaxed) {
                bail!(t!("manage-archive-the-import-was-stopped"));
            }
            // A file couldn't be written: nothing more is tried.
            if let Some(e) = &done.first_error {
                bail!("{e:#}");
            }
            let Some(found) = found else {
                done.outcome.skipped += 1;
                return Ok(());
            };
            if found.raw.is_empty() || found.raw.len() > super::archive::MAX_IMPORT {
                done.outcome.skipped += 1;
                return Ok(());
            }
            // Its headers parsed once: whether it's a message, and its
            // Message-ID, as `header_message_id` reads it.
            let message_id: String = {
                use mailparse::MailHeaderMap as _;
                let Ok((headers, _)) = mailparse::parse_headers(&found.raw) else {
                    done.outcome.skipped += 1;
                    return Ok(());
                };
                headers
                    .get_first_value("Message-ID")
                    .map(|v| v.trim().chars().take(998).collect())
                    .unwrap_or_default()
            };
            if !message_id.is_empty() && kept.contains(&message_id) {
                done.outcome.already += 1;
                return Ok(());
            }
            let status = found
                .status
                .unwrap_or_else(|| super::archive::MboxStatus::of(&found.raw));
            let flags = maildir::flags(
                !status.known || status.read,
                status.flagged,
                status.answered,
                status.draft,
            );
            let written = {
                let _tree = tree();
                self.local_deliver_with(&dir, &found.raw, &flags, false, false)
            };
            let (unique, path, sealed) = match written {
                Ok(written) => written,
                // A file that can't be written (the disk full, the
                // location gone) ends it: the rest would fail as well.
                Err(e) => {
                    done.outcome.skipped += 1;
                    let said = format!("{e:#}");
                    done.first_error = Some(e);
                    bail!(said);
                }
            };
            done.outcome.done += 1;
            unsynced += 1;
            if status.deleted {
                done.marked_deleted += 1;
            }
            // Summarized as listing would: from at most `SUMMARY_BYTES`.
            let head = &found.raw[..found.raw.len().min(SUMMARY_BYTES as usize)];
            let fallback = found
                .received
                .unwrap_or_else(|| chrono::Utc::now().timestamp());
            let (date, mut summary) =
                summary_of(head, found.raw.len() > head.len(), fallback, &reader);
            summary.message_id = message_id.clone();
            if let Ok(data) = self.row_data(&summary, sealed)
                && let Some(row) = row_for(&unique, &path, date, &data)
            {
                rows.push(row);
            }
            if !message_id.is_empty() {
                kept.insert(message_id);
            }
            if unsynced >= CHUNK {
                flush(&mut rows, &mut unsynced)?;
            }
            Ok(())
        };
        let fed = feed(&mut add);
        drop(add);
        // What was written is kept, however the files' reading ended.
        flush(&mut rows, &mut unsynced)?;
        match fed {
            Ok(()) => {}
            Err(_) if cancel.load(Ordering::Relaxed) => done.outcome.stopped = true,
            // Ended by a file that couldn't be written: said already.
            Err(_) if done.first_error.is_some() => {}
            Err(e) => done.read_error = Some(e),
        }
        Ok(done)
    }

    /// Writes a local folder's messages (not its folders') to `path` as
    /// one mbox file, oldest first. Returns how many were written.
    pub fn export_local(
        &self,
        folder: &FolderPath,
        path: &Path,
        cancel: &AtomicBool,
    ) -> Result<LocalOutcome> {
        let partial = path.with_extension(format!("{}.partial", uuid::Uuid::new_v4().simple()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(&partial)?;
        struct Partial<'a>(&'a Path, bool);
        impl Drop for Partial<'_> {
            fn drop(&mut self) {
                if !self.1 {
                    let _ = std::fs::remove_file(self.0);
                }
            }
        }
        let mut cleanup = Partial(&partial, false);
        let mut out = std::io::BufWriter::new(file);
        let outcome = self.write_local_mbox(folder, &mut out, cancel)?;
        out.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        std::fs::rename(&partial, path)?;
        cleanup.1 = true;
        Ok(outcome)
    }

    /// Writes a local folder's messages (not its folders') to `out` in mbox
    /// form, oldest first: `export_local`, and full archives
    /// (`backup::profile_archive`).
    pub(crate) fn write_local_mbox(
        &self,
        folder: &FolderPath,
        mut out: &mut dyn std::io::Write,
        cancel: &AtomicBool,
    ) -> Result<LocalOutcome> {
        let dir = self.local_dir(folder)?;
        let mut messages = self.local_messages(folder)?;
        messages.sort_by_key(|m| m.date);
        let mut outcome = LocalOutcome::default();
        let uniques: Vec<String> = messages.iter().map(|m| m.unique.clone()).collect();
        let found = locate(&dir, &uniques);
        for m in &messages {
            if cancel.load(Ordering::Relaxed) {
                bail!(t!("manage-archive-the-export-was-stopped"));
            }
            let raw = found
                .get(&m.unique)
                .context("gone")
                .and_then(|f| self.local_read(&f.path, crate::manage::store::MAX_SOURCE))
                .map(|(raw, _)| raw);
            match raw {
                Ok(raw) => {
                    write_mbox_message(&mut out, &crlf(&raw), &m.summary.from, m.date)?;
                    outcome.done += 1;
                }
                Err(_) => outcome.skipped += 1,
            }
        }
        Ok(outcome)
    }
}

/// The folders directly inside `dir`: (name, directory), by name (case
/// aside). Maildir's own directories, hidden ones, links and names that
/// couldn't be made here are passed over.
fn children(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            (check_name(&name).ok()? == name).then(|| (name, e.path()))
        })
        .take(MAX_FOLDERS)
        .collect();
    out.sort_by(|a, b| {
        a.0.to_lowercase()
            .cmp(&b.0.to_lowercase())
            .then_with(|| a.0.cmp(&b.0))
    });
    out
}

/// Whether `dir` may become the tree's root: it's marked as one already,
/// or holds nothing but hidden files and Maildir folders (an empty folder,
/// or a Maildir tree another app keeps). A folder of documents is refused.
fn holds_only_mail(dir: &Path) -> bool {
    if dir.join(MARKER).is_file() {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().all(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            return true;
        }
        e.file_type().is_ok_and(|t| t.is_dir()) && maildir_like(&e.path(), MAX_DEPTH)
    })
}

/// Whether `dir` is a Maildir folder (`cur` and `new`) or holds only
/// such folders and Maildir's own files.
fn maildir_like(dir: &Path, depth: usize) -> bool {
    if super::mail_files::is_maildir(dir) {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut any = false;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if !e.file_type().is_ok_and(|t| t.is_dir()) || !maildir_like(&e.path(), depth - 1) {
            return false;
        }
        any = true;
    }
    any
}

/// Whether a folder beside `dir` has its name but for case: such a name
/// is the same folder where the file system ignores case (macOS, Windows),
/// and two folders apart elsewhere would confuse any copy of the tree.
fn name_taken(dir: &Path) -> bool {
    let (Some(parent), Some(name)) = (dir.parent(), dir.file_name()) else {
        return false;
    };
    let name = name.to_string_lossy().to_lowercase();
    children(parent)
        .iter()
        .any(|(other, _)| other.to_lowercase() == name)
}

/// How many levels of folders lie below `dir`, counting at most `limit`.
fn depth_below(dir: &Path, limit: usize) -> usize {
    if limit == 0 {
        return 0;
    }
    children(dir)
        .iter()
        .map(|(_, d)| 1 + depth_below(d, limit - 1))
        .max()
        .unwrap_or(0)
}

/// How many messages `dir` and its folders hold.
fn count_below(dir: &Path) -> usize {
    let mut count = 0;
    let mut stack = vec![(dir.to_path_buf(), 0)];
    let mut seen = 0;
    while let Some((d, depth)) = stack.pop() {
        seen += 1;
        if seen > MAX_FOLDERS {
            break;
        }
        count += files(&d).len();
        if depth < MAX_DEPTH {
            stack.extend(children(&d).into_iter().map(|(_, c)| (c, depth + 1)));
        }
    }
    count
}

#[cfg(test)]
#[path = "local_folders_tests.rs"]
mod tests;
