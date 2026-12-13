//! Extensions: programs a rule (`RuleAction::RunExtension`) or a message's
//! menu hands a message to, as typed JSON over standard input and output,
//! so issue trackers, note apps (Obsidian, Logseq) and CRMs connect to
//! Picacho without shell scripts gluing a command's environment together.
//!
//! An extension is a folder in the data directory's `extensions/` (its
//! name is the extension's id) holding `extension.json`, its manifest:
//!
//! ```json
//! {
//!   "protocol": 1,
//!   "name": "Send to Logseq",
//!   "description": "Adds the message to today's journal.",
//!   "command": ["python3", "./logseq.py"],
//!   "read": ["text"],
//!   "write": ["label", "note"],
//!   "timeout": 30,
//!   "network": false,
//!   "writes_to": ["~/Notes/Logseq"]
//! }
//! ```
//!
//! `command` is the program and its arguments, run without a shell (a
//! path starting `./` is inside the extension's folder and must stay
//! there). `read` is what it's given besides the message's envelope (who,
//! to whom, subject, date, folder, marks): `text` (its readable text) and
//! `source` (the whole message). `write` is what its answer may do to the
//! message: `mark` (read or unread), `star`, `label` (add a label or
//! keyword) and `note` (add to the message's note). Nothing else is ever
//! done with what it answers.
//!
//! `network` says it may use the network (off unless it says), and
//! `writes_to` names folders it may write to besides its own `data/` (a
//! note app's vault): each must be there, and never Picacho's data folder
//! nor one holding it.
//!
//! The request (one JSON object, `Request`) is written to its input,
//! which is then closed; it answers with one JSON object (`Reply`) on its
//! output: `{"actions": [{"type": "label", "name": "Ticket 42"}, {"type":
//! "note", "text": "Filed as https://…/42"}], "log": "Filed as #42"}`.
//! An answer it isn't allowed, or doesn't parse, is left out and counted.
//! A status other than 0 is a failure, its error output's first line the
//! reason.
//!
//! What confines it:
//! - It runs only once allowed on this computer (Settings → Rules &
//!   Layout's Extensions, or saving a rule that runs it here): allowing
//!   remembers a digest of its id, program, arguments and permissions
//!   (`APPROVED_PREFERENCE`, never shared nor backed up), so an extension
//!   whose manifest changes what it runs or may do asks again. Rules come
//!   from other computers (Settings Sync, backups), extensions never do:
//!   a rule naming one runs it only where it's installed and allowed.
//! - Its environment is emptied but for a few variables programs need to
//!   start (`KEPT_ENVIRONMENT`), so nothing of Picacho's (tokens, proxies)
//!   reaches it; it starts in its own `data/` folder (`PICACHO_EXTENSION_DATA`),
//!   its own temporary folder.
//! - It's given only what `read` allows, each part bounded (`MAX_TEXT`,
//!   `MAX_SOURCE`); its answer is read up to `MAX_OUTPUT` (past it, it's
//!   stopped), its error output up to `MAX_ERRORS`, and it runs `timeout`
//!   seconds at most (`MAX_TIMEOUT`).
//! - On Unix it runs in a process group of its own, on Windows in a job,
//!   stopped whole when it runs too long; on Linux it can't gain
//!   privileges (`no_new_privs`) and writes no core dumps.
//! - Where the system can (`confine`: Landlock on Linux, Seatbelt on
//!   macOS), it writes only in its `data/` folder and the folders its
//!   manifest names (`writes_to`, never Picacho's data folder), and uses
//!   the network only if its manifest says `network`.
use crate::manage::{
    backend::{Backend, Change, message_notes},
    model::{Account, Mail},
    store::Store,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Whether extensions run on this system: as commands, not on phones.
pub const AVAILABLE: bool = super::commands::AVAILABLE;
/// The data directory's folder holding extensions, one folder each.
pub const DIR: &str = "extensions";
/// An extension's manifest, in its folder.
pub const MANIFEST: &str = "extension.json";
/// The protocol this Picacho speaks (`Request::protocol`), and the only
/// one a manifest may name.
pub const PROTOCOL: u32 = 1;
/// The preference holding the extensions allowed on this computer (a JSON
/// list of `id:digest`). Never shared (`settings_sync`) nor backed up.
pub const APPROVED_PREFERENCE: &str = "rule_extensions";
/// The most extensions listed.
const MAX_EXTENSIONS: usize = 64;
/// The most extensions remembered as allowed.
const MAX_APPROVED: usize = 256;
/// The largest manifest read.
const MAX_MANIFEST: u64 = 64 << 10;
/// The longest id (the folder's name).
pub const MAX_ID: usize = 64;
/// The longest name and description a manifest gives.
const MAX_NAME: usize = 120;
const MAX_DESCRIPTION: usize = 1000;
/// The most words in a command, and the longest word.
const MAX_ARGS: usize = 64;
const MAX_ARG: usize = 4096;
/// The most text given to an extension, in bytes.
pub const MAX_TEXT: usize = 1 << 20;
/// The largest source given to an extension (before base64).
pub const MAX_SOURCE: usize = super::commands::MAX_INPUT;
/// The most an extension's answer may be.
const MAX_OUTPUT: usize = 256 << 10;
/// The most of its error output kept.
const MAX_ERRORS: usize = 4 << 10;
/// The most of its error output read past that (and discarded) so it
/// doesn't block writing it; past this it blocks until stopped.
const MAX_DISCARDED: u64 = 16 << 20;
/// The most actions an answer may hold.
const MAX_ACTIONS: usize = 32;
/// The longest label an answer may add.
const MAX_LABEL: usize = 256;
/// The longest line an answer's `log` is shown with.
const MAX_LOG: usize = 300;
/// How long an extension runs when its manifest doesn't say, and at most.
const DEFAULT_TIMEOUT: u64 = 30;
pub const MAX_TIMEOUT: u64 = 120;
/// How many extensions run at once for one check's mail.
const PARALLEL: usize = 4;
/// How long the output is waited for once an extension ended (a program it
/// started may hold it open).
const DRAIN: Duration = Duration::from_secs(2);
/// The variables of Picacho's environment an extension keeps: what
/// programs and interpreters need to start, find their own files and
/// write text.
const KEPT_ENVIRONMENT: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TZ",
    // Windows: needed by nearly every program to start.
    "SystemRoot",
    "SYSTEMROOT",
    "windir",
    "PATHEXT",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "COMSPEC",
];

