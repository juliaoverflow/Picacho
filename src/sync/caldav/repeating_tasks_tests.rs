//! A repeating task (VTODO with RRULE) read and done over CalDAV, an
//! occurrence at a time.
use super::*;

fn stamp(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

#[test]
fn a_repeating_task_is_its_occurrence_to_do_and_done_alone() -> Result<()> {
    let now = chrono::Utc::now().timestamp() / 3600 * 3600;
    // Weekly since three weeks ago: the latest due is this week's.
    let start = now - 3 * 7 * 86_400 - 3600;
    let data = format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:bins\r\nSUMMARY:Bins\r\nDTSTART:{}\r\nDUE:{}\r\nRRULE:FREQ=WEEKLY\r\nEND:VTODO\r\nEND:VCALENDAR\r\n",
        stamp(start),
        stamp(start + 1800)
    );
    let href = url::Url::parse("http://127.0.0.1:1/tasks/bins.ics")?;
    let task = stored_task(
        "http://127.0.0.1:1/tasks/",
        dav::Resource {
            href: href.clone(),
            etag: "\"1\"".into(),
            data: data.clone(),
            schedule_tag: String::new(),
        },
    )
    .unwrap();
    let due_now = start + 3 * 7 * 86_400;
    assert_eq!(task.event.recurrence_id, Some(due_now));
    assert_eq!(task.event.start, due_now + 1800);
    assert!(task.overrides.is_empty());
    // Done on the server: that occurrence only, read back as the next.
    let (port, server) = dav::test_server(1, |method, _, body| {
        assert_eq!(method, "PUT");
        ("204 No Content", body.to_owned())
    });
    let srv = Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    };
    let cal = format!("http://127.0.0.1:{port}/tasks/");
    let mut done = Stored {
        calendar: cal.clone(),
        href: format!("{cal}bins.ics"),
        ..task
    };
    done.event.completed = true;
    done.event.status = "COMPLETED".into();
    done.event.completed_at = now;
    let tls = crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
    let saved = save(&srv, "secret", tls, &cal, &done, false, None)?;
    let sent = &server.join().unwrap()[0].2;
    assert!(sent.contains("RRULE:FREQ=WEEKLY"), "{sent}");
    assert!(
        sent.contains(&format!("RECURRENCE-ID:{}", stamp(due_now))),
        "{sent}"
    );
    assert_eq!(sent.matches("STATUS:COMPLETED").count(), 1, "{sent}");
    assert_eq!(saved.event.recurrence_id, Some(due_now + 7 * 86_400));
    assert!(!saved.event.completed);
    assert_eq!(saved.overrides.len(), 1);
    Ok(())
}
