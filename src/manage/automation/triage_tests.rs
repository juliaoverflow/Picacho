//! Mail triaged by programs: marked, moved, archived, trashed and snoozed
//! a batch at a time through the backend, kept to the gate, planned by a
//! dry run, and put back by the undo token each answer gives.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// The process answering: a backend over a store of its own, noting which
/// accounts' mail it was told changed.
struct Agent {
    backend: Backend,
    changed: Mutex<Vec<String>>,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-triage-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        Self {
            backend: Backend::new(store),
            changed: Mutex::new(Vec::new()),
            dir,
        }
    }

    fn ask(&self, request: Request) -> Reply {
        answer(self, Asked::new(request))
    }

    fn dry(&self, request: Request) -> Reply {
        answer(
            self,
            Asked {
                dry_run: true,
                ..Asked::new(request)
            },
        )
    }

    fn row(&self, id: &str) -> Mail {
        self.store().message(id).unwrap().unwrap()
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

impl Host for Agent {
    fn store(&self) -> &Store {
        &self.backend.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, _: Option<Vec<String>>) -> Reply {
        Reply::Synced { accounts: vec![] }
    }
    fn open(&self, _: String) -> bool {
        false
    }
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    fn mail_changed(&self, accounts: &[String]) {
        self.changed.lock().unwrap().extend_from_slice(accounts);
    }
}

/// A POP3 account: its mail is changed on this computer alone, so no
/// server is needed.
fn pop3(email: &str) -> Account {
    let mut a = Account::new(Provider::Pop3);
    a.email = email.into();
    a.name = email.into();
    a
}

fn mail(a: &Account, id: &str, folder: Folder, unread: bool) -> Mail {
    Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder,
        from: "bo@example.org".into(),
        sender: "Bo".into(),
        subject: format!("Message {id}"),
        message_id: format!("<{id}@example.org>"),
        unread,
        date: 1_700_000_000,
        ..Mail::default()
    }
}

