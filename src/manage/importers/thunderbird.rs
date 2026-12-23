//! Thunderbird's profiles: `profiles.ini` in its folder lists them; each
//! keeps its accounts in `prefs.js` (`mail.account.*`, `mail.server.*`,
//! `mail.identity.*`, `mail.smtpserver.*`), its mail under `Mail/` and
//! `ImapMail/` (mbox files beside `.msf` indexes, subfolders in `.sbd`
//! folders, or Maildir folders with the Maildir store), and its address
//! books in SQLite files (`abook.sqlite`, `history.sqlite`, `abook-N`).
//! Each account's message filters are beside its mail
//! (`msgFilterRules.dat`, `filters`), its calendars kept on this computer
//! in `calendar-data/local.sqlite` (`calendar`), and its OpenPGP keys in
//! `pubring.gpg` and `secring.gpg` (`keys`).
use super::*;
use std::collections::HashMap;

#[path = "thunderbird_calendar.rs"]
pub(super) mod calendar;
#[path = "thunderbird_filters.rs"]
mod filters;
#[path = "thunderbird_keys.rs"]
mod keys;

pub(super) use calendar::read as read_calendar;
pub(super) use keys::import as import_keys;

/// The largest `prefs.js` and `profiles.ini` read.
const MAX_PREFS: u64 = 16 * 1024 * 1024;

/// Where Thunderbird keeps its profiles on this computer.
fn roots() -> Vec<PathBuf> {
    let Some(base) = directories::BaseDirs::new() else {
        return Vec::new();
    };
    let home = base.home_dir();
    let mut roots = vec![
        // Linux and the BSDs: its own, the Flatpak's and the Snap's.
        home.join(".thunderbird"),
        home.join(".var/app/org.mozilla.Thunderbird/.thunderbird"),
        home.join("snap/thunderbird/common/.thunderbird"),
        base.config_dir().join("thunderbird"),
        // macOS.
        home.join("Library/Thunderbird"),
    ];
    // Windows: %APPDATA%\Thunderbird.
    #[cfg(windows)]
    roots.push(base.data_dir().join("Thunderbird"));
    roots.retain(|r| r.join("profiles.ini").is_file());
    roots.dedup();
    roots
}

/// Every Thunderbird profile found.
pub(super) fn scan() -> Vec<FoundProfile> {
    let mut found = Vec::new();
    for root in roots() {
        for (name, path) in profiles_ini(&root) {
            if found.iter().any(|p: &FoundProfile| p.path == path) {
                continue;
            }
            if let Some(profile) = scan_profile_dir(&path, &name) {
                found.push(profile);
            }
        }
    }
    found
}

/// The profiles `profiles.ini` in `root` lists: (name, folder).
fn profiles_ini(root: &Path) -> Vec<(String, PathBuf)> {
    let file = root.join("profiles.ini");
    if crate::sys::fs::metadata(&file).map_or(true, |m| m.len() > MAX_PREFS) {
        return Vec::new();
    }
    let Ok(text) = crate::sys::fs::read_to_string(&file) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut section: HashMap<String, String> = HashMap::new();
    let mut in_profile = false;
    let mut flush = |section: &mut HashMap<String, String>, in_profile: bool| {
        if in_profile && let Some(path) = section.get("Path") {
            let relative = section.get("IsRelative").map(String::as_str) != Some("0");
            let path = if relative {
                root.join(path)
            } else {
                PathBuf::from(path)
            };
            let name = section
                .get("Name")
                .cloned()
                .unwrap_or_else(|| file_label(&path));
            out.push((name, path));
        }
        section.clear();
    };
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            flush(&mut section, in_profile);
            in_profile = line[1..line.len() - 1].starts_with("Profile");
        } else if let Some((k, v)) = line.split_once('=') {
            section.insert(k.trim().to_owned(), v.trim().to_owned());
        }
    }
    flush(&mut section, in_profile);
    out
}

/// A value of `prefs.js`.
#[derive(Clone, Debug, PartialEq)]
enum Pref {
    Text(String),
    Number(i64),
    Flag(bool),
}

impl Pref {
    fn text(&self) -> String {
        match self {
            Self::Text(t) => t.clone(),
            Self::Number(n) => n.to_string(),
            Self::Flag(b) => b.to_string(),
        }
    }
    fn number(&self) -> Option<i64> {
        match self {
            Self::Number(n) => Some(*n),
            Self::Text(t) => t.trim().parse().ok(),
            Self::Flag(_) => None,
        }
    }
}

