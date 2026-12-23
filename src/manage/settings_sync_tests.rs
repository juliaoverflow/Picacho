use super::*;
use crate::manage::local_ai::{self, categories::Learned, replies};
use crate::manage::workspaces::Workspaces;

fn account(id: &str, email: &str, provider: Provider) -> Account {
    let mut a = Account::new(provider);
    a.id = id.into();
    a.email = email.into();
    a.incoming_host = "imap.example.com".into();
    a
}

struct Temp {
    dir: std::path::PathBuf,
    b: Backend,
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

/// A backend on a store of its own, sharing settings through account
/// `acc` (me@example.com) with `groups`.
fn backend(groups: &[Group], encrypted: bool) -> Temp {
    let dir = crate::sys::temp_dir().join(format!("picacho-sync-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(
        Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default())).unwrap(),
    );
    store
        .save_account(&account("acc", "me@example.com", Provider::Imap))
        .unwrap();
    let b = Backend::new(store);
    b.store
        .set_preference(
            PREFERENCE,
            &serde_json::to_string(&SettingsSync {
                account: "acc".into(),
                groups: groups.to_vec(),
                encrypted,
            })
            .unwrap(),
        )
        .unwrap();
    Temp { dir, b }
}

fn join(b: &Backend, mode: Mode, groups: &[Group]) {
    let mut joined = ensure_joined(&b.store, &SettingsSync::load(&b.store));
    joined.of_mut(mode).extend_from_slice(groups);
    save_joined(&b.store, &joined).unwrap();
}

fn entry(key: &str, value: Option<&str>, changed: i64) -> SyncedSetting {
    SyncedSetting {
        key: key.into(),
        value: value.map(Into::into),
        changed,
    }
}

fn find<'a>(list: &'a Stamped<SyncedSetting>, key: &str) -> Option<&'a SyncedSetting> {
    list.entries.iter().find(|e| e.key == key)
}

