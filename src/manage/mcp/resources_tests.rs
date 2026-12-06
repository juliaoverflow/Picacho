//! Resources' URIs read strictly and written back, the requests reading
//! them, and what Picacho's answers come to.
use super::*;
use crate::manage::automation::{ReadMessage, ThreadInfo};
use chrono::TimeZone as _;

fn describe(error: Failure, detail: &str) -> String {
    format!("{} {detail}", error.code())
}

#[test]
fn uris_are_read_and_written_back() {
    for (uri, resource) in [
        ("picacho://accounts", Resource::Accounts),
        ("picacho://calendar/upcoming", Resource::Upcoming),
        ("picacho://digest/today", Resource::DigestToday),
        (
            "picacho://mail/a1/m42",
            Resource::Mail {
                account: "a1".into(),
                id: "m42".into(),
            },
        ),
        (
            "picacho://thread/ana@example.com/INBOX%2F7%20x",
            Resource::Thread {
                account: "ana@example.com".into(),
                id: "INBOX/7 x".into(),
            },
        ),
    ] {
        assert_eq!(parse(uri), Ok(resource.clone()), "{uri}");
        assert_eq!(resource.uri(), uri);
    }
    // The scheme in any case; escapes in any case.
    assert_eq!(parse("PICACHO://accounts"), Ok(Resource::Accounts));
    assert_eq!(
        parse("picacho://mail/a1/%c3%a9"),
        Ok(Resource::Mail {
            account: "a1".into(),
            id: "é".into(),
        })
    );
    // What any id becomes reads back as it was.
    let odd = Resource::Mail {
        account: "a b/c".into(),
        id: "<x@y>?#%/é".into(),
    };
    assert_eq!(parse(&odd.uri()), Ok(odd));
}

#[test]
fn other_uris_name_nothing() {
    for uri in [
        "",
        "https://example.com/",
        "picacho:/accounts",
        "picacho://",
        "picacho://accounts/",
        "picacho://Accounts",
        "picacho://mail/a1",
        "picacho://mail/a1/m1/more",
        "picacho://calendar",
        "picacho://widget/draft",
    ] {
        assert_eq!(parse(uri), Err(BadUri::Unknown), "{uri}");
    }
    for uri in [
        "picacho://accounts?x=1",
        "picacho://accounts#top",
        "picacho://mail/a1/m 1",
        "picacho://mail/a1/m\n1",
        "picacho://mail/a1/é",
        "picacho://mail/a1/%",
        "picacho://mail/a1/%4",
        "picacho://mail/a1/%zz",
        "picacho://mail/a1/%ff",
        "picacho://mail/a1/%0A",
        "picacho://mail//m1",
        "picacho://mail/a1/%20",
    ] {
        assert_eq!(parse(uri), Err(BadUri::Malformed), "{uri}");
    }
    let long = format!(
        "picacho://mail/a1/{}",
        "m".repeat(automation::MAX_MESSAGE_ID + 1)
    );
    assert_eq!(parse(&long), Err(BadUri::Malformed));
    let longest = format!(
        "picacho://mail/a1/{}",
        "%41".repeat(automation::MAX_MESSAGE_ID)
    );
    assert!(parse(&longest).is_ok());
    assert_eq!(parse(&"x".repeat(MAX_URI + 1)), Err(BadUri::Malformed));
}

#[test]
fn each_is_read_by_its_operation() {
    let now = chrono::Local
        .with_ymd_and_hms(2026, 12, 5, 9, 30, 0)
        .unwrap();
    let request = |r: Resource| r.asked(now).unwrap();
    let accounts = request(Resource::Accounts);
    assert_eq!(accounts.client, Client::Mcp);
    assert!(
        matches!(accounts.request, Request::Accounts(ListRequest { limit, .. }) if limit == automation::MAX_LIST)
    );
    let mail = request(Resource::Mail {
        account: "a1".into(),
        id: " m1 ".into(),
    });
    assert!(matches!(&mail.request, Request::MessageGet(r) if r.id == "m1"));
    let thread = request(Resource::Thread {
        account: "a1".into(),
        id: "m1".into(),
    });
    assert!(matches!(&thread.request, Request::ThreadGet(r) if r.id == "m1"));
    match request(Resource::Upcoming).request {
        Request::CalendarEvents(events) => {
            let quarter = chrono::Local
                .with_ymd_and_hms(2026, 12, 5, 9, 30, 0)
                .unwrap();
            assert_eq!(events.from, Some(quarter.timestamp().to_string()));
            let later = chrono::Local
                .with_ymd_and_hms(2026, 12, 5, 9, 44, 59)
                .unwrap();
            match Resource::Upcoming.asked(later).unwrap().request {
                Request::CalendarEvents(e) => assert_eq!(e.from, events.from),
                other => panic!("{other:?}"),
            }
            assert_eq!(events.to, None);
        }
        other => panic!("{other:?}"),
    }
    // Watched: its fingerprint, recorded nowhere, for what reads alone.
    let watched = Resource::Thread {
        account: "a1".into(),
        id: "m1".into(),
    }
    .watch(now)
    .unwrap();
    assert!(watched.fingerprint);
    assert!(matches!(&watched.request, Request::ThreadGet(r) if r.id == "m1"));
    assert!(
        watched
            .requirements()
            .contains(&"protocol.fingerprint".to_owned())
    );
    match request(Resource::DigestToday).request {
        Request::DigestShow(digest) => assert_eq!(digest.day.as_deref(), Some("2026-12-05")),
        other => panic!("{other:?}"),
    }
}

