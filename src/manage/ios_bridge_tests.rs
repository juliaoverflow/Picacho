// The iPhone's apps' bridge, apart from iOS: items as EventKit and
// Contacts hold them and back, merged onto what's kept; a copy's passes
// (`sync`, `written`) and the Contact Provider extension's pages against
// contacts on this computer.
use super::*;
use crate::manage::backend::ios_rows::{
    fields_of, from_ios, removed_occurrences, rule_from_ios, rule_to_ios,
};
use crate::manage::vault::MemoryKeys;
use serde_json::{Value, json};

const EVENT: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:ev-1\r\nDTSTART;TZID=Europe/Berlin:20270104T090000\r\nDTEND;TZID=Europe/Berlin:20270104T093000\r\nRRULE:FREQ=WEEKLY;COUNT=5;BYDAY=MO;WKST=MO\r\nEXDATE;TZID=Europe/Berlin:20270118T090000\r\nSUMMARY:Standup\r\nX-OTHER-APP:kept\r\nATTENDEE;CN=Bo:mailto:bo@example.org\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nDESCRIPTION:Standup\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:ev-1\r\nRECURRENCE-ID;TZID=Europe/Berlin:20270111T090000\r\nDTSTART;TZID=Europe/Berlin:20270111T100000\r\nDTEND;TZID=Europe/Berlin:20270111T103000\r\nSUMMARY:Standup, later\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

#[test]
fn events_go_to_eventkit_and_back_keeping_what_it_cant_hold() {
    let f = fields_of(Holds::Calendar, EVENT).unwrap();
    assert_eq!(f["title"], "Standup");
    assert_eq!(f["tz"], "Europe/Berlin");
    assert_eq!(f["alarms"], json!([10]));
    assert_eq!(f["rule"]["freq"], "weekly");
    assert_eq!(f["rule"]["count"], 5);
    assert_eq!(f["rule"]["days"], json!([{"day": 2, "week": 0}]));
    assert_eq!(f["exdates"].as_array().unwrap().len(), 1);
    assert_eq!(f["exceptions"].as_array().unwrap().len(), 1);
    assert_eq!(f["exceptions"][0]["title"], "Standup, later");

    // Renamed on the iPhone, alarms changed. EventKit tells no removed
    // occurrences, and the same rule: the item's own stays, WKST and all.
    let mut changed = f.clone();
    changed["title"] = "Daily standup".into();
    changed["alarms"] = json!([5]);
    changed.as_object_mut().unwrap().remove("exdates");
    let merged = from_ios(Holds::Calendar, &changed, Some(EVENT));
    assert_eq!(merged["rrule"], "FREQ=WEEKLY;COUNT=5;BYDAY=MO;WKST=MO");
    assert_eq!(merged["exdate"].as_array().unwrap().len(), 1);
    let text =
        super::super::android_bridge::rows::apply(Holds::Calendar, Some(EVENT), &merged).unwrap();
    assert!(text.contains("SUMMARY:Daily standup"), "{text}");
    assert!(text.contains("X-OTHER-APP:kept"), "{text}");
    assert!(text.contains("bo@example.org"), "{text}");
    assert!(text.contains("SUMMARY:Standup\\, later"), "{text}");
    assert!(text.contains("EXDATE"), "{text}");

    // Every other week now, until a date.
    let mut rule = f["rule"].clone();
    rule["interval"] = 2.into();
    rule["count"] = 0.into();
    rule["until"] = json!(1_801_000_000_000i64);
    let written = rule_from_ios(&rule, "FREQ=WEEKLY;COUNT=5;BYDAY=MO;WKST=MO", false);
    assert!(
        written.starts_with("FREQ=WEEKLY;INTERVAL=2;UNTIL="),
        "{written}"
    );
    assert!(written.ends_with("Z;BYDAY=MO"), "{written}");
    assert_eq!(rule_to_ios(&written)["interval"], 2);
    // An all-day series ends on a date.
    let all_day = rule_from_ios(&rule, "", true);
    let until = all_day.split("UNTIL=").nth(1).unwrap();
    assert_eq!(until.split(';').next().unwrap().len(), 8, "{all_day}");
    // A rule EventKit can't hold is never written there, nor lost here.
    let hourly = "FREQ=DAILY;BYHOUR=9,17";
    assert!(rule_to_ios(hourly).is_null());
    assert_eq!(rule_from_ios(&Value::Null, hourly, false), hourly);
    assert_eq!(rule_from_ios(&Value::Null, "FREQ=DAILY", false), "");
    assert_eq!(
        rule_from_ios(
            &json!({"freq": "monthly", "days": [{"day": 3, "week": -1}]}),
            "",
            false
        ),
        "FREQ=MONTHLY;BYDAY=-1TU"
    );
}

