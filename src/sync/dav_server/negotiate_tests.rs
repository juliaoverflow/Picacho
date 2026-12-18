// Items in the form asked for (jCal, xCal, jCard, xCard), taken in any of
// them; `Prefer`; `propname`; data in depth 1 listings; and the
// collection properties apps read: description, time zone, quota.
use super::super::tests::{CARD, EVENT, Repo, ask, body};
use super::*;

fn header<'a>(r: &'a Response, name: &str) -> Option<&'a str> {
    r.headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

#[test]
fn accept_picks_the_form_by_quality_and_how_specific_it_is() {
    use Form::*;
    let cal = |a: &str| accepted(Some(a), Kind::Calendar).form;
    assert_eq!(accepted(None, Kind::Calendar), Wanted::TEXT);
    assert_eq!(cal(""), Text);
    assert_eq!(cal("application/calendar+json"), Json);
    assert_eq!(cal("application/calendar+xml, text/calendar;q=0.5"), Xml);
    assert_eq!(
        cal("text/calendar;q=0.4, application/calendar+json;q=0.9"),
        Json
    );
    // A tie goes to text.
    assert_eq!(cal("application/calendar+json, text/calendar"), Text);
    assert_eq!(cal("*/*"), Text);
    // `application/*` names JSON and XML alike: JSON first.
    assert_eq!(cal("application/*"), Json);
    // Refused outright, and the more specific range wins over `*/*`.
    assert_eq!(cal("text/calendar;q=0, */*;q=0.5"), Json);
    assert_eq!(cal("image/png"), Text);
    assert_eq!(cal("application/calendar+json;q=nonsense"), Text);
    let card = |a: &str| accepted(Some(a), Kind::AddressBook).form;
    assert_eq!(card("application/vcard+json"), Json);
    assert_eq!(card("application/vcard+xml;q=1, text/vcard;q=0.1"), Xml);
    // Another kind's type isn't this kind's.
    assert_eq!(card("application/calendar+json"), Text);
    assert_eq!(Form::of("text/x-vcard", Kind::AddressBook), Some(Text));
    assert_eq!(
        Form::of("text/calendar; charset=utf-8", Kind::Calendar),
        Some(Text)
    );
    assert_eq!(Form::of("text/vcard", Kind::Calendar), None);
    // vCard text in the version asked for, the better of two.
    let version = |a: &str| accepted(Some(a), Kind::AddressBook).version;
    assert_eq!(version("text/vcard; version=3.0"), Some("3.0"));
    assert_eq!(
        version("text/vcard;version=3.0;q=0.4, text/vcard;version=4.0"),
        Some("4.0")
    );
    assert_eq!(version("text/vcard"), None);
    assert_eq!(version("*/*"), None);
    // A version not offered isn't that form.
    assert_eq!(
        card("text/vcard; version=2.1, application/vcard+json;q=0.5"),
        Json
    );
    assert_eq!(
        Wanted {
            form: Text,
            version: Some("4.0")
        }
        .content_type(Kind::AddressBook),
        "text/vcard; charset=utf-8; version=4.0"
    );
    // Bounded: ranges past the most read are ignored.
    let many = format!(
        "{}application/calendar+json",
        "x/y;q=0.1, ".repeat(MAX_ACCEPT_RANGES)
    );
    assert_eq!(cal(&many), Text);
}