/// What an extension may be given besides the message's envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Read {
    /// The message's readable text (plain, or its HTML's text).
    Text,
    /// The whole message as delivered (RFC 5322), base64.
    Source,
}

/// What an extension's answer may do to the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Write {
    /// Mark it read or unread.
    Mark,
    /// Star it or not.
    Star,
    /// Add a label (Gmail) or keyword.
    Label,
    /// Add to its note.
    Note,
}

/// `extension.json` as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestFile {
    protocol: u32,
    name: String,
    #[serde(default)]
    description: String,
    command: Vec<String>,
    #[serde(default)]
    read: Vec<Read>,
    #[serde(default)]
    write: Vec<Write>,
    #[serde(default)]
    timeout: Option<u64>,
    #[serde(default)]
    network: bool,
    #[serde(default)]
    writes_to: Vec<String>,
}

/// The most folders an extension may write to besides its own.
const MAX_WRITES_TO: usize = 16;

/// An extension installed, its manifest checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extension {
    /// Its folder's name.
    pub id: String,
    pub name: String,
    pub description: String,
    /// Its folder.
    pub dir: PathBuf,
    program: PathBuf,
    args: Vec<String>,
    /// What it's given and may do, each once, in order.
    pub read: Vec<Read>,
    pub write: Vec<Write>,
    pub timeout: Duration,
    /// It may use the network (where it's confined, `confine`).
    pub network: bool,
    /// Folders it may write to besides its own `data/` (resolved, each a
    /// directory outside Picacho's data folder).
    pub writes_to: Vec<PathBuf>,
}

impl Extension {
    /// What it's remembered by when allowed: its id, program, arguments,
    /// permissions and time allowed.
    fn digest(&self) -> String {
        use sha2::Digest as _;
        let described = serde_json::json!({
            "id": self.id,
            "program": self.program.to_string_lossy(),
            "args": self.args,
            "read": self.read,
            "write": self.write,
            "timeout": self.timeout.as_secs(),
            "network": self.network,
            "writes_to": self.writes_to.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>(),
        });
        let hash = sha2::Sha256::digest(described.to_string().as_bytes());
        hash.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn approval(&self) -> String {
        format!("{}:{}", self.id, self.digest())
    }
    /// Whether it may do what `action` does.
    pub fn may(&self, action: &ReplyAction) -> bool {
        self.write.contains(&action.needs())
    }
}

/// Whether `id` may name an extension: 1 to `MAX_ID` lowercase ASCII
/// letters, digits, `-` and `_`, not starting with `-`.
pub fn check_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Where the extensions of the store at `data` (its data directory) are.
pub fn dir_in(data: &Path) -> PathBuf {
    data.join(DIR)
}

/// Where `store`'s extensions are.
pub fn dir_for(store: &Store) -> PathBuf {
    dir_in(&store.path)
}

/// Whether `path` is a directory itself, not a link to one.
fn real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// The extensions installed in `root` (`dir_for`), by name, and the
/// folders whose manifest couldn't be read with why. At most
/// `MAX_EXTENSIONS`; links and hidden folders are passed over.
pub fn installed(root: &Path) -> (Vec<Extension>, Vec<(String, String)>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return (found, problems);
    };
    let mut ids: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .take(MAX_EXTENSIONS * 4)
        .collect();
    ids.sort();
    for id in ids {
        if found.len() + problems.len() >= MAX_EXTENSIONS {
            break;
        }
        match find(root, &id) {
            Ok(e) => found.push(e),
            Err(e) => problems.push((id, format!("{e:#}"))),
        }
    }
    found.sort_by(|a: &Extension, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    (found, problems)
}

/// One line of `text`, at most `max` bytes, controls as spaces.
fn one_line(text: &str, max: usize) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        let c = if c.is_control() { ' ' } else { c };
        if out.len() + c.len_utf8() > max {
            break;
        }
        out.push(c);
    }
    out
}

