use super::*;

fn event(uid: &str, start: i64, end: i64) -> Event {
    Event {
        uid: uid.into(),
        summary: uid.into(),
        start,
        end,
        ..Default::default()
    }
}

/// Someone's busy time is their events', merged and cut to the range;
/// events they declined, cancelled ones and free ones don't count.
#[test]
fn busy_time_is_what_their_events_hold() {
    let mut declined = event("declined", 500, 600);
    declined.attendees = vec![ical::Attendee {
        email: "mailto:Bo@Tuta.com".into(),
        status: Some(PartStat::Declined),
        ..Default::default()
    }];
    let mut cancelled = event("cancelled", 700, 800);
    cancelled.cancelled = true;
    let mut free = event("free", 900, 1000);
    free.kept = "TRANSP:TRANSPARENT".into();
    let events = vec![
        event("a", 50, 150),
        event("b", 120, 200),
        event("c", 300, 2000),
        declined,
        cancelled,
        free,
    ];
    assert_eq!(
        busy_of(&events, "bo@tuta.com", 100, 1000),
        [(100, 200), (300, 1000)]
    );
    assert!(same_address("mailto:Bo@Tuta.com", " bo@tuta.com"));
    assert!(!same_address("bo@tuta.com", "ana@tuta.com"));
}

/// The account's own time comes from its calendars here and its working
/// hours, without asking Tuta; birthdays (transparent) don't count, and
/// people whose calendars aren't shared with it aren't answered.
#[test]
fn own_time_comes_from_the_calendars_here() {
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-busy-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&p).unwrap()));
    let mut a = Account::new(crate::manage::model::Provider::Tuta);
    a.email = "ana@tuta.com".into();
    b.store.save_account(&a).unwrap();
    b.store
        .set_preference(
            "calendar_server",
            &serde_json::to_string(&caldav::Server {
                url: "https://app.tuta.com".into(),
                tuta_account: a.id.clone(),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
    b.store
        .set_preference(
            "calendars",
            &serde_json::to_string(&[
                caldav::Calendar {
                    href: "tuta:mine".into(),
                    ..Default::default()
                },
                caldav::Calendar {
                    href: "tuta-birthdays:x".into(),
                    transparent: true,
                    ..Default::default()
                },
            ])
            .unwrap(),
        )
        .unwrap();
    let day = 1_800_000_000 - 1_800_000_000 % 86_400;
    let stored = |cal: &str, e: Event| Stored {
        href: format!("{cal}/{}", e.uid),
        event: e,
        overrides: Vec::new(),
        calendar: cal.into(),
        etag: String::new(),
        schedule_tag: String::new(),
    };
    b.save_events(vec![
        stored("tuta:mine", event("meeting", day + 3600, day + 7200)),
        stored(
            "tuta-birthdays:x",
            event("birthday", day + 10_000, day + 20_000),
        ),
    ])
    .unwrap();
    let found = b
        .tuta_free_busy(
            &a,
            "ana@tuta.com",
            &["ANA@tuta.com".into()],
            day,
            day + 86_400,
        )
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].attendee, "ANA@tuta.com");
    assert_eq!(found[0].busy, [(day + 3600, day + 7200)]);
    assert!(
        b.tuta_free_busy(&a, "ana@tuta.com", &[], day + 10, day)
            .is_err()
    );
    let _ = crate::sys::fs::remove_dir_all(&p);
}
