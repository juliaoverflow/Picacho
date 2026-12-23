//! GNOME's Evolution. Its settings are in `~/.config/evolution`: a
//! `.source` key file per account, identity, outgoing server, signature,
//! address book and calendar in `sources/` (each named by its UID), and
//! the message filters in `mail/filters.xml` (`filters`). What it keeps
//! is in `~/.local/share/evolution`: the mail On This Computer in
//! `mail/local` (a Maildir, its folders Maildir++ `.Name` folders), the
//! address books' cards in `addressbook/<uid>/contacts.db` (SQLite, each
//! card's whole vCard), calendars and task lists in
//! `calendar/<uid>/calendar.ics` and `tasks/<uid>/tasks.ics`, and
//! signatures in `signatures/<uid>`. IMAP accounts' offline copies are in
//! `~/.cache/evolution/mail/<account's uid>/folders/`, a folder per mail
//! folder (subfolders in `subfolders/`), a file per message in `cur/`
//! (in two-character folders), its marks in `folders.db` beside them.
//! The Flatpak keeps the same in `~/.var/app/org.gnome.Evolution`, and
//! Evolution 2 kept everything in `~/.evolution` (mbox files, `.sbd`
//! subfolders, as Thunderbird does).
//!
//! Passwords are in the system's keyring and aren't read. Address books
//! of Evolution 3.6 and older (Berkeley DB files) can't be read, and are
//! said so.
use super::super::{archive, mail_files};
use super::keyfile::KeyFile;
use super::packed;
use super::*;
use std::collections::HashMap;

#[path = "evolution_filters.rs"]
mod filters;

/// The largest signature file read.
const MAX_SIGNATURE: u64 = 64 * 1024;
/// How deep cache folders are followed.
const MAX_DEPTH: usize = 32;
/// The most sources read.
const MAX_SOURCES: usize = 4096;

/// Where one Evolution keeps its settings, data and caches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Install {
    pub config: Option<PathBuf>,
    pub data: Option<PathBuf>,
    pub cache: Option<PathBuf>,
    /// Evolution 2's `~/.evolution`.
    pub legacy: Option<PathBuf>,
}

impl Install {
    /// The folder it's shown as being in.
    fn shown_path(&self) -> PathBuf {
        self.data
            .clone()
            .or_else(|| self.config.clone())
            .or_else(|| self.legacy.clone())
            .unwrap_or_default()
    }
}

/// Evolution's own folders and the Flatpak's.
fn installs() -> Vec<Install> {
    let Some(base) = directories::BaseDirs::new() else {
        return Vec::new();
    };
    let home = base.home_dir();
    let flatpak = home.join(".var/app/org.gnome.Evolution");
    let mut out = Vec::new();
    for (config, data, cache) in [
        (
            base.config_dir().join("evolution"),
            base.data_dir().join("evolution"),
            base.cache_dir().join("evolution"),
        ),
        (
            flatpak.join("config/evolution"),
            flatpak.join("data/evolution"),
            flatpak.join("cache/evolution"),
        ),
    ] {
        let install = Install {
            config: config.is_dir().then_some(config),
            data: data.is_dir().then_some(data),
            cache: cache.is_dir().then_some(cache),
            legacy: None,
        };
        if install.config.is_some() || install.data.is_some() {
            out.push(install);
        }
    }
    let legacy = home.join(".evolution");
    if legacy.join("mail").is_dir() {
        out.push(Install {
            legacy: Some(legacy),
            ..Install::default()
        });
    }
    out
}

/// Every Evolution found.
pub(super) fn scan() -> Vec<FoundProfile> {
    installs()
        .into_iter()
        .map(|i| scan_install(&i, "Evolution"))
        .filter(|p| !p.is_empty() || p.note.is_some())
        .collect()
}

/// What a folder chosen by hand holds of Evolution's: its settings,
/// data or cache folder (the others found beside it), the Flatpak's
/// folder, or Evolution 2's `.evolution`.
pub(super) fn scan_dir(dir: &Path) -> Option<FoundProfile> {
    let install = install_at(dir)?;
    let profile = scan_install(&install, &file_label(dir));
    (!profile.is_empty() || profile.note.is_some()).then_some(profile)
}