/// EventKit has no EXRULE: the times a series' EXRULE leaves out go as
/// removed occurrences, and the rule stays in Picacho's copy.
#[test]
fn exrules_go_to_eventkit_as_removed_occurrences() {
    let text = EVENT.replace(
        "RRULE:FREQ=WEEKLY;COUNT=5;BYDAY=MO;WKST=MO\r\n",
        "RRULE:FREQ=WEEKLY;COUNT=5;BYDAY=MO;WKST=MO\r\nEXRULE:FREQ=MONTHLY;BYDAY=1MO\r\n",
    );
    let f = fields_of(Holds::Calendar, &text).unwrap();
    // 4 January 2027, the first Monday of the month, at 09:00 in Berlin.
    let first_monday = json!(1_799_049_600_000_i64);
    let dates = f["exdates"].as_array().unwrap();
    assert!(dates.contains(&first_monday), "{dates:?}");
    // The kept EXDATE and the rule's first Mondays (4 January, 1 February);
    // the rule's times past the series' end (COUNT=5) aren't sent.
    assert_eq!(dates.len(), 3, "{dates:?}");
    let back = from_ios(Holds::Calendar, &f, Some(&text));
    assert_eq!(
        crate::sync::ical::parse(
            &super::super::android_bridge::rows::apply(Holds::Calendar, Some(&text), &back)
                .unwrap()
        )
        .events
        .remove(0)
        .exrules,
        ["FREQ=MONTHLY;BYDAY=1MO"]
    );
}

#[test]
fn an_occurrence_removed_in_calendar_is_removed_in_picacho() {
    let f = fields_of(Holds::Calendar, EVENT).unwrap();
    let week = 7 * 86_400_000i64;
    let start = f["start"].as_i64().unwrap();
    // Weekly, five times, the third removed already: 4 Jan, 11 Jan (moved
    // on its own), 25 Jan and 1 Feb.
    let window = json!({"start": start - 10 * 86_400_000, "end": start + 60 * 86_400_000});
    let mut read = f.clone();
    read["occurrenceWindow"] = window.clone();
    read["occurrences"] = json!([start, start + week, start + 4 * week]);
    assert_eq!(removed_occurrences(&read, EVENT), vec![start + 3 * week]);
    let merged = from_ios(Holds::Calendar, &read, Some(EVENT));
    assert_eq!(merged["exdate"].as_array().unwrap().len(), 2);
    // The one moved on its own, removed: its change goes too.
    read["occurrences"] = json!([start, start + 3 * week, start + 4 * week]);
    let merged = from_ios(Holds::Calendar, &read, Some(EVENT));
    assert_eq!(merged["exceptions"], json!([]), "{merged}");
    // All there: none removed.
    read["occurrences"] = json!([start, start + week, start + 3 * week, start + 4 * week]);
    assert!(removed_occurrences(&read, EVENT).is_empty());
    // One Picacho doesn't expect: EventKit repeats it otherwise; nothing
    // is taken.
    read["occurrences"] = json!([start, start + 2 * week]);
    assert!(removed_occurrences(&read, EVENT).is_empty());
    // The rule changed there: nothing is taken either.
    read["occurrences"] = json!([start]);
    read["rule"]["interval"] = 2.into();
    assert!(removed_occurrences(&read, EVENT).is_empty());
}

