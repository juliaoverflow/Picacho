use super::*;

/// Apple's `calendar-order` lists calendars as the account's other apps
/// do: lowest first, those without one after them in the server's order.
#[test]
fn calendars_come_in_the_order_the_account_keeps() -> Result<()> {
    let cal = |href: &str, name: &str, order: &str| {
        let order = if order.is_empty() {
            String::new()
        } else {
            format!("<a:calendar-order>{order}</a:calendar-order>")
        };
        format!(
            "<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>{name}</d:displayname>{order}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"
        )
    };
    let listing = format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:a=\"http://apple.com/ns/ical/\">{}{}{}{}{}<d:response><d:href>/cal/gone/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Bad</d:displayname><a:calendar-order>0</a:calendar-order></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response></d:multistatus>",
        cal("/cal/a/", "Unordered", ""),
        cal("/cal/b/", "Third", "7"),
        cal("/cal/c/", "First", " -2 "),
        cal("/cal/d/", "Second", "3.4"),
        cal("/cal/e/", "Also unordered", "soon"),
    );
    let (port, handle) = dav::test_server(1, move |method, path, body| {
        assert_eq!((method, path), ("PROPFIND", "/.well-known/caldav"));
        assert!(body.contains("<a:calendar-order/>"), "{body}");
        ("207 Multi-Status", listing.clone())
    });
    let srv = Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    };
    let tls = crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?);
    let cals = calendars(&srv, "secret", tls)?;
    let got: Vec<(&str, Option<i64>)> = cals.iter().map(|c| (c.name.as_str(), c.order)).collect();
    assert_eq!(
        got,
        [
            ("First", Some(-2)),
            ("Second", Some(3)),
            ("Third", Some(7)),
            ("Unordered", None),
            ("Also unordered", None),
            ("gone", None),
        ]
    );
    handle.join().unwrap();
    Ok(())
}

/// A calendar made here is placed after the others where they have an
/// order; a server that won't keep it has the calendar all the same.
#[test]
fn a_new_calendar_goes_after_the_others() -> Result<()> {
    let (port, handle) = dav::test_server(7, |method, path, body| {
        match (method, path) {
        ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/.well-known/caldav</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/</d:href></c:calendar-home-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into()),
        ("MKCALENDAR", _) => {
            assert!(!body.contains("calendar-order"), "{body}");
            ("201 Created", String::new())
        }
        ("PROPPATCH", _) => {
            assert!(body.contains("<c:calendar-order>8</c:calendar-order>"), "{body}");
            assert!(body.contains("xmlns:c=\"http://apple.com/ns/ical/\""), "{body}");
            ("403 Forbidden", String::new())
        }
        _ => ("404 Not Found", String::new()),
    }
    });
    let srv = Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    };
    let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let setup = dav::CollectionSetup {
        order: Some(8),
        ..Default::default()
    };
    let made = create_calendar(&srv, "secret", tls(), "Trips", "", &setup)?;
    assert_eq!(made.order, Some(8));
    // Without an order, none is set.
    create_calendar(&srv, "secret", tls(), "Plain", "", &Default::default())?;
    let seen = handle.join().unwrap();
    assert_eq!(seen.iter().filter(|(m, ..)| m == "PROPPATCH").count(), 1);
    Ok(())
}