/// The Evolution `dir` is part of, with the folders beside it.
fn install_at(dir: &Path) -> Option<Install> {
    let existing = |p: PathBuf| p.is_dir().then_some(p);
    let is_config = |d: &Path| d.join("sources").is_dir();
    let is_data = |d: &Path| {
        d.join("mail/local").is_dir()
            || d.join("addressbook").is_dir()
            || d.join("calendar").is_dir()
    };
    // The Flatpak's own folder.
    if dir.join("config/evolution").is_dir() || dir.join("data/evolution").is_dir() {
        return Some(Install {
            config: existing(dir.join("config/evolution")),
            data: existing(dir.join("data/evolution")),
            cache: existing(dir.join("cache/evolution")),
            legacy: None,
        });
    }
    // Evolution 2's.
    let evolution2 = dir.join("mail/local").is_dir()
        && !dir.join("mail/local/cur").is_dir()
        && dir.join("mail/config").is_dir();
    if evolution2 || file_label(dir) == ".evolution" {
        return Some(Install {
            legacy: Some(dir.to_owned()),
            ..Install::default()
        });
    }
    // One of the three: the others where Evolution (or the Flatpak) puts
    // them beside it, `~/.config` and `~/.local/share` and `~/.cache`, or
    // the Flatpak's `config`, `data` and `cache`.
    let beside = |kind: &str| -> Option<PathBuf> {
        let parent = dir.parent()?;
        let grand = parent.parent()?;
        let (home_rel, flatpak_rel) = match kind {
            "config" => (".config/evolution", "config/evolution"),
            "data" => (".local/share/evolution", "data/evolution"),
            _ => (".cache/evolution", "cache/evolution"),
        };
        // `~/.local/share/evolution`: two up is home; `~/.config/evolution`:
        // one up.
        [
            grand.join(home_rel),
            parent.join(home_rel),
            grand.parent().map(|g| g.join(home_rel)).unwrap_or_default(),
            grand.join(flatpak_rel),
        ]
        .into_iter()
        .find(|p| p.is_dir())
    };
    if is_config(dir) {
        return Some(Install {
            config: Some(dir.to_owned()),
            data: beside("data"),
            cache: beside("cache"),
            legacy: None,
        });
    }
    if is_data(dir) {
        return Some(Install {
            config: beside("config"),
            data: Some(dir.to_owned()),
            cache: beside("cache"),
            legacy: None,
        });
    }
    None
}

/// A `.source` file, by its UID.
struct Source {
    uid: String,
    file: KeyFile,
}

/// The sources in a settings folder's `sources/`.
fn sources(config: &Path) -> HashMap<String, KeyFile> {
    let mut out = HashMap::new();
    let Ok(entries) = crate::sys::fs::read_dir(config.join("sources")) else {
        return out;
    };
    for entry in entries.flatten().take(MAX_SOURCES) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(uid) = name.strip_suffix(".source") else {
            continue;
        };
        if let Some(file) = KeyFile::read(&entry.path()) {
            out.insert(uid.to_owned(), file);
        }
    }
    out
}

