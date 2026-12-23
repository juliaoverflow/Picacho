//! Drafts written, listed, changed, deleted and handed to the person by
//! programs: through the backend, never sent, kept to the gate, and never
//! touching what the person has before them.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider, RemoteDraft};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// The process answering: a backend over a store of its own, with what a
/// window would say of drafts.
struct Agent {
    backend: Backend,
    /// The drafts before the person; `None` as a window that didn't say.
    in_use: Mutex<Option<HashSet<String>>>,
    opened: Mutex<Vec<String>>,
    changed: Mutex<Vec<String>>,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-drafts-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        Self {
            backend: Backend::new(store),
            in_use: Mutex::new(Some(HashSet::new())),
            opened: Mutex::new(Vec::new()),
            changed: Mutex::new(Vec::new()),
            dir,
        }
    }

    fn ask(&self, request: Request) -> Reply {
        answer(self, Asked::new(request))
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
    fn open(&self, request: String) -> bool {
        self.opened.lock().unwrap().push(request);
        true
    }
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    fn drafts_in_use(&self) -> Option<HashSet<String>> {
        self.in_use.lock().unwrap().clone()
    }
    fn drafts_changed(&self, account: &str) {
        self.changed.lock().unwrap().push(account.to_owned());
    }
}

fn account(provider: Provider, email: &str) -> Account {
    let mut a = Account::new(provider);
    a.email = email.into();
    a.name = email.into();
    a
}

fn created(reply: Reply) -> DraftInfo {
    match reply {
        Reply::DraftCreated { draft } | Reply::DraftUpdated { draft } => *draft,
        other => panic!("a draft: {other:?}"),
    }
}

fn failed(reply: Reply) -> (Failure, String) {
    match reply {
        Reply::Failed { error, detail } => (error, detail),
        other => panic!("refused: {other:?}"),
    }
}

/// Bo's message to Ana and Cy (Dee in Cc), in Ana's inbox.
fn bos_message(a: &Account) -> Mail {
    let mut m = Mail {
        id: "m1".into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "bo@example.org".into(),
        sender: "Bo".into(),
        to: "Ana <ana@work.example>, Cy <cy@example.org>".into(),
        subject: "Quarterly report".into(),
        message_id: "<m1@example.org>".into(),
        body: "Could you look at the numbers?\n> earlier".into(),
        date: 1_700_000_000,
        ..Mail::default()
    };
    m.set_cc("Dee <dee@example.org>");
    m
}

#[test]
fn a_new_draft_is_saved_and_never_sent() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let draft = created(agent.ask(Request::DraftCreate(DraftCreate {
        from: Some("ana@work.example".into()),
        to: vec!["  ".into(), "Bo <bo@example.org>".into()],
        subject: Some("Notes".into()),
        body: "Hi Bo,\n\nThe notes.".into(),
        ..DraftCreate::default()
    })));
    assert_eq!(draft.account, ana.id);
    assert_eq!(draft.account_email, "ana@work.example");
    assert_eq!(draft.from, "ana@work.example");
    assert_eq!(draft.to, "Bo <bo@example.org>");
    assert_eq!(draft.subject, "Notes");
    assert_eq!(draft.body.as_deref(), Some("Hi Bo,\n\nThe notes."));
    assert_eq!(draft.preview, "Hi Bo, The notes.");
    assert_eq!(draft.state, DraftState::Editable);
    assert_eq!(draft.body_status, BodyStatus::Ok);
    assert!(!draft.untrusted_content && draft.replying_to.is_none());
    assert_eq!(
        draft_of_link(&draft.link),
        Some((ana.id.clone(), draft.id.clone()))
    );
    // Saved in Drafts, with nothing that would send it.
    let saved = agent.store().draft(&draft.id).unwrap().unwrap();
    assert!(saved.send_at.is_none() && saved.outbox.is_none());
    assert!(!saved.formatted);
    assert_eq!(*agent.changed.lock().unwrap(), vec![ana.id.clone()]);
    // No window was asked for.
    assert!(agent.opened.lock().unwrap().is_empty());
    // A request that would send it isn't one.
    for sending in [
        r#"{"v":1,"request":{"command":"draft_create","body":"x","send":true}}"#,
        r#"{"v":1,"request":{"command":"draft_create","send_at":1}}"#,
        r#"{"v":1,"request":{"command":"draft_update","id":"d","send_at":1}}"#,
        r#"{"v":1,"request":{"command":"draft_send","id":"d"}}"#,
    ] {
        assert!(
            matches!(
                parse(sending),
                Err(Reply::Failed {
                    error: Failure::BadRequest,
                    ..
                })
            ),
            "{sending}"
        );
    }
    assert!(!CAPABILITIES.iter().any(|c| c.contains("send")));
}

