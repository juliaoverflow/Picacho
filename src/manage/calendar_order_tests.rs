use super::*;
use crate::sync::caldav::Calendar;
use std::sync::Mutex as StdMutex;

/// Moving a calendar renumbers the source's own from 0 on the server,
/// writing only those whose number changed, and keeps them in that order
/// here, a delegate's calendar after them.
#[test]
fn a_calendar_moves_on_the_server_and_here() -> Result<()> {
    let written = Arc::new(StdMutex::new(Vec::<(String, String)>::new()));
    let w = written.clone();
    let (port, server) = crate::sync::dav::test_server(2, move |method, path, body| {
        assert_eq!(method, "PROPPATCH");
        let order = body
            .split("<c:calendar-order>")
            .nth(1)
            .and_then(|r| r.split('<').next())
            .unwrap_or_default()
            .to_owned();
        w.lock().unwrap().push((path.to_owned(), order));
        (
            "207 Multi-Status",
            "<d:multistatus xmlns:d=\"DAV:\"/>".into(),
        )
    });
    let base = format!("http://127.0.0.1:{port}");
    let path = std::env::temp_dir().join(format!("picacho-order-{}", uuid::Uuid::new_v4()));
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
    let cal = |p: &str, order: Option<i64>| Calendar {
        href: format!("{base}/{p}/"),
        name: p.into(),
        writable: true,
        order,
        ..Default::default()
    };
    let cals = vec![
        cal("home", Some(0)),
        cal("work", Some(1)),
        cal("trips", None),
        Calendar {
            delegated_by: "/p/bo/".into(),
            ..cal("bo", None)
        },
    ];
    b.store
        .set_preference("calendars", &serde_json::to_string(&cals)?)?;
    assert!(b.orders_calendar(&format!("{base}/trips/")));
    assert!(!b.orders_calendar(&format!("{base}/bo/")));
    // Trips up past Work: Trips gets 1 and Work 2; Home keeps 0.
    b.move_calendar(&format!("{base}/trips/"), true)?;
    let names: Vec<(String, Option<i64>)> = b
        .calendars()
        .into_iter()
        .map(|c| (c.name, c.order))
        .collect();
    assert_eq!(
        names,
        [
            ("home".to_owned(), Some(0)),
            ("trips".to_owned(), Some(1)),
            ("work".to_owned(), Some(2)),
            ("bo".to_owned(), None),
        ]
    );
    assert_eq!(
        *written.lock().unwrap(),
        [
            ("/trips/".to_owned(), "1".to_owned()),
            ("/work/".to_owned(), "2".to_owned())
        ]
    );
    // The first can't go higher: nothing is written.
    b.move_calendar(&format!("{base}/home/"), true)?;
    // A delegate's isn't the account's to move.
    assert!(b.move_calendar(&format!("{base}/bo/"), false).is_err());
    assert_eq!(server.join().unwrap().len(), 2);
    drop(b);
    std::fs::remove_dir_all(path)?;
    Ok(())
}
