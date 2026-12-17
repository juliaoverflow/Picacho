use super::*;

fn day(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y%m%d")
        .to_string()
}
fn moment(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap()
        .format("%Y%m%dT%H%M%S")
        .to_string()
}
fn at(d: &str) -> i64 {
    NaiveDate::parse_from_str(d, "%Y%m%d")
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp()
}
fn series(start: &str, rule: &str) -> Event {
    Event {
        start: at(start),
        end: at(start) + 86_400,
        all_day: true,
        recurrence: rule.into(),
        ..Default::default()
    }
}
/// A timed series in UTC, starting `start` (`YYYYMMDDTHHMMSS`).
fn timed(start: &str, rule: &str) -> Event {
    let t = NaiveDateTime::parse_from_str(start, "%Y%m%dT%H%M%S")
        .unwrap()
        .and_utc()
        .timestamp();
    Event {
        start: t,
        end: t + 1800,
        utc: true,
        recurrence: rule.into(),
        ..Default::default()
    }
}
fn first(e: &Event, n: usize) -> Vec<String> {
    rscale_starts(e, e.start, e.start + 20 * 366 * 86_400)
        .unwrap()
        .into_iter()
        .take(n)
        .map(day)
        .collect()
}
fn first_times(e: &Event, n: usize) -> Vec<String> {
    rscale_starts(e, e.start, e.start + 20 * 366 * 86_400)
        .unwrap()
        .into_iter()
        .take(n)
        .map(moment)
        .collect()
}

#[test]
fn rfc_7529_examples() {
    // §4.3.1: Chinese New Year.
    assert_eq!(
        first(&series("20130210", "RSCALE=CHINESE;FREQ=YEARLY"), 5),
        ["20130210", "20140131", "20150219", "20160208", "20170128"]
    );
    // §4.3.2: the first day of the Ethiopic 13th month.
    assert_eq!(
        first(
            &series("20130906", "RSCALE=ETHIOPIC;FREQ=MONTHLY;BYMONTH=13"),
            5
        ),
        ["20130906", "20140906", "20150906", "20160906", "20170906"]
    );
    // §4.3.3: an anniversary in Adar I, moved to Adar in common years.
    assert_eq!(
        first(
            &series(
                "20140208",
                "RSCALE=HEBREW;FREQ=YEARLY;BYMONTH=5L;BYMONTHDAY=8;SKIP=FORWARD"
            ),
            5
        ),
        ["20140208", "20150227", "20160217", "20170306", "20180223"]
    );
    // §4.3.4: 29 February, on 1 March in common years.
    assert_eq!(
        first(
            &series("20120229", "RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=FORWARD"),
            6
        ),
        [
            "20120229", "20130301", "20140301", "20150301", "20160229", "20170301"
        ]
    );
    // The same without SKIP only in leap years.
    assert_eq!(
        first(&series("20120229", "RSCALE=GREGORIAN;FREQ=YEARLY"), 2),
        ["20120229", "20160229"]
    );
    // BACKWARD: 28 February.
    assert_eq!(
        first(
            &series(
                "20120229",
                "RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=BACKWARD;COUNT=3"
            ),
            9
        ),
        ["20120229", "20130228", "20140228"]
    );
}

#[test]
fn rata_die_is_chronos_day_count() {
    let scale = Scale::of(AnyCalendarKind::Gregorian);
    let d = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let rd = rd_of_naive(d);
    let g = scale.at(rd);
    assert_eq!(
        (
            g.year().extended_year(),
            g.month().ordinal,
            g.day_of_month().0
        ),
        (2026, 12, 15)
    );
    assert_eq!(naive_of(rd), Some(d));
    assert_eq!(weekday_of(rd), d.weekday());
}

