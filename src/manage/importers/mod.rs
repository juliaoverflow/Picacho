//! Moving from another mail app: what Thunderbird, Apple Mail, Outlook
//! (PST files and Outlook for Mac's `.olm` archives), Evolution and KMail
//! keep on this computer, and what Google Takeout downloads of a Google
//! account, found and brought into Picacho.
//!
//! `scan` looks where each app keeps its profiles (and `scan_path` in a
//! folder or file chosen by hand) and reads, without changing anything
//! there:
//!
//! - accounts' settings (servers, ports, security, user names, names and
//!   signatures), which Settings offers to set up, one at a time, through
//!   the usual account setup with the fields filled in (passwords aren't
//!   read: Thunderbird and Outlook keep them encrypted, Apple Mail in the
//!   system's keychain, Evolution and KMail in the desktop's keyring and
//!   KWallet);
//! - mailboxes kept on this computer (mbox files, Maildir folders, Apple
//!   Mail's `.emlx`, Outlook's PST files and `.olm` archives, Evolution's
//!   and Akonadi's offline copies of IMAP mail, Gmail's mbox with each of
//!   its labels a mailbox), which `Backend::import_found` adds either to
//!   an account's server as imports do (`archive`), each into the folder
//!   of the same name, or to Local Folders on this computer
//!   (`local_folders`), each into a folder of its names inside
//!   `IMPORT_PARENT`, the other app's tree kept;
//! - address books (Thunderbird's, Apple's Contacts, Outlook's contact
//!   folders and archives', Evolution's, KMail's vCards, Takeout's),
//!   added to Picacho's contacts;
//! - calendars and task lists kept on this computer (Thunderbird's local
//!   calendars, Outlook's calendar and task folders and archives',
//!   Evolution's and KMail's iCalendar files, Takeout's calendars and
//!   Google Tasks), which `Backend::import_found_calendars` adds to a
//!   calendar and a task list chosen, as iCalendar read in (`ical_text`):
//!   an item already there (by UID) is replaced, so importing again adds
//!   nothing twice;
//! - message filters (Thunderbird's, Evolution's, KMail's, and Gmail's
//!   where exported), as rules applied here (`found_rules_for` ties them
//!   to the accounts they're for);
//! - Thunderbird's OpenPGP keys (`import_found_keys`): your keys, opened
//!   with the passphrase Thunderbird made for them, and other people's as
//!   Thunderbird had them accepted.
//!
//! Each app's own layout is in its module: `thunderbird`, `apple_mail`,
//! `outlook` (PST files with `outlook-pst`, accounts from the Windows
//! registry), `olm`, `evolution`, `kmail` and `takeout`; archives are
//! read in place through `packed`, and GNOME's and KDE's settings files
//! through `keyfile`. Everything read comes from another program or a
//! download: sizes are bounded before anything is read whole, archive
//! entries are only ever looked up (never written out), XML is parsed
//! without DTDs and with a bound on its nodes, and a panic in a reader is
//! an error (`guarded`).
use super::archive::{MboxMessage, MboxStatus, Moved};
use super::local_folders::FolderPath;
use super::*;
use crate::sync::carddav::Card;
use std::path::{Path, PathBuf};

#[path = "apple_mail.rs"]
mod apple_mail;
#[path = "evolution.rs"]
mod evolution;
#[path = "ical_text.rs"]
mod ical_text;
#[path = "keyfile.rs"]
mod keyfile;
#[path = "kmail.rs"]
mod kmail;
#[path = "olm.rs"]
mod olm;
#[path = "outlook.rs"]
pub(crate) mod outlook;
#[path = "packed.rs"]
mod packed;
#[path = "takeout.rs"]
mod takeout;
#[path = "thunderbird.rs"]
mod thunderbird;

pub use packed::Packed;

/// The other mail apps Picacho imports from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum App {
    Thunderbird,
    AppleMail,
    Outlook,
    /// Outlook for Mac's archives (`.olm`).
    OutlookMac,
    /// GNOME's Evolution.
    Evolution,
    /// KDE's KMail.
    KMail,
    /// A Google Takeout download (Gmail, Contacts, Calendar, Tasks).
    GoogleTakeout,
    /// Mail files chosen by hand (a Maildir, mbox files).
    Files,
}

impl App {
    pub fn label(self) -> &'static str {
        match self {
            Self::Thunderbird => "Thunderbird",
            Self::AppleMail => "Apple Mail",
            Self::Outlook => "Outlook",
            Self::OutlookMac => "Outlook for Mac",
            Self::Evolution => "Evolution",
            Self::KMail => "KMail",
            Self::GoogleTakeout => "Google Takeout",
            Self::Files => t!("manage-importers-files"),
        }
    }
}

/// A profile of another app found on this computer.
#[derive(Clone, Debug)]
pub struct FoundProfile {
    pub app: App,
    /// The profile's name in that app.
    pub name: String,
    pub path: PathBuf,
    pub accounts: Vec<FoundAccount>,
    pub mailboxes: Vec<FoundMailbox>,
    pub address_books: Vec<FoundBook>,
    pub calendars: Vec<FoundCalendar>,
    /// Message filters, each account's (Thunderbird's).
    pub filters: Vec<FoundFilters>,
    /// OpenPGP keys (Thunderbird's).
    pub keys: Option<FoundKeys>,
    /// Something that kept part of it from being read (macOS's privacy
    /// settings for Apple Mail), said to the person.
    pub note: Option<String>,
}

impl FoundProfile {
    fn new(app: App, name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self {
            app,
            name: name.into(),
            path: path.into(),
            accounts: Vec::new(),
            mailboxes: Vec::new(),
            address_books: Vec::new(),
            calendars: Vec::new(),
            filters: Vec::new(),
            keys: None,
            note: None,
        }
    }
    /// Whether anything was found in it.
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
            && self.mailboxes.is_empty()
            && self.address_books.is_empty()
            && self.calendars.is_empty()
            && self.filters.is_empty()
            && self.keys.is_none()
    }
}

/// An account's settings, as another app had them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FoundAccount {
    pub email: String,
    pub name: String,
    /// IMAP or POP3.
    pub pop3: bool,
    pub incoming_host: String,
    pub incoming_port: u16,
    /// The incoming connection starts plain and is upgraded (STARTTLS).
    pub incoming_starttls: bool,
    pub smtp_host: String,
    pub smtp_port: u16,
    /// TLS from the first byte (`Some(true)`), STARTTLS (`Some(false)`),
    /// or by the port (`None`).
    pub smtp_tls: Option<bool>,
    pub username: String,
    /// Signed in in the browser (OAuth) there.
    pub oauth: bool,
    pub signature: String,
}

impl FoundAccount {
    /// The service that account is with, when its servers say (Gmail,
    /// Outlook.com and Microsoft 365, iCloud, Fastmail, Zoho, Proton's
    /// Bridge), whose own setup suits it best; `Other` otherwise.
    pub fn service(&self) -> Service {
        let host = self.incoming_host.to_ascii_lowercase();
        if host.ends_with("gmail.com") || host.ends_with("googlemail.com") {
            Service::Gmail
        } else if host.ends_with("office365.com")
            || host.ends_with("outlook.com")
            || host.ends_with("hotmail.com")
        {
            Service::Outlook
        } else if host.ends_with("mail.me.com") || host.ends_with("icloud.com") {
            Service::ICloud
        } else if host.ends_with("fastmail.com") {
            Service::Fastmail
        } else if host.ends_with("zoho.com") || host.ends_with("zoho.eu") {
            Service::Zoho
        } else if (host == "127.0.0.1" || host == "localhost") && self.incoming_port == 1143 {
            Service::ProtonBridge
        } else {
            Service::Other
        }
    }
    /// Whether Picacho has this account already.
    pub fn added(&self, accounts: &[Account]) -> bool {
        accounts
            .iter()
            .any(|a| a.email.eq_ignore_ascii_case(&self.email))
    }
}

/// Where a mailbox's messages are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MailSource {
    /// An mbox file.
    Mbox(PathBuf),
    /// A Maildir folder, or an Apple Mail mailbox folder of `.emlx`.
    Folder(PathBuf),
    /// A folder of an Outlook PST file, by its path of names.
    Pst { file: PathBuf, folder: Vec<String> },
    /// A mail folder of an Outlook for Mac archive, by its part of the
    /// archive's entries' names.
    Olm { file: PathBuf, folder: String },
    /// An IMAP folder's offline copies in Evolution's cache: its folder,
    /// the account's `folders.db` with their marks, and the folder's name
    /// there.
    EvolutionCache {
        dir: PathBuf,
        db: Option<PathBuf>,
        folder: String,
    },
    /// An IMAP folder's offline copies in Akonadi's SQLite database
    /// (KMail's), by the collection's id.
    Akonadi { db: PathBuf, collection: i64 },
    /// The messages of a Gmail mbox (Google Takeout's) with one label,
    /// by the mailbox `takeout::places_of` gives them: several are read
    /// in one pass of the file where imported together.
    Takeout { source: Packed, place: Vec<String> },
}

/// A mailbox of another app's, kept on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundMailbox {
    /// Its names from the top: the account or file it's in first.
    pub path: Vec<String>,
    pub source: MailSource,
    /// How many messages it holds, as far as is known without reading
    /// them (0 when that isn't).
    pub messages: usize,
    /// Its size on disk, in bytes.
    pub bytes: u64,
}

