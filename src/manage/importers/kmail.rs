//! KDE's KMail, through Akonadi, which keeps each account and store as a
//! "resource" with a settings file of its own in `~/.config`
//! (`akonadi_<kind>_resource_<n>rc`, KDE's configuration format,
//! `keyfile`):
//!
//! - IMAP (and Gmail) accounts: `akonadi_imap_resource_<n>rc` and
//!   `akonadi_gmail_resource_<n>rc` (`[network]` server, port, safety and
//!   user name), POP3 ones `akonadi_pop3_resource_<n>rc` (`[General]`);
//!   their addresses, names and signatures in `emailidentities`, their
//!   outgoing servers in `mailtransports`;
//! - mail kept on this computer: Maildir resources (`akonadi_maildir_…`,
//!   `~/.local/share/local-mail` by default), KMail 1's mixed folders
//!   (`akonadi_mixedmaildir_…`, Maildirs and mbox files) and mbox ones
//!   (`akonadi_mbox_…`); a folder's subfolders are in `.<name>.directory`
//!   beside it;
//! - IMAP accounts' offline copies, in Akonadi's database where it's
//!   SQLite (`akonadiserverrc`): each message's source a part of its item,
//!   inline or a file of its own in `file_db_data`, its marks as flags;
//!   with MySQL or PostgreSQL (which Picacho can't read) that's said, and
//!   the mail comes back from the server;
//! - address books: vCard folders and files (`akonadi_vcarddir_…`,
//!   `akonadi_contacts_…`, `akonadi_vcard_…`), and calendars: iCalendar
//!   files and folders (`akonadi_ical_…`, `akonadi_icaldir_…`);
//! - message filters: `akonadi_mailfilter_agentrc` (`filters`).
//!
//! Each resource's own name is in `akonadi/agent_config_<resource>`. The
//! Flatpak keeps the same in `~/.var/app/org.kde.kmail2`, and KDE 4 in
//! `~/.kde/share`. Passwords are in KWallet and aren't read.
use super::super::{archive, mail_files};
use super::keyfile::KeyFile;
use super::packed::{self, Packed};
use super::*;
use std::collections::HashMap;

#[path = "kmail_filters.rs"]
mod filters;

/// How deep folders are followed.
const MAX_DEPTH: usize = 24;
/// The most resources of each kind read.
const MAX_RESOURCES: usize = 256;

/// Where one KDE keeps its settings and data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Install {
    pub config: PathBuf,
    pub data: PathBuf,
}

/// KDE's folders (and the Flatpak's, and KDE 4's) where KMail has
/// something.
fn installs() -> Vec<Install> {
    let Some(base) = directories::BaseDirs::new() else {
        return Vec::new();
    };
    let home = base.home_dir();
    let flatpak = home.join(".var/app/org.kde.kmail2");
    let mut out = Vec::new();
    for (config, data) in [
        (base.config_dir().to_owned(), base.data_dir().to_owned()),
        (flatpak.join("config"), flatpak.join("data")),
        (home.join(".kde/share/config"), home.join(".kde/share/apps")),
        (
            home.join(".kde4/share/config"),
            home.join(".kde4/share/apps"),
        ),
    ] {
        let install = Install { config, data };
        if is_install(&install) && !out.contains(&install) {
            out.push(install);
        }
    }
    out
}

/// Whether KMail has anything there.
fn is_install(install: &Install) -> bool {
    install.config.join("emailidentities").is_file()
        || !resources(&install.config, "maildir").is_empty()
        || !resources(&install.config, "imap").is_empty()
        || install.data.join("local-mail").is_dir()
        || install.data.join("kmail/mail").is_dir()
}

/// Every KMail found.
pub(super) fn scan() -> Vec<FoundProfile> {
    installs()
        .iter()
        .map(|i| scan_install(i, "KMail"))
        .filter(|p| !p.is_empty() || p.note.is_some())
        .collect()
}

/// What a folder chosen by hand holds of KMail's: a settings folder
/// (`~/.config`, the Flatpak's, KDE 4's), the Flatpak's own folder, a data
/// folder (`~/.local/share`), or a KMail Maildir (`local-mail`) alone.
pub(super) fn scan_dir(dir: &Path) -> Option<FoundProfile> {
    let candidates = [
        Install {
            config: dir.join("config"),
            data: dir.join("data"),
        },
        Install {
            config: dir.to_owned(),
            data: dir
                .parent()
                .map(|p| p.join(".local/share"))
                .filter(|p| p.is_dir())
                .unwrap_or_else(|| dir.join("../.local/share")),
        },
        Install {
            config: dir
                .parent()
                .and_then(Path::parent)
                .map(|p| p.join(".config"))
                .unwrap_or_default(),
            data: dir.to_owned(),
        },
    ];
    for install in candidates {
        if install.config.join("emailidentities").is_file()
            || !resources(&install.config, "maildir").is_empty()
            || !resources(&install.config, "imap").is_empty()
            || (install.data == dir && dir.join("local-mail").is_dir())
        {
            let profile = scan_install(&install, &file_label(dir));
            if !profile.is_empty() || profile.note.is_some() {
                return Some(profile);
            }
        }
    }
    // A KMail Maildir on its own: `inbox` beside `.inbox.directory`.
    let name = file_label(dir);
    let mut profile = FoundProfile::new(App::KMail, name.clone(), dir);
    kmail_folders(dir, vec![name], true, 0, &mut profile.mailboxes);
    let kmails = std::fs::read_dir(dir).ok()?.flatten().any(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        n.starts_with('.') && n.ends_with(".directory")
    }) || (dir.join("inbox").is_dir() && dir.join("sent-mail").is_dir());
    (kmails && !profile.mailboxes.is_empty()).then_some(profile)
}

