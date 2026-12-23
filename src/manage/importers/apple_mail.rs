//! Apple Mail: `~/Library/Mail/V<n>` holds a folder per account and
//! `Mailboxes` (On My Mac), each with `.mbox` folders of `.emlx` messages
//! (nested mailboxes inside their parent's `.mbox`). Apple's Contacts keep
//! their cards in `AddressBook-v22.abcddb` SQLite files under
//! `~/Library/Application Support/AddressBook`. Accounts live in the
//! system's own account store, which other apps can't read, so none are
//! offered; their mail is.
//!
//! macOS lets apps read these only with Full Disk Access: a folder that
//! can't be listed is said so (`FoundProfile::note`).
use super::*;

/// Apple Mail's folder: the newest `V<n>` in `~/Library/Mail`.
fn mail_root() -> Option<PathBuf> {
    let home = directories::BaseDirs::new()?.home_dir().to_owned();
    let mail = home.join("Library/Mail");
    let entries = crate::sys::fs::read_dir(&mail).ok()?;
    entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let n: u32 = name.strip_prefix('V')?.parse().ok()?;
            Some((n, e.path()))
        })
        .max_by_key(|(n, _)| *n)
        .map(|(_, p)| p)
}

/// Apple Mail's mail and Apple's Contacts, if found.
pub(super) fn scan() -> Vec<FoundProfile> {
    let home = directories::BaseDirs::new().map(|b| b.home_dir().to_owned());
    let Some(home) = home else {
        return Vec::new();
    };
    let library_mail = home.join("Library/Mail");
    if !library_mail.exists() {
        return Vec::new();
    }
    let mut profile = match mail_root() {
        Some(root) => scan_root(&root),
        None => {
            // There, but not readable: macOS's privacy settings.
            let mut p = FoundProfile::new(App::AppleMail, "Apple Mail", &library_mail);
            p.note = Some(t!("manage-importers-apple-full-disk-access").to_owned());
            p
        }
    };
    profile.address_books = contacts(&home.join("Library/Application Support/AddressBook"));
    vec![profile]
}

/// Apple Mail's folder `root` (a `V<n>`): its accounts' mailboxes.
fn scan_root(root: &Path) -> FoundProfile {
    let mut profile = FoundProfile::new(App::AppleMail, "Apple Mail", root);
    let Ok(entries) = crate::sys::fs::read_dir(root) else {
        profile.note = Some(t!("manage-importers-apple-full-disk-access").to_owned());
        return profile;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    let mut unnamed = 0;
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "MailData" || name.starts_with('.') || !entry.path().is_dir() {
            continue;
        }
        let label = if name == "Mailboxes" {
            t!("manage-importers-on-my-mac").to_owned()
        } else if name.contains('@') {
            // Older layouts: `IMAP-ana@example.com@imap.example.com`.
            name.split_once('-')
                .map(|(_, rest)| rest)
                .unwrap_or(&name)
                .rsplit_once('@')
                .map(|(user, _)| user.to_owned())
                .unwrap_or_else(|| name.clone())
        } else {
            unnamed += 1;
            t!("manage-importers-apple-account", n = unnamed)
        };
        mailboxes(&entry.path(), vec![label], 0, &mut profile.mailboxes);
    }
    profile
}

/// The `.mbox` mailbox folders under `dir`, and those nested in them.
fn mailboxes(dir: &Path, names: Vec<String>, depth: usize, out: &mut Vec<FoundMailbox>) {
    const MAX_DEPTH: usize = 12;
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".mbox") else {
            continue;
        };
        let path = entry.path();
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let mut child = names.clone();
        child.push(stem.to_owned());
        let messages = super::super::mail_files::count_messages(&path);
        if messages > 0 {
            out.push(FoundMailbox {
                path: child.clone(),
                source: MailSource::Folder(path.clone()),
                messages,
                bytes: 0,
            });
        }
        mailboxes(&path, child, depth + 1, out);
    }
}

