//! Local Folders' tests: names, the tree's shape, mail copied in from an
//! account and back, files other apps wrote, and the tree's location.
use super::*;
use std::prelude::v1::test;

/// A backend over a store of its own, and that store's directory.
fn backend() -> Result<(Backend, PathBuf)> {
    let path = std::env::temp_dir().join(format!("picacho-local-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(crate::manage::store::Store::open(&path)?));
    Ok((b, path))
}

fn done(b: Backend, path: PathBuf) -> Result<()> {
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}

fn path(parts: &[&str]) -> FolderPath {
    FolderPath::new(parts).unwrap()
}

/// A POP3 account (its mail kept on this computer) holding `messages` in
/// its inbox, with their rows.
fn account_with(b: &Backend, messages: &[&[u8]]) -> Result<(Account, Vec<Mail>)> {
    let mut a = Account::new(Provider::Pop3);
    a.email = "qa@example.com".into();
    let dir = b
        .store
        .path
        .join(format!("in-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir)?;
    let mut files = Vec::new();
    for (i, raw) in messages.iter().enumerate() {
        let file = dir.join(format!("{i}.eml"));
        std::fs::write(&file, raw)?;
        files.push(file);
    }
    let inbox = Mailbox::Standard(Folder::Inbox);
    b.import_messages(&a, &inbox, &files, &AtomicBool::new(false))?;
    let mut mails = b.store.messages(&a.id, inbox, 100)?;
    mails.sort_by_key(|m| m.date);
    Ok((a, mails))
}

const ONE: &[u8] = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: First\r\nDate: Mon, 1 Jan 2024 10:00:00 +0000\r\nMessage-ID: <1@x>\r\n\r\nThe first text\r\n";
const TWO: &[u8] = b"From: Bo <bo@example.org>\r\nTo: qa@example.com\r\nSubject: Second\r\nDate: Tue, 2 Jan 2024 10:00:00 +0000\r\nMessage-ID: <2@x>\r\n\r\nThe second text\r\n";

/// Names other apps gave become names a folder may have, or none.
#[test]
fn names_from_other_apps_are_made_usable() {
    assert_eq!(name_from("Receipts").as_deref(), Some("Receipts"));
    assert_eq!(name_from("  a/b\\c:d ").as_deref(), Some("a_b_c_d"));
    assert_eq!(name_from("..").as_deref(), None);
    assert_eq!(name_from(" . ").as_deref(), None);
    assert_eq!(name_from("\u{0}").as_deref(), Some("_"));
    assert_eq!(name_from(".Trash.").as_deref(), Some("Trash"));
    assert_eq!(name_from("new").as_deref(), Some("_new"));
    assert_eq!(name_from("nul.txt").as_deref(), Some("_nul.txt"));
    assert_eq!(name_from("COM1").as_deref(), Some("_COM1"));
    // Cut at a character's edge, within the longest name.
    let long = "é".repeat(200);
    let cut = name_from(&long).unwrap();
    assert!(cut.len() <= MAX_NAME && cut.chars().all(|c| c == 'é'));
    let dotted = format!("{}.é", "a".repeat(MAX_NAME - 1));
    assert_eq!(name_from(&dotted).unwrap(), "a".repeat(MAX_NAME - 1));
    for name in ["x", "a/b", "cur", "CON", &long, &dotted] {
        let made = name_from(name).unwrap();
        assert_eq!(check_name(&made).unwrap(), made);
    }
}

/// Names that would be separators, hidden, Maildir's own, reserved by
/// Windows or too long are refused; others are trimmed and kept.
#[test]
fn folder_names_are_checked() {
    assert_eq!(check_name("  Receipts 2024 ").unwrap(), "Receipts 2024");
    assert_eq!(check_name("ana@example.org").unwrap(), "ana@example.org");
    assert_eq!(check_name("Été — 夏").unwrap(), "Été — 夏");
    for bad in [
        "",
        "  ",
        "a/b",
        "a\\b",
        "a:b",
        "x*",
        "q?",
        "\"",
        "<",
        ">",
        "|",
        ".hidden",
        "dot.",
        "..",
        "cur",
        "NEW",
        "tmp",
        "CON",
        "nul.txt",
        "com1",
        "LPT9",
        "tab\there",
    ] {
        assert!(check_name(bad).is_err(), "{bad:?} is refused");
    }
    assert!(check_name("console").is_ok() && check_name("com10").is_ok());
    assert!(check_name(&"x".repeat(MAX_NAME)).is_ok());
    assert!(check_name(&"x".repeat(MAX_NAME + 1)).is_err());

    let deep: Vec<String> = (0..MAX_DEPTH).map(|i| format!("f{i}")).collect();
    let p = FolderPath::new(&deep).unwrap();
    assert!(p.child("one more").is_err());
    assert_eq!(p.key(), deep.join("/"));
    let q = path(&["Archive", "2024"]);
    assert_eq!(q.label(), "Archive › 2024");
    assert_eq!(q.parent(), Some(path(&["Archive"])));
    assert_eq!(q.depth(), 1);
    assert!(q.is_within(&path(&["Archive"])) && !path(&["Archive"]).is_within(&q));
    assert!(!path(&["Archived"]).is_within(&path(&["Archive"])));
    assert!(FolderPath::new(&["a", ""]).is_err() && FolderPath::new(&["..", "x"]).is_err());
    assert!(FolderPath::new::<&str>(&[]).is_err());
}

/// Folders are made (refusing one there already, case aside), listed
/// depth first in name order, renamed, moved (never into themselves) and
/// deleted with what they hold.
#[test]
fn folders_are_made_renamed_moved_and_deleted() -> Result<()> {
    let (b, store) = backend()?;
    assert!(b.local_folders()?.is_empty(), "made empty on first use");
    let work = b.create_local_folder(None, "Work")?;
    b.create_local_folder(None, "archive")?;
    let clients = b.create_local_folder(Some(&work), "Clients")?;
    assert!(
        b.create_local_folder(None, "work").is_err(),
        "the same name but for case"
    );
    assert!(b.create_local_folder(None, "Work").is_err());
    assert!(b.create_local_folder(Some(&path(&["Gone"])), "x").is_err());
    let names = |b: &Backend| -> Result<Vec<String>> {
        Ok(b.local_folders()?
            .into_iter()
            .map(|f| f.path.key())
            .collect())
    };
    assert_eq!(names(&b)?, ["archive", "Work", "Work/Clients"]);
    let listed = b.local_folders()?;
    assert!(listed[1].has_children && !listed[2].has_children);
    // Each folder is a Maildir of its own.
    let dir = clients.dir(&b.local_root());
    assert!(dir.join("cur").is_dir() && dir.join("new").is_dir() && dir.join("tmp").is_dir());

    let renamed = b.rename_local_folder(&work, "Office")?;
    assert_eq!(renamed, path(&["Office"]));
    assert_eq!(names(&b)?, ["archive", "Office", "Office/Clients"]);
    assert_eq!(
        b.rename_local_folder(&path(&["Office"]), "office")?,
        path(&["office"]),
        "only its case changes"
    );
    assert!(
        b.rename_local_folder(&path(&["office"]), "Archive")
            .is_err()
    );

    let office = path(&["office"]);
    assert!(b.move_local_folder(&office, Some(&office)).is_err());
    assert!(
        b.move_local_folder(&office, Some(&path(&["office", "Clients"])))
            .is_err()
    );
    let moved = b.move_local_folder(&office, Some(&path(&["archive"])))?;
    assert_eq!(moved, path(&["archive", "office"]));
    assert_eq!(
        names(&b)?,
        ["archive", "archive/office", "archive/office/Clients"]
    );
    let top = b.move_local_folder(&path(&["archive", "office", "Clients"]), None)?;
    assert_eq!(top, path(&["Clients"]));

    // Deleting moves it, with its messages and folders, into the Trash
    // (listed last); deleting it there, or emptying the Trash, is for good.
    let (a, mails) = account_with(&b, &[ONE, TWO])?;
    let stop = AtomicBool::new(false);
    b.copy_to_local(&a, &mails, &path(&["archive", "office"]), false, &stop)?;
    b.copy_to_local(&a, &mails[..1], &path(&["archive"]), false, &stop)?;
    let (deleted, moved) = b.delete_local_folder(&path(&["archive"]))?;
    assert_eq!(deleted, Deleted::ToTrash(3));
    assert_eq!(moved, Some(path(&["Trash", "archive"])));
    assert_eq!(
        names(&b)?,
        ["Clients", "Trash", "Trash/archive", "Trash/archive/office"]
    );
    let listed = b.local_folders()?;
    assert!(listed[1].trash && listed[1].in_trash && !listed[0].in_trash);
    assert!(listed[3].in_trash && !listed[3].trash);
    assert_eq!(
        b.local_messages(&path(&["Trash", "archive", "office"]))?
            .len(),
        2
    );
    // Another of the same name gets a name of its own there.
    b.create_local_folder(None, "archive")?;
    let (_, again) = b.delete_local_folder(&path(&["archive"]))?;
    assert_eq!(again, Some(path(&["Trash", "archive 2"])));
    // The Trash itself stays.
    let trash = path(&["Trash"]);
    assert!(b.delete_local_folder(&trash).is_err());
    assert!(b.rename_local_folder(&trash, "Bin").is_err());
    assert!(
        b.move_local_folder(&trash, Some(&path(&["Clients"])))
            .is_err()
    );
    // From the Trash: for good.
    let (gone, none) = b.delete_local_folder(&path(&["Trash", "archive 2"]))?;
    assert_eq!((gone, none), (Deleted::ForGood(0), None));
    // Restored by moving it out.
    b.move_local_folder(&path(&["Trash", "archive", "office"]), None)?;
    assert_eq!(b.local_messages(&path(&["office"]))?.len(), 2);
    assert_eq!(b.empty_local_trash()?, 1);
    assert_eq!(names(&b)?, ["Clients", "office", "Trash"]);
    done(b, store)
}

/// Mail is copied into a local folder exactly as delivered, with its
/// marks; copied again it isn't duplicated; with removal it leaves its
/// account once its file is there; marks change in the files' names; and
/// restored, it goes back to an account with its marks and leaves the
/// folder.
#[test]
fn mail_is_archived_locally_removed_from_its_account_and_restored() -> Result<()> {
    let (b, store) = backend()?;
    let (a, mut mails) = account_with(&b, &[ONE, TWO])?;
    mails[0].starred = true;
    mails[0].unread = false;
    mails[1].unread = true;
    b.store.save_messages(&mails)?;
    let folder = path(&["qa@example.com", "Inbox"]);
    let stop = AtomicBool::new(false);
    let inbox = Mailbox::Standard(Folder::Inbox);

    let copied = b.archive_to_local(&a, &inbox, &folder, None, false, &stop)?;
    assert_eq!((copied.done, copied.already, copied.skipped), (2, 0, 0));
    assert!(copied.removed.is_empty());
    assert_eq!(b.store.messages(&a.id, inbox.clone(), 10)?.len(), 2, "kept");

    let listed = b.local_messages(&folder)?;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].summary.subject, "Second", "newest first");
    assert_eq!(listed[1].summary.subject, "First");
    assert!(listed[1].read && listed[1].starred && !listed[0].read);
    assert_eq!(listed[1].summary.message_id, "<1@x>");
    assert_eq!(listed[1].summary.from, "ana@example.org");
    let raw = b.local_source(&folder, &listed[1].unique)?;
    assert_eq!(raw, ONE, "kept byte for byte");
    let counts = b.local_folders()?;
    let inbox_folder = counts.iter().find(|f| f.path == folder).unwrap();
    assert_eq!((inbox_folder.count, inbox_folder.unread), (2, 1));

    // Again, with removal: nothing is copied twice, and both leave.
    let again = b.archive_to_local(&a, &inbox, &folder, None, true, &stop)?;
    assert_eq!((again.done, again.already), (0, 2));
    assert_eq!(again.removed.len(), 2);
    assert!(b.store.messages(&a.id, inbox.clone(), 10)?.is_empty());
    assert_eq!(b.local_messages(&folder)?.len(), 2);

    // Marks are the files' names.
    let second = listed[0].unique.clone();
    assert_eq!(
        b.mark_local(&folder, std::slice::from_ref(&second), None, Some(true))?,
        1
    );
    let opened = b.open_local_message(&folder, &second)?;
    assert_eq!(opened.subject, "Second");
    assert!(
        opened
            .body
            .as_deref()
            .unwrap_or_default()
            .contains("The second text")
    );
    assert!(opened.starred && !opened.unread);
    let now = b.local_messages(&folder)?;
    let row = now.iter().find(|m| m.unique == second).unwrap();
    assert!(row.read && row.starred, "opening marked it read");
    let name = std::fs::read_dir(folder.dir(&b.local_root()).join("cur"))?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.starts_with(&second))
        .unwrap();
    assert!(name.ends_with(&format!("{}FS", maildir::INFO)), "{name}");

    // Restored into the account's archive, with their marks.
    let archive = Mailbox::Standard(Folder::Archive);
    let uniques: Vec<String> = now.iter().map(|m| m.unique.clone()).collect();
    let back = b.restore_from_local(&folder, &uniques, &a, &archive, true, &stop)?;
    assert_eq!((back.done, back.skipped, back.removed.len()), (2, 0, 2));
    assert!(b.local_messages(&folder)?.is_empty());
    let mut there = b.store.messages(&a.id, archive.clone(), 10)?;
    there.sort_by_key(|m| m.date);
    assert_eq!(there.len(), 2);
    assert!(there[0].starred && !there[0].unread);
    assert!(there[1].starred && !there[1].unread);
    assert!(
        b.restore_from_local(
            &folder,
            &uniques,
            &a,
            &Mailbox::Standard(Folder::Drafts),
            false,
            &stop
        )
        .is_err()
    );
    // Removing from mailboxes made of others isn't offered.
    assert!(
        b.archive_to_local(
            &a,
            &Mailbox::Standard(Folder::Starred),
            &folder,
            None,
            true,
            &stop
        )
        .is_err()
    );
    done(b, store)
}

/// Archiving only older mail leaves the rest; a stop asked for before
/// starting copies nothing.
#[test]
fn archiving_keeps_newer_mail_and_stops_when_asked() -> Result<()> {
    let (b, store) = backend()?;
    let (a, _) = account_with(&b, &[ONE, TWO])?;
    let folder = path(&["Old"]);
    let inbox = Mailbox::Standard(Folder::Inbox);
    let stopped = b.archive_to_local(&a, &inbox, &folder, None, true, &AtomicBool::new(true))?;
    assert!(stopped.stopped && stopped.done == 0 && stopped.removed.is_empty());
    // Between the two messages' dates.
    let cutoff =
        chrono::DateTime::parse_from_rfc2822("Tue, 2 Jan 2024 00:00:00 +0000")?.timestamp();
    let older = b.archive_to_local(
        &a,
        &inbox,
        &folder,
        Some(cutoff),
        true,
        &AtomicBool::new(false),
    )?;
    assert_eq!((older.done, older.removed.len()), (1, 1));
    let left = b.store.messages(&a.id, inbox, 10)?;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].subject, "Second");
    assert_eq!(b.local_messages(&folder)?[0].summary.subject, "First");
    done(b, store)
}

