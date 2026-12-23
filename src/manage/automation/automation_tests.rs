//! Requests' options (dry runs, idempotency keys, non-interactive), and the
//! envelope the command line prints.
use super::*;
use crate::manage::model::Account;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-automation-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap()),
        dir,
    )
}

/// A host counting what it was asked to do.
struct Counting {
    store: Store,
    locks: AtomicUsize,
    syncs: AtomicUsize,
    opens: AtomicUsize,
}

impl Counting {
    fn new(store: Store) -> Self {
        Self {
            store,
            locks: AtomicUsize::new(0),
            syncs: AtomicUsize::new(0),
            opens: AtomicUsize::new(0),
        }
    }
    fn done(&self) -> (usize, usize, usize) {
        (
            self.locks.load(Ordering::SeqCst),
            self.syncs.load(Ordering::SeqCst),
            self.opens.load(Ordering::SeqCst),
        )
    }
}

impl Host for Counting {
    fn store(&self) -> &Store {
        &self.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        self.locks.fetch_add(1, Ordering::SeqCst);
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, _ids: Option<Vec<String>>) -> Reply {
        self.syncs.fetch_add(1, Ordering::SeqCst);
        Reply::Synced { accounts: vec![] }
    }
    fn open(&self, _request: String) -> bool {
        self.opens.fetch_add(1, Ordering::SeqCst);
        true
    }
}

fn with_options(request: Request, dry_run: bool, key: Option<&str>) -> Asked {
    Asked {
        dry_run,
        idempotency_key: key.map(str::to_owned),
        ..Asked::new(request)
    }
}

fn unique_key(name: &str) -> String {
    format!("{name}-{}", uuid::Uuid::new_v4())
}

