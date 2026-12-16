use super::*;

fn at(text: &str) -> i64 {
    NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S")
        .unwrap()
        .and_utc()
        .timestamp()
}

const MASTER: &str = "BEGIN:VEVENT\r\nUID:reading\r\nSERIES-UID:123e4567\r\nSUMMARY:Reading club\r\nDTSTART;TZID=Europe/Berlin:20261021T160000\r\nDTEND;TZID=Europe/Berlin:20261021T170000\r\nSRULE;LOOKAHEAD-COUNT=4;LOOKAHEAD-PERIOD=\"P60D\":FREQ=WEEKLY\r\nSXDATE;TZID=Europe/Berlin:20261104T160000\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT10M\r\nEND:VALARM\r\nEND:VEVENT\r\n";

#[test]
fn masters_and_members_are_told_apart() {
    let m = master_in(MASTER).unwrap();
    assert_eq!(m.kind, "VEVENT");
    assert_eq!(m.uid, "reading");
    assert_eq!(m.series_uid, "123e4567");
    assert_eq!(m.rule, "FREQ=WEEKLY");
    assert_eq!(m.lookahead_count, Some(4));
    assert_eq!(m.lookahead_period, Some(60 * 86_400));
    assert_eq!(m.excluded, [at("20261104T150000")]);
    assert!(!m.split && m.last.is_none());
    assert_eq!(m.tzid, "Europe/Berlin");
    // An alarm's lines aren't the master's; a plain event isn't one.
    assert!(member_in(MASTER).is_none());
    assert!(
        master_in("BEGIN:VEVENT\r\nUID:x\r\nDTSTART:20260101T000000Z\r\nEND:VEVENT\r\n").is_none()
    );
    let member = "SERIES-ID;TZID=Europe/Berlin:20261028T160000\r\nRELATED-TO;RELTYPE=SERIES-MASTER:reading\r\n";
    assert_eq!(
        member_in(member),
        Some(Member {
            master: "reading".into(),
            id: at("20261028T150000"),
        })
    );
    // A parent isn't a series master.
    assert!(member_in("SERIES-ID:20261028T150000Z\r\nRELATED-TO:reading\r\n").is_none());
}

/// §8.2: after the master (or LAST-SERIES-ID), as far ahead as the
/// lookahead says, SXDATEs and members made already left out.
#[test]
fn the_next_members_keep_to_the_lookahead() {
    let m = master_in(MASTER).unwrap();
    let now = at("20261020T000000");
    let next = next_members(&m, &[], now);
    // 28 Oct, (4 Nov left out), 11, 18, 25 Nov: four ahead of now.
    assert_eq!(
        next,
        [
            at("20261028T150000"),
            at("20261111T150000"),
            at("20261118T150000"),
            at("20261125T150000"),
        ]
    );
    // Two made: two more.
    let made = [at("20261028T150000"), at("20261111T150000")];
    assert_eq!(next_members(&m, &made, now).len(), 2);
    // From LAST-SERIES-ID on.
    let later = Series {
        last: Some(at("20261118T150000")),
        ..m.clone()
    };
    assert_eq!(next_members(&later, &[], now)[0], at("20261125T150000"));
    // None from a split series, and none passed long ago.
    let split = Series {
        split: true,
        ..m.clone()
    };
    assert!(next_members(&split, &[], now).is_empty());
    let late = next_members(&m, &[], at("20261126T000000"));
    assert!(late.iter().all(|t| *t > at("20261125T000000")));
    // Without a lookahead: the system's, at most `MAX_AHEAD_MEMBERS`.
    let open = Series {
        lookahead_count: None,
        lookahead_period: None,
        ..m.clone()
    };
    let n = next_members(&open, &[], now);
    assert!(n.len() <= MAX_AHEAD_MEMBERS);
    assert!(n.iter().all(|t| *t <= now + DEFAULT_AHEAD));
    // SDATEs count too.
    let dated = Series {
        rule: String::new(),
        dates: vec![at("20261030T100000")],
        ..m
    };
    assert_eq!(next_members(&dated, &[], now), [at("20261030T100000")]);
}