#[test]
fn only_listed_settings_are_shared() {
    assert_eq!(Group::of("theme"), Some(Group::Appearance));
    assert_eq!(Group::of("organizing"), Some(Group::Organizing));
    assert_eq!(
        Group::of(crate::manage::label_colors::PREFERENCE),
        Some(Group::Organizing)
    );
    assert_eq!(Group::of("workspaces"), Some(Group::Workspaces));
    assert_eq!(Group::of("retention"), Some(Group::Cleanup));
    assert_eq!(Group::of("junk"), Some(Group::Junk));
    for never in [
        "app_lock",
        "settings_sync",
        "settings_sync_key",
        "folders:a",
        "maildir",
        "retention_runs",
        // Learning is shared apart, in a list of its own.
        local_ai::CATEGORIES_LEARNED_PREFERENCE,
        local_ai::REPLY_HISTORY_PREFERENCE,
    ] {
        assert_eq!(Group::of(never), None, "{never}");
    }
    for g in Group::ALL {
        assert_eq!(g.sealed_only(), !Group::PLAIN.contains(&g));
    }
    let config = SettingsSync {
        account: "a".into(),
        groups: vec![Group::Reading, Group::Workspaces],
        encrypted: false,
    };
    assert!(config.shares("clean_links"));
    assert!(!config.shares("theme"));
    assert!(!config.shares("workspaces"), "only while encrypted");
    assert!(
        SettingsSync {
            encrypted: true,
            ..config.clone()
        }
        .shares("workspaces")
    );
    // Every key is in one group only.
    let mut all: Vec<&str> = Group::ALL
        .iter()
        .flat_map(|g| g.keys().iter().copied())
        .collect();
    let n = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), n);
    // Configurations saved before the encrypted groups read as they were.
    let old: SettingsSync =
        serde_json::from_str(r#"{"account":"a","groups":["Appearance"]}"#).unwrap();
    assert!(!old.encrypted && old.groups == [Group::Appearance]);
    assert_eq!(SettingsSync::default().groups, Group::PLAIN);
    // Saved, the encrypted groups apart, so an earlier version still reads
    // the others; a group a later version adds is skipped.
    let config = SettingsSync {
        account: "a".into(),
        groups: vec![Group::Reading, Group::Junk, Group::Workspaces],
        encrypted: true,
    };
    let json = serde_json::to_value(&config).unwrap();
    assert_eq!(json["groups"], serde_json::json!(["Reading"]));
    assert_eq!(
        json["encrypted_groups"],
        serde_json::json!(["Workspaces", "Junk"])
    );
    #[derive(serde::Deserialize)]
    #[allow(dead_code)]
    enum EarlierGroup {
        Appearance,
        Reading,
        Organizing,
    }
    #[derive(serde::Deserialize)]
    struct Earlier {
        groups: Vec<EarlierGroup>,
    }
    assert_eq!(
        serde_json::from_value::<Earlier>(json.clone())
            .unwrap()
            .groups
            .len(),
        1
    );
    let back: SettingsSync = serde_json::from_value(json).unwrap();
    assert_eq!(
        back.groups,
        [Group::Reading, Group::Workspaces, Group::Junk]
    );
    let later: SettingsSync =
        serde_json::from_str(r#"{"account":"a","groups":["Reading","Telepathy"]}"#).unwrap();
    assert_eq!(later.groups, [Group::Reading]);
}

#[test]
fn settings_merge_and_are_taken_as_listed() {
    let t = backend(&[Group::Appearance, Group::Reading], false);
    let b = &t.b;
    b.store.set_preference("theme", "dark").unwrap();
    b.store
        .set_preference("workspaces", r#"{"list":[]}"#)
        .unwrap();
    // Before joining, this computer's settings are older than any.
    let first = load_settings(b, "acc");
    let theme = find(&first, "theme").unwrap();
    assert_eq!((theme.value.as_deref(), theme.changed), (Some("dark"), 0));
    assert!(find(&first, "workspaces").is_none(), "never in the clear");

    // Another computer's: a newer theme, a setting of a group not chosen
    // here, one only shared encrypted and one nobody may share.
    let theirs = Stamped {
        entries: vec![
            entry("theme", Some("light"), 5),
            entry("organizing", Some("{}"), 5),
            entry("workspaces", Some("[]"), 5),
            entry("app_lock", Some("{}"), 5),
        ],
        gone: Vec::new(),
    };
    let merged = first.merge(theirs, now_ms());
    store_settings(b, "acc", &merged).unwrap();
    assert_eq!(b.store.preference("theme").as_deref(), Some("light"));
    assert!(
        b.store.preference("organizing").is_none(),
        "not chosen here"
    );
    assert_eq!(
        b.store.preference("workspaces").as_deref(),
        Some(r#"{"list":[]}"#),
        "never taken from the clear"
    );
    assert!(b.store.preference("app_lock").is_none(), "never shared");
    assert_eq!(
        applied_at(&b.store).keys().copied().collect::<Vec<_>>(),
        [Group::Appearance]
    );
    // Kept for the other computers, not taken here; but what's only
    // shared encrypted isn't kept to be shared in the clear.
    let record = read_record(&b.store, RECORD).unwrap();
    assert!(record.entries.iter().any(|e| e.key == "organizing"));
    assert!(record.entries.iter().any(|e| e.key == "app_lock"));
    assert!(!record.entries.iter().any(|e| e.key == "workspaces"));
    // So the list here is what was merged (less that), and isn't shared
    // again.
    let mut expected = merged.clone();
    expected.entries.retain(|e| e.key != "workspaces");
    expected.normalize();
    assert_eq!(
        load_settings(b, "acc").fingerprint(),
        expected.fingerprint()
    );

    // Changed here after joining: stamped now, and so newer.
    join(b, Mode::Plain, &[Group::Appearance, Group::Reading]);
    b.store.set_preference("theme", "dark").unwrap();
    let ours = load_settings(b, "acc");
    let theme = find(&ours, "theme").unwrap();
    assert_eq!(theme.value.as_deref(), Some("dark"));
    assert!(theme.changed > 5);
}

#[test]
fn a_computer_that_shared_before_had_joined_its_groups() {
    let t = backend(&[Group::Appearance, Group::Workspaces], false);
    // A record, and no list of groups joined: written by an earlier version.
    t.b.store
        .set_preference(RECORD, r#"{"entries":[],"gone":[]}"#)
        .unwrap();
    let joined = ensure_joined(&t.b.store, &t.b.settings_sync());
    assert_eq!(joined.plain, [Group::Appearance]);
    assert!(joined.sealed.is_empty());
    // A new one has joined nothing.
    let t = backend(&[Group::Appearance], false);
    assert!(
        ensure_joined(&t.b.store, &t.b.settings_sync())
            .plain
            .is_empty()
    );
}

#[test]
fn the_marker_stops_sharing_in_the_clear_until_turned_off_here() {
    let t = backend(&[Group::Appearance], false);
    let b = &t.b;
    let marked = Stamped {
        entries: vec![entry(SEALED_MARKER, Some("1"), 100)],
        gone: Vec::new(),
    };
    let e = check_plain(b, &marked).unwrap_err();
    assert_eq!(seal::problem_of(&e), Some(SyncProblem::NeedsPassphrase));
    // Turned off here since: shared in the clear again, the marker taken
    // away for the others.
    b.store.set_preference(UNSEALED_AT, "200").unwrap();
    check_plain(b, &marked).unwrap();
    let ours = load_settings(b, "acc");
    let marker = find(&ours, SEALED_MARKER).unwrap();
    assert_eq!((marker.value.as_deref(), marker.changed), (None, 200));
    let merged = ours.merge(marked, now_ms());
    assert!(find(&merged, SEALED_MARKER).unwrap().value.is_none());
    // Encrypted again elsewhere later: stopped again.
    let later = Stamped {
        entries: vec![entry(SEALED_MARKER, Some("1"), 300)],
        gone: Vec::new(),
    };
    assert!(check_plain(b, &later).is_err());
}

/// Installs a key without deriving one (Argon2's 64 MiB, in tests).
fn with_key(b: &Backend, byte: u8) {
    let keys = seal::Keys {
        current: Some(test_key(byte)),
        previous: None,
    };
    seal::save_keys(&b.store, &keys).unwrap();
}

/// A key made as a passphrase's is, from a master key.
fn test_key(byte: u8) -> seal::SealKey {
    seal::SealKey::from_master(&[byte; 32])
}

#[test]
fn encrypted_groups_travel_sealed_by_address() {
    let groups = [
        Group::Appearance,
        Group::Workspaces,
        Group::Cleanup,
        Group::Junk,
    ];
    let t = backend(&groups, true);
    let b = &t.b;
    with_key(b, 1);
    b.store
        .save_account(&account("work-here", "Work@Example.com", Provider::Imap))
        .unwrap();
    let mut ws = Workspaces::default();
    let id = ws.add("Work");
    ws.get_mut(&id).unwrap().accounts = Some(["work-here".to_owned()].into());
    b.store
        .set_preference("workspaces", &serde_json::to_string(&ws).unwrap())
        .unwrap();
    b.store.set_preference("theme", "dark").unwrap();
    // The sealed list starts from what was shared in the clear.
    b.store
        .set_preference(
            RECORD,
            &serde_json::to_string(&Stamped {
                entries: vec![entry("theme", Some("dark"), 42)],
                gone: Vec::new(),
            })
            .unwrap(),
        )
        .unwrap();
    let ours = load_sealed(b, "acc");
    assert_eq!(find(&ours, "theme").unwrap().changed, 42);
    let shared = find(&ours, "workspaces").unwrap().value.clone().unwrap();
    assert!(shared.contains("work@example.com") && !shared.contains("work-here"));
    assert_eq!(find(&ours, "workspaces").unwrap().changed, 0, "not joined");

    // Sealed for the server: nothing readable.
    let json = serde_json::to_string(&ours).unwrap();
    let sealed = seal_list(b, SEALED_NOTE, &json).unwrap();
    assert!(!sealed.contains("example.com"));
    assert_eq!(open_list(b, SEALED_NOTE, &sealed).unwrap().json, json);

    // Another computer's workspaces and cleanup rules, by address, taken
    // here as this computer's accounts.
    let mut theirs_ws = Workspaces::default();
    let home = theirs_ws.add("Home");
    theirs_ws.get_mut(&home).unwrap().accounts = Some(["work@example.com".to_owned()].into());
    let mut rules = retention::RetentionSettings::default();
    let mut p = retention::Policy::new("work@example.com", Mailbox::Remote("Lists".into()));
    p.keep_latest = Some(100);
    assert!(rules.set_policy(p));
    let theirs = Stamped {
        entries: vec![
            entry(
                "workspaces",
                Some(&serde_json::to_string(&theirs_ws).unwrap()),
                now_ms() + 1000,
            ),
            entry(
                "retention",
                Some(&serde_json::to_string(&rules).unwrap()),
                now_ms() + 1000,
            ),
        ],
        gone: Vec::new(),
    };
    let merged = ours.merge(theirs, now_ms());
    store_sealed(b, "acc", &merged).unwrap();
    let taken = Workspaces::load(&b.store);
    assert_eq!(taken.list.len(), 1);
    assert_eq!(
        taken.list[0].accounts,
        Some(["work-here".to_owned()].into())
    );
    let rules = retention::RetentionSettings::load(&b.store);
    assert_eq!(rules.policies[0].account, "work-here");
    let applied = applied_at(&b.store);
    assert!(applied.contains_key(&Group::Workspaces) && applied.contains_key(&Group::Cleanup));
    // Read back as shared: the same, so not shared again.
    let again = load_sealed(b, "acc");
    assert_eq!(again.fingerprint(), {
        let mut m = merged.clone();
        m.normalize();
        m.fingerprint()
    });
}

#[test]
fn a_sealed_list_that_cant_be_opened_stops_sharing() {
    let t = backend(&[Group::Appearance], true);
    let b = &t.b;
    let e = seal_list(b, SEALED_NOTE, "{}").unwrap_err();
    assert_eq!(seal::problem_of(&e), Some(SyncProblem::NeedsPassphrase));
    with_key(b, 1);
    let sealed = seal_list(b, SEALED_NOTE, "{}").unwrap();
    with_key(b, 2);
    let e = open_list(b, SEALED_NOTE, &sealed).unwrap_err();
    assert_eq!(seal::problem_of(&e), Some(SyncProblem::WrongPassphrase));
    // Sharing notes it, and waits before trying again by itself.
    b.store
        .set_preference(
            PROBLEM,
            &serde_json::to_string(&Problem {
                problem: SyncProblem::WrongPassphrase,
                at: chrono::Utc::now().timestamp(),
            })
            .unwrap(),
        )
        .unwrap();
    assert_eq!(
        b.settings_sync_status().problem,
        Some(SyncProblem::WrongPassphrase)
    );
    assert!(b.sync_settings_report(false).unwrap().is_empty());
}

#[test]
fn turning_encryption_on_and_off() {
    let t = backend(&[Group::Appearance, Group::Workspaces], false);
    let b = &t.b;
    join(b, Mode::Plain, &[Group::Appearance]);
    assert!(b.set_settings_sync_passphrase("short").is_err());
    b.set_settings_sync_passphrase("a long enough passphrase")
        .unwrap();
    let config = b.settings_sync();
    assert!(config.encrypted);
    assert_eq!(config.active(), [Group::Appearance, Group::Workspaces]);
    let first = seal::keys(&b.store).unwrap().current.unwrap().id();
    // Joined in the clear: joined sealed; the encrypted ones join afresh.
    assert_eq!(ensure_joined(&b.store, &config).sealed, [Group::Appearance]);
    // A new passphrase: the one before kept, to read with.
    b.set_settings_sync_passphrase("another long passphrase")
        .unwrap();
    let keys = seal::keys(&b.store).unwrap();
    assert_eq!(keys.previous.unwrap().id(), first);
    assert_ne!(keys.current.unwrap().id(), first);
    assert!(b.settings_sync_status().encrypted);

    b.turn_off_settings_sync_encryption().unwrap();
    let config = b.settings_sync();
    assert!(!config.encrypted);
    assert_eq!(config.active(), [Group::Appearance]);
    assert!(seal::keys(&b.store).unwrap().current.is_none());
    assert!(b.store.preference(UNSEALED_AT).is_some());
    assert!(ensure_joined(&b.store, &config).sealed.is_empty());

    // Another account: its own salt, so the passphrase is asked again.
    b.set_settings_sync_passphrase("a long enough passphrase")
        .unwrap();
    b.store
        .save_account(&account("acc2", "two@example.com", Provider::Gmail))
        .unwrap();
    b.set_settings_sync("acc2", &[Group::Appearance]).unwrap();
    assert!(b.settings_sync().encrypted);
    assert!(seal::keys(&b.store).unwrap().current.is_none());
}

#[test]
fn local_ai_learning_is_shared_and_taken() {
    let t = backend(&[Group::LocalAi], true);
    let b = &t.b;
    with_key(b, 1);
    let mut history = replies::History::default();
    history.chose("thanks");
    history.dismiss("no");
    b.store
        .set_preference(
            local_ai::REPLY_HISTORY_PREFERENCE,
            &serde_json::to_string(&history).unwrap(),
        )
        .unwrap();
    let learned = Learned::from_compact(&Learned::default().to_compact()).unwrap();
    assert!(learned.is_empty());
    let ours = learning::load_ai(b, "acc");
    assert_eq!(
        find(&ours, "reply:thanks").unwrap().value.as_deref(),
        Some("1,0")
    );
    assert!(
        find(&ours, "categories-learned").is_none(),
        "nothing learned"
    );

    // Another computer's: a reply chosen there, and what it learned.
    let mut theirs_learned = Learned::default();
    theirs_learned.lessons = 3;
    let theirs = Stamped {
        entries: vec![
            entry("reply:on_it", Some("2,0"), now_ms() + 10),
            entry(
                "categories-learned",
                Some(&theirs_learned.to_compact()),
                now_ms() + 10,
            ),
        ],
        gone: Vec::new(),
    };
    let merged = ours.merge(theirs, now_ms());
    learning::store_ai(b, "acc", &merged).unwrap();
    let history = local_ai::reply_history(&b.store);
    assert_eq!(history.uses["on_it"].chosen, 2);
    assert_eq!(history.uses["thanks"].chosen, 1);
    assert_eq!(local_ai::categories_learned(&b.store).lessons, 3);
    assert!(applied_at(&b.store).contains_key(&Group::LocalAi));

    // Forgotten here: removals, shared.
    join(b, Mode::Sealed, &[Group::LocalAi]);
    b.store
        .remove_preference(local_ai::REPLY_HISTORY_PREFERENCE)
        .unwrap();
    let ours = learning::load_ai(b, "acc");
    let thanks = find(&ours, "reply:thanks").unwrap();
    assert!(thanks.value.is_none() && thanks.changed > 0);
}

#[test]
fn junk_lessons_are_shared_and_taught_where_the_message_is() {
    let t = backend(&[Group::Junk], true);
    let b = &t.b;
    with_key(b, 1);
    // Taught here: one by Message-ID, one without (not shared).
    b.store
        .junk_learn(&[
            crate::manage::store::Lesson {
                key: "m:spam@x".into(),
                spam: true,
                tokens: vec![1, 2, 3],
            },
            crate::manage::store::Lesson {
                key: "h:0011".into(),
                spam: true,
                tokens: vec![4],
            },
        ])
        .unwrap();
    let ours = learning::load_junk(b, "acc");
    assert_eq!(ours.entries.len(), 1);
    assert_eq!(ours.entries[0].key, "lesson:m:spam@x");
    assert_eq!(ours.entries[0].value.as_deref(), Some("1"));

    // Another computer taught one more, whose message is here, and one
    // whose message isn't (yet).
    b.store
        .save_messages(&[Mail {
            id: "acc:inbox:1".into(),
            account: "acc".into(),
            folder: Folder::Inbox,
            message_id: "<good@x>".into(),
            subject: "Lunch on Friday".into(),
            from: "Alex <alex@example.com>".into(),
            date: 1,
            ..Mail::default()
        }])
        .unwrap();
    let later = now_ms() + 1000;
    let theirs = Stamped {
        entries: vec![
            entry("lesson:m:good@x", Some("0"), later),
            entry("lesson:m:elsewhere@x", Some("1"), later),
        ],
        gone: Vec::new(),
    };
    let merged = ours.merge(theirs, now_ms());
    learning::store_junk(b, "acc", &merged).unwrap();
    let taught = b
        .store
        .junk_taught(&["m:good@x".into(), "m:elsewhere@x".into()])
        .unwrap();
    assert_eq!(taught.get("m:good@x"), Some(&false));
    assert!(!taught.contains_key("m:elsewhere@x"), "not here yet");
    assert!(applied_at(&b.store).contains_key(&Group::Junk));
    // Still to be taught: kept as shared, so not taken back from the
    // others.
    let again = learning::load_junk(b, "acc");
    assert_eq!(
        find(&again, "lesson:m:elsewhere@x")
            .unwrap()
            .value
            .as_deref(),
        Some("1")
    );

    // Taken back here (undo): shared as taken back.
    b.store.junk_forget(&["m:spam@x".into()]).unwrap();
    let again = learning::load_junk(b, "acc");
    let spam = find(&again, "lesson:m:spam@x").unwrap();
    assert!(spam.value.is_none());
    // Taken back elsewhere: forgotten here.
    let theirs = Stamped {
        entries: vec![entry("lesson:m:good@x", None, now_ms() + 5000)],
        gone: Vec::new(),
    };
    let merged = again.merge(theirs, now_ms());
    learning::store_junk(b, "acc", &merged).unwrap();
    assert!(
        b.store
            .junk_taught(&["m:good@x".into()])
            .unwrap()
            .is_empty()
    );
    // Everything forgotten here: every lesson shared before, taken back
    // (one taught elsewhere since, here dated a little ahead, stays).
    b.store
        .junk_learn(&[crate::manage::store::Lesson {
            key: "m:again@x".into(),
            spam: true,
            tokens: vec![9],
        }])
        .unwrap();
    assert!(
        find(&learning::load_junk(b, "acc"), "lesson:m:again@x")
            .unwrap()
            .value
            .is_some()
    );
    b.store.junk_reset().unwrap();
    let again = learning::load_junk(b, "acc");
    assert!(find(&again, "lesson:m:again@x").unwrap().value.is_none());
    assert!(
        again
            .entries
            .iter()
            .all(|e| e.value.is_none() || e.key == "lesson:m:elsewhere@x")
    );
}
