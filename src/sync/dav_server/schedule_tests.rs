// Scheduling what apps write (RFC 6638): invitations, updates and
// cancellations as the organizer, answers as an attendee, each one's part
// of a repeating event, the outcome kept as SCHEDULE-STATUS, and the
// Schedule-Tag that answers alone don't change.
use super::super::tests::{Repo, ask, body};
use super::*;

const ME: &str = "me@example.com";
const AT: &str = "/dav/calendars/cal1/m1.ics";

const MEETING: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Test//EN\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Berlin\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:m1\r\nDTSTAMP:20261101T000000Z\r\nDTSTART;TZID=Europe/Berlin:20261201T100000\r\nDTEND;TZID=Europe/Berlin:20261201T110000\r\nSUMMARY:Planning\r\nORGANIZER;CN=Me:mailto:me@example.com\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:me@example.com\r\nATTENDEE;CN=\"Doe; Amy\";PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:amy@example.org\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:Bob@Example.org\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

fn scheduling(addresses: &[&str]) -> Repo {
    let repo = Repo::with(&[]);
    {
        let mut m = repo.0.lock().unwrap();
        m.scheduling = true;
        m.addresses = addresses.iter().map(|a| (*a).to_owned()).collect();
    }
    repo
}

fn put(repo: &Repo, text: &str, headers: &[(&str, &str)]) -> Response {
    let mut r = Request {
        method: "PUT".into(),
        path: AT.into(),
        body: text.as_bytes().to_vec(),
        ..Default::default()
    };
    for (name, value) in headers {
        let v = Some((*value).to_owned());
        match *name {
            "If-Schedule-Tag-Match" => r.if_schedule_tag_match = v,
            "Schedule-Reply" => r.schedule_reply = v,
            _ => unreachable!("{name}"),
        }
    }
    handle(repo, &r)
}

