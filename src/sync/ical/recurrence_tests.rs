//! EXRULE, TRANSP, RDATE periods, RSCALE rules and repeating tasks
//! (`Event::exrules`, `Event::transparency`, `Event::rdate_periods`, `Rule`,
//! `task_occurrence`, `tasks_to_store`).
use super::*;
use chrono::Datelike as _;

fn at(text: &str) -> i64 {
    NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S")
        .unwrap()
        .and_utc()
        .timestamp()
}

fn calendar(body: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{body}END:VCALENDAR\r\n")
}

/// RFC 2445 §4.8.5.2: an EXRULE's times are left out of the series, the
/// start only where the rule itself picks it; it's written back as read.
#[test]
fn exrules_leave_their_times_out() {
    // Monday 5 January 2026, every day for two weeks, but weekends.
    let text = calendar(
        "BEGIN:VEVENT\r\nUID:x\r\nDTSTART:20260105T090000Z\r\nDTEND:20260105T100000Z\r\nRRULE:FREQ=DAILY;COUNT=14\r\nEXRULE:FREQ=WEEKLY;BYDAY=SA,SU\r\nEND:VEVENT\r\n",
    );
    let e = parse(&text).events.remove(0);
    assert_eq!(e.exrules, ["FREQ=WEEKLY;BYDAY=SA,SU"]);
    assert!(!e.kept.contains("EXRULE"));
    let all = occurrences(&e, &[], 0, i64::MAX / 2);
    assert_eq!(all.len(), 10);
    assert!(all.iter().all(|o| {
        let day = DateTime::from_timestamp(o.start, 0).unwrap().weekday();
        !matches!(day, chrono::Weekday::Sat | chrono::Weekday::Sun)
    }));
    // The start stays where the rule doesn't pick it; it goes where it does.
    let tuesdays = Event {
        exrules: vec!["FREQ=WEEKLY;BYDAY=TU".into()],
        ..e.clone()
    };
    let left = occurrences(&tuesdays, &[], 0, i64::MAX / 2);
    assert_eq!(left.len(), 12);
    assert_eq!(left[0].start, at("20260105T090000"));
    let mondays = Event {
        exrules: vec!["FREQ=WEEKLY;BYDAY=MO".into()],
        ..e.clone()
    };
    assert!(
        !occurrences(&mondays, &[], 0, i64::MAX / 2)
            .iter()
            .any(|o| o.start == at("20260105T090000"))
    );
    // Written back, and read again the same.
    let written = to_store(&Event {
        source: String::new(),
        ..e.clone()
    });
    assert!(written.contains("EXRULE:FREQ=WEEKLY;BYDAY=SA,SU\r\n"));
    assert_eq!(parse(&written).events[0].exrules, e.exrules);
    // An occurrence copied from the series carries none.
    assert!(all.iter().all(|o| o.exrules.is_empty()));
    // A rule too long or one too many isn't kept.
    let many: String = (0..20)
        .map(|i| format!("EXRULE:FREQ=WEEKLY;INTERVAL={}\r\n", i + 1))
        .collect();
    let text = calendar(&format!(
        "BEGIN:VEVENT\r\nUID:y\r\nDTSTART:20260105T090000Z\r\nRRULE:FREQ=DAILY\r\n{many}EXRULE:FREQ=DAILY;{}\r\nEND:VEVENT\r\n",
        "X".repeat(2000)
    ));
    let e = parse(&text).events.remove(0);
    assert_eq!(e.exrules.len(), MAX_EXRULES);
}

/// TRANSP is read from the event's own lines (not an alarm's), Outlook's
/// busy status stands in for it, and an all-day event without either is
/// free; marking it replaces both.
#[test]
fn transparency_is_read_and_set_from_the_events_own_lines() {
    let timed = Event {
        start: at("20260105T090000"),
        end: at("20260105T100000"),
        ..Default::default()
    };
    assert_eq!(timed.transparency(), None);
    assert!(timed.shows_busy());
    let day = Event {
        all_day: true,
        ..timed.clone()
    };
    assert!(!day.shows_busy());
    let in_alarm = Event {
        kept: "BEGIN:VALARM\r\nTRANSP:TRANSPARENT\r\nEND:VALARM\r\n".into(),
        ..timed.clone()
    };
    assert_eq!(in_alarm.transparency(), None);
    let busy_day = Event {
        kept: "transp:opaque\r\n".into(),
        ..day.clone()
    };
    assert_eq!(busy_day.transparency(), Some(false));
    assert!(busy_day.shows_busy());
    let outlook = Event {
        kept: "X-MICROSOFT-CDO-BUSYSTATUS:FREE\r\nCATEGORIES:Work\r\n".into(),
        ..timed.clone()
    };
    assert_eq!(outlook.transparency(), Some(true));
    assert!(!outlook.shows_busy());
    let mut marked = outlook.clone();
    marked.set_busy(true);
    assert_eq!(marked.kept, "TRANSP:OPAQUE\r\nCATEGORIES:Work\r\n");
    assert!(marked.shows_busy());
    let written = write_event(&marked);
    assert_eq!(written.matches("TRANSP:").count(), 1);
    assert_eq!(with_transparency("A:b\r\n", None), "A:b\r\n");
}