/// The settings files of Akonadi's resources of `kind` in `config`
/// (`akonadi_<kind>_resource_<n>rc`), by the resource's name.
fn resources(config: &Path, kind: &str) -> Vec<(String, KeyFile)> {
    let prefix = format!("akonadi_{kind}_resource_");
    let Ok(entries) = std::fs::read_dir(config) else {
        return Vec::new();
    };
    let mut out: Vec<(String, KeyFile)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let resource = name.strip_suffix("rc")?;
            let n = resource.strip_prefix(&prefix)?;
            if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            Some((resource.to_owned(), KeyFile::read(&e.path())?))
        })
        .take(MAX_RESOURCES)
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// A resource's own name (`akonadi/agent_config_<resource>`'s), or
/// `fallback`.
fn resource_name(config: &Path, resource: &str, fallback: &str) -> String {
    KeyFile::read(
        &config
            .join("akonadi")
            .join(format!("agent_config_{resource}")),
    )
    .and_then(|f| f.get("Agent", "Name").map(str::to_owned))
    .filter(|n| !n.trim().is_empty())
    .unwrap_or_else(|| fallback.to_owned())
}

/// A path from a resource's settings: `~` and variables expanded where
/// KDE would (`[$e]` already was), relative ones from the home folder.
fn resource_path(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let value = value.strip_prefix("file://").unwrap_or(value);
    let expanded = super::keyfile::expand_env(value);
    let path = PathBuf::from(&expanded);
    if path.is_absolute() {
        return Some(path);
    }
    directories::BaseDirs::new().map(|b| b.home_dir().join(path))
}

/// An identity of `emailidentities`.
#[derive(Clone, Debug, Default)]
struct Identity {
    uoid: String,
    email: String,
    name: String,
    transport: String,
    signature: String,
}

/// The identities, and the default one's uoid.
fn identities(config: &Path) -> (Vec<Identity>, String) {
    let Some(file) = KeyFile::read(&config.join("emailidentities")) else {
        return (Vec::new(), String::new());
    };
    let mut out = Vec::new();
    for group in file.groups().filter(|g| g.starts_with("Identity #")) {
        let get = |k: &str| file.text(group, k);
        let signature = match get("Signature Type").to_ascii_lowercase().as_str() {
            "inline" => get("Inline Signature"),
            "file" => {
                let path = resource_path(&get("Signature File"));
                path.and_then(|p| {
                    std::fs::metadata(&p)
                        .ok()
                        .filter(|m| m.is_file() && m.len() <= 64 * 1024)
                        .and_then(|_| std::fs::read(&p).ok())
                })
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .unwrap_or_default()
            }
            // A command's output isn't run for; none.
            _ => String::new(),
        };
        out.push(Identity {
            uoid: get("uoid"),
            email: get("Email Address"),
            name: get("Name"),
            transport: get("Transport"),
            signature: signature.trim().to_owned(),
        });
    }
    let default = file.text("General", "Default Identity");
    (out, default)
}

/// An outgoing server of `mailtransports`: host, port, TLS from the start
/// (`Some(true)`) or STARTTLS (`Some(false)`).
fn transport(config: &Path, id: &str) -> Option<(String, u16, Option<bool>)> {
    let file = KeyFile::read(&config.join("mailtransports"))?;
    let id = if id.trim().is_empty() {
        file.text("General", "default-transport")
    } else {
        id.trim().to_owned()
    };
    let group = file
        .groups()
        .find(|g| g.strip_prefix("Transport ").is_some_and(|n| n.trim() == id))
        .or_else(|| file.groups().find(|g| g.starts_with("Transport ")))?
        .to_owned();
    let tls = match file
        .text(&group, "encryption")
        .to_ascii_uppercase()
        .as_str()
    {
        "SSL" => Some(true),
        "TLS" => Some(false),
        _ => None,
    };
    let port = file
        .number(&group, "port")
        .and_then(|p| u16::try_from(p).ok())
        .filter(|p| *p > 0)
        .unwrap_or(if tls == Some(true) { 465 } else { 587 });
    Some((file.text(&group, "host"), port, tls))
}

/// A host written `host:port`, split.
fn host_and_port(value: &str) -> (String, Option<u16>) {
    let value = value.trim();
    match value.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') || host.starts_with('[') => {
            (host.trim_matches(['[', ']']).to_owned(), port.parse().ok())
        }
        _ => (value.to_owned(), None),
    }
}