fn delete(repo: &Repo, headers: &[(&str, &str)]) -> Response {
    let mut r = Request {
        method: "DELETE".into(),
        path: AT.into(),
        ..Default::default()
    };
    for (name, value) in headers {
        let v = Some((*value).to_owned());
        match *name {
            "If-Schedule-Tag-Match" => r.if_schedule_tag_match = v,
            "Schedule-Reply" => r.schedule_reply = v,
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

fn sent(repo: &Repo) -> Vec<Outgoing> {
    std::mem::take(&mut repo.0.lock().unwrap().sent)
}

fn kept(repo: &Repo) -> String {
    crate::sync::ical::unfold(&body(&ask(repo, "GET", AT, None, ""))).join("\n")
}

#[test]
fn the_organizers_changes_invite_update_and_cancel() {
    let repo = scheduling(&[ME]);
    let options = ask(&repo, "OPTIONS", "/dav/", None, "");
    assert!(
        header(&options, "DAV")
            .unwrap()
            .ends_with(", calendar-auto-schedule")
    );

    let r = put(&repo, MEETING, &[]);
    assert_eq!(r.status, 201, "{}", body(&r));
    let tag = header(&r, "Schedule-Tag").unwrap().to_owned();
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].method, "REQUEST");
    assert_eq!(out[0].from, ME);
    assert_eq!(out[0].to, ["amy@example.org", "bob@example.org"]);
    let text = crate::sync::ical::unfold(&out[0].text).join("\n");
    assert!(text.contains("METHOD:REQUEST") && text.contains("BEGIN:VTIMEZONE"));
    assert!(!text.contains("VALARM") && !text.contains("SCHEDULE-STATUS"));
    assert!(!text.contains("DTSTAMP:20261101T000000Z") && text.contains("DTSTAMP:"));
    assert!(text.contains("PRODID:-//Test//EN"));
    let k = kept(&repo);
    assert!(
        k.contains("ATTENDEE;SCHEDULE-STATUS=1.1;CN=\"Doe; Amy\""),
        "{k}"
    );
    assert!(k.contains("ATTENDEE;SCHEDULE-STATUS=1.1;PARTSTAT=NEEDS-ACTION:mailto:Bob"));
    assert!(k.contains("ATTENDEE;PARTSTAT=ACCEPTED:mailto:me@example.com"));
    let get = ask(&repo, "GET", AT, None, "");
    assert_eq!(header(&get, "Schedule-Tag"), Some(tag.as_str()));

    // An answer noted (PARTSTAT) changes nothing to schedule: the same tag.
    let answered = MEETING.replace(
        "PARTSTAT=NEEDS-ACTION;RSVP=TRUE",
        "PARTSTAT=ACCEPTED;SCHEDULE-STATUS=2.0",
    );
    let r = put(&repo, &answered, &[("If-Schedule-Tag-Match", &tag)]);
    assert_eq!(r.status, 204, "{}", body(&r));
    assert!(sent(&repo).is_empty());
    assert_eq!(header(&r, "Schedule-Tag"), Some(tag.as_str()));
    // What the app gave of the status isn't kept; the server's is.
    let k = kept(&repo);
    assert!(
        !k.contains("SCHEDULE-STATUS=2.0") && k.contains("SCHEDULE-STATUS=1.1;CN=\"Doe; Amy\""),
        "{k}"
    );

    // A change that matters is sent again; the tag moves.
    let moved = answered.replace("20261201T100000", "20261202T100000");
    assert_eq!(
        put(&repo, &moved, &[("If-Schedule-Tag-Match", &tag)]).status,
        204
    );
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].to.len(), 2);
    assert_eq!(
        put(&repo, &moved, &[("If-Schedule-Tag-Match", &tag)]).status,
        412
    );

    // Bob taken off: told it's cancelled; Amy told who's coming now.
    let without_bob = moved.replace(
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:Bob@Example.org\r\n",
        "",
    );
    assert_eq!(put(&repo, &without_bob, &[]).status, 204);
    let out = sent(&repo);
    let cancel = out.iter().find(|m| m.method == "CANCEL").unwrap();
    assert_eq!(cancel.to, ["bob@example.org"]);
    assert!(cancel.text.contains("STATUS:CANCELLED") && cancel.text.contains("METHOD:CANCEL"));
    assert_eq!(
        out.iter().find(|m| m.method == "REQUEST").unwrap().to,
        ["amy@example.org"]
    );

    // Someone who can't be reached: the copy says so.
    repo.0
        .lock()
        .unwrap()
        .unreachable
        .push("carl@example.org".into());
    let with_carl = without_bob.replace(
        "SUMMARY:Planning\r\n",
        "SUMMARY:Planning\r\nATTENDEE:mailto:carl@example.org\r\n",
    );
    let r = put(&repo, &with_carl, &[]);
    assert_eq!(r.status, 204);
    let k = kept(&repo);
    assert!(
        k.contains("ATTENDEE;SCHEDULE-STATUS=5.1:mailto:carl@example.org"),
        "{k}"
    );
    // Sent again where asked, though nothing changed.
    let forced = with_carl.replace(
        "ATTENDEE:mailto:carl@example.org",
        "ATTENDEE;SCHEDULE-FORCE-SEND=REQUEST:mailto:carl@example.org",
    );
    sent(&repo);
    assert_eq!(put(&repo, &forced, &[]).status, 204);
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].to, ["carl@example.org"]);
    assert!(!kept(&repo).contains("SCHEDULE-FORCE-SEND"));

    // Deleted: everyone's told.
    assert_eq!(
        delete(&repo, &[("If-Schedule-Tag-Match", "\"other\"")]).status,
        412
    );
    assert_eq!(delete(&repo, &[]).status, 204);
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].method, "CANCEL");
    assert_eq!(out[0].to, ["amy@example.org", "carl@example.org"]);
}

