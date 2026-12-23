//! The log of what programs asked, Pause Agent Access, and the entries
//! noted without the database.
use super::*;
use crate::manage::model::{Account, Provider};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-audit-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap()),
        dir,
    )
}

fn account(email: &str, name: &str) -> Account {
    let mut a = Account::new(Provider::Imap);
    a.email = email.into();
    a.name = name.into();
    a
}

/// A host doing nothing but count what it's asked to do.
struct Quiet {
    store: Store,
    done: AtomicUsize,
}

impl Host for Quiet {
    fn store(&self) -> &Store {
        &self.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        self.done.fetch_add(1, Ordering::SeqCst);
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, ids: Option<Vec<String>>) -> Reply {
        self.done.fetch_add(1, Ordering::SeqCst);
        let accounts = self.store.accounts().unwrap();
        Reply::Synced {
            accounts: accounts
                .iter()
                .filter(|a| ids.as_ref().is_none_or(|ids| ids.contains(&a.id)))
                .map(|a| {
                    AccountSync::new(
                        a,
                        SyncOutcome::Failed {
                            error: "offline".into(),
                        },
                    )
                })
                .collect(),
        }
    }
    fn open(&self, _request: String) -> bool {
        self.done.fetch_add(1, Ordering::SeqCst);
        true
    }
}

fn host() -> (Quiet, PathBuf) {
    let (store, dir) = temp_store();
    (
        Quiet {
            store,
            done: AtomicUsize::new(0),
        },
        dir,
    )
}

fn set(store: &Store, change: impl FnOnce(&mut AutomationSettings)) {
    let mut settings = AutomationSettings::load(store);
    change(&mut settings);
    settings.save(store).unwrap();
}

fn search(query: &str, account: Option<&str>) -> Request {
    Request::Search(SearchRequest {
        query: query.into(),
        limit: 5,
        account: account.map(str::to_owned),
        all_folders: false,
        ..Default::default()
    })
}