/// The extension `id` installed in `root`, its manifest read and checked.
pub fn find(root: &Path, id: &str) -> Result<Extension> {
    ensure!(
        check_id(id),
        t!(
            "rule-effects-extension-not-installed",
            id = one_line(id, MAX_ID)
        )
    );
    let dir = root.join(id);
    ensure!(
        real_dir(root) && real_dir(&dir),
        t!("rule-effects-extension-not-installed", id = id)
    );
    let manifest = dir.join(MANIFEST);
    let bad = |why: String| anyhow!(t!("rule-effects-extension-manifest", id = id, why = why));
    let meta = std::fs::symlink_metadata(&manifest).map_err(|e| bad(e.to_string()))?;
    if !meta.is_file() || meta.len() > MAX_MANIFEST {
        return Err(bad(MANIFEST.to_owned()));
    }
    let mut text = Vec::new();
    std::fs::File::open(&manifest)
        .and_then(|f| f.take(MAX_MANIFEST + 1).read_to_end(&mut text))
        .map_err(|e| bad(e.to_string()))?;
    if text.len() as u64 > MAX_MANIFEST {
        return Err(bad(MANIFEST.to_owned()));
    }
    let file: ManifestFile = serde_json::from_slice(&text).map_err(|e| bad(e.to_string()))?;
    if file.protocol != PROTOCOL {
        return Err(bad(format!("protocol {}", file.protocol)));
    }
    let name = one_line(&file.name, MAX_NAME);
    if name.is_empty() {
        return Err(bad("name".into()));
    }
    if file.command.is_empty()
        || file.command.len() > MAX_ARGS
        || file
            .command
            .iter()
            .any(|w| w.len() > MAX_ARG || w.contains('\0'))
        || file.command[0].trim().is_empty()
    {
        return Err(bad("command".into()));
    }
    let program = program_path(&dir, &file.command[0]).map_err(|e| bad(format!("{e:#}")))?;
    let mut read = file.read;
    read.sort();
    read.dedup();
    let mut write = file.write;
    write.sort();
    write.dedup();
    let timeout = file
        .timeout
        .unwrap_or(DEFAULT_TIMEOUT)
        .clamp(1, MAX_TIMEOUT);
    if file.writes_to.len() > MAX_WRITES_TO {
        return Err(bad("writes_to".into()));
    }
    // The data folder the extensions are in (`dir_in`).
    let data = root.parent().unwrap_or(root);
    let mut writes_to = Vec::with_capacity(file.writes_to.len());
    for written in &file.writes_to {
        writes_to.push(writable_path(written, data).map_err(|e| bad(format!("{e:#}")))?);
    }
    writes_to.sort();
    writes_to.dedup();
    Ok(Extension {
        id: id.to_owned(),
        name,
        description: one_line(&file.description, MAX_DESCRIPTION),
        dir,
        program,
        args: file.command[1..].to_vec(),
        read,
        write,
        timeout: Duration::from_secs(timeout),
        network: file.network,
        writes_to,
    })
}

/// A folder `written` (absolute, or `~/…` in the home folder) an
/// extension may write to: there, a directory, never a whole disk, and
/// neither inside Picacho's data folder `data` nor holding it (an
/// extension mustn't change Picacho's database or keys).
fn writable_path(written: &str, data: &Path) -> Result<PathBuf> {
    let expanded = match written.strip_prefix("~/") {
        Some(rest) => std::env::var_os("HOME")
            .map(PathBuf::from)
            .with_context(|| format!("{written}: no home folder"))?
            .join(rest),
        None => PathBuf::from(written),
    };
    ensure!(
        expanded.is_absolute()
            && !expanded
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir)),
        "{written} isn't a full path"
    );
    let path =
        std::fs::canonicalize(&expanded).with_context(|| format!("{written} isn't there"))?;
    ensure!(path.is_dir(), "{written} isn't a folder");
    ensure!(path.parent().is_some(), "{written} is a whole disk");
    let data = std::fs::canonicalize(data).unwrap_or_else(|_| data.to_path_buf());
    ensure!(
        !path.starts_with(&data) && !data.starts_with(&path),
        "{written} overlaps Picacho's data folder"
    );
    Ok(path)
}