/// What one Evolution has: accounts, mail, address books, calendars and
/// filters.
pub(super) fn scan_install(install: &Install, name: &str) -> FoundProfile {
    let mut profile = FoundProfile::new(App::Evolution, name, install.shown_path());
    let sources = install.config.as_deref().map(sources).unwrap_or_default();
    let mut ordered: Vec<Source> = sources
        .iter()
        .map(|(uid, file)| Source {
            uid: uid.clone(),
            file: file.clone(),
        })
        .collect();
    ordered.sort_by(|a, b| {
        a.file
            .text("Data Source", "DisplayName")
            .cmp(&b.file.text("Data Source", "DisplayName"))
            .then_with(|| a.uid.cmp(&b.uid))
    });
    let display = |uid: &str| -> String {
        sources
            .get(uid)
            .map(|s| s.text("Data Source", "DisplayName"))
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| uid.to_owned())
    };
    // Accounts, and their offline copies.
    let mut account_emails: HashMap<String, String> = HashMap::new();
    for source in &ordered {
        let Some(backend) = source.file.get("Mail Account", "BackendName") else {
            continue;
        };
        let identity = source.file.text("Mail Account", "IdentityUid");
        let identity = sources.get(&identity).or_else(|| {
            // Older sources name the account as the identity's parent.
            sources.values().find(|s| {
                s.get("Data Source", "Parent") == Some(&source.uid)
                    && s.group("Mail Identity").is_some()
            })
        });
        let email = identity
            .map(|i| i.text("Mail Identity", "Address"))
            .unwrap_or_default();
        if email.contains('@') {
            account_emails.insert(source.uid.clone(), email.clone());
        }
        let label = {
            let n = display(&source.uid);
            if n == source.uid && email.contains('@') {
                email.clone()
            } else {
                n
            }
        };
        match backend {
            "imapx" | "pop" => {
                if let Some(identity) = identity
                    && let Some(account) = account_of(source, identity, &sources, install)
                {
                    profile.accounts.push(account);
                }
                if backend == "imapx"
                    && let Some(cache) = &install.cache
                {
                    let root = cache.join("mail").join(&source.uid);
                    cache_folders(&root, &label, &mut profile.mailboxes);
                }
            }
            // Mail kept in files elsewhere: a Maildir, an mbox, a spool.
            "maildir" | "mbox" | "spool" | "spooldir" | "mh" => {
                let path = source
                    .file
                    .groups()
                    .filter(|g| g.ends_with(" Backend"))
                    .find_map(|g| source.file.get(g, "Path").map(str::to_owned));
                if let Some(path) = path.filter(|p| !p.is_empty()) {
                    let path = PathBuf::from(super::keyfile::expand_env(&path));
                    files_in(&path, vec![label.clone()], 0, &mut profile.mailboxes);
                }
            }
            _ => {}
        }
    }
    // On This Computer.
    if let Some(data) = &install.data {
        let local = data.join("mail/local");
        let label = t!("manage-importers-evolution-on-this-computer").to_owned();
        if mail_files::is_maildir(&local) {
            local_maildir(&local, &label, &mut profile.mailboxes);
        } else if local.is_dir() {
            super::thunderbird::mail_folders(&local, vec![label], false, 0, &mut profile.mailboxes);
        }
    }
    if let Some(legacy) = &install.legacy {
        let local = legacy.join("mail/local");
        let label = t!("manage-importers-evolution-on-this-computer").to_owned();
        super::thunderbird::mail_folders(&local, vec![label], false, 0, &mut profile.mailboxes);
    }
    // Address books.
    let personal = t!("manage-importers-evolution-personal").to_owned();
    let mut old_books = false;
    if let Some(data) = &install.data {
        let (books, old) = address_books(&data.join("addressbook"), &display, &personal);
        profile.address_books = books;
        old_books |= old;
    }
    if let Some(legacy) = &install.legacy {
        old_books |= legacy
            .join("addressbook/local/system/addressbook.db")
            .is_file();
    }
    if old_books && profile.address_books.is_empty() {
        profile.note = Some(t!("manage-importers-evolution-old-address-book").to_owned());
    }
    // Calendars and task lists.
    if let Some(data) = &install.data {
        for (folder, file, events) in [
            ("calendar", "calendar.ics", true),
            ("tasks", "tasks.ics", false),
        ] {
            profile.calendars.extend(calendars(
                &data.join(folder),
                file,
                events,
                &display,
                &personal,
            ));
        }
    }
    if let Some(legacy) = &install.legacy {
        for (path, events) in [
            ("calendar/local/system/calendar.ics", true),
            ("tasks/local/system/tasks.ics", false),
        ] {
            let file = legacy.join(path);
            if let Some(found) = calendar_file(&file, &personal, events) {
                profile.calendars.push(found);
            }
        }
    }
    // Filters.
    if let Some(config) = &install.config
        && let Some(found) = filters::read(&config.join("mail/filters.xml"), &account_emails)
    {
        profile.filters = found;
    }
    profile
}

