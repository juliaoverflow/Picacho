use super::*;

#[test]
fn copying_is_kept_by_account_and_calendar() {
    let p = std::env::temp_dir().join(format!("picacho-tuta-subs-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&p).unwrap()));
    assert_eq!(b.tuta_copied("acct", "grp"), Copied::default());
    let copied = Copied {
        read: 1_700_000_000,
        validators: "\"etag\"\n".into(),
        digests: [("uid-1".to_owned(), "d1".to_owned())]
            .into_iter()
            .collect(),
        error: String::new(),
    };
    b.store
        .set_preference(
            &subscription_key("acct", "grp"),
            &serde_json::to_string(&copied).unwrap(),
        )
        .unwrap();
    b.store
        .set_preference(&subscription_key("other", "grp"), "{}")
        .unwrap();
    assert_eq!(b.tuta_copied("acct", "grp"), copied);
    b.forget_tuta_subscriptions("acct");
    assert_eq!(b.tuta_copied("acct", "grp"), Copied::default());
    assert!(
        b.store
            .preference(&subscription_key("other", "grp"))
            .is_some(),
        "another account's stay"
    );
    let _ = std::fs::remove_file(p);
}

#[test]
fn new_events_start_with_their_calendars_reminders() {
    let cals = vec![
        caldav::Calendar {
            href: "tuta:a".into(),
            default_alarms: vec![600, 86_400],
            ..Default::default()
        },
        caldav::Calendar {
            href: "tuta:b".into(),
            ..Default::default()
        },
    ];
    assert_eq!(default_alarms_of(&cals, "tuta:a"), [600, 86_400]);
    assert!(default_alarms_of(&cals, "tuta:b").is_empty());
    assert!(default_alarms_of(&cals, "gone").is_empty());
}

/// The monitor's pass asks Tuta nothing while no subscription is due: none
/// without a Tuta source, none for one copied lately.
#[test]
fn nothing_is_copied_before_its_turn() {
    use crate::sync::caldav::Server;
    let p = std::env::temp_dir().join(format!("picacho-tuta-due-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&p).unwrap());
    let b = Backend::new(store.clone());
    assert_eq!(b.copy_due_tuta_subscriptions(), 0, "no source");
    let mut a = Account::new(crate::manage::model::Provider::Tuta);
    a.email = "ana@tuta.com".into();
    store.save_account(&a).unwrap();
    store
        .set_preference(
            "calendar_server",
            &serde_json::to_string(&Server {
                url: "https://app.tuta.com".into(),
                tuta_account: a.id.clone(),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
    store
        .set_preference(
            "calendars",
            &serde_json::to_string(&[caldav::Calendar {
                href: "tuta:feed".into(),
                subscribed_from: "https://example.org/h.ics".into(),
                ..Default::default()
            }])
            .unwrap(),
        )
        .unwrap();
    store
        .set_preference(
            &subscription_key(&a.id, "feed"),
            &serde_json::to_string(&Copied {
                read: chrono::Utc::now().timestamp(),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
    assert_eq!(b.copy_due_tuta_subscriptions(), 0, "copied lately");
    let _ = std::fs::remove_file(p);
}