/// Hours, minutes and seconds repeat in another calendar's days too.
#[test]
fn shorter_than_a_day() {
    assert_eq!(
        first_times(
            &timed(
                "20260101T000000",
                "RSCALE=GREGORIAN;FREQ=HOURLY;INTERVAL=6;COUNT=5"
            ),
            9
        ),
        [
            "20260101T000000",
            "20260101T060000",
            "20260101T120000",
            "20260101T180000",
            "20260102T000000"
        ]
    );
    // MINUTELY expands BYSECOND; BYHOUR limits it.
    assert_eq!(
        first_times(
            &timed(
                "20260101T085800",
                "RSCALE=HEBREW;FREQ=MINUTELY;INTERVAL=1;BYHOUR=9;BYSECOND=0,30;COUNT=4"
            ),
            9
        ),
        // DTSTART is the first, counted by COUNT, though the rule doesn't
        // pick it.
        [
            "20260101T085800",
            "20260101T090000",
            "20260101T090030",
            "20260101T090100"
        ]
    );
    // SECONDLY with BYSECOND as a limit.
    assert_eq!(
        first_times(
            &timed(
                "20260101T000000",
                "RSCALE=GREGORIAN;FREQ=SECONDLY;BYSECOND=0,20,40;COUNT=4"
            ),
            9
        ),
        [
            "20260101T000000",
            "20260101T000020",
            "20260101T000040",
            "20260101T000100"
        ]
    );
    // HOURLY on the Hebrew calendar's Shabbat eve only: Friday, every
    // six hours.
    let fridays = first_times(
        &timed(
            "20260102T000000",
            "RSCALE=HEBREW;FREQ=HOURLY;INTERVAL=6;BYDAY=FR;COUNT=6",
        ),
        9,
    );
    assert_eq!(
        fridays,
        [
            "20260102T000000",
            "20260102T060000",
            "20260102T120000",
            "20260102T180000",
            "20260109T000000",
            "20260109T060000"
        ]
    );
}

/// BYHOUR, BYMINUTE and BYSECOND expand a day; BYSETPOS picks among the
/// day's times.
#[test]
fn times_of_day_expand_and_set_positions_pick() {
    assert_eq!(
        first_times(
            &timed(
                "20260101T090000",
                "RSCALE=HEBREW;FREQ=DAILY;BYHOUR=9,17;BYMINUTE=0,30;COUNT=6"
            ),
            9
        ),
        [
            "20260101T090000",
            "20260101T093000",
            "20260101T170000",
            "20260101T173000",
            "20260102T090000",
            "20260102T093000"
        ]
    );
    assert_eq!(
        first_times(
            &timed(
                "20260101T090000",
                "RSCALE=GREGORIAN;FREQ=DAILY;BYHOUR=9,10,11;BYSETPOS=-1;COUNT=3"
            ),
            9
        ),
        ["20260101T090000", "20260101T110000", "20260102T110000"]
    );
    // All-day events have no time of day: BYHOUR changes nothing.
    assert_eq!(
        first(
            &series(
                "20260101",
                "RSCALE=GREGORIAN;FREQ=DAILY;BYHOUR=9,17;COUNT=3"
            ),
            9
        ),
        ["20260101", "20260102", "20260103"]
    );
}

/// RFC 5545 §3.3.10's examples, by way of RSCALE=GREGORIAN.
#[test]
fn week_start_week_numbers_and_year_days() {
    // WKST changes which week a Sunday is in.
    assert_eq!(
        first(
            &series(
                "19970805",
                "RSCALE=GREGORIAN;FREQ=WEEKLY;INTERVAL=2;COUNT=4;BYDAY=TU,SU;WKST=MO"
            ),
            9
        ),
        ["19970805", "19970810", "19970819", "19970824"]
    );
    assert_eq!(
        first(
            &series(
                "19970805",
                "RSCALE=GREGORIAN;FREQ=WEEKLY;INTERVAL=2;COUNT=4;BYDAY=TU,SU;WKST=SU"
            ),
            9
        ),
        ["19970805", "19970817", "19970819", "19970831"]
    );
    assert_eq!(
        first(
            &series(
                "19970512",
                "RSCALE=GREGORIAN;FREQ=YEARLY;BYWEEKNO=20;BYDAY=MO"
            ),
            3
        ),
        ["19970512", "19980511", "19990517"]
    );
    assert_eq!(
        first(
            &series(
                "19970101",
                "RSCALE=GREGORIAN;FREQ=YEARLY;INTERVAL=3;COUNT=5;BYYEARDAY=1,100,200"
            ),
            9
        ),
        ["19970101", "19970410", "19970719", "20000101", "20000409"]
    );
    assert_eq!(
        first(
            &series("19970519", "RSCALE=GREGORIAN;FREQ=YEARLY;BYDAY=20MO"),
            3
        ),
        ["19970519", "19980518", "19990517"]
    );
    assert_eq!(
        first(
            &series(
                "19970904",
                "RSCALE=GREGORIAN;FREQ=MONTHLY;COUNT=3;BYDAY=TU,WE,TH;BYSETPOS=3"
            ),
            9
        ),
        ["19970904", "19971007", "19971106"]
    );
    // Friday the 13th, in every month of the year.
    assert_eq!(
        first(
            &series(
                "19980213",
                "RSCALE=GREGORIAN;FREQ=YEARLY;BYDAY=FR;BYMONTHDAY=13"
            ),
            4
        ),
        ["19980213", "19980313", "19981113", "19990813"]
    );
}

