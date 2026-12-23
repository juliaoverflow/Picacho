use super::*;
use crate::sync::caldav::Calendar;

fn stamp(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// A master read from the server: its next members are made where none
/// is (If-None-Match), named by `series::member_uid`, and its
/// LAST-SERIES-ID moves on (If-Match); a master with guests, or in a
/// calendar that can't be written, is left alone.
#[test]
fn a_series_gets_its_next_members() -> Result<()> {
    let (port, server) = crate::sync::dav::test_server(3, |method, _, body| {
        assert_eq!(method, "PUT");
        assert!(!body.contains("ATTENDEE"), "{body}");
        ("201 Created", String::new())
    });
    let base = format!("http://127.0.0.1:{port}");
    let path = crate::sys::temp_dir().join(format!("picacho-series-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    b.store.set_preference(
        "calendar_server",
        &serde_json::to_string(&caldav::Server {
            url: base.clone(),
            user: "ana".into(),
            ..Default::default()
        })?,
    )?;
    let cals = vec![
        Calendar {
            href: format!("{base}/home/"),
            name: "Home".into(),
            writable: true,
            ..Default::default()
        },
        Calendar {
            href: format!("{base}/shared/"),
            name: "Shared".into(),
            writable: false,
            ..Default::default()
        },
    ];
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    // The first member a little ahead of now, so both count toward the
    // lookahead.
    let start = chrono::Utc::now().timestamp() + 600 - 86_400;
    let component = |uid: &str, extra: &str| {
        format!(
            "BEGIN:VEVENT\r\nUID:{uid}\r\nSERIES-UID:s-{uid}\r\nSUMMARY:Standup\r\nDTSTART:{}\r\nDTEND:{}\r\nSRULE;LOOKAHEAD-COUNT=2:FREQ=DAILY\r\n{extra}END:VEVENT\r\n",
            stamp(start),
            stamp(start + 900)
        )
    };
    let stored = |uid: &str, calendar: &str, extra: &str| {
        let text = format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{}END:VCALENDAR\r\n",
            component(uid, extra)
        );
        Stored {
            event: ical::parse(&text).events.remove(0),
            calendar: format!("{base}/{calendar}/"),
            href: format!("{base}/{calendar}/{uid}.ics"),
            etag: "\"1\"".into(),
            ..Default::default()
        }
    };
    let mut items = vec![
        stored("standup", "home", ""),
        stored(
            "meeting",
            "home",
            "ATTENDEE:mailto:bo@example.org\r\nORGANIZER:mailto:ana@example.org\r\n",
        ),
        stored("theirs", "shared", ""),
    ];
    let server_now = b.calendar_server().unwrap();
    b.extend_series(&server_now, &cals, &mut items);
    let seen = server.join().unwrap();
    let paths: Vec<String> = seen.iter().map(|(m, p, _)| format!("{m} {p}")).collect();
    let first = series::member_uid("standup", start + 86_400);
    let second = series::member_uid("standup", start + 2 * 86_400);
    // Named by their UIDs, as new events are (`dav::new_href`).
    let name = |uid: &str| uid.replace('@', "_");
    assert_eq!(
        paths,
        [
            format!("PUT /home/{}.ics", name(&first)),
            format!("PUT /home/{}.ics", name(&second)),
            "PUT /home/standup.ics".to_owned(),
        ]
    );
    // Each member names its master; the master its last member.
    assert!(
        seen[0]
            .2
            .contains("RELATED-TO;RELTYPE=SERIES-MASTER:standup")
    );
    assert!(
        seen[0]
            .2
            .contains(&format!("SERIES-ID:{}", stamp(start + 86_400)))
    );
    assert!(!seen[0].2.contains("SRULE"));
    assert!(
        seen[2]
            .2
            .contains(&format!("LAST-SERIES-ID:{}", stamp(start + 2 * 86_400)))
    );
    // Made and moved on, here too.
    assert_eq!(items.len(), 5);
    assert_eq!(
        items[0].event.series().and_then(|s| s.last),
        Some(start + 2 * 86_400)
    );
    assert!(items.iter().any(|s| s.event.uid == first));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}

/// A member made twice (where the server names items itself) is taken
/// out again, the copy first by address staying.
#[test]
fn a_member_made_twice_is_taken_out() -> Result<()> {
    let (port, server) = crate::sync::dav::test_server(1, |method, _, _| {
        assert_eq!(method, "DELETE");
        ("204 No Content", String::new())
    });
    let base = format!("http://127.0.0.1:{port}");
    let path = crate::sys::temp_dir().join(format!("picacho-twins-{}", uuid::Uuid::new_v4()));
    let mut b = Backend::new(Arc::new(Store::open(&path)?));
    b.test_secret = Some(Secret {
        password: "secret".into(),
        ..Default::default()
    });
    let srv = caldav::Server {
        url: base.clone(),
        user: "ana".into(),
        ..Default::default()
    };
    let uid = series::member_uid("m", 1_800_000_000);
    let member = |href: &str| {
        let text = format!(
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:{uid}\r\nDTSTART:20270115T120000Z\r\nSERIES-ID:20270115T120000Z\r\nRELATED-TO;RELTYPE=SERIES-MASTER:m\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        );
        Stored {
            event: ical::parse(&text).events.remove(0),
            calendar: format!("{base}/home/"),
            href: format!("{base}/home/{href}"),
            etag: "\"1\"".into(),
            ..Default::default()
        }
    };
    let mut items = vec![member("b.ics"), member("a.ics")];
    b.drop_twin_members(&srv, &mut items);
    let seen = server.join().unwrap();
    assert_eq!(seen[0].1, "/home/b.ics");
    assert_eq!(items.len(), 1);
    assert!(items[0].href.ends_with("/home/a.ics"));
    drop(b);
    crate::sys::fs::remove_dir_all(path)?;
    Ok(())
}