impl FoundMailbox {
    /// Its names joined for showing.
    pub fn label(&self) -> String {
        self.path.join(" › ")
    }
    /// Its own name (the last).
    pub fn leaf(&self) -> &str {
        self.path.last().map(String::as_str).unwrap_or("")
    }
    /// The standard folder its name says it is, if any.
    pub fn standard(&self) -> Option<Folder> {
        standard_folder(self.leaf())
    }
}

/// An address book of another app's.
#[derive(Clone, Debug)]
pub struct FoundBook {
    pub name: String,
    /// How many cards it has (or items, where they're read when imported).
    pub count: usize,
    pub source: BookSource,
}

impl FoundBook {
    /// A book of cards read already.
    fn of(name: impl Into<String>, cards: Vec<Card>) -> Self {
        Self {
            name: name.into(),
            count: cards.len(),
            source: BookSource::Cards(cards),
        }
    }
    /// Its cards, read from where they are where they weren't yet.
    pub fn cards(&self) -> Result<Vec<Card>> {
        match &self.source {
            BookSource::Cards(cards) => Ok(cards.clone()),
            BookSource::Pst { file, folder } => outlook::read_pst_contacts(file, folder),
            BookSource::Olm(source) => olm::read_olm_contacts(source),
            BookSource::Vcards(sources) => read_vcards(sources),
        }
    }
}

/// Where an address book's cards are.
#[derive(Clone, Debug)]
pub enum BookSource {
    /// Read when it was found.
    Cards(Vec<Card>),
    /// A contacts folder of an Outlook PST file, by its path of names.
    Pst { file: PathBuf, folder: Vec<String> },
    /// The contacts file of an Outlook for Mac archive.
    Olm(Packed),
    /// vCard files (each holding any number of cards), on their own or in
    /// an archive.
    Vcards(Vec<Packed>),
}

/// The largest vCard file read.
const MAX_VCARD_FILE: usize = 64 * 1024 * 1024;
/// The most cards read from vCard files.
const MAX_VCARDS: usize = 100_000;

/// The cards in vCard files.
fn read_vcards(sources: &[Packed]) -> Result<Vec<Card>> {
    let mut cards = Vec::new();
    for source in sources {
        let bytes = source.read_all(MAX_VCARD_FILE)?;
        cards.extend(crate::sync::carddav::parse_vcard_bytes(&bytes));
        if cards.len() >= MAX_VCARDS {
            cards.truncate(MAX_VCARDS);
            break;
        }
    }
    Ok(cards)
}

/// A calendar or task list of another app's, kept on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundCalendar {
    pub name: String,
    /// How many events and tasks it has, as far as is known without
    /// reading them.
    pub events: usize,
    pub tasks: usize,
    pub source: CalendarSource,
}

/// Where a calendar's items are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalendarSource {
    /// A calendar of Thunderbird's database (`local.sqlite`), by its id.
    Thunderbird { db: PathBuf, id: String },
    /// An iCalendar file on this computer (a Thunderbird calendar kept in
    /// a `file://` one).
    File(PathBuf),
    /// A calendar or task folder of an Outlook PST file, by its path of
    /// names.
    Pst { file: PathBuf, folder: Vec<String> },
    /// The calendar or task file of an Outlook for Mac archive.
    Olm(Packed),
    /// An iCalendar file in an archive (Google Takeout's).
    Packed(Packed),
    /// A folder of iCalendar files, an item or more each (KDE's).
    Folder(PathBuf),
    /// A list of Google Tasks' JSON export (Google Takeout's), by its id.
    GoogleTasks { source: Packed, list: String },
}

impl FoundCalendar {
    /// Its items as one VCALENDAR, and how many were left out.
    fn read(&self) -> Result<(String, usize)> {
        match &self.source {
            CalendarSource::Thunderbird { db, id } => thunderbird::read_calendar(db, id),
            CalendarSource::File(path) => {
                let meta = crate::sys::fs::metadata(path)?;
                ensure!(
                    meta.is_file() && meta.len() <= ical_text::MOST_CALENDAR as u64,
                    t!(
                        "manage-calendar-files-too-large",
                        path = path.display().to_string()
                    )
                );
                let bytes = crate::sys::fs::read(path)?;
                Ok((crate::sync::carddav::files::decode(&bytes), 0))
            }
            CalendarSource::Pst { file, folder } => outlook::read_pst_calendar(file, folder),
            CalendarSource::Olm(source) => olm::read_olm_calendar(source),
            CalendarSource::Packed(source) => {
                let bytes = source.read_all(ical_text::MOST_CALENDAR)?;
                Ok((crate::sync::carddav::files::decode(&bytes), 0))
            }
            CalendarSource::Folder(dir) => ical_folder(dir),
            CalendarSource::GoogleTasks { source, list } => takeout::read_tasks(source, list),
        }
    }
}

/// The items of every iCalendar file in `dir` (and its folders, a few
/// deep), as one VCALENDAR with their time zones once each, and how many
/// files were left out (too large, or past what a calendar is read to).
fn ical_folder(dir: &Path) -> Result<(String, usize)> {
    const MAX_FILES: usize = 100_000;
    const MAX_DEPTH: usize = 4;
    fn files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = crate::sys::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if out.len() >= MAX_FILES {
                return;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() && depth < MAX_DEPTH {
                files(&path, depth + 1, out);
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("ics"))
            {
                out.push(path);
            }
        }
    }
    ensure!(
        dir.is_dir(),
        t!("manage-importers-nothing-found", path = dir.display())
    );
    let mut found = Vec::new();
    files(dir, 0, &mut found);
    found.sort();
    let mut zones: Vec<String> = Vec::new();
    let mut components = String::new();
    let mut left_out = 0;
    for path in found {
        let size = size_of(&path) as usize;
        if size > ical_text::MOST_CALENDAR || components.len() + size > ical_text::MOST_CALENDAR {
            left_out += 1;
            continue;
        }
        let Ok(bytes) = crate::sys::fs::read(&path) else {
            left_out += 1;
            continue;
        };
        let text = crate::sync::carddav::files::decode(&bytes);
        for (kind, block) in ical_blocks(&text) {
            if kind == "VTIMEZONE" {
                if !zones.contains(&block) {
                    zones.push(block);
                }
            } else {
                components.push_str(&block);
            }
        }
    }
    let mut all = zones.concat();
    all.push_str(&components);
    Ok((ical_text::calendar(&all), left_out))
}

/// The top-level components of an iCalendar text (VEVENT, VTODO,
/// VTIMEZONE…), each whole with its CRLF line ends, by kind.
fn ical_blocks(text: &str) -> Vec<(&str, String)> {
    let mut out = Vec::new();
    let mut current: Option<(&str, String, usize)> = None;
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let upper = line.trim_end();
        if let Some((kind, block, depth)) = current.as_mut() {
            block.push_str(line);
            block.push_str("\r\n");
            if upper.starts_with("BEGIN:") {
                *depth += 1;
            } else if upper.starts_with("END:") {
                *depth -= 1;
                if *depth == 0 {
                    let kind: &str = kind;
                    if let Some((_, block, _)) = current.take() {
                        out.push((kind, block));
                    }
                }
            }
            continue;
        }
        if let Some(kind) = upper.strip_prefix("BEGIN:")
            && !kind.eq_ignore_ascii_case("VCALENDAR")
        {
            current = Some((kind, format!("{line}\r\n"), 1));
        }
    }
    out
}

/// One account's message filters, as rules (each for no account yet:
/// `found_rules_for` gives them theirs).
#[derive(Clone, Debug, PartialEq)]
pub struct FoundFilters {
    /// The account (or Local Folders) they were in.
    pub name: String,
    /// The addresses of the accounts they're for; none for those of
    /// Local Folders that no account delivers to.
    pub emails: Vec<String>,
    pub rules: Vec<crate::manage::organize::Rule>,
    /// Filters that couldn't be rules (a test Picacho can't make, or
    /// nothing left to do).
    pub left_out: usize,
}

/// OpenPGP keys of another app's (Thunderbird's), counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundKeys {
    /// The profile they're in.
    pub dir: PathBuf,
    /// Other people's keys, and your own.
    pub public: usize,
    pub secret: usize,
    /// Your keys are protected with a passphrase Thunderbird made, kept
    /// encrypted (with the Primary Password, where one is set).
    pub protected: bool,
}

/// The standard folder a mailbox called `name` is in any of these apps.
pub fn standard_folder(name: &str) -> Option<Folder> {
    let name = name.trim().to_lowercase();
    Some(match name.as_str() {
        "inbox" | "posteingang" | "boîte de réception" | "bandeja de entrada" => Folder::Inbox,
        "sent" | "sent items" | "sent messages" | "sent mail" | "gesendet" | "envoyés" => {
            Folder::Sent
        }
        "trash" | "deleted items" | "deleted messages" | "bin" | "papierkorb" | "corbeille" => {
            Folder::Trash
        }
        "junk" | "junk e-mail" | "junk email" | "spam" | "bulk mail" => Folder::Junk,
        "archive" | "archives" | "archiv" => Folder::Archive,
        _ => return None,
    })
}

/// Lets go of the archive entries kept for importing what was looked at
/// (contacts, calendars, in the clear): all of them (the app locked), or
/// (`idle_only`) once none was used for a while.
pub fn forget_kept_archives(idle_only: bool) {
    forget_kept(idle_only);
}