/// The program `word` names for the extension in `dir`: a path relative
/// to its folder (`./run.py`, `bin/run`), which must stay inside it and be
/// a file there; an absolute path; or a bare name, found on `PATH` when
/// run.
fn program_path(dir: &Path, word: &str) -> Result<PathBuf> {
    let path = Path::new(word);
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    // Never an option's look: it would be taken as one by what runs it
    // (`sandbox-exec`'s `-p` replacing its profile).
    ensure!(!word.starts_with('-'), "{word} isn't a program");
    let relative = word.contains('/') || word.contains(std::path::MAIN_SEPARATOR);
    if !relative {
        return Ok(path.to_path_buf());
    }
    let inside = std::fs::canonicalize(dir)?;
    let program = std::fs::canonicalize(dir.join(path))
        .with_context(|| format!("{word} isn't in the extension's folder"))?;
    ensure!(
        program.starts_with(&inside) && program.is_file(),
        "{word} isn't in the extension's folder"
    );
    Ok(program)
}

fn load(store: &Store) -> Vec<String> {
    store
        .preference(APPROVED_PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(store: &Store, approved: &[String]) {
    if let Ok(json) = serde_json::to_string(approved)
        && let Err(e) = store.set_preference(APPROVED_PREFERENCE, &json)
    {
        eprintln!("Picacho: couldn't keep the extensions allowed: {e:#}");
    }
}

/// Whether `e`, as its manifest says now, was allowed on this computer.
pub fn approved(store: &Store, e: &Extension) -> bool {
    load(store).contains(&e.approval())
}

/// Allows the extensions `ids` installed now, as their manifests say;
/// earlier allowances of the same extensions are replaced.
pub fn approve<'a>(store: &Store, ids: impl IntoIterator<Item = &'a str>) {
    let root = dir_for(store);
    let mut approved = load(store);
    let before = approved.clone();
    for id in ids {
        let Ok(e) = find(&root, id) else {
            continue;
        };
        let prefix = format!("{}:", e.id);
        approved.retain(|a| !a.starts_with(&prefix));
        approved.push(e.approval());
    }
    if approved.len() > MAX_APPROVED {
        let extra = approved.len() - MAX_APPROVED;
        approved.drain(..extra);
    }
    if approved != before {
        save(store, &approved);
    }
}

/// Stops allowing the extension `id` on this computer.
pub fn revoke(store: &Store, id: &str) {
    let prefix = format!("{id}:");
    let mut approved = load(store);
    let before = approved.len();
    approved.retain(|a| !a.starts_with(&prefix));
    if approved.len() != before {
        save(store, &approved);
    }
}

/// What starts an extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    /// A rule, as mail arrived or was sent.
    Rule,
    /// The person, from a message's menu.
    Menu,
}

/// The account a message is in, as an extension is told.
#[derive(Debug, Serialize)]
pub struct AccountInfo {
    pub id: String,
    pub email: String,
}

/// The message's envelope, as an extension is told.
#[derive(Debug, Serialize)]
pub struct MessageInfo {
    pub id: String,
    pub message_id: String,
    pub from: String,
    pub sender: String,
    pub to: String,
    pub cc: String,
    pub reply_to: String,
    pub subject: String,
    /// RFC 3339; empty when unknown.
    pub date: String,
    pub folder: String,
    pub size: u32,
    pub unread: bool,
    pub starred: bool,
    pub answered: bool,
    pub labels: Vec<String>,
    pub has_attachments: bool,
    pub thread_id: String,
}

