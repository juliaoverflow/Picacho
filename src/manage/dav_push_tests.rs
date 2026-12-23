use super::*;
use crate::manage::store::Store;
use std::sync::Arc;

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-dav-push-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(crate::manage::model::Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

const SUPPORT: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:P=\"https://bitfire.at/webdav-push\"><d:response><d:href>/cal/ana/work/</d:href><d:propstat><d:prop><P:transports><P:web-push/></P:transports><P:topic>T1</P:topic></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

fn message(topic: &str) -> String {
    format!(
        "<P:push-message xmlns:D=\"DAV:\" xmlns:P=\"https://bitfire.at/webdav-push\"><P:topic>{topic}</P:topic><P:content-update><D:sync-token>s-2</D:sync-token></P:content-update></P:push-message>"
    )
}

/// A source given an endpoint registers each calendar that offers push
/// with it; a push naming one's topic has the source read again; the
/// distributor dropping the endpoint removes the registrations.
#[test]
fn calendars_are_registered_and_pushes_have_them_read_again() -> Result<()> {
    let (port, server) = dav::test_server(3, |method, path, body| match (method, path) {
        ("PROPFIND", "/cal/ana/work/") => ("207 Multi-Status", SUPPORT.into()),
        ("POST", "/cal/ana/work/") => {
            assert!(
                body.contains("<P:push-resource>https://up.example/e1</P:push-resource>"),
                "{body}"
            );
            ("201 Created", "Location: /push/r1".into())
        }
        ("DELETE", "/push/r1") => ("204 No Content", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let (b, path) = backend()?;
    let work = format!("http://127.0.0.1:{port}/cal/ana/work/");
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    b.store.set_preference(
        "calendars",
        &serde_json::to_string(&[caldav::Calendar {
            href: work.clone(),
            name: "Work".into(),
            writable: true,
            ..Default::default()
        }])?,
    )?;
    let now = chrono::Utc::now().timestamp();
    b.keep_dav_push(&Kept {
        sources: vec![Source {
            kind: "calendar".into(),
            id: String::new(),
            token: "t1".into(),
            checked: now,
            offered: true,
            ..Default::default()
        }],
    })?;
    assert!(b.dav_push_known("t1") && b.push_known("t1"));
    assert!(!b.dav_push_known(""));
    assert_eq!(b.dav_push_tokens(), ["t1"]);
    assert!(!b.dav_push_live(Pim::Calendar, ""));

    b.web_push_endpoint("t1", "https://up.example/e1")?;
    let kept = b.dav_push_kept();
    let r = &kept.sources[0].registered[0];
    assert_eq!(
        (r.collection.as_str(), r.topic.as_str()),
        (work.as_str(), "T1")
    );
    assert_eq!(r.url, format!("http://127.0.0.1:{port}/push/r1"));
    assert!(r.expires >= now + LIFETIME);
    assert!(b.dav_push_live(Pim::Calendar, ""));
    // The same endpoint again, far from expiring: nothing is sent.
    b.dav_push_endpoint("t1", "https://up.example/e1")?;

    let keys = b.push_keys()?;
    let push = |text: &str| {
        crate::sync::webpush::encrypt_for_test(
            &keys.p256dh().unwrap(),
            &keys.auth(),
            text.as_bytes(),
        )
        .unwrap()
    };
    assert!(b.push_message("t1", &push(&message("T1")))?.is_none());
    assert_eq!(b.take_dav_pushed(), [(Pim::Calendar, String::new())]);
    assert!(b.take_dav_pushed().is_empty(), "each once");
    // Another collection's topic: nothing to read.
    b.web_push_message("t1", &push(&message("T9")))?;
    assert!(b.take_dav_pushed().is_empty());
    // Too large, or not a push message.
    assert!(
        b.dav_push_message("t1", &vec![0; super::jmap_push::MOST_PUSH + 1])
            .is_err()
    );
    assert!(b.dav_push_message("t1", &push("<x/>")).is_err());
    assert!(b.dav_push_message("t2", &push(&message("T1"))).is_err());
    // Carried without its message: read again all the same.
    assert!(b.dav_push_unread("t1") && !b.dav_push_unread("t2"));
    assert_eq!(b.take_dav_pushed().len(), 1);

    b.dav_push_unregistered("t1")?;
    assert!(!b.dav_push_known("t1"));
    server.join().unwrap();
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A source whose registration failed before it had an endpoint is given
/// a new token next time; one with an endpoint keeps its own.
#[test]
fn a_failed_registration_takes_a_new_token() -> Result<()> {
    let (b, path) = backend()?;
    b.keep_dav_push(&Kept {
        sources: vec![
            Source {
                kind: "calendar".into(),
                token: "t1".into(),
                ..Default::default()
            },
            Source {
                kind: "contacts".into(),
                token: "t2".into(),
                endpoint: "https://up.example/e2".into(),
                ..Default::default()
            },
        ],
    })?;
    b.web_push_registration_failed("t1")?;
    b.dav_push_registration_failed("t2")?;
    assert_eq!(b.dav_push_tokens(), ["t2"]);
    // Nothing kept is gone once turned off.
    b.dav_push_disable_all();
    assert!(b.dav_push_tokens().is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// In iOS's extension: a small source a push named is read at once (here
/// its server can't be reached, so it waits for the app); a large one, or
/// any once time is up, waits without a request.
#[test]
fn only_small_sources_are_read_in_the_extension() -> Result<()> {
    use std::sync::atomic::AtomicBool;
    let (b, path) = backend()?;
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let many: Vec<caldav::Stored> = (0..=MOST_IN_EXTENSION)
        .map(|i| caldav::Stored {
            event: crate::sync::ical::Event {
                uid: format!("e{i}"),
                ..Default::default()
            },
            href: format!("http://127.0.0.1:9/cal/e{i}.ics"),
            ..Default::default()
        })
        .collect();
    assert_eq!(b.kept_event_count(""), 0);
    b.note_dav_pushed(Pim::Calendar, "");
    let started = web_time::Instant::now();
    assert_eq!(b.read_small_pushed(&AtomicBool::new(false)), 0);
    assert!(started.elapsed() < EXTENSION_TIME);
    assert_eq!(
        b.take_dav_pushed(),
        [(Pim::Calendar, String::new())],
        "out of reach: left for the app"
    );
    b.store.set_records("calendar_events", &many)?;
    assert_eq!(b.kept_event_count(""), MOST_IN_EXTENSION + 1);
    b.note_dav_pushed(Pim::Calendar, "");
    assert_eq!(b.read_small_pushed(&AtomicBool::new(false)), 0);
    assert_eq!(b.take_dav_pushed().len(), 1, "too large: left for the app");
    b.store.set_records("calendar_events", &many[..1])?;
    b.note_dav_pushed(Pim::Calendar, "");
    assert_eq!(b.read_small_pushed(&AtomicBool::new(true)), 0);
    assert_eq!(
        b.take_dav_pushed().len(),
        1,
        "no time left: left for the app"
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
