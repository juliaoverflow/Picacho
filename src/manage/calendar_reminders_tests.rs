use super::*;
use crate::manage::store::Store;
use std::sync::{Arc, Mutex};

fn backend() -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-reminders-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(crate::manage::model::Secret {
        password: "secret".into(),
        ..Default::default()
    });
    Ok((b, path))
}

fn stamp(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// An event starting at `start`, with `alarms` (VALARM lines) inside.
fn stored(uid: &str, start: i64, alarms: &str, calendar: &str, href: &str) -> Stored {
    let text = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTART:{}\r\nDTEND:{}\r\nSUMMARY:Standup\r\n{alarms}END:VEVENT\r\nEND:VCALENDAR\r\n",
        stamp(start),
        stamp(start + 1800)
    );
    Stored {
        event: ical::parse(&text).events.remove(0),
        calendar: calendar.into(),
        href: href.into(),
        etag: "\"1\"".into(),
        ..Default::default()
    }
}

/// Only reminders as Picacho makes them are acted on.
#[test]
fn a_reminder_named_by_a_stranger_names_nothing() {
    let ok = ReminderRef {
        uid: "e@x".into(),
        start: 10,
        end: 20,
        fires: 5,
        ..Default::default()
    };
    assert!(ok.valid());
    assert!(
        !ReminderRef {
            uid: "e\n@x".into(),
            ..ok.clone()
        }
        .valid()
    );
    assert!(
        !ReminderRef {
            uid: String::new(),
            ..ok.clone()
        }
        .valid()
    );
    assert!(
        !ReminderRef {
            alarm: "a".repeat(400),
            ..ok.clone()
        }
        .valid()
    );
    assert!(!ReminderRef { end: 0, ..ok }.valid());
}