/// Messages move and copy between local folders with their marks, and
/// are deleted for good.
#[test]
fn messages_move_copy_and_delete_between_folders() -> Result<()> {
    let (b, store) = backend()?;
    let (a, mails) = account_with(&b, &[ONE, TWO])?;
    let (x, y) = (
        b.create_local_folder(None, "X")?,
        b.create_local_folder(None, "Y")?,
    );
    let stop = AtomicBool::new(false);
    b.copy_to_local(&a, &mails, &x, false, &stop)?;
    let listed = b.local_messages(&x)?;
    let first = vec![listed[1].unique.clone()];
    b.mark_local(&x, &first, None, Some(true))?;

    let copied = b.transfer_local(&x, &first, &y, true)?;
    assert_eq!((copied.done, copied.removed.len()), (1, 0));
    assert_eq!(b.local_messages(&x)?.len(), 2);
    let in_y = b.local_messages(&y)?;
    assert_eq!(in_y.len(), 1);
    assert!(
        in_y[0].starred && in_y[0].unique != first[0],
        "a copy of its own"
    );

    let moved = b.transfer_local(&x, &first, &y, false)?;
    assert_eq!(moved.removed, first);
    assert_eq!(b.local_messages(&x)?.len(), 1);
    let in_y = b.local_messages(&y)?;
    assert_eq!(in_y.len(), 2);
    assert!(
        in_y.iter()
            .all(|m| m.starred && m.summary.subject == "First")
    );
    assert!(b.transfer_local(&y, &first, &y, false).is_err());

    let all: Vec<String> = in_y.iter().map(|m| m.unique.clone()).collect();
    assert_eq!(b.delete_local_messages(&y, &all)?, 2);
    assert!(b.local_messages(&y)?.is_empty());
    done(b, store)
}

