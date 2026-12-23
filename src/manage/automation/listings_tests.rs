//! Status, and the lists of accounts, folders and workspaces: what each
//! says, the gate each keeps to, and their pages.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider, RemoteFolder};
use crate::manage::workspaces::{self, Workspace, Workspaces};
use std::path::PathBuf;

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-listings-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap()),
        dir,
    )
}

fn account(provider: Provider, email: &str, name: &str) -> Account {
    let mut a = Account::new(provider);
    a.email = email.into();
    a.name = name.into();
    a
}

fn unread_in(a: &Account, id: &str, folder: Folder, remote: &str) -> Mail {
    Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder,
        remote_folder: remote.into(),
        subject: "Hi".into(),
        date: 100,
        unread: true,
        ..Mail::default()
    }
}

fn save_settings(store: &Store, change: impl FnOnce(&mut AutomationSettings)) {
    let mut settings = AutomationSettings::load(store);
    change(&mut settings);
    settings.save(store).unwrap();
}

fn status_of(store: &Store) -> StatusReport {
    match status(store, &Gate::load(store, Client::Cli), Answerer::Window) {
        Ok(Reply::Status(report)) => report,
        other => panic!("status: {other:?}"),
    }
}

/// Two accounts with mail: work (IMAP, two unread in the inbox, one in a
/// server folder) and home (Proton, one unread in the inbox).
fn two_accounts(store: &Store) -> (Account, Account) {
    let work = account(Provider::Imap, "ana@work.example", "Work");
    let home = account(Provider::Proton, "ana@home.example", "Home");
    store.save_account(&work).unwrap();
    store.save_account(&home).unwrap();
    store
        .save_messages(&[
            unread_in(&work, "w1", Folder::Inbox, ""),
            unread_in(&work, "w2", Folder::Inbox, ""),
            unread_in(&work, "w3", Folder::Other, "Projects/2024"),
            unread_in(&home, "h1", Folder::Inbox, ""),
        ])
        .unwrap();
    store
        .save_folders(
            &work.id,
            &[
                RemoteFolder {
                    name: "Projects".into(),
                    label: "Projects".into(),
                    depth: 0,
                    ..Default::default()
                },
                RemoteFolder {
                    name: "Projects/2024".into(),
                    label: "2024".into(),
                    depth: 1,
                    ..Default::default()
                },
                RemoteFolder {
                    name: "Private".into(),
                    label: "Private".into(),
                    depth: 0,
                    ..Default::default()
                },
            ],
        )
        .unwrap();
    (work, home)
}

