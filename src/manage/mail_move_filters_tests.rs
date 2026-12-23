use super::mail_move_filters::{Says, destination_act, merged, running_rules, source_folder};
use super::*;
use crate::sync::sieve::{Act, Field, Filters, Rule, State};
use serde_json::json;

const QUICK: Pace = Pace {
    first: Duration::from_millis(10),
    longest: Duration::from_millis(40),
    tries: 3,
};

fn rule(from: &str, act: Act) -> Rule {
    Rule {
        field: Field::From,
        value: from.into(),
        act,
        ..Rule::default()
    }
}

fn folder(remote: &str, path: &[&str], standard: Option<Folder>) -> SourceFolder {
    SourceFolder {
        remote: remote.into(),
        path: path.iter().map(|p| (*p).to_owned()).collect(),
        standard,
        catch_all: false,
        tag: false,
    }
}

#[test]
fn a_rules_folder_is_found_as_the_move_knows_it() {
    let receipts = folder("INBOX.Receipts", &["Receipts"], None);
    let café = folder("Caf&AOk-", &["Café"], None);
    let junk = folder("f-junk", &["Junk"], Some(Folder::Junk));
    let known = vec![
        ("INBOX.Receipts".to_owned(), receipts.clone()),
        ("Receipts".to_owned(), receipts.clone()),
        ("Caf&AOk-".to_owned(), café.clone()),
        ("Café".to_owned(), café.clone()),
        ("f-junk".to_owned(), junk.clone()),
        ("Junk Email".to_owned(), junk.clone()),
    ];
    assert_eq!(source_folder("INBOX.Receipts", &known), receipts);
    assert_eq!(source_folder("Café", &known), café);
    assert_eq!(source_folder("Junk Email", &known), junk);
    // By role, and the inbox by its name.
    assert_eq!(
        source_folder("\\Trash", &known).standard,
        Some(Folder::Trash)
    );
    assert_eq!(source_folder("INBOX", &known).standard, Some(Folder::Inbox));
    // One the old account no longer has: made by its path.
    let gone = source_folder("Inbox/Old/Projects", &known);
    assert_eq!(
        (gone.standard, gone.path),
        (None, vec!["Old".into(), "Projects".into()])
    );
}

#[test]
fn standard_folders_are_named_as_each_server_names_them() {
    let sieve = Says::Sieve(vec!["fileinto".into()]);
    let junk = Mailbox::Standard(Folder::Junk);
    let inbox = Mailbox::Standard(Folder::Inbox);
    assert_eq!(
        destination_act(&sieve, junk.clone()),
        Some(Act::Folder("\\Junk".into()))
    );
    assert_eq!(destination_act(&sieve, inbox.clone()), Some(Act::Inbox));
    assert_eq!(
        destination_act(&sieve, Mailbox::Remote("Work".into())),
        Some(Act::Folder("Work".into()))
    );
    // Gmail files into Trash alone.
    assert_eq!(destination_act(&Says::Gmail, junk.clone()), None);
    assert_eq!(
        destination_act(&Says::Gmail, Mailbox::Standard(Folder::Trash)),
        Some(Act::Discard)
    );
    // Microsoft's by the path of its well-known folder.
    let microsoft = Says::Microsoft(vec![crate::sync::graph::MailFolder {
        id: "f-junk".into(),
        path: "Junk Email".into(),
        well_known: Some("junkemail".into()),
        ..Default::default()
    }]);
    assert_eq!(
        destination_act(&microsoft, junk),
        Some(Act::Folder("Junk Email".into()))
    );
    assert_eq!(
        destination_act(&microsoft, Mailbox::Standard(Folder::Archive)),
        None
    );
}

#[test]
fn only_the_rules_that_run_are_taken() {
    let ours = rule("a@x", Act::MarkRead);
    let theirs = rule("b@x", Act::Star);
    let mut state = State {
        scripted: true,
        active: true,
        filters: Filters {
            rules: vec![ours.clone()],
            ..Filters::default()
        },
        other_rules: Some(crate::sync::sieve_parse::Read {
            filters: Filters {
                rules: vec![theirs.clone(), ours.clone()],
                ..Filters::default()
            },
            left_out: 2,
        }),
        ..State::default()
    };
    assert_eq!(
        running_rules(&state),
        (vec![ours.clone(), theirs.clone()], 2)
    );
    // Picacho's own script turned off runs nothing.
    state.active = false;
    assert_eq!(
        running_rules(&state),
        (vec![theirs.clone(), ours.clone()], 2)
    );
    // Written by hand: read as rules where it can be.
    state.active = true;
    state.other_rules = None;
    state.filters.raw = Some(
        "require \"fileinto\";\nif address :contains \"from\" \"c@x\" { fileinto \"Bills\"; }\n\
         if header :contains \"x-a\" \"1\" { set \"v\" \"1\"; }\n"
            .into(),
    );
    let (rules, unread) = running_rules(&state);
    assert_eq!(rules, [rule("c@x", Act::Folder("Bills".into()))]);
    assert_eq!(unread, 1);
    // Gmail's filters it can't show.
    let gmail = State {
        active: true,
        kept_elsewhere: 3,
        ..State::default()
    };
    assert_eq!(running_rules(&gmail).1, 3);
}

