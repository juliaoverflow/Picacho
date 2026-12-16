use super::*;
use crate::sync::ical::parse;

fn event(body: &str) -> Event {
    parse(&format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20261124T090000Z\r\nDTEND:20261124T100000Z\r\nSUMMARY:Meeting\r\n{body}END:VEVENT\r\nEND:VCALENDAR\r\n"
    ))
    .events
    .remove(0)
}

const START: i64 = 1_795_510_800; // 2026-11-24 09:00 UTC
const END: i64 = START + 3600;

fn blocks(text: &str) -> Vec<Valarm> {
    let lines = unfold(text);
    extended::blocks(&lines, "VEVENT")
        .first()
        .map(|e| {
            let inner = &e[1..e.len() - 1];
            valarm_blocks(inner).into_iter().map(Valarm::read).collect()
        })
        .unwrap_or_default()
}

/// A plain reminder keeps its UID, when it was dismissed, and whether it's
/// the calendar's default, written back as it came.
#[test]
fn a_plain_reminders_rfc_9074_properties_round_trip() {
    let e = event(
        "BEGIN:VALARM\r\nUID:a1\r\nACTION:DISPLAY\r\nDESCRIPTION:x\r\nTRIGGER:-PT15M\r\nACKNOWLEDGED:20261124T084600Z\r\nX-APPLE-DEFAULT-ALARM:TRUE\r\nEND:VALARM\r\n",
    );
    assert_eq!(e.alarms, [900]);
    let state = e.alarm_state(900).unwrap();
    assert_eq!(state.uid, "a1");
    assert_eq!(state.acknowledged, Some(START - 840));
    assert!(state.default);
    assert!(e.kept.is_empty(), "{}", e.kept);
    let written = write_event(&e);
    assert!(written.contains("UID:a1\r\n"), "{written}");
    assert!(written.contains("ACKNOWLEDGED:20261124T084600Z\r\n"));
    assert!(written.contains("DEFAULT-ALARM:TRUE\r\n"));
    // Read again, the same.
    let again = parse(&format!("BEGIN:VCALENDAR\r\n{written}END:VCALENDAR\r\n"))
        .events
        .remove(0);
    assert_eq!(again.alarm_states, e.alarm_states);
}

/// What goes off: plain reminders not dismissed since, kept ones shown or
/// sounded at a time (with their repeats), not email or place ones.
#[test]
fn firings_leave_out_what_was_dismissed_and_what_isnt_at_a_time() {
    let e = event(concat!(
        "BEGIN:VALARM\r\nUID:p\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nACKNOWLEDGED:20261124T084500Z\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nUID:s\r\nACTION:AUDIO\r\nTRIGGER:-PT5M\r\nREPEAT:1\r\nDURATION:PT2M\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nACTION:EMAIL\r\nTRIGGER:-PT1H\r\nSUMMARY:x\r\nDESCRIPTION:x\r\nATTENDEE:mailto:a@b.c\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nUID:near\r\nACTION:DISPLAY\r\nDESCRIPTION:Milk\r\nTRIGGER;VALUE=DATE-TIME:19760401T005545Z\r\nPROXIMITY:DEPART\r\nBEGIN:VLOCATION\r\nUID:l\r\nNAME:Office\r\nURL:geo:40.443,-79.945;u=10\r\nEND:VLOCATION\r\nEND:VALARM\r\n",
    ));
    let at: Vec<(i64, String)> = e
        .firings(&e.kept)
        .into_iter()
        .map(|f| (f.at, f.alarm))
        .collect();
    // The plain one was dismissed as it went off.
    assert_eq!(
        at,
        [(START - 300, "s".to_owned()), (START - 180, "s".to_owned())]
    );
    // A later repeat's goes off again (dismissed before it).
    let mut later = e.clone();
    later.start += 7 * 86_400;
    later.end += 7 * 86_400;
    assert!(
        later
            .firings(&e.kept)
            .iter()
            .any(|f| f.before == Some(900) && f.alarm == "p")
    );
    // The place reminder is shown in the details, not at a time.
    let near: Vec<_> = e
        .reminders()
        .into_iter()
        .filter(|a| !a.proximity.is_empty())
        .collect();
    assert_eq!(near[0].proximity, "DEPART");
    assert_eq!(near[0].places[0].name, "Office");
    assert!(
        e.details().iter().any(|(_, v)| v.contains("Office")),
        "{:?}",
        e.details()
    );
}