/// What an extension is handed on its input.
#[derive(Debug, Serialize)]
pub struct Request {
    pub protocol: u32,
    pub event: &'static str,
    pub trigger: Trigger,
    /// `incoming` (arrived, or already here) or `sent`.
    pub direction: &'static str,
    /// The rule's name, when a named rule started it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub account: AccountInfo,
    pub message: MessageInfo,
    /// What `write` lets the answer do, so the extension needn't guess.
    pub may: Vec<Write>,
    /// With `read: text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// With `read: source`: the message as delivered, base64.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// `s` cut at a character boundary at most `max` bytes in.
fn bounded(s: &str, max: usize) -> String {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_owned()
}

/// `m`'s envelope as extensions and plugins are told it, each part bounded.
pub fn envelope(m: &Mail) -> MessageInfo {
    let date = chrono::DateTime::from_timestamp(m.date, 0)
        .filter(|_| m.date > 0)
        .map(|d| d.to_rfc3339())
        .unwrap_or_default();
    MessageInfo {
        id: m.id.clone(),
        message_id: bounded(m.message_id.trim(), 998),
        from: bounded(&m.from, 2048),
        sender: bounded(&m.sender, 2048),
        to: bounded(&m.to, 16 << 10),
        cc: bounded(m.cc(), 16 << 10),
        reply_to: bounded(&m.reply_to, 2048),
        subject: bounded(&m.subject, 4096),
        date,
        folder: m.folder.key().to_owned(),
        size: m.size,
        unread: m.unread,
        starred: m.starred,
        answered: m.answered,
        labels: m.labels().iter().take(256).map(|l| l.to_string()).collect(),
        has_attachments: m.has_attachments,
        thread_id: bounded(m.thread_id(), 998),
    }
}

/// A request for `m` of `a`, given `text` and `source` only where `e` may
/// read them (each bounded: text cut at `MAX_TEXT`, a larger source left
/// out).
#[allow(clippy::too_many_arguments)]
pub fn request(
    e: &Extension,
    a: &Account,
    m: &Mail,
    trigger: Trigger,
    direction: &'static str,
    rule: Option<&str>,
    text: Option<&str>,
    source: Option<&[u8]>,
) -> Request {
    use base64::Engine as _;
    Request {
        protocol: PROTOCOL,
        event: "message",
        trigger,
        direction,
        rule: rule
            .map(|r| one_line(r, MAX_NAME))
            .filter(|r| !r.is_empty()),
        account: AccountInfo {
            id: a.id.clone(),
            email: a.email.clone(),
        },
        message: envelope(m),
        may: e.write.clone(),
        text: text
            .filter(|_| e.read.contains(&Read::Text))
            .map(|t| bounded(t, MAX_TEXT)),
        source: source
            .filter(|s| e.read.contains(&Read::Source) && s.len() <= MAX_SOURCE)
            .map(|s| base64::engine::general_purpose::STANDARD.encode(s)),
    }
}

/// One thing an extension's answer asks done to the message.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReplyAction {
    MarkRead,
    MarkUnread,
    Star,
    Unstar,
    /// Adds a label (Gmail) or keyword.
    Label {
        name: String,
    },
    /// Adds to the message's note.
    Note {
        text: String,
    },
}

impl ReplyAction {
    /// The permission it needs.
    pub fn needs(&self) -> Write {
        match self {
            Self::MarkRead | Self::MarkUnread => Write::Mark,
            Self::Star | Self::Unstar => Write::Star,
            Self::Label { .. } => Write::Label,
            Self::Note { .. } => Write::Note,
        }
    }
    /// The change it makes on the server, if it's one.
    pub fn change(&self) -> Option<Change> {
        Some(match self {
            Self::MarkRead => Change::Read(true),
            Self::MarkUnread => Change::Read(false),
            Self::Star => Change::Star(true),
            Self::Unstar => Change::Star(false),
            Self::Label { name } => Change::Label(name.clone(), true),
            Self::Note { .. } => return None,
        })
    }
    /// It as it may be done, checked: a label of one line, not empty, at
    /// most `MAX_LABEL` bytes; a note as notes are kept (`clean_note`).
    pub fn checked(self) -> Option<Self> {
        match self {
            Self::Label { name } => {
                let name = name.trim();
                (!name.is_empty() && name.len() <= MAX_LABEL && !name.chars().any(char::is_control))
                    .then(|| Self::Label {
                        name: name.to_owned(),
                    })
            }
            Self::Note { text } => message_notes::clean_note(&text)
                .ok()
                .flatten()
                .map(|text| Self::Note { text }),
            other => Some(other),
        }
    }
}

/// An extension's answer as written.
#[derive(Deserialize)]
struct ReplyFile {
    #[serde(default)]
    protocol: Option<u32>,
    #[serde(default)]
    actions: Vec<serde_json::Value>,
    #[serde(default)]
    log: Option<String>,
}

/// An extension's answer, checked against what it may do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub actions: Vec<ReplyAction>,
    /// Actions left out: not allowed, not understood, or past
    /// `MAX_ACTIONS`.
    pub refused: usize,
    /// What it says it did, one line.
    pub log: Option<String>,
}

