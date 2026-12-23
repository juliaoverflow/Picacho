use super::*;

fn store() -> (Store, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-summary-queue-{}", uuid::Uuid::new_v4()));
    (Store::open(&p).unwrap(), p)
}

fn ids(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("acct:INBOX:1:{i}")).collect()
}

#[test]
fn the_queue_keeps_the_newest_threads() {
    let (store, p) = store();
    for n in 0..(QUEUED + 6) {
        store
            .queue_summary(&format!("acct\nm:<{n}@x>"), "acct", &ids(2), n as i64)
            .unwrap();
    }
    let queue = store.queued_summaries().unwrap();
    assert_eq!(queue.len(), QUEUED);
    assert_eq!(queue[0].key, format!("acct\nm:<{}@x>", QUEUED + 5));
    assert_eq!(queue.last().unwrap().key, "acct\nm:<6@x>");
    store.forget_summaries(Some("acct")).unwrap();
    assert!(store.queued_summaries().unwrap().is_empty());
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn oversized_threads_never_wait() {
    let (store, p) = store();
    assert!(store.queue_summary("", "acct", &ids(1), 1).is_err());
    assert!(store.queue_summary("k", "acct", &[], 1).is_err());
    assert!(
        store
            .queue_summary("k", "acct", &ids(QUEUED_IDS + 1), 1)
            .is_err()
    );
    assert!(
        store
            .queue_summary("k", "acct", &["x".repeat(ID_BYTES + 1)], 1)
            .is_err()
    );
    assert!(
        store
            .queue_summary("k", "acct", &[String::new()], 1)
            .is_err()
    );
    assert!(
        store
            .queue_summary(&"k".repeat(ID_BYTES + 1), "acct", &ids(1), 1)
            .is_err()
    );
    store
        .queue_summary("k", "acct", &ids(QUEUED_IDS), 1)
        .unwrap();
    assert_eq!(store.queued_summaries().unwrap()[0].ids.len(), QUEUED_IDS);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn damaged_rows_are_dropped_as_read() {
    let (store, p) = store();
    store.queue_summary("good", "acct", &ids(1), 2).unwrap();
    for (key, list) in [
        ("not-json", "acct:1"),
        ("not-a-list", "{\"a\":1}"),
        ("empty", "[]"),
        ("empty-id", "[\"\"]"),
    ] {
        store
            .write()
            .execute(
                "INSERT INTO summary_queue (key, account, ids, tries, noted) VALUES (?1, 'acct', ?2, -5, 1)",
                params![key, list],
            )
            .unwrap();
    }
    let queue = store.queued_summaries().unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue[0].key, "good");
    let rows: i64 = store
        .read()
        .query_row("SELECT COUNT(*) FROM summary_queue", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 1);
    assert!(queued_row("k".into(), "a".into(), "[\"x\"]", -5, 1).is_some_and(|q| q.tries == 0));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn settling_or_failing_an_old_note_leaves_a_newer_one() {
    let (store, p) = store();
    store.queue_summary("k", "acct", &ids(1), 1).unwrap();
    store.queue_summary("k", "acct", &ids(2), 2).unwrap();
    store.unqueue_summary("k", 1).unwrap();
    assert!(store.summary_failed("k", 1, 0).unwrap());
    let queue = store.queued_summaries().unwrap();
    assert_eq!((queue.len(), queue[0].tries, queue[0].ids.len()), (1, 0, 2));
    // Past the limit of failures it goes.
    assert!(store.summary_failed("k", 2, 1).unwrap());
    assert!(!store.summary_failed("k", 2, 1).unwrap());
    assert!(store.queued_summaries().unwrap().is_empty());
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_chunks_summaries_are_forgotten_by_key() {
    let (store, p) = store();
    let fingerprint = [7u8; 32];
    for k in 0..3u8 {
        store
            .keep_summary(&[k; 32], "acct", &fingerprint, "local", "- Part.")
            .unwrap();
    }
    store.forget_summary_keys(&[[0; 32], [2; 32]]).unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 1);
    assert!(
        store
            .cached_summary(&[1; 32], &fingerprint)
            .unwrap()
            .is_some()
    );
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}