#[test]
fn a_reply_starts_as_reply_and_reply_all_do() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    agent.store().save_messages(&[bos_message(&ana)]).unwrap();
    let reply = created(agent.ask(Request::DraftCreate(DraftCreate {
        reply_to: Some("m1".into()),
        to: vec!["BO@example.org".into(), "eve@example.org".into()],
        body: "Yes, tomorrow.".into(),
        ..DraftCreate::default()
    })));
    assert_eq!(reply.account, ana.id);
    assert_eq!(reply.subject, "Re: Quarterly report");
    // Bo, once, and the address added.
    assert_eq!(reply.to, "Bo <bo@example.org>, eve@example.org");
    assert_eq!(reply.cc, "");
    assert_eq!(reply.replying_to.as_deref(), Some("m1"));
    assert!(reply.untrusted_content);
    let body = reply.body.unwrap();
    assert!(body.starts_with("Yes, tomorrow."), "{body}");
    assert!(body.contains("> Could you look at the numbers?"), "{body}");
    assert!(body.contains(">> earlier"), "{body}");
    let saved = agent.store().draft(&reply.id).unwrap().unwrap();
    assert_eq!(saved.reply_id, "<m1@example.org>");
    assert_eq!(saved.references, "<m1@example.org>");
    assert_eq!(saved.original, "m1");
    assert!(!saved.forwarding);
    // Reply All: everyone else it went to, never Ana herself.
    let all = created(agent.ask(Request::DraftCreate(DraftCreate {
        reply_to: Some("m1".into()),
        reply_all: true,
        ..DraftCreate::default()
    })));
    assert_eq!(all.to, "Bo <bo@example.org>");
    assert_eq!(all.cc, "Cy <cy@example.org>, Dee <dee@example.org>");
    // A reply goes from the account it came to; Reply All needs a message.
    let other = account(Provider::Imap, "ana@home.example");
    agent.store().save_account(&other).unwrap();
    assert_eq!(
        failed(agent.ask(Request::DraftCreate(DraftCreate {
            from: Some("ana@home.example".into()),
            reply_to: Some("m1".into()),
            ..DraftCreate::default()
        }))),
        (Failure::BadRequest, "from".into())
    );
    assert_eq!(
        failed(agent.ask(Request::DraftCreate(DraftCreate {
            reply_all: true,
            ..DraftCreate::default()
        }))),
        (Failure::BadRequest, "reply_all".into())
    );
    assert_eq!(
        failed(agent.ask(Request::DraftCreate(DraftCreate {
            reply_to: Some("nowhere".into()),
            ..DraftCreate::default()
        }))),
        (Failure::NoSuchMessage, "nowhere".into())
    );
}

#[test]
fn replies_keep_to_the_gate_and_never_quote_mail_kept_in_memory() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    let proton = account(Provider::Proton, "ana@proton.example");
    agent.store().save_account(&ana).unwrap();
    agent.store().save_account(&proton).unwrap();
    let mut private = bos_message(&proton);
    private.id = "p1".into();
    private.body = "The secret plan".into();
    let mut hidden = bos_message(&ana);
    hidden.id = "h1".into();
    hidden.folder = Folder::Other;
    hidden.remote_folder = "Private".into();
    agent
        .store()
        .save_messages(&[bos_message(&ana), private, hidden])
        .unwrap();
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_mailbox(&ana.id, "remote:Private", true);
    settings.save(agent.store()).unwrap();
    // A folder kept from programs: as a message that isn't there.
    assert_eq!(
        failed(agent.ask(Request::DraftCreate(DraftCreate {
            reply_to: Some("h1".into()),
            ..DraftCreate::default()
        }))),
        (Failure::NoSuchMessage, "h1".into())
    );
    // A zero-access mailbox's mail: answered, never quoted, never shown.
    let draft = created(agent.ask(Request::DraftCreate(DraftCreate {
        reply_to: Some("p1".into()),
        body: "Noted.".into(),
        ..DraftCreate::default()
    })));
    assert_eq!(draft.body_status, BodyStatus::KeptInMemory);
    assert_eq!((draft.body, draft.preview.as_str()), (None, ""));
    assert_eq!(draft.subject, "", "nor its subject");
    let saved = agent.store().draft(&draft.id).unwrap().unwrap();
    assert!(!saved.body.contains("secret plan"), "{}", saved.body);
    assert!(saved.body.contains("Noted."));
    // Drafts kept from programs: not written there, nor listed.
    let mut settings = AutomationSettings::load(agent.store());
    settings.set_mailbox(&ana.id, "drafts", true);
    settings.save(agent.store()).unwrap();
    assert_eq!(
        failed(agent.ask(Request::DraftCreate(DraftCreate {
            from: Some(ana.id.clone()),
            ..DraftCreate::default()
        })))
        .0,
        Failure::Scope
    );
    let Reply::Drafts { drafts, total, .. } =
        agent.ask(Request::DraftList(DraftListRequest::default()))
    else {
        panic!("a list");
    };
    assert_eq!((total, drafts.len()), (1, 1));
    assert_eq!(drafts[0].account, proton.id);
}