/// The preferences in `prefs.js`'s text: `user_pref("name", value);` lines.
fn parse_prefs(text: &str) -> HashMap<String, Pref> {
    let mut prefs = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("user_pref(") else {
            continue;
        };
        let Some(inner) = rest.trim_end().strip_suffix(");") else {
            continue;
        };
        // `"name", value` is a JSON array without its brackets.
        let Ok(serde_json::Value::Array(parts)) =
            serde_json::from_str::<serde_json::Value>(&format!("[{inner}]"))
        else {
            continue;
        };
        let [serde_json::Value::String(name), value] = parts.as_slice() else {
            continue;
        };
        let value = match value {
            serde_json::Value::String(s) => Pref::Text(s.clone()),
            serde_json::Value::Bool(b) => Pref::Flag(*b),
            serde_json::Value::Number(n) => match n.as_i64() {
                Some(n) => Pref::Number(n),
                None => continue,
            },
            _ => continue,
        };
        prefs.insert(name.clone(), value);
    }
    prefs
}

/// A Thunderbird profile's accounts, mail and address books, or `None`
/// when `dir` isn't one (it has no `prefs.js`).
pub(super) fn scan_profile_dir(dir: &Path, name: &str) -> Option<FoundProfile> {
    let prefs_file = dir.join("prefs.js");
    if !prefs_file.is_file() {
        return None;
    }
    // Preferences are kilobytes; a file far larger isn't Thunderbird's.
    if crate::sys::fs::metadata(&prefs_file).ok()?.len() > MAX_PREFS {
        return None;
    }
    let text = crate::sys::fs::read_to_string(&prefs_file).ok()?;
    let prefs = parse_prefs(&text);
    let mut profile = FoundProfile::new(App::Thunderbird, name, dir);
    let get = |key: &str| prefs.get(key).map(Pref::text).unwrap_or_default();
    let number = |key: &str| prefs.get(key).and_then(Pref::number);
    let list = |key: &str| -> Vec<String> {
        get(key)
            .split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect()
    };
    let accounts = list("mail.accountmanager.accounts");
    // Each account's first identity's address.
    let email_of = |account: &str| -> Option<String> {
        let identity = list(&format!("mail.account.{account}.identities"))
            .into_iter()
            .next()?;
        let email = get(&format!("mail.identity.{identity}.useremail"));
        email.contains('@').then_some(email)
    };
    for account in &accounts {
        let server = get(&format!("mail.account.{account}.server"));
        if server.is_empty() {
            continue;
        }
        let s = |k: &str| get(&format!("mail.server.{server}.{k}"));
        let kind = s("type");
        let label = {
            let n = s("name");
            if n.is_empty() { s("hostname") } else { n }
        };
        // Its mail kept here: Local Folders, POP3's, and IMAP's offline copies.
        if let Some(mail_dir) = server_dir(dir, &prefs, &server) {
            let maildir = s("storeContractID").contains("maildir");
            mail_folders(
                &mail_dir,
                vec![label.clone()],
                maildir,
                0,
                &mut profile.mailboxes,
            );
            // Its filters: for its own address, or (Local Folders') for
            // the POP3 accounts that deliver there.
            let emails: Vec<String> = match kind.as_str() {
                "imap" | "pop3" => email_of(account).into_iter().collect(),
                "none" => accounts
                    .iter()
                    .filter(|other| {
                        let theirs = get(&format!("mail.account.{other}.server"));
                        get(&format!("mail.server.{theirs}.deferred_to_account")) == **account
                    })
                    .filter_map(|other| email_of(other))
                    .collect(),
                _ => Vec::new(),
            };
            if matches!(kind.as_str(), "imap" | "pop3" | "none")
                && let Some(found) = filters::read(
                    &mail_dir,
                    &label,
                    &format!("{}@{}", s("userName"), s("hostname")),
                    emails,
                )
            {
                profile.filters.push(found);
            }
        }
        if kind != "imap" && kind != "pop3" {
            continue;
        }
        let identities = list(&format!("mail.account.{account}.identities"));
        let Some(identity) = identities.first() else {
            continue;
        };
        let id = |k: &str| get(&format!("mail.identity.{identity}.{k}"));
        let email = id("useremail");
        if !email.contains('@') {
            continue;
        }
        // Its outgoing server, or the default one.
        let smtp = {
            let named = id("smtpServer");
            if named.is_empty() {
                get("mail.smtp.defaultserver")
            } else {
                named
            }
        };
        let out = |k: &str| {
            let v = get(&format!("mail.smtpserver.{smtp}.{k}"));
            if v.is_empty() {
                get(&format!("mail.outgoingserver.{smtp}.{k}"))
            } else {
                v
            }
        };
        let out_number = |k: &str| {
            number(&format!("mail.smtpserver.{smtp}.{k}"))
                .or_else(|| number(&format!("mail.outgoingserver.{smtp}.{k}")))
        };
        // socketType: 0 plain, 2 STARTTLS, 3 TLS. try_ssl, the same.
        let socket = number(&format!("mail.server.{server}.socketType")).unwrap_or(3);
        let pop3 = kind == "pop3";
        let incoming_port = number(&format!("mail.server.{server}.port"))
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p > 0)
            .unwrap_or(match (pop3, socket) {
                (true, 3) => 995,
                (true, _) => 110,
                (false, 3) => 993,
                (false, _) => 143,
            });
        let smtp_socket = out_number("try_ssl").unwrap_or(2);
        let smtp_port = out_number("port")
            .and_then(|p| u16::try_from(p).ok())
            .filter(|p| *p > 0)
            .unwrap_or(if smtp_socket == 3 { 465 } else { 587 });
        let username = s("userName");
        let signature = {
            let html = id("htmlSigText");
            let attached = prefs.get(&format!("mail.identity.{identity}.attach_signature"))
                == Some(&Pref::Flag(true));
            let file = id("sig_file");
            if html.is_empty() && attached && !file.is_empty() {
                // A signature file of its own, if small enough to be one
                // and not somewhere secrets are kept.
                super::signature_file(Path::new(&file), dir).unwrap_or_default()
            } else {
                html
            }
        };
        profile.accounts.push(FoundAccount {
            name: id("fullName"),
            pop3,
            incoming_host: s("hostname"),
            incoming_port,
            incoming_starttls: socket != 3,
            smtp_host: out("hostname"),
            smtp_port,
            smtp_tls: Some(smtp_socket == 3),
            username: if username.eq_ignore_ascii_case(&email) {
                String::new()
            } else {
                username
            },
            // authMethod 10 is OAuth2.
            oauth: number(&format!("mail.server.{server}.authMethod")) == Some(10),
            signature,
            email,
        });
    }
    profile.address_books = address_books(dir, &prefs);
    profile.calendars = calendar::calendars(dir, &prefs);
    profile.keys = keys::found(dir);
    Some(profile)
}