/// What one KDE's KMail has: accounts, mail, address books, calendars and
/// filters.
pub(super) fn scan_install(install: &Install, name: &str) -> FoundProfile {
    let config = &install.config;
    let mut profile = FoundProfile::new(App::KMail, name, config);
    let (ids, default_id) = identities(config);
    let identity_for = |uoid: Option<String>| -> Option<&Identity> {
        uoid.filter(|u| !u.trim().is_empty())
            .and_then(|u| ids.iter().find(|i| i.uoid == u))
            .or_else(|| ids.iter().find(|i| i.uoid == default_id))
            .or_else(|| ids.first())
    };
    // Each account resource's address, for the filters.
    let mut emails: HashMap<String, (String, bool)> = HashMap::new();
    for kind in ["imap", "gmail"] {
        for (resource, file) in resources(config, kind) {
            let use_default = file.flag("identity", "UseDefaultIdentity").unwrap_or(true);
            let identity =
                identity_for((!use_default).then(|| file.text("identity", "AccountIdentity")));
            let Some(identity) = identity.filter(|i| i.email.contains('@')) else {
                continue;
            };
            emails.insert(resource.clone(), (identity.email.clone(), true));
            let (host, port_in_host) = host_and_port(&file.text("network", "ImapServer"));
            let safety = file.text("network", "Safety").to_ascii_uppercase();
            let tls = safety == "SSL";
            let port = file
                .number("network", "ImapPort")
                .and_then(|p| u16::try_from(p).ok())
                .or(port_in_host)
                .filter(|p| *p > 0)
                .unwrap_or(if tls { 993 } else { 143 });
            let username = file.text("network", "UserName");
            let (smtp_host, smtp_port, smtp_tls) =
                transport(config, &identity.transport).unwrap_or((String::new(), 587, None));
            if host.is_empty() && kind != "gmail" {
                continue;
            }
            profile.accounts.push(FoundAccount {
                email: identity.email.clone(),
                name: identity.name.clone(),
                pop3: false,
                incoming_host: if host.is_empty() {
                    "imap.gmail.com".into()
                } else {
                    host
                },
                incoming_port: port,
                incoming_starttls: !tls,
                smtp_host,
                smtp_port,
                smtp_tls,
                username: if username.eq_ignore_ascii_case(&identity.email) {
                    String::new()
                } else {
                    username
                },
                // XOAUTH2 (MailTransport's 9), and Gmail's resource.
                oauth: kind == "gmail" || file.number("network", "Authentication") == Some(9),
                signature: identity.signature.clone(),
            });
        }
    }
    for (resource, file) in resources(config, "pop3") {
        let Some(identity) = identity_for(None).filter(|i| i.email.contains('@')) else {
            continue;
        };
        emails.insert(resource.clone(), (identity.email.clone(), false));
        let host = file.text("General", "host");
        if host.is_empty() {
            continue;
        }
        let tls = file.flag("General", "useSSL").unwrap_or(false);
        let port = file
            .number("General", "port")
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p > 0)
            .unwrap_or(if tls { 995 } else { 110 });
        let username = file.text("General", "login");
        let (smtp_host, smtp_port, smtp_tls) =
            transport(config, &identity.transport).unwrap_or((String::new(), 587, None));
        profile.accounts.push(FoundAccount {
            email: identity.email.clone(),
            name: identity.name.clone(),
            pop3: true,
            incoming_host: host,
            incoming_port: port,
            incoming_starttls: !tls,
            smtp_host,
            smtp_port,
            smtp_tls,
            username: if username.eq_ignore_ascii_case(&identity.email) {
                String::new()
            } else {
                username
            },
            oauth: false,
            signature: identity.signature.clone(),
        });
    }
    // Mail kept on this computer.
    let mut maildirs: Vec<(String, PathBuf)> = Vec::new();
    for kind in ["maildir", "mixedmaildir"] {
        for (resource, file) in resources(config, kind) {
            let default = install.data.join("local-mail");
            let path = resource_path(&file.text("General", "Path")).unwrap_or(default);
            let label = resource_name(
                config,
                &resource,
                t!("manage-importers-kmail-local-folders"),
            );
            if !maildirs.iter().any(|(_, p)| *p == path) {
                maildirs.push((label, path));
            }
        }
    }
    if maildirs.is_empty() {
        for path in [
            install.data.join("local-mail"),
            install.data.join("kmail/mail"),
        ] {
            if path.is_dir() {
                maildirs.push((t!("manage-importers-kmail-local-folders").to_owned(), path));
            }
        }
    }
    for (label, path) in maildirs {
        kmail_folders(&path, vec![label], true, 0, &mut profile.mailboxes);
    }
    for (resource, file) in resources(config, "mbox") {
        let Some(path) = resource_path(&file.text("General", "Path")) else {
            continue;
        };
        let label = resource_name(config, &resource, &file_label(&path));
        let bytes = size_of(&path);
        if path.is_file() && bytes > 0 {
            profile.mailboxes.push(FoundMailbox {
                path: vec![label],
                source: MailSource::Mbox(path),
                messages: 0,
                bytes,
            });
        }
    }
    // IMAP accounts' offline copies, in Akonadi's database.
    let names: HashMap<String, String> = emails
        .iter()
        .map(|(r, (e, _))| (r.clone(), resource_name(config, r, e)))
        .collect();
    match akonadi_db(install) {
        Some(Db::Sqlite(db)) => {
            for found in akonadi::mailboxes(&db, &names) {
                profile.mailboxes.push(found);
            }
        }
        Some(Db::Other) if emails.values().any(|(_, imap)| *imap) => {
            profile.note = Some(t!("manage-importers-kmail-akonadi").to_owned());
        }
        _ => {}
    }
    // Address books.
    let mut books: Vec<(String, Vec<Packed>)> = Vec::new();
    for kind in ["vcarddir", "contacts"] {
        for (resource, file) in resources(config, kind) {
            let path = resource_path(&file.text("General", "Path"))
                .unwrap_or_else(|| install.data.join("contacts"));
            let files = vcard_files(&path);
            if !files.is_empty() {
                books.push((resource_name(config, &resource, &file_label(&path)), files));
            }
        }
    }
    for (resource, file) in resources(config, "vcard") {
        if let Some(path) = resource_path(&file.text("General", "Path"))
            && path.is_file()
        {
            books.push((
                resource_name(config, &resource, &file_label(&path)),
                vec![Packed::File(path)],
            ));
        }
    }
    if books.is_empty() {
        for path in [
            install.data.join("contacts"),
            install.data.join("kabc/std.vcf"),
        ] {
            let files = if path.is_dir() {
                vcard_files(&path)
            } else if path.is_file() {
                vec![Packed::File(path.clone())]
            } else {
                Vec::new()
            };
            if !files.is_empty() {
                books.push((file_label(&path), files));
            }
        }
    }
    for (name, files) in books {
        let count = files
            .iter()
            .map(|f| {
                f.with_reader(|r| Ok(packed::count_in(&[], r, b"BEGIN:VCARD", MAX_VCARD_FILE)))
                    .unwrap_or(0)
            })
            .sum();
        if count > 0 {
            profile.address_books.push(FoundBook {
                name,
                count,
                source: BookSource::Vcards(files),
            });
        }
    }
    // Calendars.
    let mut calendars = 0;
    for (resource, file) in resources(config, "ical") {
        if let Some(path) = resource_path(&file.text("General", "Path"))
            && let Some(found) =
                ics_file(&path, &resource_name(config, &resource, &file_label(&path)))
        {
            profile.calendars.push(found);
            calendars += 1;
        }
    }
    for (resource, file) in resources(config, "icaldir") {
        let Some(path) = resource_path(&file.text("General", "Path")) else {
            continue;
        };
        let (events, tasks) = ics_folder_counts(&path);
        if events + tasks > 0 {
            profile.calendars.push(FoundCalendar {
                name: resource_name(config, &resource, &file_label(&path)),
                events,
                tasks,
                source: CalendarSource::Folder(path),
            });
            calendars += 1;
        }
    }
    if calendars == 0 {
        let path = install.data.join("korganizer/std.ics");
        if let Some(found) = ics_file(&path, &file_label(&path)) {
            profile.calendars.push(found);
        }
    }
    // Filters.
    let akonadi = match akonadi_db(install) {
        Some(Db::Sqlite(db)) => Some(db),
        _ => None,
    };
    if let Some(found) = filters::read(
        &config.join("akonadi_mailfilter_agentrc"),
        &emails,
        akonadi.as_deref(),
    ) {
        profile.filters = found;
    }
    profile
}