#[test]
fn status_says_how_picacho_is_and_counts_only_where_allowed() {
    let (store, dir) = temp_store();
    let (_work, _home) = two_accounts(&store);
    let report = status_of(&store);
    assert_eq!(report.answered_by, Answerer::Window);
    assert_eq!(report.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(
        (report.protocol, report.schema_version),
        (PROTOCOL, SCHEMA_VERSION)
    );
    assert!(!report.app_lock && !report.locked && !report.paused);
    assert_eq!(report.scope, Scope::TriageAndDrafts);
    assert_eq!(report.blocked_by_policy, None);
    assert_eq!((report.accounts, report.unread), (Some(2), Some(3)));
    assert_eq!(report.workspace, None);
    // Nothing for programs: status still answers, counting nothing.
    save_settings(&store, |s| s.scope = Some(Scope::Off));
    let report = status_of(&store);
    assert_eq!(report.scope, Scope::Off);
    assert_eq!((report.accounts, report.unread), (None, None));
    // Paused: said, and nothing counted whatever the tier.
    save_settings(&store, |s| {
        s.scope = Some(Scope::ReadBody);
        s.paused = true;
    });
    let report = status_of(&store);
    assert!(report.paused);
    assert_eq!(report.accounts, None);
    // An account kept from programs isn't counted.
    save_settings(&store, |s| {
        s.paused = false;
        s.accounts = Some(vec![_work.id.clone()]);
    });
    let report = status_of(&store);
    assert_eq!((report.accounts, report.unread), (Some(1), Some(2)));
    // The policy turning the command line off is named, and asked for
    // through the socket it's answered without a tier.
    let policy = crate::manage::policy::Policy {
        disable_cli_automation: true,
        ..Default::default()
    };
    let gate = Gate::new(
        AutomationSettings::load(&store),
        Scope::ReadBody,
        &policy,
        Client::Cli,
    );
    let Ok(Reply::Status(report)) = status(&store, &gate, Answerer::Background) else {
        panic!("status");
    };
    assert_eq!(
        report.blocked_by_policy.as_deref(),
        Some("DisableCliAutomation")
    );
    assert_eq!(report.accounts, None);
    assert_eq!(report.answered_by, Answerer::Background);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn accounts_are_those_programs_see_a_page_at_a_time() {
    let (store, dir) = temp_store();
    let (work, home) = two_accounts(&store);
    let gate = Gate::load(&store, Client::Cli);
    let list = |asked: ListRequest| match accounts(&store, &gate, &asked) {
        Ok(Reply::Accounts {
            accounts,
            total,
            next_cursor,
            has_more,
        }) => (accounts, total, next_cursor, has_more),
        other => panic!("accounts: {other:?}"),
    };
    let (all, total, next, more) = list(ListRequest::default());
    assert_eq!((total, next, more), (2, None, false));
    assert_eq!(all[0].id, work.id);
    assert_eq!(all[0].provider, "imap");
    assert_eq!(all[0].unread, Some(2));
    assert!(all[0].shown && !all[0].zero_access);
    assert_eq!(all[1].provider, "proton");
    assert!(all[1].zero_access, "Proton's mail stays in memory");
    // A page of one, then the next by its cursor.
    let (first, _, next, more) = list(ListRequest {
        limit: 1,
        ..ListRequest::default()
    });
    assert!(more);
    assert_eq!(first[0].id, work.id);
    let (second, _, next, more) = list(ListRequest {
        limit: 1,
        cursor: next,
        ..ListRequest::default()
    });
    assert_eq!(
        (second[0].id.as_str(), next, more),
        (home.id.as_str(), None, false)
    );
    // By offset; past the end, nothing.
    let (page, _, _, _) = list(ListRequest {
        offset: Some(1),
        ..ListRequest::default()
    });
    assert_eq!(page[0].id, home.id);
    let (page, total, _, more) = list(ListRequest {
        offset: Some(9),
        ..ListRequest::default()
    });
    assert!(page.is_empty() && !more);
    assert_eq!(total, 2);
    // Another list's cursor isn't this one's.
    let folders_cursor = paging::cursor_at("folders", &FoldersRequest::default().fingerprint(), 1);
    assert_eq!(
        accounts(
            &store,
            &gate,
            &ListRequest {
                cursor: Some(folders_cursor),
                ..ListRequest::default()
            }
        ),
        Err(Reply::failed(Failure::BadRequest, "cursor"))
    );
    // An account turned off for programs isn't listed; an inbox kept from
    // them isn't counted.
    save_settings(&store, |s| {
        s.accounts = Some(vec![work.id.clone()]);
        s.set_mailbox(&work.id, "inbox", true);
    });
    let gate = Gate::load(&store, Client::Cli);
    let Ok(Reply::Accounts {
        accounts: seen,
        total,
        ..
    }) = accounts(&store, &gate, &ListRequest::default())
    else {
        panic!("accounts");
    };
    assert_eq!(total, 1);
    assert_eq!(seen[0].id, work.id);
    assert_eq!(seen[0].unread, None);
    // Below read_metadata, refused as other metadata is.
    save_settings(&store, |s| s.scope = Some(Scope::Off));
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        accounts(&store, &gate, &ListRequest::default()),
        Err(Reply::failed(Failure::Scope, "read_metadata"))
    );
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn folders_leave_out_those_kept_from_programs() {
    let (store, dir) = temp_store();
    let (work, home) = two_accounts(&store);
    save_settings(&store, |s| {
        s.set_mailbox(&work.id, "remote:Private", true);
        s.set_mailbox(&work.id, "trash", true);
    });
    let gate = Gate::load(&store, Client::Cli);
    let list = |asked: FoldersRequest| match folders(&store, &gate, &asked) {
        Ok(Reply::Folders {
            folders,
            total,
            next_cursor,
            has_more,
        }) => (folders, total, next_cursor, has_more),
        other => panic!("folders: {other:?}"),
    };
    let (mine, total, _, more) = list(FoldersRequest {
        account: Some("work".into()),
        ..FoldersRequest::default()
    });
    assert!(!more);
    assert_eq!(total, mine.len());
    let keys: Vec<&str> = mine.iter().map(|f| f.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "inbox",
            "starred",
            "sent",
            "drafts",
            "archive",
            "junk",
            "all",
            "remote:Projects",
            "remote:Projects/2024",
        ]
    );
    let inbox = &mine[0];
    assert_eq!(
        (inbox.kind.as_str(), inbox.unread, inbox.is_virtual),
        ("inbox", Some(2), false)
    );
    let starred = &mine[1];
    assert!(starred.is_virtual);
    assert_eq!(starred.unread, None);
    let year = mine.last().unwrap();
    assert_eq!(
        (year.name.as_str(), year.depth, year.kind.as_str()),
        ("2024", 1, "folder")
    );
    assert_eq!(year.unread, Some(1));
    assert_eq!(year.account_email, "ana@work.example");
    // Every account's: home's standard folders after work's.
    let (every, total, _, _) = list(FoldersRequest::default());
    assert_eq!(total, mine.len() + Folder::ALL.len());
    assert!(every[mine.len()..].iter().all(|f| f.account == home.id));
    // A page at a time, a cursor for this very request only.
    let (page, _, next, more) = list(FoldersRequest {
        limit: 4,
        ..FoldersRequest::default()
    });
    assert!(more);
    assert_eq!(page.len(), 4);
    let (after, _, _, _) = list(FoldersRequest {
        limit: 4,
        cursor: next.clone(),
        ..FoldersRequest::default()
    });
    assert_eq!(after[0].key, every[4].key);
    assert_eq!(
        folders(
            &store,
            &gate,
            &FoldersRequest {
                account: Some("home".into()),
                cursor: next,
                ..FoldersRequest::default()
            }
        ),
        Err(Reply::failed(Failure::BadRequest, "cursor"))
    );
    // An account programs don't see is as one that isn't there.
    save_settings(&store, |s| s.accounts = Some(vec![work.id.clone()]));
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        folders(
            &store,
            &gate,
            &FoldersRequest {
                account: Some("home".into()),
                ..FoldersRequest::default()
            }
        ),
        Err(Reply::failed(Failure::NoSuchAccount, "home"))
    );
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn workspaces_name_only_accounts_programs_see() {
    let (store, dir) = temp_store();
    let (work, home) = two_accounts(&store);
    let mut office = Workspace::new("Office", 1);
    office.accounts = Some([work.id.clone()].into_iter().collect());
    let mut weekend = Workspace::new("Weekend\u{1b}[2J", 2);
    weekend.accounts = Some([home.id.clone()].into_iter().collect());
    weekend.schedule = vec![Default::default()];
    let everything = Workspace::new("Everything", 3);
    let saved = Workspaces {
        chosen: Some(office.id.clone()),
        chosen_at: chrono::Utc::now().timestamp(),
        follow_schedule: false,
        list: vec![office.clone(), weekend.clone(), everything.clone()],
    };
    store
        .set_preference(
            workspaces::PREFERENCE,
            &serde_json::to_string(&saved).unwrap(),
        )
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    let Ok(Reply::Workspaces {
        workspaces: listed,
        total,
        has_more,
        ..
    }) = workspaces(&store, &gate, &ListRequest::default())
    else {
        panic!("workspaces");
    };
    assert_eq!((total, has_more), (3, false));
    assert_eq!(listed[0].name, "Office");
    assert!(listed[0].current && !listed[0].all_accounts && !listed[0].scheduled);
    assert_eq!(listed[0].accounts, vec![work.id.clone()]);
    assert_eq!(listed[1].name, "Weekend [2J", "cleaned");
    assert!(listed[1].scheduled && !listed[1].current);
    assert!(listed[2].all_accounts);
    assert_eq!(listed[2].accounts, vec![work.id.clone(), home.id.clone()]);
    // The workspace on is the status's too.
    assert_eq!(status_of(&store).workspace.as_deref(), Some("Office"));
    // An account programs don't see isn't named.
    save_settings(&store, |s| s.accounts = Some(vec![work.id.clone()]));
    let gate = Gate::load(&store, Client::Cli);
    let Ok(Reply::Workspaces {
        workspaces: listed, ..
    }) = workspaces(&store, &gate, &ListRequest::default())
    else {
        panic!("workspaces");
    };
    assert!(listed[1].accounts.is_empty());
    assert_eq!(listed[2].accounts, vec![work.id.clone()]);
    // A page of two, then the last.
    let Ok(Reply::Workspaces {
        workspaces: page,
        next_cursor,
        has_more,
        ..
    }) = workspaces(
        &store,
        &gate,
        &ListRequest {
            limit: 2,
            ..ListRequest::default()
        },
    )
    else {
        panic!("workspaces");
    };
    assert_eq!((page.len(), has_more), (2, true));
    let Ok(Reply::Workspaces {
        workspaces: rest,
        has_more,
        ..
    }) = workspaces(
        &store,
        &gate,
        &ListRequest {
            limit: 2,
            cursor: next_cursor,
            ..ListRequest::default()
        },
    )
    else {
        panic!("workspaces");
    };
    assert_eq!((rest.len(), has_more), (1, false));
    assert_eq!(rest[0].name, "Everything");
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// A host answering only what needs the store.
struct StoreOnly(Store);

impl Host for StoreOnly {
    fn store(&self) -> &Store {
        &self.0
    }
    fn answerer(&self) -> Answerer {
        Answerer::Background
    }
    fn lock(&self) -> Reply {
        unreachable!("not asked")
    }
    fn sync(&self, _ids: Option<Vec<String>>) -> Reply {
        unreachable!("not asked")
    }
    fn open(&self, _request: String) -> bool {
        unreachable!("not asked")
    }
}

#[test]
fn listings_are_answered_through_the_socket_and_logged() {
    let (store, dir) = temp_store();
    two_accounts(&store);
    let host = StoreOnly(store);
    let ask = |request: Request| answer(&host, parse(&write(&Asked::new(request))).unwrap());
    let Reply::Status(report) = ask(Request::Status {}) else {
        panic!("status");
    };
    assert_eq!(report.answered_by, Answerer::Background);
    assert!(matches!(
        ask(Request::Accounts(ListRequest::default())),
        Reply::Accounts { total: 2, .. }
    ));
    assert!(matches!(
        ask(Request::Folders(FoldersRequest {
            account: Some("home".into()),
            ..FoldersRequest::default()
        })),
        Reply::Folders { total: 8, .. }
    ));
    assert!(matches!(
        ask(Request::Workspaces(ListRequest::default())),
        Reply::Workspaces { total: 0, .. }
    ));
    // A dry run looks the account up, as doing it would.
    let dry = Asked {
        dry_run: true,
        ..Asked::new(Request::Folders(FoldersRequest {
            account: Some("nobody".into()),
            ..FoldersRequest::default()
        }))
    };
    assert_eq!(
        answer(&host, dry),
        Reply::failed(Failure::NoSuchAccount, "nobody")
    );
    // Paused: status still answers; the lists are refused.
    save_settings(&host.0, |s| s.paused = true);
    assert!(matches!(ask(Request::Status {}), Reply::Status(_)));
    assert_eq!(
        ask(Request::Accounts(ListRequest::default())),
        Reply::failed(Failure::Paused, "")
    );
    let log = audit_log(&host.0, 10).unwrap();
    let commands: Vec<&str> = log.iter().map(|e| e.command.as_str()).collect();
    for command in ["status", "accounts", "folders", "workspaces"] {
        assert!(
            commands.contains(&command),
            "{command} logged: {commands:?}"
        );
    }
    let folders_entry = log.iter().find(|e| e.command == "folders").unwrap();
    assert_eq!(folders_entry.account, "nobody");
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