#[test]
fn an_attendees_answers_go_to_the_organizer() {
    let invited = MEETING
        .replace(
            "CN=Me:mailto:me@example.com",
            "CN=Boss:mailto:boss@example.com",
        )
        .replace(
            "PARTSTAT=ACCEPTED:mailto:me@example.com",
            "PARTSTAT=ACCEPTED:mailto:boss@example.com",
        );
    let repo = scheduling(&["Amy@example.org"]);
    // Put in the calendar as it came: nothing to say yet.
    assert_eq!(put(&repo, &invited, &[]).status, 201);
    assert!(sent(&repo).is_empty());
    let accepted = invited.replace(
        "PARTSTAT=NEEDS-ACTION;RSVP=TRUE",
        "PARTSTAT=ACCEPTED;RSVP=TRUE",
    );
    assert_eq!(put(&repo, &accepted, &[]).status, 204);
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].method, "REPLY");
    assert_eq!(out[0].from, "amy@example.org");
    assert_eq!(out[0].to, ["boss@example.com"]);
    let text = crate::sync::ical::unfold(&out[0].text).join("\n");
    assert!(text.contains("METHOD:REPLY"));
    assert!(
        text.contains("ATTENDEE;CN=\"Doe; Amy\";PARTSTAT=ACCEPTED:mailto:amy@example.org"),
        "{text}"
    );
    assert!(!text.contains("Bob") && !text.contains("RSVP") && !text.contains("VALARM"));
    assert!(text.contains("ORGANIZER;CN=Boss:mailto:boss@example.com"));
    assert!(kept(&repo).contains("ORGANIZER;SCHEDULE-STATUS=1.1;CN=Boss"));
    // An alarm of one's own isn't an answer.
    let alarm = accepted.replace("TRIGGER:-PT10M", "TRIGGER:-PT30M");
    assert_eq!(put(&repo, &alarm, &[]).status, 204);
    assert!(sent(&repo).is_empty());

    // Deleted quietly, then deleted declining.
    assert_eq!(delete(&repo, &[("Schedule-Reply", "F")]).status, 204);
    assert!(sent(&repo).is_empty());
    assert_eq!(put(&repo, &accepted, &[]).status, 201);
    sent(&repo);
    assert_eq!(delete(&repo, &[]).status, 204);
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert!(out[0].text.contains("PARTSTAT=DECLINED"), "{}", out[0].text);

    // An organizer's own copy where the server doesn't schedule for it.
    let repo = scheduling(&[ME]);
    let by_app = MEETING
        .replace("ORGANIZER;CN=Me", "ORGANIZER;SCHEDULE-AGENT=CLIENT;CN=Me")
        .replace("RSVP=TRUE", "RSVP=TRUE;SCHEDULE-STATUS=1.2");
    assert_eq!(put(&repo, &by_app, &[]).status, 201);
    assert!(sent(&repo).is_empty());
    assert!(kept(&repo).contains("SCHEDULE-STATUS=1.2"));
    // Nor where the repository doesn't send.
    let repo = Repo::with(&[]);
    repo.0.lock().unwrap().addresses = vec![ME.into()];
    let r = put(&repo, MEETING, &[]);
    assert_eq!(r.status, 201);
    assert_eq!(header(&r, "Schedule-Tag"), None);
    assert!(sent(&repo).is_empty());
    assert!(!kept(&repo).contains("SCHEDULE-STATUS"));
    assert!(
        !header(&ask(&repo, "OPTIONS", "/dav/", None, ""), "DAV")
            .unwrap()
            .contains("auto-schedule")
    );
}

