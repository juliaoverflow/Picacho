// POST: items added where the server names them, free/busy from the
// outbox, and files kept for calendar items (added, replaced, removed, for
// every repeat or some), served back and copied with their items.
use super::super::tests::{CARD, EVENT, Repo, ask, body};
use super::*;

fn post(repo: &Repo, path: &str, query: &str, headers: &[(&str, &str)], body: &[u8]) -> Response {
    let mut r = Request {
        method: "POST".into(),
        path: path.into(),
        query: query.into(),
        host: Some("127.0.0.1:30123".into()),
        body: body.to_vec(),
        ..Default::default()
    };
    for (name, value) in headers {
        let v = Some((*value).to_owned());
        match *name {
            "Content-Type" => r.content_type = v,
            "Content-Disposition" => r.content_disposition = v,
            _ => unreachable!("{name}"),
        }
    }
    handle(repo, &r)
}

fn header<'a>(r: &'a Response, name: &str) -> Option<&'a str> {
    r.headers
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

#[test]
fn add_member_names_the_item_itself() {
    let repo = Repo::with(&[]);
    let props = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:add-member/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/addressbooks/book1/",
        Some(0),
        props,
    ));
    assert!(b.contains("<d:add-member><d:href>/dav/addressbooks/book1/?add-member</d:href>"));
    let r = post(
        &repo,
        "/dav/addressbooks/book1/",
        "add-member",
        &[],
        CARD.as_bytes(),
    );
    assert_eq!(r.status, 201, "{}", body(&r));
    let at = header(&r, "Location").unwrap();
    assert!(at.starts_with("/dav/addressbooks/book1/") && at.ends_with(".vcf"));
    assert_eq!(body(&ask(&repo, "GET", at, None, "")), CARD);
    // As PUT has it: the right kind, in a collection there.
    assert_eq!(
        post(
            &repo,
            "/dav/calendars/cal1/",
            "add-member",
            &[],
            CARD.as_bytes()
        )
        .status,
        415
    );
    assert_eq!(
        post(
            &repo,
            "/dav/calendars/none/",
            "add-member",
            &[],
            EVENT.as_bytes()
        )
        .status,
        409
    );
    assert_eq!(
        post(&repo, "/dav/calendars/cal1/", "", &[], b"<x/>").status,
        415
    );
    assert_eq!(post(&repo, "/dav/", "", &[], b"").status, 405);
}

const FREE_BUSY: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VFREEBUSY\r\nUID:fb-1\r\nDTSTAMP:20261201T000000Z\r\nDTSTART:20261201T000000Z\r\nDTEND:20261202T000000Z\r\nORGANIZER:mailto:Ana@example.org\r\nATTENDEE:mailto:ana@example.org\r\nATTENDEE:mailto:stranger@example.org\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n";

