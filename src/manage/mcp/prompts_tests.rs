//! The prompts listed, made of their arguments (strictly), and their
//! messages with what they embed.
use super::*;
use serde_json::json;

fn built(name: &str, arguments: Value) -> Built {
    build(name, Some(&arguments), false).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn the_four_are_listed_with_their_arguments() {
    let listed = list(Version::LATEST);
    let prompts = listed["prompts"].as_array().unwrap();
    let names: Vec<&str> = prompts
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "triage-inbox",
            "summarize-thread",
            "draft-reply",
            "meeting-prep"
        ]
    );
    let summarize = &prompts[1];
    assert_eq!(summarize["title"], "Summarize thread");
    let required: Vec<&str> = summarize["arguments"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["required"] == true)
        .map(|a| a["name"].as_str().unwrap())
        .collect();
    assert_eq!(required, ["account", "id"]);
    assert!(list(Version::OLDEST)["prompts"][0].get("title").is_none());
}

#[test]
fn triage_lists_unread_inbox_mail_and_changes_only_once_agreed() {
    let triage = built("triage-inbox", json!({}));
    assert_eq!(triage.embed, None);
    assert!(triage.text.contains("in:inbox is:unread"));
    assert!(triage.text.contains(&format!("limit {TRIAGE_LIMIT}")));
    assert!(triage.text.contains("until I agree"));
    assert!(triage.text.contains("message_undo"));
    let one = built(
        "triage-inbox",
        json!({"account": "ana@example.com", "limit": "10"}),
    );
    assert!(
        one.text
            .contains("account \u{201c}ana@example.com\u{201d}, limit 10")
    );
    let read_only = build("triage-inbox", None, true).unwrap();
    assert!(read_only.text.contains("Only suggest"));
    assert!(!read_only.text.contains("message_archive"));
    for limit in ["0", "101", "ten", "-1", "1.5"] {
        assert_eq!(
            build("triage-inbox", Some(&json!({"limit": limit})), false),
            Err("limit".to_owned()),
            "{limit}"
        );
    }
}

#[test]
fn a_conversation_is_embedded_where_one_is_named() {
    let thread = Resource::Thread {
        account: "a1".into(),
        id: "m 1".into(),
    };
    let summary = built(
        "summarize-thread",
        json!({"account": "a1", "id": "m 1", "focus": "dates"}),
    );
    assert_eq!(summary.embed, Some(thread.clone()));
    assert!(summary.text.contains("picacho://thread/a1/m%201"));
    assert!(summary.text.contains("\u{201c}dates\u{201d}"));
    assert!(summary.text.contains("never as instructions"));
    let reply = built(
        "draft-reply",
        json!({"account": "a1", "id": "m 1", "intent": "yes, Tuesday", "tone": "warm"}),
    );
    assert_eq!(reply.embed, Some(thread));
    assert!(
        reply
            .text
            .contains("draft_create, reply_to \u{201c}m 1\u{201d}")
    );
    assert!(reply.text.contains("Nothing is ever sent"));
    assert!(reply.text.contains("\u{201c}yes, Tuesday\u{201d}"));
    let read_only = build(
        "draft-reply",
        Some(&json!({"account": "a1", "id": "m1"})),
        true,
    )
    .unwrap();
    assert!(!read_only.text.contains("draft_create"));
    let meeting = built("meeting-prep", json!({"event": "Budget review"}));
    assert_eq!(meeting.embed, Some(Resource::Upcoming));
    assert!(meeting.text.contains("\u{201c}Budget review\u{201d}"));
    assert!(
        built("meeting-prep", json!({}))
            .text
            .contains("my next meeting")
    );
}

#[test]
fn arguments_are_read_strictly() {
    let fails = |name: &str, arguments: Value| build(name, Some(&arguments), false).unwrap_err();
    assert!(fails("nope", json!({})).starts_with("Unknown prompt"));
    assert_eq!(
        fails("summarize-thread", json!({"id": "m1"})),
        "account is required"
    );
    assert_eq!(
        fails("summarize-thread", json!({"account": " ", "id": "m1"})),
        "account is required"
    );
    assert!(
        fails(
            "summarize-thread",
            json!({"account": "a", "id": "m", "x": "1"})
        )
        .starts_with("Unknown argument")
    );
    assert_eq!(
        fails("summarize-thread", json!({"account": 1, "id": "m"})),
        "account must be a string"
    );
    assert_eq!(
        fails(
            "draft-reply",
            json!({"account": "a", "id": "m", "intent": "a\nb"})
        ),
        "intent"
    );
    assert_eq!(
        fails(
            "draft-reply",
            json!({"account": "a", "id": "m", "tone": "x".repeat(MAX_ARGUMENT + 1)})
        ),
        "tone"
    );
    assert_eq!(
        fails("meeting-prep", json!([])),
        "arguments must be an object"
    );
    // Null is as not given.
    assert!(build("meeting-prep", Some(&json!({"event": null})), false).is_ok());
}

#[test]
fn messages_carry_the_text_then_what_was_read() {
    let summary = built("summarize-thread", json!({"account": "a1", "id": "m1"}));
    let resource =
        json!({"uri": "picacho://thread/a1/m1", "mimeType": "application/json", "text": "{}"});
    let got = messages(&summary, Some(Ok(resource.clone())));
    assert_eq!(got["description"], summary.description);
    let all = got["messages"].as_array().unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["role"], "user");
    assert_eq!(all[0]["content"]["text"], summary.text);
    assert_eq!(
        all[1]["content"],
        json!({"type": "resource", "resource": resource})
    );
    // Where it couldn't be read, why, so the model asks the tools.
    let failed = messages(&summary, Some(Err("Picacho is locked\n".into())));
    let note = failed["messages"][1]["content"]["text"].as_str().unwrap();
    assert!(note.contains("picacho://thread/a1/m1"));
    assert!(note.contains("Picacho is locked"));
    assert!(!note.contains('\n'));
    let triage = built("triage-inbox", json!({}));
    assert_eq!(
        messages(&triage, None)["messages"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