/// An IMAP or POP3 account's settings: its source, its identity's, and its
/// outgoing server's.
fn account_of(
    account: &Source,
    identity: &KeyFile,
    sources: &HashMap<String, KeyFile>,
    install: &Install,
) -> Option<FoundAccount> {
    let email = identity.text("Mail Identity", "Address");
    if !email.contains('@') {
        return None;
    }
    let pop3 = account.file.get("Mail Account", "BackendName") == Some("pop");
    let a = &account.file;
    let security = a.text("Security", "Method");
    let tls = security == "ssl-on-alternate-port";
    let incoming_port = a
        .number("Authentication", "Port")
        .and_then(|p| u16::try_from(p).ok())
        .filter(|p| *p > 0)
        .unwrap_or(match (pop3, tls) {
            (true, true) => 995,
            (true, false) => 110,
            (false, true) => 993,
            (false, false) => 143,
        });
    let method = a.text("Authentication", "Method").to_ascii_lowercase();
    let username = a.text("Authentication", "User");
    let transport = identity.text("Mail Submission", "TransportUid");
    let transport = sources.get(&transport).or_else(|| {
        sources.values().find(|s| {
            s.get("Data Source", "Parent") == Some(&account.uid)
                && s.group("Mail Transport").is_some()
        })
    });
    let (smtp_host, smtp_port, smtp_tls) = match transport {
        Some(t) if t.get("Mail Transport", "BackendName") == Some("smtp") => {
            let security = t.text("Security", "Method");
            let smtp_tls = match security.as_str() {
                "ssl-on-alternate-port" => Some(true),
                "starttls-on-standard-port" => Some(false),
                _ => None,
            };
            let port = t
                .number("Authentication", "Port")
                .and_then(|p| u16::try_from(p).ok())
                .filter(|p| *p > 0)
                .unwrap_or(if smtp_tls == Some(true) { 465 } else { 587 });
            (t.text("Authentication", "Host"), port, smtp_tls)
        }
        _ => (String::new(), 587, None),
    };
    let signature = signature_of(identity, sources, install);
    Some(FoundAccount {
        name: identity.text("Mail Identity", "Name"),
        pop3,
        incoming_host: a.text("Authentication", "Host"),
        incoming_port,
        incoming_starttls: !tls,
        smtp_host,
        smtp_port,
        smtp_tls,
        username: if username.eq_ignore_ascii_case(&email) {
            String::new()
        } else {
            username
        },
        oauth: method.contains("oauth")
            || matches!(method.as_str(), "google" | "outlook" | "yahoo"),
        signature,
        email,
    })
}

/// An identity's signature: the file of the signature source it names
/// (text or HTML, as Evolution has it), if small enough to be one.
fn signature_of(
    identity: &KeyFile,
    sources: &HashMap<String, KeyFile>,
    install: &Install,
) -> String {
    let uid = identity.text("Mail Identity", "SignatureUid");
    if uid.is_empty() || uid == "none" || uid.contains(['/', '\\']) || uid.starts_with('.') {
        return String::new();
    }
    let Some(source) = sources.get(&uid) else {
        return String::new();
    };
    // Signatures made by a script aren't run.
    if source.get("Mail Signature", "MimeType").is_none() {
        return String::new();
    }
    let Some(data) = &install.data else {
        return String::new();
    };
    let file = data.join("signatures").join(&uid);
    crate::sys::fs::metadata(&file)
        .ok()
        .filter(|m| m.is_file() && m.len() <= MAX_SIGNATURE)
        .and_then(|_| crate::sys::fs::read(&file).ok())
        .map(|b| String::from_utf8_lossy(&b).trim().to_owned())
        .unwrap_or_default()
}

/// A folder name of Evolution's local Maildir, read: `_2E` and such are
/// characters written in hex, `__` an underscore.
fn decode_name(name: &str) -> String {
    let bytes = name.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'_' {
            if bytes.get(i + 1) == Some(&b'_') {
                out.push(b'_');
                i += 2;
                continue;
            }
            if let Some(hex) = name.get(i + 1..i + 3)
                && let Ok(b) = u8::from_str_radix(hex, 16)
                && hex.chars().all(|c| c.is_ascii_hexdigit())
            {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Evolution's local mail: the Maildir at `root` (the Inbox), and its
/// Maildir++ folders beside it (`.Parent.Child`).
fn local_maildir(root: &Path, label: &str, out: &mut Vec<FoundMailbox>) {
    let inbox = mail_files::count_messages(root);
    if inbox > 0 {
        out.push(FoundMailbox {
            path: vec![label.to_owned(), "Inbox".to_owned()],
            source: MailSource::Folder(root.to_owned()),
            messages: inbox,
            bytes: 0,
        });
    }
    let Ok(entries) = crate::sys::fs::read_dir(root) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix('.') else {
            continue;
        };
        if rest.is_empty() || rest == "." || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let path = entry.path();
        if !mail_files::is_maildir(&path) {
            continue;
        }
        let count = mail_files::count_messages(&path);
        if count == 0 {
            continue;
        }
        let mut names = vec![label.to_owned()];
        names.extend(rest.split('.').filter(|p| !p.is_empty()).map(decode_name));
        out.push(FoundMailbox {
            path: names,
            source: MailSource::Folder(path),
            messages: count,
            bytes: 0,
        });
    }
}

/// An IMAP account's offline copies: each folder under `root/folders`
/// with a `cur` folder of messages, its subfolders in `subfolders/`.
fn cache_folders(root: &Path, label: &str, out: &mut Vec<FoundMailbox>) {
    let db = root.join("folders.db");
    let db = db.is_file().then_some(db);
    walk_cache(&root.join("folders"), &[], label, db.as_deref(), 0, out);
}

fn walk_cache(
    dir: &Path,
    names: &[String],
    label: &str,
    db: Option<&Path>,
    depth: usize,
    out: &mut Vec<FoundMailbox>,
) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let mut child = names.to_vec();
        child.push(percent_decoded(&name));
        let count = cache_files(&path).len();
        if count > 0 {
            let mut shown = vec![label.to_owned()];
            shown.extend(child.iter().cloned());
            out.push(FoundMailbox {
                path: shown,
                source: MailSource::EvolutionCache {
                    dir: path.clone(),
                    db: db.map(Path::to_owned),
                    folder: child.join("/"),
                },
                messages: count,
                bytes: 0,
            });
        }
        walk_cache(&path.join("subfolders"), &child, label, db, depth + 1, out);
    }
}