/// The folder a server keeps its mail in: `directory-rel` (`[ProfD]…`,
/// inside the profile) or `directory`; only one inside the profile or
/// that exists.
fn server_dir(profile: &Path, prefs: &HashMap<String, Pref>, server: &str) -> Option<PathBuf> {
    let rel = prefs
        .get(&format!("mail.server.{server}.directory-rel"))
        .map(Pref::text)
        .unwrap_or_default();
    if let Some(inside) = rel.strip_prefix("[ProfD]") {
        // Inside the profile: never up out of it.
        let path = profile.join(inside);
        let within = Path::new(inside).components().all(|c| {
            matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        });
        if within && path.is_dir() {
            return Some(path);
        }
    }
    let abs = prefs
        .get(&format!("mail.server.{server}.directory"))
        .map(Pref::text)
        .unwrap_or_default();
    let path = PathBuf::from(abs);
    (path.is_absolute() && path.is_dir()).then_some(path)
}

/// The mailboxes in a server's mail folder: mbox files (with their `.msf`
/// index beside them, or that start as mbox does) and their `.sbd`
/// subfolders, or Maildir folders.
pub(super) fn mail_folders(
    dir: &Path,
    names: Vec<String>,
    maildir: bool,
    depth: usize,
    out: &mut Vec<FoundMailbox>,
) {
    const MAX_DEPTH: usize = 16;
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in &entries {
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() || file_name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if let Some(stem) = file_name.strip_suffix(".sbd") {
            if kind.is_dir() {
                let mut child = names.clone();
                child.push(stem.to_owned());
                mail_folders(&path, child, maildir, depth + 1, out);
            }
            continue;
        }
        if file_name.contains('.') {
            // Indexes (.msf), filters, popstate and the like.
            continue;
        }
        let mut child = names.clone();
        child.push(file_name.clone());
        if kind.is_dir() && super::super::mail_files::is_maildir(&path) {
            out.push(FoundMailbox {
                path: child,
                source: MailSource::Folder(path.clone()),
                messages: super::super::mail_files::count_messages(&path),
                bytes: 0,
            });
        } else if kind.is_file() && !maildir {
            let bytes = size_of(&path);
            let indexed = dir.join(format!("{file_name}.msf")).is_file();
            if bytes > 0 && (indexed || looks_like_mbox(&path)) {
                out.push(FoundMailbox {
                    path: child,
                    source: MailSource::Mbox(path.clone()),
                    messages: 0,
                    bytes,
                });
            }
        }
    }
}

