use super::*;
use safe_email_bridge::calendar::{CalendarEvent, TriggerUnit, ics};

fn trigger(amount: i64, unit: TriggerUnit) -> Trigger {
    Trigger { amount, unit }
}

fn info(text: &str) -> Entity {
    let mut e = Entity::new();
    e.set_aggregates(ALARM_INFO, vec![Entity::new().with(TRIGGER, text)]);
    e
}

fn stored(infos: &[(&str, &str)]) -> StoredEvent {
    StoredEvent {
        id: IdTuple::new("events", "e1"),
        event: CalendarEvent::default(),
        alarm_infos: infos.iter().map(|(l, e)| IdTuple::new(*l, *e)).collect(),
        wire: Entity::new(),
        decryption_errors: false,
    }
}

#[test]
fn triggers_are_read_from_alarm_infos() {
    assert_eq!(
        trigger_of(&info("15M")),
        Some(trigger(15, TriggerUnit::Minutes))
    );
    assert_eq!(trigger_of(&info("1D")), Some(trigger(1, TriggerUnit::Days)));
    for bad in ["", "15S", "M", &"9".repeat(40)] {
        assert_eq!(trigger_of(&info(bad)), None, "{bad:?}");
    }
    assert_eq!(trigger_of(&Entity::new()), None);
}

#[test]
fn an_event_gets_only_the_users_own_reminders_once_each() {
    let triggers: HashMap<String, Trigger> = [
        ("a".to_owned(), trigger(15, TriggerUnit::Minutes)),
        ("b".to_owned(), trigger(1, TriggerUnit::Hours)),
        ("c".to_owned(), trigger(15, TriggerUnit::Minutes)),
    ]
    .into();
    let infos = [
        IdTuple::new("mine", "a"),
        // Another member's alarm on the shared calendar's event.
        IdTuple::new("theirs", "b"),
        IdTuple::new("mine", "b"),
        IdTuple::new("mine", "c"),
        // Deleted since: not loaded.
        IdTuple::new("mine", "gone"),
    ];
    assert_eq!(
        triggers_for(&infos, "mine", &triggers),
        [
            trigger(15, TriggerUnit::Minutes),
            trigger(1, TriggerUnit::Hours)
        ]
    );
    assert!(triggers_for(&infos, "other", &triggers).is_empty());
}

#[test]
fn an_event_keeps_a_bounded_number_of_reminders() {
    let triggers: HashMap<String, Trigger> = (0..100)
        .map(|i| (format!("a{i}"), trigger(i + 1, TriggerUnit::Minutes)))
        .collect();
    let infos: Vec<IdTuple> = (0..100)
        .map(|i| IdTuple::new("mine", format!("a{i}")))
        .collect();
    assert_eq!(
        triggers_for(&infos, "mine", &triggers).len(),
        MAX_EVENT_ALARMS
    );
}

#[test]
fn alarm_infos_are_asked_for_once_each() {
    let events = [
        stored(&[("mine", "a"), ("theirs", "x"), ("mine", "b")]),
        stored(&[("mine", "b")]),
        stored(&[]),
    ];
    assert_eq!(own_ids(&events, "mine"), ["a", "b"]);
    assert!(own_ids(&events, "nobody").is_empty());
}

/// A Tuta event's reminders read here, and come back to Tuta as they were
/// when the event is saved again, so an edit keeps them.
#[test]
fn reminders_survive_a_round_trip_through_picacho() {
    let event = CalendarEvent {
        uid: Some("u-2@example.org".into()),
        summary: "Dentist".into(),
        start_ms: 1_767_258_000_000,
        end_ms: 1_767_259_800_000,
        alarms: vec![
            trigger(15, TriggerUnit::Minutes),
            trigger(1, TriggerUnit::Days),
        ],
        ..Default::default()
    };
    let text = ics::export(std::slice::from_ref(&event), 0, "-//test//EN", 0);
    let here = crate::sync::ical::parse(&text).events;
    assert_eq!(here.len(), 1);
    let mut seconds = here[0].alarms.clone();
    seconds.sort_unstable();
    assert_eq!(seconds, [15 * 60, 86_400]);
    let back = ics::parse(&crate::sync::ical::to_store(&here[0]))
        .unwrap()
        .events;
    let mut offsets: Vec<i64> = back[0].alarms.iter().map(Trigger::offset_ms).collect();
    offsets.sort_unstable();
    assert_eq!(offsets, [15 * 60_000, 86_400_000]);
}
