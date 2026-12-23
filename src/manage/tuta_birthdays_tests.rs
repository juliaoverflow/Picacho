use super::*;
use safe_email_bridge::contacts::Contact;
use safe_email_bridge::contacts::book::StoredContact;
use safe_email_bridge::ids::IdTuple;

fn birthdays() -> Vec<crate::sync::tuta::TutaEvent> {
    crate::sync::tuta::birthdays::birthday_events(
        &[StoredContact {
            id: IdTuple::new("CL", "ann"),
            contact: Contact {
                first_name: "Ann".into(),
                birthday: Some("1990-03-15".into()),
                ..Default::default()
            },
            wire: Default::default(),
        }],
        0,
    )
}

#[test]
fn birthdays_are_kept_in_their_own_calendar() {
    let href = birthdays_href("acc");
    let stored = tuta_birthday(&href, birthdays().remove(0)).unwrap();
    assert_eq!(stored.calendar, "tuta-birthdays:acc");
    assert!(is_tuta_birthdays(&stored.calendar));
    assert!(!is_tuta_birthdays("tuta:grp"));
    assert_eq!(stored.href, "tuta-birthday:CL/ann");
    assert_eq!(stored.event.summary, "Ann");
    assert!(stored.event.all_day);
    assert!(
        !stored.calendar.starts_with("tuta:"),
        "never taken for a calendar at Tuta"
    );
}

#[test]
fn the_birthday_calendar_is_read_only_and_keeps_its_colour() {
    let href = birthdays_href("acc");
    let c = tuta_birthday_calendar(&href, &[]);
    assert_eq!(c.href, href);
    assert!(!c.writable && c.primary && c.no_sharing && c.transparent);
    assert_eq!(c.name, "Birthdays");
    let mut chosen = c.clone();
    chosen.color = "#123456".into();
    assert_eq!(tuta_birthday_calendar(&href, &[chosen]).color, "#123456");
    assert_eq!(
        tuta_birthday_calendar(&birthdays_href("other"), &[c]).color,
        COLOR,
        "each account's its own"
    );
}

#[test]
fn reading_the_contacts_makes_the_birthday_calendar_again() {
    use crate::manage::model::Provider;
    let path =
        crate::sys::temp_dir().join(format!("picacho-tuta-birthdays-{}", uuid::Uuid::new_v4()));
    let keys = std::sync::Arc::new(crate::manage::vault::MemoryKeys::default());
    let b = Backend::new(std::sync::Arc::new(
        crate::manage::store::Store::open_with_keys(&path, keys).expect("a store"),
    ));
    let a = Account::new(Provider::Tuta);
    let server = caldav::Server {
        url: crate::sync::tuta::api_origin(),
        tuta_account: a.id.clone(),
        ..Default::default()
    };
    b.set_cal_pref(
        super::super::SERVER,
        &serde_json::to_string(&server).unwrap(),
    )
    .unwrap();
    let card = |birthday: &str| Card {
        href: "tuta:CL/ann".into(),
        name: "Ann".into(),
        birthday: birthday.into(),
        ..Default::default()
    };
    let href = birthdays_href(&a.id);
    let meeting = Stored {
        event: crate::sync::ical::Event {
            uid: "m1".into(),
            summary: "Meeting".into(),
            ..Default::default()
        },
        calendar: "tuta:grp".into(),
        href: "tuta:EV/m1".into(),
        ..Default::default()
    };
    b.save_events(vec![meeting.clone()]).unwrap();
    b.refresh_tuta_birthdays(&a, &[card("1990-03-15")]);
    let all = b.calendar_events();
    assert!(
        all.iter().any(|e| e.href == meeting.href),
        "other events stay"
    );
    let events: Vec<Stored> = all.into_iter().filter(|e| e.calendar == href).collect();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].calendar, href);
    assert!(b.calendars().iter().any(|c| c.href == href));
    // Another account's source is left alone.
    let other = Account::new(Provider::Tuta);
    b.refresh_tuta_birthdays(&other, &[]);
    assert_eq!(b.calendar_events().len(), 2);
    // A birthday changed, then none.
    b.refresh_tuta_birthdays(&a, &[card("1990-03-16")]);
    let changed = b.calendar_events();
    let birthday = changed.iter().find(|e| e.calendar == href).unwrap();
    assert_ne!(birthday.etag, events[0].etag);
    b.refresh_tuta_birthdays(&a, &[card("")]);
    let left = b.calendar_events();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].href, meeting.href);
    assert!(!b.calendars().iter().any(|c| c.href == href));
}