#[test]
fn reminders_and_contacts_go_to_ios_and_back() {
    let todo = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t-1\r\nSUMMARY:Stamps\r\nDUE;VALUE=DATE:20270110\r\nPRIORITY:1\r\nSTATUS:IN-PROCESS\r\nX-OTHER:kept\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let f = fields_of(Holds::Tasks, todo).unwrap();
    assert_eq!(f["title"], "Stamps");
    assert_eq!(f["priority"], 1);
    assert_eq!(f["completed"], false);
    assert_eq!(f["allDay"], true);
    // Under way stays under way while not done; done is done.
    let merged = from_ios(Holds::Tasks, &f, Some(todo));
    assert_eq!(merged["status"], 1);
    let mut done = f.clone();
    done["completed"] = true.into();
    let merged = from_ios(Holds::Tasks, &done, Some(todo));
    assert_eq!(merged["status"], 2);
    let text =
        super::super::android_bridge::rows::apply(Holds::Tasks, Some(todo), &merged).unwrap();
    assert!(text.contains("STATUS:COMPLETED") && text.contains("X-OTHER:kept"));
    // Notes have no place on iOS.
    let note = "BEGIN:VCALENDAR\r\nBEGIN:VJOURNAL\r\nUID:n\r\nSUMMARY:x\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
    assert!(fields_of(Holds::Notes, note).is_none());

    let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nUID:c-1\r\nFN:Amy Jo Adams\r\nNICKNAME:AJ,Ames\r\nNOTE:Met in Lisbon\r\nEMAIL:amy@example.org\r\nX-OTHER:kept\r\nEND:VCARD\r\n";
    let f = fields_of(Holds::Contacts, card).unwrap();
    assert_eq!(f["given"], "Amy Jo");
    assert_eq!(f["family"], "Adams");
    assert_eq!(f["nickname"], "AJ");
    let mut edited = f.clone();
    edited["family"] = "Adams-Lee".into();
    edited["nickname"] = "Amy".into();
    let merged = from_ios(Holds::Contacts, &edited, Some(card));
    assert_eq!(merged["name"], "Amy Jo Adams-Lee");
    assert_eq!(merged["nicknames"], json!(["Amy", "Ames"]));
    // A note iOS doesn't give Picacho stays; one it gives is taken.
    assert_eq!(f["note"], "Met in Lisbon");
    edited.as_object_mut().unwrap().remove("note");
    let merged = from_ios(Holds::Contacts, &edited, Some(card));
    assert_eq!(merged["note"], "Met in Lisbon");
    edited["note"] = "Met in Porto".into();
    assert_eq!(
        from_ios(Holds::Contacts, &edited, Some(card))["note"],
        "Met in Porto"
    );
}

fn store() -> (std::path::PathBuf, Arc<Backend>) {
    let path = crate::sys::temp_dir().join(format!("picacho-ios-bridge-{}", uuid::Uuid::new_v4()));
    let store = Store::open_with_keys(&path, Arc::new(MemoryKeys::default())).unwrap();
    (path, Arc::new(Backend::new(Arc::new(store))))
}

fn everything_allowed() {
    set_state(State {
        known: true,
        provider: true,
        local_contacts: true,
        local_calendars: true,
        local_reminders: true,
        denied: Vec::new(),
    });
    set_store_shared(true);
}

