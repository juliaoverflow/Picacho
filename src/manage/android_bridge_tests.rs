// The phone's apps' bridge, apart from Android: items as the providers'
// columns hold them and back, merged onto what's kept; and the requests
// Android's side makes (`bridge_call`) against contacts and notes on this
// computer: plan, items, a change, a conflict, a removal.
use super::rows::{apply, fields_of};
use super::*;
use crate::manage::vault::MemoryKeys;

const EVENT: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ev-1\r\nDTSTART;TZID=Europe/Berlin:20270104T090000\r\nDTEND;TZID=Europe/Berlin:20270104T093000\r\nRRULE:FREQ=WEEKLY;COUNT=5\r\nEXDATE;TZID=Europe/Berlin:20270118T090000\r\nSUMMARY:Standup\r\nLOCATION:Room 4\r\nX-OTHER-APP:kept\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nDESCRIPTION:Standup\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:ev-1\r\nRECURRENCE-ID;TZID=Europe/Berlin:20270111T090000\r\nDTSTART;TZID=Europe/Berlin:20270111T100000\r\nDTEND;TZID=Europe/Berlin:20270111T103000\r\nSUMMARY:Standup, later\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn events_go_to_the_calendars_columns_and_back_keeping_what_they_cant_hold() {
    let f = fields_of(Holds::Calendar, EVENT).unwrap();
    assert_eq!(f["title"], "Standup");
    assert_eq!(f["tz"], "Europe/Berlin");
    assert_eq!(f["rrule"], "FREQ=WEEKLY;COUNT=5");
    assert_eq!(f["exdate"].as_array().unwrap().len(), 1);
    assert_eq!(f["reminders"], serde_json::json!([10]));
    let exceptions = f["exceptions"].as_array().unwrap();
    assert_eq!(exceptions.len(), 1);
    assert_eq!(exceptions[0]["title"], "Standup, later");
    let start = f["dtstart"].as_i64().unwrap();
    assert_eq!(start % 1000, 0);

    // The phone renamed it, cancelled one more occurrence, and moved the
    // changed one again.
    let mut changed = f.clone();
    changed["title"] = "Daily standup".into();
    changed["reminders"] = serde_json::json!([5, 30]);
    let mut moved = exceptions[0].clone();
    moved["title"] = "Standup, latest".into();
    let cancelled = serde_json::json!({
        "recurrenceId": start + 3 * 7 * 86_400_000,
        "cancelled": true,
    });
    changed["exceptions"] = serde_json::json!([moved, cancelled]);
    let text = apply(Holds::Calendar, Some(EVENT), &changed).unwrap();
    assert!(text.contains("SUMMARY:Daily standup"), "{text}");
    assert!(text.contains("X-OTHER-APP:kept"), "{text}");
    assert!(text.contains("SUMMARY:Standup\\, latest"), "{text}");
    assert!(text.contains("UID:ev-1"));
    let again = fields_of(Holds::Calendar, &text).unwrap();
    assert_eq!(again["exdate"].as_array().unwrap().len(), 2);
    assert_eq!(again["reminders"], serde_json::json!([5, 30]));
    assert_eq!(again["tz"], "Europe/Berlin");
    assert_eq!(again["dtstart"], f["dtstart"]);

    // Made on the phone: a new event, all day.
    let new = apply(
        Holds::Calendar,
        None,
        &serde_json::json!({
            "title": "Holiday", "dtstart": 1_798_761_600_000i64, "dtend": 1_798_848_000_000i64,
            "allDay": true, "tz": "UTC",
        }),
    )
    .unwrap();
    let read = fields_of(Holds::Calendar, &new).unwrap();
    assert_eq!(read["title"], "Holiday");
    assert_eq!(read["allDay"], true);
    assert!(new.contains("@picacho"));
}