/// Week 1 of a Hebrew year is the week with four of its first days.
#[test]
fn week_numbers_count_the_rule_calendars_year() {
    let scale = Scale::of(AnyCalendarKind::Hebrew);
    let starts = rscale_starts(
        &series("20250922", "RSCALE=HEBREW;FREQ=YEARLY;BYWEEKNO=1;BYDAY=MO"),
        at("20250922"),
        at("20300101"),
    )
    .unwrap();
    assert!(starts.len() >= 4, "{starts:?}");
    for t in starts {
        let rd = rd_of_naive(chrono::DateTime::from_timestamp(t, 0).unwrap().date_naive());
        assert_eq!(weekday_of(rd), Weekday::Mon);
        // Rosh Hashanah of the year that week is in.
        let year = scale.at(rd + 3).year().extended_year();
        let new_year = scale.first_of(year, Month::new(1)).unwrap();
        assert!((new_year - 3..=new_year + 3).contains(&rd), "{}", day(t));
    }
}

/// The Gregorian scale gives what RFC 5545's own expander gives.
#[test]
fn gregorian_scale_agrees_with_rfc_5545() {
    let rules = [
        "FREQ=DAILY;INTERVAL=3",
        "FREQ=WEEKLY;BYDAY=MO,FR;WKST=SU;INTERVAL=2",
        "FREQ=WEEKLY;BYDAY=TU,SU;WKST=SU;INTERVAL=2",
        "FREQ=MONTHLY;BYDAY=-1FR",
        "FREQ=MONTHLY;BYMONTHDAY=-2,15",
        "FREQ=YEARLY;BYWEEKNO=1,-1;BYDAY=TH",
        "FREQ=YEARLY;BYWEEKNO=53",
        "FREQ=YEARLY;BYYEARDAY=-1,60",
        "FREQ=YEARLY;BYMONTH=3,11;BYDAY=2SU",
        "FREQ=HOURLY;INTERVAL=7;BYDAY=SA,SU",
        "FREQ=MINUTELY;INTERVAL=45;BYHOUR=8,9,10",
        "FREQ=DAILY;BYHOUR=8,20;BYMINUTE=15,45",
        "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
        "FREQ=DAILY;BYHOUR=9,10,11;BYSETPOS=2",
    ];
    for rule in rules {
        let ours = timed("20260105T081500", &format!("RSCALE=GREGORIAN;{rule}"));
        let theirs = timed("20260105T081500", rule);
        let to = ours.start + 3 * 366 * 86_400;
        assert_eq!(
            rscale_starts(&ours, ours.start, to).unwrap(),
            super::super::full_starts(&theirs, theirs.start, to, true).unwrap(),
            "{rule}"
        );
    }
    // From far after the start, periods before it are stepped over.
    let rule = "FREQ=HOURLY;INTERVAL=5;BYDAY=WE";
    let ours = timed("20000105T081500", &format!("RSCALE=GREGORIAN;{rule}"));
    let theirs = timed("20000105T081500", rule);
    let from = ours.start + 20 * 365 * 86_400;
    assert_eq!(
        rscale_starts(&ours, from, from + 30 * 86_400).unwrap(),
        super::super::full_starts(&theirs, from, from + 30 * 86_400, true).unwrap(),
    );
}