/// Files another app put in a folder are listed: `new` as unread, marks
/// from their names, damaged ones by their file's time; hidden files and
/// links are passed over; a file changed is read again.
#[test]
fn files_other_apps_wrote_are_listed() -> Result<()> {
    let (b, store) = backend()?;
    let folder = b.create_local_folder(None, "Imported")?;
    let dir = folder.dir(&b.local_root());
    std::fs::write(dir.join("new").join("1700000000.a.host"), ONE)?;
    std::fs::write(
        dir.join("cur")
            .join(format!("1700000001.b.host{}RS", maildir::INFO)),
        TWO,
    )?;
    std::fs::write(
        dir.join("cur").join("1700000002.c.host"),
        b"\xff\xfe not mail",
    )?;
    std::fs::write(dir.join("cur").join(".hidden"), ONE)?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        dir.join("new").join("1700000000.a.host"),
        dir.join("cur").join("link"),
    )?;
    // A directory that isn't a folder's name is no folder.
    std::fs::create_dir_all(dir.join(".dovecot"))?;
    let listed = b.local_messages(&folder)?;
    assert_eq!(listed.len(), 3);
    let by = |u: &str| listed.iter().find(|m| m.unique == u).unwrap();
    assert!(!by("1700000000.a.host").read);
    let two = by("1700000001.b.host");
    assert!(two.read && two.answered && !two.starred);
    assert_eq!(two.summary.subject, "Second");
    assert_eq!(b.local_index_size(&dir), 3);
    assert_eq!(
        b.local_folders()?
            .iter()
            .map(|f| f.path.key())
            .collect::<Vec<_>>(),
        ["Imported"]
    );

    // Changed on disk: read again.
    std::fs::write(
        dir.join("new").join("1700000000.a.host"),
        b"Subject: Rewritten\r\nDate: Mon, 1 Jan 2024 10:00:00 +0000\r\n\r\nNew text, longer than before\r\n",
    )?;
    let again = b.local_messages(&folder)?;
    let first = again
        .iter()
        .find(|m| m.unique == "1700000000.a.host")
        .unwrap();
    assert_eq!(first.summary.subject, "Rewritten");
    // Removed on disk: forgotten.
    std::fs::remove_file(dir.join("cur").join("1700000002.c.host"))?;
    assert_eq!(b.local_messages(&folder)?.len(), 2);
    assert_eq!(b.local_index_size(&dir), 2);
    done(b, store)
}