/// The names KMail gives its own folders at the top of its Maildir, as
/// they're shown (and told apart as standard folders).
fn shown_name(name: &str, top: bool) -> String {
    if !top {
        return name.to_owned();
    }
    match name {
        "inbox" => "Inbox",
        "outbox" => "Outbox",
        "sent-mail" => "Sent",
        "trash" => "Trash",
        "drafts" => "Drafts",
        "templates" => "Templates",
        other => other,
    }
    .to_owned()
}

/// KMail's mail folders in `dir`: Maildirs (and KMail 1's mbox files),
/// each with its subfolders in `.<name>.directory` beside it.
pub(super) fn kmail_folders(
    dir: &Path,
    names: Vec<String>,
    top: bool,
    depth: usize,
    out: &mut Vec<FoundMailbox>,
) {
    if depth > MAX_DEPTH {
        return;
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
        if name.starts_with('.')
            || kind.is_symlink()
            || matches!(name.as_str(), "cur" | "new" | "tmp")
        {
            continue;
        }
        let path = entry.path();
        let mut child = names.clone();
        child.push(shown_name(&name, top));
        if kind.is_dir() && mail_files::is_maildir(&path) {
            let messages = mail_files::count_messages(&path);
            if messages > 0 {
                out.push(FoundMailbox {
                    path: child.clone(),
                    source: MailSource::Folder(path.clone()),
                    messages,
                    bytes: 0,
                });
            }
        } else if kind.is_file() && looks_like_mbox(&path) {
            out.push(FoundMailbox {
                path: child.clone(),
                source: MailSource::Mbox(path.clone()),
                messages: 0,
                bytes: size_of(&path),
            });
        } else {
            continue;
        }
        let sub = dir.join(format!(".{name}.directory"));
        if sub.is_dir() {
            kmail_folders(&sub, child, false, depth + 1, out);
        }
    }
}