#[test]
fn drafts_the_person_has_are_theirs() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let write = || {
        created(agent.ask(Request::DraftCreate(DraftCreate {
            to: vec!["bo@example.org".into()],
            body: "First".into(),
            ..DraftCreate::default()
        })))
    };
    let draft = write();
    // Open in the window: neither changed nor deleted.
    agent
        .in_use
        .lock()
        .unwrap()
        .replace(HashSet::from([draft.id.clone()]));
    let update = |id: &str| {
        Request::DraftUpdate(DraftUpdate {
            id: id.into(),
            subject: Some("Changed".into()),
            ..DraftUpdate::default()
        })
    };
    let delete = |id: &str| Request::DraftDelete(DraftRequest { id: id.into() });
    for request in [update(&draft.id), delete(&draft.id)] {
        assert_eq!(
            failed(agent.ask(request)),
            (Failure::DraftInUse, "open".into())
        );
    }
    let Reply::Drafts { drafts, .. } = agent.ask(Request::DraftList(DraftListRequest::default()))
    else {
        panic!("a list");
    };
    assert_eq!(drafts[0].state, DraftState::Open);
    // A window that couldn't say: nothing is changed.
    *agent.in_use.lock().unwrap() = None;
    assert_eq!(failed(agent.ask(update(&draft.id))).0, Failure::Unavailable);
    *agent.in_use.lock().unwrap() = Some(HashSet::new());
    // Scheduled to send: the person's too.
    let mut scheduled = agent.store().draft(&draft.id).unwrap().unwrap();
    scheduled.send_at = Some(4_000_000_000);
    agent.store().save_draft(&scheduled).unwrap();
    assert_eq!(
        failed(agent.ask(update(&draft.id))),
        (Failure::DraftInUse, "scheduled".into())
    );
    // Waiting in Drafts: changed as asked, a formatted one made plain.
    let other = write();
    let mut formatted = agent.store().draft(&other.id).unwrap().unwrap();
    formatted.formatted = true;
    formatted.html = "<p>First</p>".into();
    formatted.remote = Some(RemoteDraft::default());
    agent.store().update_draft(&formatted).unwrap();
    let changed = created(agent.ask(Request::DraftUpdate(DraftUpdate {
        id: other.id.clone(),
        to: Some(vec!["cy@example.org".into(), "dee@example.org".into()]),
        body: Some("Second".into()),
        ..DraftUpdate::default()
    })));
    assert_eq!(changed.to, "cy@example.org, dee@example.org");
    assert_eq!(changed.body.as_deref(), Some("Second"));
    let saved = agent.store().draft(&other.id).unwrap().unwrap();
    assert!(!saved.formatted && saved.html.is_empty());
    assert!(saved.send_at.is_none() && saved.outbox.is_none());
    // An update giving nothing changes nothing.
    let same = created(agent.ask(Request::DraftUpdate(DraftUpdate {
        id: other.id.clone(),
        ..DraftUpdate::default()
    })));
    assert_eq!(same.body.as_deref(), Some("Second"));
    // Deleted here, its server copy queued to go.
    let deleted = agent.ask(delete(&other.id));
    assert_eq!(
        deleted,
        Reply::DraftDeleted {
            id: other.id.clone(),
            account: ana.id.clone()
        }
    );
    assert!(agent.store().draft(&other.id).unwrap().is_none());
    assert!(
        agent
            .store()
            .preference(&format!("draft_removals:{}", ana.id))
            .is_some()
    );
    assert_eq!(
        failed(agent.ask(delete(&other.id))),
        (Failure::NoSuchMessage, other.id.clone())
    );
}