/// The profile's address books: those named in its preferences
/// (`ldap_2.servers.*.filename` with their names), else the two it
/// always has.
fn address_books(dir: &Path, prefs: &HashMap<String, Pref>) -> Vec<FoundBook> {
    let mut files: Vec<(String, String)> = Vec::new();
    for (key, value) in prefs {
        if let Some(server) = key
            .strip_prefix("ldap_2.servers.")
            .and_then(|k| k.strip_suffix(".filename"))
        {
            let file = value.text();
            if !file.ends_with(".sqlite") {
                continue;
            }
            let name = prefs
                .get(&format!("ldap_2.servers.{server}.description"))
                .map(Pref::text)
                .unwrap_or_else(|| file.clone());
            files.push((name, file));
        }
    }
    for (name, file) in [
        (t!("manage-importers-personal-address-book"), "abook.sqlite"),
        (t!("manage-importers-collected-addresses"), "history.sqlite"),
    ] {
        if !files.iter().any(|(_, f)| f == file) {
            files.push((name.to_owned(), file.to_owned()));
        }
    }
    files.sort();
    let mut books = Vec::new();
    for (name, file) in files {
        // A name from the preferences, never a path out of the profile.
        if file.contains(['/', '\\']) || file.starts_with('.') {
            continue;
        }
        let path = dir.join(&file);
        if !path.is_file() {
            continue;
        }
        match read_sqlite_book(&path) {
            Ok(cards) if !cards.is_empty() => books.push(FoundBook::of(name, cards)),
            Ok(_) => {}
            Err(e) => eprintln!("Picacho: couldn't read {}: {e:#}", path.display()),
        }
    }
    books
}