const SERIES: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:s1\r\nDTSTART;TZID=Europe/Berlin:20261201T100000\r\nRRULE:FREQ=WEEKLY\r\nSUMMARY:Weekly\r\nORGANIZER:mailto:me@example.com\r\nATTENDEE:mailto:amy@example.org\r\nATTENDEE:mailto:bob@example.org\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:s1\r\nRECURRENCE-ID;TZID=Europe/Berlin:20261208T100000\r\nDTSTART;TZID=Europe/Berlin:20261208T120000\r\nSUMMARY:Weekly, moved\r\nORGANIZER:mailto:me@example.com\r\nATTENDEE:mailto:amy@example.org\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:s1\r\nRECURRENCE-ID;TZID=Europe/Berlin:20261215T100000\r\nDTSTART;TZID=Europe/Berlin:20261215T100000\r\nSUMMARY:Weekly, guest\r\nORGANIZER:mailto:me@example.com\r\nATTENDEE:mailto:carl@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn each_attendee_gets_their_part_of_a_series() {
    let o = Object::read(SERIES);
    assert_eq!(
        o.recipients("me@example.com"),
        ["amy@example.org", "bob@example.org", "carl@example.org"]
    );
    let bob = o.part_of("bob@example.org");
    assert_eq!(bob.len(), 1);
    let master = bob[0].lines.join("\n");
    assert!(
        master.contains("EXDATE;TZID=Europe/Berlin:20261208T100000"),
        "{master}"
    );
    assert!(master.contains("EXDATE;TZID=Europe/Berlin:20261215T100000"));
    let amy = o.part_of("amy@example.org");
    assert_eq!(amy.len(), 2);
    assert!(
        amy[0]
            .lines
            .join("\n")
            .contains("EXDATE;TZID=Europe/Berlin:20261215T100000")
    );
    let carl = o.part_of("carl@example.org");
    assert_eq!(carl.len(), 1);
    assert_eq!(carl[0].rid().as_deref(), Some("20261215T100000"));

    // Changing Carl's repeat tells Carl alone.
    let repo = scheduling(&[ME]);
    assert_eq!(put(&repo, SERIES, &[]).status, 201);
    assert_eq!(sent(&repo).iter().map(|m| m.to.len()).sum::<usize>(), 3);
    let changed = SERIES.replace("Weekly, guest", "Weekly, with a guest");
    assert_eq!(put(&repo, &changed, &[]).status, 204);
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].to, ["carl@example.org"]);

    // Too many to tell is refused before anything's kept.
    let crowd: String = (0..=MAX_RECIPIENTS)
        .map(|i| format!("ATTENDEE:mailto:guest{i}@example.org\r\n"))
        .collect();
    let big = MEETING.replace(
        "SUMMARY:Planning\r\n",
        &format!("SUMMARY:Planning\r\n{crowd}"),
    );
    let repo = scheduling(&[ME]);
    let r = put(&repo, &big, &[]);
    assert_eq!(r.status, 403);
    assert!(body(&r).contains("max-attendees-per-instance"));
    assert!(sent(&repo).is_empty());
    assert_eq!(ask(&repo, "GET", AT, None, "").status, 404);
}

#[test]
fn content_lines_are_read_with_their_quotes() {
    let line = "ATTENDEE;CN=\"Doe; Amy: Ltd\";PARTSTAT=ACCEPTED;RSVP=TRUE:mailto:a@b.c";
    assert_eq!(param(line, "cn").as_deref(), Some("Doe; Amy: Ltd"));
    assert_eq!(address(parts(line).1), "a@b.c");
    assert_eq!(
        without_params(line, &["rsvp", "PARTSTAT"]),
        "ATTENDEE;CN=\"Doe; Amy: Ltd\":mailto:a@b.c"
    );
    assert_eq!(
        with_param(line, "PARTSTAT", "DECLINED"),
        "ATTENDEE;PARTSTAT=DECLINED;CN=\"Doe; Amy: Ltd\";RSVP=TRUE:mailto:a@b.c"
    );
    assert_eq!(
        with_param("ORGANIZER:mailto:x@y", "SCHEDULE-STATUS", "1.1"),
        "ORGANIZER;SCHEDULE-STATUS=1.1:mailto:x@y"
    );
    assert!(deliverable("mailto:Amy@Example.org"));
    assert!(!deliverable("mailto:amy@example.org>\r\nBcc: x@y"));
    assert!(!deliverable("not an address"));
    assert!(valid_status("1.1") && valid_status("3.7") && valid_status("2.0.1"));
    assert!(!valid_status("9.9") && !valid_status("1.") && !valid_status("1.1;x"));
    // The tag doesn't follow answers, stamps or alarms; it follows times.
    let t = tag(MEETING).unwrap();
    let answered = MEETING
        .replace("NEEDS-ACTION;RSVP=TRUE", "ACCEPTED")
        .replace("DTSTAMP:20261101T000000Z", "DTSTAMP:20261105T000000Z")
        .replace("TRIGGER:-PT10M", "TRIGGER:-PT1H");
    assert_eq!(tag(&answered), Some(t.clone()));
    assert_ne!(tag(&MEETING.replace("T100000", "T090000")), Some(t));
    assert_eq!(tag(super::super::tests::EVENT), None);
}