#[test]
fn drafts_need_their_tier() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let mut settings = AutomationSettings::load(agent.store());
    settings.scope = Some(Scope::ReadBody);
    settings.save(agent.store()).unwrap();
    for request in [
        Request::DraftCreate(DraftCreate::default()),
        Request::DraftList(DraftListRequest::default()),
        Request::DraftUpdate(DraftUpdate {
            id: "d".into(),
            ..DraftUpdate::default()
        }),
        Request::DraftDelete(DraftRequest { id: "d".into() }),
        Request::Open(OpenRequest {
            link: draft_link(&ana.id, "d"),
        }),
    ] {
        assert_eq!(
            failed(agent.ask(request)),
            (Failure::Scope, "triage_and_drafts".into())
        );
    }
    assert!(agent.store().drafts(&ana.id).unwrap().is_empty());
    // A process without a backend answers none.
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
    let dir = crate::sys::temp_dir().join(format!("picacho-drafts-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let bare = Bare(crate::manage::automation::letting_programs(
        Store::open_with_keys(&dir, keys).unwrap(),
    ));
    bare.0.save_account(&ana).unwrap();
    assert_eq!(
        failed(answer(
            &bare,
            Asked::new(Request::DraftCreate(DraftCreate::default()))
        ))
        .0,
        Failure::Unavailable
    );
    drop(bare);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn a_draft_is_written_once_for_its_key_and_not_at_all_in_a_dry_run() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let request = Request::DraftCreate(DraftCreate {
        body: "Once".into(),
        ..DraftCreate::default()
    });
    let planned = answer(
        &agent,
        Asked {
            dry_run: true,
            ..Asked::new(request.clone())
        },
    );
    assert!(matches!(planned, Reply::DryRun { .. }), "{planned:?}");
    assert!(agent.store().drafts(&ana.id).unwrap().is_empty());
    let key = format!("job-{}", uuid::Uuid::new_v4());
    let keyed = || {
        answer(
            &agent,
            Asked {
                idempotency_key: Some(key.clone()),
                ..Asked::new(request.clone())
            },
        )
    };
    let first = created(keyed());
    let again = created(keyed());
    assert_eq!(first.id, again.id);
    assert_eq!(agent.store().drafts(&ana.id).unwrap().len(), 1);
    // A dry run of a change looks the draft up, and whether it's free.
    let dry_delete = |id: &str| {
        answer(
            &agent,
            Asked {
                dry_run: true,
                ..Asked::new(Request::DraftDelete(DraftRequest { id: id.into() }))
            },
        )
    };
    assert!(matches!(dry_delete(&first.id), Reply::DryRun { .. }));
    assert_eq!(failed(dry_delete("gone")).0, Failure::NoSuchMessage);
    assert!(agent.store().draft(&first.id).unwrap().is_some());
}

#[test]
fn drafts_come_a_page_at_a_time() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let ids: Vec<String> = (0..3)
        .map(|n| {
            created(agent.ask(Request::DraftCreate(DraftCreate {
                subject: Some(format!("Draft {n}")),
                body: format!("Text {n}"),
                ..DraftCreate::default()
            })))
            .id
        })
        .collect();
    let page = |asked: DraftListRequest| match agent.ask(Request::DraftList(asked)) {
        Reply::Drafts {
            drafts,
            total,
            next_cursor,
            has_more,
        } => (drafts, total, next_cursor, has_more),
        other => panic!("a list: {other:?}"),
    };
    let (first, total, next, more) = page(DraftListRequest {
        limit: 2,
        ..DraftListRequest::default()
    });
    assert_eq!(total, 3);
    assert!(more);
    // Newest first, without their text unless asked.
    assert_eq!(first[0].id, ids[2]);
    assert_eq!(first[1].id, ids[1]);
    assert!(first.iter().all(|d| d.body.is_none()));
    let (rest, _, next, more) = page(DraftListRequest {
        limit: 2,
        cursor: next,
        body: true,
        ..DraftListRequest::default()
    });
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].id, ids[0]);
    assert_eq!(rest[0].body.as_deref(), Some("Text 0"));
    assert!(!more && next.is_none());
    // A cursor is for its own request.
    let (_, _, cursor, _) = page(DraftListRequest {
        limit: 1,
        ..DraftListRequest::default()
    });
    assert_eq!(
        failed(agent.ask(Request::DraftList(DraftListRequest {
            account: Some(ana.id.clone()),
            cursor,
            ..DraftListRequest::default()
        })))
        .0,
        Failure::BadRequest
    );
    assert_eq!(
        failed(agent.ask(Request::DraftList(DraftListRequest {
            account: Some("nobody".into()),
            ..DraftListRequest::default()
        }))),
        (Failure::NoSuchAccount, "nobody".into())
    );
}