/// The vCard files in a folder (and its folders, a few deep).
fn vcard_files(dir: &Path) -> Vec<Packed> {
    const MAX_FILES: usize = 100_000;
    fn walk(dir: &Path, depth: usize, out: &mut Vec<Packed>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            if out.len() >= MAX_FILES {
                return;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() && depth < 4 {
                walk(&path, depth + 1, out);
            } else if kind.is_file()
                && path.extension().is_some_and(|e| {
                    e.eq_ignore_ascii_case("vcf") || e.eq_ignore_ascii_case("vcard")
                })
            {
                out.push(Packed::File(path));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, 0, &mut out);
    out
}

/// How many events and tasks an iCalendar file has.
fn ics_counts(path: &Path) -> (usize, usize) {
    let count = |needle: &[u8]| {
        std::fs::File::open(path)
            .map(|f| {
                packed::count_in(
                    &[],
                    &mut std::io::BufReader::new(f),
                    needle,
                    ical_text::MOST_CALENDAR,
                )
            })
            .unwrap_or(0)
    };
    (count(b"BEGIN:VEVENT"), count(b"BEGIN:VTODO"))
}

/// An iCalendar file as a calendar, `None` where it has nothing.
fn ics_file(path: &Path, name: &str) -> Option<FoundCalendar> {
    if !path.is_file() {
        return None;
    }
    let (events, tasks) = ics_counts(path);
    (events + tasks > 0).then(|| FoundCalendar {
        name: name.to_owned(),
        events,
        tasks,
        source: CalendarSource::File(path.to_owned()),
    })
}

/// How many events and tasks a folder of iCalendar files has.
fn ics_folder_counts(dir: &Path) -> (usize, usize) {
    const MAX_FILES: usize = 100_000;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (0, 0);
    };
    entries
        .flatten()
        .take(MAX_FILES)
        .filter(|e| {
            e.path()
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("ics"))
        })
        .map(|e| ics_counts(&e.path()))
        .fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
}

/// Akonadi's database, as its server's settings say.
enum Db {
    /// SQLite, at this file.
    Sqlite(PathBuf),
    /// MySQL or PostgreSQL, which aren't read.
    Other,
}

/// Where Akonadi keeps its database: `akonadi/akonadiserverrc`'s driver
/// and, for SQLite, its file (by default `akonadi/akonadi.db` in the data
/// folder).
fn akonadi_db(install: &Install) -> Option<Db> {
    let rc = KeyFile::read(&install.config.join("akonadi/akonadiserverrc"));
    let driver = rc
        .as_ref()
        .and_then(|f| f.get("%General", "Driver").map(str::to_owned))
        .unwrap_or_default();
    let default = install.data.join("akonadi/akonadi.db");
    if driver.is_empty() {
        return default.is_file().then_some(Db::Sqlite(default));
    }
    if driver.to_ascii_uppercase().starts_with("QSQLITE") {
        let named = rc
            .as_ref()
            .and_then(|f| f.get(&driver, "Name").map(str::to_owned))
            .and_then(|n| resource_path(&n))
            .filter(|p| p.is_file());
        return named
            .or_else(|| default.is_file().then_some(default))
            .map(Db::Sqlite);
    }
    Some(Db::Other)
}

/// Akonadi's SQLite database: its collections (folders) and the messages
/// cached in them.
pub(super) mod akonadi {
    use super::*;

    /// A collection's names from its resource's top (the account's,
    /// which is left out), by its id; with its resource's name.
    pub(in super::super) fn collections(db: &Path) -> Result<HashMap<i64, (String, Vec<String>)>> {
        const MAX_COLLECTIONS: usize = 100_000;
        let conn = open_foreign_sqlite(db)?;
        let mut q = conn.prepare(
            "SELECT c.id, c.name, c.parentId, r.name FROM CollectionTable c JOIN ResourceTable r ON r.id = c.resourceId",
        )?;
        let mut rows = q.query([])?;
        let mut raw: HashMap<i64, (String, Option<i64>, String)> = HashMap::new();
        while let Some(r) = rows.next()? {
            if raw.len() >= MAX_COLLECTIONS {
                break;
            }
            raw.insert(
                r.get(0)?,
                (
                    r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    r.get::<_, Option<i64>>(2)?.filter(|p| *p > 0),
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                ),
            );
        }
        let mut out = HashMap::new();
        for (&id, (_, _, resource)) in &raw {
            let mut names = Vec::new();
            let mut at = Some(id);
            let mut steps = 0;
            while let Some(c) = at {
                let Some((name, parent, _)) = raw.get(&c) else {
                    break;
                };
                // The resource's own top collection is the account.
                if parent.is_none() {
                    break;
                }
                names.push(name.clone());
                at = *parent;
                steps += 1;
                if steps > MAX_DEPTH {
                    break;
                }
            }
            names.reverse();
            out.insert(id, (resource.clone(), names));
        }
        Ok(out)
    }