#[test]
fn the_outbox_answers_free_busy_for_each_attendee() {
    let repo = Repo::with(&[]);
    {
        let mut m = repo.0.lock().unwrap();
        m.addresses = vec!["ana@example.org".into()];
        // Busy 09:00–10:00, and from before the day asked into it.
        m.busy.insert(
            "ana@example.org".into(),
            vec![
                (1_796_115_600, 1_796_119_200),
                (1_796_068_800, 1_796_086_800),
            ],
        );
    }
    let props = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><c:schedule-outbox-URL/><c:schedule-inbox-URL/><c:calendar-user-address-set/><c:calendar-user-type/></d:prop></d:propfind>"#;
    let b = body(&ask(&repo, "PROPFIND", "/dav/principal/", Some(0), props));
    assert!(b.contains("<c:schedule-outbox-URL><d:href>/dav/outbox/</d:href>"));
    assert!(b.contains("<c:schedule-inbox-URL><d:href>/dav/inbox/</d:href>"));
    assert!(b.contains("<d:href>mailto:ana@example.org</d:href>"));
    let inbox = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/inbox/",
        Some(1),
        r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:resourcetype/><c:schedule-default-calendar-URL/></d:prop></d:propfind>"#,
    ));
    assert!(inbox.contains("<c:schedule-inbox/>"));
    assert!(
        inbox.contains("<c:schedule-default-calendar-URL><d:href>/dav/calendars/cal1/</d:href>")
    );

    let r = post(
        &repo,
        "/dav/outbox/",
        "",
        &[("Content-Type", "text/calendar")],
        FREE_BUSY.as_bytes(),
    );
    assert_eq!(r.status, 200, "{}", body(&r));
    let b = body(&r);
    let answers: Vec<&str> = b.split("<c:response>").skip(1).collect();
    assert_eq!(answers.len(), 2);
    assert!(answers[0].contains("mailto:ana@example.org") && answers[0].contains("2.0;Success"));
    let unfolded = answers[0].replace("\r\n ", "");
    assert!(
        unfolded.contains("FREEBUSY;FBTYPE=BUSY:20261201T090000Z/20261201T100000Z,20261201T000000Z/20261201T010000Z"),
        "{b}"
    );
    assert!(answers[0].contains("METHOD:REPLY") && answers[0].contains("UID:fb-1"));
    assert!(answers[1].contains("3.7;Invalid calendar user"));

    let refused = |text: &str| body(&post(&repo, "/dav/outbox/", "", &[], text.as_bytes()));
    assert!(refused(&FREE_BUSY.replace("Ana@", "eve@")).contains("organizer-allowed"));
    assert!(
        refused(&FREE_BUSY.replace("METHOD:REQUEST", "METHOD:PUBLISH"))
            .contains("valid-scheduling-message")
    );
    assert!(
        refused(&FREE_BUSY.replace("DTEND:20261202", "DTEND:20281202"))
            .contains("valid-scheduling-message")
    );
    assert!(
        refused(&FREE_BUSY.replace("VFREEBUSY", "VEVENT")).contains("valid-scheduling-message")
    );
    let many: String = (0..=MAX_ATTENDEES)
        .map(|i| format!("ATTENDEE:mailto:p{i}@example.org\r\n"))
        .collect();
    assert!(
        refused(&FREE_BUSY.replace("END:VFREEBUSY", &format!("{many}END:VFREEBUSY")))
            .contains("max-attendees")
    );
    assert_eq!(
        post(
            &repo,
            "/dav/outbox/",
            "",
            &[("Content-Type", "text/plain")],
            FREE_BUSY.as_bytes()
        )
        .status,
        415
    );
}

