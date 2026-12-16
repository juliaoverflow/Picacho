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