/// RFC 9074 §7.2: snoozed, snoozed again, then dismissed.
#[test]
fn snoozing_and_dismissing_follow_rfc_9074s_example() {
    let original = "BEGIN:VEVENT\r\nUID:AC67\r\nDTSTART:20261124T090000Z\r\nDTEND:20261124T100000Z\r\nSUMMARY:Meeting\r\nBEGIN:VALARM\r\nUID:8297\r\nTRIGGER:-PT15M\r\nDESCRIPTION:Event reminder\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\n";
    let fires = START - 900;
    // Snoozed for five minutes.
    let first = acknowledge(
        original,
        START,
        END,
        &Dismissal {
            fires,
            alarm: String::new(),
            now: fires + 10,
            snooze: Some((fires + 300, "DE7B".into())),
        },
    )
    .unwrap();
    let alarms = blocks(&first);
    assert_eq!(alarms.len(), 2);
    assert_eq!(alarms[0].acknowledged, Some(fires + 10));
    assert_eq!(alarms[1].uid, "DE7B");
    assert_eq!(alarms[1].snooze_of, "8297");
    assert_eq!(alarms[1].trigger, Some(Trigger::At(fires + 300)));
    assert_eq!(alarms[1].description, "Event reminder");
    // The snooze goes off and is snoozed again: it goes, another comes.
    let second = acknowledge(
        &first,
        START,
        END,
        &Dismissal {
            fires: fires + 300,
            alarm: "DE7B".into(),
            now: fires + 310,
            snooze: Some((fires + 600, "87D6".into())),
        },
    )
    .unwrap();
    let alarms = blocks(&second);
    assert_eq!(alarms.len(), 2, "{second}");
    assert_eq!(alarms[0].acknowledged, Some(fires + 310));
    assert_eq!(alarms[1].uid, "87D6");
    assert_eq!(alarms[1].snooze_of, "8297");
    // Dismissed: the original acknowledged, the snooze gone.
    let third = acknowledge(
        &second,
        START,
        END,
        &Dismissal {
            fires: fires + 600,
            alarm: "87D6".into(),
            now: fires + 620,
            snooze: None,
        },
    )
    .unwrap();
    let alarms = blocks(&third);
    assert_eq!(alarms.len(), 1, "{third}");
    assert_eq!(alarms[0].acknowledged, Some(fires + 620));
    // Nothing goes off then any more.
    assert!(
        acknowledge(
            &third,
            START,
            END,
            &Dismissal {
                fires,
                alarm: String::new(),
                now: fires + 700,
                snooze: None,
            },
        )
        .is_none()
    );
}

/// A reminder without a UID is given one when snoozed (§7 step 2b), and an
/// event's plain reminder dismissed or snoozed keeps its fields.
#[test]
fn an_events_reminder_is_acknowledged_through_its_fields() {
    let mut e = event(
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nCATEGORIES:Work\r\nX-OTHER:kept\r\n",
    );
    let fires = START - 600;
    assert!(e.acknowledge_alarm(
        START,
        END,
        &Dismissal {
            fires,
            alarm: String::new(),
            now: fires + 5,
            snooze: Some((fires + 600, "new".into())),
        },
    ));
    assert_eq!(e.alarms, [600]);
    let state = e.alarm_state(600).unwrap();
    assert_eq!(state.uid, "new-a");
    assert_eq!(state.acknowledged, Some(fires + 5));
    assert!(e.kept.contains("X-OTHER:kept"));
    assert!(e.kept.contains("RELATED-TO;RELTYPE=SNOOZE:new-a"));
    assert_eq!(e.categories, ["Work"]);
    // The snooze goes off, not the original.
    let f: Vec<_> = e.firings(&e.kept).into_iter().map(|f| f.at).collect();
    assert_eq!(f, [fires + 600]);
    // Dismissed, nothing more goes off.
    assert!(e.acknowledge_alarm(
        START,
        END,
        &Dismissal {
            fires: fires + 600,
            alarm: "new".into(),
            now: fires + 610,
            snooze: None,
        },
    ));
    assert!(e.firings(&e.kept).is_empty());
    assert!(!e.kept.contains("BEGIN:VALARM"));
}