    /// The mailboxes of the IMAP resources among `accounts` (resource
    /// name → name shown): each collection with messages whose source is
    /// cached.
    pub(in super::super) fn mailboxes(
        db: &Path,
        accounts: &HashMap<String, String>,
    ) -> Vec<FoundMailbox> {
        let read = || -> Result<Vec<FoundMailbox>> {
            let collections = collections(db)?;
            let conn = open_foreign_sqlite(db)?;
            let mut q = conn.prepare(
                "SELECT i.collectionId, COUNT(*) FROM PimItemTable i
                 JOIN PartTable p ON p.pimItemId = i.id
                 JOIN PartTypeTable t ON t.id = p.partTypeId
                 WHERE t.ns = 'PLD' AND t.name = 'RFC822'
                 GROUP BY i.collectionId",
            )?;
            let mut rows = q.query([])?;
            let mut out = Vec::new();
            while let Some(r) = rows.next()? {
                let id: i64 = r.get(0)?;
                let count: i64 = r.get(1)?;
                let Some((resource, names)) = collections.get(&id) else {
                    continue;
                };
                let Some(label) = accounts.get(resource) else {
                    continue;
                };
                if names.is_empty() || count <= 0 {
                    continue;
                }
                let mut path = vec![label.clone()];
                path.extend(names.iter().cloned());
                out.push(FoundMailbox {
                    path,
                    source: MailSource::Akonadi {
                        db: db.to_owned(),
                        collection: id,
                    },
                    messages: count as usize,
                    bytes: 0,
                });
            }
            out.sort_by(|a, b| a.path.cmp(&b.path));
            Ok(out)
        };
        read().unwrap_or_else(|e| {
            eprintln!("Picacho: couldn't read {}: {e:#}", db.display());
            Vec::new()
        })
    }