fn message(id: &str, account: &str, email: &str) -> ReadMessage {
    ReadMessage {
        id: id.into(),
        account: account.into(),
        account_email: email.into(),
        ..ReadMessage::default()
    }
}

#[test]
fn a_message_is_given_only_under_its_account() {
    let answered = Answered::new(Reply::Message {
        message: Box::new(message("m1", "a1", "Ana@Example.com")),
    });
    for account in ["a1", "ana@example.com", "ANA@EXAMPLE.COM"] {
        let resource = Resource::Mail {
            account: account.into(),
            id: "m1".into(),
        };
        let contents = resource
            .contents(Id::Number(1), &answered, describe)
            .unwrap();
        let content = &contents["contents"][0];
        assert_eq!(content["uri"], resource.uri());
        assert_eq!(content["mimeType"], MIME);
        let data: Value = serde_json::from_str(content["text"].as_str().unwrap()).unwrap();
        assert_eq!(data["message"]["id"], "m1");
    }
    let elsewhere = Resource::Mail {
        account: "a2".into(),
        id: "m1".into(),
    };
    match *elsewhere
        .contents(Id::Number(1), &answered, describe)
        .unwrap_err()
    {
        Outgoing::Error { code, .. } => assert_eq!(code, RESOURCE_NOT_FOUND),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_conversation_is_judged_by_the_message_asked_for() {
    let thread = |messages: Vec<ReadMessage>| {
        Answered::new(Reply::Thread {
            thread: ThreadInfo {
                id: "m2".into(),
                ..ThreadInfo::default()
            },
            messages,
            untrusted_content: true,
        })
    };
    let resource = |account: &str| Resource::Thread {
        account: account.into(),
        id: "m2".into(),
    };
    let both = thread(vec![message("m1", "a9", "x@y"), message("m2", "a1", "a@b")]);
    assert!(
        resource("a1")
            .contents(Id::Number(1), &both, describe)
            .is_ok()
    );
    assert!(
        resource("a9")
            .contents(Id::Number(1), &both, describe)
            .is_err()
    );
    // Left out of a long one: the first message's account.
    let first = thread(vec![message("m1", "a1", "a@b")]);
    assert!(
        resource("a1")
            .contents(Id::Number(1), &first, describe)
            .is_ok()
    );
    assert!(
        resource("a1")
            .contents(Id::Number(1), &thread(vec![]), describe)
            .is_err()
    );
}

#[test]
fn refusals_say_why() {
    let refused_with = |failure: Failure, detail: &str| {
        let answered = Answered::new(Reply::failed(failure, detail));
        *Resource::Accounts
            .contents(Id::Text("r".into()), &answered, describe)
            .unwrap_err()
    };
    match refused_with(Failure::Locked, "") {
        Outgoing::Error {
            id,
            code,
            data,
            message,
        } => {
            assert_eq!(id, Some(Id::Text("r".into())));
            assert_eq!(code, REFUSED);
            assert_eq!(message, "locked ");
            assert_eq!(data, Some(json!({"code": "locked"})));
        }
        other => panic!("{other:?}"),
    }
    match refused_with(Failure::Scope, "read_body\n") {
        Outgoing::Error { data, .. } => {
            assert_eq!(data, Some(json!({"code": "scope", "detail": "read_body "})))
        }
        other => panic!("{other:?}"),
    }
    for (failure, expected) in [
        (Failure::NoSuchMessage, RESOURCE_NOT_FOUND),
        (Failure::NoSuchAccount, RESOURCE_NOT_FOUND),
        (Failure::BadRequest, INVALID_PARAMS),
        (Failure::Paused, REFUSED),
    ] {
        match refused_with(failure, "") {
            Outgoing::Error { code, .. } => assert_eq!(code, expected, "{failure:?}"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn resources_and_templates_are_listed() {
    let listed = list(Version::LATEST);
    let uris: Vec<&str> = listed["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    assert_eq!(
        uris,
        [
            "picacho://accounts",
            "picacho://calendar/upcoming",
            "picacho://digest/today"
        ]
    );
    for uri in uris {
        assert!(parse(uri).is_ok());
    }
    let templates = templates(Version::LATEST);
    let templates: Vec<&str> = templates["resourceTemplates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            assert_eq!(r["mimeType"], MIME);
            assert!(r["title"].is_string());
            r["uriTemplate"].as_str().unwrap()
        })
        .collect();
    assert_eq!(
        templates,
        [
            "picacho://mail/{account}/{id}",
            "picacho://thread/{account}/{id}"
        ]
    );
    // Titles from 2025-06-18.
    assert!(list(Version::OLDEST)["resources"][0].get("title").is_none());
}
