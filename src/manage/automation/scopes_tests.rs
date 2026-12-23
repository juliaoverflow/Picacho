//! Tiers, allowlists, folders kept from programs, the policy's bounds, and
//! what programs read of mail: sign-in codes and secrets hidden, mail kept
//! in memory never shown.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::manage::policy::Policy;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-scopes-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (Store::open_with_keys(&dir, keys).unwrap(), dir)
}

fn account(provider: Provider, email: &str, name: &str) -> Account {
    let mut a = Account::new(provider);
    a.email = email.into();
    a.name = name.into();
    a
}

fn refused(reply: Result<(), Reply>) -> (Failure, String) {
    match reply {
        Err(Reply::Failed { error, detail }) => (error, detail),
        other => panic!("refused: {other:?}"),
    }
}

/// A host noting what it was asked to do.
struct Noting {
    store: Store,
    synced: Mutex<Vec<Option<Vec<String>>>>,
    opened: Mutex<Vec<String>>,
    locks: AtomicUsize,
}

impl Noting {
    fn new(store: Store) -> Self {
        Self {
            store,
            synced: Mutex::new(Vec::new()),
            opened: Mutex::new(Vec::new()),
            locks: AtomicUsize::new(0),
        }
    }
}

impl Host for Noting {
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
    fn sync(&self, ids: Option<Vec<String>>) -> Reply {
        self.synced.lock().unwrap().push(ids);
        Reply::Synced { accounts: vec![] }
    }
    fn open(&self, request: String) -> bool {
        self.opened.lock().unwrap().push(request);
        true
    }
}

fn set_scope(store: &Store, scope: Scope) {
    let mut settings = AutomationSettings::load(store);
    settings.scope = Some(scope);
    settings.save(store).unwrap();
}

fn found(reply: Reply) -> Vec<Found> {
    match reply {
        Reply::Found { messages, .. } => messages,
        other => panic!("found: {other:?}"),
    }
}

fn search_for(query: &str) -> Request {
    Request::Search(SearchRequest {
        query: query.into(),
        limit: 20,
        account: None,
        all_folders: false,
        ..Default::default()
    })
}

#[test]
fn tiers_are_named_ordered_and_read_without_regard_to_case() {
    for scope in Scope::ALL {
        assert_eq!(Scope::parse(scope.name()), Some(scope));
        let json = serde_json::to_value(scope).unwrap();
        assert_eq!(json, serde_json::json!(scope.name()));
    }
    assert!(Scope::Off < Scope::ReadMetadata);
    assert!(Scope::ReadMetadata < Scope::ReadBody);
    assert!(Scope::ReadBody < Scope::TriageAndDrafts);
    assert!(Scope::TriageAndDrafts < Scope::PimWrite);
    assert_eq!(Scope::parse(" Read-Body "), Some(Scope::ReadBody));
    assert_eq!(
        Scope::parse("triage and drafts"),
        Some(Scope::TriageAndDrafts)
    );
    for bad in ["", "all", "read", "read_body!", &"x".repeat(100)] {
        assert_eq!(Scope::parse(bad), None, "{bad}");
    }
}