const BINS: &str = "BEGIN:VTODO\r\nUID:bins\r\nSUMMARY:Bins\r\nDTSTART:20261102T090000Z\r\nDUE:20261102T100000Z\r\nRRULE:FREQ=WEEKLY\r\nX-OTHER-APP:kept\r\nEND:VTODO\r\n";

/// RFC 5545 §3.8.5.3: a repeating VTODO is done an occurrence at a time.
/// The one to do is the latest due after the last one done, else the
/// next; done, it's an override of its own, and the series goes on.
#[test]
fn a_repeating_task_is_done_one_occurrence_at_a_time() {
    let now = at("20261118T120000");
    let series = parse_tasks(&calendar(BINS)).remove(0);
    assert!(task_repeats(&series));
    let t = task_occurrence(&series, &[], now).unwrap();
    assert_eq!(t.recurrence_id, Some(at("20261116T090000")));
    assert_eq!(t.start, at("20261116T100000"));
    assert_eq!(t.summary, "Bins");
    // Done: that occurrence's override, the series as it was.
    let done = Event {
        completed: true,
        completed_at: now,
        status: "COMPLETED".into(),
        ..t.clone()
    };
    let text = tasks_to_store(&done, &[]);
    let back = parse_tasks(&text);
    assert_eq!(back.len(), 2);
    let master = back.iter().find(|e| e.recurrence_id.is_none()).unwrap();
    assert!(!master.completed);
    assert!(master.source.contains("RRULE:FREQ=WEEKLY"));
    assert!(master.source.contains("X-OTHER-APP:kept"));
    let changed: Vec<Event> = back
        .iter()
        .filter(|e| e.recurrence_id.is_some())
        .cloned()
        .collect();
    assert_eq!(changed[0].recurrence_id, Some(at("20261116T090000")));
    assert!(changed[0].completed);
    // The next is to do now.
    let next = task_occurrence(master, &changed, now).unwrap();
    assert_eq!(next.recurrence_id, Some(at("20261123T090000")));
    assert!(!next.completed);
    // A new name is the series': every override says it too, and no
    // override is made for the occurrence renamed.
    let renamed = Event {
        summary: "Bins out".into(),
        ..next.clone()
    };
    let back = parse_tasks(&tasks_to_store(&renamed, &changed));
    assert_eq!(back.len(), 2);
    assert!(back.iter().all(|e| e.summary == "Bins out"));
    // A later due date is that occurrence's alone.
    let moved = Event {
        start: at("20261124T080000"),
        end: at("20261124T080000"),
        ..next.clone()
    };
    let back = parse_tasks(&tasks_to_store(&moved, &changed));
    assert_eq!(back.len(), 3);
    let own = back
        .iter()
        .find(|e| e.recurrence_id == Some(at("20261123T090000")))
        .unwrap();
    assert_eq!(own.start, at("20261124T080000"));
    // The whole series, with its overrides, written as one (an import).
    let whole = tasks_to_store(master, &changed);
    assert_eq!(parse_tasks(&whole).len(), 2);
    // Every occurrence done: none to do.
    let once = parse_tasks(&calendar(
        &BINS.replace("FREQ=WEEKLY", "FREQ=WEEKLY;COUNT=1"),
    ))
    .remove(0);
    let first = Event {
        recurrence_id: Some(at("20261102T090000")),
        completed: true,
        ..once.clone()
    };
    assert!(task_occurrence(&once, &[first], now).is_none());
    // A task that doesn't repeat is written as before.
    let plain = parse_tasks(&calendar(&BINS.replace("RRULE:FREQ=WEEKLY\r\n", ""))).remove(0);
    assert!(!task_repeats(&plain));
    assert_eq!(
        parse_tasks(&tasks_to_store(&plain, &[])).len(),
        parse_tasks(&task_to_store(&plain)).len()
    );
}

/// Overdue occurrences long past aren't gone through one by one: a task
/// repeating every hour for years is still shown at its latest.
#[test]
fn a_dense_old_series_finds_its_latest_occurrence() {
    let now = at("20261118T123000");
    let text = calendar(
        "BEGIN:VTODO\r\nUID:h\r\nSUMMARY:Check\r\nDTSTART:20200101T000000Z\r\nDUE:20200101T000000Z\r\nRRULE:FREQ=HOURLY\r\nEND:VTODO\r\n",
    );
    let series = parse_tasks(&text).remove(0);
    let t = task_occurrence(&series, &[], now).unwrap();
    assert_eq!(t.recurrence_id, Some(at("20261118T120000")));
}