/// A member is the master without its pattern or identity, at its own
/// time on the master's wall clock (across the change from summer time),
/// naming its master.
#[test]
fn a_member_is_written_from_its_master() {
    let m = master_in(MASTER).unwrap();
    let id = at("20261028T150000");
    let uid = member_uid("reading", id);
    assert_eq!(uid, member_uid("reading", id));
    assert_ne!(uid, member_uid("reading", id + 1));
    let text = member_text(MASTER, &m, id, &uid, at("20261020T000000"));
    assert!(text.contains(&format!("UID:{uid}\r\n")));
    assert!(text.contains("SERIES-ID;TZID=Europe/Berlin:20261028T160000\r\n"));
    assert!(text.contains("RELATED-TO;RELTYPE=SERIES-MASTER:reading\r\n"));
    assert!(text.contains("DTSTART;TZID=Europe/Berlin:20261028T160000\r\n"));
    assert!(text.contains("DTEND;TZID=Europe/Berlin:20261028T170000\r\n"));
    assert!(text.contains("SERIES-UID:123e4567\r\n"));
    assert!(text.contains("BEGIN:VALARM\r\n"));
    assert!(!text.contains("SRULE") && !text.contains("SXDATE") && !text.contains("UID:reading"));
    assert_eq!(member_in(&text).map(|m| m.id), Some(id));
    let event = crate::sync::ical::parse(&format!("BEGIN:VCALENDAR\r\n{text}END:VCALENDAR\r\n"))
        .events
        .remove(0);
    assert_eq!(event.start, id);
    assert_eq!(event.end, id + 3600);
    assert_eq!(event.series_member().unwrap().master, "reading");
    // The master moves on, its LAST-SERIES-ID written as its start is.
    let moved = with_last_series_id(MASTER, id, at("20261020T000000"));
    assert!(moved.contains("LAST-SERIES-ID;TZID=Europe/Berlin:20261028T160000\r\n"));
    assert_eq!(master_in(&moved).unwrap().last, Some(id));
    let again = with_last_series_id(&moved, id + 7 * 86_400, 0);
    assert_eq!(again.matches("LAST-SERIES-ID").count(), 1);
}

/// §5.1: a master moved is split where it was, and makes nothing more.
#[test]
fn a_moved_master_is_split() {
    let m = Series {
        last: Some(at("20261111T150000")),
        ..master_in(MASTER).unwrap()
    };
    let kept = "SERIES-UID:123e4567\r\nSRULE;LOOKAHEAD-COUNT=4;LOOKAHEAD-PERIOD=P60D:FREQ=WEEKLY;COUNT=9\r\n";
    let split = split_kept(kept, &m);
    assert!(split.contains(
        "SRULE;SPLIT=YES;LOOKAHEAD-COUNT=4;LOOKAHEAD-PERIOD=\"P60D\":FREQ=WEEKLY;UNTIL=20261111T150000Z\r\n"
    ));
    assert!(split.starts_with("SERIES-UID:123e4567\r\n"));
    let back = master_in(&split).unwrap();
    assert!(back.split);
}

#[test]
fn the_first_entry_is_found_and_replaced() {
    let text = format!(
        "BEGIN:VCALENDAR\r\nBEGIN:VJOURNAL\r\nUID:o\r\nRECURRENCE-ID:20260101T000000Z\r\nEND:VJOURNAL\r\n{}END:VCALENDAR\r\n",
        MASTER.replace("VEVENT", "VJOURNAL")
    );
    let first = first_component(&text).unwrap();
    assert!(first.contains("UID:reading"));
    let replaced = replace_first_component(&text, "BEGIN:VJOURNAL\r\nUID:new\r\nEND:VJOURNAL\r\n");
    assert!(replaced.contains("UID:new") && !replaced.contains("UID:reading"));
    assert!(replaced.contains("UID:o"));
    assert!(replaced.ends_with("END:VCALENDAR\r\n"));
}