/// The provider's RDATEs are times alone: a repeat with its own length
/// (RDATE;VALUE=PERIOD) goes as an exception, and comes back the same.
#[test]
fn rdate_periods_go_to_the_phone_as_exceptions() {
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:p-1\r\nDTSTART:20270104T090000Z\r\nDTEND:20270104T100000Z\r\nRDATE;VALUE=PERIOD:20270106T090000Z/PT3H\r\nRDATE:20270108T090000Z\r\nSUMMARY:Workshop\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let f = fields_of(Holds::Calendar, text).unwrap();
    assert_eq!(f["rdate"].as_array().unwrap().len(), 2);
    let exceptions = f["exceptions"].as_array().unwrap();
    assert_eq!(exceptions.len(), 1);
    let x = &exceptions[0];
    assert_eq!(x["recurrenceId"], x["dtstart"]);
    assert_eq!(
        x["dtend"].as_i64().unwrap() - x["dtstart"].as_i64().unwrap(),
        3 * 3_600_000
    );
    assert_eq!(x["title"], "Workshop");
    // Back from the phone as it was: that repeat still lasts three hours.
    let back = apply(Holds::Calendar, Some(text), &f).unwrap();
    let cal = crate::sync::ical::parse(&back);
    let (series, overrides) = crate::sync::ical::files::grouped(cal.events).remove(0);
    let all = crate::sync::ical::occurrences(&series, &overrides, 0, i64::MAX / 2);
    let lengths: Vec<i64> = all.iter().map(|o| o.end - o.start).collect();
    assert_eq!(lengths, [3600, 3 * 3600, 3600]);
    // An extra date the phone took away takes its period along.
    let mut fewer = f.clone();
    fewer["rdate"] = serde_json::json!([f["rdate"][1].clone()]);
    fewer["exceptions"] = serde_json::json!([]);
    let back = apply(Holds::Calendar, Some(text), &fewer).unwrap();
    assert!(!back.contains("PERIOD"), "{back}");
}

#[test]
fn tasks_notes_and_cards_go_to_their_apps_columns_and_back() {
    let todo = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t-1\r\nSUMMARY:Stamps\r\nDUE;VALUE=DATE:20270110\r\nPRIORITY:1\r\nX-JTX:kept\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let f = fields_of(Holds::Tasks, todo).unwrap();
    assert_eq!(f["title"], "Stamps");
    // A CalDAV calendar keeping tasks too: they aren't the phone's
    // calendar's events, nor a task list's events its tasks.
    assert!(fields_of(Holds::Calendar, todo).is_none());
    assert!(fields_of(Holds::Tasks, EVENT).is_none());
    assert_eq!(f["priority"], 1);
    assert_eq!(f["status"], 0);
    assert_eq!(f["allDay"], true);
    let mut done = f.clone();
    done["status"] = 2.into();
    let text = apply(Holds::Tasks, Some(todo), &done).unwrap();
    assert!(
        text.contains("STATUS:COMPLETED") && text.contains("X-JTX:kept"),
        "{text}"
    );
    assert_eq!(fields_of(Holds::Tasks, &text).unwrap()["status"], 2);
    // A new place: written from its fields, keeping what's kept.
    let mut placed = f.clone();
    placed["location"] = "Post office".into();
    let text = apply(Holds::Tasks, Some(todo), &placed).unwrap();
    assert!(
        text.contains("LOCATION:Post office") && text.contains("X-JTX:kept"),
        "{text}"
    );

    let note = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VJOURNAL\r\nUID:n-1\r\nSUMMARY:Ideas\r\nDESCRIPTION:A garden\r\nCATEGORIES:home\r\nX-OTHER:kept\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
    let f = fields_of(Holds::Notes, note).unwrap();
    assert_eq!(f["categories"], serde_json::json!(["home"]));
    // Dated, but not the day it was made (it says none): a journal entry.
    // One dated the day it was made, as Picacho's are, is a note.
    assert_eq!(f["journal"], false);
    let made = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VJOURNAL\r\nUID:n-2\r\nCREATED:20261101T100000Z\r\nDTSTART;VALUE=DATE:20261101\r\nSUMMARY:Idea\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
    assert_eq!(fields_of(Holds::Notes, made).unwrap()["journal"], false);
    let diary = made.replace("DTSTART;VALUE=DATE:20261101", "DTSTART;VALUE=DATE:20261024");
    assert_eq!(fields_of(Holds::Notes, &diary).unwrap()["journal"], true);
    let mut edited = f.clone();
    edited["description"] = "A pond".into();
    let text = apply(Holds::Notes, Some(note), &edited).unwrap();
    assert!(text.contains("DESCRIPTION:A pond") && text.contains("X-OTHER:kept"));

    let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c-1\r\nFN:Amy Adams\r\nEMAIL;TYPE=work:amy@example.org\r\nTEL:+1 555 0100\r\nBDAY:1990-05-01\r\nX-OTHER:kept\r\nEND:VCARD\r\n";
    let f = fields_of(Holds::Contacts, card).unwrap();
    assert_eq!(f["emails"], serde_json::json!(["amy@example.org"]));
    assert_eq!(f["birthday"], "1990-05-01");
    let mut edited = f.clone();
    edited["phones"] = serde_json::json!(["+1 555 0100", "+1 555 0199"]);
    edited["photo"] = "iVBORw0KGgo=".into();
    let text = apply(Holds::Contacts, Some(card), &edited).unwrap();
    assert!(
        text.contains("+1 555 0199") && text.contains("X-OTHER:kept"),
        "{text}"
    );
    assert_eq!(
        fields_of(Holds::Contacts, &text).unwrap()["photo"],
        "iVBORw0KGgo="
    );
    // Nothing to name it by: refused.
    assert!(apply(Holds::Contacts, None, &serde_json::json!({})).is_err());
}