#[test]
fn open_hands_a_draft_to_the_window() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let draft = created(agent.ask(Request::DraftCreate(DraftCreate::default())));
    let opened = agent.ask(Request::Open(OpenRequest {
        link: format!("  {}  ", draft.link),
    }));
    assert!(matches!(opened, Reply::Opened { .. }), "{opened:?}");
    assert_eq!(*agent.opened.lock().unwrap(), vec![draft.link.clone()]);
    // Another account's link to it, or a link to no draft here: none.
    let other = account(Provider::Imap, "ana@home.example");
    agent.store().save_account(&other).unwrap();
    for link in [
        draft_link(&other.id, &draft.id),
        draft_link(&ana.id, "gone"),
    ] {
        assert_eq!(
            failed(agent.ask(Request::Open(OpenRequest { link }))).0,
            Failure::NoSuchMessage
        );
    }
    // Only drafts' links.
    for link in [
        crate::manage::system_search::link(&ana.id, "m1"),
        "mailto:bo@example.org".to_owned(),
        format!("{}\nmore", draft.link),
    ] {
        assert_eq!(
            failed(agent.ask(Request::Open(OpenRequest { link }))),
            (Failure::BadRequest, "link".into())
        );
    }
    assert_eq!(agent.opened.lock().unwrap().len(), 1);
}

#[test]
fn what_programs_read_of_a_draft_hides_codes_and_secrets() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let draft = created(agent.ask(Request::DraftCreate(DraftCreate {
        subject: Some("Your sign-in code".into()),
        body: "Your verification code is 482913.\npassword: hunter2hunter2".into(),
        ..DraftCreate::default()
    })));
    let body = draft.body.unwrap();
    assert!(!body.contains("482913"), "{body}");
    assert!(!body.contains("hunter2hunter2"), "{body}");
    assert!(!draft.preview.contains("482913"), "{}", draft.preview);
    // Kept as written: only what programs read is hidden.
    let saved = agent.store().draft(&draft.id).unwrap().unwrap();
    assert!(saved.body.contains("482913"));
}

#[test]
fn a_drafts_files_are_its_own_copies() {
    let agent = Agent::new();
    let ana = account(Provider::Imap, "ana@work.example");
    agent.store().save_account(&ana).unwrap();
    let outside = crate::sys::temp_dir().join(format!("picacho-agent-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&outside).unwrap();
    let (notes, slides) = (outside.join("notes.txt"), outside.join("slides.pdf"));
    crate::sys::fs::write(&notes, b"notes").unwrap();
    crate::sys::fs::write(&slides, b"%PDF").unwrap();
    let draft = created(agent.ask(Request::DraftCreate(DraftCreate {
        attachments: vec![notes.clone()],
        ..DraftCreate::default()
    })));
    assert_eq!(draft.attachments, ["notes.txt"]);
    // The program's file may go: the draft keeps its copy.
    crate::sys::fs::remove_file(&notes).unwrap();
    let saved = agent.store().draft(&draft.id).unwrap().unwrap();
    let first = saved.attachments[0].clone();
    assert!(first.starts_with(&agent.store().path), "{first:?}");
    assert_eq!(crate::sys::fs::read(&first).unwrap(), b"notes");
    // Replaced: the new file copied, the old copy gone.
    let changed = created(agent.ask(Request::DraftUpdate(DraftUpdate {
        id: draft.id.clone(),
        attachments: Some(vec![slides.clone()]),
        ..DraftUpdate::default()
    })));
    assert_eq!(changed.attachments, ["slides.pdf"]);
    let saved = agent.store().draft(&draft.id).unwrap().unwrap();
    assert!(saved.attachments[0].starts_with(&agent.store().path));
    assert!(!first.exists(), "the copy it no longer attaches is removed");
    // Deleted: its copies with it.
    let folder = saved.attachments[0].parent().unwrap().to_owned();
    agent.ask(Request::DraftDelete(DraftRequest {
        id: draft.id.clone(),
    }));
    assert!(!folder.exists());
    let _ = crate::sys::fs::remove_dir_all(&outside);
}

#[test]
fn drafts_are_taken_to_servers_only_where_they_can_be() {
    let agent = Agent::new();
    let pop = account(Provider::Pop3, "ana@pop.example");
    agent.store().save_account(&pop).unwrap();
    // No Drafts folder on a POP3 server, and no such account: not tried.
    assert!(crate::manage::background::upload_drafts(&agent.backend, &pop.id).is_none());
    assert!(crate::manage::background::upload_drafts(&agent.backend, "gone").is_none());
}
