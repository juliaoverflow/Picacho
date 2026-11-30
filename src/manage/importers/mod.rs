//! Moving from another mail app: what Thunderbird, Apple Mail and Outlook
//! keep on this computer, found and brought into Picacho.
//!
//! `scan` looks where each app keeps its profiles (and `scan_path` in a
//! folder or file chosen by hand) and reads, without changing anything
//! there:
//!
//! - accounts' settings (servers, ports, security, user names, names and
//!   signatures), which Settings offers to set up, one at a time, through
//!   the usual account setup with the fields filled in (passwords aren't
//!   read: Thunderbird and Outlook keep them encrypted, Apple Mail in the
//!   system's keychain);
//! - mailboxes kept on this computer (mbox files, Maildir folders, Apple
//!   Mail's `.emlx`, Outlook's PST files), which `Backend::import_found`
//!   adds to an account's server as imports do (`archive`), each into the
//!   folder of the same name;
//! - address books (Thunderbird's, Apple's Contacts), added to Picacho's
//!   contacts.
//!
//! Each app's own layout is in its module: `thunderbird`, `apple_mail`
//! and `outlook` (PST files with `outlook-pst`, accounts from the Windows
//! registry).
use super::archive::{MboxMessage, MboxStatus, Moved};
use super::*;
use crate::sync::carddav::Card;
use std::path::{Path, PathBuf};

#[path = "apple_mail.rs"]
mod apple_mail;
#[path = "outlook.rs"]
pub(crate) mod outlook;
#[path = "thunderbird.rs"]
mod thunderbird;

/// The other mail apps Picacho imports from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum App {
    Thunderbird,
    AppleMail,
    Outlook,
    /// Mail files chosen by hand (a Maildir, mbox files).
    Files,
}

impl App {
    pub fn label(self) -> &'static str {
        match self {
            Self::Thunderbird => "Thunderbird",
            Self::AppleMail => "Apple Mail",
            Self::Outlook => "Outlook",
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
            note: None,
        }
    }
    /// Whether anything was found in it.
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty() && self.mailboxes.is_empty() && self.address_books.is_empty()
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
    pub cards: Vec<Card>,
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

/// The folder imported mail that isn't in a standard folder goes under.
pub const IMPORT_PARENT: &str = "Imported";

/// Every profile of the other apps found where they keep them.
pub fn scan() -> Vec<FoundProfile> {
    let mut found = Vec::new();
    found.extend(thunderbird::scan());
    found.extend(apple_mail::scan());
    found.extend(outlook::scan());
    found.retain(|p| !p.is_empty() || p.note.is_some());
    found
}

/// What `path` holds, chosen by hand: a Thunderbird profile folder, an
/// Apple Mail folder or exported mailbox, an Outlook PST file, a Maildir
/// or an mbox file.
pub fn scan_path(path: &Path) -> Result<FoundProfile> {
    if path.is_file() {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "pst" {
            return outlook::scan_pst(path);
        }
        ensure!(ext != "ost", t!("manage-importers-ost-unsupported"));
        let name = file_label(path);
        let mut profile = FoundProfile::new(App::Files, name.clone(), path);
        profile.mailboxes.push(FoundMailbox {
            path: vec![name],
            source: MailSource::Mbox(path.to_owned()),
            messages: 0,
            bytes: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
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
    let Ok(entries) = std::fs::read_dir(dir) else {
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
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut start))
        .is_ok()
        && &start == b"From "
}

/// A file's size, 0 when unknown.
fn size_of(path: &Path) -> u64 {
    std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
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

/// How an import of another app's mail went, mailbox by mailbox.
#[derive(Clone, Debug, Default)]
pub struct ImportedMail {
    pub moved: Moved,
    pub mailboxes: usize,
    /// The first mailbox that couldn't be imported, and why.
    pub first_error: Option<String>,
}

impl ImportedMail {
    pub fn notice(&self) -> String {
        let text = t!(
            "manage-importers-imported-mail",
            count = self.moved.done,
            mailboxes = self.mailboxes
        );
        let text = if self.moved.skipped > 0 {
            crate::i18n::sentences(
                &text,
                &t!("manage-importers-skipped", count = self.moved.skipped),
            )
        } else {
            text
        };
        match &self.first_error {
            Some(e) => {
                crate::i18n::sentences(&text, &t!("manage-importers-failed", error = e.clone()))
            }
            None => text,
        }
    }
}

impl Backend {
    /// Adds `mailboxes` to account `a`'s server: each into the standard
    /// folder its name says, or else a folder of its name inside
    /// `IMPORT_PARENT` (made where missing). `progress` is told each
    /// mailbox as it starts (its index).
    pub fn import_found(
        &self,
        a: &Account,
        mailboxes: &[FoundMailbox],
        cancel: &AtomicBool,
        progress: &dyn Fn(usize),
    ) -> Result<ImportedMail> {
        let mut done = ImportedMail::default();
        let mut folders: Vec<RemoteFolder> = self.store.folders(&a.id);
        for (i, mailbox) in mailboxes.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                bail!(t!("manage-archive-the-import-was-stopped"));
            }
            progress(i);
            let target = match mailbox.standard() {
                Some(folder) => Ok(Mailbox::Standard(folder)),
                None => self.import_folder(a, mailbox, &mut folders),
            };
            let result = target.and_then(|target| {
                self.import_stream(a, &target, cancel, &mut |add| match &mailbox.source {
                    MailSource::Mbox(path) | MailSource::Folder(path) => {
                        super::archive::read_mail_path(path, add).map(drop)
                    }
                    MailSource::Pst { file, folder } => {
                        outlook::read_pst_folder(file, folder, super::archive::MAX_IMPORT, add)
                            .map(drop)
                    }
                })
            });
            match result {
                Ok(moved) => {
                    done.moved.done += moved.done;
                    done.moved.skipped += moved.skipped;
                    done.moved.marked_deleted += moved.marked_deleted;
                    done.mailboxes += 1;
                }
                Err(e) if cancel.load(Ordering::Relaxed) => return Err(e),
                Err(e) => {
                    if done.first_error.is_none() {
                        done.first_error = Some(format!("{}: {e:#}", mailbox.label()));
                    }
                }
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

    /// Adds the cards of `books` to the contacts kept on this computer.
    pub fn import_found_contacts(&self, books: &[FoundBook]) -> Result<usize> {
        let cards: Vec<Card> = books.iter().flat_map(|b| b.cards.iter().cloned()).collect();
        self.import_cards(cards)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let dir = std::env::temp_dir().join(format!("picacho-found-{}", uuid::Uuid::new_v4()));
        for sub in ["cur", "new", "tmp", ".Work/cur", ".Work/new", ".Work/tmp"] {
            std::fs::create_dir_all(dir.join(sub))?;
        }
        std::fs::write(dir.join("cur/1.a:2,S"), "Subject: a\n\na\n")?;
        std::fs::write(
            dir.join("old.mbox"),
            "From a@b Mon Jan  1 00:00:00 2024\nSubject: x\n\nx\n",
        )?;
        std::fs::write(dir.join("notes.txt"), "not mail")?;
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
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }
}