/// What a folder chosen by hand holds of Apple Mail's: its folder (a
/// `V<n>`, or `~/Library/Mail`), a mailbox exported from it (`Name.mbox`
/// with an `mbox` file inside), or mailbox folders of `.emlx`.
pub(super) fn scan_dir(dir: &Path) -> Option<FoundProfile> {
    let name = file_label(dir);
    // Exported: `Name.mbox/mbox`.
    let exported = dir.join("mbox");
    if exported.is_file() {
        let label = name.trim_end_matches(".mbox").to_owned();
        let mut profile = FoundProfile::new(App::AppleMail, label.clone(), dir);
        profile.mailboxes.push(FoundMailbox {
            path: vec![label],
            source: MailSource::Mbox(exported.clone()),
            messages: 0,
            bytes: size_of(&exported),
        });
        return Some(profile);
    }
    if name.starts_with('V') && dir.join("MailData").is_dir() {
        return Some(scan_root(dir));
    }
    if name == "Mail"
        && let Ok(entries) = crate::sys::fs::read_dir(dir)
        && let Some(root) = entries
            .flatten()
            .filter(|e| e.path().join("MailData").is_dir())
            .map(|e| e.path())
            .max()
    {
        return Some(scan_root(&root));
    }
    let mut profile = FoundProfile::new(App::AppleMail, name.clone(), dir);
    if name.ends_with(".mbox") {
        let label = name.trim_end_matches(".mbox").to_owned();
        let messages = super::super::mail_files::count_messages(dir);
        if messages > 0 {
            profile.mailboxes.push(FoundMailbox {
                path: vec![label.clone()],
                source: MailSource::Folder(dir.to_owned()),
                messages,
                bytes: 0,
            });
        }
        mailboxes(dir, vec![label], 0, &mut profile.mailboxes);
    } else {
        mailboxes(dir, vec![name], 0, &mut profile.mailboxes);
    }
    (!profile.mailboxes.is_empty()).then_some(profile)
}

/// Apple's Contacts: the cards in each `AddressBook-v22.abcddb` (the
/// folder's own and each of its `Sources`).
fn contacts(dir: &Path) -> Vec<FoundBook> {
    let mut files = Vec::new();
    let own = dir.join("AddressBook-v22.abcddb");
    if own.is_file() {
        files.push(own);
    }
    if let Ok(sources) = crate::sys::fs::read_dir(dir.join("Sources")) {
        for source in sources.flatten() {
            let file = source.path().join("AddressBook-v22.abcddb");
            if file.is_file() {
                files.push(file);
            }
        }
    }
    let mut cards = Vec::new();
    for file in files {
        match read_abcddb(&file) {
            Ok(found) => cards.extend(found),
            Err(e) => eprintln!("Picacho: couldn't read {}: {e:#}", file.display()),
        }
    }
    if cards.is_empty() {
        return Vec::new();
    }
    vec![FoundBook::of(t!("manage-importers-apple-contacts"), cards)]
}