/// RDATE;VALUE=PERIOD: each such repeat lasts its own time (RFC 5545
/// §3.8.5.2), and is written back as a period.
#[test]
fn rdate_periods_keep_their_own_length() {
    let text = calendar(
        "BEGIN:VEVENT\r\nUID:p\r\nDTSTART:20260105T090000Z\r\nDTEND:20260105T100000Z\r\nRDATE;VALUE=PERIOD:20260107T090000Z/20260107T120000Z,20260109T140000Z/PT30M\r\nRDATE:20260111T090000Z\r\nEND:VEVENT\r\n",
    );
    let e = parse(&text).events.remove(0);
    assert_eq!(
        e.rdates,
        [
            at("20260107T090000"),
            at("20260109T140000"),
            at("20260111T090000")
        ]
    );
    assert_eq!(
        e.rdate_periods,
        [
            (at("20260107T090000"), at("20260107T120000")),
            (at("20260109T140000"), at("20260109T143000"))
        ]
    );
    let all = occurrences(&e, &[], 0, i64::MAX / 2);
    let lengths: Vec<i64> = all.iter().map(|o| o.end - o.start).collect();
    assert_eq!(lengths, [3600, 3 * 3600, 1800, 3600]);
    // A long one begun before the range is still in it.
    let late = occurrences(&e, &[], at("20260107T113000"), at("20260108T000000"));
    assert_eq!(late.len(), 1);
    assert_eq!(late[0].end, at("20260107T120000"));
    // Written back as periods, and read again the same.
    let written = to_store(&Event {
        source: String::new(),
        ..e.clone()
    });
    assert!(
        written.contains("RDATE;VALUE=PERIOD:20260107T090000Z/20260107T120000Z\r\n"),
        "{written}"
    );
    assert!(written.contains("RDATE:20260111T090000Z\r\n"));
    let back = parse(&written).events.remove(0);
    assert_eq!(back.rdates, e.rdates);
    assert_eq!(back.rdate_periods, e.rdate_periods);
    // In a zone, the period's end is in it too.
    let zoned = calendar(
        "BEGIN:VEVENT\r\nUID:z\r\nDTSTART;TZID=Europe/Berlin:20260105T090000\r\nDTEND;TZID=Europe/Berlin:20260105T100000\r\nRDATE;VALUE=PERIOD;TZID=Europe/Berlin:20260107T090000/20260107T113000\r\nEND:VEVENT\r\n",
    );
    let z = parse(&zoned).events.remove(0);
    assert_eq!(z.rdate_periods[0].1 - z.rdate_periods[0].0, 9000);
    let written = to_store(&Event {
        source: String::new(),
        ..z
    });
    assert!(
        written
            .contains("RDATE;VALUE=PERIOD;TZID=Europe/Berlin:20260107T090000/20260107T113000\r\n")
    );
    // An end before the start, or a duration too long to count, is only
    // a start.
    let odd = calendar(
        "BEGIN:VEVENT\r\nUID:o\r\nDTSTART:20260105T090000Z\r\nDTEND:20260105T100000Z\r\nRDATE;VALUE=PERIOD:20260107T090000Z/20260106T090000Z,20260108T090000Z/P99999999999999999W\r\nEND:VEVENT\r\n",
    );
    let o = parse(&odd).events.remove(0);
    assert_eq!(o.rdates.len(), 2);
    assert!(o.rdate_periods.is_empty());
}

/// RSCALE rules with leap months and SKIP are read for the repeat editor
/// and said in words.
#[test]
fn rscale_rules_are_understood() {
    let rule = "RSCALE=HEBREW;FREQ=YEARLY;BYMONTH=5L,6;BYMONTHDAY=8;SKIP=FORWARD";
    let r = Rule::parse(rule).unwrap();
    assert_eq!(r.rscale, "HEBREW");
    assert_eq!(
        (r.by_month.as_slice(), r.leap_months.as_slice()),
        (&[6][..], &[5][..])
    );
    assert_eq!(r.skip, "FORWARD");
    assert!(Rule::understood(rule));
    assert_eq!(
        r.describe(),
        "Every year in the Hebrew calendar in leap month 5, month 6 on day 8 (later when the date doesn't exist)"
    );
    let leap_day = "RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=BACKWARD";
    assert!(Rule::understood(leap_day));
    assert_eq!(
        Rule::parse(leap_day).unwrap().describe(),
        "Every year (earlier when the date doesn't exist)"
    );
    assert!(!Rule::understood("RSCALE=MARTIAN;FREQ=YEARLY"));
    assert!(!Rule::expandable("RSCALE=MARTIAN;FREQ=YEARLY"));
    assert!(Rule::expandable("RSCALE=CHINESE;FREQ=HOURLY;BYHOUR=9"));
}