/// Without a server to keep it, a snooze waits on this device; a reminder
/// dismissed elsewhere since it went off (ACKNOWLEDGED) doesn't show.
#[test]
fn snoozes_wait_here_where_the_calendar_cant_keep_them() -> Result<()> {
    let (b, path) = backend()?;
    let now = chrono::Utc::now().timestamp();
    let start = now + 600;
    b.in_calendar_source("", || {
        b.save_events(vec![
            stored(
                "a@x",
                start,
                "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\n",
                "",
                "",
            ),
            stored(
                "b@x",
                start,
                &format!(
                    "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nACKNOWLEDGED:{}\r\nEND:VALARM\r\n",
                    stamp(now)
                ),
                "",
                "",
            ),
        ])
    })?;
    let due = b.due_reminders(now);
    assert_eq!(due.len(), 1, "{due:?}");
    let r = due[0].reminder.clone();
    assert_eq!((r.uid.as_str(), r.fires), ("a@x", start - 900));
    // Once.
    assert!(b.due_reminders(now + 1).is_empty());
    b.snooze_reminder(&r, now + 300)?;
    assert!(b.due_reminders(now + 200).is_empty());
    let again = b.due_reminders(now + 301);
    assert_eq!(again.len(), 1, "{again:?}");
    assert_eq!(again[0].reminder.fires, now + 300);
    assert_eq!(again[0].event.summary, "Standup");
    // Dismissed: the snooze is done with.
    b.snooze_reminder(&again[0].reminder, now + 900)?;
    b.dismiss_reminder(&again[0].reminder)?;
    assert!(b.due_reminders(now + 901).is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// On a CalDAV server: the calendar's default reminders (its
/// `default-alarm-vevent-datetime`) stand in for an event's defaults, and
/// a reminder dismissed is written back with ACKNOWLEDGED (RFC 9074 §6).
#[test]
fn caldav_reminders_follow_the_defaults_and_are_dismissed_on_the_server() -> Result<()> {
    let put: Arc<Mutex<Vec<String>>> = Arc::default();
    let written = put.clone();
    let (port, server) = crate::sync::dav::test_server(2, move |method, _, body| {
        match method {
        "PROPFIND" => (
            "207 Multi-Status",
            "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><c:default-alarm-vevent-datetime>BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:x\r\nTRIGGER:-PT30M\r\nEND:VALARM\r\n</c:default-alarm-vevent-datetime><c:default-alarm-vtodo-datetime>BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:x\r\nTRIGGER;RELATED=END:-PT1H\r\nEND:VALARM\r\n</c:default-alarm-vtodo-datetime></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into(),
        ),
        "PUT" => {
            written.lock().unwrap().push(body.to_owned());
            ("201 Created", String::new())
        }
        _ => ("404 Not Found", String::new()),
    }
    });
    let (b, path) = backend()?;
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let cals = caldav::calendars(
        &b.calendar_server().unwrap(),
        "secret",
        b.tls_connector()?.into(),
    )?;
    assert!(cals[0].keeps_default_alarms);
    assert_eq!(cals[0].default_alarms, [1800]);
    assert_eq!(cals[0].default_task_alarms, [3600]);
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    let href = format!("http://127.0.0.1:{port}/cal/e.ics");
    let now = chrono::Utc::now().timestamp();
    let start = now + 1000;
    // Given the old default, 15 minutes before; the calendar's is 30 now.
    b.in_calendar_source("", || {
        b.save_events(vec![stored(
            "e@x",
            start,
            "BEGIN:VALARM\r\nUID:d1\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nDEFAULT-ALARM:TRUE\r\nEND:VALARM\r\n",
            &cals[0].href,
            &href,
        )])
    })?;
    let due = b.due_reminders(now);
    assert_eq!(due.len(), 1, "{due:?}");
    assert_eq!(due[0].reminder.fires, start - 1800);
    b.dismiss_reminder(&due[0].reminder)?;
    let seen = server.join().unwrap();
    assert_eq!(seen.len(), 2);
    let body = put.lock().unwrap().pop().unwrap();
    assert!(body.contains("TRIGGER:-PT30M"), "{body}");
    assert!(body.contains("DEFAULT-ALARM:TRUE"), "{body}");
    assert!(body.contains("ACKNOWLEDGED:"), "{body}");
    assert!(!body.contains("TRIGGER:-PT15M"), "{body}");
    // Dismissed, it doesn't go off again (here or after a restart).
    b.store.remove_preference(REMINDED)?;
    assert!(b.due_reminders(now + 1).is_empty());
    // A new task due at a time gets the calendar's task defaults, marked
    // so; one due on no day, none.
    let mut task = Event {
        uid: "t@x".into(),
        task: true,
        start: start + 86_400,
        end: start + 86_400,
        ..Default::default()
    };
    b.with_task_defaults(&cals[0].href, &mut task);
    assert_eq!(task.alarms, [3600]);
    assert!(task.alarm_state(3600).unwrap().default);
    let written = ical::write_event(&task);
    assert!(written.contains("TRIGGER;RELATED=END:-PT1H"), "{written}");
    assert!(written.contains("DEFAULT-ALARM:TRUE"), "{written}");
    let mut undated = Event {
        task: true,
        ..Default::default()
    };
    b.with_task_defaults(&cals[0].href, &mut undated);
    assert!(undated.alarms.is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A reminder shown is taken back once it's dismissed elsewhere (RFC 9074
/// §6), or its event is gone; not one dismissed here, nor one still due.
#[test]
fn reminders_dismissed_elsewhere_are_taken_back() -> Result<()> {
    let (b, path) = backend()?;
    let now = chrono::Utc::now().timestamp();
    let start = now + 600;
    let alarm = "BEGIN:VALARM\r\nUID:r1\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\n";
    b.in_calendar_source("", || {
        b.save_events(vec![
            stored("a@x", start, alarm, "", ""),
            stored("b@x", start, alarm, "", ""),
            stored("c@x", start, alarm, "", ""),
        ])
    })?;
    let due = b.due_reminders(now);
    assert_eq!(due.len(), 3, "{due:?}");
    assert!(b.withdrawn_reminders(now).is_empty());
    // On another device: a's dismissed, b's deleted; c is dismissed here.
    let acked = alarm.replace(
        "END:VALARM",
        &format!("ACKNOWLEDGED:{}\r\nEND:VALARM", stamp(now)),
    );
    b.in_calendar_source("", || {
        b.save_events(vec![
            stored("a@x", start, &acked, "", ""),
            stored("c@x", start, alarm, "", ""),
        ])
    })?;
    let c = due.iter().find(|d| d.event.uid == "c@x").unwrap();
    b.dismiss_reminder(&c.reminder)?;
    let mut gone = b.withdrawn_reminders(now + 1);
    gone.sort();
    assert_eq!(gone, ["a@x", "b@x"]);
    // Said once.
    assert!(b.withdrawn_reminders(now + 2).is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