/// `forget_kept_archives`, returning whether anything is still kept.
fn forget_kept(idle_only: bool) -> bool {
    let entries = packed::forget_kept(idle_only);
    let index = olm::forget_index(idle_only);
    entries || index
}

/// Lets what archives kept go once idle (`forget_kept_archives(true)`), from
/// a thread of its own that ends when nothing is left.
fn watch_kept() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WATCHING: AtomicBool = AtomicBool::new(false);
    if WATCHING.swap(true, Ordering::AcqRel) {
        return;
    }
    let spawned = crate::sys::thread::Builder::new()
        .name("import-kept".into())
        .spawn(|| {
            loop {
                crate::sys::thread::sleep(std::time::Duration::from_secs(60));
                if !forget_kept(true) {
                    WATCHING.store(false, Ordering::Release);
                    crate::manage::memory::release_unused();
                    return;
                }
            }
        });
    if spawned.is_err() {
        WATCHING.store(false, Ordering::Release);
    }
}

/// The largest signature file read.
const MAX_SIGNATURE_FILE: u64 = 64 * 1024;

/// The text of the signature file a profile names at `path`, put in the
/// account's signature, and so in every message it sends. A profile can
/// be anyone's (a folder chosen), and name any file: only a regular file,
/// never a link, of at most `MAX_SIGNATURE_FILE` bytes, inside the
/// profile's folder `inside`, or elsewhere where programs may attach
/// files (`attachment_files::Rules`: nothing hidden, such as `~/.ssh`,
/// nothing of the system's, apps' data or Picacho's own).
fn signature_file(path: &Path, inside: &Path) -> Option<String> {
    use std::io::Read as _;
    let meta = crate::sys::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() || meta.len() > MAX_SIGNATURE_FILE {
        return None;
    }
    let resolved = crate::sys::fs::canonicalize(path).ok()?;
    let in_profile = crate::sys::fs::canonicalize(inside).is_ok_and(|d| resolved.starts_with(d));
    let file = if in_profile {
        crate::sys::fs::File::open(&resolved).ok()?
    } else {
        crate::manage::attachment_files::Rules::here()
            .open_attachable(path)
            .ok()?
            .0
    };
    let mut bytes = Vec::new();
    file.take(MAX_SIGNATURE_FILE + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX_SIGNATURE_FILE).then(|| String::from_utf8_lossy(&bytes).into_owned())
}

/// Runs `read` on a file from anywhere: a panic in reading it (a damaged
/// or crafted file) is the error `message` says, not the end of Picacho.
fn guarded<T>(read: impl FnOnce() -> Result<T>, message: impl FnOnce() -> String) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read))
        .unwrap_or_else(|_| Err(anyhow::anyhow!(message())))
}

/// A time as other apps write one in ISO 8601: with a zone or offset, or
/// without (read as UTC), with or without its fraction of a second, or a
/// date alone (its midnight, UTC).
fn iso_time(text: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
    let text = text.trim();
    if text.is_empty() || text.len() > 64 {
        return None;
    }
    if let Ok(t) = DateTime::parse_from_rfc3339(text) {
        return Some(t.with_timezone(&Utc));
    }
    for format in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M",
    ] {
        if let Ok(t) = NaiveDateTime::parse_from_str(text.trim_end_matches('Z'), format) {
            return Some(t.and_utc());
        }
    }
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .map(|t| t.and_utc())
}

/// The folder imported mail that isn't in a standard folder goes under.
pub const IMPORT_PARENT: &str = "Imported";

/// Every profile of the other apps found where they keep them.
pub fn scan() -> Vec<FoundProfile> {
    let mut found = Vec::new();
    found.extend(thunderbird::scan());
    found.extend(apple_mail::scan());
    found.extend(outlook::scan());
    found.extend(olm::scan());
    found.extend(evolution::scan());
    found.extend(kmail::scan());
    found.retain(|p| !p.is_empty() || p.note.is_some());
    found
}

/// What `path` holds, chosen by hand: a Thunderbird profile folder, an
/// Apple Mail folder or exported mailbox, an Outlook PST file, a Maildir
/// or an mbox file.
pub fn scan_path(path: &Path) -> Result<FoundProfile> {
    // A Thunderbird profile's own files chosen: the profile.
    if path.is_file()
        && path
            .file_name()
            .is_some_and(|n| n == "prefs.js" || n == "msgFilterRules.dat" || n == "local.sqlite")
        && let Some(dir) = path
            .ancestors()
            .skip(1)
            .find(|d| d.join("prefs.js").is_file())
        && let Some(profile) = thunderbird::scan_profile_dir(dir, &file_label(dir))
    {
        return Ok(profile);
    }
    if path.is_file() {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "pst" {
            return outlook::scan_pst(path);
        }
        if olm::is_olm(path) {
            return olm::scan_olm(path);
        }
        // Google Takeout's downloads (and other archives: nothing found).
        if packed::kind_of(path).is_some() {
            return takeout::scan_archive(path)?
                .context(t!("manage-importers-nothing-found", path = path.display()));
        }
        // Gmail's mbox, its labels made mailboxes.
        if takeout::is_labeled_mbox(path) {
            return takeout::scan_mbox(path);
        }
        ensure!(ext != "ost", t!("manage-importers-ost-unsupported"));
        let name = file_label(path);
        let mut profile = FoundProfile::new(App::Files, name.clone(), path);
        profile.mailboxes.push(FoundMailbox {
            path: vec![name],
            source: MailSource::Mbox(path.to_owned()),
            messages: 0,
            bytes: crate::sys::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        });
        return Ok(profile);
    }
    ensure!(
        path.is_dir(),
        t!("manage-importers-nothing-found", path = path.display())
    );
    if let Some(profile) = thunderbird::scan_profile_dir(path, &file_label(path)) {
        return Ok(profile);
    }
    if let Some(profile) = apple_mail::scan_dir(path) {
        return Ok(profile);
    }
    if let Some(profile) = evolution::scan_dir(path) {
        return Ok(profile);
    }
    if let Some(profile) = kmail::scan_dir(path) {
        return Ok(profile);
    }
    if let Some(profile) = takeout::scan_dir(path)? {
        return Ok(profile);
    }
    // Maildirs (one, or a folder of them), mbox files.
    let name = file_label(path);
    let mut profile = FoundProfile::new(App::Files, name.clone(), path);
    files_in(path, vec![name], 0, &mut profile.mailboxes);
    ensure!(
        !profile.mailboxes.is_empty(),
        t!("manage-importers-nothing-found", path = path.display())
    );
    Ok(profile)
}

/// A file's or folder's name for showing.
fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Maildirs and mbox files under `dir`, as mailboxes named from `names`.
fn files_in(dir: &Path, names: Vec<String>, depth: usize, out: &mut Vec<FoundMailbox>) {
    const MAX_DEPTH: usize = 8;
    const MAX_MAILBOXES: usize = 5000;
    if depth > MAX_DEPTH || out.len() >= MAX_MAILBOXES {
        return;
    }
    if super::mail_files::is_maildir(dir) {
        out.push(FoundMailbox {
            path: names.clone(),
            source: MailSource::Folder(dir.to_owned()),
            messages: super::mail_files::count_messages(dir),
            bytes: 0,
        });
    }
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() || matches!(name.as_str(), "cur" | "new" | "tmp") {
            continue;
        }
        let path = entry.path();
        // Maildir++ subfolders are `.Name` (`.Parent.Child`).
        let shown = if kind.is_dir() && name.starts_with('.') {
            name.trim_start_matches('.').replace('.', " › ")
        } else {
            name.clone()
        };
        let mut child = names.clone();
        child.push(shown);
        if kind.is_dir() {
            files_in(&path, child, depth + 1, out);
        } else if kind.is_file() && looks_like_mbox(&path) {
            out.push(FoundMailbox {
                path: child,
                source: MailSource::Mbox(path.clone()),
                messages: 0,
                bytes: entry.metadata().map(|m| m.len()).unwrap_or(0),
            });
        }
    }
}

/// Whether a file starts as an mbox does.
fn looks_like_mbox(path: &Path) -> bool {
    use std::io::Read as _;
    let mut start = [0u8; 5];
    crate::sys::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut start))
        .is_ok()
        && &start == b"From "
}