/// `%XX` escapes (as Camel writes a name that can't be a file's) read.
fn percent_decoded(name: &str) -> String {
    percent_encoding::percent_decode_str(name)
        .decode_utf8_lossy()
        .into_owned()
}

/// A cache folder's message files: those in `cur` and its two-character
/// folders, by UID (as numbers where they are).
fn cache_files(dir: &Path) -> Vec<(String, PathBuf)> {
    const MAX_FILES: usize = 1_000_000;
    let mut files = Vec::new();
    let cur = dir.join("cur");
    let Ok(entries) = crate::sys::fs::read_dir(&cur) else {
        return files;
    };
    let push = |entry: crate::sys::fs::DirEntry, files: &mut Vec<(String, PathBuf)>| {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name.ends_with('~') || name.ends_with(".tmp") {
            return;
        }
        if entry.metadata().is_ok_and(|m| m.is_file() && m.len() > 0) {
            files.push((name, entry.path()));
        }
    };
    for entry in entries.flatten() {
        if files.len() >= MAX_FILES {
            break;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if let Ok(inner) = crate::sys::fs::read_dir(entry.path()) {
                for e in inner.flatten() {
                    if files.len() >= MAX_FILES {
                        break;
                    }
                    if e.file_type().is_ok_and(|t| t.is_file()) {
                        push(e, &mut files);
                    }
                }
            }
        } else if kind.is_file() {
            push(entry, &mut files);
        }
    }
    files.sort_by(|(a, _), (b, _)| {
        let n = |s: &str| s.trim_end_matches('.').parse::<u64>().ok();
        match (n(a), n(b)) {
            (Some(x), Some(y)) => x.cmp(&y),
            _ => a.cmp(b),
        }
    });
    files
}

/// Camel's flags for each message of `folder` in a `folders.db`.
fn cache_flags(db: &Path, folder: &str) -> HashMap<String, i64> {
    const MAX_ROWS: usize = 2_000_000;
    let mut out = HashMap::new();
    let Ok(conn) = open_foreign_sqlite(db) else {
        return out;
    };
    let table = folder.replace('"', "\"\"");
    let Ok(mut q) = conn.prepare(&format!("SELECT uid, flags FROM \"{table}\"")) else {
        return out;
    };
    let Ok(mut rows) = q.query([]) else {
        return out;
    };
    while let Ok(Some(r)) = rows.next() {
        if out.len() >= MAX_ROWS {
            break;
        }
        if let (Ok(uid), Ok(flags)) = (r.get::<_, String>(0), r.get::<_, i64>(1)) {
            out.insert(uid, flags);
        }
    }
    out
}

/// A message's marks from Camel's flags: answered 1, deleted 2, draft 4,
/// flagged 8, seen 16.
fn camel_status(flags: i64) -> MboxStatus {
    MboxStatus {
        known: true,
        answered: flags & 1 != 0,
        deleted: flags & 2 != 0,
        draft: flags & 4 != 0,
        flagged: flags & 8 != 0,
        read: flags & 16 != 0,
    }
}

