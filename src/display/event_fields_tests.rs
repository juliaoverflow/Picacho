use super::*;
use std::prelude::v1::test;

/// Each kind of row reads back what it shows.
#[test]
fn rows_read_back_what_they_show() {
    let p = read_participant("speaker: Bo Ek <bo@example.se>").unwrap();
    assert_eq!(
        (p.kind.as_str(), p.name.as_str(), p.address.as_str()),
        ("SPEAKER", "Bo Ek", "bo@example.se")
    );
    assert_eq!(write_participant(&p), "speaker: Bo Ek <bo@example.se>");
    let alone = read_participant("bo@example.se").unwrap();
    assert_eq!(
        (alone.name.as_str(), alone.address.as_str()),
        ("", "bo@example.se")
    );
    // A label that isn't a role is the name.
    let named = read_participant("Team: Blue").unwrap();
    assert_eq!(
        (named.kind.as_str(), named.name.as_str()),
        ("", "Team: Blue")
    );
    assert!(read_participant("speaker:").is_err());

    let place = read_place("parking, garage: Garage P3 <https://example.org/p3>").unwrap();
    assert_eq!(place.kinds, ["parking", "garage"]);
    assert_eq!(place.url, "https://example.org/p3");
    assert_eq!(
        write_place(&place),
        "parking, garage: Garage P3 <https://example.org/p3>"
    );
    // A name with a colon isn't taken for kinds.
    assert_eq!(read_place("Hall A: east wing").unwrap().kinds.len(), 0);

    let r = read_resource("projector: Beamer").unwrap();
    assert_eq!((r.kind.as_str(), r.name.as_str()), ("PROJECTOR", "Beamer"));
    assert_eq!(read_resource("room").unwrap().kind, "ROOM");

    let l = read_link("describedby: Agenda <https://example.com/a>").unwrap();
    assert_eq!(
        (
            l.rel.as_str(),
            l.label.as_str(),
            l.target.as_str(),
            l.kind.as_str()
        ),
        ("describedby", "Agenda", "https://example.com/a", "URI")
    );
    assert_eq!(read_link("https://example.com/b").unwrap().rel, "");
    assert_eq!(read_link("next: other-uid").unwrap().kind, "UID");
    assert!(read_link("two words").is_err());

    let rel = read_relation("finishtostart PT15M: other-uid").unwrap();
    assert_eq!(
        (rel.kind.as_str(), rel.gap, rel.target.as_str()),
        ("FINISHTOSTART", Some(900), "other-uid")
    );
    assert_eq!(write_relation(&rel), "finishtostart PT15M: other-uid");
    assert_eq!(
        read_relation("depends-on -PT1H: x").unwrap().gap,
        Some(-3600)
    );
    // Saying how it's related is needed.
    assert!(read_relation("other-uid").is_err());
    assert!(read_relation("friend: other-uid").is_err());

    let d = read_data("application/ld+json https://schema.org: {\"a\": 1}").unwrap();
    assert_eq!(
        (d.media_type.as_str(), d.schema.as_str(), d.is_uri),
        ("application/ld+json", "https://schema.org", false)
    );
    assert_eq!(
        write_data(&d),
        "application/ld+json https://schema.org: {\"a\": 1}"
    );
    let by_address = read_data("text/vcard: <https://example.org/v.vcf>").unwrap();
    assert!(by_address.is_uri);
    // RFC 9073 §6.6: inline data says its type and schema.
    assert!(read_data("{\"a\": 1}").is_err());

    let near = read_nearby("arrive: Office <geo:52.52,13.40>; Home").unwrap();
    assert_eq!(near.kind, "ARRIVE");
    assert_eq!(near.places.len(), 2);
    assert_eq!(near.places[0].url, "geo:52.52,13.40");
    assert_eq!(
        write_nearby(&near),
        "arrive: Office <geo:52.52,13.40>; Home"
    );
    assert_eq!(read_nearby("connect").unwrap().kind, "CONNECT");
    assert!(read_nearby("arrive:").is_err());
    assert!(read_nearby("tomorrow: Office").is_err());
}

/// A row shown unchanged is the item it showed, lines and all; a changed
/// one is read anew.
#[test]
fn unchanged_rows_keep_what_they_held() {
    let held = vec![Participant {
        kind: "SPEAKER".into(),
        name: "Bo Ek".into(),
        raw: "BEGIN:PARTICIPANT\r\nX-SECRET:1\r\nEND:PARTICIPANT".into(),
        ..Default::default()
    }];
    let rows = vec!["speaker: Bo Ek".to_owned(), "sponsor: Acme".to_owned()];
    let read = read_rows(rows, &held, write_participant, read_participant).unwrap();
    assert_eq!(read[0], held[0]);
    assert!(read[1].raw.is_empty());
    assert_eq!(read[1].kind, "SPONSOR");
    let changed = read_rows(
        vec!["speaker: Bo Eklund".to_owned()],
        &held,
        write_participant,
        read_participant,
    )
    .unwrap();
    assert!(changed[0].raw.is_empty());
}