/// Mail files are imported into a local folder with their marks, and a
/// folder exports as mbox, oldest first.
#[test]
fn files_import_into_a_folder_and_it_exports_as_mbox() -> Result<()> {
    let (b, store) = backend()?;
    let folder = b.create_local_folder(None, "From files")?;
    let eml = store.join("one.eml");
    std::fs::write(
        &eml,
        b"From: a@x\nSubject: LF only\nDate: Mon, 1 Jan 2024 10:00:00 +0000\n\nText\n",
    )?;
    let mut mbox = Vec::new();
    write_mbox_message(&mut mbox, TWO, "bo@example.org", 1_704_189_600)?;
    let mbox_path = store.join("two.mbox");
    std::fs::write(&mbox_path, &mbox)?;
    let stop = AtomicBool::new(false);
    let imported = b.import_into_local(&[eml.clone(), mbox_path.clone()], &folder, &stop)?;
    assert_eq!((imported.done, imported.skipped), (2, 0));
    // Again: the message with a Message-ID is there already; the one
    // without can't be told from a new one.
    let again = b.import_into_local(&[eml.clone(), mbox_path], &folder, &stop)?;
    assert_eq!((again.done, again.already), (1, 1));
    let lf_only = b
        .local_messages(&folder)?
        .into_iter()
        .filter(|m| m.summary.subject == "LF only")
        .map(|m| m.unique)
        .collect::<Vec<_>>();
    assert_eq!(lf_only.len(), 2);
    b.delete_local_messages(&folder, &lf_only[..1])?;
    let listed = b.local_messages(&folder)?;
    assert_eq!(listed.len(), 2);
    assert!(
        listed.iter().all(|m| m.read),
        "imports are read unless the file says"
    );

    let out = store.join("out.mbox");
    assert_eq!(b.export_local(&folder, &out, &stop)?.done, 2);
    let text = std::fs::read_to_string(&out)?;
    let first = text.find("Subject: LF only").unwrap();
    let second = text.find("Subject: Second").unwrap();
    assert!(first < second, "oldest first");
    // Read back as any mbox is: both messages, whole.
    let mut back = Vec::new();
    super::archive::read_mbox(std::fs::File::open(&out)?, |m| {
        back.extend(m);
        Ok(())
    })?;
    assert_eq!(back.len(), 2);
    assert_eq!(back[1].raw, TWO);
    done(b, store)
}