#[test]
fn options_are_left_out_unless_set_and_read_back() {
    // A plain request is written as before, so an older Picacho takes it.
    let plain = write(&Asked::new(Request::Lock {}));
    assert_eq!(plain, r#"{"v":1,"request":{"command":"lock"}}"#);
    let asked = Asked {
        non_interactive: true,
        ..with_options(Request::Sync { account: None }, true, Some("job-42"))
    };
    let back = parse(&write(&asked)).unwrap();
    assert_eq!(back, asked);
    // Keys keep to their characters and length.
    for bad in [
        "",
        "has space",
        "nul\u{0}",
        "é",
        &"k".repeat(MAX_IDEMPOTENCY_KEY + 1),
    ] {
        let json =
            serde_json::json!({"v": 1, "request": {"command": "lock"}, "idempotency_key": bad});
        assert!(
            matches!(
                parse(&json.to_string()),
                Err(Reply::Failed {
                    error: Failure::BadRequest,
                    ..
                })
            ),
            "{bad:?}"
        );
    }
    assert!(idempotency_key_ok("3f2c9a1e-5b7d-4c11-9e0f-1a2b3c4d5e6f"));
    assert!(idempotency_key_ok("nightly:2026-12-04.1_a"));
    // Unknown options are still refused.
    assert!(parse(r#"{"v":1,"request":{"command":"lock"},"force":true}"#).is_err());
}

#[test]
fn dry_runs_check_but_do_nothing() {
    let (store, dir) = temp_store();
    let mut a = Account::new(crate::manage::model::Provider::Imap);
    a.email = "ana@work.example".into();
    a.name = "Work".into();
    store.save_account(&a).unwrap();
    let host = Counting::new(store);
    let compose = Request::Compose(Compose {
        from: Some("work".into()),
        to: vec!["bo@example.com".into()],
        ..Compose::default()
    });
    for request in [
        Request::Sync { account: None },
        Request::Sync {
            account: Some("ana@work.example".into()),
        },
        compose.clone(),
        Request::Unread { account: None },
    ] {
        let reply = answer(&host, with_options(request.clone(), true, None));
        assert_eq!(reply, Reply::dry_run(request));
    }
    assert_eq!(host.done(), (0, 0, 0), "nothing was done");
    // What doing it would refuse, a dry run refuses too.
    assert!(matches!(
        answer(
            &host,
            with_options(
                Request::Sync {
                    account: Some("nobody".into())
                },
                true,
                None
            )
        ),
        Reply::Failed {
            error: Failure::NoSuchAccount,
            ..
        }
    ));
    assert!(matches!(
        answer(&host, with_options(Request::Lock {}, true, None)),
        Reply::Failed {
            error: Failure::LockOff,
            ..
        }
    ));
    assert!(matches!(
        answer(
            &host,
            with_options(
                Request::Search(SearchRequest {
                    query: "   ".into(),
                    limit: 1,
                    account: None,
                    all_folders: false,
                    ..Default::default()
                }),
                true,
                None
            )
        ),
        Reply::Failed {
            error: Failure::BadRequest,
            ..
        }
    ));
    assert_eq!(host.done(), (0, 0, 0));
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn changes_with_a_key_are_done_once() {
    let (store, dir) = temp_store();
    let host = Counting::new(store);
    let key = unique_key("compose");
    let compose = Request::Compose(Compose {
        to: vec!["bo@example.com".into()],
        ..Compose::default()
    });
    let first = answer(&host, with_options(compose.clone(), false, Some(&key)));
    assert!(matches!(first, Reply::Composing { .. }), "{first:?}");
    let again = answer(&host, with_options(compose.clone(), false, Some(&key)));
    assert_eq!(again, first);
    assert_eq!(host.done(), (0, 0, 1), "one window's message");
    // The same key with another request is refused, not done.
    let other = Request::Compose(Compose {
        to: vec!["cy@example.com".into()],
        ..Compose::default()
    });
    assert!(matches!(
        answer(&host, with_options(other, false, Some(&key))),
        Reply::Failed {
            error: Failure::KeyReused,
            ..
        }
    ));
    // Without a key, or with another, it's done again.
    answer(&host, with_options(compose.clone(), false, None));
    answer(&host, with_options(compose, false, Some(&unique_key("c"))));
    assert_eq!(host.done().2, 3);
    // Reading isn't remembered: the key is accepted and the answer is
    // what's true now.
    let read_key = unique_key("unread");
    let unread = Request::Unread { account: None };
    assert!(matches!(
        answer(&host, with_options(unread.clone(), false, Some(&read_key))),
        Reply::Unread(_)
    ));
    assert!(matches!(
        answer(
            &host,
            with_options(Request::Sync { account: None }, false, Some(&read_key))
        ),
        Reply::Synced { .. }
    ));
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn non_interactive_messages_dont_wait_for_unlocking() {
    let (store, dir) = temp_store();
    crate::manage::applock::LockSettings {
        passcode: Some(crate::manage::applock::PasscodeHash::new("2468").unwrap()),
        ..Default::default()
    }
    .save(&store)
    .unwrap();
    let host = Counting::new(store);
    let compose = Request::Compose(Compose::default());
    // The window's lock is process-wide (other tests may unlock it): only
    // a locked Picacho is checked.
    let locked = crate::manage::applock::locked_now(&host.store);
    let asked = Asked {
        non_interactive: true,
        ..Asked::new(compose.clone())
    };
    let reply = answer(&host, asked.clone());
    let planned = answer(
        &host,
        Asked {
            dry_run: true,
            ..asked
        },
    );
    if locked && crate::manage::applock::locked_now(&host.store) {
        for reply in [reply, planned] {
            assert!(matches!(
                reply,
                Reply::Failed {
                    error: Failure::Locked,
                    ..
                }
            ));
        }
        assert_eq!(host.done().2, 0);
        // Interactive, it waits for the unlock as before.
        assert!(matches!(
            answer(&host, Asked::new(compose)),
            Reply::Composing {
                waits_for_unlock: true
            }
        ));
    }
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn replays_are_bounded_and_forget_what_failed() {
    let replays = Replays::new();
    let now = Instant::now();
    let digest = [1; 32];
    let Begun::Fresh(pending) = replays.begin("a", digest, now) else {
        panic!("fresh");
    };
    // Asked again while the first is answered.
    assert!(matches!(replays.begin("a", digest, now), Begun::InProgress));
    assert!(matches!(replays.begin("a", [2; 32], now), Begun::Reused));
    pending.finish(&Reply::Locked { was_locked: true });
    assert!(matches!(
        replays.begin("a", digest, now),
        Begun::Replay(Reply::Locked { was_locked: true })
    ));
    // Expired: done again.
    assert!(matches!(
        replays.begin("a", digest, now + REPLAY_FOR),
        Begun::Fresh(_)
    ));
    // A failure isn't kept, and neither is a request that never finished.
    let Begun::Fresh(pending) = replays.begin("b", digest, now) else {
        panic!("fresh");
    };
    pending.finish(&Reply::failed(Failure::Unavailable, ""));
    let Begun::Fresh(pending) = replays.begin("b", digest, now) else {
        panic!("tried again");
    };
    drop(pending);
    assert!(matches!(replays.begin("b", digest, now), Begun::Fresh(_)));
    // At most MAX_REPLAYS, the oldest answered going first.
    let replays = Replays::new();
    for i in 0..MAX_REPLAYS + 10 {
        let at = now + Duration::from_secs(i as u64);
        if let Begun::Fresh(p) = replays.begin(&format!("k{i}"), digest, at) {
            p.finish(&Reply::Locked { was_locked: false });
        }
    }
    assert_eq!(replays.len(), MAX_REPLAYS);
    assert!(matches!(
        replays.begin("k0", digest, now + Duration::from_secs(1000)),
        Begun::Fresh(_)
    ));
}

#[test]
fn envelopes_carry_the_reply_without_its_tag() {
    let reply = Reply::Locked { was_locked: true };
    assert_eq!(reply.data(), Some(serde_json::json!({"was_locked": true})));
    assert_eq!(Reply::failed(Failure::Locked, "").data(), None);
    let planned = Reply::dry_run(Request::Lock {});
    assert_eq!(
        planned.data(),
        Some(serde_json::json!({"request": {"command": "lock"}}))
    );
    assert_eq!(Failure::NoSuchAccount.code(), "no_such_account");
    assert_eq!(Failure::KeyReused.code(), "key_reused");
    let envelope = Envelope {
        schema_version: SCHEMA_VERSION,
        ok: true,
        command: "lock".into(),
        dry_run: false,
        record: None,
        data: reply.data(),
        error: None,
    };
    assert_eq!(
        serde_json::to_value(&envelope).unwrap(),
        serde_json::json!({"schema_version": 1, "ok": true, "command": "lock", "data": {"was_locked": true}})
    );
    let failed = Envelope {
        ok: false,
        data: None,
        error: Some(EnvelopeError {
            code: "locked".into(),
            message: "Locked.".into(),
            detail: String::new(),
            exit_status: 4,
        }),
        ..envelope
    };
    let json = serde_json::to_value(&failed).unwrap();
    assert_eq!(
        json["error"],
        serde_json::json!({"code": "locked", "message": "Locked.", "exit_status": 4})
    );
    assert_eq!(serde_json::from_value::<Envelope>(json).unwrap(), failed);
}

/// A request cancelled before it's done isn't done, and isn't what its
/// idempotency key answers later: asked again, it's done.
#[test]
fn cancelled_requests_are_not_done() {
    let (store, dir) = temp_store();
    let host = Counting::new(store);
    let cancel = Cancel::new();
    cancel.cancel();
    let watch = Watch::new(unreported(), cancel);
    let key = unique_key("cancelled");
    let asked = with_options(Request::Lock {}, false, Some(&key));
    assert_eq!(
        answer_reporting(&host, asked.clone(), &watch),
        Reply::failed(Failure::Cancelled, "")
    );
    assert_eq!(host.done(), (0, 0, 0));
    assert_eq!(
        answer_reporting(&host, asked, &Watch::unwatched()),
        Reply::Locked { was_locked: false }
    );
    assert_eq!(host.done(), (1, 0, 0));
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

/// Another process answering the same data directory (the window after the
/// command line answered itself, or Picacho started again) finds what the
/// first answered in the store: a fresh `Replays` stands for it.
#[test]
fn answered_keys_outlive_the_process() {
    let (store, dir) = temp_store();
    let digest = [7; 32];
    let unix = chrono::Utc::now().timestamp();
    let first = Replays::new();
    let Begun::Fresh(pending) =
        first.begin_in(Some(&store), "job-1", digest, (Instant::now(), unix))
    else {
        panic!("fresh");
    };
    pending.finish(&Reply::Composing {
        waits_for_unlock: false,
    });
    // A failure isn't kept there either.
    let Begun::Fresh(pending) =
        first.begin_in(Some(&store), "job-2", digest, (Instant::now(), unix))
    else {
        panic!("fresh");
    };
    pending.finish(&Reply::failed(Failure::Unavailable, ""));
    drop(store);
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let store = Store::open_with_keys(&dir, keys).unwrap();
    let next = Replays::new();
    let at = |secs: i64| (Instant::now(), unix + secs);
    assert!(matches!(
        next.begin_in(Some(&store), "job-1", digest, at(60)),
        Begun::Replay(Reply::Composing {
            waits_for_unlock: false
        })
    ));
    assert!(matches!(
        next.begin_in(Some(&store), "job-1", [8; 32], at(60)),
        Begun::Reused
    ));
    assert!(matches!(
        next.begin_in(Some(&store), "job-2", digest, at(60)),
        Begun::Fresh(_)
    ));
    // Expired: done again.
    let later = Replays::new();
    assert!(matches!(
        later.begin_in(
            Some(&store),
            "job-1",
            digest,
            at(REPLAY_FOR.as_secs() as i64)
        ),
        Begun::Fresh(_)
    ));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn a_retry_through_another_host_is_answered_as_the_first_time() {
    let (store, dir) = temp_store();
    let host = Counting::new(store);
    let key = unique_key("handover");
    let compose = Request::Compose(Compose {
        to: vec!["bo@example.com".into()],
        ..Compose::default()
    });
    let first = answer(&host, with_options(compose.clone(), false, Some(&key)));
    // The process's memory forgets it (as a new process would have none).
    drop(host);
    let mut forgotten = Replays::global().lock();
    forgotten.remove(&key);
    drop(forgotten);
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let host = Counting::new(crate::manage::automation::letting_programs(
        Store::open_with_keys(&dir, keys).unwrap(),
    ));
    let again = answer(&host, with_options(compose, false, Some(&key)));
    assert_eq!(again, first);
    assert_eq!(host.done(), (0, 0, 0), "not opened again");
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn the_store_keeps_answers_within_bounds() {
    let (store, dir) = temp_store();
    let now = 1_000_000;
    for i in 0..REPLAYS_KEPT + 5 {
        store
            .save_replay(
                &format!("k{i}"),
                &[1; 32],
                now + i as i64,
                now + 10_000,
                "{}",
            )
            .unwrap();
    }
    assert!(
        store.replay_entry("k0", now).unwrap().is_none(),
        "oldest gone"
    );
    let newest = format!("k{}", REPLAYS_KEPT + 4);
    assert!(store.replay_entry(&newest, now).unwrap().is_some());
    // Expired rows aren't given, and go when the next is kept.
    assert!(store.replay_entry(&newest, now + 10_000).unwrap().is_none());
    store
        .save_replay("late", &[1; 32], now + 20_000, now + 30_000, "{}")
        .unwrap();
    assert!(store.replay_entry(&newest, now).unwrap().is_none());
    // Large answers push the oldest out, the newest always kept.
    let big = "x".repeat(REPLAYS_KEPT_BYTES / 2 + 1);
    store
        .save_replay("b1", &[1; 32], now + 20_001, now + 30_000, &big)
        .unwrap();
    store
        .save_replay("b2", &[1; 32], now + 20_002, now + 30_000, &big)
        .unwrap();
    assert!(store.replay_entry("b1", now + 20_003).unwrap().is_none());
    assert!(store.replay_entry("b2", now + 20_003).unwrap().is_some());
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
