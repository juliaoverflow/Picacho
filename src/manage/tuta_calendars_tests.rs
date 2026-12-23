use super::*;

#[test]
fn copying_is_kept_by_account_and_calendar() {
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-subs-{}", uuid::Uuid::new_v4()));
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
    let _ = crate::sys::fs::remove_file(p);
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
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-due-{}", uuid::Uuid::new_v4()));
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
    let _ = crate::sys::fs::remove_file(p);
}

fn tuta_source(store: &Store) -> Account {
    let mut a = Account::new(crate::manage::model::Provider::Tuta);
    a.email = "ana@tuta.com".into();
    store.save_account(&a).unwrap();
    store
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
    a
}

/// Invitations are kept as Settings lists them: who sent them by name,
/// else address, and what accepting gives; never their keys.
#[test]
fn invitations_are_kept_without_their_keys() {
    use crate::sync::dav::Access;
    use crate::sync::tuta::ShareCapability;
    let received = |name: &str, capability| ReceivedInvitation {
        id: safe_email_bridge::ids::IdTuple::new("list", "inv1"),
        group: "grp".into(),
        name: "Team".into(),
        inviter_address: "bo@tuta.com".into(),
        inviter_name: name.into(),
        capability,
    };
    let named = CalendarInvitation::from(received("Bo", ShareCapability::Invite));
    assert_eq!(
        named,
        CalendarInvitation {
            id: "list/inv1".into(),
            name: "Team".into(),
            from: "Bo".into(),
            address: "bo@tuta.com".into(),
            access: Access::Share,
        }
    );
    let unnamed = CalendarInvitation::from(received("", ShareCapability::Read));
    assert_eq!(
        (unnamed.from.as_str(), unnamed.access),
        ("bo@tuta.com", Access::Read)
    );
    let json = serde_json::to_string(&named).unwrap();
    assert!(!json.contains("key"), "{json}");
}

#[test]
fn invitations_are_listed_as_last_read_and_go_with_the_source() {
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-inv-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&p).unwrap());
    let b = Backend::new(store.clone());
    assert!(b.tuta_calendar_invitations().is_empty());
    tuta_source(&store);
    let kept = vec![CalendarInvitation {
        id: "list/inv1".into(),
        name: "Team".into(),
        from: "Bo".into(),
        address: "bo@tuta.com".into(),
        access: crate::sync::dav::Access::ReadWrite,
    }];
    store
        .set_preference(INVITATIONS, &serde_json::to_string(&kept).unwrap())
        .unwrap();
    assert_eq!(b.tuta_calendar_invitations(), kept);
    store.set_preference(INVITATIONS, "not json").unwrap();
    assert!(b.tuta_calendar_invitations().is_empty(), "unreadable: none");
    store
        .set_preference(INVITATIONS, &serde_json::to_string(&kept).unwrap())
        .unwrap();
    b.disconnect_calendar().unwrap();
    assert!(b.tuta_calendar_invitations().is_empty());
    let _ = crate::sys::fs::remove_file(p);
}

/// An id that isn't one of Tuta's is refused before Tuta is asked.
#[test]
fn answering_checks_the_invitation_id() {
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-answer-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&p).unwrap());
    let b = Backend::new(store.clone());
    tuta_source(&store);
    for bad in [
        "",
        "no-slash",
        "/x",
        "x/",
        &format!("{}/x", "a".repeat(300)),
    ] {
        assert!(
            b.answer_tuta_calendar_invitation(bad, true).is_err(),
            "{bad:?}"
        );
    }
    let _ = crate::sys::fs::remove_file(p);
}

/// Tuta's calendars are shared to read, change, or also share them on;
/// the capabilities and access cross both ways.
#[test]
fn tuta_calendars_may_be_shared_on() {
    use crate::sync::dav::Access;
    use crate::sync::tuta::ShareCapability;
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-access-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&p).unwrap());
    let b = Backend::new(store.clone());
    tuta_source(&store);
    assert_eq!(
        b.calendar_access("tuta:grp"),
        [Access::Read, Access::ReadWrite, Access::Share]
    );
    for c in [
        ShareCapability::Read,
        ShareCapability::Write,
        ShareCapability::Invite,
    ] {
        assert_eq!(tuta_capability(tuta_access(c)).unwrap(), c);
    }
    assert!(tuta_capability(Access::FreeBusy).is_err());
    let _ = crate::sys::fs::remove_file(p);
}
