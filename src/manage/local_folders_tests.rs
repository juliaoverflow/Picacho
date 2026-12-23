//! Local Folders' tests: names, the tree's shape, mail copied in from an
//! account and back, files other apps wrote, and the tree's location.
use super::*;
use std::prelude::v1::test;

/// A backend over a store of its own, and that store's directory.
fn backend() -> Result<(Backend, PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-local-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(crate::manage::store::Store::open(&path)?));
    Ok((b, path))
}

fn done(b: Backend, path: PathBuf) -> Result<()> {
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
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
    crate::sys::fs::create_dir_all(&dir)?;
    let mut files = Vec::new();
    for (i, raw) in messages.iter().enumerate() {
        let file = dir.join(format!("{i}.eml"));
        crate::sys::fs::write(&file, raw)?;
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
    let name = crate::sys::fs::read_dir(folder.dir(&b.local_root()).join("cur"))?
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
    crate::sys::fs::write(dir.join("new").join("1700000000.a.host"), ONE)?;
    crate::sys::fs::write(
        dir.join("cur")
            .join(format!("1700000001.b.host{}RS", maildir::INFO)),
        TWO,
    )?;
    crate::sys::fs::write(
        dir.join("cur").join("1700000002.c.host"),
        b"\xff\xfe not mail",
    )?;
    crate::sys::fs::write(dir.join("cur").join(".hidden"), ONE)?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        dir.join("new").join("1700000000.a.host"),
        dir.join("cur").join("link"),
    )?;
    // A directory that isn't a folder's name is no folder.
    crate::sys::fs::create_dir_all(dir.join(".dovecot"))?;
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
    crate::sys::fs::write(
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
    crate::sys::fs::remove_file(dir.join("cur").join("1700000002.c.host"))?;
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
    crate::sys::fs::write(
        &eml,
        b"From: a@x\nSubject: LF only\nDate: Mon, 1 Jan 2024 10:00:00 +0000\n\nText\n",
    )?;
    let mut mbox = Vec::new();
    write_mbox_message(&mut mbox, TWO, "bo@example.org", 1_704_189_600)?;
    let mbox_path = store.join("two.mbox");
    crate::sys::fs::write(&mbox_path, &mbox)?;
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
    let text = crate::sys::fs::read_to_string(&out)?;
    let first = text.find("Subject: LF only").unwrap();
    let second = text.find("Subject: Second").unwrap();
    assert!(first < second, "oldest first");
    // Read back as any mbox is: both messages, whole.
    let mut back = Vec::new();
    super::archive::read_mbox(crate::sys::fs::File::open(&out)?, |m| {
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
    crate::sys::fs::set_permissions(&tmp, crate::sys::fs::Permissions::from_mode(0o500))?;
    // Whoever may write anyway (root) can't see this.
    let probe = tmp.join("probe");
    if crate::sys::fs::write(&probe, b"x").is_ok() {
        crate::sys::fs::remove_file(&probe)?;
        crate::sys::fs::set_permissions(&tmp, crate::sys::fs::Permissions::from_mode(0o700))?;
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
    crate::sys::fs::set_permissions(&tmp, crate::sys::fs::Permissions::from_mode(0o700))?;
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
    crate::sys::fs::create_dir_all(documents.join("Taxes"))?;
    crate::sys::fs::write(documents.join("letter.txt"), b"hi")?;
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
    crate::sys::fs::create_dir_all(mutt.join("lists").join("cur"))?;
    crate::sys::fs::create_dir_all(mutt.join("lists").join("new"))?;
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
    crate::sys::fs::rename(&mutt, &moved_away)?;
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
    let path = crate::sys::temp_dir().join(format!("picacho-local-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Arc::default();
    let store = crate::manage::store::Store::open_with_keys(&path, keys)?;
    Ok((Backend::new(Arc::new(store)), path))
}

/// Every file under `dir` (its messages' files), whole.
fn file_bytes(dir: &Path) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for sub in ["cur", "new"] {
        for e in crate::sys::fs::read_dir(dir.join(sub)).unwrap().flatten() {
            out.push(crate::sys::fs::read(e.path()).unwrap());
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
    assert!(holds(&crate::sys::fs::read(&out)?, b"zero access text"));
    done(b, store)
}

impl Backend {
    /// How many rows the index keeps for the folder at `dir`.
    fn local_index_size(&self, dir: &Path) -> usize {
        self.store.local_index(&dir_key(dir)).unwrap().len()
    }
}

/// A received message: text, then a PDF (about 17 KB) and a picture
/// attached.
fn with_files() -> Vec<u8> {
    let head: &[u8] = b"From: Ana <ana@example.org>\r\n\
To: qa@example.com\r\n\
Subject: The plan\r\n\
Date: Sat, 24 Oct 2026 10:00:00 +0000\r\n\
Message-ID: <plan@example.org>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=\"b\"\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
The plan is attached.\r\n\
--b\r\n\
Content-Type: application/pdf; name=\"plan.pdf\"\r\n\
Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0xLjQKJcfsj6IKUExBTkRBVEFQTEFOREFUQVBMQU5EQVRBUExBTkRBVEFQTEFO\r\n";
    let tail: &[u8] = b"--b\r\n\
Content-Type: image/png; name=\"photo.png\"\r\n\
Content-Disposition: attachment; filename=\"photo.png\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGA\r\n\
--b--\r\n";
    let mut raw = head.to_vec();
    for _ in 0..300 {
        raw.extend_from_slice(&[b'A'; 76]);
        raw.extend_from_slice(b"\r\n");
    }
    raw.extend_from_slice(tail);
    raw
}

/// A local folder holding `raw`, read and starred: the folder, and the
/// file's unique name.
fn local_with(b: &Backend, raw: &[u8]) -> Result<(FolderPath, String)> {
    let folder = b.create_local_folder(None, "Kept")?;
    let dir = b.local_dir(&folder)?;
    let (unique, _, _) = b.local_deliver(&dir, raw, "FS", false)?;
    Ok((folder, unique))
}

/// Paths as the notes name them, for `detach_local_attachments_then`.
fn shown(saved: &[PathBuf]) -> Result<Vec<String>> {
    Ok(saved.iter().map(|p| p.display().to_string()).collect())
}

/// Delete Attachments on a local message: the file rewritten in place
/// with a note where the attachment was, its name and marks kept, the
/// other attachment untouched, nothing left in `tmp`.
#[test]
fn a_local_messages_attachments_are_stripped_in_place() -> Result<()> {
    let (b, p) = backend()?;
    let (folder, unique) = local_with(&b, &with_files())?;
    let before = b.open_local_message(&folder, &unique)?;
    assert_eq!(before.attachments().len(), 2);
    let pdf = before.attachments()[0].clone();
    assert_eq!(pdf.name, "plan.pdf");
    let stripped = b.delete_local_attachments(
        &folder,
        &unique,
        before.attachments(),
        std::slice::from_ref(&pdf),
    )?;
    assert_eq!(stripped.names, ["plan.pdf"]);
    assert!(stripped.freed > 0);
    assert!(stripped.saved.is_empty());
    assert_eq!(stripped.id, Some(mail_id(&folder, &unique)));
    let listed = b.local_messages(&folder)?;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].unique, unique);
    assert!(listed[0].read && listed[0].starred);
    let after = b.open_local_message(&folder, &unique)?;
    let names: Vec<&str> = after
        .attachments()
        .iter()
        .map(|a| a.name.as_str())
        .collect();
    assert_eq!(names, ["photo.png"]);
    let source = b.local_source(&folder, &unique)?;
    assert!(memchr::memmem::find(&source, b"text/x-moz-deleted").is_some());
    assert!(memchr::memmem::find(&source, b"JVBERi0x").is_none());
    assert!(memchr::memmem::find(&source, b"iVBORw0K").is_some());
    let dir = b.local_dir(&folder)?;
    assert_eq!(crate::sys::fs::read_dir(dir.join("tmp"))?.count(), 0);
    // None left to take out: refused, the file as it was.
    let photo = after.attachments().to_vec();
    b.delete_local_attachments(&folder, &unique, &photo, &photo)?;
    assert!(
        b.delete_local_attachments(&folder, &unique, &[], &[])
            .is_err()
    );
    done(b, p)
}

/// Detach on a local message saves each attachment before anything is
/// taken out: a failure to put them where chosen, or a file changed
/// meanwhile, removes nothing; done, each note says where it went.
#[test]
fn detaching_from_a_local_message_saves_first_and_never_overwrites_a_change() -> Result<()> {
    let (b, p) = backend()?;
    let (folder, unique) = local_with(&b, &with_files())?;
    let out = p.join("out");
    crate::sys::fs::create_dir_all(&out)?;
    let to = DetachTo::Folder(out.clone());
    let failed = b.detach_local_attachments_then(&folder, &unique, &[], &[], &to, &mut |_| {
        anyhow::bail!("the folder went away")
    });
    assert!(failed.is_err());
    assert_eq!(b.local_source(&folder, &unique)?, with_files());

    // Another app changes the file while the attachments are saved.
    let dir = b.local_dir(&folder)?;
    let other = p.join("other");
    crate::sys::fs::create_dir_all(&other)?;
    let changed = b.detach_local_attachments_then(
        &folder,
        &unique,
        &[],
        &[],
        &DetachTo::Folder(other),
        &mut |saved| {
            let f = locate(&dir, std::slice::from_ref(&unique))
                .remove(&unique)
                .expect("there");
            let mut grown = crate::sys::fs::read(&f.path)?;
            grown.extend_from_slice(b"\r\n");
            crate::sys::fs::write(&f.path, grown)?;
            shown(saved)
        },
    );
    assert!(changed.is_err(), "{changed:?}");
    let kept = b.local_source(&folder, &unique)?;
    assert!(kept.starts_with(&with_files()) && kept.len() == with_files().len() + 2);

    let saved_to = p.join("saved");
    crate::sys::fs::create_dir_all(&saved_to)?;
    let stripped = b.detach_local_attachments_then(
        &folder,
        &unique,
        &[],
        &[],
        &DetachTo::Folder(saved_to.clone()),
        &mut |saved| shown(saved),
    )?;
    assert_eq!(stripped.names, ["plan.pdf", "photo.png"]);
    assert_eq!(stripped.saved.len(), 2);
    assert!(crate::sys::fs::read(saved_to.join("plan.pdf"))?.starts_with(b"%PDF-1.4"));
    assert!(crate::sys::fs::read(saved_to.join("photo.png"))?.starts_with(b"\x89PNG"));
    let source = b.local_source(&folder, &unique)?;
    assert!(memchr::memmem::find(&source, b"AttachmentDetached").is_some());
    assert!(
        b.open_local_message(&folder, &unique)?
            .attachments()
            .is_empty()
    );

    // One attachment to a file of its own; several need a folder.
    let (other_folder, second) = {
        let folder = b.create_local_folder(None, "More")?;
        let dir = b.local_dir(&folder)?;
        let (unique, _, _) = b.local_deliver(&dir, &with_files(), "S", false)?;
        (folder, unique)
    };
    let file = p.join("one.pdf");
    assert!(
        b.detach_local_attachments_then(
            &other_folder,
            &second,
            &[],
            &[],
            &DetachTo::File(ChosenFile::now(file.clone())),
            &mut |saved| shown(saved),
        )
        .is_err()
    );
    let all = b
        .open_local_message(&other_folder, &second)?
        .attachments()
        .to_vec();
    let pdf = all[0].clone();
    b.detach_local_attachments_then(
        &other_folder,
        &second,
        &all,
        &[pdf],
        &DetachTo::File(ChosenFile::now(file.clone())),
        &mut |saved| shown(saved),
    )?;
    assert!(crate::sys::fs::read(&file)?.starts_with(b"%PDF-1.4"));
    done(b, p)
}

/// Files taken from one listing, one after another: each is found by what
/// it held, and one that's gone isn't taken for another of its name.
#[test]
fn an_old_listing_of_a_local_message_takes_no_other_file() -> Result<()> {
    let (b, p) = backend()?;
    let cat = "begin 644 cat.txt\r\n#0V%T\r\n`\r\nend\r\n";
    let raw = format!(
        "Subject: x\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n{cat}\r\n--b\r\nContent-Type: text/csv; name=a.csv\r\n\r\n1\r\n--b\r\nContent-Type: text/csv; name=a.csv\r\n\r\n2\r\n--b--\r\n"
    );
    let (folder, unique) = local_with(&b, raw.as_bytes())?;
    let listed = b
        .open_local_message(&folder, &unique)?
        .attachments()
        .to_vec();
    assert_eq!(listed.len(), 3);
    b.delete_local_attachments(&folder, &unique, &listed, &listed[..1])?;
    let to = DetachTo::Folder(p.join("saved"));
    crate::sys::fs::create_dir_all(p.join("saved"))?;
    let detach = || {
        let one = std::slice::from_ref(&listed[1]);
        b.detach_local_attachments_then(&folder, &unique, &listed, one, &to, &mut |s| shown(s))
    };
    let detached = detach()?;
    assert_eq!(crate::sys::fs::read(&detached.saved[0])?, b"1");
    let before = b.local_source(&folder, &unique)?;
    assert!(detach().is_err());
    assert_eq!(b.local_source(&folder, &unique)?, before);
    let left = b.open_local_message(&folder, &unique)?;
    assert_eq!(left.attachments().len(), 1);
    assert!(before.windows(5).any(|w| w == b"\r\n2\r\n"));
    done(b, p)
}

/// A message whose copy here lost its attachments isn't there already:
/// archived again, it's kept whole before the server's goes.
#[test]
fn a_copy_without_its_attachments_isnt_the_message() -> Result<()> {
    let (b, p) = backend()?;
    let mut a = Account::new(Provider::Pop3);
    a.id = "pop".into();
    let raw = b"From: a@example.org\r\nSubject: Files\r\nMessage-ID: <files@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n--b\r\nContent-Type: text/csv; name=a.csv\r\n\r\n1,2\r\n--b--\r\n";
    let m = parse_message(raw, &a, "pop:pop:1", Folder::Inbox, "INBOX", 0)?;
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(&m.id, raw)?;
    let folder = b.create_local_folder(None, "Files")?;
    let never = AtomicBool::new(false);
    let mails = std::slice::from_ref(&m);
    assert_eq!(b.copy_to_local(&a, mails, &folder, false, &never)?.done, 1);
    assert_eq!(
        b.copy_to_local(&a, mails, &folder, false, &never)?.already,
        1
    );
    let unique = b.local_messages(&folder)?[0].unique.clone();
    b.delete_local_attachments(&folder, &unique, &[], &[])?;
    let outcome = b.copy_to_local(&a, mails, &folder, true, &never)?;
    assert_eq!((outcome.done, outcome.removed.len()), (1, 1));
    let kept: Vec<Vec<u8>> = b
        .local_messages(&folder)?
        .iter()
        .map(|l| b.local_source(&folder, &l.unique).unwrap())
        .collect();
    assert!(kept.iter().any(|k| k == raw));
    done(b, p)
}

/// Encrypted mail keeps its attachments: they're inside the encryption.
#[test]
fn encrypted_local_mail_keeps_its_attachments() -> Result<()> {
    let (b, p) = backend()?;
    let raw: &[u8] = b"From: Ana <ana@example.org>\r\n\
To: qa@example.com\r\n\
Subject: Sealed\r\n\
Message-ID: <sealed@example.org>\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=\"e\"\r\n\
\r\n\
--e\r\n\
Content-Type: application/pgp-encrypted\r\n\
\r\n\
Version: 1\r\n\
--e\r\n\
Content-Type: application/octet-stream; name=\"encrypted.asc\"\r\n\
Content-Disposition: attachment; filename=\"encrypted.asc\"\r\n\
\r\n\
-----BEGIN PGP MESSAGE-----\r\n\
\r\n\
hQEMA0000000000000AQf/\r\n\
-----END PGP MESSAGE-----\r\n\
--e--\r\n";
    let (folder, unique) = local_with(&b, raw)?;
    assert!(
        b.delete_local_attachments(&folder, &unique, &[], &[])
            .is_err()
    );
    assert_eq!(b.local_source(&folder, &unique)?, raw);
    done(b, p)
}

/// Settings → Storage's report: an account's mail by size, sender and
/// attachment, the largest in Local Folders, and Picacho's own files.
#[test]
fn the_storage_report_finds_the_largest_mail_here_and_in_local_folders() -> Result<()> {
    let (b, p) = backend()?;
    let files = with_files();
    let (a, _) = account_with(&b, &[ONE, TWO, files.as_slice()])?;
    let (_, unique) = local_with(&b, &with_files())?;
    let report = b.storage_report(std::slice::from_ref(&a), &|| false)?;
    assert!(!report.stopped);
    let usage = &report.accounts[0];
    assert_eq!(usage.here.messages, 3);
    assert_eq!(usage.here.with_attachments, with_files().len() as u64);
    assert_eq!(usage.messages.len(), 3);
    assert_eq!(usage.messages[0].subject, "The plan");
    assert!(usage.messages[0].has_attachments);
    let names: Vec<&str> = usage.attachments.iter().map(|x| x.name.as_str()).collect();
    assert!(names.contains(&"plan.pdf") && names.contains(&"photo.png"));
    assert_eq!(usage.senders[0].address, "ana@example.org");
    assert_eq!(usage.senders[0].messages, 2);
    assert_eq!(report.local.len(), 1);
    assert_eq!(report.local[0].unique, unique);
    assert_eq!(report.local[0].subject, "The plan");
    assert!(report.local[0].attachments);
    assert!(report.device.local_folders.bytes >= with_files().len() as u64);
    assert!(report.device.database.file > 0);
    assert!(report.device.total() >= report.device.database.file);
    // Asked to stop at once: nothing measured, and said so.
    let stopped = b.storage_report(&[a], &|| true)?;
    assert!(stopped.stopped && stopped.accounts.is_empty());
    done(b, p)
}

/// A store without Local Folders measures them as nothing, and makes none.
#[test]
fn measuring_makes_no_local_folders() -> Result<()> {
    let (b, p) = backend()?;
    let report = b.storage_report(&[], &|| false)?;
    assert!(report.local.is_empty());
    assert_eq!(report.device.local_folders.bytes, 0);
    assert!(!b.local_root().exists());
    done(b, p)
}

/// mbsync's and offlineimap's UIDs (`,U=`, `,FMD5=`) leave a name moved
/// to another folder; the rest of the name stays.
#[test]
fn sync_tools_uids_leave_moved_names() {
    assert_eq!(
        moved_unique("1700000000.R1.host,U=12"),
        "1700000000.R1.host"
    );
    assert_eq!(
        moved_unique("1700000000_0.1234.host,U=7,FMD5=0cc175b9c0f1b6a831c399e269772661"),
        "1700000000_0.1234.host"
    );
    assert_eq!(
        moved_unique("1700000000.R1.host,S=1234,U=3"),
        "1700000000.R1.host,S=1234"
    );
    // Not a UID: kept.
    assert_eq!(
        moved_unique("1700000000.a.host,U=x"),
        "1700000000.a.host,U=x"
    );
    assert_eq!(moved_unique("1700000000.a.host,U="), "1700000000.a.host,U=");
    assert_eq!(moved_unique("1700.x.picacho"), "1700.x.picacho");
}

/// A Maildir tree mbsync keeps, chosen as the location, is taken as one
/// kept in sync: its files stay plain while the database is encrypted,
/// mail that may only be kept sealed isn't written there, a message moved
/// between its folders loses its UID, and what mbsync changes shows.
#[test]
fn a_tree_a_sync_tool_keeps_stays_plain_and_two_way() -> Result<()> {
    let (b, store) = encryptable()?;
    // Never for the data directory's own tree.
    assert!(!b.local_synced());
    assert!(b.set_local_synced(true).is_err());
    let mail = store.join("Mail");
    for folder in ["INBOX", "Archive"] {
        for sub in ["cur", "new", "tmp"] {
            crate::sys::fs::create_dir_all(mail.join(folder).join(sub))?;
        }
        crate::sys::fs::write(mail.join(folder).join(".uidvalidity"), "1\n7\n")?;
    }
    crate::sys::fs::write(
        mail.join("INBOX/cur")
            .join(format!("1700000000.R1.host,U=7{}S", maildir::INFO)),
        ONE,
    )?;
    let plain = store.join("Plain");
    crate::sys::fs::create_dir_all(plain.join("INBOX/cur"))?;
    crate::sys::fs::create_dir_all(plain.join("INBOX/new"))?;
    assert!(sync_tool_tree(&mail));
    assert!(!sync_tool_tree(&plain));
    let before = tree_stamp(&mail);
    assert_eq!(before, tree_stamp(&mail), "unchanged, the same");

    let root = b.set_local_root(Some(&mail))?;
    assert!(b.local_synced(), "seen as mbsync's");
    let inbox = path(&["INBOX"]);
    let archive = path(&["Archive"]);
    let listed = b.local_messages(&inbox)?;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].unique, "1700000000.R1.host,U=7");

    // Encrypted: still plain, for mbsync to upload.
    b.store.set_encrypted(true)?;
    assert!(!b.local_seal_pending());
    let (a, mails) = account_with(&b, &[TWO])?;
    b.copy_to_local(&a, &mails, &archive, false, &AtomicBool::new(false))?;
    let archived = file_bytes(&archive.dir(&root));
    assert_eq!(archived.len(), 1);
    assert!(!is_sealed(&archived[0]) && holds(&archived[0], b"The second text"));
    // Mail that may only be kept sealed isn't written at all.
    let err = b
        .local_deliver(
            &archive.dir(&root),
            b"Subject: Secret\r\n\r\nx\r\n",
            "",
            true,
        )
        .unwrap_err();
    assert!(format!("{err:#}").contains("syncs"), "{err:#}");

    // Moved by Picacho: no UID in its new folder, its row carried.
    let moved = b.transfer_local(&inbox, &[listed[0].unique.clone()], &archive, false)?;
    assert_eq!(moved.done, 1);
    let in_archive = b.local_messages(&archive)?;
    assert!(
        in_archive
            .iter()
            .any(|m| m.unique == "1700000000.R1.host" && m.read)
    );
    assert!(
        crate::sys::fs::read_dir(archive.dir(&root).join("cur"))?
            .flatten()
            .all(|e| !e.file_name().to_string_lossy().contains(",U="))
    );
    assert!(b.local_messages(&inbox)?.is_empty());
    assert_ne!(tree_stamp(&mail), before, "the tree's directories changed");

    // mbsync delivers and marks: listed as they are now.
    crate::sys::fs::write(mail.join("INBOX/new/1700000100.R9.host,U=8"), ONE)?;
    let listed = b.local_messages(&inbox)?;
    assert!(listed.len() == 1 && !listed[0].read);
    crate::sys::fs::rename(
        mail.join("INBOX/new/1700000100.R9.host,U=8"),
        mail.join("INBOX/cur")
            .join(format!("1700000100.R9.host,U=8{}FS", maildir::INFO)),
    )?;
    let listed = b.local_messages(&inbox)?;
    assert!(listed[0].read && listed[0].starred);
    assert_eq!(
        listed[0].unique, "1700000100.R9.host,U=8",
        "its UID kept in place"
    );

    // Turned off: files are sealed again with the database.
    b.set_local_synced(false)?;
    assert!(b.local_seal_pending());
    assert!(!b.local_upkeep(100, &|| false)?);
    assert!(file_bytes(&archive.dir(&root)).iter().all(|f| is_sealed(f)));
    // On again: brought back to plain files.
    b.set_local_synced(true)?;
    assert!(b.local_seal_pending());
    assert!(!b.local_upkeep(100, &|| false)?);
    assert!(
        file_bytes(&archive.dir(&root))
            .iter()
            .all(|f| !is_sealed(f))
    );

    // A tree no app syncs isn't taken as one; the default never is.
    b.set_local_root(Some(&plain))?;
    assert!(!b.local_synced());
    b.set_local_synced(true)?;
    assert!(b.local_synced());
    b.set_local_root(None)?;
    assert!(!b.local_synced());
    done(b, store)
}

/// A message file named `unique` in `dir`'s `cur` (made if missing).
fn put(dir: &Path, unique: &str, raw: &[u8]) {
    crate::sys::fs::create_dir_all(dir.join("cur")).unwrap();
    crate::sys::fs::create_dir_all(dir.join("new")).unwrap();
    crate::sys::fs::create_dir_all(dir.join("tmp")).unwrap();
    crate::sys::fs::write(
        dir.join("cur").join(format!("{unique}{}S", maildir::INFO)),
        raw,
    )
    .unwrap();
}

fn keys(b: &Backend) -> Vec<String> {
    b.local_folders()
        .unwrap()
        .iter()
        .map(|f| f.path.key())
        .collect()
}

/// A Maildir++ tree (mbsync's `SubFolders Maildir++`, Dovecot's): the
/// root is the inbox, folders are `.Name.Sub` beside it, names in
/// modified UTF-7. Listed, made, renamed, deleted through the Trash and
/// watched as such; the inbox never moves.
#[test]
fn a_maildir_plus_plus_tree_is_read_and_written_as_one() -> Result<()> {
    let (b, store) = backend()?;
    let mail = store.join("Mail");
    put(&mail, "1.R1.host,U=1", ONE);
    put(&mail.join(".Archive"), "2.R2.host,U=1", TWO);
    put(&mail.join(".Archive.2026"), "3.R3.host,U=1", ONE);
    put(&mail.join(".Caf&AOk-"), "4.R4.host,U=1", TWO);
    crate::sys::fs::write(mail.join(".mbsyncstate"), "")?;
    // Not folders: notmuch's database, a name that doesn't decode.
    crate::sys::fs::create_dir_all(mail.join(".notmuch/xapian"))?;
    put(&mail.join(".Broken &AOk"), "5.x", ONE);
    assert_eq!(tree::detect(&mail), Layout::MaildirPlus);

    let root = b.set_local_root(Some(&mail))?;
    assert_eq!(b.local_layout(), Layout::MaildirPlus);
    assert!(b.local_synced());
    assert_eq!(keys(&b), ["Archive", "Archive/2026", "Café", "INBOX"]);
    let inbox = path(&["INBOX"]);
    assert_eq!(b.local_messages(&inbox)?.len(), 1, "the root's own mail");
    assert_eq!(b.local_messages(&path(&["Archive", "2026"]))?.len(), 1);
    assert_eq!(b.local_messages(&path(&["Café"]))?.len(), 1);

    // Made as Maildir++ names them.
    b.create_local_folder(Some(&path(&["Archive"])), "Été")?;
    assert!(root.join(".Archive.&AMk-t&AOk-").join("cur").is_dir());
    assert!(b.create_local_folder(None, "v1.2").is_err(), "no dots");
    assert!(b.create_local_folder(Some(&inbox), "Sub").is_err());
    assert!(b.create_local_folder(None, "inbox").is_err());
    assert!(
        b.create_local_folder(None, "archive").is_err(),
        "case aside"
    );

    // Renamed with what's inside it, the index carried.
    let before = tree_stamp(&root);
    let renamed = b.rename_local_folder(&path(&["Archive"]), "Old")?;
    assert_eq!(renamed, path(&["Old"]));
    for dir in [".Old", ".Old.2026", ".Old.&AMk-t&AOk-"] {
        assert!(root.join(dir).is_dir(), "{dir}");
    }
    assert!(!root.join(".Archive").exists() && !root.join(".Archive.2026").exists());
    assert_eq!(b.local_messages(&path(&["Old", "2026"]))?.len(), 1);
    assert_ne!(tree_stamp(&root), before);
    // The inbox never moves nor goes to the Trash.
    assert!(b.rename_local_folder(&inbox, "Elsewhere").is_err());
    assert!(b.move_local_folder(&inbox, Some(&path(&["Old"]))).is_err());
    assert!(b.delete_local_folder(&inbox).is_err());
    assert!(root.join("cur").is_dir());

    // Deleted: into `.Trash`, then for good.
    let (deleted, moved) = b.delete_local_folder(&path(&["Old"]))?;
    assert_eq!(deleted, Deleted::ToTrash(2));
    assert_eq!(moved, Some(path(&["Trash", "Old"])));
    assert!(root.join(".Trash.Old.2026").is_dir());
    assert_eq!(b.empty_local_trash()?, 2);
    assert!(!root.join(".Trash.Old").exists() && !root.join(".Trash.Old.2026").exists());
    assert!(root.join(".Trash").is_dir());

    // Moved between folders: the UID goes.
    b.transfer_local(
        &inbox,
        &["1.R1.host,U=1".to_owned()],
        &path(&["Café"]),
        false,
    )?;
    assert!(
        b.local_messages(&path(&["Café"]))?
            .iter()
            .any(|m| m.unique == "1.R1.host")
    );
    done(b, store)
}

/// offlineimap's flat tree (`sep = .`): folders at the top named with
/// dots, a parent perhaps without a directory, made with its first mail.
/// The layout can be changed by hand.
#[test]
fn a_flat_tree_is_read_and_written_as_one() -> Result<()> {
    let (b, store) = backend()?;
    let mail = store.join("Mail");
    put(&mail.join("INBOX"), "1.R1.host,U=1,FMD5=abc", ONE);
    put(&mail.join("Work.Projects"), "2.R2.host,U=1,FMD5=def", TWO);
    assert_eq!(tree::detect(&mail), Layout::Flat);
    let root = b.set_local_root(Some(&mail))?;
    assert_eq!(b.local_layout(), Layout::Flat);
    assert_eq!(keys(&b), ["INBOX", "Work", "Work/Projects"]);
    let work = path(&["Work"]);
    assert!(b.local_messages(&work)?.is_empty(), "only a parent");
    assert!(!root.join("Work").exists());
    // Its first message makes its directory.
    let copied = b.transfer_local(
        &path(&["INBOX"]),
        &["1.R1.host,U=1,FMD5=abc".to_owned()],
        &work,
        true,
    )?;
    assert_eq!(copied.done, 1);
    assert!(root.join("Work").join("cur").is_dir());
    assert_eq!(b.local_messages(&work)?.len(), 1);
    b.create_local_folder(Some(&work), "Clients")?;
    assert!(root.join("Work.Clients").is_dir());
    b.move_local_folder(&path(&["Work", "Projects"]), None)?;
    assert!(root.join("Projects").is_dir() && !root.join("Work.Projects").exists());
    assert_eq!(keys(&b), ["INBOX", "Projects", "Work", "Work/Clients"]);

    // Read as nested instead: every directory is a folder of its own name.
    b.set_local_layout(Layout::Nested)?;
    assert_eq!(keys(&b), ["INBOX", "Projects", "Work", "Work.Clients"]);
    // Never for the data directory's own tree.
    b.set_local_root(None)?;
    assert_eq!(b.local_layout(), Layout::Nested);
    assert!(b.set_local_layout(Layout::Flat).is_err());
    done(b, store)
}