/// Hands each message of an IMAP account's cache folder `dir` to `add`,
/// with its marks from `db` (the account's `folders.db`, the folder's
/// table named `folder`). Returns how many were left out for their size.
pub(crate) fn read_cache_folder(
    dir: &Path,
    db: Option<&Path>,
    folder: &str,
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    ensure!(
        dir.is_dir(),
        t!("manage-importers-nothing-found", path = dir.display())
    );
    let files = cache_files(dir);
    let flags = db.map(|db| cache_flags(db, folder)).unwrap_or_default();
    let mut too_large = 0;
    for (name, path) in files {
        let size = crate::sys::fs::metadata(&path)
            .map(|m| m.len())
            .unwrap_or(0);
        if size > limit as u64 {
            too_large += 1;
            add(None)?;
            continue;
        }
        let Ok(raw) = crate::sys::fs::read(&path) else {
            add(None)?;
            continue;
        };
        let uid = percent_decoded(name.trim_end_matches('.'));
        let status = flags
            .get(&uid)
            .or_else(|| flags.get(&name))
            .map(|f| camel_status(*f));
        add(Some(MboxMessage {
            raw: archive::into_crlf(raw),
            received: None,
            status,
        }))?;
    }
    Ok(too_large)
}

/// The address books under `dir` (`<uid>/contacts.db`), named from their
/// sources; and whether there are books of Evolution 3.6 and older
/// (`addressbook.db`), which can't be read.
fn address_books(
    dir: &Path,
    display: &dyn Fn(&str) -> String,
    personal: &str,
) -> (Vec<FoundBook>, bool) {
    let mut books = Vec::new();
    let mut old = false;
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return (books, old);
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let uid = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let db = path.join("contacts.db");
        if !db.is_file() {
            old |= path.join("addressbook.db").is_file();
            continue;
        }
        let name = if uid == "system" {
            personal.to_owned()
        } else {
            display(&uid)
        };
        match read_contacts_db(&db) {
            Ok(cards) if !cards.is_empty() => books.push(FoundBook::of(name, cards)),
            Ok(_) => {}
            Err(e) => eprintln!("Picacho: couldn't read {}: {e:#}", db.display()),
        }
    }
    (books, old)
}

/// The cards in an Evolution address book's database: each row's whole
/// vCard (the `folder_id` table's, or another table's with a `vcard`
/// column in other versions).
pub(super) fn read_contacts_db(path: &Path) -> Result<Vec<Card>> {
    const MAX_CARDS: usize = 100_000;
    const MAX_VCARD: usize = 4 * 1024 * 1024;
    let db = open_foreign_sqlite(path)?;
    let mut tables = vec!["folder_id".to_owned()];
    {
        let mut q = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            let name: String = r.get(0)?;
            if !tables.contains(&name) {
                tables.push(name);
            }
        }
    }
    for table in tables {
        let quoted = table.replace('"', "\"\"");
        let Ok(mut q) = db.prepare(&format!("SELECT vcard FROM \"{quoted}\"")) else {
            continue;
        };
        let mut rows = q.query([])?;
        let mut cards = Vec::new();
        while let Some(r) = rows.next()? {
            if cards.len() >= MAX_CARDS {
                break;
            }
            let Ok(Some(text)) = r.get::<_, Option<String>>(0) else {
                continue;
            };
            if text.len() > MAX_VCARD {
                continue;
            }
            cards.extend(
                crate::sync::carddav::parse_vcards(&text)
                    .into_iter()
                    .take(1),
            );
        }
        return Ok(cards);
    }
    Ok(Vec::new())
}

/// The calendars (or task lists) under `dir`, each `<uid>/<file>`, named
/// from their sources.
fn calendars(
    dir: &Path,
    file: &str,
    events: bool,
    display: &dyn Fn(&str) -> String,
    personal: &str,
) -> Vec<FoundCalendar> {
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    let mut out = Vec::new();
    for entry in entries {
        let uid = entry.file_name().to_string_lossy().into_owned();
        let name = if uid == "system" {
            personal.to_owned()
        } else {
            display(&uid)
        };
        if let Some(found) = calendar_file(&entry.path().join(file), &name, events) {
            out.push(found);
        }
    }
    out
}