/// An agent with Ana's POP3 account and `mails` (id, folder, unread).
fn with_mail(mails: &[(&str, Folder, bool)]) -> (Agent, Account) {
    let agent = Agent::new();
    let ana = pop3("ana@example.org");
    agent.store().save_account(&ana).unwrap();
    let rows: Vec<Mail> = mails
        .iter()
        .map(|(id, folder, unread)| mail(&ana, id, *folder, *unread))
        .collect();
    agent.store().save_messages(&rows).unwrap();
    (agent, ana)
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn triaged(reply: Reply) -> Triaged {
    match reply.triaged() {
        Some(t) => t.clone(),
        None => panic!("triaged: {reply:?}"),
    }
}

fn failed(reply: Reply) -> (Failure, String) {
    match reply {
        Reply::Failed { error, detail } => (error, detail),
        other => panic!("refused: {other:?}"),
    }
}

fn affected_ids(t: &Triaged) -> Vec<&str> {
    t.affected.iter().map(|m| m.id.as_str()).collect()
}

fn undo(token: &str) -> Request {
    Request::MessageUndo(UndoRequest {
        token: token.into(),
    })
}

#[test]
fn marks_are_done_once_and_put_back() {
    let (agent, ana) = with_mail(&[
        ("m1", Folder::Inbox, true),
        ("m2", Folder::Inbox, true),
        ("m3", Folder::Inbox, false),
    ]);
    let reply = agent.ask(Request::MessageMark(MarkRequest {
        ids: ids(&["m3", "m1", "m2", "m1"]),
        read: Some(true),
        starred: None,
    }));
    assert!(matches!(reply, Reply::Marked(_)), "{reply:?}");
    let t = triaged(reply);
    // In the order asked for, each once, as they were before.
    assert_eq!(affected_ids(&t), ["m1", "m2"]);
    assert!(t.affected.iter().all(|m| m.unread && m.mailbox == "inbox"));
    assert_eq!(t.unchanged, ["m3"]);
    assert!(t.failed.is_empty() && t.to.is_none() && t.until.is_none());
    let token = t.undo.expect("an undo token").token;
    assert!(undo_token_ok(&token));
    assert!(!agent.row("m1").unread && !agent.row("m2").unread);
    assert_eq!(*agent.changed.lock().unwrap(), vec![ana.id.clone()]);
    // Put back: unread again, the one already read left alone.
    let back = triaged(agent.ask(undo(&token)));
    assert_eq!(affected_ids(&back), ["m1", "m2"]);
    assert!(back.undo.is_none());
    assert!(agent.row("m1").unread && agent.row("m2").unread);
    assert!(!agent.row("m3").unread);
    // Once.
    assert_eq!(
        failed(agent.ask(undo(&token))),
        (Failure::BadRequest, "token".into())
    );
    // Read and starred at once; undone, each mark as it was.
    let t = triaged(agent.ask(Request::MessageMark(MarkRequest {
        ids: ids(&["m1", "m3"]),
        read: Some(true),
        starred: Some(true),
    })));
    assert_eq!(affected_ids(&t), ["m1", "m3"]);
    assert!(t.unchanged.is_empty());
    assert!(agent.row("m1").starred && !agent.row("m1").unread);
    assert!(agent.row("m3").starred);
    triaged(agent.ask(undo(&t.undo.unwrap().token)));
    assert!(agent.row("m1").unread && !agent.row("m1").starred);
    assert!(!agent.row("m3").unread && !agent.row("m3").starred);
    // Nothing to do: no token.
    let t = triaged(agent.ask(Request::MessageMark(MarkRequest {
        ids: ids(&["m3"]),
        read: Some(true),
        starred: Some(false),
    })));
    assert!(t.affected.is_empty() && t.undo.is_none());
    assert_eq!(t.unchanged, ["m3"]);
}

#[test]
fn moves_archives_and_trash_are_put_back() {
    let (agent, _) = with_mail(&[
        ("m1", Folder::Inbox, true),
        ("m2", Folder::Inbox, false),
        ("m3", Folder::Trash, false),
    ]);
    let archived = triaged(agent.ask(Request::MessageArchive(MessagesRequest {
        ids: ids(&["m1"]),
    })));
    assert_eq!(affected_ids(&archived), ["m1"]);
    assert_eq!(archived.to.as_deref(), Some("archive"));
    assert_eq!(agent.row("m1").folder, Folder::Archive);
    // Trash is a folder: what's there already stays, never deleted.
    let trashed = triaged(agent.ask(Request::MessageTrash(MessagesRequest {
        ids: ids(&["m2", "m3"]),
    })));
    assert!(matches!(
        agent.ask(Request::MessageTrash(MessagesRequest { ids: ids(&["m3"]) })),
        Reply::Trashed(_)
    ));
    assert_eq!(affected_ids(&trashed), ["m2"]);
    assert_eq!(trashed.unchanged, ["m3"]);
    assert_eq!(trashed.to.as_deref(), Some("trash"));
    assert_eq!(agent.row("m2").folder, Folder::Trash);
    assert!(agent.store().message("m3").unwrap().is_some());
    // Each put back where it was.
    triaged(agent.ask(undo(&archived.undo.unwrap().token)));
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
    triaged(agent.ask(undo(&trashed.undo.unwrap().token)));
    assert_eq!(agent.row("m2").folder, Folder::Inbox);
    assert_eq!(agent.row("m3").folder, Folder::Trash);
    // Moved by key; the folder it's in already is no move.
    let moved = triaged(agent.ask(Request::MessageMove(MoveRequest {
        ids: ids(&["m1", "m3"]),
        to: "Junk".into(),
    })));
    assert_eq!(affected_ids(&moved), ["m1", "m3"]);
    assert_eq!(moved.to.as_deref(), Some("junk"));
    assert_eq!(agent.row("m1").folder, Folder::Junk);
    let again = triaged(agent.ask(Request::MessageMove(MoveRequest {
        ids: ids(&["m1"]),
        to: "spam".into(),
    })));
    assert_eq!(again.unchanged, ["m1"]);
    assert!(again.undo.is_none());
    triaged(agent.ask(undo(&moved.undo.unwrap().token)));
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
    assert_eq!(agent.row("m3").folder, Folder::Trash);
}

#[test]
fn mail_goes_only_where_it_can() {
    let (agent, ana) = with_mail(&[("m1", Folder::Inbox, true)]);
    let to = |to: &str| {
        agent.ask(Request::MessageMove(MoveRequest {
            ids: ids(&["m1"]),
            to: to.into(),
        }))
    };
    // Not where triage puts mail, nor a folder the account can't have.
    for folder in ["sent", "drafts", "starred", "all", "remote:Bills", "Bills"] {
        assert_eq!(
            failed(to(folder)),
            (Failure::BadRequest, "to".into()),
            "{folder}"
        );
    }
    // Nor a folder kept from programs.
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_mailbox(&ana.id, "archive", true);
    settings.save(agent.store()).unwrap();
    assert_eq!(failed(to("archive")), (Failure::Scope, "archive".into()));
    assert_eq!(
        failed(agent.ask(Request::MessageArchive(MessagesRequest {
            ids: ids(&["m1"])
        }))),
        (Failure::Scope, "archive".into())
    );
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
    assert!(agent.changed.lock().unwrap().is_empty());
}

#[test]
fn every_message_must_be_one_programs_may_read() {
    let (agent, ana) = with_mail(&[("m1", Folder::Inbox, true), ("m2", Folder::Junk, true)]);
    let home = pop3("ana@home.example");
    agent.store().save_account(&home).unwrap();
    agent
        .store()
        .save_messages(&[mail(&home, "h1", Folder::Inbox, true)])
        .unwrap();
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_mailbox(&ana.id, "junk", true);
    settings.set_account(&home.id, false, &[ana.id.clone(), home.id.clone()]);
    settings.save(agent.store()).unwrap();
    let read = |list: &[&str]| {
        agent.ask(Request::MessageMark(MarkRequest {
            ids: ids(list),
            read: Some(true),
            starred: None,
        }))
    };
    // Nothing is done unless every one is: the first that isn't is named.
    for (list, missing) in [
        (&["m1", "m2"][..], "m2"),
        (&["m1", "h1"][..], "h1"),
        (&["m1", "gone"][..], "gone"),
    ] {
        assert_eq!(failed(read(list)), (Failure::NoSuchMessage, missing.into()));
    }
    assert!(agent.row("m1").unread && agent.row("m2").unread);
    assert!(agent.row("h1").unread);
    // Below Read and draft: refused before anything is looked at.
    let mut settings = AutomationSettings::load(agent.store());
    settings.scope = Some(Scope::ReadBody);
    settings.save(agent.store()).unwrap();
    for request in [
        Request::MessageMark(MarkRequest {
            ids: ids(&["m1"]),
            read: Some(true),
            starred: None,
        }),
        Request::MessageMove(MoveRequest {
            ids: ids(&["m1"]),
            to: "trash".into(),
        }),
        Request::MessageArchive(MessagesRequest { ids: ids(&["m1"]) }),
        Request::MessageTrash(MessagesRequest { ids: ids(&["m1"]) }),
        Request::MessageSnooze(SnoozeRequest {
            ids: ids(&["m1"]),
            until: chrono::Utc::now().timestamp() + 3600,
        }),
        undo("abc"),
    ] {
        assert_eq!(
            failed(agent.ask(request)),
            (Failure::Scope, "triage_and_drafts".into())
        );
    }
    assert!(agent.row("m1").unread);
}

#[test]
fn a_dry_run_plans_and_does_nothing() {
    let (agent, _) = with_mail(&[("m1", Folder::Inbox, true), ("m2", Folder::Archive, false)]);
    let request = Request::MessageArchive(MessagesRequest {
        ids: ids(&["m1", "m2"]),
    });
    let Reply::DryRun {
        request: asked,
        plan,
        ..
    } = agent.dry(request.clone())
    else {
        panic!("a plan");
    };
    assert_eq!(*asked, request);
    let plan = plan.expect("what it would come to");
    assert_eq!(affected_ids(&plan), ["m1"]);
    assert_eq!(plan.unchanged, ["m2"]);
    assert_eq!(plan.to.as_deref(), Some("archive"));
    assert!(plan.undo.is_none());
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
    assert!(agent.changed.lock().unwrap().is_empty());
    // Checked as doing it would be.
    assert_eq!(
        failed(agent.dry(Request::MessageArchive(MessagesRequest {
            ids: ids(&["gone"])
        })))
        .0,
        Failure::NoSuchMessage
    );
    // An undo's plan: what it would put back, the token kept.
    let token = triaged(agent.ask(request)).undo.unwrap().token;
    let Reply::DryRun { plan, .. } = agent.dry(undo(&token)) else {
        panic!("a plan");
    };
    assert_eq!(affected_ids(&plan.unwrap()), ["m1"]);
    assert_eq!(agent.row("m1").folder, Folder::Archive);
    assert_eq!(failed(agent.dry(undo("nothing"))).0, Failure::BadRequest);
    triaged(agent.ask(undo(&token)));
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
}

#[test]
fn snoozing_is_checked_before_anything_is_done() {
    let (agent, _) = with_mail(&[("m1", Folder::Inbox, true)]);
    let snooze = |until: i64| {
        Request::MessageSnooze(SnoozeRequest {
            ids: ids(&["m1"]),
            until,
        })
    };
    let now = chrono::Utc::now().timestamp();
    // A time that has passed, or too far ahead.
    for until in [now - 10, now + MAX_SNOOZE_AHEAD + 60] {
        assert_eq!(
            failed(agent.ask(snooze(until))),
            (Failure::BadRequest, "until".into())
        );
    }
    // POP3 keeps no mail on a server to snooze.
    let (error, detail) = failed(agent.ask(snooze(now + 3600)));
    assert_eq!(error, Failure::BadRequest);
    assert!(!detail.is_empty() && detail != "until");
    assert_eq!(failed(agent.dry(snooze(now + 3600))).0, Failure::BadRequest);
    assert!(agent.row("m1").unread);
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
    // A message without a Message-ID can't be found again to wake it.
    let imap = {
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@imap.example".into();
        a
    };
    agent.store().save_account(&imap).unwrap();
    let mut bare = mail(&imap, "i1", Folder::Inbox, true);
    bare.message_id.clear();
    agent.store().save_messages(&[bare]).unwrap();
    let (error, detail) = failed(agent.ask(Request::MessageSnooze(SnoozeRequest {
        ids: ids(&["i1"]),
        until: now + 3600,
    })));
    assert_eq!(error, Failure::BadRequest);
    assert!(!detail.is_empty());
}

#[test]
fn requests_are_checked() {
    let checked = |request: Request| request.checked();
    let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what));
    let mark = |ids: Vec<String>| {
        Request::MessageMark(MarkRequest {
            ids,
            read: Some(false),
            starred: None,
        })
    };
    assert_eq!(checked(mark(Vec::new())), bad("ids"));
    assert_eq!(
        checked(mark(vec!["m".into(); MAX_TRIAGE_IDS + 1])),
        bad("ids")
    );
    assert_eq!(checked(mark(ids(&["m1", "  "]))), bad("ids"));
    assert_eq!(checked(mark(ids(&["m1\nm2"]))), bad("ids"));
    assert_eq!(
        checked(mark(vec!["x".repeat(MAX_MESSAGE_ID + 1)])),
        bad("ids")
    );
    // Trimmed, each once, in order.
    let Ok(Request::MessageMark(m)) = checked(mark(ids(&[" m2 ", "m1", "m2"]))) else {
        panic!("a mark");
    };
    assert_eq!(m.ids, ["m2", "m1"]);
    assert!(checked(mark(vec!["m".into(); MAX_TRIAGE_IDS])).is_ok());
    assert_eq!(
        checked(Request::MessageMark(MarkRequest {
            ids: ids(&["m1"]),
            read: None,
            starred: None,
        })),
        bad("read")
    );
    for to in ["", "  ", "a\tb", "a\nb"] {
        assert_eq!(
            checked(Request::MessageMove(MoveRequest {
                ids: ids(&["m1"]),
                to: to.into(),
            })),
            bad("to")
        );
    }
    assert_eq!(
        checked(Request::MessageMove(MoveRequest {
            ids: ids(&["m1"]),
            to: "f".repeat(MAX_FOLDER_NAME + 1),
        })),
        bad("to")
    );
    for token in [
        "",
        "has space",
        "dots.are.out",
        &"t".repeat(MAX_UNDO_TOKEN + 1),
    ] {
        assert_eq!(checked(undo(token)), bad("token"), "{token}");
    }
    assert!(checked(undo(" abc-DEF_123 ")).is_ok());
    let now = chrono::Utc::now().timestamp();
    assert!(snooze_time_ok(now + 1, now));
    assert!(snooze_time_ok(now + MAX_SNOOZE_AHEAD, now));
    assert!(!snooze_time_ok(now, now));
    assert!(!snooze_time_ok(now + MAX_SNOOZE_AHEAD + 1, now));
    assert!(!snooze_time_ok(i64::MIN, now));
    // A request with more than it takes isn't one.
    for json in [
        r#"{"v":1,"request":{"command":"message_trash","ids":["m1"],"forever":true}}"#,
        r#"{"v":1,"request":{"command":"message_delete","ids":["m1"]}}"#,
        r#"{"v":1,"request":{"command":"message_mark","ids":"m1","read":true}}"#,
    ] {
        assert!(
            matches!(
                parse(json),
                Err(Reply::Failed {
                    error: Failure::BadRequest,
                    ..
                })
            ),
            "{json}"
        );
    }
    assert!(!CAPABILITIES.iter().any(|c| c.contains("delete_forever")));
}