/// A task's reminder before it's due is dismissed in its VTODO.
#[test]
fn a_tasks_reminder_is_dismissed_in_its_vtodo() {
    let source = "BEGIN:VTODO\r\nUID:t\r\nDUE:20261124T170000Z\r\nSUMMARY:Taxes\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER;RELATED=END:-PT1H\r\nEND:VALARM\r\nEND:VTODO\r\n";
    let due = START + 8 * 3600;
    let edited = acknowledge_task(
        source,
        due,
        &Dismissal {
            fires: due - 3600,
            alarm: String::new(),
            now: due - 3500,
            snooze: None,
        },
    )
    .unwrap();
    assert!(edited.contains("ACKNOWLEDGED:20261124T160140Z"), "{edited}");
    assert!(super::super::task_alarms(&edited, due).is_empty());
}

/// A calendar's defaults stand in for those an event was given as its
/// defaults; an event's own reminders stay.
#[test]
fn defaults_stand_in_for_default_reminders_only() {
    let mut e = event(concat!(
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nDEFAULT-ALARM:TRUE\r\nEND:VALARM\r\n",
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-P1D\r\nEND:VALARM\r\n",
    ));
    assert!(e.has_default_alarms());
    assert!(e.apply_default_alarms(&[3600]));
    let mut alarms = e.alarms.clone();
    alarms.sort_unstable();
    assert_eq!(alarms, [3600, 86_400]);
    assert!(e.alarm_state(3600).unwrap().default);
    assert!(e.alarm_state(86_400).is_none());
    assert!(!e.apply_default_alarms(&[3600]));
    // Without default reminders, nothing changes.
    let mut own = event("BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\n");
    assert!(!own.apply_default_alarms(&[3600]));
    // Taken off: said so, and unsaid.
    own.alarms.clear();
    own.set_no_default_alarm(true);
    assert!(own.no_default_alarm());
    assert!(own.kept.contains("ACTION:NONE"));
    assert!(own.firings(&own.kept).is_empty());
    own.set_no_default_alarm(false);
    assert!(!own.no_default_alarm());
    assert!(own.kept.is_empty());
}

/// A CalDAV default-alarm property's VALARMs, read and written.
#[test]
fn default_alarm_properties_read_and_write() {
    let text = default_alarms_text(&[600, 86_400]);
    assert_eq!(default_alarms_in(&text), [600, 86_400]);
    assert!(default_alarms_in("").is_empty());
    // Apple's all-day default: 9:00 the day before (-PT15H).
    assert_eq!(
        default_alarms_in(
            "BEGIN:VALARM\nACTION:AUDIO\nTRIGGER;VALUE=DURATION:-PT15H\nEND:VALARM\nBEGIN:VALARM\nACTION:EMAIL\nTRIGGER:-PT1H\nEND:VALARM\n"
        ),
        [54_000]
    );
}

/// Reminders at a place are read, written as RFC 9074 §8.2 shows, and
/// kept as they came where unchanged.
#[test]
fn location_reminders_are_edited() {
    let mut e = event(
        "BEGIN:VALARM\r\nUID:near\r\nACTION:DISPLAY\r\nDESCRIPTION:Milk\r\nTRIGGER;VALUE=DATE-TIME:19760401T005545Z\r\nPROXIMITY:DEPART\r\nX-KEEP:1\r\nBEGIN:VLOCATION\r\nUID:l\r\nNAME:Office\r\nEND:VLOCATION\r\nEND:VALARM\r\n",
    );
    let held = e.location_reminders();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].kind, "DEPART");
    let added = LocationReminder {
        kind: "ARRIVE".into(),
        places: vec![extended::Place {
            name: "Home".into(),
            url: "geo:52.52,13.40".into(),
            ..Default::default()
        }],
        raw: String::new(),
    };
    e.set_location_reminders(&[held[0].clone(), added]);
    let now = e.location_reminders();
    assert_eq!(now.len(), 2);
    assert!(e.kept.contains("X-KEEP:1"));
    assert!(e.kept.contains("PROXIMITY:ARRIVE"));
    assert!(e.kept.contains(&format!("TRIGGER;VALUE=DATE-TIME:{NEVER}")));
    assert!(e.kept.contains("URL:geo:52.52,13.40"));
    assert_eq!(now[1].places[0].name, "Home");
    e.set_location_reminders(&[]);
    assert!(e.location_reminders().is_empty());
    assert!(!e.kept.contains("PROXIMITY"));
}
