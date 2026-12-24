use super::super::invitations_fake::{Running, Server, answer, invitation, start};
use super::*;
use std::prelude::v1::test;

fn open(running: &Running) -> Session {
    Session::open_token(
        &format!("{}/.well-known/jmap", running.origin),
        "token",
        None,
        "",
        crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap()),
    )
    .unwrap()
}
fn names(l: &Listed<ShareInvitation>) -> Vec<&str> {
    l.list.iter().map(|i| i.name.as_str()).collect()
}

#[test]
fn other_peoples_text_is_one_bounded_line() {
    let mut v = invitation("I1", "x", "2026-12-20T10:00:00Z");
    v["name"] = json!("Wo\u{202e}rk\n\u{0}now");
    v["comment"] = json!(format!(
        "Hi\r\n\r\n<b>there</b>\u{2066} {}",
        "é".repeat(9_000)
    ));
    v["owner"] = json!({ "name": " \n ", "email": "bo@example.com" });
    let i = ShareInvitation::read(&v).unwrap();
    assert_eq!(i.name, "Work now");
    assert!(i.comment.starts_with("Hi <b>there</b> é"), "{}", i.comment);
    assert!(i.comment.len() <= MAX_COMMENT);
    assert_eq!(
        (i.from.as_str(), i.address.as_str()),
        ("bo@example.com", "bo@example.com")
    );
    assert_eq!(i.access, Some(Access::ReadWrite));
}

#[test]
fn what_cant_be_shown_or_answered_is_left_out() {
    let with = |key: &str, value: Value| {
        let mut v = invitation("I1", "x", "2026-12-20T10:00:00Z");
        v[key] = value;
        ShareInvitation::read(&v)
    };
    assert!(with("id", json!("")).is_none());
    assert!(with("id", json!("a\nb")).is_none());
    assert!(with("id", json!("x".repeat(256))).is_none());
    assert!(with("objectType", json!("Spaceship")).is_none());
    assert!(with("objectType", json!(7)).is_none());
    let notes = with("objectType", Value::Null).unwrap();
    assert_eq!((notes.shared, notes.access), (Shared::Untyped, None));
    let mut unsaid = answer("R1", "x", true, "");
    unsaid["accepted"] = Value::Null;
    assert!(ShareAnswer::read(&unsaid).is_none());
}

#[test]
fn invitations_are_followed_by_their_changes() {
    let running = start(Server::default());
    let s = open(&running);
    running.lock().put(
        "ShareInvitation",
        invitation("I1", "Work", "2026-12-20T10:00:00Z"),
    );
    running.lock().put(
        "ShareInvitation",
        invitation("I2", "Trips", "2026-12-21T10:00:00Z"),
    );
    let first: Listed<ShareInvitation> = s.follow_shares(&Listed::default()).unwrap();
    assert_eq!(names(&first), ["Trips", "Work"]);
    assert_eq!(running.lock().called("ShareInvitation/changes").len(), 0);

    running.lock().remove("ShareInvitation", "I2");
    running.lock().put(
        "ShareInvitation",
        invitation("I3", "Team", "2026-12-22T10:00:00Z"),
    );
    let next = s.follow_shares(&first).unwrap();
    assert_eq!(names(&next), ["Team", "Work"]);
    assert_eq!(running.lock().called("ShareInvitation/query").len(), 1);
    let gets = running.lock().called("ShareInvitation/get");
    assert_eq!(gets.last().unwrap()["ids"], json!(["I3"]));

    // A state too old to tell from: all of them again.
    let state = running.lock().state;
    running.lock().oldest = state + 1;
    assert_eq!(names(&s.follow_shares(&next).unwrap()), ["Team", "Work"]);
    assert_eq!(running.lock().called("ShareInvitation/query").len(), 2);
}

#[test]
fn more_than_are_kept_are_read_again_whole() {
    let running = start(Server::default());
    let s = open(&running);
    for n in 0..=MAX_LISTED {
        let created = format!("2026-12-20T10:{:02}:{:02}Z", n / 60, n % 60);
        let i = invitation(&format!("I{n}"), &n.to_string(), &created);
        running.lock().put("ShareInvitation", i);
    }
    let first: Listed<ShareInvitation> = s.follow_shares(&Listed::default()).unwrap();
    assert_eq!((first.list.len(), first.state.as_str()), (MAX_LISTED, ""));
    assert_eq!(first.list[0].name, MAX_LISTED.to_string());
    running.lock().remove("ShareInvitation", "I50");
    let next = s.follow_shares(&first).unwrap();
    assert!(
        next.list.iter().any(|i| i.name == "0"),
        "the oldest has room now"
    );
}