#[test]
fn undo_tokens_expire_and_are_bounded() {
    let agent = Agent::new();
    let store = agent.store();
    store.save_undo("old", 100, 200, "{}").unwrap();
    assert_eq!(store.undo_entry("old", 150).unwrap().as_deref(), Some("{}"));
    assert_eq!(store.undo_entry("old", 200).unwrap(), None);
    // Saving forgets what expired, then the oldest past the bounds.
    store.save_undo("new", 300, 400, "{}").unwrap();
    assert_eq!(store.undo_entry("old", 150).unwrap(), None);
    for n in 0..UNDO_KEPT + 5 {
        store
            .save_undo(&format!("t{n}"), 1_000 + n as i64, 100_000, "{}")
            .unwrap();
    }
    assert_eq!(store.undo_entry("t0", 2_000).unwrap(), None);
    assert!(store.undo_entry("t4", 2_000).unwrap().is_none());
    assert!(store.undo_entry("t5", 2_000).unwrap().is_some());
    let last = format!("t{}", UNDO_KEPT + 4);
    assert!(store.undo_entry(&last, 2_000).unwrap().is_some());
    // Too large together: the oldest go, the newest always stays.
    let big = "x".repeat(UNDO_KEPT_BYTES / 2 + 1);
    store.save_undo("big1", 5_000, 100_000, &big).unwrap();
    store.save_undo("big2", 5_001, 100_000, &big).unwrap();
    assert!(store.undo_entry("big1", 6_000).unwrap().is_none());
    assert!(store.undo_entry("big2", 6_000).unwrap().is_some());
    store.update_undo("big2", "{\"v\":1}").unwrap();
    assert_eq!(
        store.undo_entry("big2", 6_000).unwrap().as_deref(),
        Some("{\"v\":1}")
    );
    store.remove_undo("big2").unwrap();
    assert!(store.undo_entry("big2", 6_000).unwrap().is_none());
    // A token kept for another version, or not JSON, isn't one.
    let (agent, _) = with_mail(&[("m1", Folder::Inbox, true)]);
    let now = chrono::Utc::now().timestamp();
    agent
        .store()
        .save_undo("other", now, now + 60, r#"{"v":99,"steps":[]}"#)
        .unwrap();
    agent
        .store()
        .save_undo("broken", now, now + 60, "not json")
        .unwrap();
    for token in ["other", "broken"] {
        assert_eq!(
            failed(agent.ask(undo(token))),
            (Failure::BadRequest, "token".into())
        );
    }
}

#[test]
fn an_undo_keeps_to_the_gate_as_it_is_now() {
    let (agent, ana) = with_mail(&[("m1", Folder::Inbox, true), ("m2", Folder::Junk, true)]);
    let home = pop3("ana@home.example");
    agent.store().save_account(&home).unwrap();
    agent
        .store()
        .save_messages(&[mail(&home, "h1", Folder::Inbox, true)])
        .unwrap();
    let token = triaged(agent.ask(Request::MessageArchive(MessagesRequest {
        ids: ids(&["m1", "m2", "h1"]),
    })))
    .undo
    .unwrap()
    .token;
    // Ana's Spam since kept from programs: what goes back there waits
    // (failed, the token kept), and the rest goes back.
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_mailbox(&ana.id, "junk", true);
    settings.save(agent.store()).unwrap();
    let Reply::DryRun { plan, .. } = agent.dry(undo(&token)) else {
        panic!("a plan");
    };
    let plan = plan.unwrap();
    assert_eq!(affected_ids(&plan), ["m1", "h1"]);
    assert_eq!(plan.failed.len(), 1);
    assert_eq!(plan.failed[0].ids, ["m2"]);
    assert_eq!(agent.row("m1").folder, Folder::Archive);
    // Home's account turned off for programs too: never said, kept.
    let all = [ana.id.clone(), home.id.clone()];
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_account(&home.id, false, &all);
    settings.save(agent.store()).unwrap();
    let reply = agent.ask(undo(&token));
    assert!(reply.partial(), "{reply:?}");
    let back = triaged(reply);
    assert_eq!(affected_ids(&back), ["m1"]);
    assert_eq!(back.failed.len(), 1);
    assert_eq!(back.failed[0].account, ana.id);
    assert_eq!(back.failed[0].ids, ["m2"]);
    assert!(!back.failed[0].error.is_empty());
    assert!(!back.unchanged.contains(&"h1".to_owned()));
    assert_eq!(agent.row("m1").folder, Folder::Inbox);
    assert_eq!(agent.row("m2").folder, Folder::Archive);
    assert_eq!(agent.row("h1").folder, Folder::Archive);
    // Spam shown again: m2 goes back.
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_mailbox(&ana.id, "junk", false);
    settings.save(agent.store()).unwrap();
    let back = triaged(agent.ask(undo(&token)));
    assert_eq!(affected_ids(&back), ["m2"]);
    assert!(back.failed.is_empty());
    assert_eq!(agent.row("m2").folder, Folder::Junk);
    // Left: only what programs may not see, as a token not kept.
    assert_eq!(
        failed(agent.ask(undo(&token))),
        (Failure::BadRequest, "token".into())
    );
    // Home on again: it goes back too, once.
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_account(&home.id, true, &all);
    settings.save(agent.store()).unwrap();
    assert_eq!(affected_ids(&triaged(agent.ask(undo(&token)))), ["h1"]);
    assert_eq!(agent.row("h1").folder, Folder::Inbox);
    assert_eq!(
        failed(agent.ask(undo(&token))),
        (Failure::BadRequest, "token".into())
    );
}

#[test]
fn triage_is_done_once_for_its_key_and_logged_without_ids() {
    let (agent, _) = with_mail(&[("m1", Folder::Inbox, true)]);
    let key = format!("job-{}", uuid::Uuid::new_v4());
    let keyed = || {
        answer(
            &agent,
            Asked {
                idempotency_key: Some(key.clone()),
                ..Asked::new(Request::MessageArchive(MessagesRequest {
                    ids: ids(&["m1"]),
                }))
            },
        )
    };
    let first = triaged(keyed());
    let again = triaged(keyed());
    assert_eq!(first, again);
    assert_eq!(agent.changed.lock().unwrap().len(), 1);
    let log = agent.store().audit_entries(10).unwrap();
    assert!(
        log.iter()
            .any(|e| e.command == "message_archive" && e.status == "ok")
    );
    assert!(log.iter().all(|e| e.account.is_empty()));
    // Some messages not changed: logged as partial.
    let partial = Reply::Moved(Box::new(Triaged {
        failed: vec![TriageFailure {
            account: "a1".into(),
            ids: ids(&["m1"]),
            error: "offline".into(),
        }],
        ..Triaged::default()
    }));
    assert_eq!(status_of(&partial), "partial");
    assert_eq!(status_of(&Reply::Moved(Box::default())), "ok");
}

#[test]
fn without_a_backend_or_while_locked_nothing_is_done() {
    struct Bare(Store);
    impl Host for Bare {
        fn store(&self) -> &Store {
            &self.0
        }
        fn answerer(&self) -> Answerer {
            Answerer::CommandLine
        }
        fn lock(&self) -> Reply {
            Reply::Locked { was_locked: false }
        }
        fn sync(&self, _: Option<Vec<String>>) -> Reply {
            Reply::Synced { accounts: vec![] }
        }
        fn open(&self, _: String) -> bool {
            false
        }
    }
    let dir = crate::sys::temp_dir().join(format!("picacho-triage-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let bare = Bare(crate::manage::automation::letting_programs(
        Store::open_with_keys(&dir, keys).unwrap(),
    ));
    let ana = pop3("ana@example.org");
    bare.0.save_account(&ana).unwrap();
    bare.0
        .save_messages(&[mail(&ana, "m1", Folder::Inbox, true)])
        .unwrap();
    let archive = Request::MessageArchive(MessagesRequest { ids: ids(&["m1"]) });
    assert_eq!(
        failed(answer(&bare, Asked::new(archive.clone()))).0,
        Failure::Unavailable
    );
    // The lock is process-wide (other tests may unlock it): only a locked
    // Picacho is checked.
    crate::manage::applock::LockSettings {
        passcode: Some(crate::manage::applock::PasscodeHash::new("2468").unwrap()),
        ..Default::default()
    }
    .save(&bare.0)
    .unwrap();
    if crate::manage::applock::locked_now(&bare.0) {
        let reply = answer(&bare, Asked::new(archive));
        if crate::manage::applock::locked_now(&bare.0) {
            assert_eq!(failed(reply).0, Failure::Locked);
        }
    }
    assert_eq!(bare.0.message("m1").unwrap().unwrap().folder, Folder::Inbox);
    drop(bare);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}