/// A message that can't be written ends an import into a folder: the rest
/// aren't tried, what was written stays, and why is said.
#[cfg(unix)]
#[test]
fn an_import_stops_at_a_file_it_cannot_write() -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let (b, store) = backend()?;
    let folder = b.create_local_folder(None, "Read only")?;
    let tmp = folder.dir(&b.local_root()).join("tmp");
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o500))?;
    // Whoever may write anyway (root) can't see this.
    let probe = tmp.join("probe");
    if std::fs::write(&probe, b"x").is_ok() {
        std::fs::remove_file(&probe)?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o700))?;
        return done(b, store);
    }
    let stop = AtomicBool::new(false);
    let mut refused = 0;
    let fed = b.import_feed_into_local(&folder, &stop, &mut |add| {
        for raw in [ONE, TWO, ONE] {
            let message = MboxMessage {
                raw: raw.to_vec(),
                received: None,
                status: None,
            };
            if add(Some(message)).is_err() {
                refused += 1;
            }
        }
        Ok(())
    })?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o700))?;
    assert_eq!(refused, 3);
    assert_eq!((fed.outcome.done, fed.outcome.skipped), (0, 1));
    assert!(fed.first_error.is_some() && fed.read_error.is_none());
    assert!(b.local_messages(&folder)?.is_empty());
    done(b, store)
}