#[test]
fn a_contacts_copy_goes_both_ways() -> Result<()> {
    everything_allowed();
    let (path, b) = store();
    let call =
        |v: Value| -> Value { serde_json::from_str(&b.ios_bridge_call(&v.to_string())).unwrap() };
    b.save_contact(crate::sync::carddav::Card {
        uid: "amy-1".into(),
        name: "Amy Adams".into(),
        emails: vec!["amy@example.org".into()],
        ..Default::default()
    })?;
    let book = b
        .dav_offered()
        .into_iter()
        .find(|o| o.holds == Holds::Contacts)
        .unwrap();
    assert!(
        b.set_ios_bridge_collection(&book.id, Some(Target::ContactsCopy))
            .is_err()
    );
    b.set_ios_bridge(true)?;
    assert!(
        b.set_ios_bridge_collection(&book.id, Some(Target::Calendar))
            .is_err()
    );
    b.set_ios_bridge_collection(&book.id, Some(Target::ContactsCopy))?;
    let plan = call(json!({"op": "plan"}));
    assert_eq!(plan["collections"][0]["target"], "contacts_copy");
    assert_eq!(plan["provider"], false);

    // The first pass: nothing in iOS yet, Picacho's to write.
    let first = call(json!({"op": "sync", "collection": book.id, "container": "g-1", "items": []}));
    let writes = first["writes"].as_array().unwrap();
    assert_eq!(writes.len(), 1, "{first}");
    assert!(writes[0]["id"].is_null());
    assert_eq!(writes[0]["fields"]["given"], "Amy");
    let name = writes[0]["name"].as_str().unwrap().to_owned();
    call(json!({"op": "written", "collection": book.id, "written": [
        {"id": "ios-1", "name": name, "etag": writes[0]["etag"], "fp": "fp-1"},
    ]}));
    assert_eq!(
        call(json!({"op": "plan"}))["collections"][0]["container"],
        "g-1"
    );

    // Nothing changed: nothing asked for, nothing to write.
    let quiet = call(json!({"op": "sync", "collection": book.id,
        "items": [{"id": "ios-1", "fp": "fp-1"}]}));
    assert_eq!(quiet["writes"], json!([]));
    assert_eq!(quiet["removes"], json!([]));

    // Rewritten in Contacts without a change Picacho keeps: nothing is
    // written to the account.
    let before = b.contacts().into_iter().find(|c| c.uid == "amy-1").unwrap();
    let same = call(json!({"op": "sync", "collection": book.id, "items": [
        {"id": "ios-1", "fp": "fp-1b", "fields": {"given": "Amy", "family": "Adams",
            "emails": ["amy@example.org"]}},
    ]}));
    assert_eq!(same["writes"], json!([]), "{same}");
    assert_eq!(
        b.contacts().into_iter().find(|c| c.uid == "amy-1").unwrap(),
        before
    );
    assert_eq!(Map::load(&b.store, &book.id).items["ios-1"].seen, "fp-1b");

    // Changed in Contacts: its fields asked for, then saved in Picacho.
    let asked = call(json!({"op": "sync", "collection": book.id,
        "items": [{"id": "ios-1", "fp": "fp-2"}, {"id": "ios-2", "fp": "fp-3"}]}));
    assert_eq!(asked["want"], json!(["ios-1", "ios-2"]));
    let done = call(json!({"op": "sync", "collection": book.id, "items": [
        {"id": "ios-1", "fp": "fp-2", "fields": {"given": "Amy", "family": "Adams-Lee",
            "emails": ["amy@example.org"]}},
        {"id": "ios-2", "fp": "fp-3", "fields": {"given": "Bo", "family": "Lindqvist",
            "phones": ["+46 8 123"]}},
    ]}));
    assert_eq!(done["failures"], 0, "{done}");
    assert_eq!(done["writes"], json!([]), "{done}");
    let names: Vec<String> = b.contacts().into_iter().map(|c| c.name).collect();
    assert!(names.contains(&"Amy Adams-Lee".to_owned()), "{names:?}");
    assert!(names.contains(&"Bo Lindqvist".to_owned()), "{names:?}");

    // Changed in Picacho: written over iOS's.
    let mut amy = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Amy Adams-Lee")
        .unwrap();
    amy.phones = vec!["+1 555 0100".into()];
    b.save_contact(amy)?;
    let back = call(json!({"op": "sync", "collection": book.id,
        "items": [{"id": "ios-1", "fp": "fp-2"}, {"id": "ios-2", "fp": "fp-3"}]}));
    let writes = back["writes"].as_array().unwrap();
    assert_eq!(writes.len(), 1, "{back}");
    assert_eq!(writes[0]["id"], "ios-1");
    assert_eq!(writes[0]["fields"]["phones"], json!(["+1 555 0100"]));
    // Changed in both: Picacho's goes back over iOS's, and iOS's is kept
    // beside it, copied over as a contact of its own.
    let both = call(json!({"op": "sync", "collection": book.id, "items": [
        {"id": "ios-1", "fp": "fp-4", "fields": {"given": "Amy", "family": "A.",
            "emails": ["amy@example.org"]}},
        {"id": "ios-2", "fp": "fp-3"},
    ]}));
    let writes = both["writes"].as_array().unwrap();
    assert_eq!(writes.len(), 2, "{both}");
    assert!(writes.iter().any(|w| w["id"] == "ios-1"));
    assert!(
        writes
            .iter()
            .any(|w| w["id"].is_null() && w["fields"]["family"] == "A.")
    );
    let names: Vec<String> = b.contacts().into_iter().map(|c| c.name).collect();
    assert!(names.contains(&"Amy Adams-Lee".to_owned()) && names.contains(&"Amy A.".to_owned()));
    let written: Vec<Value> = writes
        .iter()
        .enumerate()
        .map(|(i, w)| {
            json!({"id": w["id"].as_str().map(str::to_owned).unwrap_or(format!("ios-new-{i}")),
                "name": w["name"], "etag": w["etag"], "fp": format!("fp-w{i}")})
        })
        .collect();
    call(json!({"op": "written", "collection": book.id, "written": written}));

    // Removed in Contacts: removed in Picacho.
    let items: Vec<Value> = Map::load(&b.store, &book.id)
        .items
        .iter()
        .filter(|(id, _)| *id != "ios-2")
        .map(|(id, m)| json!({"id": id, "fp": m.seen}))
        .collect();
    let removed = call(json!({"op": "sync", "collection": book.id, "items": items}));
    assert_eq!(removed["failures"], 0, "{removed}");
    assert!(b.contacts().iter().all(|c| c.name != "Bo Lindqvist"));

    // Every one of many gone at once: copied back, not removed.
    let mut many = Map::load(&b.store, &book.id);
    for i in 0..6 {
        many.items.insert(
            format!("ios-x{i}"),
            Mapped {
                name: format!("x{i}.vcf"),
                etag: "\"x\"".into(),
                seen: "fp".into(),
            },
        );
    }
    many.save(&b.store, &book.id)?;
    let before = b.contacts().len();
    let empty = call(json!({"op": "sync", "collection": book.id, "items": []}));
    assert_eq!(b.contacts().len(), before);
    assert_eq!(empty["writes"].as_array().unwrap().len(), before, "{empty}");

    // The group deleted in Contacts: no longer shown there, kept in the
    // account.
    call(json!({"op": "container_gone", "collection": book.id}));
    assert!(!b.ios_bridge().chosen.contains_key(&book.id));
    assert_eq!(b.contacts().len(), before);
    b.set_ios_bridge_collection(&book.id, Some(Target::ContactsCopy))?;
    call(json!({"op": "sync", "collection": book.id, "container": "g-1", "items": []}));

    // No longer shown: the copy is dropped, then forgotten.
    b.set_ios_bridge_collection(&book.id, None)?;
    let plan = call(json!({"op": "plan"}));
    assert_eq!(plan["collections"], json!([]));
    assert_eq!(plan["drop"][0]["collection"], book.id.as_str());
    assert_eq!(plan["drop"][0]["container"], "g-1");
    call(json!({"op": "dropped", "collection": book.id}));
    assert_eq!(call(json!({"op": "plan"}))["drop"], json!([]));

    // Forbidden by the organization: nothing planned, and it can't be
    // turned on.
    b.set_ios_bridge_collection(&book.id, Some(Target::ContactsCopy))?;
    {
        let _policy = crate::manage::policy::testing::set(crate::manage::policy::Policy {
            disable_system_bridges: true,
            ..Default::default()
        });
        assert_eq!(call(json!({"op": "plan"}))["collections"], json!([]));
        assert!(b.set_ios_bridge(true).is_err());
    }
    b.set_ios_bridge(false)?;
    assert!(b.ios_bridge().chosen.is_empty());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn the_contact_provider_pages_contacts_and_tells_what_changed() -> Result<()> {
    everything_allowed();
    let (path, b) = store();
    let call =
        |v: Value| -> Value { serde_json::from_str(&b.ios_bridge_call(&v.to_string())).unwrap() };
    for (uid, name) in [("a", "Amy Adams"), ("b", "Bo Lindqvist"), ("c", "Cy Ng")] {
        b.save_contact(crate::sync::carddav::Card {
            uid: uid.into(),
            name: name.into(),
            emails: vec![format!("{uid}@example.org")],
            ..Default::default()
        })?;
    }
    let book = b
        .dav_offered()
        .into_iter()
        .find(|o| o.holds == Holds::Contacts)
        .unwrap();
    // Off: nothing listed.
    let empty = call(json!({"op": "provider_page", "offset": 0, "count": 10}));
    assert_eq!(empty["items"], json!([]));
    b.set_ios_bridge(true)?;
    b.set_ios_bridge_collection(&book.id, Some(Target::Contacts))?;
    assert_eq!(call(json!({"op": "plan"}))["provider"], true);

    let first = call(json!({"op": "provider_page", "offset": 0, "count": 2}));
    let generation = first["generation"].as_str().unwrap().to_owned();
    assert_eq!(first["items"].as_array().unwrap().len(), 2);
    assert_eq!(first["more"], true);
    let second = call(
        json!({"op": "provider_page", "generation": generation, "offset": 2,
        "count": 2}),
    );
    assert_eq!(second["items"].as_array().unwrap().len(), 1);
    assert_eq!(second["more"], false);
    // Changes before Contacts holds a generation: it reads them all.
    assert_eq!(
        call(json!({"op": "provider_changes", "generation": generation}))["expired"],
        true
    );
    call(json!({"op": "provider_done", "generation": generation}));
    let none = call(json!({"op": "provider_changes", "generation": generation}));
    assert_eq!(none["updated"], json!([]));

    // A contact changed, one removed: told, under a new generation.
    let mut amy = b.contacts().into_iter().find(|c| c.uid == "a").unwrap();
    amy.name = "Amy Adams-Lee".into();
    b.save_contact(amy)?;
    let bo = b.contacts().into_iter().find(|c| c.uid == "b").unwrap();
    b.delete_contact(&bo.uid)?;
    // A page of the old generation is expired.
    assert_eq!(
        call(
            json!({"op": "provider_page", "generation": generation, "offset": 2,
            "count": 2})
        )["expired"],
        true
    );
    let changed = call(json!({"op": "provider_changes", "generation": generation}));
    assert_ne!(changed["generation"], generation.as_str());
    assert_eq!(changed["updated"].as_array().unwrap().len(), 1, "{changed}");
    assert_eq!(changed["updated"][0]["fields"]["family"], "Adams-Lee");
    assert_eq!(changed["deleted"].as_array().unwrap().len(), 1);
    // Chosen elsewhere: Contacts is told they're all gone.
    let now = changed["generation"].as_str().unwrap().to_owned();
    b.set_ios_bridge_collection(&book.id, Some(Target::ContactsCopy))?;
    let gone = call(json!({"op": "provider_changes", "generation": now}));
    assert_eq!(gone["deleted"].as_array().unwrap().len(), 2, "{gone}");
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn what_ios_doesnt_allow_isnt_offered() {
    let mut s = State {
        known: true,
        ..Default::default()
    };
    assert_eq!(
        Target::Contacts.unavailable(&s, true),
        Some(Unavailable::OldIos)
    );
    s.provider = true;
    assert_eq!(
        Target::Contacts.unavailable(&s, false),
        Some(Unavailable::Encrypted)
    );
    assert_eq!(Target::Contacts.unavailable(&s, true), None);
    assert_eq!(
        Target::ContactsCopy.unavailable(&s, true),
        Some(Unavailable::ICloudContacts)
    );
    assert_eq!(
        Target::Calendar.unavailable(&s, true),
        Some(Unavailable::ICloudCalendars)
    );
    s.local_calendars = true;
    s.denied = vec!["calendars".into()];
    assert_eq!(
        Target::Calendar.unavailable(&s, true),
        Some(Unavailable::Denied)
    );
    assert_eq!(Target::for_holds(Holds::Notes), &[] as &[Target]);
}