const SERIES: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:s1\r\nDTSTART:20261201T090000Z\r\nDTEND:20261201T100000Z\r\nRRULE:FREQ=DAILY;COUNT=5\r\nSUMMARY:Stand-up\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn files_are_added_replaced_and_removed_for_every_repeat_or_some() {
    let repo = Repo::with(&[("cal1", "s1.ics", SERIES)]);
    let item = "/dav/calendars/cal1/s1.ics";
    let added = post(
        &repo,
        item,
        "action=attachment-add",
        &[
            ("Content-Type", "text/plain; charset=utf-8"),
            (
                "Content-Disposition",
                "attachment; filename*=UTF-8''agenda%20%C3%A9.txt",
            ),
        ],
        b"Agenda",
    );
    assert_eq!(added.status, 201, "{}", body(&added));
    let first = header(&added, "Cal-Managed-ID").unwrap().to_owned();
    assert!(header(&added, "ETag").is_some());
    let text = body(&ask(&repo, "GET", item, None, ""));
    let unfolded = text.replace("\r\n ", "");
    assert!(unfolded.contains(&format!(
        "ATTACH;MANAGED-ID={first};FILENAME=\"agenda é.txt\";FMTTYPE=text/plain;SIZE=6:http://127.0.0.1:30123/dav/attachments/{first}/agenda%20%C3%A9.txt"
    )), "{text}");
    // Before the alarm: among the event's own properties.
    assert!(unfolded.find("ATTACH").unwrap() < unfolded.find("BEGIN:VALARM").unwrap());
    let got = ask(
        &repo,
        "GET",
        &format!("/dav/attachments/{first}/agenda.txt"),
        None,
        "",
    );
    assert_eq!(got.body, b"Agenda");
    assert_eq!(header(&got, "Content-Type"), Some("text/plain"));
    assert!(
        header(&got, "Content-Disposition")
            .unwrap()
            .contains("filename*=UTF-8''agenda%20%C3%A9%2Etxt")
    );
    assert_eq!(
        ask(
            &repo,
            "GET",
            "/dav/attachments/0123456789abcdef0123456789abcdef/x",
            None,
            ""
        )
        .status,
        404
    );

    // A second, for the third repeat alone: made an override of its own.
    let only = post(
        &repo,
        item,
        "action=attachment-add&rid=20261203T090000Z",
        &[("Content-Disposition", "attachment; filename=\"slides.pdf\"")],
        b"%PDF",
    );
    assert_eq!(only.status, 201, "{}", body(&only));
    let second = header(&only, "Cal-Managed-ID").unwrap().to_owned();
    let text = body(&ask(&repo, "GET", item, None, "")).replace("\r\n ", "");
    assert!(
        text.contains("RECURRENCE-ID:20261203T090000Z")
            && text.contains("DTSTART:20261203T090000Z")
    );
    assert!(text.contains("DURATION:PT3600S"));
    let override_part = &text[text.find("RECURRENCE-ID").unwrap()..];
    assert!(
        override_part.contains(&second) && override_part.contains(&first),
        "copied from the master"
    );
    assert!(!override_part.contains("RRULE"));
    assert!(!text[..text.find("RECURRENCE-ID").unwrap()].contains(&second));
    let too_many = vec!["20261203T090000Z"; MAX_RIDS + 1].join(",");
    assert!(
        body(&post(
            &repo,
            item,
            &format!("action=attachment-add&rid={too_many}"),
            &[],
            b"x"
        ))
        .contains("valid-rid-parameter")
    );
    // No such repeat.
    assert!(
        body(&post(
            &repo,
            item,
            "action=attachment-add&rid=20261230T090000Z",
            &[],
            b"x"
        ))
        .contains("valid-rid-parameter")
    );

    // Replaced: a new id, the old file gone where nothing names it.
    let replaced = post(
        &repo,
        item,
        &format!("action=attachment-update&managed-id={second}"),
        &[("Content-Disposition", "attachment; filename=slides2.pdf")],
        b"%PDF-2",
    );
    assert_eq!(replaced.status, 200, "{}", body(&replaced));
    let third = header(&replaced, "Cal-Managed-ID").unwrap().to_owned();
    assert_ne!(third, second);
    assert!(!repo.0.lock().unwrap().files.contains_key(&second));
    assert!(
        body(&ask(&repo, "GET", item, None, ""))
            .replace("\r\n ", "")
            .contains("slides2.pdf")
    );

    // Removed from the master only: the override still names it, so it's
    // kept; then from every component, and it's gone.
    let removed = post(
        &repo,
        item,
        &format!("action=attachment-remove&managed-id={first}&rid=M"),
        &[],
        b"",
    );
    assert_eq!(removed.status, 204);
    assert!(repo.0.lock().unwrap().files.contains_key(&first));
    let removed = post(
        &repo,
        item,
        &format!("action=attachment-remove&managed-id={first}"),
        &[],
        b"",
    );
    assert_eq!(removed.status, 204);
    assert!(!repo.0.lock().unwrap().files.contains_key(&first));
    assert!(!body(&ask(&repo, "GET", item, None, "")).contains(&first));
    assert!(
        body(&post(
            &repo,
            item,
            &format!("action=attachment-remove&managed-id={first}"),
            &[],
            b""
        ))
        .contains("valid-managed-id")
    );
    assert_eq!(post(&repo, item, "action=other", &[], b"").status, 400);
    assert_eq!(post(&repo, item, "", &[], b"").status, 400);
    assert_eq!(
        post(&repo, item, &"a".repeat(MAX_QUERY + 1), &[], b"").status,
        414
    );

    // A copy gets files of its own.
    repo.make(Kind::Calendar, "cal2", "Other", &["VEVENT".into()])
        .unwrap();
    let copied = handle(
        &repo,
        &Request {
            method: "COPY".into(),
            path: item.into(),
            destination: Some("/dav/calendars/cal2/s1.ics".into()),
            host: Some("localhost:1".into()),
            ..Default::default()
        },
    );
    assert_eq!(copied.status, 201);
    let copy = body(&ask(&repo, "GET", "/dav/calendars/cal2/s1.ics", None, ""));
    let ids = managed_ids(&copy);
    assert_eq!(ids.len(), 1);
    assert_ne!(ids[0], third);
    assert_eq!(repo.0.lock().unwrap().files[&ids[0]].collection, "cal2");

    let props = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><c:max-attachment-size/><c:max-attachments-per-resource/><c:managed-attachments-server-URL/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        props,
    ));
    assert!(b.contains(&format!("<c:max-attachment-size>{MAX_BODY}<")));
    assert!(b.contains("<c:managed-attachments-server-URL/>"));
}