#[test]
fn android_asks_for_its_collections_and_items_and_hands_back_changes() -> Result<()> {
    use serde_json::{Value, json};
    let path = crate::sys::temp_dir().join(format!("picacho-bridge-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default()))?;
    let b = Arc::new(Backend::new(Arc::new(store)));
    let call =
        |v: Value| -> Value { serde_json::from_str(&b.bridge_call(&v.to_string())).unwrap() };
    // Off: nothing planned, nothing answered.
    assert_eq!(call(json!({"op": "plan"}))["accounts"], json!([]));
    let offered = b.dav_offered();
    let book = offered
        .iter()
        .find(|o| o.holds == Holds::Contacts)
        .unwrap()
        .clone();
    let notes = offered
        .iter()
        .find(|o| o.holds == Holds::Notes)
        .unwrap()
        .clone();
    assert!(
        b.set_android_bridge_collection(&book.id, Some(Target::Contacts))
            .is_err()
    );
    b.set_android_bridge(true)?;
    assert!(
        b.set_android_bridge_collection(&book.id, Some(Target::Calendar))
            .is_err()
    );
    b.set_android_bridge_collection(&book.id, Some(Target::Contacts))?;
    b.set_android_bridge_collection(&notes.id, Some(Target::Jtx))?;
    let plan = call(json!({"op": "plan"}));
    // What's on this computer is one account on the phone, named for it.
    assert_eq!(plan["accounts"].as_array().unwrap().len(), 1);
    assert_eq!(
        plan["accounts"][0]["name"],
        t!("manage-android-bridge-on-this-phone").as_ref()
    );
    let collections: Vec<&Value> = plan["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|a| a["collections"].as_array().unwrap())
        .collect();
    assert_eq!(collections.len(), 2);
    assert!(
        collections
            .iter()
            .any(|c| c["target"] == "jtx" && c["holds"] == "notes")
    );

    // Made on the phone: in Picacho.
    let made = call(json!({
        "op": "put", "collection": book.id,
        "fields": {"name": "Amy Adams", "emails": ["amy@example.org"]},
    }));
    assert!(made["error"].is_null(), "{made}");
    let name = made["name"].as_str().unwrap().to_owned();
    let etag = made["etag"].as_str().unwrap().to_owned();
    assert!(b.contacts().iter().any(|c| c.name == "Amy Adams"));
    let items = call(json!({"op": "items", "collection": book.id}));
    let item = &items["items"][0];
    assert_eq!(item["name"], name.as_str());
    assert_eq!(item["fields"]["name"], "Amy Adams");

    // Changed on the phone over the version it had.
    let changed = call(json!({
        "op": "put", "collection": book.id, "name": name, "etag": etag,
        "fields": {"name": "Amy Adams-Lee", "emails": ["amy@example.org"]},
    }));
    assert_eq!(changed["conflict"], false);
    assert!(b.contacts().iter().any(|c| c.name == "Amy Adams-Lee"));
    // Changed on the phone over a version Picacho no longer has: Picacho's
    // stays, the phone's is kept beside it.
    let conflict = call(json!({
        "op": "put", "collection": book.id, "name": name, "etag": etag,
        "fields": {"name": "Amy A.", "emails": ["amy@example.org"]},
    }));
    assert_eq!(conflict["conflict"], true);
    assert_ne!(conflict["name"], name.as_str());
    let names: Vec<String> = b.contacts().into_iter().map(|c| c.name).collect();
    assert!(names.contains(&"Amy Adams-Lee".to_owned()) && names.contains(&"Amy A.".to_owned()));

    // Removed on the phone at a version Picacho no longer has: it stays.
    let stale = call(json!({"op": "delete", "collection": book.id, "name": name, "etag": etag}));
    assert_eq!(stale["conflict"], true);
    let now = call(json!({"op": "items", "collection": book.id}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["name"] == name.as_str())
        .unwrap()["etag"]
        .clone();
    call(json!({"op": "delete", "collection": book.id, "name": name, "etag": now}));
    assert!(b.contacts().iter().all(|c| c.name != "Amy Adams-Lee"));

    // A note from jtx Board.
    let note = call(json!({
        "op": "put", "collection": notes.id,
        "fields": {"summary": "From jtx", "description": "On the phone", "categories": ["phone"]},
    }));
    assert!(note["error"].is_null(), "{note}");
    assert!(
        b.user_notes(None)
            .iter()
            .any(|n| n.journal.summary == "From jtx")
    );

    // Forbidden by the organization: the phone is told of no accounts (and
    // removes them), nothing is answered, and it can't be turned on; what
    // was chosen comes back once the policy allows it again.
    {
        let _policy = crate::manage::policy::testing::set(crate::manage::policy::Policy {
            disable_system_bridges: true,
            ..Default::default()
        });
        assert_eq!(call(json!({"op": "plan"}))["accounts"], json!([]));
        assert!(call(json!({"op": "items", "collection": notes.id}))["error"].is_string());
        assert!(b.set_android_bridge(true).is_err());
    }
    assert!(b.android_bridge().chosen.contains_key(&notes.id));

    // Off: nothing more is answered, and nothing is chosen.
    b.set_android_bridge(false)?;
    assert!(call(json!({"op": "items", "collection": notes.id}))["error"].is_string());
    assert!(b.android_bridge().chosen.is_empty());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Writes a store for trying the bridge on a phone or emulator: a contact
/// and a note on this computer, the bridge on with the address book in
/// Contacts and the notebook in jtx Board. `PICACHO_BRIDGE_STORE` names the
/// folder; push it as the app's `files/picacho`.
///
/// With `PICACHO_BRIDGE_CA` (a PEM file), that authority is trusted, as for
/// a test CalDAV server's certificate, and a mail account that never
/// connects takes Picacho past its first-run screens: connect the server
/// in Settings → Calendar there and choose its collections in Connected
/// Apps.
#[test]
#[ignore = "writes a store for a device: PICACHO_BRIDGE_STORE"]
fn write_a_store_for_a_device() -> Result<()> {
    let path = std::path::PathBuf::from(
        std::env::var("PICACHO_BRIDGE_STORE").expect("PICACHO_BRIDGE_STORE"),
    );
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default()))?;
    let b = Arc::new(Backend::new(Arc::new(store)));
    b.save_contact(crate::sync::carddav::Card {
        uid: "amy-1".into(),
        name: "Amy Adams".into(),
        emails: vec!["amy@example.org".into()],
        phones: vec!["+1 555 0100".into()],
        ..Default::default()
    })?;
    b.add_user_note(&crate::manage::backend::journal::NoteDraft {
        title: "From Picacho".into(),
        body: "A note".into(),
        ..Default::default()
    })?;
    if let Ok(pem) = std::env::var("PICACHO_BRIDGE_CA") {
        let mut trust = crate::sync::trust::saved(&b.store);
        trust.add_authorities(&crate::sys::fs::read(pem)?, true, false)?;
        crate::sync::trust::save(&b.store, &trust)?;
        // Picacho opens on its first-run screens until it has a mail
        // account, and Settings is past them: one that never connects.
        let mut mail = crate::manage::model::Account::new(crate::manage::model::Provider::Imap);
        mail.email = "ana@example.invalid".into();
        mail.incoming_host = "example.invalid".into();
        b.store.save_account(&mail)?;
    }
    b.set_android_bridge(true)?;
    for o in b.dav_offered() {
        match o.holds {
            Holds::Contacts => b.set_android_bridge_collection(&o.id, Some(Target::Contacts))?,
            Holds::Notes => b.set_android_bridge_collection(&o.id, Some(Target::Jtx))?,
            _ => {}
        }
    }
    b.store.flush();
    Ok(())
}

/// Reads what a device wrote into a store pulled back from it
/// (`PICACHO_BRIDGE_STORE`): the contacts, events, tasks and notes it has
/// now.
#[test]
#[ignore = "reads a store from a device: PICACHO_BRIDGE_STORE"]
fn read_a_store_from_a_device() -> Result<()> {
    let path = std::path::PathBuf::from(
        std::env::var("PICACHO_BRIDGE_STORE").expect("PICACHO_BRIDGE_STORE"),
    );
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    for c in b.contacts() {
        println!("contact: {} {:?} {:?}", c.name, c.emails, c.phones);
    }
    for e in b.calendar_events() {
        println!("event: {} at {}", e.event.summary, e.event.start);
    }
    for t in b.calendar_tasks().into_iter().chain(b.completed_tasks()) {
        println!("task: {} done={}", t.event.summary, t.event.completed);
    }
    for n in b.user_notes(None) {
        println!("note: {} / {}", n.journal.summary, n.journal.description);
    }
    Ok(())
}