#[test]
fn someone_taken_off_one_repeat_is_told_of_that_repeat_alone() {
    let repo = scheduling(&[ME]);
    assert_eq!(put(&repo, SERIES, &[]).status, 201);
    sent(&repo);
    // Bob left out of the 22nd: an override naming Amy alone.
    let without_bob = SERIES.replace(
        "END:VCALENDAR\r\n",
        "BEGIN:VEVENT\r\nUID:s1\r\nRECURRENCE-ID;TZID=Europe/Berlin:20261222T100000\r\nDTSTART;TZID=Europe/Berlin:20261222T100000\r\nSUMMARY:Weekly\r\nORGANIZER:mailto:me@example.com\r\nATTENDEE:mailto:amy@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    );
    assert_eq!(put(&repo, &without_bob, &[]).status, 204);
    let out = sent(&repo);
    let to_bob: Vec<&Outgoing> = out
        .iter()
        .filter(|m| m.to.contains(&"bob@example.org".to_owned()))
        .collect();
    assert_eq!(to_bob.len(), 1, "{out:#?}");
    assert_eq!(to_bob[0].method, "CANCEL");
    let text = crate::sync::ical::unfold(&to_bob[0].text).join("\n");
    assert!(
        text.contains("RECURRENCE-ID;TZID=Europe/Berlin:20261222T100000"),
        "{text}"
    );
    assert!(text.contains("STATUS:CANCELLED") && !text.contains("RRULE"));
    assert!(
        !out.iter()
            .any(|m| m.to.contains(&"carl@example.org".to_owned()))
    );

    // Back in it: invited again.
    assert_eq!(put(&repo, SERIES, &[]).status, 204);
    let out = sent(&repo);
    assert!(
        out.iter()
            .any(|m| m.method == "REQUEST" && m.to.contains(&"bob@example.org".to_owned()))
    );
}

const INVITED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:i1\r\nDTSTAMP:20261101T000000Z\r\nDTSTART:20261201T100000Z\r\nDTEND:20261201T110000Z\r\nRRULE:FREQ=WEEKLY\r\nSUMMARY:Review\r\nSEQUENCE:2\r\nORGANIZER:mailto:boss@example.com\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:amy@example.org\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.org\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn an_attendee_changes_only_their_own_part() {
    let repo = scheduling(&["amy@example.org"]);
    assert_eq!(put(&repo, INVITED, &[]).status, 201);
    let refused = |text: &str| {
        let r = put(&repo, text, &[]);
        assert_eq!(r.status, 403, "{text}");
        assert!(body(&r).contains("allowed-attendee-scheduling-object-change"));
    };
    refused(&INVITED.replace("SUMMARY:Review", "SUMMARY:Mine now"));
    refused(&INVITED.replace("T100000Z", "T120000Z"));
    refused(&INVITED.replace("ATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.org\r\n", ""));
    // Their answer, alarms, TRANSP, X- properties, and a delegate.
    let own = INVITED
        .replace("PARTSTAT=NEEDS-ACTION", "PARTSTAT=ACCEPTED;RSVP=FALSE")
        .replace(
            "SUMMARY:Review\r\n",
            "SUMMARY:Review\r\nTRANSP:TRANSPARENT\r\nX-APP-COLOR:red\r\nDTSTAMP:20261105T000000Z\r\n",
        )
        .replace(
            "END:VEVENT",
            "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT",
        )
        .replace(
            "ORGANIZER:",
            "ATTENDEE;DELEGATED-FROM=\"mailto:amy@example.org\":mailto:cy@example.org\r\nORGANIZER:",
        );
    let r = put(&repo, &own, &[]);
    assert_eq!(r.status, 204, "{}", body(&r));
    sent(&repo);
    // One repeat declined: an override at the master's time.
    let one = own.replace(
        "END:VCALENDAR",
        "BEGIN:VEVENT\r\nUID:i1\r\nRECURRENCE-ID:20261208T100000Z\r\nDTSTART:20261208T100000Z\r\nDTEND:20261208T110000Z\r\nSUMMARY:Review\r\nSEQUENCE:2\r\nORGANIZER:mailto:boss@example.com\r\nATTENDEE;PARTSTAT=DECLINED:mailto:amy@example.org\r\nATTENDEE;PARTSTAT=ACCEPTED:mailto:bob@example.org\r\nATTENDEE;DELEGATED-FROM=\"mailto:amy@example.org\":mailto:cy@example.org\r\nTRANSP:TRANSPARENT\r\nEND:VEVENT\r\nEND:VCALENDAR",
    );
    let r = put(&repo, &one, &[]);
    assert_eq!(r.status, 204, "{}", body(&r));
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert!(out[0].text.contains("PARTSTAT=DECLINED"));
    // Moved, it isn't theirs to move.
    refused(&one.replace("DTSTART:20261208T100000Z", "DTSTART:20261208T150000Z"));
    // A repeat left out may stay out, not come back.
    let left_out = one.replace(
        "RRULE:FREQ=WEEKLY\r\n",
        "RRULE:FREQ=WEEKLY\r\nEXDATE:20261215T100000Z\r\n",
    );
    assert_eq!(put(&repo, &left_out, &[]).status, 204);
    refused(&one);
    // An override taken away only with its repeat left out.
    refused(&own.replace(
        "RRULE:FREQ=WEEKLY\r\n",
        "RRULE:FREQ=WEEKLY\r\nEXDATE:20261215T100000Z\r\n",
    ));
    let gone = own.replace(
        "RRULE:FREQ=WEEKLY\r\n",
        "RRULE:FREQ=WEEKLY\r\nEXDATE:20261215T100000Z,20261208T100000Z\r\n",
    );
    assert_eq!(put(&repo, &gone, &[]).status, 204);
    // The organizer's own copy changes freely.
    let repo = scheduling(&["boss@example.com"]);
    assert_eq!(put(&repo, INVITED, &[]).status, 201);
    assert_eq!(
        put(
            &repo,
            &INVITED.replace("SUMMARY:Review", "SUMMARY:Renamed"),
            &[]
        )
        .status,
        204
    );
}

#[test]
fn the_phones_apps_writes_are_scheduled_too() {
    let repo = scheduling(&[ME]);
    let etag = write_scheduled(&repo, "cal1", "m1.ics", MEETING, &Condition::New).unwrap();
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].method, "REQUEST");
    assert!(kept(&repo).contains("SCHEDULE-STATUS=1.1"));
    remove_scheduled(&repo, "cal1", "m1.ics", Some(&etag)).unwrap();
    let out = sent(&repo);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].method, "CANCEL");
    // Address books aren't scheduled.
    write_scheduled(
        &repo,
        "book1",
        "c.vcf",
        super::super::tests::CARD,
        &Condition::New,
    )
    .unwrap();
    assert!(sent(&repo).is_empty());
}