#[test]
fn every_answer_is_recorded_without_what_was_asked() {
    let (host, dir) = host();
    let work = account("work@example.com", "Work");
    host.store.save_account(&work).unwrap();
    set(&host.store, |s| s.scope = Some(Scope::ReadBody));

    // Named by its name: recorded by its address. The words searched for
    // are never kept.
    let reply = answer(
        &host,
        Asked::new(search("secret merger plans", Some("Work"))),
    );
    assert!(matches!(reply, Reply::Found { .. }), "{reply:?}");
    // Beyond the tier: refused, and recorded so.
    let compose = Request::Compose(Compose {
        subject: "Private subject".into(),
        body: "Private body".into(),
        to: vec!["someone@example.com".into()],
        ..Compose::default()
    });
    let refused = answer(&host, Asked::new(compose));
    assert!(matches!(
        refused,
        Reply::Failed {
            error: Failure::Scope,
            ..
        }
    ));
    // A dry run, an account that isn't there, and an MCP client.
    let dry = Asked {
        dry_run: true,
        ..Asked::new(Request::Unread { account: None })
    };
    answer(&host, dry);
    answer(
        &host,
        Asked {
            client: Client::Mcp,
            ..Asked::new(Request::Unread {
                account: Some("nobody@example.com".into()),
            })
        },
    );
    // A check some accounts failed is partly done.
    answer(&host, Asked::new(Request::Sync { account: None }));

    let log = audit_log(&host.store, 100).unwrap();
    let seen: Vec<(&str, Client, &str, &str)> = log
        .iter()
        .map(|e| {
            (
                e.command.as_str(),
                e.client,
                e.account.as_str(),
                e.status.as_str(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        vec![
            ("sync", Client::Cli, "", "partial"),
            (
                "unread",
                Client::Mcp,
                "nobody@example.com",
                "no_such_account"
            ),
            ("unread", Client::Cli, "", "dry_run"),
            ("compose", Client::Cli, "", "scope"),
            ("search", Client::Cli, "work@example.com", "ok"),
        ]
    );
    assert!(log.iter().all(|e| e.at > 0 && e.profile.is_empty()));
    assert!(log[4].succeeded() && log[0].succeeded() && !log[3].succeeded());
    // Nothing of what was asked is anywhere in what's kept.
    let kept = format!("{log:?}");
    for private in ["secret", "merger", "Private", "someone@"] {
        assert!(!kept.contains(private), "{private} in {kept}");
    }
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn pause_refuses_everything_about_mail_and_keeps_the_choices() {
    let (host, dir) = host();
    host.store
        .save_account(&account("work@example.com", "Work"))
        .unwrap();
    set(&host.store, |s| {
        s.scope = Some(Scope::PimWrite);
        s.paused = true;
    });
    for request in [
        Request::Unread { account: None },
        search("from:ana", None),
        Request::Sync { account: None },
        Request::Compose(Compose::default()),
    ] {
        let reply = answer(&host, Asked::new(request.clone()));
        assert_eq!(
            reply,
            Reply::failed(Failure::Paused, ""),
            "{request:?} while paused"
        );
    }
    assert_eq!(host.done.load(Ordering::SeqCst), 0);
    // Locking only hides mail, and saying what Picacho is tells nothing
    // of it: both still answer.
    assert_eq!(
        answer(&host, Asked::new(Request::Lock {})),
        Reply::Locked { was_locked: false }
    );
    assert_eq!(host.done.load(Ordering::SeqCst), 1);
    assert!(matches!(
        answer(&host, Asked::new(Request::Hello {})),
        Reply::Hello(_)
    ));
    // The tier chosen is kept for when it's turned off.
    let settings = AutomationSettings::load(&host.store);
    assert_eq!(settings.scope, Some(Scope::PimWrite));
    set(&host.store, |s| s.paused = false);
    assert!(matches!(
        answer(&host, Asked::new(Request::Unread { account: None })),
        Reply::Unread(_)
    ));
    let statuses: Vec<String> = audit_log(&host.store, 100)
        .unwrap()
        .into_iter()
        .map(|e| e.status)
        .collect();
    assert_eq!(
        statuses,
        ["ok", "ok", "ok", "paused", "paused", "paused", "paused"]
    );
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn pause_is_saved_only_when_on_and_reaches_the_widgets_snapshot() {
    let (store, dir) = temp_store();
    let mut settings = AutomationSettings {
        scope: Some(Scope::ReadMetadata),
        ..AutomationSettings::default()
    };
    settings.save(&store).unwrap();
    assert!(!store.preference("automation").unwrap().contains("paused"));
    let accounts = vec![account("a@example.com", "A")];
    let open = SnapshotGate::of(&store, &accounts);
    assert!(!open.paused);
    assert!(
        Gate::from_snapshot(&open, Client::Cli)
            .admit(Scope::ReadMetadata)
            .is_ok()
    );
    settings.paused = true;
    settings.save(&store).unwrap();
    assert!(AutomationSettings::load(&store).paused);
    let snapshot = SnapshotGate::of(&store, &accounts);
    assert!(snapshot.paused);
    // As the command line reads it back from the snapshot's JSON.
    let json = serde_json::to_string(&snapshot).unwrap();
    let read: SnapshotGate = serde_json::from_str(&json).unwrap();
    let gate = Gate::from_snapshot(&read, Client::Cli);
    assert_eq!(
        gate.admit(Scope::ReadMetadata),
        Err(Reply::failed(Failure::Paused, ""))
    );
    assert!(gate.admit(Scope::Off).is_ok());
    // A snapshot from before the switch isn't paused.
    let older: SnapshotGate =
        serde_json::from_str(r#"{"scope":"read_metadata","accounts":[]}"#).unwrap();
    assert!(!older.paused);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn the_log_keeps_only_the_newest() {
    let (store, dir) = temp_store();
    let entry = |at: i64| AuditEntry {
        at,
        profile: String::new(),
        profile_id: String::new(),
        client: Client::Cli,
        command: "unread".into(),
        account: String::new(),
        status: "ok".into(),
    };
    let batch: Vec<AuditEntry> = (0..(AUDIT_KEPT as i64 + 150)).map(entry).collect();
    store.record_audit(&batch[..700]).unwrap();
    store.record_audit(&batch[700..]).unwrap();
    record(&store, entry(10_000));
    let log = audit_log(&store, usize::MAX).unwrap();
    assert_eq!(log.len(), AUDIT_KEPT);
    assert_eq!(log[0].at, 10_000);
    assert_eq!(log.last().unwrap().at, 151);
    assert_eq!(audit_log(&store, 3).unwrap().len(), 3);
    clear_audit_log(&store).unwrap();
    assert!(audit_log(&store, 10).unwrap().is_empty());
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn entries_are_bounded_and_unknown_ones_dropped() {
    let entry = AuditEntry {
        at: -5,
        profile: format!("Work\u{1b}[2J{}", "p".repeat(500)),
        profile_id: "work-x7k2".into(),
        client: Client::Mcp,
        command: "search".into(),
        account: format!("a\nb{}", "é".repeat(2000)),
        status: "scope".into(),
    };
    let bounded = entry.clone().bounded().unwrap();
    assert_eq!(bounded.at, 0);
    assert!(!bounded.profile.chars().any(char::is_control));
    assert_eq!(
        bounded.profile.chars().count(),
        crate::manage::profiles::MAX_NAME
    );
    assert!(bounded.account.starts_with("a b"));
    assert_eq!(bounded.account.chars().count(), MAX_ACCOUNT);
    assert_eq!(bounded.profile_id, "work-x7k2");
    // An id no profile could have is dropped, the entry kept.
    for odd in ["../etc", "a b", &"x".repeat(200)] {
        let e = AuditEntry {
            profile_id: odd.into(),
            ..entry.clone()
        };
        assert_eq!(e.bounded().unwrap().profile_id, "", "{odd}");
    }
    // A request that couldn't be read is kept as such.
    let unknown = AuditEntry {
        command: UNKNOWN_COMMAND.into(),
        status: "bad_request".into(),
        ..entry.clone()
    };
    assert!(unknown.bounded().is_some());
    for (command, status) in [("format_disk", "ok"), ("search", "pwned"), ("", "")] {
        let odd = AuditEntry {
            command: command.into(),
            status: status.into(),
            ..entry.clone()
        };
        assert_eq!(odd.bounded(), None, "{command} {status}");
    }
    // Every failure's code is a status the log takes.
    for failure in Failure::ALL {
        let e = AuditEntry {
            status: failure.code(),
            ..entry.clone()
        };
        assert!(e.bounded().is_some(), "{failure:?}");
    }
    // What an asked account is kept as.
    let long = Request::Unread {
        account: Some(format!("  {}  ", "x".repeat(MAX_ACCOUNT * 4))),
    };
    assert_eq!(named_account(&long).unwrap().chars().count(), MAX_ACCOUNT);
    assert_eq!(
        named_account(&Request::Unread {
            account: Some("   ".into())
        }),
        None
    );
    assert_eq!(named_account(&Request::Lock {}), None);
}

#[test]
fn entries_noted_without_the_database_are_taken_in_once() {
    let (store, dir) = temp_store();
    let reply = Reply::Unread(UnreadReport::default());
    let noted = entry(&dir, Client::Cli, "unread", "a@example.com".into(), &reply);
    record_pending(&dir, noted.clone()).unwrap();
    // What Picacho couldn't have written is left out.
    {
        use std::io::Write as _;
        let mut f = crate::sys::fs::OpenOptions::new()
            .append(true)
            .open(dir.join(PENDING_FILE))
            .unwrap();
        writeln!(f, "not json").unwrap();
        writeln!(f, r#"{{"at":1,"command":"format_disk","status":"ok"}}"#).unwrap();
        writeln!(f, "{}", "x".repeat(MAX_PENDING_LINE * 2)).unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = crate::sys::fs::metadata(dir.join(PENDING_FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "only this user reads it");
    }
    let log = audit_log(&store, 10).unwrap();
    assert_eq!(log, vec![noted.clone()]);
    // Emptied in place (never removed, so a line being noted isn't lost
    // with it).
    assert_eq!(
        crate::sys::fs::metadata(dir.join(PENDING_FILE))
            .unwrap()
            .len(),
        0
    );
    // Taken in once only.
    assert_eq!(audit_log(&store, 10).unwrap().len(), 1);
    // Recording takes in what was noted meanwhile too.
    record_pending(&dir, noted.clone()).unwrap();
    record_answer(&store, Client::Cli, "hello", None, &reply);
    assert_eq!(audit_log(&store, 10).unwrap().len(), 3);
    // Bounded: past MAX_PENDING_BYTES nothing more is noted.
    for _ in 0..(MAX_PENDING_BYTES as usize / 60 + 100) {
        record_pending(&dir, noted.clone()).unwrap();
    }
    assert!(
        crate::sys::fs::metadata(dir.join(PENDING_FILE))
            .unwrap()
            .len()
            <= MAX_PENDING_BYTES
    );
    clear_audit_log(&store).unwrap();
    assert_eq!(
        crate::sys::fs::metadata(dir.join(PENDING_FILE))
            .unwrap()
            .len(),
        0
    );
    assert!(audit_log(&store, 10).unwrap().is_empty());
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn a_link_in_the_noted_file_s_place_isnt_followed() {
    let (store, dir) = temp_store();
    let elsewhere = dir.join("elsewhere");
    crate::sys::fs::write(&elsewhere, "kept\n").unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join(PENDING_FILE)).unwrap();
    let reply = Reply::Unread(UnreadReport::default());
    let noted = entry(&dir, Client::Cli, "unread", String::new(), &reply);
    assert!(record_pending(&dir, noted).is_err());
    assert_eq!(
        crate::sys::fs::read_to_string(&elsewhere).unwrap(),
        "kept\n"
    );
    // Read past: a link isn't the file, and its target is left alone.
    assert!(audit_log(&store, 10).unwrap().is_empty());
    assert_eq!(
        crate::sys::fs::read_to_string(&elsewhere).unwrap(),
        "kept\n"
    );
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn changes_not_allowed_are_recorded_and_never_done() {
    let (host, dir) = host();
    for why in [Unconfirmed::Declined, Unconfirmed::Required] {
        let reply = answer(
            &host,
            Asked {
                client: Client::Mcp,
                unconfirmed: Some(why),
                ..Asked::new(Request::Lock {})
            },
        );
        let expected = match why {
            Unconfirmed::Declined => Failure::Declined,
            Unconfirmed::Required => Failure::ConfirmationRequired,
        };
        assert!(
            matches!(reply, Reply::Failed { error, .. } if error == expected),
            "{reply:?}"
        );
    }
    assert_eq!(host.done.load(Ordering::SeqCst), 0);
    // Only a change can go unconfirmed.
    let read = answer(
        &host,
        Asked {
            unconfirmed: Some(Unconfirmed::Declined),
            ..Asked::new(Request::Unread { account: None })
        },
    );
    assert!(
        matches!(read, Reply::Failed { error: Failure::BadRequest, ref detail } if detail == "unconfirmed")
    );
    let statuses: Vec<String> = audit_log(&host.store, 10)
        .unwrap()
        .into_iter()
        .map(|e| e.status)
        .collect();
    assert_eq!(
        statuses,
        ["bad_request", "confirmation_required", "declined"]
    );
    let required = Asked {
        client: Client::Mcp,
        unconfirmed: Some(Unconfirmed::Required),
        ..Asked::new(Request::Lock {})
    };
    assert!(
        required
            .requirements()
            .contains(&"protocol.confirmation".to_owned())
    );
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn fingerprints_say_only_whether_it_changed_and_arent_recorded() {
    let (host, dir) = host();
    let work = account("work@example.com", "Work");
    host.store.save_account(&work).unwrap();
    set(&host.store, |s| s.scope = Some(Scope::ReadMetadata));
    let look = || {
        answer(
            &host,
            Asked {
                client: Client::Mcp,
                fingerprint: true,
                ..Asked::new(Request::Accounts(ListRequest {
                    limit: 10,
                    cursor: None,
                    offset: None,
                }))
            },
        )
    };
    let first = look();
    let Reply::Fingerprint { fingerprint } = &first else {
        panic!("{first:?}");
    };
    assert_eq!(fingerprint.len(), 64);
    assert!(fingerprint.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(!fingerprint.contains("work"));
    assert_eq!(look(), first);
    host.store
        .save_account(&account("home@example.com", "Home"))
        .unwrap();
    assert_ne!(look(), first);
    // A failure is as it is.
    set(&host.store, |s| s.scope = Some(Scope::Off));
    assert!(matches!(
        look(),
        Reply::Failed {
            error: Failure::Scope,
            ..
        }
    ));
    // Never for a change, nor a dry run.
    for asked in [
        Asked {
            fingerprint: true,
            ..Asked::new(Request::Lock {})
        },
        Asked {
            fingerprint: true,
            dry_run: true,
            ..Asked::new(Request::Unread { account: None })
        },
        // Nor for words looked for: whether mail says them would go
        // unrecorded.
        Asked {
            fingerprint: true,
            ..Asked::new(search("password", None))
        },
    ] {
        let reply = answer(&host, asked);
        assert!(
            matches!(reply, Reply::Failed { error: Failure::BadRequest, ref detail } if detail == "fingerprint"),
            "{reply:?}"
        );
    }
    assert_eq!(host.done.load(Ordering::SeqCst), 0);
    assert!(audit_log(&host.store, 10).unwrap().is_empty());
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn what_was_noted_stays_until_the_database_holds_it() {
    let (store, dir) = temp_store();
    let reply = Reply::Unread(UnreadReport::default());
    let noted = entry(&dir, Client::Cli, "unread", String::new(), &reply);
    record_pending(&dir, noted.clone()).unwrap();
    // The database refused it: still there for the next time.
    let failed: anyhow::Result<()> = with_pending(&dir, |entries| {
        assert_eq!(entries.len(), 1);
        anyhow::bail!("disk full")
    });
    assert!(failed.is_err());
    assert_eq!(audit_log(&store, 10).unwrap(), vec![noted.clone()]);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn lines_noted_while_the_file_is_taken_in_are_kept() {
    let (store, dir) = temp_store();
    let reply = Reply::Unread(UnreadReport::default());
    let noted = entry(&dir, Client::Cli, "unread", String::new(), &reply);
    record_pending(&dir, noted.clone()).unwrap();
    let writers: Vec<_> = (0..8)
        .map(|_| {
            let (dir, noted) = (dir.clone(), noted.clone());
            crate::sys::thread::spawn(move || {
                for _ in 0..20 {
                    record_pending(&dir, noted.clone()).unwrap();
                }
            })
        })
        .collect();
    let mut taken = 0;
    while !writers.iter().all(|w| w.is_finished()) {
        taken += with_pending(&dir, |entries| Ok(entries.len())).unwrap();
    }
    for w in writers {
        w.join().unwrap();
    }
    taken += with_pending(&dir, |entries| Ok(entries.len())).unwrap();
    assert_eq!(taken, 1 + 8 * 20, "every line taken in exactly once");
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn profiles_are_named_as_they_are_called_now() {
    let entry = |id: &str, name: &str| AuditEntry {
        at: 1,
        profile: name.into(),
        profile_id: id.into(),
        client: Client::Cli,
        command: "unread".into(),
        account: String::new(),
        status: "ok".into(),
    };
    let mut entries = vec![
        entry("work-1", "Work"),
        entry("gone-2", "Old"),
        entry("", "Unknown"),
        entry("work-1", "Work"),
    ];
    let asked = std::cell::Cell::new(0);
    name_profiles(&mut entries, |id| {
        asked.set(asked.get() + 1);
        (id == "work-1").then(|| "Office\u{1b}".to_owned())
    });
    let names: Vec<&str> = entries.iter().map(|e| e.profile.as_str()).collect();
    assert_eq!(names, ["Office ", "Old", "Unknown", "Office "]);
    assert_eq!(asked.get(), 2, "each id looked up once");
}

#[test]
fn refusals_before_a_host_are_noted_with_nothing_of_the_request() {
    let (store, dir) = temp_store();
    let busy = Reply::failed(Failure::Busy, "");
    let asked = Asked {
        client: Client::Mcp,
        ..Asked::new(search("secret merger plans", Some("work@example.com")))
    };
    note_refused(&dir, &asked, &busy);
    note_refused_json(&dir, &write(&Asked::new(Request::Lock {})), &busy, true);
    // Unreadable: its command where it names one, else unknown; never
    // its other fields.
    let bad = Reply::failed(Failure::BadRequest, "x");
    note_unreadable(
        &dir,
        Some(r#"{"v":1,"client":"mcp","request":{"command":"search","query":"secret","oops":1}}"#),
        &bad,
        true,
    );
    note_unreadable(
        &dir,
        Some(r#"{"request":{"command":"format_disk"}}"#),
        &bad,
        true,
    );
    note_unreadable(&dir, Some("not json secret"), &bad, true);
    note_refused_json(&dir, "not json either", &busy, true);
    note_unreadable(&dir, None, &Reply::failed(Failure::TooLarge, "line"), true);
    let log = audit_log(&store, 10).unwrap();
    let seen: Vec<(&str, Client, &str, &str)> = log
        .iter()
        .rev()
        .map(|e| {
            (
                e.command.as_str(),
                e.client,
                e.account.as_str(),
                e.status.as_str(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        vec![
            ("search", Client::Mcp, "work@example.com", "busy"),
            ("lock", Client::Cli, "", "busy"),
            ("search", Client::Mcp, "", "bad_request"),
            (UNKNOWN_COMMAND, Client::Cli, "", "bad_request"),
            (UNKNOWN_COMMAND, Client::Cli, "", "bad_request"),
            (UNKNOWN_COMMAND, Client::Cli, "", "busy"),
            (UNKNOWN_COMMAND, Client::Cli, "", "too_large"),
        ]
    );
    assert!(!format!("{log:?}").contains("secret"));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

#[test]
fn a_log_from_before_profile_ids_gains_their_column() {
    let dir = crate::sys::temp_dir().join(format!("picacho-audit-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    {
        let db = rusqlite::Connection::open(dir.join("mail.sqlite3")).unwrap();
        db.execute_batch(
            "CREATE TABLE automation_audit (seq INTEGER PRIMARY KEY, at INTEGER NOT NULL, profile TEXT NOT NULL, client TEXT NOT NULL, command TEXT NOT NULL, account TEXT NOT NULL, status TEXT NOT NULL);
             INSERT INTO automation_audit (at, profile, client, command, account, status) VALUES (5, 'Work', 'cli', 'unread', '', 'ok');",
        )
        .unwrap();
    }
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let store =
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap());
    let log = audit_log(&store, 10).unwrap();
    assert_eq!(log.len(), 1);
    assert_eq!(
        (log[0].profile.as_str(), log[0].profile_id.as_str()),
        ("Work", "")
    );
    record(
        &store,
        AuditEntry {
            profile_id: "work-1".into(),
            ..log[0].clone()
        },
    );
    assert_eq!(audit_log(&store, 1).unwrap()[0].profile_id, "work-1");
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(dir);
}