/// The cards in a Thunderbird address book (its `properties` table, a row
/// per card and property): the whole vCard where Thunderbird keeps one
/// (`_vCard`, since Thunderbird 102), else made from its fields.
fn read_sqlite_book(path: &Path) -> Result<Vec<Card>> {
    const MAX_CARDS: usize = 100_000;
    let db = open_foreign_sqlite(path)?;
    let mut q = db.prepare("SELECT card, name, value FROM properties ORDER BY card")?;
    let mut by_card: Vec<(String, HashMap<String, String>)> = Vec::new();
    let mut rows = q.query([])?;
    while let Some(row) = rows.next()? {
        let card: String = row.get(0)?;
        let name: String = row.get(1)?;
        let value: String = row.get::<_, Option<String>>(2)?.unwrap_or_default();
        match by_card.last_mut() {
            Some((c, props)) if *c == card => {
                props.insert(name, value);
            }
            _ => {
                if by_card.len() >= MAX_CARDS {
                    break;
                }
                by_card.push((card, HashMap::from([(name, value)])));
            }
        }
    }
    let mut cards = Vec::new();
    for (_, props) in by_card {
        let get = |k: &str| props.get(k).map(String::as_str).unwrap_or("");
        if let Some(vcard) = props.get("_vCard").filter(|v| !v.trim().is_empty())
            && let Some(card) = crate::sync::carddav::parse_vcards(vcard).into_iter().next()
        {
            cards.push(card);
            continue;
        }
        let emails: Vec<String> = ["PrimaryEmail", "SecondEmail"]
            .iter()
            .map(|k| get(k).to_owned())
            .filter(|e| !e.is_empty())
            .collect();
        let phones: Vec<String> = ["CellularNumber", "WorkPhone", "HomePhone"]
            .iter()
            .map(|k| get(k).to_owned())
            .filter(|p| !p.is_empty())
            .collect();
        if let Some(card) = card_from(
            get("FirstName"),
            get("LastName"),
            get("DisplayName"),
            get("Company"),
            get("Notes"),
            &emails,
            &phones,
        ) {
            cards.push(card);
        }
    }
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thunderbird_profile_is_read() -> Result<()> {
        let root = crate::sys::temp_dir().join(format!("picacho-tb-{}", uuid::Uuid::new_v4()));
        let profile = root.join("Profiles/abc.default");
        crate::sys::fs::create_dir_all(profile.join("Mail/Local Folders/Inbox.sbd"))?;
        crate::sys::fs::write(
            root.join("profiles.ini"),
            "[General]\nStartWithLastProfile=1\n\n[Profile0]\nName=default\nIsRelative=1\nPath=Profiles/abc.default\nDefault=1\n",
        )?;
        crate::sys::fs::write(
            profile.join("prefs.js"),
            r#"// Mozilla User Preferences
user_pref("mail.accountmanager.accounts", "account1,account2");
user_pref("mail.account.account1.identities", "id1");
user_pref("mail.account.account1.server", "server1");
user_pref("mail.account.account2.server", "server2");
user_pref("mail.identity.id1.fullName", "Ana \"A\" Lima");
user_pref("mail.identity.id1.useremail", "ana@example.org");
user_pref("mail.identity.id1.smtpServer", "smtp1");
user_pref("mail.identity.id1.htmlSigText", "-- Ana");
user_pref("mail.server.server1.hostname", "imap.example.org");
user_pref("mail.server.server1.type", "imap");
user_pref("mail.server.server1.port", 143);
user_pref("mail.server.server1.socketType", 2);
user_pref("mail.server.server1.userName", "ana");
user_pref("mail.server.server2.type", "none");
user_pref("mail.server.server2.name", "Local Folders");
user_pref("mail.server.server2.directory-rel", "[ProfD]Mail/Local Folders");
user_pref("mail.smtpserver.smtp1.hostname", "smtp.example.org");
user_pref("mail.smtpserver.smtp1.port", 465);
user_pref("mail.smtpserver.smtp1.try_ssl", 3);
"#,
        )?;
        let local = profile.join("Mail/Local Folders");
        crate::sys::fs::write(
            local.join("Inbox"),
            "From a@b Mon Jan  1 00:00:00 2024\nSubject: x\n\nx\n",
        )?;
        crate::sys::fs::write(local.join("Inbox.msf"), "index")?;
        crate::sys::fs::write(
            local.join("Inbox.sbd/Receipts"),
            "From a@b Mon Jan  1 00:00:00 2024\n\n",
        )?;
        crate::sys::fs::write(local.join("Inbox.sbd/Receipts.msf"), "")?;
        crate::sys::fs::write(local.join("Trash"), "")?;

        let profiles = profiles_ini(&root);
        assert_eq!(profiles, [("default".to_owned(), profile.clone())]);
        let found = scan_profile_dir(&profile, "default").unwrap();
        assert_eq!(found.accounts.len(), 1);
        let a = &found.accounts[0];
        assert_eq!(a.email, "ana@example.org");
        assert_eq!(a.name, "Ana \"A\" Lima");
        assert_eq!(
            (a.incoming_host.as_str(), a.incoming_port),
            ("imap.example.org", 143)
        );
        assert!(a.incoming_starttls && !a.pop3);
        assert_eq!(
            (a.smtp_host.as_str(), a.smtp_port, a.smtp_tls),
            ("smtp.example.org", 465, Some(true))
        );
        assert_eq!(a.username, "ana");
        assert_eq!(a.signature, "-- Ana");
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        // The empty Trash is left out.
        assert_eq!(
            labels,
            ["Local Folders › Inbox", "Local Folders › Inbox › Receipts"]
        );

        // An address book, both ways Thunderbird has kept cards.
        let db = rusqlite::Connection::open(profile.join("abook.sqlite"))?;
        db.execute_batch(
            "CREATE TABLE properties (card TEXT, name TEXT, value TEXT);
             INSERT INTO properties VALUES ('1','PrimaryEmail','bo@example.org'), ('1','DisplayName','Bo'),
               ('2','_vCard','BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Cy\r\nEMAIL:cy@example.org\r\nEND:VCARD\r\n');",
        )?;
        drop(db);
        let found = scan_profile_dir(&profile, "default").unwrap();
        assert_eq!(found.address_books.len(), 1);
        let cards = found.address_books[0].cards()?;
        let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Bo", "Cy"]);
        let _ = crate::sys::fs::remove_dir_all(root);
        Ok(())
    }
}
