//! Requests as written, their checks, and the answers from the store.
use super::*;
use crate::manage::model::{Account, Folder, Mail};
use std::path::PathBuf;

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-automation-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap()),
        dir,
    )
}

fn account(email: &str, name: &str) -> Account {
    let mut a = Account::new(crate::manage::model::Provider::Imap);
    a.email = email.into();
    a.name = name.into();
    a
}

#[test]
fn requests_round_trip_and_keep_their_version() {
    let request = Request::Search(SearchRequest {
        query: "from:ana invoice".into(),
        limit: 5,
        account: Some("work@example.com".into()),
        all_folders: false,
        ..Default::default()
    });
    let parse = |json: &str| super::parse(json).map(|asked| asked.request);
    assert_eq!(parse(&write(&Asked::new(request.clone()))), Ok(request));
    assert_eq!(
        parse(&write(&Request::Lock {}.into())),
        Ok(Request::Lock {})
    );
    assert_eq!(
        parse(r#"{"v":1,"request":{"command":"unread"}}"#),
        Ok(Request::Unread { account: None })
    );
    // Another version, or none: refused, not misread.
    for other in [
        r#"{"v":2,"request":{"command":"lock"}}"#,
        r#"{"request":{"command":"lock"}}"#,
    ] {
        assert!(matches!(
            parse(other),
            Err(Reply::Failed {
                error: Failure::Unsupported,
                ..
            })
        ));
    }
    for bad in [
        "not json",
        r#"{"v":1,"request":{"command":"format_disk"}}"#,
        r#"{"v":1,"request":{"command":"lock","extra":1}}"#,
        r#"{"v":1,"request":{"command":"search","query":"   "}}"#,
        r#"{"v":1,"request":{"command":"search","query":"a\u001b[2Jb"}}"#,
        r#"{"v":1,"request":{"command":"unread"},"more":true}"#,
    ] {
        assert!(
            matches!(
                parse(bad),
                Err(Reply::Failed {
                    error: Failure::BadRequest,
                    ..
                })
            ),
            "{bad}"
        );
    }
    // Limits are kept to, not refused.
    let Ok(Request::Search(s)) =
        parse(r#"{"v":1,"request":{"command":"search","query":" x ","limit":99999}}"#)
    else {
        panic!("a search");
    };
    assert_eq!((s.query.as_str(), s.limit), ("x", MAX_RESULTS));
    let long = format!(
        r#"{{"v":1,"request":{{"command":"search","query":"{}"}}}}"#,
        "a".repeat(MAX_QUERY + 1)
    );
    assert!(parse(&long).is_err());
}

#[test]
fn replies_are_written_as_documented() {
    let reply = Reply::failed(Failure::NoSuchAccount, "bo");
    // As a Picacho from before capabilities wrote it, and reads it.
    let json = serde_json::to_value(Answered {
        v: PROTOCOL,
        reply: reply.clone(),
        capabilities: Vec::new(),
    })
    .unwrap();
    assert_eq!(
        json,
        serde_json::json!({"v": 1, "reply": {"reply": "failed", "error": "no_such_account", "detail": "bo"}})
    );
    let back: Answered = serde_json::from_value(json).unwrap();
    assert_eq!(back.reply, reply);
    let synced = Reply::Synced {
        accounts: vec![AccountSync {
            id: "a".into(),
            email: "a@x".into(),
            name: "A".into(),
            outcome: SyncOutcome::Checked { new: 2 },
        }],
    };
    let text = serde_json::to_string(&synced).unwrap();
    assert!(
        text.contains(r#""outcome":{"status":"checked","new":2}"#),
        "{text}"
    );
    assert_eq!(serde_json::from_str::<Reply>(&text).unwrap(), synced);
}

#[test]
fn new_messages_are_checked_and_attach_only_files() {
    let dir = crate::sys::temp_dir().join(format!("picacho-compose-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("report.pdf");
    crate::sys::fs::write(&file, b"%PDF-1.4").unwrap();
    let compose = Compose {
        to: vec![" ana@example.com ".into(), "".into()],
        subject: "Report".into(),
        body: "Attached.\n\nBo".into(),
        attachments: vec![file.clone(), file.clone()],
        ..Compose::default()
    };
    let checked = compose.clone().checked().unwrap();
    assert_eq!(checked.to, vec!["ana@example.com".to_owned()]);
    assert_eq!(checked.attachments.len(), 1, "each file once");
    // Through a launch request and back, checked again.
    let request = checked.to_request();
    assert!(request.starts_with(COMPOSE_REQUEST));
    assert_eq!(Compose::from_request(&request), Some(checked.clone()));
    assert_eq!(Compose::from_request("mailto:ana@example.com"), None);
    // A folder and a missing file aren't files to attach.
    for path in [dir.clone(), dir.join("missing.pdf")] {
        let c = Compose {
            attachments: vec![path],
            ..Compose::default()
        };
        assert!(
            matches!(
                c.checked(),
                Err(Reply::Failed {
                    error: Failure::NotAFile,
                    ..
                })
            ),
            "refused"
        );
    }
    // Nor a relative path: one the rules for programs' paths refuse.
    let relative = Compose {
        attachments: vec![PathBuf::from("report.pdf")],
        ..Compose::default()
    };
    assert!(matches!(
        relative.checked(),
        Err(Reply::Failed {
            error: Failure::PathRefused,
            ..
        })
    ));
    // Headers stay one line each; limits hold.
    let injected = Compose {
        subject: "Hi\r\nBcc: eve@example.com".into(),
        ..Compose::default()
    };
    assert!(injected.checked().is_err());
    let many = Compose {
        to: vec!["a@b".into(); MAX_ADDRESSES + 1],
        ..Compose::default()
    };
    assert!(many.checked().is_err());
    let long = Compose {
        body: "x".repeat(MAX_BODY + 1),
        ..Compose::default()
    };
    assert!(long.checked().is_err());
    // The file gone by the time the window takes the request: dropped.
    crate::sys::fs::remove_file(&file).unwrap();
    assert_eq!(Compose::from_request(&request), None);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn accounts_are_found_by_id_address_or_unique_name() {
    let accounts = vec![
        account("ana@work.example", "Work"),
        account("ana@home.example", "Home"),
        account("bo@home.example", "Home"),
    ];
    assert_eq!(
        find_account(&accounts, &accounts[1].id).map(|a| &a.email),
        Some(&accounts[1].email)
    );
    assert_eq!(
        find_account(&accounts, "ANA@work.example").map(|a| a.email.as_str()),
        Some("ana@work.example")
    );
    assert_eq!(
        find_account(&accounts, "work").map(|a| a.email.as_str()),
        Some("ana@work.example")
    );
    // Two accounts called Home: neither is guessed.
    assert!(find_account(&accounts, "home").is_none());
    assert!(find_account(&accounts, "").is_none());
}

#[test]
fn control_characters_never_reach_a_terminal() {
    assert_eq!(clean("Invoice\u{1b}[31m due"), "Invoice [31m due");
    assert_eq!(clean("a\u{9b}b\r\nc"), "a b  c");
    assert_eq!(clean("Grüße — 日本"), "Grüße — 日本");
}

#[test]
fn unread_counts_and_searches_come_from_the_store() {
    let (store, dir) = temp_store();
    let work = account("ana@work.example", "Work");
    let home = account("ana@home.example", "Home");
    store.save_account(&work).unwrap();
    store.save_account(&home).unwrap();
    let mail =
        |id: &str, a: &Account, folder: Folder, subject: &str, date: i64, unread: bool| Mail {
            id: id.into(),
            account: a.id.as_str().into(),
            folder,
            subject: subject.into(),
            from: "bo@example.org".into(),
            sender: "Bo \u{1b}[2J".into(),
            body: Some(format!("{subject} body text")).into(),
            snippet: format!("{subject} body text"),
            date,
            unread,
            ..Mail::default()
        };
    store
        .save_messages(&[
            mail("w1", &work, Folder::Inbox, "Quarterly invoice", 300, true),
            mail("w2", &work, Folder::Inbox, "Lunch", 200, true),
            mail("w3", &work, Folder::Trash, "Old invoice", 400, true),
            mail("h1", &home, Folder::Inbox, "Invoice for March", 100, false),
        ])
        .unwrap();
    // A store letting programs read and draft (`letting_programs`).
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(gate.scope(), Scope::TriageAndDrafts);
    let Ok(Reply::Unread(report)) = unread(&store, &gate, None) else {
        panic!("counted");
    };
    assert_eq!(report.total, 2);
    assert_eq!(report.accounts.len(), 2);
    let Ok(Reply::Unread(one)) = unread(&store, &gate, Some("home")) else {
        panic!("counted");
    };
    assert_eq!((one.total, one.accounts.len()), (0, 1));
    assert!(matches!(
        unread(&store, &gate, Some("nobody")),
        Err(Reply::Failed {
            error: Failure::NoSuchAccount,
            ..
        })
    ));

    let find = |query: &str, account: Option<&str>, all_folders: bool| -> Vec<String> {
        match search(
            &store,
            &gate,
            &SearchRequest {
                query: query.into(),
                limit: 10,
                account: account.map(str::to_owned),
                all_folders,
                ..Default::default()
            },
        ) {
            Ok(Reply::Found { messages, .. }) => messages.into_iter().map(|m| m.id).collect(),
            other => panic!("{other:?}"),
        }
    };
    // Words, newest first; Trash left out unless asked for.
    assert_eq!(find("invoice", None, false), vec!["w1", "h1"]);
    assert_eq!(find("invoice", None, true), vec!["w3", "w1", "h1"]);
    assert_eq!(find("invoice in:trash", None, false), vec!["w3"]);
    assert_eq!(find("invoice", Some("ana@home.example"), false), vec!["h1"]);
    // Fields alone: every message looked through.
    assert_eq!(find("is:unread", None, false), vec!["w1", "w2"]);
    assert_eq!(
        find("from:bo -subject:lunch", None, false),
        vec!["w1", "h1"]
    );
    // Words anywhere in a subject, a sender or a preview, as the message
    // list finds them, not only at a word's start as the index does: each
    // message once, whichever found it.
    assert_eq!(find("voice", None, false), vec!["w1", "h1"]);
    assert_eq!(find("VOICE quart", None, false), vec!["w1"]);
    assert_eq!(find("arterly -lunch", None, false), vec!["w1"]);
    assert_eq!(find("voice", None, true), vec!["w3", "w1", "h1"]);
    assert_eq!(
        find("unch", Some("ana@home.example"), false),
        Vec::<String>::new()
    );
    store
        .save_messages(&[Mail {
            id: "w4".into(),
            account: work.id.as_str().into(),
            folder: Folder::Archive,
            subject: "Café Ünder the bridge".into(),
            from: "cy@example.org".into(),
            sender: "Ça Va".into(),
            snippet: "See you there".into(),
            date: 50,
            ..Mail::default()
        }])
        .unwrap();
    // Case aside beyond ASCII too, in the sender as well.
    assert_eq!(find("ünd", None, false), vec!["w4"]);
    assert_eq!(find("ÇA", None, false), vec!["w4"]);
    assert_eq!(find("afé brid", None, false), vec!["w4"]);
    // What's shown is cleaned, and links open the message.
    let Ok(Reply::Found { messages, .. }) = search(
        &store,
        &gate,
        &SearchRequest {
            query: "lunch".into(),
            limit: 1,
            account: None,
            all_folders: false,
            ..Default::default()
        },
    ) else {
        panic!("found");
    };
    assert_eq!(messages[0].sender, "Bo  [2J");
    assert_eq!(messages[0].account_email, "ana@work.example");
    assert!(messages[0].link.starts_with("picacho://widget/message"));
    // The limit holds however many match.
    let Ok(Reply::Found { messages, .. }) = search(
        &store,
        &gate,
        &SearchRequest {
            query: "is:unread".into(),
            limit: 1,
            account: None,
            all_folders: true,
            ..Default::default()
        },
    ) else {
        panic!("found");
    };
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].id, "w3");
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn locking_without_a_window_needs_the_lock_on() {
    let (store, dir) = temp_store();
    let settings = crate::manage::applock::LockSettings {
        passcode: Some(crate::manage::applock::PasscodeHash::new("2468").unwrap()),
        ..Default::default()
    };
    settings.save(&store).unwrap();
    assert_eq!(
        lock_without_window(&store),
        Reply::Locked { was_locked: true }
    );
    let (other, other_dir) = temp_store();
    assert!(matches!(
        lock_without_window(&other),
        Reply::Failed {
            error: Failure::LockOff,
            ..
        }
    ));
    drop((store, other));
    let _ = crate::sys::fs::remove_dir_all(&dir);
    let _ = crate::sys::fs::remove_dir_all(&other_dir);
}

/// The ids of a page of `asked`, its next cursor and whether there's more.
fn page(store: &Store, gate: &Gate, asked: &SearchRequest) -> (Vec<String>, Option<String>, bool) {
    match search(store, gate, asked) {
        Ok(Reply::Found {
            messages,
            next_cursor,
            has_more,
            ..
        }) => (
            messages.into_iter().map(|m| m.id).collect(),
            next_cursor,
            has_more,
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn searches_come_a_page_at_a_time() {
    let (store, dir) = temp_store();
    let work = account("ana@work.example", "Work");
    store.save_account(&work).unwrap();
    let mail = |id: &str, date: i64, message_id: &str, folder: Folder| Mail {
        id: id.into(),
        account: work.id.as_str().into(),
        folder,
        subject: format!("Invoice {id}"),
        message_id: message_id.into(),
        date,
        ..Mail::default()
    };
    // m1 newest… m7 oldest; m4 is also under a second label (a copy with
    // the same Message-ID and date, its id sorting after it).
    store
        .save_messages(&[
            mail("m1", 700, "<1@x>", Folder::Inbox),
            mail("m2", 600, "<2@x>", Folder::Inbox),
            mail("m3", 500, "<3@x>", Folder::Inbox),
            mail("m4b", 400, "<4@x>", Folder::Archive),
            mail("m4a", 400, "<4@x>", Folder::Inbox),
            mail("m5", 300, "<5@x>", Folder::Inbox),
            mail("m6", 200, "<6@x>", Folder::Inbox),
            mail("m7", 100, "<7@x>", Folder::Inbox),
        ])
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    // Words looked up, or every message looked through.
    for query in ["invoice", "subject:invoice"] {
        let asked = SearchRequest {
            query: query.into(),
            limit: 2,
            ..SearchRequest::default()
        };
        let mut seen = Vec::new();
        let mut cursor = None;
        loop {
            let (ids, next, more) = page(
                &store,
                &gate,
                &SearchRequest {
                    cursor: cursor.take(),
                    ..asked.clone()
                },
            );
            assert!(ids.len() <= 2);
            seen.extend(ids);
            assert_eq!(more, next.is_some());
            match next {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        // Each message once, its copy under the other label too.
        assert_eq!(seen, ["m1", "m2", "m3", "m4b", "m5", "m6", "m7"], "{query}");
        // By offset, the same pages.
        let (ids, next, more) = page(
            &store,
            &gate,
            &SearchRequest {
                offset: Some(3),
                ..asked.clone()
            },
        );
        assert_eq!(ids, ["m4b", "m5"]);
        assert!(more);
        // Its cursor goes on from there.
        let (ids, _, _) = page(
            &store,
            &gate,
            &SearchRequest {
                cursor: next,
                ..asked.clone()
            },
        );
        assert_eq!(ids, ["m6", "m7"]);
    }
    // Mail arriving meanwhile doesn't shift a cursor's page.
    let asked = SearchRequest {
        query: "invoice".into(),
        limit: 3,
        ..SearchRequest::default()
    };
    let (_, next, _) = page(&store, &gate, &asked);
    store
        .save_messages(&[mail("m0", 800, "<0@x>", Folder::Inbox)])
        .unwrap();
    let (ids, _, _) = page(
        &store,
        &gate,
        &SearchRequest {
            cursor: next.clone(),
            ..asked.clone()
        },
    );
    assert_eq!(ids, ["m4b", "m5", "m6"]);
    // Another search's cursor is refused, as one with an offset is.
    for wrong in [
        SearchRequest {
            query: "lunch".into(),
            cursor: next.clone(),
            ..asked.clone()
        },
        SearchRequest {
            cursor: next.clone(),
            offset: Some(1),
            ..asked.clone()
        },
    ] {
        assert!(matches!(
            Request::Search(wrong).checked(),
            Err(Reply::Failed {
                error: Failure::BadRequest,
                ..
            })
        ));
    }
    // The page size may change between pages; what's asked may not.
    let (ids, _, _) = page(
        &store,
        &gate,
        &SearchRequest {
            limit: 1,
            cursor: next,
            ..asked.clone()
        },
    );
    assert_eq!(ids, ["m4b"]);
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn results_text_is_given_when_asked_and_allowed() {
    let (store, dir) = temp_store();
    let work = account("ana@work.example", "Work");
    let proton = {
        let mut a = account("ana@proton.example", "Proton");
        a.provider = crate::manage::model::Provider::Proton;
        a
    };
    store.save_account(&work).unwrap();
    store.save_account(&proton).unwrap();
    let long = format!(
        "Dear Ana,\r\n\r\nThe report\u{1b}[31m is attached.\n{}",
        "See you on Monday. ".repeat(20)
    );
    store
        .save_messages(&[
            Mail {
                id: "w1".into(),
                account: work.id.as_str().into(),
                folder: Folder::Inbox,
                subject: "Report".into(),
                snippet: "Dear Ana, the report is attached".into(),
                body: Some(long.clone()).into(),
                date: 300,
                ..Mail::default()
            },
            Mail {
                id: "w2".into(),
                account: work.id.as_str().into(),
                folder: Folder::Inbox,
                subject: "Report draft".into(),
                html: "<p>Hello <b>there</b></p><script>x()</script>".into(),
                date: 200,
                ..Mail::default()
            },
            Mail {
                id: "p1".into(),
                account: proton.id.as_str().into(),
                folder: Folder::Inbox,
                subject: "Report from Proton".into(),
                body: "Kept in memory".into(),
                date: 100,
                ..Mail::default()
            },
        ])
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    let asked = SearchRequest {
        query: "subject:report".into(),
        body: true,
        max_body_chars: Some(40),
        ..SearchRequest::default()
    };
    let Ok(Reply::Found { messages, .. }) = search(&store, &gate, &asked) else {
        panic!("found");
    };
    let ids: Vec<&str> = messages.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["w1", "w2", "p1"]);
    let text = messages[0].body.as_deref().unwrap();
    assert_eq!(text.chars().count(), 40);
    // Read as `message get` reads it: control and invisible characters
    // taken out, line ends trimmed.
    assert_eq!(text, "Dear Ana,\n\nThe report[31m is attached.\nS");
    assert!(messages[0].body_truncated);
    // The preview is cut as short.
    assert_eq!(messages[0].preview.chars().count(), 32);
    let html = messages[1].body.as_deref().unwrap();
    assert!(
        html.contains("Hello there") && !html.contains("x()"),
        "{html}"
    );
    assert!(!messages[1].body_truncated);
    // Mail kept in memory has none.
    assert_eq!(messages[2].body, None);
    // Without a number, a default length; without asking, none.
    let Ok(Reply::Found { messages, .. }) = search(
        &store,
        &gate,
        &SearchRequest {
            max_body_chars: None,
            ..asked.clone()
        },
    ) else {
        panic!("found");
    };
    assert_eq!(
        messages[0].body.as_deref().unwrap(),
        format!(
            "Dear Ana,\n\nThe report[31m is attached.\n{}",
            "See you on Monday. ".repeat(20).trim_end()
        )
    );
    let Ok(Reply::Found { messages, .. }) = search(
        &store,
        &gate,
        &SearchRequest {
            body: false,
            ..asked.clone()
        },
    ) else {
        panic!("found");
    };
    assert!(
        messages
            .iter()
            .all(|m| m.body.is_none() && !m.body_truncated)
    );
    // Below read_body, asking for text is refused, as searching it is.
    let mut settings = AutomationSettings::load(&store);
    settings.scope = Some(Scope::ReadMetadata);
    settings.save(&store).unwrap();
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        search(&store, &gate, &asked),
        Err(Reply::failed(Failure::Scope, "read_body"))
    );
    assert!(
        search(
            &store,
            &gate,
            &SearchRequest {
                body: false,
                ..asked.clone()
            }
        )
        .is_ok()
    );
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn texts_hide_sign_in_codes_and_secrets() {
    let (store, dir) = temp_store();
    let work = account("ana@work.example", "Work");
    store.save_account(&work).unwrap();
    store
        .save_messages(&[Mail {
            id: "c1".into(),
            account: work.id.as_str().into(),
            folder: Folder::Inbox,
            subject: "Your verification code".into(),
            body: "Your verification code is 482913. It expires soon.".into(),
            date: 100,
            ..Mail::default()
        }])
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    let Ok(Reply::Found { messages, .. }) = search(
        &store,
        &gate,
        &SearchRequest {
            query: "subject:verification".into(),
            body: true,
            ..SearchRequest::default()
        },
    ) else {
        panic!("found");
    };
    let text = messages[0].body.as_deref().unwrap();
    assert!(!text.contains("482913"), "{text}");
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// A search's whole answer: ids, next cursor, total.
fn counted(
    store: &Store,
    gate: &Gate,
    asked: &SearchRequest,
) -> (Vec<String>, Option<String>, Option<usize>) {
    match search(store, gate, asked) {
        Ok(Reply::Found {
            messages,
            next_cursor,
            total,
            ..
        }) => (
            messages.into_iter().map(|m| m.id).collect(),
            next_cursor,
            total,
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn searches_count_every_match_and_never_show_a_message_twice() {
    let (store, dir) = temp_store();
    let work = account("ana@work.example", "Work");
    store.save_account(&work).unwrap();
    let mail = |id: &str, date: i64, message_id: &str, folder: Folder| Mail {
        id: id.into(),
        account: work.id.as_str().into(),
        folder,
        subject: format!("Invoice {id}"),
        message_id: message_id.into(),
        date,
        ..Mail::default()
    };
    // Message 2 has a copy under another label that's dated later (Gmail
    // dates a label's copy as it got there); m5 has no Message-ID.
    store
        .save_messages(&[
            mail("m1", 700, "<1@x>", Folder::Inbox),
            mail("m2", 600, "<2@x>", Folder::Inbox),
            mail("m3", 500, "<3@x>", Folder::Inbox),
            mail("m4", 400, "<4@x>", Folder::Inbox),
            mail("m2-old", 300, "<2@x>", Folder::Archive),
            mail("m5", 200, "", Folder::Inbox),
            mail("m6", 100, "<6@x>", Folder::Inbox),
        ])
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    for query in ["invoice", "subject:invoice"] {
        let asked = SearchRequest {
            query: query.into(),
            limit: 2,
            ..SearchRequest::default()
        };
        // Six messages, whatever the page.
        let mut seen = Vec::new();
        let mut cursor = None;
        loop {
            let (ids, next, total) = counted(
                &store,
                &gate,
                &SearchRequest {
                    cursor: cursor.take(),
                    ..asked.clone()
                },
            );
            assert_eq!(total, Some(6), "{query}");
            seen.extend(ids);
            match next {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        // Message 2's older copy, past the cursor, isn't shown again.
        assert_eq!(seen, ["m1", "m2", "m3", "m4", "m5", "m6"], "{query}");
        let (_, _, total) = counted(
            &store,
            &gate,
            &SearchRequest {
                offset: Some(4),
                ..asked.clone()
            },
        );
        assert_eq!(total, Some(6));
    }
    let (ids, next, total) = counted(
        &store,
        &gate,
        &SearchRequest {
            query: "lunch".into(),
            ..SearchRequest::default()
        },
    );
    assert!(ids.is_empty() && next.is_none());
    assert_eq!(total, Some(0));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn counting_stays_within_bounds() {
    let mail = |account: &str, message_id: String| Mail {
        account: account.into(),
        message_id,
        ..Mail::default()
    };
    let mut tally = Tally::new();
    // Copies count once; the same Message-ID in another account doesn't.
    tally.count(&mail("a", "<1@x>".into()));
    tally.count(&mail("a", "<1@x>".into()));
    tally.count(&mail("b", "<1@x>".into()));
    tally.count(&mail("a", String::new()));
    tally.count(&mail("a", String::new()));
    assert_eq!(tally.total(), Some(4));
    tally.note_before(&mail("a", "<1@x>".into()));
    assert!(tally.shown_before(&mail("a", "<1@x>".into())));
    assert!(!tally.shown_before(&mail("b", "<1@x>".into())));
    assert!(!tally.shown_before(&mail("a", String::new())));
    // Beyond what it counts: said it can't be told, not a wrong number.
    let mut many = Tally::new();
    for i in 0..MAX_COUNTED {
        many.count(&mail("a", format!("<{i}@x>")));
    }
    assert_eq!(many.total(), Some(MAX_COUNTED));
    many.count(&mail("a", "<0@x>".into()));
    assert_eq!(many.total(), Some(MAX_COUNTED), "a copy of one counted");
    many.count(&mail("a", "<new@x>".into()));
    assert_eq!(many.total(), None);
}