/// A file's size, 0 when unknown.
fn size_of(path: &Path) -> u64 {
    crate::sys::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// vCard text escaped as a property value.
fn vcard_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(',', "\\,")
        .replace(';', "\\;")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

/// A card from the parts other apps keep apart, read as vCards are (so its
/// UID is made from its addresses as any other's).
fn card_from(
    first: &str,
    last: &str,
    display: &str,
    org: &str,
    note: &str,
    emails: &[String],
    phones: &[String],
) -> Option<Card> {
    let emails: Vec<&String> = emails.iter().filter(|e| e.contains('@')).collect();
    if emails.is_empty() && phones.is_empty() {
        return None;
    }
    let shown = if !display.trim().is_empty() {
        display.trim().to_owned()
    } else {
        format!("{} {}", first.trim(), last.trim())
            .trim()
            .to_owned()
    };
    let mut text = String::from("BEGIN:VCARD\r\nVERSION:3.0\r\n");
    text.push_str(&format!(
        "FN:{}\r\nN:{};{};;;\r\n",
        vcard_escape(&shown),
        vcard_escape(last.trim()),
        vcard_escape(first.trim())
    ));
    for e in emails {
        text.push_str(&format!("EMAIL:{}\r\n", vcard_escape(e.trim())));
    }
    for p in phones.iter().filter(|p| !p.trim().is_empty()) {
        text.push_str(&format!("TEL:{}\r\n", vcard_escape(p.trim())));
    }
    if !org.trim().is_empty() {
        text.push_str(&format!("ORG:{}\r\n", vcard_escape(org.trim())));
    }
    if !note.trim().is_empty() {
        text.push_str(&format!("NOTE:{}\r\n", vcard_escape(note.trim())));
    }
    text.push_str("END:VCARD\r\n");
    crate::sync::carddav::parse_vcards(&text).into_iter().next()
}

/// Opens another app's SQLite database to read it, never writing to it nor
/// waiting for the app's locks (a copy of a database that's in use reads as
/// it was).
fn open_foreign_sqlite(path: &Path) -> Result<rusqlite::Connection> {
    use rusqlite::OpenFlags;
    let uri = url::Url::from_file_path(path).map_err(|_| anyhow::anyhow!("{}", path.display()))?;
    let uri = format!("{uri}?mode=ro&immutable=1");
    Ok(rusqlite::Connection::open_with_flags(
        uri,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?)
}

/// Where an import of another app's mail goes.
#[derive(Clone, Debug)]
pub enum ImportInto {
    /// An account's server: each mailbox into the standard folder its
    /// name says, or a folder inside `IMPORT_PARENT`.
    Account(Box<Account>),
    /// Local Folders on this computer: each mailbox into a folder of its
    /// names (the account or file it's in first) inside `IMPORT_PARENT`
    /// at the top of the tree.
    LocalFolders,
}

/// How an import of another app's mail went, mailbox by mailbox.
#[derive(Clone, Debug, Default)]
pub struct ImportedMail {
    pub moved: Moved,
    pub mailboxes: usize,
    /// Messages the folder had already (by Message-ID), not imported again
    /// (Local Folders).
    pub already: usize,
    /// The local folder holding what was imported into Local Folders.
    pub local: Option<FolderPath>,
    /// Stopped before every mailbox was done (Local Folders; a stopped
    /// import into an account's server is an error).
    pub stopped: bool,
    /// The first mailbox that couldn't be imported, and why.
    pub first_error: Option<String>,
}

impl ImportedMail {
    pub fn notice(&self) -> String {
        let mut text = t!(
            "manage-importers-imported-mail",
            count = self.moved.done,
            mailboxes = self.mailboxes
        );
        let mut add = |more: String| text = crate::i18n::sentences(&text, &more);
        if let Some(folder) = &self.local {
            add(t!(
                "manage-importers-in-local-folders",
                folder = folder.label()
            ));
        }
        if self.already > 0 {
            add(t!("manage-importers-already", count = self.already));
        }
        if self.moved.skipped > 0 {
            add(t!("manage-importers-skipped", count = self.moved.skipped));
        }
        if self.moved.marked_deleted > 0 {
            add(t!(
                "manage-importers-marked-deleted",
                count = self.moved.marked_deleted
            ));
        }
        if let Some(e) = &self.first_error {
            add(t!("manage-importers-failed", error = e.clone()));
        }
        if self.stopped {
            add(t!("manage-archive-the-import-was-stopped").to_owned());
        }
        text
    }
    /// Whether it went as asked: nothing failed (a stop asked for isn't a
    /// failure).
    pub fn ok(&self) -> bool {
        self.first_error.is_none()
    }
}

/// The local folder a mailbox goes into: its names, each made a name the
/// tree takes (`local_folders::name_from`), inside `IMPORT_PARENT`. Names
/// nothing is left of are passed over; names past the tree's depth are
/// joined into the deepest folder it allows.
pub fn local_folder_for(mailbox: &FoundMailbox) -> Result<FolderPath> {
    use super::local_folders::{MAX_DEPTH, name_from};
    let mut parts: Vec<String> = vec![IMPORT_PARENT.to_owned()];
    let names: Vec<String> = mailbox.path.iter().filter_map(|n| name_from(n)).collect();
    let room = MAX_DEPTH - parts.len();
    if names.len() > room {
        let (kept, rest) = names.split_at(room - 1);
        parts.extend(kept.iter().cloned());
        if let Some(joined) = name_from(&rest.join(" - ")) {
            parts.push(joined);
        }
    } else {
        parts.extend(names);
    }
    FolderPath::new(&parts)
}

/// The mailboxes an import goes through, by their indexes: each on its
/// own, but the labels of one Gmail mbox (Google Takeout's) together, so
/// the file is read once for all of them (`takeout::read_shared`).
fn units(mailboxes: &[FoundMailbox]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut by_source: std::collections::HashMap<&Packed, usize> = Default::default();
    for (i, mailbox) in mailboxes.iter().enumerate() {
        if let MailSource::Takeout { source, .. } = &mailbox.source {
            if let Some(&at) = by_source.get(source) {
                out[at].push(i);
                continue;
            }
            by_source.insert(source, out.len());
        }
        out.push(vec![i]);
    }
    out
}

/// Hands each message of `mailbox` to `add`. Returns how many were left
/// out unread for their size.
fn read_found(
    mailbox: &FoundMailbox,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    match &mailbox.source {
        MailSource::Mbox(path) | MailSource::Folder(path) => {
            super::archive::read_mail_path(path, add)
        }
        MailSource::Pst { file, folder } => {
            outlook::read_pst_folder(file, folder, super::archive::MAX_IMPORT, add)
        }
        MailSource::Olm { file, folder } => {
            olm::read_olm_folder(file, folder, super::archive::MAX_IMPORT, add)
        }
        MailSource::EvolutionCache { dir, db, folder } => evolution::read_cache_folder(
            dir,
            db.as_deref(),
            folder,
            super::archive::MAX_IMPORT,
            add,
        ),
        MailSource::Akonadi { db, collection } => {
            kmail::akonadi::read_collection(db, *collection, super::archive::MAX_IMPORT, add)
        }
        MailSource::Takeout { source, place } => takeout::read_place(source, place, add),
    }
}

impl Backend {
    /// Adds `mailboxes` where `into` says: an account's server
    /// (`import_found_remote`) or Local Folders (`import_found_local`).
    /// `progress` is told each mailbox as it starts (its index).
    pub fn import_found(
        &self,
        into: &ImportInto,
        mailboxes: &[FoundMailbox],
        cancel: &AtomicBool,
        progress: &dyn Fn(usize),
    ) -> Result<ImportedMail> {
        match into {
            ImportInto::Account(a) => self.import_found_remote(a, mailboxes, cancel, progress),
            ImportInto::LocalFolders => self.import_found_local(mailboxes, cancel, progress),
        }
    }

    /// Adds `mailboxes` to Local Folders: each into the folder
    /// `local_folder_for` names (made where missing), with the marks the
    /// files give its messages. A message the folder has already (by
    /// Message-ID) isn't added again, so importing again after a stop or
    /// a failure picks up where it ended. A stop ends it with what was
    /// done (`stopped`). The labels of one Gmail mbox (Google Takeout's)
    /// are imported together, in one reading of the file (`units`).
    pub fn import_found_local(
        &self,
        mailboxes: &[FoundMailbox],
        cancel: &AtomicBool,
        progress: &dyn Fn(usize),
    ) -> Result<ImportedMail> {
        let parent = FolderPath::new(&[IMPORT_PARENT])?;
        // The tree must be there (a location chosen on a removable disk
        // may not be): told once, rather than for every mailbox.
        self.ensure_local_folder(&parent)?;
        let mut done = ImportedMail {
            local: Some(parent),
            ..Default::default()
        };
        // What one mailbox's import did, counted; whether it was stopped.
        let count = |done: &mut ImportedMail,
                     mailbox: &FoundMailbox,
                     result: Result<super::local_folders::FeedImport>,
                     too_large: usize|
         -> bool {
            let failed = match result {
                Ok(fed) => {
                    done.moved.done += fed.outcome.done;
                    done.moved.skipped += fed.outcome.skipped + too_large;
                    done.moved.marked_deleted += fed.marked_deleted;
                    done.already += fed.outcome.already;
                    if fed.outcome.stopped {
                        return true;
                    }
                    match fed.read_error.or(fed.first_error) {
                        // Some of it was written: counted, its problem told.
                        Some(e) => {
                            if fed.outcome.done + fed.outcome.already > 0 {
                                done.mailboxes += 1;
                            }
                            Some(e)
                        }
                        None => {
                            done.mailboxes += 1;
                            None
                        }
                    }
                }
                Err(e) => Some(e),
            };
            if let Some(e) = failed
                && done.first_error.is_none()
            {
                done.first_error = Some(format!("{}: {e:#}", mailbox.label()));
            }
            false
        };
        for unit in units(mailboxes) {
            if cancel.load(Ordering::Relaxed) {
                done.stopped = true;
                break;
            }
            progress(unit[0]);
            if let [i] = unit[..]
                && !matches!(mailboxes[i].source, MailSource::Takeout { .. })
            {
                let mailbox = &mailboxes[i];
                let mut too_large = 0;
                let result = local_folder_for(mailbox).and_then(|to| {
                    self.ensure_local_folder(&to)?;
                    self.import_feed_into_local(&to, cancel, &mut |add| {
                        too_large += read_found(mailbox, add)?;
                        Ok(())
                    })
                });
                if count(&mut done, mailbox, result, too_large) {
                    done.stopped = true;
                    break;
                }
                continue;
            }
            // One file's labels: each into its folder, read once.
            let MailSource::Takeout { source, .. } = &mailboxes[unit[0]].source else {
                continue;
            };
            let mut ready: Vec<(usize, FolderPath, Vec<String>)> = Vec::new();
            for &i in &unit {
                let MailSource::Takeout { place, .. } = &mailboxes[i].source else {
                    continue;
                };
                match local_folder_for(&mailboxes[i]).and_then(|to| {
                    self.ensure_local_folder(&to)?;
                    Ok(to)
                }) {
                    Ok(to) => ready.push((i, to, place.clone())),
                    Err(e) => {
                        count(&mut done, &mailboxes[i], Err(e), 0);
                    }
                }
            }
            let places: Vec<Vec<String>> = ready.iter().map(|(_, _, p)| p.clone()).collect();
            let pass = takeout::read_shared(source, &places, cancel, &|k, feed| {
                self.import_feed_into_local(&ready[k].1, cancel, feed)
            });
            let mut stopped = false;
            for ((i, _, _), result) in ready.iter().zip(pass.results) {
                let result = result.unwrap_or_else(|| Err(anyhow::anyhow!("the import failed")));
                stopped |= count(&mut done, &mailboxes[*i], result, 0);
            }
            done.moved.skipped += pass.too_large;
            if cancel.load(Ordering::Relaxed) || stopped {
                done.stopped = true;
                break;
            }
            if let Some(e) = pass.read_error
                && done.first_error.is_none()
            {
                done.first_error = Some(format!("{}: {e:#}", source.label()));
            }
        }
        Ok(done)
    }

    /// Adds `mailboxes` to account `a`'s server: each into the standard
    /// folder its name says, or else a folder of its name inside
    /// `IMPORT_PARENT` (made where missing). `progress` is told each
    /// mailbox as it starts (its index); the labels of one Gmail mbox are
    /// imported together, in one reading of the file.
    pub fn import_found_remote(
        &self,
        a: &Account,
        mailboxes: &[FoundMailbox],
        cancel: &AtomicBool,
        progress: &dyn Fn(usize),
    ) -> Result<ImportedMail> {
        let mut done = ImportedMail::default();
        let mut folders: Vec<RemoteFolder> = self.store.folders(&a.id);
        let count = |done: &mut ImportedMail,
                     mailbox: &FoundMailbox,
                     result: Result<Moved>,
                     too_large: usize| {
            match result {
                Ok(moved) => {
                    done.moved.done += moved.done;
                    done.moved.skipped += moved.skipped + too_large;
                    done.moved.marked_deleted += moved.marked_deleted;
                    done.mailboxes += 1;
                }
                Err(e) => {
                    if done.first_error.is_none() {
                        done.first_error = Some(format!("{}: {e:#}", mailbox.label()));
                    }
                }
            }
        };
        for unit in units(mailboxes) {
            if cancel.load(Ordering::Relaxed) {
                bail!(t!("manage-archive-the-import-was-stopped"));
            }
            progress(unit[0]);
            if let [i] = unit[..]
                && !matches!(mailboxes[i].source, MailSource::Takeout { .. })
            {
                let mailbox = &mailboxes[i];
                let target = match mailbox.standard() {
                    Some(folder) => Ok(Mailbox::Standard(folder)),
                    None => self.import_folder(a, mailbox, &mut folders),
                };
                let mut too_large = 0;
                let result = target.and_then(|target| {
                    self.import_stream(a, &target, cancel, &mut |add| {
                        too_large += read_found(mailbox, add)?;
                        Ok(())
                    })
                });
                if result.is_err() && cancel.load(Ordering::Relaxed) {
                    return result.map(|_| done);
                }
                count(&mut done, mailbox, result, too_large);
                continue;
            }
            let MailSource::Takeout { source, .. } = &mailboxes[unit[0]].source else {
                continue;
            };
            let mut ready: Vec<(usize, Mailbox, Vec<String>)> = Vec::new();
            for &i in &unit {
                let MailSource::Takeout { place, .. } = &mailboxes[i].source else {
                    continue;
                };
                let target = match mailboxes[i].standard() {
                    Some(folder) => Ok(Mailbox::Standard(folder)),
                    None => self.import_folder(a, &mailboxes[i], &mut folders),
                };
                match target {
                    Ok(target) => ready.push((i, target, place.clone())),
                    Err(e) => count(&mut done, &mailboxes[i], Err(e), 0),
                }
            }
            let places: Vec<Vec<String>> = ready.iter().map(|(_, _, p)| p.clone()).collect();
            let pass = takeout::read_shared(source, &places, cancel, &|k, feed| {
                self.import_stream(a, &ready[k].1, cancel, feed)
            });
            if cancel.load(Ordering::Relaxed) {
                bail!(t!("manage-archive-the-import-was-stopped"));
            }
            for ((i, _, _), result) in ready.iter().zip(pass.results) {
                let result = result.unwrap_or_else(|| Err(anyhow::anyhow!("the import failed")));
                count(&mut done, &mailboxes[*i], result, 0);
            }
            done.moved.skipped += pass.too_large;
            if let Some(e) = pass.read_error
                && done.first_error.is_none()
            {
                done.first_error = Some(format!("{}: {e:#}", source.label()));
            }
        }
        Ok(done)
    }

    /// The folder on `a`'s server a mailbox that isn't a standard one goes
    /// into: its name (and its parents', joined) inside `IMPORT_PARENT`,
    /// made where missing. A POP3 account keeps it in its inbox.
    fn import_folder(
        &self,
        a: &Account,
        mailbox: &FoundMailbox,
        folders: &mut Vec<RemoteFolder>,
    ) -> Result<Mailbox> {
        if !Self::can_manage_folders(a) {
            return Ok(Mailbox::Standard(Folder::Inbox));
        }
        // The app's own top level (the account, the file) left out.
        let names: Vec<&str> = mailbox
            .path
            .iter()
            .skip(1)
            .map(String::as_str)
            .filter(|n| !n.trim().is_empty())
            .collect();
        let leaf: String = if names.is_empty() {
            mailbox.leaf().to_owned()
        } else {
            names.join(" - ")
        };
        let leaf: String = leaf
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
        let parent = match folders
            .iter()
            .find(|f| f.depth == 0 && f.label.eq_ignore_ascii_case(IMPORT_PARENT))
        {
            Some(f) => f.name.clone(),
            None => {
                let change = self.create_remote_folder(a, None, IMPORT_PARENT)?;
                *folders = change.folders;
                folders
                    .iter()
                    .find(|f| f.depth == 0 && f.label.eq_ignore_ascii_case(IMPORT_PARENT))
                    .map(|f| f.name.clone())
                    .context(t!("manage-importers-no-folder"))?
            }
        };
        let child = |folders: &[RemoteFolder]| {
            folders
                .iter()
                .find(|f| f.depth == 1 && f.label == leaf && f.name.starts_with(&parent))
                .map(|f| f.name.clone())
        };
        if let Some(name) = child(folders) {
            return Ok(Mailbox::Remote(name));
        }
        let change = self.create_remote_folder(a, Some(&parent), &leaf)?;
        *folders = change.folders;
        child(folders)
            .map(Mailbox::Remote)
            .context(t!("manage-importers-no-folder"))
    }

    /// Adds the cards of `books` to the contacts kept on this computer
    /// (reading those not read yet, an Outlook file's).
    pub fn import_found_contacts(&self, books: &[FoundBook]) -> Result<usize> {
        let mut cards: Vec<Card> = Vec::new();
        for book in books {
            cards.extend(book.cards()?);
        }
        self.import_cards(cards)
    }

    /// Adds the events of `calendars` to calendar `calendar` and their
    /// tasks to task list `tasks` (hrefs; `None` for where new events and
    /// tasks go), as importing calendar files does: an item already there
    /// (by UID) is replaced, so importing again adds nothing twice, and no
    /// invitations go out for the meetings among them. `progress` is told
    /// each calendar as it starts (its index); a stop ends it with what
    /// was done.
    pub fn import_found_calendars(
        &self,
        calendars: &[FoundCalendar],
        calendar: Option<&str>,
        tasks: Option<&str>,
        cancel: &AtomicBool,
        progress: &dyn Fn(usize),
    ) -> Result<ImportedCalendars> {
        let mut done = ImportedCalendars::default();
        for (i, found) in calendars.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                done.stopped = true;
                break;
            }
            progress(i);
            let (text, left_out) = match found.read() {
                Ok(read) => read,
                Err(e) => {
                    done.first_error
                        .get_or_insert_with(|| format!("{}: {e:#}", found.name));
                    continue;
                }
            };
            done.left_out += left_out;
            // Tasks are read on their own (`parse` keeps those with a
            // start among its events).
            let mut events = crate::sync::ical::parse(&text).events;
            events.retain(|e| !e.task);
            let todos = crate::sync::ical::parse_tasks(&text);
            drop(text);
            if !events.is_empty() {
                match self.import_events(events, calendar, Some(cancel)) {
                    Ok(e) => {
                        done.stopped |= e.stopped;
                        done.events += e.added + e.replaced;
                        done.already += e.already;
                        done.failed += e.failed;
                        if let Some(err) = e.first_error {
                            done.first_error
                                .get_or_insert_with(|| format!("{}: {err}", found.name));
                        }
                    }
                    Err(e) => {
                        done.first_error
                            .get_or_insert_with(|| format!("{}: {e:#}", found.name));
                    }
                }
            }
            if cancel.load(Ordering::Relaxed) {
                done.stopped = true;
                break;
            }
            if !todos.is_empty() {
                match self.import_tasks(todos, tasks, Some(cancel)) {
                    Ok(t) => {
                        done.stopped |= t.stopped;
                        done.tasks += t.added + t.replaced;
                        done.already += t.already;
                        done.failed += t.failed;
                        if let Some(err) = t.first_error {
                            done.first_error
                                .get_or_insert_with(|| format!("{}: {err}", found.name));
                        }
                    }
                    Err(e) => {
                        done.first_error
                            .get_or_insert_with(|| format!("{}: {e:#}", found.name));
                    }
                }
            }
        }
        Ok(done)
    }

    /// Adds the OpenPGP keys found in another app (Thunderbird's) to the
    /// keyring: `password` is its Primary Password where one is set, or a
    /// key's own passphrase.
    pub fn import_found_keys(
        &self,
        keys: &FoundKeys,
        password: &str,
    ) -> Result<crate::manage::openpgp::KeysImported> {
        let mut ring = crate::manage::openpgp::Keyring::clone(&self.keyring());
        let done = thunderbird::import_keys(&mut ring, keys, password)?;
        self.set_keyring(ring)?;
        Ok(done)
    }
}