#[test]
fn settings_default_to_hiding_codes_and_secrets_and_keep_to_their_limits() {
    let (store, dir) = temp_store();
    let settings = AutomationSettings::load(&store);
    assert_eq!(settings, AutomationSettings::default());
    assert!(settings.redact_codes && settings.redact_secrets);
    assert_eq!(settings.scope, None);
    // Written by something else: what can't be read gives programs
    // nothing, rather than defaults that would show what was kept.
    let locked_down = AutomationSettings {
        scope: Some(Scope::Off),
        ..Default::default()
    };
    store.set_preference(PREFERENCE, "{not json").unwrap();
    assert_eq!(AutomationSettings::load(&store), locked_down);
    store
        .set_preference(
            PREFERENCE,
            &format!(r#"{{"scope":"{}"}}"#, "x".repeat(MAX_SETTINGS_BYTES)),
        )
        .unwrap();
    assert_eq!(AutomationSettings::load(&store), locked_down);
    store
        .set_preference(PREFERENCE, r#"{"scope":"read_body","redact_codes":false}"#)
        .unwrap();
    let read = AutomationSettings::load(&store);
    assert_eq!(read.scope, Some(Scope::ReadBody));
    assert!(!read.redact_codes && read.redact_secrets);
    // The allowlist is cut to its most, repeats and empty names dropped;
    // folders kept from programs only lose repeats.
    let many = AutomationSettings {
        accounts: Some(
            (0..MAX_ALLOWED_ACCOUNTS + 10)
                .map(|i| format!("a{i}"))
                .chain(["a1".to_owned(), String::new()])
                .collect(),
        ),
        excluded: (0..600)
            .map(|i| Excluded {
                account: None,
                mailbox: format!("remote:F{i}"),
            })
            .chain([Excluded {
                account: None,
                mailbox: "remote:F1".into(),
            }])
            .collect(),
        ..Default::default()
    };
    many.save(&store).unwrap();
    let read = AutomationSettings::load(&store);
    assert_eq!(read.accounts.as_ref().unwrap().len(), MAX_ALLOWED_ACCOUNTS);
    assert_eq!(read.excluded.len(), 600);
    // More than could be read back isn't saved.
    let huge = AutomationSettings {
        excluded: vec![Excluded {
            account: None,
            mailbox: "x".repeat(MAX_SETTINGS_BYTES),
        }],
        ..Default::default()
    };
    assert!(huge.save(&store).is_err());
    assert_eq!(AutomationSettings::load(&store).excluded.len(), 600);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn programs_get_nothing_until_the_person_chooses() {
    let (store, dir) = temp_store();
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(gate.scope(), Scope::Off);
    assert_eq!(
        refused(gate.admit(Scope::ReadMetadata)),
        (Failure::Scope, "read_metadata".to_owned())
    );
    assert_eq!(gate.admit(Scope::Off), Ok(()));
    // Encrypted or not.
    store.set_encrypted(true).unwrap();
    assert_eq!(Gate::load(&store, Client::Mcp).scope(), Scope::Off);
    assert_eq!(SnapshotGate::of(&store, &[]).scope, Scope::Off);
    set_scope(&store, Scope::ReadMetadata);
    assert_eq!(
        AutomationSettings::load(&store).chosen(),
        Scope::ReadMetadata
    );
    assert_eq!(Gate::load(&store, Client::Cli).scope(), Scope::ReadMetadata);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn the_gate_says_why_it_refuses() {
    let gate = |chosen: Scope, unchosen: bool, policy: &Policy, client: Client| {
        Gate::new(
            AutomationSettings {
                scope: (!unchosen).then_some(chosen),
                ..Default::default()
            },
            chosen,
            policy,
            client,
        )
    };
    let none = Policy::default();
    let read = gate(Scope::ReadMetadata, false, &none, Client::Cli);
    assert_eq!(read.admit(Scope::Off), Ok(()));
    assert_eq!(read.admit(Scope::ReadMetadata), Ok(()));
    assert_eq!(
        refused(read.admit(Scope::ReadBody)),
        (Failure::Scope, "read_body".to_owned())
    );
    assert_eq!(
        refused(read.admit(Scope::TriageAndDrafts)),
        (Failure::Scope, "triage_and_drafts".to_owned())
    );
    // Unchosen: nothing but what needs no tier, refused as the tier.
    let unchosen = gate(Scope::Off, true, &none, Client::Cli);
    assert_eq!(
        refused(unchosen.admit(Scope::ReadMetadata)),
        (Failure::Scope, "read_metadata".to_owned())
    );
    // The policy's tiers bound the one chosen, and say so.
    let bounded = Policy {
        allowed_automation_scopes: Some(vec![Scope::ReadMetadata, Scope::PimWrite]),
        ..Policy::default()
    };
    let capped = gate(Scope::TriageAndDrafts, false, &bounded, Client::Cli);
    assert_eq!(capped.scope(), Scope::ReadMetadata);
    assert_eq!(
        refused(capped.admit(Scope::ReadBody)),
        (Failure::Policy, "AllowedAutomationScopes".to_owned())
    );
    assert_eq!(
        gate(Scope::PimWrite, false, &bounded, Client::Cli).scope(),
        Scope::PimWrite
    );
    // A client the policy turns off gets nothing but what needs no tier.
    let no_cli = Policy {
        disable_cli_automation: true,
        ..Policy::default()
    };
    let off = gate(Scope::PimWrite, false, &no_cli, Client::Cli);
    assert_eq!(
        refused(off.admit(Scope::ReadMetadata)),
        (Failure::Policy, "DisableCliAutomation".to_owned())
    );
    assert_eq!(off.admit(Scope::Off), Ok(()));
    assert_eq!(
        gate(Scope::PimWrite, false, &no_cli, Client::Mcp).admit(Scope::PimWrite),
        Ok(())
    );
    let no_mcp = Policy {
        disable_mcp: true,
        ..Policy::default()
    };
    assert_eq!(
        refused(gate(Scope::ReadBody, false, &no_mcp, Client::Mcp).admit(Scope::ReadBody)),
        (Failure::Policy, "DisableMcp".to_owned())
    );
    assert_eq!(
        gate(Scope::ReadBody, false, &no_mcp, Client::Cli).admit(Scope::ReadBody),
        Ok(())
    );
}

#[test]
fn the_allowlist_and_folders_decide_what_programs_see() {
    let work = account(Provider::Imap, "ana@work.example", "Work");
    let home = account(Provider::Imap, "ana@home.example", "Home");
    let all = vec![work.id.clone(), home.id.clone()];
    let mut settings = AutomationSettings::default();
    assert!(settings.allows_account(&work.id) && settings.allows_account(&home.id));
    settings.set_account(&home.id, false, &all);
    assert_eq!(settings.accounts, Some(vec![work.id.clone()]));
    // An account added later isn't shown unasked.
    assert!(!settings.allows_account("added-later"));
    settings.set_mailbox(&work.id, "remote:Private", true);
    settings.set_mailbox(&work.id, "sent", true);
    assert!(settings.excludes_mailbox(&work.id, "remote:Private"));
    assert!(settings.excludes_mailbox(&work.id, "remote:Private/Health"));
    assert!(settings.excludes_mailbox(&work.id, "remote:Private.Health"));
    assert!(!settings.excludes_mailbox(&work.id, "remote:PrivateLessons"));
    assert!(!settings.excludes_mailbox(&home.id, "remote:Private"));
    assert!(settings.excludes_mailbox(&work.id, "sent"));
    assert!(!settings.excludes_mailbox(&work.id, "inbox"));
    assert!(settings.names_mailbox(&work.id, "sent"));
    assert!(!settings.names_mailbox(&work.id, "remote:Private/Health"));
    settings.set_mailbox(&work.id, "sent", false);
    assert!(!settings.excludes_mailbox(&work.id, "sent"));
    // Every account's folder of a name.
    settings.excluded.push(Excluded {
        account: None,
        mailbox: "remote:HR".into(),
    });
    assert!(settings.excludes_mailbox(&home.id, "remote:HR"));

    let gate = Gate::new(settings, Scope::ReadBody, &Policy::default(), Client::Cli);
    let accounts = vec![work.clone(), home.clone()];
    assert_eq!(gate.accounts(&accounts).len(), 1);
    assert_eq!(gate.find(&accounts, "work").map(|a| &a.id), Some(&work.id));
    // One programs don't see is as one that isn't there.
    assert!(gate.find(&accounts, "home").is_none());
    assert!(gate.find(&accounts, &home.id).is_none());
    let mail = |folder: Folder, remote: &str| Mail {
        account: work.id.as_str().into(),
        folder,
        remote_folder: remote.into(),
        ..Mail::default()
    };
    assert!(gate.excludes(&mail(Folder::Other, "Private/Health")));
    assert!(!gate.excludes(&mail(Folder::Inbox, "")));
}

#[test]
fn the_snapshot_carries_what_programs_may_count() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example", "Work");
    let home = account(Provider::Imap, "ana@home.example", "Home");
    let quiet = account(Provider::Imap, "ana@quiet.example", "Quiet");
    let accounts = vec![work.clone(), home.clone(), quiet.clone()];
    let mut settings = AutomationSettings::default();
    let ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
    settings.set_account(&home.id, false, &ids);
    settings.set_mailbox(&quiet.id, "inbox", true);
    settings.scope = Some(Scope::ReadMetadata);
    settings.save(&store).unwrap();
    let snapshot = SnapshotGate::of(&store, &accounts);
    assert_eq!(snapshot.scope, Scope::ReadMetadata);
    assert_eq!(snapshot.accounts, vec![work.id.clone()]);
    let json = serde_json::to_string(&snapshot).unwrap();
    assert!(!json.contains("inbox"), "no folder names: {json}");
    let gate = Gate::from_snapshot(&snapshot, Client::Cli);
    assert!(gate.sees_account(&work.id) && !gate.sees_account(&home.id));
    assert_eq!(gate.admit(Scope::ReadMetadata), Ok(()));
    assert_eq!(refused(gate.admit(Scope::ReadBody)).0, Failure::Scope);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn codes_and_secrets_are_hidden_as_asked() {
    let guard = Guard::without_model(true, true);
    let (subject, preview) = guard.hide(
        "Your Acme verification code",
        "Your code is 482913. password: hunter2 token=abc123",
    );
    assert_eq!(subject, "Your Acme verification code");
    assert!(!preview.contains("482913"), "{preview}");
    assert!(!preview.contains("hunter2"), "{preview}");
    assert!(!preview.contains("abc123"), "{preview}");
    // A number in mail that names no code stays: an order, a date.
    let (_, order) = guard.hide("Your order shipped", "Order 839201 is on its way");
    assert_eq!(order, "Order 839201 is on its way");
    // Turned off, nothing is hidden.
    let (_, kept) = Guard::none().hide("Code", "Your code is 482913. password: hunter2");
    assert_eq!(kept, "Your code is 482913. password: hunter2");
    let (_, only_codes) =
        Guard::without_model(true, false).hide("Code", "Your code is 482913. password: hunter2");
    assert!(!only_codes.contains("482913") && only_codes.contains("hunter2"));
}

#[test]
fn mail_kept_in_memory_is_told_without_its_source() {
    let (store, dir) = temp_store();
    let proton = account(Provider::Proton, "ana@proton.me", "Proton");
    let imap = account(Provider::Imap, "ana@work.example", "Work");
    let tuta = account(Provider::Tuta, "ana@tuta.com", "Tuta");
    let zero = zero_access_accounts(&[proton.clone(), tuta.clone(), imap.clone()]);
    assert!(zero.contains(&proton.id) && zero.contains(&tuta.id) && !zero.contains(&imap.id));
    let plain = Mail {
        id: "m1".into(),
        account: imap.id.as_str().into(),
        snippet: "Lunch?".into(),
        ..Mail::default()
    };
    assert!(!kept_in_memory(&store, &plain, &zero, true));
    let armored = Mail {
        snippet: "-----BEGIN PGP MESSAGE----- hQEMA…".into(),
        ..plain.clone()
    };
    assert!(kept_in_memory(&store, &armored, &zero, false));
    let in_proton = Mail {
        account: proton.id.as_str().into(),
        ..plain.clone()
    };
    assert!(kept_in_memory(&store, &in_proton, &zero, false));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// Every request through `answer`: tiers, allowlists, folders, mail kept
/// in memory and the guard, as a program sees them.
#[test]
fn requests_keep_to_the_tier_the_accounts_and_the_folders() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example", "Work");
    let home = account(Provider::Imap, "ana@home.example", "Home");
    let proton = account(Provider::Proton, "ana@proton.me", "Proton");
    for a in [&work, &home, &proton] {
        store.save_account(a).unwrap();
    }
    let mail =
        |id: &str, a: &Account, folder: Folder, remote: &str, subject: &str, text: &str| Mail {
            id: id.into(),
            account: a.id.as_str().into(),
            folder,
            remote_folder: remote.into(),
            subject: subject.into(),
            from: "bo@example.org".into(),
            body: text.into(),
            snippet: text.into(),
            date: 100 + id.len() as i64,
            unread: true,
            ..Mail::default()
        };
    store
        .save_messages(&[
            mail(
                "w1",
                &work,
                Folder::Inbox,
                "",
                "Sign-in code",
                "Your code is 482913",
            ),
            mail(
                "w22",
                &work,
                Folder::Other,
                "Private",
                "Invoice",
                "invoice private",
            ),
            mail(
                "h1",
                &home,
                Folder::Inbox,
                "",
                "Invoice",
                "invoice from home",
            ),
            mail(
                "p1",
                &proton,
                Folder::Inbox,
                "",
                "Invoice",
                "invoice sealed",
            ),
        ])
        .unwrap();
    let host = Noting::new(store);
    let store = &host.store;
    let ask = |request: Request| answer(&host, Asked::new(request));

    // Off: nothing about mail, but locking and saying what it is.
    set_scope(store, Scope::Off);
    let reply = ask(Request::Unread { account: None });
    assert!(
        matches!(&reply, Reply::Failed { error: Failure::Scope, detail } if detail == "read_metadata"),
        "{reply:?}"
    );
    assert!(matches!(ask(Request::Hello {}), Reply::Hello(_)));
    assert!(matches!(ask(Request::Lock {}), Reply::Locked { .. }));
    assert_eq!(host.locks.load(Ordering::SeqCst), 1);

    // Metadata: results without previews, and no searching what mail says.
    set_scope(store, Scope::ReadMetadata);
    let messages = found(ask(search_for("from:bo")));
    assert!(!messages.is_empty());
    assert!(
        messages.iter().all(|m| m.preview.is_empty()),
        "{messages:?}"
    );
    for query in ["invoice", "body:invoice", "is:code", "filename:pdf"] {
        let reply = ask(search_for(query));
        assert!(
            matches!(&reply, Reply::Failed { error: Failure::Scope, detail } if detail == "read_body"),
            "{query}: {reply:?}"
        );
    }
    let reply = ask(Request::Compose(Compose::default()));
    assert!(
        matches!(
            reply,
            Reply::Failed {
                error: Failure::Scope,
                ..
            }
        ),
        "{reply:?}"
    );
    assert!(host.opened.lock().unwrap().is_empty());

    // Read mail: previews, codes hidden; mail kept in memory isn't found
    // by what it says, nor shows a preview.
    set_scope(store, Scope::ReadBody);
    let messages = found(ask(search_for("invoice")));
    let ids: Vec<&str> = messages.iter().map(|m| m.id.as_str()).collect();
    assert!(ids.contains(&"h1") && ids.contains(&"w22"), "{ids:?}");
    assert!(!ids.contains(&"p1"), "found by what it says: {ids:?}");
    let all = found(ask(search_for("from:bo")));
    let sealed = all.iter().find(|m| m.id == "p1").expect("listed by sender");
    assert!(sealed.preview.is_empty());
    let code = all.iter().find(|m| m.id == "w1").unwrap();
    assert!(!code.preview.contains("482913"), "{}", code.preview);
    assert!(code.preview.starts_with("Your code is"));

    // The allowlist and folders kept from programs.
    let mut settings = AutomationSettings::load(store);
    let ids: Vec<String> = [&work, &home, &proton]
        .iter()
        .map(|a| a.id.clone())
        .collect();
    settings.set_account(&home.id, false, &ids);
    settings.set_mailbox(&work.id, "remote:Private", true);
    settings.save(store).unwrap();
    let ids: Vec<String> = found(ask(search_for("invoice")))
        .into_iter()
        .map(|m| m.id)
        .collect();
    assert!(ids.is_empty(), "{ids:?}");
    let reply = ask(Request::Unread {
        account: Some("ana@home.example".into()),
    });
    assert!(
        matches!(
            reply,
            Reply::Failed {
                error: Failure::NoSuchAccount,
                ..
            }
        ),
        "{reply:?}"
    );
    let Reply::Unread(report) = ask(Request::Unread { account: None }) else {
        panic!("counted");
    };
    assert!(report.accounts.iter().all(|a| a.id != home.id));
    // A check of every account is one of every account programs see.
    assert!(matches!(
        ask(Request::Sync { account: None }),
        Reply::Synced { .. }
    ));
    let synced = host.synced.lock().unwrap().pop().unwrap().unwrap();
    assert_eq!(synced.len(), 2);
    assert!(!synced.contains(&home.id));
    // The inbox kept from programs: not counted, and said so when named.
    let mut settings = AutomationSettings::load(store);
    settings.set_mailbox(&work.id, "inbox", true);
    settings.save(store).unwrap();
    let reply = ask(Request::Unread {
        account: Some("work".into()),
    });
    assert!(
        matches!(
            reply,
            Reply::Failed {
                error: Failure::Scope,
                ..
            }
        ),
        "{reply:?}"
    );
    // A dry run looks accounts up among those programs see.
    let reply = answer(
        &host,
        Asked {
            dry_run: true,
            ..Asked::new(Request::Sync {
                account: Some("home".into()),
            })
        },
    );
    assert!(
        matches!(
            reply,
            Reply::Failed {
                error: Failure::NoSuchAccount,
                ..
            }
        ),
        "{reply:?}"
    );

    // Drafts: a new message opens, from the account named by its id.
    set_scope(store, Scope::TriageAndDrafts);
    let reply = ask(Request::Compose(Compose {
        from: Some("work".into()),
        ..Compose::default()
    }));
    assert!(matches!(reply, Reply::Composing { .. }), "{reply:?}");
    let opened = host.opened.lock().unwrap().pop().unwrap();
    let compose = Compose::from_request(&opened).unwrap();
    assert_eq!(compose.from, Some(work.id.clone()));

    // The organization's policy, over all of it.
    let _policy = crate::manage::policy::testing::set(Policy {
        disable_cli_automation: true,
        ..Policy::default()
    });
    let reply = ask(Request::Unread { account: None });
    assert!(
        matches!(&reply, Reply::Failed { error: Failure::Policy, detail } if detail == "DisableCliAutomation"),
        "{reply:?}"
    );
    assert!(matches!(ask(Request::Hello {}), Reply::Hello(_)));
    // A client that says it's an AI agent's isn't the command line.
    let reply = answer(
        &host,
        Asked {
            client: Client::Mcp,
            ..Asked::new(Request::Unread { account: None })
        },
    );
    assert!(matches!(reply, Reply::Unread(_)), "{reply:?}");
    drop(_policy);
    let _policy = crate::manage::policy::testing::set(Policy {
        disable_mcp: true,
        ..Policy::default()
    });
    let reply = answer(
        &host,
        Asked {
            client: Client::Mcp,
            ..Asked::new(Request::Unread { account: None })
        },
    );
    assert!(
        matches!(&reply, Reply::Failed { error: Failure::Policy, detail } if detail == "DisableMcp"),
        "{reply:?}"
    );
    drop(_policy);
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn the_client_is_written_only_for_another_and_requires_saying_so() {
    let plain = write(&Asked::new(Request::Unread { account: None }));
    assert!(!plain.contains("client"), "{plain}");
    let mcp = Asked {
        client: Client::Mcp,
        ..Asked::new(Request::Unread { account: None })
    };
    let written = write(&mcp);
    assert!(written.contains(r#""client":"mcp""#), "{written}");
    assert!(written.contains("protocol.client"), "{written}");
    assert_eq!(parse(&written).unwrap().client, Client::Mcp);
    let bad = r#"{"v":1,"request":{"command":"unread"},"client":"robot"}"#;
    assert!(matches!(
        parse(bad),
        Err(Reply::Failed {
            error: Failure::BadRequest,
            ..
        })
    ));
}

#[test]
fn allowed_folders_are_kept_bounded() {
    let (store, dir) = temp_store();
    let mut settings = AutomationSettings {
        allowed_folders: vec![
            "/home/ana/.local/share/work".into(),
            "relative".into(),
            "/home/ana/a\nb".into(),
            "/home/ana/.local/share/work".into(),
        ],
        ..AutomationSettings::default()
    };
    for i in 0..crate::manage::attachment_files::MAX_ALLOWED_FOLDERS + 5 {
        settings
            .allowed_folders
            .push(format!("/home/ana/.d{i}").into());
    }
    settings.save(&store).unwrap();
    let saved = AutomationSettings::load(&store);
    assert_eq!(
        saved.allowed_folders.len(),
        crate::manage::attachment_files::MAX_ALLOWED_FOLDERS
    );
    assert_eq!(
        saved.allowed_folders[0],
        std::path::PathBuf::from("/home/ana/.local/share/work")
    );
    assert!(saved.allowed_folders.iter().all(|d| d.is_absolute()));
    let mut saved = saved;
    saved.set_allowed_folder(std::path::Path::new("/home/ana/.local/share/work"), false);
    assert!(!saved.allowed_folders.iter().any(|d| d.ends_with("work")));
    // Written only once there are some: settings from before read as they were.
    let json = serde_json::to_string(&AutomationSettings::default()).unwrap();
    assert!(!json.contains("allowed_folders"), "{json}");
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// The App Lock holds for every operation that reads or changes what
/// mail, calendars, contacts and tasks hold, before anything else is
/// looked at; counts, checks, the lock and what waits for the unlock
/// still answer.
#[test]
fn the_lock_keeps_every_read_and_change_behind_it() {
    let (store, dir) = temp_store();
    crate::manage::applock::LockSettings {
        passcode: Some(crate::manage::applock::PasscodeHash::new("2468").unwrap()),
        ..Default::default()
    }
    .save(&store)
    .unwrap();
    set_scope(&store, Scope::PimWrite);
    let host = Noting::new(store);
    let _locked = crate::manage::applock::testing::set(true);
    let samples = super::super::operations::tests::sample_requests();
    let mut refused = 0;
    for request in samples {
        let behind = refused_while_locked(&request);
        let tier = request.operation().tier;
        if tier == Tier::Content {
            assert!(behind, "{request:?}");
        }
        if matches!(tier, Tier::Introspect | Tier::Interactive) {
            assert!(!behind, "{request:?}");
        }
        if !behind {
            continue;
        }
        refused += 1;
        let reply = answer(&host, Asked::new(request.clone()));
        assert!(
            matches!(
                reply,
                Reply::Failed {
                    error: Failure::Locked,
                    ..
                }
            ),
            "{request:?}: {reply:?}"
        );
    }
    assert!(refused > 10, "{refused}");
    for request in [
        Request::Unread { account: None },
        Request::Sync { account: None },
        Request::Lock {},
        Request::Compose(Compose::default()),
    ] {
        assert!(!refused_while_locked(&request), "{request:?}");
    }
    assert!(matches!(
        answer(&host, Asked::new(Request::Unread { account: None })),
        Reply::Unread(_)
    ));
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// Settings → Privacy's choices, saved by the window's process, hold at
/// once for requests another process (the background one) answers: each
/// request reads them from the database.
#[test]
fn settings_saved_in_one_process_hold_at_once_in_another() {
    let dir = crate::sys::temp_dir().join(format!("picacho-scopes-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let window = Store::open_with_keys(&dir, keys.clone()).unwrap();
    let background = Store::open_with_keys(&dir, keys).unwrap();
    set_scope(&window, Scope::ReadBody);
    assert_eq!(
        Gate::load(&background, Client::Cli).scope(),
        Scope::ReadBody
    );
    set_scope(&window, Scope::Off);
    let gate = Gate::load(&background, Client::Cli);
    assert_eq!(gate.scope(), Scope::Off);
    assert_eq!(refused(gate.admit(Scope::ReadMetadata)).0, Failure::Scope);
    drop((window, background));
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// What a program that isn't Picacho's own asks is `Client::Other`'s,
/// whatever it says: refused where the policy turns either client off,
/// and recorded as such.
#[test]
fn another_program_cant_say_it_is_picachos_command_line() {
    let claims_cli = Asked::new(Request::Unread { account: None });
    let claims_mcp = Asked {
        client: Client::Mcp,
        ..Asked::new(Request::Unread { account: None })
    };
    assert_eq!(from_peer(claims_mcp.clone(), true).client, Client::Mcp);
    assert_eq!(from_peer(claims_cli.clone(), false).client, Client::Other);
    assert_eq!(from_peer(claims_mcp, false).client, Client::Other);
    let (store, dir) = temp_store();
    set_scope(&store, Scope::ReadBody);
    let host = Noting::new(store);
    let _policy = crate::manage::policy::testing::set(Policy {
        disable_mcp: true,
        ..Policy::default()
    });
    // The command line itself is still answered; a program saying it's
    // the command line isn't.
    assert!(matches!(
        answer(&host, claims_cli.clone()),
        Reply::Unread(_)
    ));
    let reply = answer(&host, from_peer(claims_cli, false));
    assert!(
        matches!(&reply, Reply::Failed { error: Failure::Policy, detail } if detail == "DisableMcp"),
        "{reply:?}"
    );
    drop(host);
    // Noted as another program's, whatever it said.
    let noted = crate::sys::temp_dir().join(format!("picacho-noted-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&noted).unwrap();
    let busy = Reply::failed(Failure::Busy, "");
    note_refused_json(&noted, &write(&Asked::new(Request::Lock {})), &busy, false);
    note_unreadable(&noted, Some(r#"{"client":"cli"}"#), &busy, false);
    let entries: Vec<AuditEntry> = crate::sys::fs::read_to_string(noted.join(PENDING_FILE))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(entries.len(), 2);
    assert!(
        entries.iter().all(|e| e.client == Client::Other),
        "{entries:?}"
    );
    let _ = crate::sys::fs::remove_dir_all(&noted);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