#[test]
fn rules_are_added_once_and_only_where_they_fit() {
    let have = vec![rule("a@x", Act::MarkRead)];
    let wanted = vec![
        Some(rule("a@x", Act::MarkRead)),
        Some(rule("b@x", Act::Star)),
        Some(rule("c@x", Act::Discard)),
        None,
    ];
    let (rules, moved) = merged(&have, wanted, |r| r.act != Act::Star);
    assert_eq!(rules, [have[0].clone(), rule("c@x", Act::Discard)]);
    assert_eq!((moved.copied, moved.already, moved.left_out), (1, 1, 2));
}

/// Gmail's filters into Microsoft 365's inbox rules: a label's filter
/// files into the folder the move made, a star (which Microsoft 365's
/// rules can't give) and a filter Picacho can't read are left out, and
/// moving again adds nothing twice.
#[test]
fn gmail_filters_become_inbox_rules() -> Result<()> {
    use crate::sync::gmail::tests::{Fake as GmailFake, serve as serve_gmail};
    use crate::sync::graph::tests::{Fake as GraphFake, serve as serve_graph};
    let mut gmail = GmailFake::new();
    gmail
        .labels
        .push(("Label_1".into(), "Receipts".into(), false));
    gmail.add("Receipt", &["Label_1"], 5);
    for (id, from, action) in [
        (
            "g1",
            "shop@example.com",
            json!({"addLabelIds": ["Label_1"], "removeLabelIds": ["INBOX"]}),
        ),
        (
            "g2",
            "news@example.com",
            json!({"removeLabelIds": ["UNREAD"]}),
        ),
        (
            "g3",
            "boss@example.com",
            json!({"addLabelIds": ["STARRED"]}),
        ),
        (
            "g4",
            "deals@example.com",
            json!({"addLabelIds": ["CATEGORY_PROMOTIONS"]}),
        ),
    ] {
        gmail.filters.push(json!({
            "id": id, "criteria": {"from": from}, "action": action,
        }));
    }
    let (gmail_server, _gmail) = serve_gmail(gmail);
    let (graph_server, graph) = serve_graph(GraphFake::new());

    let path = crate::sys::temp_dir().join(format!("picacho-move-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "fixture-password".into(),
        access_token: "token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    });
    let mut from = Account::new(Provider::Gmail);
    from.api = true;
    from.oauth = true;
    from.client_id = "client".into();
    from.email = "qa@example.com".into();
    from.incoming_host = "127.0.0.1".into();
    from.incoming_port = gmail_server.port;
    let mut to = Account::new(Provider::Outlook);
    to.api = true;
    to.client_id = "client".into();
    to.email = "new@example.net".into();
    to.incoming_host = "127.0.0.1".into();
    to.incoming_port = graph_server.port;
    b.store.save_account(&from)?;
    b.store.save_account(&to)?;
    assert!(Backend::can_move_filters(&from, &to));

    let result = (|| -> Result<()> {
        let inbox: Vec<SourceFolder> = b
            .mail_move_folders(&from)?
            .into_iter()
            .filter(|f| f.standard == Some(Folder::Inbox))
            .collect();
        b.start_mail_move(&from, &to, inbox.clone(), false, true)?;
        let done = b.run_mail_move(
            &from.id,
            &MoveProgress::default(),
            &AtomicBool::new(false),
            QUICK,
        )?;
        assert!(done.finished(), "{:?}", done.first_error());
        let moved = done.filters.clone().unwrap();
        assert_eq!((moved.copied, moved.already, moved.left_out), (2, 0, 2));
        {
            let g = graph.lock().unwrap();
            assert_eq!(g.rules.len(), 2, "{:?}", g.rules);
            let receipts = g
                .folders
                .iter()
                .find(|f| f.name == "Receipts")
                .map(|f| f.id.clone())
                .expect("the rule's folder was made");
            assert_eq!(g.rules[0]["actions"]["moveToFolder"], receipts.as_str());
            assert_eq!(g.rules[1]["actions"]["markAsRead"], true);
        }
        let rules = b.filters(&to)?.filters.rules;
        assert_eq!(
            rules,
            [
                rule("shop@example.com", Act::Folder("Receipts".into())),
                rule("news@example.com", Act::MarkRead),
            ]
        );

        b.start_mail_move(&from, &to, inbox, false, true)?;
        let again = b.run_mail_move(
            &from.id,
            &MoveProgress::default(),
            &AtomicBool::new(false),
            QUICK,
        )?;
        let moved = again.filters.unwrap();
        assert_eq!((moved.copied, moved.already, moved.left_out), (0, 2, 2));
        assert_eq!(graph.lock().unwrap().rules.len(), 2);
        Ok(())
    })();
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(&path);
    result
}

/// Asked of an account without server filters, a move refuses to start
/// rather than finish without them.
#[test]
fn filters_are_asked_only_where_both_keep_them() -> Result<()> {
    let path = crate::sys::temp_dir().join(format!("picacho-move-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&path)?));
    let mut from = Account::new(Provider::Imap);
    from.email = "old@example.com".into();
    let mut to = Account::new(Provider::Imap);
    to.email = "new@example.com".into();
    to.service = Service::ICloud;
    assert!(!Backend::can_move_filters(&from, &to));
    let folders = vec![folder("INBOX", &["Inbox"], Some(Folder::Inbox))];
    let refused = b.start_mail_move(&from, &to, folders, false, true);
    assert!(refused.is_err());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(&path);
    Ok(())
}