/// How importing another app's calendars went.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedCalendars {
    /// Events and tasks added or replaced (by UID).
    pub events: usize,
    pub tasks: usize,
    /// Items the server had already, left as they are.
    pub already: usize,
    /// Items the server wouldn't take.
    pub failed: usize,
    /// Items that couldn't be read, or past what's read of a calendar.
    pub left_out: usize,
    pub stopped: bool,
    pub first_error: Option<String>,
}

impl ImportedCalendars {
    pub fn notice(&self) -> String {
        let mut text = t!(
            "manage-importers-imported-calendars",
            events = self.events,
            tasks = self.tasks
        );
        let mut add = |more: String| text = crate::i18n::sentences(&text, &more);
        if self.already > 0 {
            add(t!(
                "manage-importers-calendar-already",
                count = self.already
            ));
        }
        if self.left_out > 0 {
            add(t!(
                "manage-importers-calendar-left-out",
                count = self.left_out
            ));
        }
        if self.failed > 0 {
            add(t!("manage-importers-calendar-failed", count = self.failed));
        }
        if let Some(e) = &self.first_error {
            add(t!("manage-importers-failed", error = e.clone()));
        }
        if self.stopped {
            add(t!("manage-archive-the-import-was-stopped").to_owned());
        }
        text
    }
    pub fn ok(&self) -> bool {
        self.first_error.is_none() && self.failed == 0
    }
}