/// An iCalendar file as a calendar (or task list) named `name`, its items
/// counted as it's read through; `None` where it has none.
pub(super) fn calendar_file(path: &Path, name: &str, events: bool) -> Option<FoundCalendar> {
    let meta = crate::sys::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 {
        return None;
    }
    let mut file = std::io::BufReader::new(crate::sys::fs::File::open(path).ok()?);
    let needle: &[u8] = if events {
        b"BEGIN:VEVENT"
    } else {
        b"BEGIN:VTODO"
    };
    let count = packed::count_in(&[], &mut file, needle, ical_text::MOST_CALENDAR);
    (count > 0).then(|| FoundCalendar {
        name: name.to_owned(),
        events: if events { count } else { 0 },
        tasks: if events { 0 } else { count },
        source: CalendarSource::File(path.to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) -> Result<()> {
        crate::sys::fs::create_dir_all(path.parent().unwrap())?;
        crate::sys::fs::write(path, text)?;
        Ok(())
    }

    #[test]
    fn an_evolution_setup_is_read() -> Result<()> {
        let home = crate::sys::temp_dir().join(format!("picacho-evo-{}", uuid::Uuid::new_v4()));
        let config = home.join(".config/evolution");
        let data = home.join(".local/share/evolution");
        let cache = home.join(".cache/evolution");
        write(
            &config.join("sources/acc1.source"),
            "[Data Source]\nDisplayName=Work\nEnabled=true\nParent=\n\n[Mail Account]\nBackendName=imapx\nIdentityUid=id1\n\n[Authentication]\nHost=imap.example.org\nPort=993\nUser=ana\nMethod=PLAIN\n\n[Security]\nMethod=ssl-on-alternate-port\n",
        )?;
        write(
            &config.join("sources/id1.source"),
            "[Data Source]\nDisplayName=ana@example.org\nParent=acc1\n\n[Mail Identity]\nAddress=ana@example.org\nName=Ana Lima\nSignatureUid=sig1\n\n[Mail Submission]\nTransportUid=tr1\n",
        )?;
        write(
            &config.join("sources/tr1.source"),
            "[Data Source]\nParent=acc1\n\n[Mail Transport]\nBackendName=smtp\n\n[Authentication]\nHost=smtp.example.org\nPort=587\nUser=ana@example.org\n\n[Security]\nMethod=starttls-on-standard-port\n",
        )?;
        write(
            &config.join("sources/sig1.source"),
            "[Data Source]\nDisplayName=Sig\n\n[Mail Signature]\nMimeType=text/plain\n",
        )?;
        write(&data.join("signatures/sig1"), "-- \nAna\n")?;
        write(
            &config.join("sources/book1.source"),
            "[Data Source]\nDisplayName=Friends\n\n[Address Book]\nBackendName=local\n",
        )?;
        write(
            &config.join("sources/cal1.source"),
            "[Data Source]\nDisplayName=Home\n\n[Calendar]\nBackendName=local\n",
        )?;
        // Local mail: the Inbox, a folder and its subfolder.
        let local = data.join("mail/local");
        for sub in [
            "cur",
            "new",
            "tmp",
            ".Receipts/cur",
            ".Receipts/new",
            ".Receipts/tmp",
            ".Receipts.2024_2E1/cur",
            ".Receipts.2024_2E1/new",
            ".Receipts.2024_2E1/tmp",
        ] {
            crate::sys::fs::create_dir_all(local.join(sub))?;
        }
        crate::sys::fs::write(local.join("cur/1.a:2,S"), "Subject: in\n\nx\n")?;
        crate::sys::fs::write(local.join(".Receipts/cur/2.b:2,"), "Subject: r\n\nx\n")?;
        crate::sys::fs::write(
            local.join(".Receipts.2024_2E1/new/3.c"),
            "Subject: r2\n\nx\n",
        )?;
        // The IMAP account's offline copies, with their marks.
        let folders = cache.join("mail/acc1/folders");
        write(
            &folders.join("INBOX/cur/0a/12."),
            "Subject: cached\nMessage-ID: <c@x>\n\nhi\n",
        )?;
        write(&folders.join("INBOX/cur/0b/7."), "Subject: older\n\nhi\n")?;
        write(
            &folders.join("INBOX/subfolders/Lists/cur/01/3."),
            "Subject: list\n\nhi\n",
        )?;
        let db = rusqlite::Connection::open(cache.join("mail/acc1/folders.db"))?;
        db.execute_batch(
            "CREATE TABLE \"INBOX\" (uid TEXT PRIMARY KEY, flags INTEGER);
             INSERT INTO \"INBOX\" VALUES ('12', 24), ('7', 1);",
        )?;
        drop(db);
        // An address book and a calendar.
        let book = data.join("addressbook/book1/contacts.db");
        crate::sys::fs::create_dir_all(book.parent().unwrap())?;
        let db = rusqlite::Connection::open(&book)?;
        db.execute_batch(
            "CREATE TABLE folder_id (uid TEXT, vcard TEXT);
             INSERT INTO folder_id VALUES ('1', 'BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nEMAIL:bo@example.org\r\nEND:VCARD\r\n');",
        )?;
        drop(db);
        write(
            &data.join("calendar/cal1/calendar.ics"),
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTART:20240101T100000Z\r\nSUMMARY:x\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )?;
        write(
            &data.join("tasks/system/tasks.ics"),
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t1\r\nSUMMARY:y\r\nEND:VTODO\r\nEND:VCALENDAR\r\n",
        )?;
        write(
            &config.join("mail/filters.xml"),
            r#"<?xml version="1.0"?>
<filteroptions><ruleset>
<rule enabled="true" grouping="all" source="incoming"><title>Lists</title>
<partset><part name="sender"><value name="sender-type" type="option" value="contains"/><value name="sender" type="string"><string>rust-lang.org</string></value></part></partset>
<actionset><part name="move-to-folder"><value name="folder" type="folder"><folder uri="folder://acc1/INBOX/Lists"/></value></part></actionset>
</rule></ruleset></filteroptions>"#,
        )?;

        // Chosen by hand: the data folder, the others found beside it.
        let found = scan_dir(&data).expect("Evolution");
        assert_eq!(found.app, App::Evolution);
        assert_eq!(found.accounts.len(), 1);
        let a = &found.accounts[0];
        assert_eq!(a.email, "ana@example.org");
        assert_eq!(a.name, "Ana Lima");
        assert_eq!(
            (a.incoming_host.as_str(), a.incoming_port),
            ("imap.example.org", 993)
        );
        assert!(!a.incoming_starttls && !a.pop3);
        assert_eq!(
            (a.smtp_host.as_str(), a.smtp_port, a.smtp_tls),
            ("smtp.example.org", 587, Some(false))
        );
        assert_eq!(a.username, "ana");
        assert_eq!(a.signature, "-- \nAna");
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        let local_label = t!("manage-importers-evolution-on-this-computer");
        assert_eq!(
            labels,
            [
                "Work › INBOX".to_owned(),
                "Work › INBOX › Lists".to_owned(),
                format!("{local_label} › Inbox"),
                format!("{local_label} › Receipts"),
                format!("{local_label} › Receipts › 2024.1"),
            ]
        );
        assert_eq!(found.mailboxes[0].messages, 2);
        assert_eq!(found.mailboxes[2].standard(), Some(Folder::Inbox));
        // The cached messages, in UID order, with their marks.
        let mut seen = Vec::new();
        read_found(&found.mailboxes[0], &mut |m| {
            seen.push(m.unwrap());
            Ok(())
        })?;
        assert_eq!(seen.len(), 2);
        assert!(String::from_utf8_lossy(&seen[0].raw).contains("older"));
        let s = seen[0].status.unwrap();
        assert!(s.answered && !s.read);
        let s = seen[1].status.unwrap();
        assert!(s.read && s.flagged);

        assert_eq!(found.address_books.len(), 1);
        assert_eq!(found.address_books[0].name, "Friends");
        assert_eq!(
            found.address_books[0].cards()?[0].emails,
            ["bo@example.org"]
        );
        let names: Vec<(&str, usize, usize)> = found
            .calendars
            .iter()
            .map(|c| (c.name.as_str(), c.events, c.tasks))
            .collect();
        let personal = t!("manage-importers-evolution-personal");
        assert_eq!(names, [("Home", 1, 0), (personal, 0, 1)]);
        assert_eq!(found.filters.len(), 1);
        assert_eq!(found.filters[0].emails, ["ana@example.org"]);
        assert_eq!(found.filters[0].rules.len(), 1);

        // The settings folder chosen finds the same.
        let again = scan_dir(&config).expect("Evolution");
        assert_eq!(again.mailboxes.len(), found.mailboxes.len());
        let _ = crate::sys::fs::remove_dir_all(home);
        Ok(())
    }

    #[test]
    fn evolution_names_are_read() {
        assert_eq!(decode_name("2024_2E1"), "2024.1");
        assert_eq!(decode_name("a__b"), "a_b");
        assert_eq!(decode_name("x_zz"), "x_zz");
        assert_eq!(percent_decoded("a%2Fb"), "a/b");
        let s = camel_status(16 | 8);
        assert!(s.read && s.flagged && !s.deleted);
    }
}
