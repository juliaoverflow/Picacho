use super::*;
use safe_email_bridge::contacts::Field;
use safe_email_bridge::entity::Entity;
use safe_email_bridge::ids::IdTuple;

fn stored(id: &str, contact: Contact) -> StoredContact {
    StoredContact {
        id: IdTuple::new("CONTACTS", id),
        contact,
        wire: Entity::new(),
    }
}

#[test]
fn contacts_with_a_birthday_are_yearly_all_day_events() {
    let contacts = [
        stored(
            "c1",
            Contact {
                first_name: "Ann".into(),
                last_name: "Lee".into(),
                birthday: Some("1990-03-15".into()),
                ..Default::default()
            },
        ),
        stored(
            "c2",
            Contact {
                first_name: "Bo".into(),
                ..Default::default()
            },
        ),
        stored(
            "c3",
            Contact {
                company: "Acme".into(),
                birthday: Some("--07-04".into()),
                ..Default::default()
            },
        ),
    ];
    let events = birthday_events(&contacts, 1_767_258_000_000);
    assert_eq!(events.len(), 2, "Bo has no birthday");
    assert_eq!(events[0].id, IdTuple::new("CONTACTS", "c1"));
    let parsed = crate::sync::ical::parse(&events[0].ics).events;
    assert_eq!(parsed.len(), 1);
    let e = &parsed[0];
    assert_eq!(e.summary, "Ann Lee");
    assert_eq!(e.uid, "birthday-c1");
    assert!(e.all_day);
    assert!(e.recurrence.contains("FREQ=YEARLY"), "{}", e.recurrence);
    let acme = crate::sync::ical::parse(&events[1].ics).events;
    assert_eq!(
        acme[0].summary, "Acme",
        "named by the company without a name"
    );
    // The version doesn't change with the time it was made.
    let again = birthday_events(&contacts, 1_767_258_999_000);
    assert_eq!(events[0].etag, again[0].etag);
}

#[test]
fn leap_day_birthdays_without_a_year_are_kept() {
    let contacts = [stored(
        "c1",
        Contact {
            mail_addresses: vec![Field {
                value: "leap@example.org".into(),
                ..Default::default()
            }],
            birthday: Some("--02-29".into()),
            ..Default::default()
        },
    )];
    let events = birthday_events(&contacts, 0);
    assert_eq!(events.len(), 1);
    let e = &crate::sync::ical::parse(&events[0].ics).events[0];
    assert_eq!(e.summary, "leap@example.org");
    assert!(e.recurrence.contains("FREQ=YEARLY"));
}

#[test]
fn names_lose_control_characters_and_bad_dates_are_skipped() {
    let contacts = [
        stored(
            "c1",
            Contact {
                first_name: "Ev\u{202E}il\n".into(),
                birthday: Some("1980-01-02".into()),
                ..Default::default()
            },
        ),
        stored(
            "c2",
            Contact {
                first_name: "Bad".into(),
                birthday: Some("1980-13-45".into()),
                ..Default::default()
            },
        ),
    ];
    let events = birthday_events(&contacts, 0);
    assert_eq!(events.len(), 1);
    assert_eq!(
        crate::sync::ical::parse(&events[0].ics).events[0].summary,
        "Evil"
    );
}