/// What adding found filters as rules does: the rules to add, and the
/// filters left for accounts not added yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RulesFound {
    pub rules: Vec<crate::manage::organize::Rule>,
    /// Rules of accounts Picacho doesn't have yet.
    pub waiting: usize,
    /// Filters that couldn't be rules.
    pub left_out: usize,
    /// Rules that were there already.
    pub already: usize,
}

impl RulesFound {
    pub fn notice(&self) -> String {
        let mut text = t!("manage-importers-imported-rules", count = self.rules.len());
        let mut add = |more: String| text = crate::i18n::sentences(&text, &more);
        if self.already > 0 {
            add(t!("manage-importers-rules-already", count = self.already));
        }
        if self.waiting > 0 {
            add(t!("manage-importers-rules-waiting", count = self.waiting));
        }
        if self.left_out > 0 {
            add(t!("manage-importers-rules-left-out", count = self.left_out));
        }
        text
    }
}

/// The rules `filters` make here: each for the account of its address
/// among `accounts` (one rule for each where several are), with its move
/// and copy folders as that account's server names them; those of Local
/// Folders no account delivers to for every account, turned off. Rules
/// already among `existing` aren't made again; rules for accounts not
/// added yet wait (and are counted).
pub fn found_rules_for(
    filters: &[FoundFilters],
    accounts: &[Account],
    folders: &dyn Fn(&str) -> Vec<RemoteFolder>,
    existing: &[crate::manage::organize::Rule],
) -> RulesFound {
    use crate::manage::organize::RuleAction;
    let mut out = RulesFound::default();
    for found in filters {
        out.left_out += found.left_out;
        let targets: Vec<&Account> = accounts
            .iter()
            .filter(|a| {
                found
                    .emails
                    .iter()
                    .any(|e| a.email.trim().eq_ignore_ascii_case(e.trim()))
            })
            .collect();
        if !found.emails.is_empty() && targets.is_empty() {
            out.waiting += found.rules.len();
            continue;
        }
        let mut made: Vec<crate::manage::organize::Rule> = Vec::new();
        if targets.is_empty() {
            for rule in &found.rules {
                made.push(crate::manage::organize::Rule {
                    enabled: false,
                    ..rule.clone()
                });
            }
        }
        for a in targets {
            let theirs = folders(&a.id);
            // A path of names as the server names the folder.
            // Thunderbird's URIs part names with `/` whatever the server's
            // delimiter is (`.` on Dovecot and Courier, say).
            let named = |path: &str| -> String {
                theirs
                    .iter()
                    .find(|f| f.name.eq_ignore_ascii_case(path))
                    .or_else(|| {
                        theirs
                            .iter()
                            .find(|f| f.name.replace('.', "/").eq_ignore_ascii_case(path))
                    })
                    .map(|f| f.name.clone())
                    .unwrap_or_else(|| path.to_owned())
            };
            for rule in &found.rules {
                let mut rule = rule.clone();
                rule.account = a.id.clone();
                for action in rule.actions.iter_mut() {
                    match action {
                        RuleAction::MoveTo(path) | RuleAction::CopyTo(path) => *path = named(path),
                        _ => {}
                    }
                }
                made.push(rule);
            }
        }
        for rule in made {
            let same = |r: &crate::manage::organize::Rule| {
                crate::manage::organize::Rule {
                    enabled: rule.enabled,
                    ..r.clone()
                } == rule
            };
            if existing.iter().any(same) || out.rules.iter().any(same) {
                out.already += 1;
            } else {
                out.rules.push(rule);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A profile's signature file is read inside it, but never through a
    /// link, nor from where secrets are kept, nor past its size.
    #[test]
    fn signature_files_are_read_only_where_signatures_are() {
        let root = crate::sys::temp_dir().join(format!("picacho-sig-{}", uuid::Uuid::new_v4()));
        let profile = root.join("profile");
        let secrets = root.join(".ssh");
        crate::sys::fs::create_dir_all(&profile).unwrap();
        crate::sys::fs::create_dir_all(&secrets).unwrap();
        crate::sys::fs::write(profile.join("sig.txt"), "-- \nAna").unwrap();
        crate::sys::fs::write(secrets.join("id_ed25519"), "PRIVATE KEY").unwrap();
        crate::sys::fs::write(profile.join("big.txt"), vec![b'x'; 65 * 1024]).unwrap();
        assert_eq!(
            signature_file(&profile.join("sig.txt"), &profile).as_deref(),
            Some("-- \nAna")
        );
        assert_eq!(signature_file(&secrets.join("id_ed25519"), &profile), None);
        assert_eq!(signature_file(&profile.join("big.txt"), &profile), None);
        #[cfg(unix)]
        {
            let link = profile.join("link.txt");
            std::os::unix::fs::symlink(secrets.join("id_ed25519"), &link).unwrap();
            assert_eq!(signature_file(&link, &profile), None);
        }
        let _ = crate::sys::fs::remove_dir_all(root);
    }

    #[test]
    fn mailbox_names_say_their_standard_folders() {
        assert_eq!(standard_folder("INBOX"), Some(Folder::Inbox));
        assert_eq!(standard_folder("Sent Items"), Some(Folder::Sent));
        assert_eq!(standard_folder("Deleted Messages"), Some(Folder::Trash));
        assert_eq!(standard_folder("Junk E-mail"), Some(Folder::Junk));
        assert_eq!(standard_folder("Archives"), Some(Folder::Archive));
        assert_eq!(standard_folder("Receipts"), None);
    }

    #[test]
    fn found_accounts_know_their_services() {
        let mut a = FoundAccount {
            email: "ana@gmail.com".into(),
            incoming_host: "imap.gmail.com".into(),
            ..Default::default()
        };
        assert_eq!(a.service(), Service::Gmail);
        a.incoming_host = "outlook.office365.com".into();
        assert_eq!(a.service(), Service::Outlook);
        a.incoming_host = "mail.example.org".into();
        assert_eq!(a.service(), Service::Other);
    }

    #[test]
    fn cards_are_made_from_parts() {
        let card = card_from(
            "Ana",
            "Lima",
            "",
            "Pinal; Inc",
            "line one\nline two",
            &["ana@example.com".into(), "not an address".into()],
            &["+1 555 0100".into()],
        )
        .unwrap();
        assert_eq!(card.name, "Ana Lima");
        assert_eq!(card.emails, ["ana@example.com"]);
        assert_eq!(card.phones, ["+1 555 0100"]);
        assert_eq!(card.org, "Pinal; Inc");
        assert!(card_from("A", "", "", "", "", &[], &[]).is_none());
    }

    #[test]
    fn chosen_folders_of_mail_files_are_found() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-found-{}", uuid::Uuid::new_v4()));
        for sub in ["cur", "new", "tmp", ".Work/cur", ".Work/new", ".Work/tmp"] {
            crate::sys::fs::create_dir_all(dir.join(sub))?;
        }
        crate::sys::fs::write(dir.join("cur/1.a:2,S"), "Subject: a\n\na\n")?;
        crate::sys::fs::write(
            dir.join("old.mbox"),
            "From a@b Mon Jan  1 00:00:00 2024\nSubject: x\n\nx\n",
        )?;
        crate::sys::fs::write(dir.join("notes.txt"), "not mail")?;
        let found = scan_path(&dir)?;
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        let top = file_label(&dir);
        assert_eq!(
            labels,
            [
                top.clone(),
                format!("{top} › Work"),
                format!("{top} › old.mbox")
            ]
        );
        assert_eq!(found.mailboxes[0].messages, 1);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    fn mailbox(path: &[&str]) -> FoundMailbox {
        FoundMailbox {
            path: path.iter().map(|s| s.to_string()).collect(),
            source: MailSource::Mbox(PathBuf::new()),
            messages: 0,
            bytes: 0,
        }
    }

    /// Mailboxes keep their tree inside `Imported`; names no folder may
    /// have are made ones it may, never leaving the tree, and a tree too
    /// deep is joined at the deepest level allowed.
    #[test]
    fn mailboxes_have_local_folders_of_their_names() {
        use super::super::local_folders::MAX_DEPTH;
        let to = local_folder_for(&mailbox(&["Local Folders", "Inbox", "Receipts"])).unwrap();
        assert_eq!(
            to.parts(),
            ["Imported", "Local Folders", "Inbox", "Receipts"]
        );
        let to =
            local_folder_for(&mailbox(&["../..", "a/b", "cur", "CON", " .hidden. ", ""])).unwrap();
        assert_eq!(
            to.parts(),
            ["Imported", "_", "a_b", "_cur", "_CON", "hidden"]
        );
        let deep: Vec<String> = (0..30).map(|i| format!("L{i}")).collect();
        let deep: Vec<&str> = deep.iter().map(String::as_str).collect();
        let to = local_folder_for(&mailbox(&deep)).unwrap();
        assert_eq!(to.parts().len(), MAX_DEPTH);
        assert_eq!(to.parts()[MAX_DEPTH - 2], "L13");
        assert!(to.name().starts_with("L14 - L15 - "));
        assert!(to.name().len() <= super::super::local_folders::MAX_NAME);
        assert_eq!(
            local_folder_for(&mailbox(&[])).unwrap().parts(),
            ["Imported"]
        );
    }

    /// Another app's mailboxes go into Local Folders with their tree and
    /// marks; importing again adds nothing twice, and a stop keeps what
    /// was done.
    #[test]
    fn found_mailboxes_import_into_local_folders() -> Result<()> {
        use super::super::archive::write_mbox_message;
        let root =
            crate::sys::temp_dir().join(format!("picacho-found-local-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(
            &root.join("data"),
        )?));
        let files = root.join("other-app");
        crate::sys::fs::create_dir_all(&files)?;
        // An mbox, as Thunderbird keeps one: a read message, an unread
        // flagged one, one marked deleted, and the first again.
        let one = b"From: a@x\r\nSubject: One\r\nMessage-ID: <1@x>\r\nStatus: RO\r\n\r\none\r\n";
        let two = b"From: b@x\r\nSubject: Two\r\nMessage-ID: <2@x>\r\nStatus: O\r\nX-Status: F\r\n\r\ntwo\r\n";
        let gone = b"From: c@x\r\nSubject: Gone\r\nMessage-ID: <3@x>\r\nStatus: RO\r\nX-Status: D\r\n\r\ngone\r\n";
        let mut mbox = Vec::new();
        for raw in [&one[..], &two[..], &gone[..], &one[..]] {
            write_mbox_message(&mut mbox, raw, "a@x", 1_704_103_200)?;
        }
        let inbox = files.join("Inbox");
        crate::sys::fs::write(&inbox, &mbox)?;
        // A Maildir beside it, a subfolder of the inbox there.
        let receipts = files.join("Receipts");
        for sub in ["cur", "new", "tmp"] {
            crate::sys::fs::create_dir_all(receipts.join(sub))?;
        }
        crate::sys::fs::write(
            receipts.join("cur/1.a:2,S"),
            "From: shop@x\nSubject: Receipt\nMessage-ID: <r@x>\n\nPaid\n",
        )?;
        let mailboxes = vec![
            FoundMailbox {
                path: vec!["Local Folders".into(), "Inbox".into()],
                source: MailSource::Mbox(inbox),
                messages: 0,
                bytes: 0,
            },
            FoundMailbox {
                path: vec!["Local Folders".into(), "Inbox".into(), "Receipts".into()],
                source: MailSource::Folder(receipts),
                messages: 1,
                bytes: 0,
            },
            FoundMailbox {
                path: vec!["Local Folders".into(), "Missing".into()],
                source: MailSource::Mbox(files.join("nowhere")),
                messages: 0,
                bytes: 0,
            },
        ];
        let stop = AtomicBool::new(false);
        let started = std::sync::Mutex::new(Vec::new());
        let into = ImportInto::LocalFolders;
        let done = b.import_found(&into, &mailboxes, &stop, &|i| {
            started.lock().unwrap().push(i)
        })?;
        assert_eq!(*started.lock().unwrap(), [0, 1, 2]);
        assert_eq!(done.moved.done, 4);
        assert_eq!(done.already, 1, "the repeat in the same file");
        assert_eq!(done.moved.marked_deleted, 1);
        assert_eq!(done.mailboxes, 2);
        assert!(
            done.first_error
                .as_deref()
                .is_some_and(|e| e.contains("Missing"))
        );
        assert!(!done.ok() && !done.stopped);
        assert_eq!(done.local, Some(FolderPath::new(&[IMPORT_PARENT])?));

        let inbox_to = FolderPath::new(&["Imported", "Local Folders", "Inbox"])?;
        let receipts_to = inbox_to.child("Receipts")?;
        let mut listed = b.local_messages(&inbox_to)?;
        listed.sort_by(|x, y| x.summary.subject.cmp(&y.summary.subject));
        let marks: Vec<(&str, bool, bool)> = listed
            .iter()
            .map(|m| (m.summary.subject.as_str(), m.read, m.starred))
            .collect();
        assert_eq!(
            marks,
            [
                ("Gone", true, false),
                ("One", true, false),
                ("Two", false, true)
            ]
        );
        assert_eq!(b.local_messages(&receipts_to)?.len(), 1);
        // Indexed as they were written: listing read nothing again.
        let dir = inbox_to.dir(&b.local_root());
        let indexed = b.store.local_index(&dir.to_string_lossy())?;
        assert_eq!(indexed.len(), 3);
        assert!(indexed.iter().all(|r| r.data.contains("message_id")));

        // Again: everything is there already.
        let again = b.import_found(&into, &mailboxes[..2], &stop, &|_| {})?;
        assert_eq!((again.moved.done, again.already), (0, 5));
        assert!(again.ok());
        assert_eq!(b.local_messages(&inbox_to)?.len(), 3);

        // Stopped before it starts: nothing done, said so, not a failure.
        stop.store(true, Ordering::Relaxed);
        let stopped = b.import_found(&into, &mailboxes, &stop, &|_| {})?;
        assert!(stopped.stopped && stopped.ok());
        assert_eq!(stopped.moved.done, 0);
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(root);
        Ok(())
    }

    /// A Gmail mbox's labels go into Local Folders together, in one
    /// reading of the file: each message into each of its labels' folders
    /// with its marks; importing again adds nothing twice.
    #[test]
    fn takeout_labels_import_into_local_folders_in_one_pass() -> Result<()> {
        let root =
            crate::sys::temp_dir().join(format!("picacho-takeout-local-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(
            &root.join("data"),
        )?));
        crate::sys::fs::create_dir_all(&root)?;
        let file = root.join("All mail.mbox");
        crate::sys::fs::write(&file, takeout::tests::sample_mbox())?;
        let found = scan_path(&file)?;
        assert_eq!(found.app, App::GoogleTakeout);
        assert_eq!(units(&found.mailboxes), [vec![0, 1, 2, 3, 4]]);
        let started = std::sync::Mutex::new(Vec::new());
        let stop = AtomicBool::new(false);
        let done = b.import_found(&ImportInto::LocalFolders, &found.mailboxes, &stop, &|i| {
            started.lock().unwrap().push(i)
        })?;
        assert_eq!(*started.lock().unwrap(), [0], "one pass for the file");
        assert!(done.ok(), "{done:?}");
        assert_eq!((done.moved.done, done.mailboxes), (5, 5));
        let folder = |names: &[&str]| -> Result<Vec<(String, bool, bool)>> {
            let mut parts = vec![IMPORT_PARENT, "ana@gmail.com"];
            parts.extend_from_slice(names);
            let mut listed: Vec<(String, bool, bool)> = b
                .local_messages(&FolderPath::new(&parts)?)?
                .into_iter()
                .map(|m| (m.summary.subject, m.read, m.starred))
                .collect();
            listed.sort();
            Ok(listed)
        };
        assert_eq!(folder(&["Inbox"])?, [("m0".to_owned(), true, false)]);
        assert_eq!(
            folder(&["Work", "Clients"])?,
            [("m0".to_owned(), true, false)]
        );
        assert_eq!(folder(&["Sent"])?, [("m2".to_owned(), false, true)]);
        assert_eq!(folder(&["Trash"])?, [("m3".to_owned(), true, false)]);
        assert_eq!(folder(&["Archive"])?, [("m1".to_owned(), true, false)]);
        // Again: everything is there already.
        let again = b.import_found(&ImportInto::LocalFolders, &found.mailboxes, &stop, &|_| {})?;
        assert_eq!((again.moved.done, again.already), (0, 5));
        // Stopped: said so, nothing more done.
        stop.store(true, Ordering::Relaxed);
        let stopped =
            b.import_found(&ImportInto::LocalFolders, &found.mailboxes, &stop, &|_| {})?;
        assert!(stopped.stopped && stopped.moved.done == 0);
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(root);
        Ok(())
    }

    /// Filters become each account's rules, their folders named as its
    /// server names them; Local Folders' turned off for every account;
    /// those of accounts not added wait; nothing is added twice.
    #[test]
    fn found_filters_become_each_accounts_rules() {
        use crate::manage::organize::{Condition, Rule, RuleAction, RuleField};
        let rule = |name: &str, action: RuleAction| Rule {
            name: name.into(),
            conditions: vec![Condition::contains(RuleField::From, "rust-lang.org")],
            actions: vec![action],
            enabled: true,
            ..Rule::default()
        };
        let filters = vec![
            FoundFilters {
                name: "ana@example.org".into(),
                emails: vec!["ana@example.org".into()],
                rules: vec![rule("Lists", RuleAction::MoveTo("Lists/rust".into()))],
                left_out: 1,
            },
            FoundFilters {
                name: "Local Folders".into(),
                emails: Vec::new(),
                rules: vec![rule("Mark", RuleAction::MarkRead)],
                left_out: 0,
            },
            FoundFilters {
                name: "bo@example.org".into(),
                emails: vec!["bo@example.org".into()],
                rules: vec![rule("Bo's", RuleAction::Star)],
                left_out: 0,
            },
        ];
        let accounts = vec![Account {
            id: "a1".into(),
            email: "Ana@Example.org".into(),
            ..Account::new(Provider::Imap)
        }];
        let folders = |id: &str| {
            assert_eq!(id, "a1");
            vec![RemoteFolder {
                name: "Lists.rust".into(),
                label: "rust".into(),
                depth: 1,
                nestable: true,
                subscribed: None,
            }]
        };
        let made = found_rules_for(&filters, &accounts, &folders, &[]);
        assert_eq!(made.rules.len(), 2);
        assert_eq!((made.waiting, made.left_out, made.already), (1, 1, 0));
        assert_eq!(made.rules[0].account, "a1");
        assert_eq!(
            made.rules[0].actions,
            [RuleAction::MoveTo("Lists.rust".into())]
        );
        assert!(made.rules[0].enabled);
        assert_eq!(made.rules[1].account, "");
        assert!(!made.rules[1].enabled, "Local Folders': off");
        assert!(made.notice().contains('2'));
        // Again, with those added (one turned on since): nothing twice.
        let mut kept = made.rules.clone();
        kept[1].enabled = true;
        let again = found_rules_for(&filters, &accounts, &folders, &kept);
        assert!(again.rules.is_empty());
        assert_eq!(again.already, 2);
    }

    /// A Thunderbird profile's calendar goes into the calendar chosen (its
    /// series with its changed occurrence as one resource), its tasks
    /// into the task list, done ones into Completed; no invitations.
    #[test]
    fn thunderbird_calendars_import_into_a_calendar() -> Result<()> {
        use crate::sync::caldav;
        let root =
            crate::sys::temp_dir().join(format!("picacho-found-cal-{}", uuid::Uuid::new_v4()));
        let profile = root.join("abc.default");
        crate::sys::fs::create_dir_all(profile.join("calendar-data"))?;
        crate::sys::fs::write(
            profile.join("prefs.js"),
            "user_pref(\"calendar.registry.home.type\", \"storage\");\nuser_pref(\"calendar.registry.home.name\", \"Home\");\n",
        )?;
        thunderbird::calendar::tests::sample_database(&profile.join("calendar-data/local.sqlite"))?;
        let found = thunderbird::scan_profile_dir(&profile, "default").expect("a profile");
        assert_eq!(found.calendars.len(), 1);
        assert!(!found.is_empty());

        let mut b = Backend::new(Arc::new(crate::manage::store::Store::open(
            &root.join("data"),
        )?));
        b.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let puts = Arc::new(std::sync::Mutex::new(Vec::<(String, String)>::new()));
        let seen = puts.clone();
        let (port, server) = crate::sync::dav::test_server(4, move |method, path, body| {
            if method == "PUT" {
                seen.lock()
                    .unwrap()
                    .push((path.to_owned(), body.to_owned()));
                ("201 Created", String::new())
            } else {
                ("404 Not Found", String::new())
            }
        });
        let home = format!("http://127.0.0.1:{port}/cal/");
        b.store.set_preference(
            "calendar_server",
            &serde_json::to_string(&caldav::Server {
                url: format!("http://127.0.0.1:{port}"),
                user: "ana".into(),
                ..Default::default()
            })?,
        )?;
        b.store.set_preference(
            "calendars",
            &serde_json::to_string(&[caldav::Calendar {
                href: home.clone(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            }])?,
        )?;
        let started = std::sync::Mutex::new(Vec::new());
        let done = b.import_found_calendars(
            &found.calendars,
            Some(&home),
            None,
            &AtomicBool::new(false),
            &|i| started.lock().unwrap().push(i),
        )?;
        assert_eq!(*started.lock().unwrap(), [0]);
        assert_eq!((done.events, done.tasks), (2, 2), "{done:?}");
        assert!(done.ok(), "{done:?}");
        server.join().unwrap();
        let puts = puts.lock().unwrap().clone();
        assert_eq!(puts.len(), 4, "{puts:?}");
        assert!(puts.iter().all(|(path, _)| path.starts_with("/cal/")));
        let standup = puts
            .iter()
            .find(|(_, body)| body.contains("UID:standup@tb"))
            .unwrap();
        assert!(standup.1.contains("RECURRENCE-ID"), "with its change");
        assert!(standup.1.contains("BEGIN:VTIMEZONE"), "with its zone");
        // The server is told not to invite anyone.
        assert!(
            standup
                .1
                .lines()
                .filter(|l| l.starts_with("ATTENDEE"))
                .all(|l| l.contains("SCHEDULE-AGENT=CLIENT")),
            "{}",
            standup.1
        );
        assert_eq!(b.stored_event("standup@tb").unwrap().overrides.len(), 1);
        let open: Vec<String> = b
            .calendar_tasks()
            .into_iter()
            .map(|t| t.event.uid)
            .collect();
        assert_eq!(open, ["report@tb"], "the done one isn't to do");
        drop(b);

        // Imported before, from another computer: the server has each
        // already (412 to a new resource), and they're left as they are.
        let mut b = Backend::new(Arc::new(crate::manage::store::Store::open(
            &root.join("data2"),
        )?));
        b.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let (port, server) = crate::sync::dav::test_server(4, |method, _, _| {
            if method == "PUT" {
                ("412 Precondition Failed", String::new())
            } else {
                ("404 Not Found", String::new())
            }
        });
        let home = format!("http://127.0.0.1:{port}/cal/");
        b.store.set_preference(
            "calendar_server",
            &serde_json::to_string(&caldav::Server {
                url: format!("http://127.0.0.1:{port}"),
                user: "ana".into(),
                ..Default::default()
            })?,
        )?;
        b.store.set_preference(
            "calendars",
            &serde_json::to_string(&[caldav::Calendar {
                href: home.clone(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            }])?,
        )?;
        let again = b.import_found_calendars(
            &found.calendars,
            Some(&home),
            None,
            &AtomicBool::new(false),
            &|_| {},
        )?;
        server.join().unwrap();
        assert_eq!(
            (again.events, again.tasks, again.already),
            (0, 0, 4),
            "{again:?}"
        );
        assert!(again.ok(), "{again:?}");
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(root);
        Ok(())
    }

    /// A stop before the first calendar does nothing, and says so.
    #[test]
    fn a_stopped_calendar_import_does_nothing() -> Result<()> {
        let root =
            crate::sys::temp_dir().join(format!("picacho-found-stop-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(crate::manage::store::Store::open(&root)?));
        let calendars = [FoundCalendar {
            name: "Nowhere".into(),
            events: 1,
            tasks: 0,
            source: CalendarSource::Thunderbird {
                db: root.join("missing.sqlite"),
                id: "x".into(),
            },
        }];
        let done =
            b.import_found_calendars(&calendars, None, None, &AtomicBool::new(true), &|_| {})?;
        assert!(done.stopped && done.ok());
        // Not stopped: the missing database is said, the rest goes on.
        let done =
            b.import_found_calendars(&calendars, None, None, &AtomicBool::new(false), &|_| {})?;
        assert!(
            done.first_error
                .as_deref()
                .is_some_and(|e| e.contains("Nowhere"))
        );
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(root);
        Ok(())
    }
}