#[test]
fn items_are_given_and_taken_as_json_and_xml() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT), ("book1", "c1.vcf", CARD)]);
    let get = |path: &str, accept: &str| {
        handle(
            &repo,
            &Request {
                method: "GET".into(),
                path: path.into(),
                accept: Some(accept.into()),
                ..Default::default()
            },
        )
    };
    let r = get("/dav/calendars/cal1/e1.ics", "application/calendar+json");
    assert_eq!(r.status, 200);
    assert!(
        header(&r, "Content-Type")
            .unwrap()
            .starts_with("application/calendar+json")
    );
    assert_eq!(header(&r, "Vary"), Some("Accept"));
    let json: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
    assert_eq!(json[0], "vcalendar");
    let plain = ask(&repo, "GET", "/dav/calendars/cal1/e1.ics", None, "");
    // Every form has the item's ETag.
    assert_eq!(header(&r, "ETag"), header(&plain, "ETag"));

    let r = get("/dav/calendars/cal1/e1.ics", "application/calendar+xml");
    assert!(body(&r).contains("urn:ietf:params:xml:ns:icalendar-2.0"));
    assert!(body(&r).contains("Lunch &lt;&amp; talk&gt;"));
    let r = get("/dav/addressbooks/book1/c1.vcf", "application/vcard+json");
    let json: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
    assert_eq!(json[0], "vcard");
    let r = get("/dav/addressbooks/book1/c1.vcf", "application/vcard+xml");
    assert!(body(&r).contains("urn:ietf:params:xml:ns:vcard-4.0"));

    // Written as jCal, kept as text; read back as jCal again.
    let jcal = crate::sync::jcal::to_jcal(&EVENT.replace("e1", "e2"))
        .unwrap()
        .to_string();
    let put = |path: &str, ct: &str, data: &str| {
        handle(
            &repo,
            &Request {
                method: "PUT".into(),
                path: path.into(),
                content_type: Some(ct.into()),
                body: data.as_bytes().to_vec(),
                ..Default::default()
            },
        )
    };
    let r = put(
        "/dav/calendars/cal1/e2.ics",
        "application/calendar+json",
        &jcal,
    );
    assert_eq!(r.status, 201, "{}", body(&r));
    let kept = body(&ask(&repo, "GET", "/dav/calendars/cal1/e2.ics", None, ""));
    assert!(
        kept.starts_with("BEGIN:VCALENDAR") && kept.contains("UID:e2"),
        "{kept}"
    );
    let xcard =
        crate::sync::jcal::from_text(crate::sync::jcal::XCARD_TYPE, &CARD.replace("c1", "c2"))
            .unwrap();
    let r = put(
        "/dav/addressbooks/book1/c2.vcf",
        "application/vcard+xml",
        &xcard,
    );
    assert_eq!(r.status, 201, "{}", body(&r));
    assert!(
        body(&ask(
            &repo,
            "GET",
            "/dav/addressbooks/book1/c2.vcf",
            None,
            ""
        ))
        .contains("UID:c2")
    );
    // Another kind's form, or data not in the form said, is refused.
    let r = put(
        "/dav/calendars/cal1/e3.ics",
        "application/vcard+json",
        &jcal,
    );
    assert_eq!(r.status, 415);
    let r = put(
        "/dav/calendars/cal1/e3.ics",
        "application/calendar+json",
        "{nope",
    );
    assert_eq!(r.status, 400);
    assert!(body(&r).contains("valid-calendar-data"));

    // A card in the vCard version asked for.
    let r = get("/dav/addressbooks/book1/c1.vcf", "text/vcard; version=3.0");
    assert!(
        body(&r).contains("VERSION:3.0") && body(&r).contains("N:;;;;"),
        "{}",
        body(&r)
    );
    assert_eq!(
        header(&r, "Content-Type"),
        Some("text/vcard; charset=utf-8; version=3.0")
    );
    let report = r#"<card:addressbook-multiget xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><card:address-data content-type="text/vcard" version="3.0"/></d:prop><d:href>/dav/addressbooks/book1/c1.vcf</d:href></card:addressbook-multiget>"#;
    let b = body(&ask(
        &repo,
        "REPORT",
        "/dav/addressbooks/book1/",
        Some(1),
        report,
    ));
    assert!(b.contains("VERSION:3.0"), "{b}");
    let b = body(&ask(
        &repo,
        "REPORT",
        "/dav/addressbooks/book1/",
        Some(1),
        &report.replace("3.0", "4.0"),
    ));
    assert!(b.contains("VERSION:4.0"));

    // A report's data in the form it asks for.
    let multiget = r#"<c:calendar-multiget xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data content-type="application/calendar+json" version="2.0"/></d:prop><d:href>/dav/calendars/cal1/e1.ics</d:href></c:calendar-multiget>"#;
    let r = ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), multiget);
    assert_eq!(r.status, 207);
    assert!(
        body(&r).contains("<c:calendar-data>[&quot;vcalendar&quot;"),
        "{}",
        body(&r)
    );
    let unknown = multiget.replace("application/calendar+json", "text/html");
    let r = ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), &unknown);
    assert_eq!(r.status, 403);
    assert!(body(&r).contains("supported-calendar-data"));
    let wrong_version = multiget.replace("version=\"2.0\"", "version=\"1.0\"");
    assert_eq!(
        ask(
            &repo,
            "REPORT",
            "/dav/calendars/cal1/",
            Some(1),
            &wrong_version
        )
        .status,
        403
    );

    // What's taken is said.
    let props = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><c:supported-calendar-data/><card:supported-address-data/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        props,
    ));
    assert!(
        b.contains("<c:calendar-data content-type=\"application/calendar+json\" version=\"2.0\"/>")
    );
    assert!(
        b.contains("<c:calendar-data content-type=\"application/calendar+xml\" version=\"2.0\"/>")
    );
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/addressbooks/book1/",
        Some(0),
        props,
    ));
    assert!(b.contains(
        "<card:address-data-type content-type=\"application/vcard+json\" version=\"4.0\"/>"
    ));
    assert!(b.contains("<card:address-data-type content-type=\"text/vcard\" version=\"3.0\"/>"));
}