impl Reply {
    /// The server's changes it asks for, in order.
    pub fn changes(&self) -> Vec<Change> {
        self.actions
            .iter()
            .filter_map(ReplyAction::change)
            .collect()
    }
    /// The notes it adds.
    pub fn notes(&self) -> Vec<String> {
        self.actions
            .iter()
            .filter_map(|a| match a {
                ReplyAction::Note { text } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }
}

/// `output` (an extension's whole answer) read as `e` may have it: empty
/// for no actions, else one JSON object of `protocol` 1 (or none).
pub fn parse_reply(e: &Extension, output: &[u8]) -> Result<Reply> {
    let text = std::str::from_utf8(output).map_err(|_| {
        anyhow!(t!(
            "rule-effects-extension-bad-answer",
            name = e.name.clone()
        ))
    })?;
    if text.trim().is_empty() {
        return Ok(Reply::default());
    }
    let file: ReplyFile = serde_json::from_str(text.trim()).map_err(|_| {
        anyhow!(t!(
            "rule-effects-extension-bad-answer",
            name = e.name.clone()
        ))
    })?;
    ensure!(
        file.protocol.is_none_or(|p| p == PROTOCOL),
        t!("rule-effects-extension-bad-answer", name = e.name.clone())
    );
    let mut reply = Reply {
        log: file
            .log
            .map(|l| one_line(&l, MAX_LOG))
            .filter(|l| !l.is_empty()),
        ..Reply::default()
    };
    for (i, value) in file.actions.into_iter().enumerate() {
        let action = (i < MAX_ACTIONS)
            .then(|| serde_json::from_value::<ReplyAction>(value).ok())
            .flatten()
            .and_then(ReplyAction::checked)
            .filter(|a| e.may(a));
        match action {
            Some(a) if !reply.actions.contains(&a) => reply.actions.push(a),
            Some(_) => {}
            None => reply.refused += 1,
        }
    }
    Ok(reply)
}

/// The environment `e` runs with: `KEPT_ENVIRONMENT`'s variables as they
/// are here, its data folder and the protocol.
fn environment(e: &Extension, data: &Path) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = KEPT_ENVIRONMENT
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
        .collect();
    let data = data.to_string_lossy().into_owned();
    for k in ["TMPDIR", "TEMP", "TMP", "PICACHO_EXTENSION_DATA"] {
        env.push((k.to_owned(), data.clone()));
    }
    env.push(("PICACHO_EXTENSION_ID".to_owned(), e.id.clone()));
    env.push((
        "PICACHO_EXTENSION_PROTOCOL".to_owned(),
        PROTOCOL.to_string(),
    ));
    env
}

/// Reads at most `max` bytes of `from`, then (with `drain`) discards up to
/// `MAX_DISCARDED` more so the writer doesn't block; whether there was
/// more.
fn read_bounded(mut from: impl std::io::Read, max: usize, drain: bool) -> (Vec<u8>, bool) {
    let mut out = Vec::new();
    let _ = (&mut from).take(max as u64 + 1).read_to_end(&mut out);
    let more = out.len() > max;
    out.truncate(max);
    if more && drain {
        let _ = std::io::copy(&mut from.take(MAX_DISCARDED), &mut std::io::sink());
    }
    (out, more)
}

/// Why an extension didn't run at all: its program couldn't be started
/// (missing, not executable). Carried as the error's context, so a rule
/// can tell it from a run that failed.
#[derive(Debug)]
pub struct NotStarted(pub String);

impl std::fmt::Display for NotStarted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The job holding an extension's processes, on Windows.
#[cfg(windows)]
type Group = Option<confine::job::Job>;
#[cfg(not(windows))]
type Group = ();

/// Stops `child` and what it started: on Unix the process group it leads,
/// on Windows its job.
fn stop(child: &mut std::process::Child, group: &Group) {
    #[cfg(windows)]
    if let Some(job) = group {
        job.terminate();
    }
    #[cfg(not(windows))]
    let () = group;
    #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos"))]
    if let Ok(pid) = i32::try_from(child.id()) {
        // SAFETY: kill(2) with a negative pid signals the process group the
        // child leads (`process_group(0)`); it touches no memory.
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Runs `e` with `request` on its input to its end (or its timeout, when
/// it's stopped), and reads its answer. The request is dropped once
/// written out as JSON, so a large source isn't held twice while it runs.
pub fn run(e: &Extension, request: Request) -> Result<Reply> {
    ensure!(AVAILABLE, t!("manage-organize-commands-arent-run-here"));
    let input = serde_json::to_vec(&request)?;
    drop(request);
    let output = run_raw(e, input, e.timeout)?;
    parse_reply(e, &output)
}

/// Runs `e` with `input`, at most `timeout`; its output when it ended
/// with status 0.
fn run_raw(e: &Extension, input: Vec<u8>, timeout: Duration) -> Result<Vec<u8>> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    let data = e.dir.join("data");
    if !real_dir(&data) {
        crate::manage::paths::create_private(&data)
            .with_context(|| t!("rule-effects-extension-didnt-start", name = e.name.clone()))?;
    }
    let writable = confine::writable(&data, &e.writes_to);
    // On macOS, run through `sandbox-exec` with its profile where it's
    // there (`confine`).
    #[cfg(target_os = "macos")]
    let mut command = if confine::available().files {
        let mut c = Command::new(confine::seatbelt::SANDBOX_EXEC);
        // `--`: the program, whatever its name, isn't one of
        // `sandbox-exec`'s options (another `-p` would replace the profile).
        c.arg("-p")
            .arg(confine::seatbelt::profile(&writable, e.network))
            .arg("--")
            .arg(&e.program);
        c
    } else {
        Command::new(&e.program)
    };
    #[cfg(not(target_os = "macos"))]
    let mut command = Command::new(&e.program);
    command
        .args(&e.args)
        .current_dir(&data)
        .env_clear()
        .envs(environment(e, &data))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }
    // Landlock's rules, made here; the child restricts itself to them
    // (held until it has started).
    #[cfg(target_os = "linux")]
    let ruleset = confine::landlock::ruleset(&writable, e.network).with_context(|| {
        NotStarted(t!(
            "rule-effects-extension-didnt-start",
            name = e.name.clone()
        ))
    })?;
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt as _;
        let ruleset_fd = ruleset.as_ref().map(confine::landlock::Ruleset::raw);
        // SAFETY: runs in the child between fork and exec, calling only
        // prctl(2), setrlimit(2) and landlock_restrict_self(2), which are
        // async-signal-safe and touch no memory shared with the parent.
        unsafe {
            command.pre_exec(move || {
                if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                let none = libc::rlimit {
                    rlim_cur: 0,
                    rlim_max: 0,
                };
                libc::setrlimit(libc::RLIMIT_CORE, &none);
                // Made, it must hold: never run unconfined by mistake.
                if let Some(fd) = ruleset_fd {
                    confine::landlock::restrict_self(fd)?;
                }
                Ok(())
            });
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = &writable;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().with_context(|| {
        NotStarted(t!(
            "rule-effects-extension-didnt-start",
            name = e.name.clone()
        ))
    })?;
    #[cfg(target_os = "linux")]
    drop(ruleset);
    #[cfg(windows)]
    let group: Group = {
        use std::os::windows::io::AsRawHandle as _;
        confine::job::Job::holding(child.as_raw_handle())
    };
    #[cfg(not(windows))]
    let group: Group = ();
    // Its input, output and errors each on a thread of their own: an
    // extension that doesn't read its input, or writes much, mustn't hold
    // this one up.
    if let Some(mut stdin) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
    }
    let (out_tx, out_rx) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        std::thread::spawn(move || {
            let _ = out_tx.send(read_bounded(stdout, MAX_OUTPUT, false));
        });
    }
    let (err_tx, err_rx) = mpsc::channel();
    if let Some(stderr) = child.stderr.take() {
        std::thread::spawn(move || {
            let _ = err_tx.send(read_bounded(stderr, MAX_ERRORS, true).0);
        });
    }
    let deadline = std::time::Instant::now() + timeout;
    let mut output: Option<(Vec<u8>, bool)> = None;
    let status = loop {
        if output.is_none()
            && let Ok(read) = out_rx.try_recv()
        {
            // Too much said: stopped at once.
            if read.1 {
                stop(&mut child, &group);
                bail!(t!(
                    "rule-effects-extension-bad-answer",
                    name = e.name.clone()
                ));
            }
            output = Some(read);
        }
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if std::time::Instant::now() >= deadline {
            stop(&mut child, &group);
            bail!(t!(
                "rule-effects-extension-took-too-long",
                name = e.name.clone()
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let output = match output {
        Some(read) => read,
        // Its output may still be in the pipe, or held open by a program
        // it started: waited for a little, never forever.
        None => out_rx.recv_timeout(DRAIN).unwrap_or_default(),
    };
    if output.1 {
        bail!(t!(
            "rule-effects-extension-bad-answer",
            name = e.name.clone()
        ));
    }
    if !status.success() {
        let errors = err_rx.recv_timeout(DRAIN).unwrap_or_default();
        let detail = String::from_utf8_lossy(&errors)
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(|l| one_line(l, MAX_LOG))
            .unwrap_or_else(|| {
                status
                    .code()
                    .map_or_else(|| "a signal".to_owned(), |c| format!("status {c}"))
            });
        bail!(t!(
            "rule-effects-extension-failed",
            name = e.name.clone(),
            detail = detail
        ));
    }
    Ok(output.0)
}

/// The text `e` is given of `m`: the plain text, else the HTML's text, at
/// most `MAX_TEXT`; downloaded first where only headers are here.
pub fn text_of(backend: &Backend, a: &Account, m: &Mail) -> Option<String> {
    let read = backend.read(a, m).ok()?;
    match read.body.as_deref().filter(|b| !b.trim().is_empty()) {
        Some(body) => Some(body.to_owned()),
        None => read.html.as_deref().map(|html| {
            crate::manage::translate::text::html_text(html, MAX_TEXT, |_| {
                crate::manage::translate::text::Visit::Read
            })
        }),
    }
}

/// Hands `m` (of `a`) to `e`, with what it may read of it, and returns its
/// answer. `raw`: the message's source where the caller has it (mail just
/// sent), else it's read when `e` may have it.
#[allow(clippy::too_many_arguments)]
pub fn invoke(
    backend: &Backend,
    e: &Extension,
    a: &Account,
    m: &Mail,
    trigger: Trigger,
    direction: &'static str,
    rule: Option<&str>,
    raw: Option<&[u8]>,
) -> Result<Reply> {
    let text = e
        .read
        .contains(&Read::Text)
        .then(|| match raw {
            Some(raw) => crate::sync::mime::parse_message(raw, a, &m.id, m.folder, "", 0)
                .ok()
                .and_then(|p| {
                    p.body.into_option().or_else(|| {
                        p.html.map(|h| {
                            crate::manage::translate::text::html_text(&h, MAX_TEXT, |_| {
                                crate::manage::translate::text::Visit::Read
                            })
                        })
                    })
                }),
            None => text_of(backend, a, m),
        })
        .flatten();
    let source: Option<Vec<u8>> = if e.read.contains(&Read::Source) {
        match raw {
            Some(raw) => Some(raw.to_vec()),
            None => (m.size as usize <= MAX_SOURCE)
                .then(|| backend.original(a, m).ok())
                .flatten(),
        }
    } else {
        None
    };
    let request = request(
        e,
        a,
        m,
        trigger,
        direction,
        rule,
        text.as_deref(),
        source.as_deref(),
    );
    drop(source);
    run(e, request)
}

/// `note` added to `existing` (a message's note): after it, on a line of
/// its own, unless it's there already.
pub fn added_note(existing: Option<&str>, note: &str) -> String {
    match existing.map(str::trim).filter(|e| !e.is_empty()) {
        Some(e) if e.contains(note) => e.to_owned(),
        Some(e) => format!("{e}\n\n{note}"),
        None => note.to_owned(),
    }
}

/// Adds `notes` to `m`'s note (`set_message_note`, shared as notes are).
pub fn add_notes(backend: &Backend, a: &Account, m: &Mail, notes: &[String]) -> Result<()> {
    if notes.is_empty() {
        return Ok(());
    }
    let mut note = backend.message_note(a, m)?;
    for n in notes {
        note = Some(added_note(note.as_deref(), n));
    }
    backend.set_message_note(a, m, note.as_deref())?;
    Ok(())
}

/// Does what `reply` asks to `m`: the server's changes, then the notes.
/// Every step is tried; the first failure is returned.
pub fn apply(backend: &Backend, a: &Account, m: &Mail, reply: &Reply) -> Result<()> {
    let one = std::slice::from_ref(m);
    let mut first: Option<anyhow::Error> = None;
    for change in reply.changes() {
        if let Err(e) = backend.change_many(a, one, change) {
            first.get_or_insert(e);
        }
    }
    if let Err(e) = add_notes(backend, a, m, &reply.notes()) {
        first.get_or_insert(e);
    }
    if let Some(log) = &reply.log {
        eprintln!("Picacho: an extension: {log}");
    }
    first.map_or(Ok(()), Err)
}

/// One extension to run for one message.
pub struct Run<'a> {
    pub mail: &'a Mail,
    pub extension: Extension,
    pub rule: Option<String>,
    /// The key it was claimed by (`Store::claim_rule_effect`).
    pub key: String,
}

/// Runs `runs` for `a`'s mail, `PARALLEL` at a time, and hands each answer
/// (or failure) back in the same order.
pub fn invoke_all(
    backend: &Backend,
    a: &Account,
    runs: &[Run<'_>],
    trigger: Trigger,
) -> Vec<Result<Reply>> {
    let mut out = Vec::with_capacity(runs.len());
    for chunk in runs.chunks(PARALLEL) {
        let answers: Vec<Result<Reply>> = std::thread::scope(|scope| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|r| {
                    scope.spawn(move || {
                        invoke(
                            backend,
                            &r.extension,
                            a,
                            r.mail,
                            trigger,
                            "incoming",
                            r.rule.as_deref(),
                            None,
                        )
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| {
                    h.join()
                        .unwrap_or_else(|_| Err(anyhow!("an extension's run ended abruptly")))
                })
                .collect()
        });
        out.extend(answers);
    }
    out
}

#[path = "extensions_confine.rs"]
pub mod confine;

#[cfg(test)]
#[path = "extensions_tests.rs"]
mod tests;
