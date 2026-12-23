use super::*;

const SERIES: &str = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20261117T090000Z\r\nDTEND:20261117T100000Z\r\nRRULE:FREQ=WEEKLY\r\nATTACH;MANAGED-ID=m1;FILENAME=agenda.txt:https://dav.example/att/m1\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:e\r\nRECURRENCE-ID:20261201T090000Z\r\nDTSTART:20261201T100000Z\r\nDTEND:20261201T110000Z\r\nATTACH;MANAGED-ID=m2;FILENAME=notes.txt:https://dav.example/att/m2\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
/// 2026-11-24T09:00Z, the series' second repeat.
const SECOND: i64 = 1_795_510_800;
/// 2026-12-01T09:00Z, the repeat changed on its own.
const CHANGED: i64 = 1_796_115_600;

fn backend(base: &str) -> Result<(Backend, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-attach-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    b.keep_calendar_server(&caldav::Server {
        url: base.to_owned(),
        user: "ana".into(),
        ..Default::default()
    })?;
    let mut parsed = ical::parse(SERIES).events;
    let series = parsed.remove(0);
    b.save_events(vec![Stored {
        event: series,
        overrides: parsed,
        calendar: format!("{base}/cal/"),
        href: format!("{base}/cal/e.ics"),
        etag: "\"1\"".into(),
        ..Default::default()
    }])?;
    Ok((b, path))
}

/// RFC 8607 §3.4–§3.6: a repeat's own files are those it was given, else
/// the series'; a file is replaced or removed for one repeat by `rid`,
/// only where the repeat is one of the event's and the file is on it.
#[test]
fn attachments_are_changed_for_one_repeat_or_all() -> Result<()> {
    let (port, server) =
        crate::sync::dav::test_server(10, |method, path, body| match (method, path) {
            ("OPTIONS", _) => (
                "200 OK",
                "DAV: 1, calendar-access, calendar-managed-attachments".into(),
            ),
            ("PROPFIND", "/cal/") => (
                "207 Multi-Status",
                "<d:multistatus xmlns:d=\"DAV:\"/>".into(),
            ),
            ("POST", p)
                if p.starts_with(
                    "/cal/e.ics?action=attachment-update&managed-id=m2&rid=20261201T090000Z",
                ) =>
            {
                assert!(body.ends_with("new notes"), "{body}");
                ("200 OK", String::new())
            }
            ("POST", "/cal/e.ics?action=attachment-remove&managed-id=m1&rid=20261124T090000Z") => {
                ("204 No Content", String::new())
            }
            _ => ("404 Not Found", format!("{method} {path}")),
        });
    let base = format!("http://127.0.0.1:{port}");
    let (b, path) = backend(&base)?;
    let names = |at| -> Vec<String> {
        b.event_attachments("e", at)
            .into_iter()
            .map(|a| a.name)
            .collect()
    };
    assert_eq!(names(None), ["agenda.txt"]);
    assert_eq!(names(Some(SECOND)), ["agenda.txt"]);
    assert_eq!(names(Some(CHANGED)), ["notes.txt"]);

    let stored = b.stored_event("e").unwrap();
    // Not one of its repeats; not a file it keeps.
    assert!(check_managed_target(&stored, None, Some(SECOND + 60)).is_err());
    assert!(check_managed_target(&stored, Some("m9"), None).is_err());
    assert!(check_managed_target(&stored, Some(""), None).is_err());
    assert!(check_managed_target(&stored, Some("m2"), Some(SECOND)).is_err());
    check_managed_target(&stored, Some("m1"), Some(SECOND))?;
    check_managed_target(&stored, Some("m2"), Some(CHANGED))?;
    // Refused here, before the server is asked.
    let file = path.join("notes.txt");
    crate::sys::fs::write(&file, "new notes")?;
    assert!(b.attach_to_event("e", &file, Some("m9"), None).is_err());
    assert!(
        b.remove_event_attachment("e", "m1", Some(SECOND + 60))
            .is_err()
    );

    // Changed on the server (the calendar is read again after each); the
    // read finding nothing new isn't the change failing.
    let _ = b.attach_to_event("e", &file, Some("m2"), Some(CHANGED));
    let _ = b.remove_event_attachment("e", "m1", Some(SECOND));
    let seen: Vec<String> = server
        .join()
        .unwrap()
        .into_iter()
        .map(|(m, p, _)| format!("{m} {p}"))
        .collect();
    let posts: Vec<&String> = seen.iter().filter(|s| s.starts_with("POST")).collect();
    assert_eq!(
        posts,
        [
            "POST /cal/e.ics?action=attachment-update&managed-id=m2&rid=20261201T090000Z",
            "POST /cal/e.ics?action=attachment-remove&managed-id=m1&rid=20261124T090000Z",
        ]
    );
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
