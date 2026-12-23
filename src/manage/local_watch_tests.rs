use super::*;

fn temp_tree() -> PathBuf {
    let root = crate::sys::temp_dir().join(format!("local-watch-{}", uuid::Uuid::new_v4()));
    for folder in ["Inbox", "Archive/2026"] {
        for sub in ["cur", "new", "tmp"] {
            crate::sys::fs::create_dir_all(root.join(folder).join(sub)).unwrap();
        }
    }
    root
}

#[test]
fn only_changes_that_show_count() {
    let root = Path::new("/mail");
    assert!(relevant(root, Path::new("/mail/Inbox/new/1.host")));
    assert!(relevant(root, Path::new("/mail/Inbox/cur/1.host:2,S")));
    assert!(relevant(root, Path::new("/mail/Archive")));
    // A delivery still being written, and sync tools' state.
    assert!(!relevant(root, Path::new("/mail/Inbox/tmp/1.host")));
    assert!(!relevant(root, Path::new("/mail/Inbox/.mbsyncstate")));
    assert!(!relevant(root, Path::new("/mail/Inbox/.uidvalidity")));
    assert!(!relevant(root, Path::new("/mail/.picacho-local-folders")));
    assert!(!relevant(root, Path::new("/mail/.notmuch/xapian/x")));
    // A Maildir's own `tmp` directory itself appearing is a folder made.
    assert!(relevant(root, Path::new("/mail/New/tmp")));
    // Maildir++: the inbox is the root, folders hidden directories at the
    // top; their state files and `tmp` still don't count.
    assert!(relevant(root, Path::new("/mail/new/1.host")));
    assert!(!relevant(root, Path::new("/mail/tmp/1.host")));
    assert!(relevant(root, Path::new("/mail/.Archive")));
    assert!(relevant(
        root,
        Path::new("/mail/.Archive.2026/cur/1.host:2,S")
    ));
    assert!(!relevant(root, Path::new("/mail/.Archive/.mbsyncstate")));
    assert!(!relevant(root, Path::new("/mail/.Archive/tmp/1.host")));
    assert!(!relevant(root, Path::new("/mail/.mbsyncstate.journal")));
    assert!(!relevant(root, Path::new("/mail/.uidvalidity")));
}

#[test]
fn changes_are_taken_once_the_tree_settles() {
    let noted = Noted::new();
    let t0 = noted.since;
    assert!(!noted.take_settled(t0));
    noted.note(t0);
    assert!(!noted.take_settled(t0 + Duration::from_millis(100)), "busy");
    noted.note(t0 + Duration::from_millis(1000));
    assert!(
        !noted.take_settled(t0 + Duration::from_millis(2000)),
        "quiet only since the last change"
    );
    assert!(noted.take_settled(t0 + Duration::from_millis(2600)));
    assert!(
        !noted.take_settled(t0 + Duration::from_secs(5)),
        "taken once"
    );
    // A tree that never settles is read again after `MOST_WAIT`.
    let start = t0 + Duration::from_secs(20);
    let mut at = start;
    let mut taken = false;
    while at < start + MOST_WAIT + Duration::from_secs(1) {
        noted.note(at);
        if noted.take_settled(at) {
            taken = true;
            break;
        }
        at += Duration::from_millis(500);
    }
    assert!(taken);
    assert!(at >= start + MOST_WAIT);
}

#[test]
fn polling_sees_mail_arriving_marked_and_folders_made() {
    let root = temp_tree();
    let watch = TreeWatch::start(&root);
    watch.forget();
    assert!(!watch.poll(), "nothing changed since the first look");
    crate::sys::thread::sleep(Duration::from_millis(20));
    // Delivered by another app.
    crate::sys::fs::write(root.join("Inbox/new/1.host"), b"Subject: hi\r\n\r\n").unwrap();
    assert!(watch.poll());
    assert!(!watch.poll());
    crate::sys::thread::sleep(Duration::from_millis(20));
    // Seen and marked: moved into `cur` with its flags.
    crate::sys::fs::rename(
        root.join("Inbox/new/1.host"),
        root.join("Inbox/cur/1.host:2,S"),
    )
    .unwrap();
    assert!(watch.poll());
    crate::sys::thread::sleep(Duration::from_millis(20));
    // A folder made deep in the tree.
    crate::sys::fs::create_dir_all(root.join("Archive/2026/Receipts/cur")).unwrap();
    assert!(watch.poll());
    // Writing into `tmp` alone isn't a change.
    crate::sys::thread::sleep(Duration::from_millis(20));
    crate::sys::fs::write(root.join("Inbox/tmp/2.host"), b"x").unwrap();
    assert!(!watch.poll());
    // What polling saw was noted for the window to take.
    assert!(watch.noted.pending.load(Ordering::SeqCst));
    let _ = crate::sys::fs::remove_dir_all(root);
}

#[cfg(not(target_os = "ios"))]
#[test]
fn the_system_tells_of_changes_other_apps_make() {
    let root = temp_tree();
    let watch = TreeWatch::start(&root);
    if !watch.native() {
        // No inotify (or its limits reached) here: polling covers it.
        let _ = crate::sys::fs::remove_dir_all(root);
        return;
    }
    watch.forget();
    crate::sys::fs::write(root.join("Archive/2026/new/1.host"), b"Subject: hi\r\n\r\n").unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !watch.noted.pending.load(Ordering::SeqCst) && Instant::now() < deadline {
        crate::sys::thread::sleep(Duration::from_millis(20));
    }
    assert!(watch.noted.pending.load(Ordering::SeqCst));
    let _ = crate::sys::fs::remove_dir_all(root);
}

#[test]
fn a_slow_tree_is_polled_less_often() {
    let root = temp_tree();
    let watch = TreeWatch::start(&root);
    let base = if watch.native() {
        POLL_EVERY
    } else {
        POLL_ALONE
    };
    watch.took.store(0, Ordering::Relaxed);
    assert_eq!(watch.poll_every(), base);
    // A walk taking 10 seconds is run at most every 200.
    watch.took.store(10_000, Ordering::Relaxed);
    assert_eq!(watch.poll_every(), Duration::from_secs(200));
    let _ = crate::sys::fs::remove_dir_all(root);
}