#[test]
fn depth_one_listings_carry_each_items_data_where_asked() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT), ("book1", "c1.vcf", CARD)]);
    let asked = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop></d:propfind>"#;
    let r = ask(&repo, "PROPFIND", "/dav/calendars/cal1/", Some(1), asked);
    assert_eq!(r.status, 207);
    let b = body(&r);
    assert!(b.contains("<c:calendar-data>BEGIN:VCALENDAR"), "{b}");
    assert!(b.contains("SUMMARY:Lunch &lt;&amp; talk&gt;"));
    let asked = r#"<d:propfind xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><card:address-data content-type="application/vcard+json"/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/addressbooks/book1/",
        Some(1),
        asked,
    ));
    assert!(b.contains("<card:address-data>[&quot;vcard&quot;"), "{b}");
    // Not asked: not read.
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(1),
        r#"<d:propfind xmlns:d="DAV:"><d:prop><d:getetag/></d:prop></d:propfind>"#,
    ));
    assert!(!b.contains("BEGIN:VCALENDAR"));
}

#[test]
fn propname_names_what_each_resource_has() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    repo.0.lock().unwrap().dead.insert(
        ("cal1".into(), String::new()),
        vec![DeadProp {
            ns: "urn:x".into(),
            name: "mine".into(),
            value: "secret value".into(),
        }],
    );
    let names = r#"<d:propfind xmlns:d="DAV:"><d:propname/></d:propfind>"#;
    let r = ask(&repo, "PROPFIND", "/dav/calendars/cal1/", Some(0), names);
    assert_eq!(r.status, 207);
    let b = body(&r);
    for name in [
        "resourcetype xmlns",
        "displayname xmlns",
        "sync-token xmlns",
        "supported-calendar-data xmlns",
        "calendar-description xmlns",
        "calendar-timezone xmlns",
        "quota-used-bytes xmlns",
        "mine xmlns:x",
    ] {
        assert!(b.contains(name), "{name}: {b}");
    }
    // Names alone: no values, and nothing not found.
    assert!(!b.contains("Work &amp; play") && !b.contains("secret value"));
    assert!(!b.contains("404 Not Found") && !b.contains(":calendar-data xmlns"));
    assert!(!b.contains("getetag"));
    let r = ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/e1.ics",
        Some(0),
        names,
    );
    let b = body(&r);
    assert!(b.contains("getetag xmlns") && b.contains("getcontenttype xmlns"));
    assert!(!b.contains("sync-token"));

    // allprop's include adds those named.
    let all = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:allprop/><d:include><c:calendar-timezone-id/></d:include></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        all,
    ));
    assert!(b.contains("<c:calendar-timezone-id>Europe/Berlin</c:calendar-timezone-id>"));
    assert!(b.contains("secret value"));
    assert_eq!(
        ask(&repo, "PROPFIND", "/dav/", Some(0), "<d:propfind").status,
        400
    );
}