/// A rule set on a task that had none gets a DTSTART (its due date) to
/// repeat from; changed on an occurrence it's the series'; taken off, the
/// task is due when that occurrence was, and repeats no more.
#[test]
fn a_tasks_rule_is_set_changed_and_taken_off() {
    let now = at("20261118T120000");
    let plain = parse_tasks(&calendar(&BINS.replace(
        "DTSTART:20261102T090000Z\r\nDUE:20261102T100000Z\r\nRRULE:FREQ=WEEKLY\r\n",
        "DUE:20261102T100000Z\r\n",
    )))
    .remove(0);
    assert!(!task_repeats(&plain));
    let set = Event {
        recurrence: "FREQ=DAILY".into(),
        ..plain.clone()
    };
    let text = tasks_to_store(&set, &[]);
    assert!(text.contains("RRULE:FREQ=DAILY\r\n"), "{text}");
    assert!(text.contains("DTSTART:20261102T100000Z\r\n"), "{text}");
    assert!(text.contains("X-OTHER-APP:kept"));
    let series = parse_tasks(&text).remove(0);
    let t = task_occurrence(&series, &[], now).unwrap();
    assert_eq!(t.recurrence_id, Some(at("20261118T100000")));
    // A new task with a rule, written from its fields.
    let new = Event {
        uid: "n".into(),
        task: true,
        summary: "New".into(),
        start: at("20261102T100000"),
        end: at("20261102T100000"),
        utc: true,
        recurrence: "FREQ=WEEKLY".into(),
        ..Default::default()
    };
    let text = task_to_store(&new);
    assert!(text.contains("DTSTART:20261102T100000Z\r\n"), "{text}");
    // Another rule, from an occurrence.
    let series = parse_tasks(&calendar(BINS)).remove(0);
    let t = task_occurrence(&series, &[], now).unwrap();
    let monthly = Event {
        recurrence: "FREQ=MONTHLY".into(),
        ..t.clone()
    };
    let text = tasks_to_store(&monthly, &[]);
    assert!(text.contains("RRULE:FREQ=MONTHLY\r\n") && !text.contains("FREQ=WEEKLY"));
    // Taken off: due when this occurrence was, no RRULE, no overrides.
    let done_before = Event {
        recurrence_id: Some(at("20261109T090000")),
        completed: true,
        ..series.clone()
    };
    let off = Event {
        recurrence: String::new(),
        ..t
    };
    let text = tasks_to_store(&off, &[done_before]);
    let back = parse_tasks(&text);
    assert_eq!(back.len(), 1, "{text}");
    assert!(!task_repeats(&back[0]));
    assert_eq!(back[0].start, at("20261116T100000"));
    assert!(!text.contains("RECURRENCE-ID"));
}

/// An all-day event's RDATEs are dates: a repeat of its own length is
/// written as a changed occurrence, which other apps read too.
#[test]
fn all_day_rdate_periods_are_written_as_changed_occurrences() {
    let text = calendar(
        "BEGIN:VEVENT\r\nUID:d\r\nDTSTART;VALUE=DATE:20260105\r\nDTEND;VALUE=DATE:20260106\r\nRDATE;VALUE=PERIOD:20260110/P3D\r\nEND:VEVENT\r\n",
    );
    let e = parse(&text).events.remove(0);
    assert!(e.all_day);
    assert_eq!(
        e.rdate_periods,
        [(at("20260110T000000"), at("20260113T000000"))]
    );
    let written = to_store(&Event {
        source: String::new(),
        ..e.clone()
    });
    assert!(!written.contains("PERIOD"), "{written}");
    assert!(
        written.contains("RDATE;VALUE=DATE:20260110\r\n"),
        "{written}"
    );
    assert!(
        written.contains("RECURRENCE-ID;VALUE=DATE:20260110\r\n"),
        "{written}"
    );
    assert!(
        written.contains("DTEND;VALUE=DATE:20260113\r\n"),
        "{written}"
    );
    let (series, overrides) = files::grouped(parse(&written).events).remove(0);
    let all = occurrences(&series, &overrides, 0, i64::MAX / 2);
    let days: Vec<i64> = all.iter().map(|o| (o.end - o.start) / 86_400).collect();
    assert_eq!(days, [1, 3]);
    // Written whole, the same; a changed one already there is kept as is.
    let whole = to_store_all(&e, &[]);
    assert_eq!(whole.matches("BEGIN:VEVENT").count(), 2);
    let own = Event {
        start: at("20260111T000000"),
        end: at("20260112T000000"),
        recurrence_id: Some(at("20260110T000000")),
        ..e.clone()
    };
    let kept = with_period_overrides(&e, std::slice::from_ref(&own));
    assert_eq!(kept, [own]);
}