    /// The file a part kept outside the database is in: in `file_db_data`
    /// beside the database, or in its folder for the part's id (`id %
    /// 100`); never outside it.
    fn external(db: &Path, part: i64, name: &str) -> Option<PathBuf> {
        let name = name.trim();
        if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
            return None;
        }
        let base = db.parent()?.join("file_db_data");
        let sub = part.rem_euclid(100);
        [
            base.join(name),
            base.join(format!("{sub:02}")).join(name),
            base.join(sub.to_string()).join(name),
        ]
        .into_iter()
        .find(|p| p.is_file())
    }

    /// A message's marks from Akonadi's flags.
    fn status_of(flags: &[String]) -> MboxStatus {
        let has = |f: &str| flags.iter().any(|x| x.eq_ignore_ascii_case(f));
        MboxStatus {
            known: true,
            read: has("\\SEEN"),
            answered: has("\\ANSWERED"),
            flagged: has("\\FLAGGED"),
            deleted: has("\\DELETED"),
            draft: has("\\DRAFT"),
        }
    }

    /// Hands each message cached in collection `collection` to `add`,
    /// with its marks. Returns how many were left out for their size.
    pub(crate) fn read_collection(
        db: &Path,
        collection: i64,
        limit: usize,
        add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
    ) -> Result<usize> {
        let conn = open_foreign_sqlite(db)?;
        let mut flags: HashMap<i64, Vec<String>> = HashMap::new();
        {
            let mut q = conn.prepare(
                "SELECT r.PimItem_id, f.name FROM PimItemFlagRelation r
                 JOIN FlagTable f ON f.id = r.Flag_id
                 JOIN PimItemTable i ON i.id = r.PimItem_id
                 WHERE i.collectionId = ?1",
            )?;
            let mut rows = q.query([collection])?;
            while let Some(r) = rows.next()? {
                let item: i64 = r.get(0)?;
                let name: String = r.get(1)?;
                let list = flags.entry(item).or_default();
                if list.len() < 32 {
                    list.push(name);
                }
            }
        }
        // The parts' ids and sizes first; each one's data read on its own,
        // so no more than one message is held at a time.
        // Sizes as stored (`length`), not as the row says.
        let mut parts: Vec<(i64, i64, i64, i64)> = Vec::new();
        {
            let mut q = conn.prepare(
                "SELECT i.id, p.id, COALESCE(p.storage, 0), COALESCE(length(p.data), 0) FROM PimItemTable i
                 JOIN PartTable p ON p.pimItemId = i.id
                 JOIN PartTypeTable t ON t.id = p.partTypeId
                 WHERE i.collectionId = ?1 AND t.ns = 'PLD' AND t.name = 'RFC822'
                 ORDER BY i.id",
            )?;
            let mut rows = q.query([collection])?;
            while let Some(r) = rows.next()? {
                parts.push((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?));
            }
        }
        let mut data = conn.prepare("SELECT data FROM PartTable WHERE id = ?1")?;
        let mut too_large = 0;
        for (item, part, storage, size) in parts {
            // An inline part's own size; a file's name is short, its file
            // checked below.
            if storage == 0 && size > limit as i64 {
                too_large += 1;
                add(None)?;
                continue;
            }
            let bytes: Option<Vec<u8>> = data
                .query_row([part], |r| r.get::<_, Option<Vec<u8>>>(0))
                .ok()
                .flatten();
            let Some(bytes) = bytes else {
                add(None)?;
                continue;
            };
            let raw = match storage {
                // Inline.
                0 => bytes,
                // A file of its own in file_db_data.
                1 => {
                    let name = String::from_utf8_lossy(&bytes).into_owned();
                    let Some(path) = external(db, part, &name) else {
                        add(None)?;
                        continue;
                    };
                    if size_of(&path) > limit as u64 {
                        too_large += 1;
                        add(None)?;
                        continue;
                    }
                    match std::fs::read(&path) {
                        Ok(b) => b,
                        Err(_) => {
                            add(None)?;
                            continue;
                        }
                    }
                }
                // Another resource's file (a Maildir's): read from there.
                _ => {
                    add(None)?;
                    continue;
                }
            };
            if raw.len() > limit {
                too_large += 1;
                add(None)?;
                continue;
            }
            let status = flags.get(&item).map(|f| status_of(f));
            add(Some(MboxMessage {
                raw: archive::crlf(&raw),
                received: None,
                status,
            }))?;
        }
        Ok(too_large)
    }

    #[cfg(test)]
    pub(in super::super) fn sample(db: &Path) -> Result<()> {
        let conn = rusqlite::Connection::open(db)?;
        conn.execute_batch(
            "CREATE TABLE ResourceTable (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE CollectionTable (id INTEGER PRIMARY KEY, name TEXT, parentId INTEGER, resourceId INTEGER);
             CREATE TABLE PimItemTable (id INTEGER PRIMARY KEY, collectionId INTEGER);
             CREATE TABLE PartTypeTable (id INTEGER PRIMARY KEY, ns TEXT, name TEXT);
             CREATE TABLE PartTable (id INTEGER PRIMARY KEY, pimItemId INTEGER, partTypeId INTEGER, data BLOB, datasize INTEGER, storage INTEGER);
             CREATE TABLE FlagTable (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE PimItemFlagRelation (PimItem_id INTEGER, Flag_id INTEGER);
             INSERT INTO ResourceTable VALUES (1, 'akonadi_imap_resource_0');
             INSERT INTO CollectionTable VALUES (10, 'ana@example.org', NULL, 1), (11, 'INBOX', 10, 1), (12, 'Lists', 11, 1);
             INSERT INTO PartTypeTable VALUES (1, 'PLD', 'RFC822'), (2, 'PLD', 'HEAD');
             INSERT INTO PimItemTable VALUES (100, 11), (101, 11), (102, 12);
             INSERT INTO PartTable VALUES (1, 100, 1, CAST('Subject: one\nMessage-ID: <1@x>\n\none' AS BLOB), 30, 0),
                                          (2, 101, 1, CAST('101_r0' AS BLOB), 30, 1),
                                          (3, 102, 2, CAST('Subject: head only' AS BLOB), 18, 0);
             INSERT INTO FlagTable VALUES (1, '\\SEEN'), (2, '\\FLAGGED');
             INSERT INTO PimItemFlagRelation VALUES (100, 1), (101, 1), (101, 2);",
        )?;
        let files = db.parent().unwrap().join("file_db_data/02");
        std::fs::create_dir_all(&files)?;
        std::fs::write(files.join("101_r0"), "Subject: two\n\ntwo")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) -> Result<()> {
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, text)?;
        Ok(())
    }

    #[test]
    fn a_kmail_setup_is_read() -> Result<()> {
        let home = std::env::temp_dir().join(format!("picacho-kmail-{}", uuid::Uuid::new_v4()));
        let config = home.join(".config");
        let data = home.join(".local/share");
        write(
            &config.join("emailidentities"),
            "[General]\nDefault Identity=111\n\n[Identity #0]\nEmail Address=ana@example.org\nName=Ana Lima\nuoid=111\nTransport=222\nSignature Type=inline\nInline Signature=-- \\nAna\n\n[Identity #1]\nEmail Address=work@example.org\nName=Ana at Work\nuoid=333\n",
        )?;
        write(
            &config.join("mailtransports"),
            "[General]\ndefault-transport=222\n\n[Transport 222]\nhost=smtp.example.org\nport=465\nencryption=SSL\nuser=ana\nname=smtp\n",
        )?;
        write(
            &config.join("akonadi_imap_resource_0rc"),
            "[network]\nImapServer=imap.example.org:993\nSafety=SSL\nUserName=ana\nAuthentication=1\n\n[identity]\nUseDefaultIdentity=true\n",
        )?;
        write(
            &config.join("akonadi_pop3_resource_1rc"),
            "[General]\nhost=pop.example.org\nport=110\nlogin=work@example.org\nuseSSL=false\n",
        )?;
        write(
            &config.join("akonadi/agent_config_akonadi_imap_resource_0"),
            "[Agent]\nName=Personal IMAP\n",
        )?;
        write(
            &config.join("akonadi_maildir_resource_0rc"),
            &format!(
                "[General]\nPath[$e]={}\n",
                data.join("local-mail").display()
            ),
        )?;
        write(
            &config.join("akonadi/akonadiserverrc"),
            "[%General]\nDriver=QSQLITE\n",
        )?;
        // Local mail: the inbox with a subfolder, Sent.
        let local = data.join("local-mail");
        for sub in [
            "inbox/cur",
            "inbox/new",
            "inbox/tmp",
            ".inbox.directory/Receipts/cur",
            ".inbox.directory/Receipts/new",
            ".inbox.directory/Receipts/tmp",
            "sent-mail/cur",
            "sent-mail/new",
            "sent-mail/tmp",
        ] {
            std::fs::create_dir_all(local.join(sub))?;
        }
        std::fs::write(local.join("inbox/cur/1.a:2,S"), "Subject: a\n\na\n")?;
        std::fs::write(
            local.join(".inbox.directory/Receipts/new/2.b"),
            "Subject: b\n\nb\n",
        )?;
        std::fs::write(local.join("sent-mail/cur/3.c:2,S"), "Subject: c\n\nc\n")?;
        // Akonadi's database, with the IMAP account's cached messages.
        let db = data.join("akonadi/akonadi.db");
        std::fs::create_dir_all(db.parent().unwrap())?;
        akonadi::sample(&db)?;
        // An address book and a calendar.
        write(
            &data.join("contacts/a.vcf"),
            "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nEMAIL:bo@example.org\r\nEND:VCARD\r\n",
        )?;
        write(
            &data.join("korganizer/std.ics"),
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20240101T100000Z\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nUID:t\r\nSUMMARY:x\r\nEND:VTODO\r\nEND:VCALENDAR\r\n",
        )?;
        write(
            &config.join("akonadi_mailfilter_agentrc"),
            "[General]\nfilters=1\n\n[Filter #0]\nname=Lists\nEnabled=true\napply-on=check-mail\noperator=and\nrules=1\nfieldA=From\nfuncA=contains\ncontentsA=rust-lang.org\nactions=2\naction-name-0=transfer\naction-args-0=12\naction-name-1=set status\naction-args-1=R\nStopProcessingHere=true\n",
        )?;

        let found = scan_install(
            &Install {
                config: config.clone(),
                data: data.clone(),
            },
            "KMail",
        );
        assert_eq!(found.app, App::KMail);
        assert_eq!(found.accounts.len(), 2);
        let imap = &found.accounts[0];
        assert_eq!(imap.email, "ana@example.org");
        assert_eq!(
            (imap.incoming_host.as_str(), imap.incoming_port),
            ("imap.example.org", 993)
        );
        assert!(!imap.incoming_starttls && !imap.pop3);
        assert_eq!(
            (imap.smtp_host.as_str(), imap.smtp_port, imap.smtp_tls),
            ("smtp.example.org", 465, Some(true))
        );
        assert_eq!(imap.username, "ana");
        assert_eq!(imap.signature, "-- \nAna");
        let pop = &found.accounts[1];
        assert!(pop.pop3);
        // POP3 resources go by the default identity.
        assert_eq!(pop.email, "ana@example.org");
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        let local_label = t!("manage-importers-kmail-local-folders");
        assert_eq!(
            labels,
            [
                format!("{local_label} › Inbox"),
                format!("{local_label} › Inbox › Receipts"),
                format!("{local_label} › Sent"),
                "Personal IMAP › INBOX".to_owned(),
            ]
        );
        assert_eq!(found.mailboxes[2].standard(), Some(Folder::Sent));
        // The cached messages: one inline, one in its own file; the
        // collection holding only headers isn't offered.
        let mut seen = Vec::new();
        read_found(&found.mailboxes[3], &mut |m| {
            seen.push(m.unwrap());
            Ok(())
        })?;
        assert_eq!(seen.len(), 2);
        assert!(String::from_utf8_lossy(&seen[1].raw).contains("Subject: two"));
        let s = seen[1].status.unwrap();
        assert!(s.read && s.flagged);
        assert_eq!(found.address_books.len(), 1);
        assert_eq!(found.address_books[0].count, 1);
        assert_eq!(
            found.address_books[0].cards()?[0].emails,
            ["bo@example.org"]
        );
        assert_eq!(found.calendars.len(), 1);
        assert_eq!(
            (found.calendars[0].events, found.calendars[0].tasks),
            (1, 1)
        );
        assert_eq!(found.filters.len(), 1);
        assert_eq!(found.filters[0].emails, ["ana@example.org"]);
        assert_eq!(found.filters[0].rules[0].actions.len(), 2);
        assert!(found.note.is_none());

        // With MySQL, that's said.
        write(
            &config.join("akonadi/akonadiserverrc"),
            "[%General]\nDriver=QMYSQL\n",
        )?;
        let found = scan_install(
            &Install {
                config: config.clone(),
                data,
            },
            "KMail",
        );
        assert!(found.note.is_some());
        assert_eq!(found.mailboxes.len(), 3);

        // The settings folder chosen by hand.
        let chosen = scan_dir(&config).expect("KMail");
        assert_eq!(chosen.accounts.len(), 2);
        // The Maildir alone.
        let alone = scan_dir(&local).expect("a KMail Maildir");
        assert_eq!(alone.mailboxes.len(), 3);
        let _ = std::fs::remove_dir_all(home);
        Ok(())
    }

    #[test]
    fn hosts_and_ports_are_split() {
        assert_eq!(host_and_port("imap.x:993"), ("imap.x".into(), Some(993)));
        assert_eq!(host_and_port("imap.x"), ("imap.x".into(), None));
        assert_eq!(host_and_port("[::1]:143"), ("::1".into(), Some(143)));
        assert_eq!(shown_name("sent-mail", true), "Sent");
        assert_eq!(shown_name("sent-mail", false), "sent-mail");
    }
}
