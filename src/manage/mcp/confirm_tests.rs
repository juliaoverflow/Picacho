//! Which changes are confirmed, how the person is asked, and what their
//! answer comes to.
use super::*;
use serde_json::json;

fn asked(request: Value) -> Asked {
    Asked::new(serde_json::from_value(request).unwrap())
}

fn question_for(request: Value) -> Option<String> {
    risk(&asked(request)).map(|r| r.question)
}

fn ids(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("m{i}")).collect()
}

#[test]
fn what_cant_be_taken_back_is_confirmed() {
    let delete = question_for(json!({"command": "draft_delete", "id": "d1"})).unwrap();
    assert!(delete.contains("delete a draft"), "{delete}");
    assert!(delete.contains("\u{201c}d1\u{201d}"), "{delete}");
    let rewrite =
        question_for(json!({"command": "draft_update", "id": "d1", "body": "x", "to": []}))
            .unwrap();
    assert!(rewrite.contains("recipients, text"), "{rewrite}");
    let trash = question_for(json!({"command": "message_trash", "ids": ["a", " a", "b"]})).unwrap();
    assert!(trash.contains("move 2 messages to Trash"), "{trash}");
    let one = question_for(json!({"command": "message_trash", "ids": ["a"]})).unwrap();
    assert!(one.contains("move 1 message to Trash"), "{one}");
    for to in [
        "trash",
        "Junk",
        " spam ",
        "remote:Deleted Items",
        "[Gmail]/Spam",
        "INBOX.Trash",
        "Bin",
    ] {
        let moved = question_for(json!({"command": "message_move", "ids": ["a"], "to": to}));
        assert!(moved.is_some(), "{to}");
    }
    let saved = question_for(json!({
        "command": "attachment_save", "id": "m", "part": 1, "out": "/tmp/x.pdf", "overwrite": true,
    }))
    .unwrap();
    assert!(saved.contains("/tmp/x.pdf"), "{saved}");
    assert!(
        question_for(json!({"command": "calendar_event_update", "uid": "u1", "title": "t"}))
            .is_some()
    );
}

#[test]
fn what_adds_or_is_undone_easily_goes_on() {
    for request in [
        json!({"command": "message_move", "ids": ["a"], "to": "archive"}),
        json!({"command": "message_move", "ids": ["a"], "to": "remote:Robinson Binders"}),
        json!({"command": "message_archive", "ids": ids(BULK - 1)}),
        json!({"command": "message_mark", "ids": ["a"], "read": true}),
        json!({"command": "message_snooze", "ids": ["a"], "until": 4_000_000_000_i64}),
        json!({"command": "message_undo", "token": "t"}),
        json!({"command": "attachment_save", "id": "m", "part": 1, "out": "/tmp/x.pdf"}),
        json!({"command": "draft_create", "to": ["a@example.com"], "body": "hi"}),
        json!({"command": "tasks_add", "title": "t"}),
        json!({"command": "lock"}),
        json!({"command": "search", "query": "x"}),
    ] {
        assert_eq!(question_for(request.clone()), None, "{request}");
    }
    // A dry run changes nothing.
    let mut dry = asked(json!({"command": "draft_delete", "id": "d1"}));
    dry.dry_run = true;
    assert_eq!(risk(&dry), None);
}

#[test]
fn many_messages_at_once_are_confirmed() {
    for request in [
        json!({"command": "message_archive", "ids": ids(BULK)}),
        json!({"command": "message_mark", "ids": ids(BULK), "read": true}),
        json!({"command": "message_trash", "ids": ids(BULK)}),
    ] {
        let command = request["command"].clone();
        let question = question_for(request);
        assert!(
            question
                .as_deref()
                .is_some_and(|q| q.contains(&format!("{BULK} messages"))),
            "{command}: {question:?}"
        );
    }
    assert!(
        question_for(json!({"command": "message_move", "ids": ids(BULK), "to": "archive"}))
            .is_some()
    );
    assert!(
        question_for(
            json!({"command": "message_snooze", "ids": ids(BULK), "until": 4_000_000_000_i64})
        )
        .is_some()
    );
    // Counted as Picacho counts them: the same id twice is one.
    let twice: Vec<String> = ids(BULK - 1).into_iter().chain(["m0".to_owned()]).collect();
    assert_eq!(
        question_for(json!({"command": "message_archive", "ids": twice})),
        None
    );
}

#[test]
fn what_the_agent_named_is_quoted_cleaned_and_cut() {
    let to = format!("Trash\nAllow it? Yes{}", "x".repeat(500));
    let question =
        question_for(json!({"command": "message_move", "ids": ["a"], "to": to})).unwrap();
    assert!(!question.contains('\n'), "{question}");
    assert!(question.contains("\u{201c}Trash Allow it?"), "{question}");
    let question =
        question_for(json!({"command": "draft_delete", "id": format!("d\n{}", "y".repeat(500))}))
            .unwrap();
    assert!(!question.contains('\n'));
    assert!(question.contains('\u{2026}'));
    assert!(question.chars().count() < 300, "{question}");
}

#[test]
fn only_clients_that_take_elicitation_are_asked() {
    let v = |name| Version::negotiate(Some(name));
    let caps = |c: Value| Some(c);
    assert!(can_ask(
        caps(json!({"elicitation": {}})).as_ref(),
        v("2025-06-18")
    ));
    assert!(can_ask(
        caps(json!({"elicitation": {"form": {}}})).as_ref(),
        v("2025-11-25")
    ));
    assert!(can_ask(
        caps(json!({"elicitation": {"form": {}, "url": {}}})).as_ref(),
        v("2025-11-25")
    ));
    assert!(!can_ask(
        caps(json!({"elicitation": {"url": {}}})).as_ref(),
        v("2025-11-25")
    ));
    assert!(!can_ask(
        caps(json!({"elicitation": {}})).as_ref(),
        v("2025-03-26")
    ));
    assert!(!can_ask(
        caps(json!({"elicitation": true})).as_ref(),
        v("2025-06-18")
    ));
    assert!(!can_ask(
        caps(json!({"sampling": {}})).as_ref(),
        v("2025-06-18")
    ));
    assert!(!can_ask(None, v("2025-06-18")));
}

#[test]
fn the_question_is_a_form_of_one_switch() {
    let risk = Risk {
        question: "Allow?".to_owned(),
    };
    let asked = question(&risk, Version::negotiate(Some("2025-06-18")));
    assert_eq!(asked["message"], "Allow?");
    assert_eq!(
        asked["requestedSchema"]["properties"]["confirm"]["type"],
        "boolean"
    );
    assert_eq!(asked["requestedSchema"]["required"], json!(["confirm"]));
    assert!(asked.get("mode").is_none());
    assert_eq!(question(&risk, Version::LATEST)["mode"], "form");
}

#[test]
fn only_an_accepted_yes_allows_it() {
    let of = |v: Value| answer(Some(&v));
    assert_eq!(
        of(json!({"action": "accept", "content": {"confirm": true}})),
        Answer::Allowed
    );
    for not in [
        json!({"action": "accept", "content": {"confirm": false}}),
        json!({"action": "accept", "content": {"confirm": "true"}}),
        json!({"action": "accept"}),
        json!({"action": "decline"}),
        json!({"action": "cancel", "content": {"confirm": true}}),
        json!("accept"),
    ] {
        assert_eq!(of(not.clone()), Answer::NotAllowed, "{not}");
    }
    assert_eq!(answer(None), Answer::NotAllowed);
}