/// An interval of billions isn't stepped through a month at a time:
/// refused, and the longest taken ends at once.
#[test]
fn huge_intervals_cost_nothing() {
    let started = std::time::Instant::now();
    let huge = series("20130210", "RSCALE=HEBREW;FREQ=MONTHLY;INTERVAL=4294967295");
    assert!(rscale_starts(&huge, huge.start, huge.start + 400 * 86_400).is_none());
    let long = series("20130210", "RSCALE=HEBREW;FREQ=MONTHLY;INTERVAL=12000");
    assert_eq!(first(&long, 3), ["20130210"]);
    let yearly = series("20130210", "RSCALE=CHINESE;FREQ=YEARLY;INTERVAL=12000");
    assert_eq!(first(&yearly, 3), ["20130210"]);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

/// Every second for a century, or every second of every day by BYHOUR,
/// BYMINUTE and BYSECOND: bounded in time and in what's returned.
#[test]
fn rapid_rules_are_bounded() {
    let started = std::time::Instant::now();
    let every = timed("19700101T000000", "RSCALE=GREGORIAN;FREQ=SECONDLY");
    let now = at("20261215");
    let starts = rscale_starts(&every, now, now + 366 * 86_400).unwrap();
    assert_eq!(starts.len(), MAX_STARTS);
    assert!((now - 1..now + 1).contains(&starts[0]));
    let all_day_long = timed(
        "19700101T000000",
        &format!(
            "RSCALE=HEBREW;FREQ=YEARLY;BYHOUR={};BYMINUTE={};BYSECOND={};COUNT=4000000000",
            (0..24).map(|n| n.to_string()).collect::<Vec<_>>().join(","),
            (0..60).map(|n| n.to_string()).collect::<Vec<_>>().join(","),
            (0..60).map(|n| n.to_string()).collect::<Vec<_>>().join(","),
        ),
    );
    let starts = rscale_starts(&all_day_long, now, now + 366 * 86_400).unwrap();
    assert!(starts.len() <= MAX_STARTS);
    let positions = timed(
        "19700101T000000",
        "RSCALE=GREGORIAN;FREQ=YEARLY;BYHOUR=1,2;BYSETPOS=-1,1,31622400,-31622400",
    );
    assert!(rscale_starts(&positions, now, now + 366 * 86_400).is_some());
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
}

#[test]
fn unknown_calendars_are_left_to_others() {
    assert!(
        rscale_starts(
            &series("20130210", "RSCALE=MARTIAN;FREQ=YEARLY"),
            0,
            i64::MAX / 4
        )
        .is_none()
    );
    assert!(kind_of("islamic-umalqura").is_some() && kind_of("martian").is_none());
    assert!(!readable("RSCALE=HEBREW;FREQ=FORTNIGHTLY"));
    assert!(!readable("RSCALE=HEBREW;FREQ=WEEKLY;WKST=XX"));
    assert!(readable("RSCALE=HEBREW;FREQ=SECONDLY"));
}

/// A leap second (BYSECOND=60) isn't a Unix time: a rule of it alone
/// repeats never, and beside others it's left out.
#[test]
fn leap_seconds_never_happen() {
    assert_eq!(
        first_times(
            &timed(
                "20260101T000000",
                "RSCALE=GREGORIAN;FREQ=DAILY;BYHOUR=23;BYMINUTE=59;BYSECOND=60;COUNT=3"
            ),
            9
        ),
        ["20260101T000000"]
    );
    assert_eq!(
        first_times(
            &timed(
                "20260101T000000",
                "RSCALE=GREGORIAN;FREQ=MINUTELY;BYSECOND=60;COUNT=3"
            ),
            9
        ),
        ["20260101T000000"]
    );
    assert_eq!(
        first_times(
            &timed(
                "20260101T235959",
                "RSCALE=GREGORIAN;FREQ=DAILY;BYHOUR=23;BYMINUTE=59;BYSECOND=59,60;COUNT=2"
            ),
            9
        ),
        ["20260101T235959", "20260102T235959"]
    );
}

/// RFC 7529 §4.1: a day counted from the end that falls before the 1st
/// moves to the day before it (the last of the month before), or after
/// it (the 1st).
#[test]
fn days_before_the_first_skip_both_ways() {
    assert_eq!(
        first(
            &series(
                "20260131",
                "RSCALE=GREGORIAN;FREQ=MONTHLY;BYMONTHDAY=-31;SKIP=BACKWARD"
            ),
            5
        ),
        ["20260131", "20260301", "20260331", "20260501", "20260531"]
    );
    assert_eq!(
        first(
            &series(
                "20260131",
                "RSCALE=GREGORIAN;FREQ=MONTHLY;BYMONTHDAY=-31;SKIP=FORWARD"
            ),
            5
        ),
        ["20260131", "20260201", "20260301", "20260401", "20260501"]
    );
}