/// The tree may move to another location: an empty folder or one of
/// Maildir folders, never one with documents in it, the data directory or
/// a folder holding it. A location chosen but missing is reported, not
/// made again; the default is.
#[test]
fn the_tree_moves_only_to_folders_meant_for_mail() -> Result<()> {
    let (b, store) = backend()?;
    assert_eq!(b.local_root(), store.join(DIR));
    let documents = store.join("Documents");
    std::fs::create_dir_all(documents.join("Taxes"))?;
    std::fs::write(documents.join("letter.txt"), b"hi")?;
    assert!(b.set_local_root(Some(&documents)).is_err());
    assert!(
        b.set_local_root(Some(&documents.join("Taxes").join("..")))
            .is_err()
    );
    assert!(
        b.set_local_root(Some(&store)).is_err(),
        "the data directory"
    );
    assert!(b.set_local_root(Some(Path::new("relative"))).is_err());
    assert!(
        b.set_local_root(Some(&b.store.maildir_root().join("x")))
            .is_err()
    );

    // A Maildir tree another app keeps is taken.
    let mutt = store.join("mutt");
    std::fs::create_dir_all(mutt.join("lists").join("cur"))?;
    std::fs::create_dir_all(mutt.join("lists").join("new"))?;
    let chosen = b.set_local_root(Some(&mutt))?;
    assert!(chosen.join(MARKER).is_file());
    assert_eq!(
        b.local_folders()?
            .iter()
            .map(|f| f.path.key())
            .collect::<Vec<_>>(),
        ["lists"]
    );
    // Gone (a disk unplugged): reported.
    let moved_away = store.join("mutt-elsewhere");
    std::fs::rename(&mutt, &moved_away)?;
    assert!(b.local_folders().is_err());
    assert!(!mutt.exists(), "never made again");
    // Back to the default.
    assert_eq!(b.set_local_root(None)?, store.join(DIR));
    assert!(b.local_folders()?.is_empty());
    // An empty folder, made where missing.
    let fresh = store.join("Mail Archive");
    b.set_local_root(Some(&fresh))?;
    assert!(fresh.is_dir() && b.local_root_chosen());
    done(b, store)
}