#[test]
fn only_a_server_with_the_capability_is_asked() {
    let running = start(Server {
        offered: false,
        ..Default::default()
    });
    let s = open(&running);
    assert_eq!(s.share_comment_length(), None);
    assert!(
        s.follow_shares::<ShareInvitation>(&Listed::default())
            .is_err()
    );
    assert!(s.answer_share_invitation("I1", true, "").is_err());
    assert!(running.lock().calls.is_empty());
    assert!(
        !s.push_types(&Push::MAIL_AND_PIM)
            .iter()
            .any(|t| t.starts_with("ShareInv"))
    );
    let change = r#"{"@type":"StateChange","changed":{"a2":{"ShareInvitation":"9"}}}"#;
    assert!(!s.heard(change, &Push::MAIL_AND_PIM).any());

    // Named by the server but not for the sign-in's account.
    let mut v = json!({
        "capabilities": { SHARE_INVITATIONS: {} },
        "accounts": { "a2": { "accountCapabilities": {} } },
        "primaryAccounts": { SHARE_INVITATIONS: "a2" },
    });
    assert_eq!(offered(&v), None);
    v["accounts"]["a2"]["accountCapabilities"][SHARE_INVITATIONS] = json!({});
    assert_eq!(offered(&v), Some(("a2".into(), COMMENT_LENGTH)));
}

#[test]
fn pushes_of_invitations_are_asked_for_and_heard() {
    let running = start(Server::default());
    let s = open(&running);
    let types = s.push_types(&Push::MAIL_AND_PIM);
    assert!(
        TYPES.iter().all(|t| types.iter().any(|n| n == t)),
        "{types:?}"
    );
    assert!(
        !s.push_types(&Push::MAIL)
            .iter()
            .any(|t| TYPES.contains(&t.as_str()))
    );
    let change = |account: &str, kind: &str| {
        format!(r#"{{"@type":"StateChange","changed":{{"{account}":{{"{kind}":"9"}}}}}}"#)
    };
    for kind in TYPES {
        let heard = s.heard(&change("a2", kind), &Push::MAIL_AND_PIM);
        assert!(heard.invitations && heard.pim() && !heard.calendars);
        assert!(!s.heard(&change("a9", kind), &Push::MAIL_AND_PIM).any());
    }
}

#[test]
fn an_answer_is_sent_with_its_comment() {
    let running = start(Server::default());
    let s = open(&running);
    for id in ["I1", "I2", "I3"] {
        let i = invitation(id, "Work", "2026-12-20T10:00:00Z");
        running.lock().put("ShareInvitation", i);
    }
    let earlier = json!({ "id": "n0", "objectAccountId": "a3", "objectId": "c-other",
        "newRights": {}, "created": "2026-12-01T10:00:00Z" });
    running.lock().put("ShareNotification", earlier);
    assert!(s.answer_share_invitation("I1", false, "").unwrap());
    let sent = running.lock().called("ShareInvitation/respond");
    assert_eq!(sent[0]["responses"], json!({ "I1": { "accept": false } }));
    assert!(!s.stale());

    assert!(s.answer_share_invitation("I2", true, "Thanks").unwrap());
    let sent = running.lock().called("ShareInvitation/respond");
    assert_eq!(
        sent[1]["responses"],
        json!({ "I2": { "accept": true, "comment": "Thanks" } })
    );
    assert!(s.stale(), "the session gains an account");
    // The notification of the share just accepted goes, no other.
    let left = running.lock().objects["ShareNotification"].clone();
    assert_eq!(left.as_object().unwrap().keys().collect::<Vec<_>>(), ["n0"]);

    assert!(
        !s.answer_share_invitation("I2", true, "").unwrap(),
        "answered already"
    );
    running.lock().refuse = Some("forbidden");
    let e = s
        .answer_share_invitation("I3", true, "")
        .unwrap_err()
        .to_string();
    assert!(e.contains("Not you"), "{e}");
}

#[test]
fn answers_are_read_and_dismissed() {
    let running = start(Server::default());
    let s = open(&running);
    running.lock().put(
        "ShareInvitationAnswer",
        answer("R1", "Home", false, "Too many"),
    );
    let read: Listed<ShareAnswer> = s.follow_shares(&Listed::default()).unwrap();
    let a = &read.list[0];
    assert_eq!(
        (a.from.as_str(), a.accepted, a.comment.as_str()),
        ("Cy", false, "Too many")
    );
    s.dismiss_share_answer("R1").unwrap();
    s.dismiss_share_answer("R1").unwrap();
    assert!(s.follow_shares(&read).unwrap().list.is_empty());
}
