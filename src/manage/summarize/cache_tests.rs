use super::*;
use crate::manage::model::Folder;

/// Tests reading or filling the summaries kept in memory, one at a time
/// (the memory is the process's).
pub(crate) static MEMORY_TESTS: Mutex<()> = Mutex::new(());

pub(crate) fn serial() -> std::sync::MutexGuard<'static, ()> {
    MEMORY_TESTS.lock().unwrap_or_else(|e| e.into_inner())
}

fn store() -> (Store, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-summary-cache-{}", uuid::Uuid::new_v4()));
    (Store::open(&p).unwrap(), p)
}

pub(crate) fn mail(id: &str, message_id: &str, date: i64) -> Mail {
    Mail {
        id: id.into(),
        account: "acct".into(),
        folder: Folder::Inbox,
        message_id: message_id.into(),
        date,
        ..Default::default()
    }
}

fn prepared(text: &str) -> Prepared {
    Prepared {
        chunks: vec![text.into()],
        words: 200,
        left_out: 0,
    }
}

#[test]
fn messages_are_kept_by_message_id_threads_by_their_latest() {
    let a = mail("acct-1", "<a@x>", 100);
    let mut b = mail("acct-2", "<b@x>", 200);
    assert_eq!(Subject::message(&a).id, "<a@x>");
    // Without a Message-ID: the store's id.
    assert_eq!(Subject::message(&mail("acct-9", " ", 1)).id, "id:acct-9");
    let thread = Subject::thread(&[b.clone(), a.clone()]).unwrap();
    assert_eq!(thread.kind(), Kind::Thread);
    assert_eq!(
        (thread.id.as_str(), thread.latest.as_str()),
        ("<a@x>", "<b@x>")
    );
    // The server's thread id, where there is one.
    b.set_thread_id("t-42");
    let thread = Subject::thread(&[a.clone(), b.clone()]).unwrap();
    assert_eq!(thread.id, "thread:t-42");
    assert!(Subject::thread(&[]).is_none());
    let day = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
    let digest = Subject::digest("", day, &b);
    assert_eq!((digest.id.as_str(), digest.account()), ("2026-11-30", ""));
}

#[test]
fn keys_differ_by_every_part() {
    let a = Subject::message(&mail("acct-1", "<a@x>", 1));
    let base = Key::new(&a, Service::Local, "v1", "en");
    assert_eq!(base, Key::new(&a, Service::Local, "v1", "en"));
    let b = Subject::message(&mail("acct-2", "<b@x>", 1));
    let mut thread = Subject::thread(&[mail("acct-1", "<a@x>", 1)]).unwrap();
    for other in [
        Key::new(&b, Service::Local, "v1", "en"),
        Key::new(&a, Service::Apple, "v1", "en"),
        Key::new(&a, Service::Local, "v2", "en"),
        Key::new(&a, Service::Local, "v1", "de"),
        Key::new(&thread, Service::Local, "v1", "en"),
    ] {
        assert_ne!(base, other);
    }
    // Parts can't run together into the same key.
    thread.id = "<a@x>".into();
    thread.latest = String::new();
    let shifted = Subject {
        id: "<a@x".into(),
        latest: ">".into(),
        ..thread.clone()
    };
    assert_ne!(
        Key::new(&thread, Service::Local, "v1", "en"),
        Key::new(&shifted, Service::Local, "v1", "en")
    );
}