#[test]
fn request_details_are_read_carefully() {
    assert_eq!(
        file_name(Some("attachment; filename=\"../../etc/passwd\"")),
        "attachment"
    );
    assert_eq!(
        file_name(Some("attachment; filename=\"a/b\\\\c:d;e.txt\"")),
        "abcd"
    );
    assert_eq!(
        file_name(Some("attachment; filename=\".hidden\"")),
        "attachment"
    );
    assert_eq!(file_name(None), "attachment");
    assert_eq!(media_type(Some("Text/HTML; charset=x")), "text/html");
    assert_eq!(
        media_type(Some("x\r\ninjected: 1")),
        "application/octet-stream"
    );
    assert_eq!(media_type(Some("a/b\"c")), "application/octet-stream");
    let r = Request {
        host: Some("evil.example\r\nX: y".into()),
        ..Default::default()
    };
    assert_eq!(host(&r), "localhost");
    assert!(attachment_id_ok("0123456789abcdef0123456789abcdef"));
    assert!(!attachment_id_ok("../etc"));
    assert_eq!(rid_time("20261203"), Some(1_796_256_000));
    assert_eq!(
        managed_ids(
            "BEGIN:VEVENT\r\nATTACH;MANAGED-ID=\"a\";FMTTYPE=x:ht\r\n tp://x\r\nATTACH:http://y\r\nEND:VEVENT\r\n"
        ),
        vec!["a".to_owned()]
    );
}

#[test]
fn your_availability_is_said_and_counted_in_your_free_busy() {
    const WEEKDAYS: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Test//EN\r\nBEGIN:VAVAILABILITY\r\nUID:a1\r\nDTSTAMP:20261101T000000Z\r\nBEGIN:AVAILABLE\r\nUID:a2\r\nDTSTAMP:20261101T000000Z\r\nDTSTART:20261130T090000Z\r\nDTEND:20261130T170000Z\r\nRRULE:FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR\r\nEND:AVAILABLE\r\nEND:VAVAILABILITY\r\nEND:VCALENDAR\r\n";
    let repo = Repo::with(&[]);
    {
        let mut m = repo.0.lock().unwrap();
        m.addresses = vec!["ana@example.org".into()];
        m.busy.insert(
            "ana@example.org".into(),
            vec![(1_796_115_600, 1_796_119_200)],
        );
        m.availability = Some(WEEKDAYS.into());
    }
    let props = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><c:calendar-availability/></d:prop></d:propfind>"#;
    let b = body(&ask(&repo, "PROPFIND", "/dav/inbox/", Some(0), props));
    assert!(
        b.contains("<c:calendar-availability>BEGIN:VCALENDAR"),
        "{b}"
    );
    assert!(b.contains("BEGIN:VAVAILABILITY"));
    // Not on the outbox, and it can't be set.
    let b = body(&ask(&repo, "PROPFIND", "/dav/outbox/", Some(0), props));
    assert!(b.contains("404 Not Found"));

    let r = post(
        &repo,
        "/dav/outbox/",
        "",
        &[("Content-Type", "text/calendar")],
        FREE_BUSY.as_bytes(),
    );
    assert_eq!(r.status, 200, "{}", body(&r));
    let b = crate::sync::ical::unfold(&body(&r).replace("&#13;", "")).join("\n");
    let ana = b.split("<c:response>").nth(1).unwrap();
    assert!(
        ana.contains("FREEBUSY;FBTYPE=BUSY-UNAVAILABLE:20261201T000000Z/20261201T090000Z,20261201T170000Z/20261202T000000Z"),
        "{ana}"
    );
    assert!(ana.contains("FREEBUSY;FBTYPE=BUSY:20261201T090000Z/20261201T100000Z"));
    // Someone else's isn't yours.
    let stranger = b.split("<c:response>").nth(2).unwrap();
    assert!(!stranger.contains("BUSY-UNAVAILABLE"));
}