#[test]
fn collections_say_what_they_are_for_their_zone_and_room() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let asked = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><c:calendar-description/><card:addressbook-description/><c:calendar-timezone/><c:calendar-timezone-id/><d:quota-used-bytes/><d:quota-available-bytes/><c:schedule-calendar-transp/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        asked,
    ));
    assert!(b.contains("<c:calendar-description>Plans &amp; errands</c:calendar-description>"));
    assert!(b.contains("<c:calendar-timezone-id>Europe/Berlin</c:calendar-timezone-id>"));
    let zone = b
        .split("<c:calendar-timezone>")
        .nth(1)
        .and_then(|z| z.split("</c:calendar-timezone>").next())
        .unwrap();
    assert!(zone.starts_with("BEGIN:VCALENDAR") && zone.contains("TZID:Europe/Berlin"));
    assert_eq!(zone.matches("BEGIN:VTIMEZONE").count(), 1);
    assert!(b.contains(&format!(
        "<d:quota-used-bytes>{}</d:quota-used-bytes>",
        EVENT.len()
    )));
    assert!(b.contains("<d:quota-available-bytes>1000000</d:quota-available-bytes>"));
    assert!(b.contains("<c:schedule-calendar-transp><c:opaque/></c:schedule-calendar-transp>"));
    // An address book has no calendar's properties, nor a description
    // where it has none.
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/addressbooks/book1/",
        Some(0),
        asked,
    ));
    assert!(!b.contains("<c:calendar-timezone>") && !b.contains("<card:addressbook-description>"));
    assert!(b.contains("<d:quota-used-bytes>0</d:quota-used-bytes>"));
    // A home's: its collections' together.
    let b = body(&ask(&repo, "PROPFIND", "/dav/calendars/", Some(0), asked));
    assert!(b.contains(&format!(
        "<d:quota-used-bytes>{}</d:quota-used-bytes>",
        EVENT.len()
    )));
    assert!(b.contains("<d:quota-available-bytes>1000000</d:quota-available-bytes>"));

    // A time zone set must be one; an app's description is kept.
    let set = |prop: &str| {
        format!(
            r#"<d:propertyupdate xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:set><d:prop>{prop}</d:prop></d:set></d:propertyupdate>"#
        )
    };
    let r = ask(
        &repo,
        "PROPPATCH",
        "/dav/calendars/cal1/",
        None,
        &set(
            "<c:calendar-timezone>BEGIN:VCALENDAR\nBEGIN:VEVENT\nEND:VEVENT\nEND:VCALENDAR</c:calendar-timezone>",
        ),
    );
    assert!(body(&r).contains("valid-calendar-data") && body(&r).contains("403"));
    let r = ask(
        &repo,
        "PROPPATCH",
        "/dav/calendars/cal1/",
        None,
        &set("<c:calendar-timezone-id>Mars/Olympus</c:calendar-timezone-id>"),
    );
    assert!(body(&r).contains("valid-timezone"));
    let zone = crate::sync::ical::vtimezone("Asia/Tokyo", 2026..=2026).unwrap();
    let r = ask(
        &repo,
        "PROPPATCH",
        "/dav/calendars/cal1/",
        None,
        &set(&format!(
            "<c:calendar-timezone>BEGIN:VCALENDAR\r\n{zone}END:VCALENDAR\r\n</c:calendar-timezone><c:calendar-description>Mine</c:calendar-description>"
        )),
    );
    assert!(!body(&r).contains("403"), "{}", body(&r));
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        asked,
    ));
    assert!(b.contains("Asia/Tokyo") && b.contains(">Mine</"));
}