/// Deleted messages go to the Trash with their marks, and from there for
/// good.
#[test]
fn deleted_messages_go_through_the_trash() -> Result<()> {
    let (b, store) = backend()?;
    let (a, mails) = account_with(&b, &[ONE, TWO])?;
    let work = b.create_local_folder(None, "Work")?;
    b.copy_to_local(&a, &mails, &work, false, &AtomicBool::new(false))?;
    let listed = b.local_messages(&work)?;
    let first = vec![listed[1].unique.clone()];
    b.mark_local(&work, &first, None, Some(true))?;
    assert_eq!(b.delete_local(&work, &first)?, Deleted::ToTrash(1));
    assert_eq!(b.local_messages(&work)?.len(), 1);
    let trash = b.local_trash()?;
    let binned = b.local_messages(&trash)?;
    assert_eq!(binned.len(), 1);
    assert!(binned[0].starred && binned[0].summary.subject == "First");
    let again = vec![binned[0].unique.clone()];
    assert_eq!(b.delete_local(&trash, &again)?, Deleted::ForGood(1));
    assert!(b.local_messages(&trash)?.is_empty());
    done(b, store)
}

/// A backend whose store keeps its keys in memory (not the keychain), so
/// its database can be encrypted in a test.
fn encryptable() -> Result<(Backend, PathBuf)> {
    let path = std::env::temp_dir().join(format!("picacho-local-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Arc::default();
    let store = crate::manage::store::Store::open_with_keys(&path, keys)?;
    Ok((Backend::new(Arc::new(store)), path))
}

/// Every file under `dir` (its messages' files), whole.
fn file_bytes(dir: &Path) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for sub in ["cur", "new"] {
        for e in std::fs::read_dir(dir.join(sub)).unwrap().flatten() {
            out.push(std::fs::read(e.path()).unwrap());
        }
    }
    out
}

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// While the database is encrypted, files (and their index rows) are
/// sealed and read as before; once it isn't, `local_upkeep` opens them
/// again, but for mail whose own encryption was opened to keep it, which
/// stays sealed.
#[test]
fn files_follow_the_databases_encryption() -> Result<()> {
    let (b, store) = encryptable()?;
    let (a, mails) = account_with(&b, &[ONE])?;
    let folder = b.create_local_folder(None, "Kept")?;
    let dir = folder.dir(&b.local_root());
    let stop = AtomicBool::new(false);
    b.copy_to_local(&a, &mails, &folder, false, &stop)?;
    assert!(!b.local_seal_pending(), "plain, as the database is");
    assert!(holds(&file_bytes(&dir)[0], b"The first text"));

    b.store.set_encrypted(true)?;
    assert!(b.local_seal_pending());
    assert!(!b.local_upkeep(100, &|| false)?);
    assert!(!b.local_seal_pending());
    // New files are sealed as they're written too.
    let (two, _) = account_with(&b, &[TWO])?;
    b.copy_to_local(
        &two,
        &b.store
            .messages(&two.id, Mailbox::Standard(Folder::Inbox), 10)?,
        &folder,
        false,
        &stop,
    )?;
    // A message kept from mail that was encrypted: sealed for good.
    let (zero, _, sealed) = b.local_deliver(
        &dir,
        b"Subject: Secret\r\n\r\nzero access text\r\n",
        "S",
        true,
    )?;
    assert!(sealed);
    for bytes in file_bytes(&dir) {
        assert!(is_sealed(&bytes));
        assert!(!holds(&bytes, b"text") && !holds(&bytes, b"Subject"));
    }
    let listed = b.local_messages(&folder)?;
    assert_eq!(listed.len(), 3);
    assert!(listed.iter().any(|m| m.summary.subject == "First"));
    for row in b.store.local_index(&dir_key(&dir))? {
        assert!(row.data.starts_with(seal::SEALED_ROW), "the index too");
    }
    let opened = b.open_local_message(&folder, &zero)?;
    assert_eq!(opened.subject, "Secret");
    assert_eq!(
        b.local_source(&folder, &zero)?,
        b"Subject: Secret\r\n\r\nzero access text\r\n"
    );
    // Marks still rename the sealed files.
    assert_eq!(
        b.mark_local(&folder, std::slice::from_ref(&zero), None, Some(true))?,
        1
    );
    assert!(
        b.local_messages(&folder)?
            .iter()
            .any(|m| m.unique == zero && m.starred)
    );

    b.store.set_encrypted(false)?;
    assert!(b.local_seal_pending());
    // A batch at a time.
    assert!(b.local_upkeep(1, &|| false)?);
    assert!(!b.local_upkeep(100, &|| false)?);
    let files = file_bytes(&dir);
    assert_eq!(
        files.iter().filter(|f| is_sealed(f)).count(),
        1,
        "the zero-access one"
    );
    assert!(files.iter().any(|f| holds(f, b"The first text")));
    let listed = b.local_messages(&folder)?;
    assert_eq!(listed.len(), 3);
    assert!(listed.iter().any(|m| m.summary.subject == "Second"));
    assert_eq!(b.open_local_message(&folder, &zero)?.subject, "Secret");
    // Copied into another folder, it stays sealed.
    let other = b.create_local_folder(None, "Other")?;
    b.transfer_local(&folder, std::slice::from_ref(&zero), &other, true)?;
    assert!(
        file_bytes(&other.dir(&b.local_root()))
            .iter()
            .all(|f| is_sealed(f))
    );
    // Exported, it's readable, as an export is meant to be.
    let out = store.join("out.mbox");
    b.export_local(&folder, &out, &stop)?;
    assert!(holds(&std::fs::read(&out)?, b"zero access text"));
    done(b, store)
}

impl Backend {
    /// How many rows the index keeps for the folder at `dir`.
    fn local_index_size(&self, dir: &Path) -> usize {
        self.store.local_index(&dir_key(dir)).unwrap().len()
    }
}