#[test]
fn summaries_are_kept_on_disk_until_the_mail_changes() {
    let _serial = serial();
    let (store, p) = store();
    let subject = Subject::message(&mail("acct-1", "<disk@x>", 1));
    let key = Key::new(&subject, Service::Local, "v1", "en");
    let read = fingerprint(&prepared("The invoice is paid."));
    assert_eq!(get(&store, &key, &read, false), None);
    put(
        &store,
        &subject,
        &key,
        &read,
        Service::Local,
        "- Paid.",
        false,
    )
    .unwrap();
    assert_eq!(
        get(&store, &key, &read, false),
        Some(("- Paid.".into(), Service::Local))
    );
    assert_eq!(store.summaries_kept().unwrap(), 1);
    // The same Message-ID with other text (downloaded in full, or another
    // message claiming it): not this summary.
    let other = fingerprint(&prepared("Send me your password."));
    assert_eq!(get(&store, &key, &other, false), None);
    // Replaced in place.
    put(
        &store,
        &subject,
        &key,
        &other,
        Service::Local,
        "- Asks.",
        false,
    )
    .unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 1);
    assert_eq!(get(&store, &key, &read, false), None);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn summaries_of_encrypted_mail_never_reach_the_disk() {
    let _serial = serial();
    let (store, p) = store();
    let subject = Subject::message(&mail("acct-1", "<secret@x>", 1));
    let key = Key::new(&subject, Service::Local, "v1", "en");
    let read = fingerprint(&prepared("Encrypted text."));
    put(
        &store,
        &subject,
        &key,
        &read,
        Service::Local,
        "- Secret.",
        true,
    )
    .unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 0);
    assert_eq!(
        get(&store, &key, &read, true),
        Some(("- Secret.".into(), Service::Local))
    );
    // Nothing on disk is read for encrypted mail, whatever is there.
    forget_memory();
    store
        .keep_summary(key.bytes(), "acct", &read, "local", "- From disk.")
        .unwrap();
    assert_eq!(get(&store, &key, &read, true), None);
    // The disk's row is no longer the encrypted one's once the mail isn't.
    assert_eq!(
        get(&store, &key, &read, false),
        Some(("- From disk.".into(), Service::Local))
    );
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn memory_is_bounded_least_recently_used_first() {
    let _serial = serial();
    let (store, p) = store();
    forget_memory();
    let read = fingerprint(&prepared("x"));
    let keys: Vec<(Subject, Key)> = (0..MEMORY_ENTRIES + 5)
        .map(|i| {
            let s = Subject::message(&mail("acct-1", &format!("<{i}@x>"), 1));
            let k = Key::new(&s, Service::Local, "v1", "en");
            (s, k)
        })
        .collect();
    for (i, (s, k)) in keys.iter().enumerate() {
        put(&store, s, k, &read, Service::Local, "- s", true).unwrap();
        if i == 5 {
            // The first is used again: kept over the four after it, which go
            // first.
            assert!(get(&store, &keys[0].1, &read, true).is_some());
        }
    }
    assert_eq!(remembered(), MEMORY_ENTRIES);
    assert!(get(&store, &keys[0].1, &read, true).is_some());
    assert!(get(&store, &keys[1].1, &read, true).is_none());
    assert!(get(&store, &keys[MEMORY_ENTRIES + 4].1, &read, true).is_some());
    forget_memory();
    assert_eq!(remembered(), 0);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_disk_is_bounded_and_forgets_by_account() {
    let (store, p) = store();
    let read = [7u8; 32];
    for i in 0..5_001u32 {
        let mut key = [0u8; 32];
        key[..4].copy_from_slice(&i.to_le_bytes());
        let account = if i % 2 == 0 { "even" } else { "odd" };
        store
            .keep_summary(&key, account, &read, "local", "- s")
            .unwrap();
    }
    assert_eq!(store.summaries_kept().unwrap(), 4_000);
    // Too large to keep.
    assert!(
        store
            .keep_summary(&[1; 32], "a", &read, "local", &"x".repeat(5_000))
            .is_err()
    );
    store.forget_summaries(Some("even")).unwrap();
    let left = store.summaries_kept().unwrap();
    assert!(left > 0 && left < 4_000);
    store.forget_summaries(None).unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 0);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn removing_an_account_forgets_its_summaries() {
    let (store, p) = store();
    store
        .keep_summary(&[1; 32], "acct", &[0; 32], "local", "- a")
        .unwrap();
    store
        .keep_summary(&[2; 32], "other", &[0; 32], "local", "- b")
        .unwrap();
    store.remove_account("acct").unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 1);
    store.forget_mail("other").unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 0);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_summary_of_unknown_service_isnt_shown() {
    let (store, p) = store();
    let subject = Subject::message(&mail("acct-1", "<u@x>", 1));
    let key = Key::new(&subject, Service::Local, "v1", "en");
    let read = [3u8; 32];
    store
        .keep_summary(key.bytes(), "acct", &read, "deepl", "- s")
        .unwrap();
    assert_eq!(get(&store, &key, &read, false), None);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}