/// The cards in one Contacts database: each record's name and company,
/// with its addresses and numbers from their own tables.
pub(super) fn read_abcddb(path: &Path) -> Result<Vec<Card>> {
    use std::collections::HashMap;
    const MAX_CARDS: usize = 100_000;
    let db = open_foreign_sqlite(path)?;
    let mut emails: HashMap<i64, Vec<String>> = HashMap::new();
    {
        let mut q = db
            .prepare("SELECT ZOWNER, ZADDRESS FROM ZABCDEMAILADDRESS ORDER BY ZORDERINGINDEX")
            .or_else(|_| db.prepare("SELECT ZOWNER, ZADDRESS FROM ZABCDEMAILADDRESS"))?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            if let (Some(owner), Some(address)) =
                (r.get::<_, Option<i64>>(0)?, r.get::<_, Option<String>>(1)?)
            {
                emails.entry(owner).or_default().push(address);
            }
        }
    }
    let mut phones: HashMap<i64, Vec<String>> = HashMap::new();
    if let Ok(mut q) = db.prepare("SELECT ZOWNER, ZFULLNUMBER FROM ZABCDPHONENUMBER") {
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            if let (Some(owner), Some(number)) =
                (r.get::<_, Option<i64>>(0)?, r.get::<_, Option<String>>(1)?)
            {
                phones.entry(owner).or_default().push(number);
            }
        }
    }
    let mut notes: HashMap<i64, String> = HashMap::new();
    if let Ok(mut q) = db.prepare("SELECT ZCONTACT, ZTEXT FROM ZABCDNOTE") {
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            if let (Some(owner), Some(text)) =
                (r.get::<_, Option<i64>>(0)?, r.get::<_, Option<String>>(1)?)
            {
                notes.insert(owner, text);
            }
        }
    }
    let mut q = db
        .prepare("SELECT Z_PK, ZFIRSTNAME, ZLASTNAME, ZORGANIZATION, ZNICKNAME FROM ZABCDRECORD")?;
    let mut rows = q.query([])?;
    let mut cards = Vec::new();
    while let Some(r) = rows.next()? {
        if cards.len() >= MAX_CARDS {
            break;
        }
        let pk: i64 = r.get(0)?;
        let text = |i: usize| -> rusqlite::Result<String> {
            Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default())
        };
        let (first, last, org, nick) = (text(1)?, text(2)?, text(3)?, text(4)?);
        let shown = if first.is_empty() && last.is_empty() {
            if nick.is_empty() { org.clone() } else { nick }
        } else {
            String::new()
        };
        if let Some(card) = card_from(
            &first,
            &last,
            &shown,
            &org,
            notes.get(&pk).map(String::as_str).unwrap_or(""),
            emails.get(&pk).map(Vec::as_slice).unwrap_or(&[]),
            phones.get(&pk).map(Vec::as_slice).unwrap_or(&[]),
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
    fn apple_mail_folders_and_contacts_are_read() -> Result<()> {
        let root = crate::sys::temp_dir().join(format!("picacho-apple-{}", uuid::Uuid::new_v4()));
        let v10 = root.join("V10");
        crate::sys::fs::create_dir_all(v10.join("MailData"))?;
        let message = b"Subject: hi\n\nhello\n";
        let mut emlx = format!("{}\n", message.len()).into_bytes();
        emlx.extend_from_slice(message);
        let inbox = v10.join("Mailboxes/Receipts.mbox/X/Data/Messages");
        crate::sys::fs::create_dir_all(&inbox)?;
        crate::sys::fs::write(inbox.join("1.emlx"), &emlx)?;
        let nested = v10.join("Mailboxes/Receipts.mbox/2024.mbox/Messages");
        crate::sys::fs::create_dir_all(&nested)?;
        crate::sys::fs::write(nested.join("2.emlx"), &emlx)?;
        let found = scan_dir(&v10).unwrap();
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        let mac = t!("manage-importers-on-my-mac");
        assert_eq!(
            labels,
            [
                format!("{mac} › Receipts"),
                format!("{mac} › Receipts › 2024")
            ]
        );
        assert_eq!(found.mailboxes[0].messages, 1);

        // An exported mailbox.
        let exported = root.join("Old.mbox");
        crate::sys::fs::create_dir_all(&exported)?;
        crate::sys::fs::write(
            exported.join("mbox"),
            "From a@b Mon Jan  1 00:00:00 2024\n\nx\n",
        )?;
        let found = scan_dir(&exported).unwrap();
        assert_eq!(found.mailboxes[0].path, ["Old"]);

        let book = root.join("AddressBook-v22.abcddb");
        let db = rusqlite::Connection::open(&book)?;
        db.execute_batch(
            "CREATE TABLE ZABCDRECORD (Z_PK INTEGER, ZFIRSTNAME TEXT, ZLASTNAME TEXT, ZORGANIZATION TEXT, ZNICKNAME TEXT);
             CREATE TABLE ZABCDEMAILADDRESS (ZOWNER INTEGER, ZADDRESS TEXT, ZORDERINGINDEX INTEGER);
             CREATE TABLE ZABCDPHONENUMBER (ZOWNER INTEGER, ZFULLNUMBER TEXT);
             INSERT INTO ZABCDRECORD VALUES (1, 'Ana', 'Lima', NULL, NULL), (2, NULL, NULL, 'Shop', NULL), (3, 'No', 'One', NULL, NULL);
             INSERT INTO ZABCDEMAILADDRESS VALUES (1, 'ana@example.org', 0), (2, 'shop@example.org', 0);
             INSERT INTO ZABCDPHONENUMBER VALUES (1, '+1 555 0100');",
        )?;
        drop(db);
        let cards = read_abcddb(&book)?;
        let names: Vec<&str> = cards.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Ana Lima", "Shop"]);
        assert_eq!(cards[0].phones, ["+1 555 0100"]);
        let _ = crate::sys::fs::remove_dir_all(root);
        Ok(())
    }
}