/// On a CalDAV calendar the editor shows an event's further details, and
/// reads them back into it: a row changed, one added, the rest as they
/// came.
#[gpui::test]
fn the_editor_edits_an_events_further_details(cx: &mut gpui::TestAppContext) {
    use super::super::tests::{act, frame, open, store};
    use crate::sync::caldav::{Calendar, Server, Stored};
    const HOME: &str = "http://127.0.0.1:9/cal/home/";
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let set = |key: &str, value: String| store.set_preference(key, &value).unwrap();
    set(
        "calendar_server",
        serde_json::to_string(&Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            ..Default::default()
        })
        .unwrap(),
    );
    set(
        "calendars",
        serde_json::to_string(&[Calendar {
            href: HOME.into(),
            name: "Home".into(),
            writable: true,
            ..Default::default()
        }])
        .unwrap(),
    );
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:talk\r\nDTSTART:20261124T090000Z\r\nDTEND:20261124T100000Z\r\nSUMMARY:Talk\r\nREFID:conf\r\nBEGIN:PARTICIPANT\r\nUID:p1\r\nPARTICIPANT-TYPE:SPEAKER\r\nSUMMARY:Bo Ek\r\nX-SECRET:kept\r\nEND:PARTICIPANT\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    store
        .set_records(
            "calendar_events",
            &[Stored {
                event: crate::sync::ical::parse(text).events.remove(0),
                calendar: HOME.into(),
                href: format!("{HOME}talk.ics"),
                ..Default::default()
            }],
        )
        .unwrap();
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::Calendar(super::super::calendar_views::CalAction::Open(
            super::super::calendar_views::AppView::Calendar,
        )),
        cx,
    );
    act(&view, Action::EditEvent("talk".into(), None), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.item_editors.event_calendar, HOME);
        assert!(this.event_extras_shown());
    });
    assert!(cx.debug_bounds("event-more").is_some());
    // Open, as it has some.
    assert!(cx.debug_bounds("event-participants").is_some());
    view.update_in(cx, |this, w, cx| {
        let rows = this.event_extras.participants.rows().to_vec();
        assert_eq!(rows[0].read(cx).value().as_ref(), "speaker: Bo Ek");
        let added = this.event_extras.places.rows()[0].clone();
        added.update(cx, |i, cx| i.set_value("parking: Garage P3", w, cx));
        let near = this.event_extras.nearby.rows()[0].clone();
        near.update(cx, |i, cx| i.set_value("depart: Office", w, cx));
        let mut event = this
            .backend
            .calendar_events()
            .into_iter()
            .find(|s| s.event.uid == "talk")
            .unwrap()
            .event;
        this.read_event_extras(&mut event, "", w, cx).unwrap();
        assert!(event.kept.contains("X-SECRET:kept"), "{}", event.kept);
        assert!(event.kept.contains("REFID:conf"));
        assert_eq!(event.places()[0].kinds, ["parking"]);
        assert_eq!(event.location_reminders()[0].kind, "DEPART");
        // A row that doesn't read says so.
        let bad = this.event_extras.relations.rows()[0].clone();
        bad.update(cx, |i, cx| i.set_value("no type here", w, cx));
        assert!(this.read_event_extras(&mut event, "", w, cx).is_err());
    });
    // Hidden and shown again.
    act(&view, Action::EventMore, cx);
    frame(cx);
    assert!(cx.debug_bounds("event-participants").is_none());
}

/// A CalDAV server's calendar that keeps default reminders offers them in
/// Settings → Calendar, and new events start with them.
#[gpui::test]
fn caldav_default_reminders_are_offered(cx: &mut gpui::TestAppContext) {
    use super::super::tests::{act, frame, open, store};
    use crate::sync::caldav::{Calendar, Server};
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let set = |key: &str, value: String| store.set_preference(key, &value).unwrap();
    set(
        "calendar_server",
        serde_json::to_string(&Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            ..Default::default()
        })
        .unwrap(),
    );
    set(
        "calendars",
        serde_json::to_string(&[Calendar {
            href: "http://127.0.0.1:9/cal/home/".into(),
            name: "Home".into(),
            writable: true,
            default_alarms: vec![600],
            keeps_default_alarms: true,
            ..Default::default()
        }])
        .unwrap(),
    );
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    assert!(cx.debug_bounds("dav-defaults-0").is_some());
    assert!(cx.debug_bounds("dav-alarm-0-1").is_some());
    act(&view, Action::NewEvent, cx);
    view.read_with(cx, |this, _| assert_eq!(this.event_alarm, Some(600)));
}