#[test]
fn prefer_leaves_out_what_isnt_wanted() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let asked = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:displayname/><x:nothing xmlns:x="urn:x"/></d:prop></d:propfind>"#;
    let propfind = |prefer: Option<&str>, brief: Option<&str>| {
        handle(
            &repo,
            &Request {
                method: "PROPFIND".into(),
                path: "/dav/calendars/cal1/".into(),
                depth: Some(1),
                body: asked.as_bytes().to_vec(),
                prefer: prefer.map(Into::into),
                brief: brief.map(Into::into),
                ..Default::default()
            },
        )
    };
    let full = propfind(None, None);
    assert!(body(&full).contains("404 Not Found"));
    assert_eq!(header(&full, "Preference-Applied"), None);
    let minimal = propfind(Some("return=minimal"), None);
    assert!(!body(&minimal).contains("404"), "{}", body(&minimal));
    assert!(body(&minimal).contains("<d:displayname>Work &amp; play</d:displayname>"));
    assert_eq!(
        header(&minimal, "Preference-Applied"),
        Some("return=minimal")
    );
    assert!(header(&minimal, "Vary").unwrap().contains("Prefer"));
    assert!(body(&minimal).contains("<d:propstat><d:prop><d:getetag>"));
    let only_items = propfind(Some("depth-noroot, return=\"minimal\""), None);
    let b = body(&only_items);
    assert!(!b.contains("<d:href>/dav/calendars/cal1/</d:href>"), "{b}");
    assert!(b.contains("<d:href>/dav/calendars/cal1/e1.ics</d:href>"));
    assert_eq!(
        header(&only_items, "Preference-Applied"),
        Some("return=minimal, depth-noroot")
    );
    assert!(!body(&propfind(None, Some("t"))).contains("404"));
    // The first `return` is taken.
    assert!(
        body(&propfind(
            Some("return=representation, return=minimal"),
            None
        ))
        .contains("404")
    );

    // A report, the same.
    let r = handle(
        &repo,
        &Request {
            method: "REPORT".into(),
            path: "/dav/calendars/cal1/".into(),
            body: br#"<c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><x:nothing xmlns:x="urn:x"/></d:prop></c:calendar-query>"#.to_vec(),
            prefer: Some("return=minimal".into()),
            ..Default::default()
        },
    );
    assert_eq!(r.status, 207);
    assert!(!body(&r).contains("404") && body(&r).contains("getetag"));

    // A PROPPATCH that changes everything says nothing more.
    let patch = r#"<d:propertyupdate xmlns:d="DAV:"><d:set><d:prop><x:mine xmlns:x="urn:x">1</x:mine></d:prop></d:set></d:propertyupdate>"#;
    let r = handle(
        &repo,
        &Request {
            method: "PROPPATCH".into(),
            path: "/dav/calendars/cal1/".into(),
            body: patch.as_bytes().to_vec(),
            prefer: Some("return=minimal".into()),
            ..Default::default()
        },
    );
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty());

    // A PUT answered with what was kept, in the form asked for.
    let r = handle(
        &repo,
        &Request {
            method: "PUT".into(),
            path: "/dav/calendars/cal1/e1.ics".into(),
            body: EVENT.replace("Lunch", "Dinner").into_bytes(),
            prefer: Some("return=representation".into()),
            accept: Some("application/calendar+json".into()),
            ..Default::default()
        },
    );
    assert_eq!(r.status, 200, "{}", body(&r));
    assert!(body(&r).contains("Dinner") && body(&r).starts_with("[\"vcalendar\""));
    assert_eq!(
        header(&r, "Content-Location"),
        Some("/dav/calendars/cal1/e1.ics")
    );
    assert_eq!(
        header(&r, "Preference-Applied"),
        Some("return=representation")
    );
    let r = handle(
        &repo,
        &Request {
            method: "PUT".into(),
            path: "/dav/addressbooks/book1/new.vcf".into(),
            body: CARD.as_bytes().to_vec(),
            prefer: Some("return=representation".into()),
            ..Default::default()
        },
    );
    assert_eq!(r.status, 201);
    assert_eq!(body(&r), CARD);
    assert!(
        header(&r, "Content-Type")
            .unwrap()
            .starts_with("text/vcard")
    );
    let r = ask(&repo, "PUT", "/dav/addressbooks/book1/new.vcf", None, CARD);
    assert_eq!(r.status, 204);
    assert!(r.body.is_empty());
}
