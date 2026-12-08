//! Repeats in other calendar systems (RFC 7529): an RRULE with RSCALE
//! repeats by the Hebrew, Chinese, Islamic, Ethiopic… calendar's years,
//! months and days (a birthday on 8 Adar I, Chinese New Year), with leap
//! months as `5L`, and SKIP saying what a date the calendar lacks in some
//! year becomes: left out (OMIT, as RFC 5545 has it), the day or month
//! before (BACKWARD), or after (FORWARD). `RSCALE=GREGORIAN` gives the
//! Gregorian calendar SKIP (29 February's anniversary on 1 March).
//!
//! The dates are worked out with ICU4X's calendars (`icu_calendar`).
use super::{Event, parse_time, weekday};
use chrono::{Datelike, NaiveDate, NaiveDateTime, TimeZone};
use icu_calendar::types::{Month, RataDie, YearInput};
use icu_calendar::{AnyCalendar, AnyCalendarKind, Date, Ref};

/// The ICU calendar for an RSCALE name (RFC 7529 §4: CLDR's calendar
/// names, any case).
fn kind_of(name: &str) -> Option<AnyCalendarKind> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "gregorian" | "gregory" => AnyCalendarKind::Gregorian,
        "iso8601" => AnyCalendarKind::Iso,
        "buddhist" => AnyCalendarKind::Buddhist,
        "chinese" => AnyCalendarKind::Chinese,
        "coptic" => AnyCalendarKind::Coptic,
        "dangi" => AnyCalendarKind::Dangi,
        "ethiopic" => AnyCalendarKind::Ethiopian,
        "ethioaa" | "ethiopic-amete-alem" => AnyCalendarKind::EthiopianAmeteAlem,
        "hebrew" => AnyCalendarKind::Hebrew,
        "indian" => AnyCalendarKind::Indian,
        "islamic" | "islamic-civil" | "islamic-rgsa" => AnyCalendarKind::HijriTabularTypeIIFriday,
        "islamic-tbla" => AnyCalendarKind::HijriTabularTypeIIThursday,
        "islamic-umalqura" => AnyCalendarKind::HijriUmmAlQura,
        "japanese" => AnyCalendarKind::Japanese,
        "persian" => AnyCalendarKind::Persian,
        "roc" => AnyCalendarKind::Roc,
        "julian" => AnyCalendarKind::Julian,
        _ => return None,
    })
}

/// Whether Picacho repeats by this calendar system.
pub fn known_scale(name: &str) -> bool {
    kind_of(name).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Skip {
    Omit,
    Backward,
    Forward,
}

/// The parts of an RSCALE rule this expands.
#[derive(Debug)]
struct ScaleRule {
    scale: AnyCalendarKind,
    freq: String,
    interval: u32,
    count: Option<u32>,
    until: Option<i64>,
    /// (number, leap): `5L` is (5, true).
    by_month: Vec<(u8, bool)>,
    by_month_day: Vec<i32>,
    by_day: Vec<(i32, chrono::Weekday)>,
    by_year_day: Vec<i32>,
    by_set_pos: Vec<i32>,
    skip: Skip,
}

fn parse_rule(text: &str) -> Option<ScaleRule> {
    let mut rule = ScaleRule {
        scale: AnyCalendarKind::Gregorian,
        freq: String::new(),
        interval: 1,
        count: None,
        until: None,
        by_month: Vec::new(),
        by_month_day: Vec::new(),
        by_day: Vec::new(),
        by_year_day: Vec::new(),
        by_set_pos: Vec::new(),
        skip: Skip::Omit,
    };
    let mut scale = None;
    for part in text.trim().split(';') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        let list = || v.split(',').map(str::trim).filter(|x| !x.is_empty());
        match k.trim().to_ascii_uppercase().as_str() {
            "RSCALE" => scale = Some(kind_of(v)?),
            "FREQ" => rule.freq = v.trim().to_ascii_uppercase(),
            // A step each period may take, one month or day at a time:
            // bounded, so a rule can't ask billions of them.
            "INTERVAL" => {
                rule.interval = v
                    .trim()
                    .parse()
                    .ok()
                    .filter(|n| (1..=MAX_INTERVAL).contains(n))?
            }
            "COUNT" => rule.count = v.trim().parse().ok(),
            "UNTIL" => rule.until = parse_time(v, &[]).map(|(t, _)| t),
            "BYMONTH" => {
                for m in list() {
                    let upper = m.to_ascii_uppercase();
                    let (n, leap) = match upper.strip_suffix('L') {
                        Some(n) => (n, true),
                        None => (upper.as_str(), false),
                    };
                    rule.by_month.push((n.parse().ok()?, leap));
                }
            }
            "BYMONTHDAY" => rule.by_month_day = list().filter_map(|d| d.parse().ok()).collect(),
            "BYYEARDAY" => rule.by_year_day = list().filter_map(|d| d.parse().ok()).collect(),
            "BYSETPOS" => rule.by_set_pos = list().filter_map(|d| d.parse().ok()).collect(),
            "BYDAY" => {
                for d in list() {
                    let d = d.to_ascii_uppercase();
                    if !d.is_ascii() || d.len() < 2 {
                        return None;
                    }
                    let (n, code) = d.split_at(d.len() - 2);
                    rule.by_day.push((
                        if n.is_empty() { 0 } else { n.parse().ok()? },
                        weekday(code)?,
                    ));
                }
            }
            "SKIP" => {
                rule.skip = match v.trim().to_ascii_uppercase().as_str() {
                    "BACKWARD" => Skip::Backward,
                    "FORWARD" => Skip::Forward,
                    _ => Skip::Omit,
                }
            }
            _ => {}
        }
    }
    // Each list once per value, within what the calendar has: each is
    // gone through for every period.
    fn tidy<T: Ord>(list: &mut Vec<T>, keep: impl Fn(&T) -> bool, most: usize) {
        list.retain(|v| keep(v));
        list.sort();
        list.dedup();
        list.truncate(most);
    }
    tidy(&mut rule.by_month, |(m, _)| (1..=14).contains(m), 28);
    tidy(
        &mut rule.by_month_day,
        |d| *d != 0 && (-31..=31).contains(d),
        62,
    );
    tidy(
        &mut rule.by_year_day,
        |d| *d != 0 && (-390..=390).contains(d),
        780,
    );
    tidy(
        &mut rule.by_set_pos,
        |d| *d != 0 && (-390..=390).contains(d),
        780,
    );
    rule.by_day.retain(|(n, _)| (-53..=53).contains(n));
    rule.by_day
        .sort_by_key(|(n, w)| (*n, w.num_days_from_monday()));
    rule.by_day.dedup();
    rule.by_day.truncate(7 * 107);
    rule.scale = scale?;
    matches!(
        rule.freq.as_str(),
        "DAILY" | "WEEKLY" | "MONTHLY" | "YEARLY"
    )
    .then_some(rule)
}

/// The longest INTERVAL taken: a thousand years of months, weeks or
/// days, or ten thousand years.
const MAX_INTERVAL: u32 = 12_000;

type CalDate<'a> = Date<Ref<'a, AnyCalendar>>;

/// Converts between Gregorian dates and the rule's calendar.
struct Scale {
    cal: AnyCalendar,
}
impl Scale {
    fn of(kind: AnyCalendarKind) -> Self {
        Self {
            cal: AnyCalendar::new(kind),
        }
    }
    fn date(&self, d: NaiveDate) -> Option<CalDate<'_>> {
        let iso = Date::try_new_iso(d.year(), d.month() as u8, d.day() as u8).ok()?;
        Some(iso.to_calendar(Ref(&self.cal)))
    }
    fn naive(&self, d: &CalDate) -> Option<NaiveDate> {
        let iso = d.to_calendar(icu_calendar::Iso);
        NaiveDate::from_ymd_opt(
            iso.year().extended_year(),
            u32::from(iso.month().ordinal),
            u32::from(iso.day_of_month().0),
        )
    }
    fn plus(&self, d: &CalDate, days: i64) -> CalDate<'_> {
        Date::from_rata_die(
            RataDie::new(d.to_rata_die().to_i64_date() + days),
            Ref(&self.cal),
        )
    }
    fn first_of(&self, year: i32, month: Month) -> Option<CalDate<'_>> {
        Date::try_new(YearInput::from(year), month, 1, Ref(&self.cal)).ok()
    }
    /// The first day of `month` in `year`, or where it doesn't exist that
    /// year (a leap month), the month SKIP moves it to.
    fn month_start(&self, year: i32, (n, leap): (u8, bool), skip: Skip) -> Option<CalDate<'_>> {
        let month = if leap { Month::leap(n) } else { Month::new(n) };
        if let Some(d) = self.first_of(year, month) {
            return Some(d);
        }
        match (skip, leap) {
            (Skip::Omit, _) => None,
            // RFC 7529 §4.1: an invalid month becomes the one before or
            // after it (5L, Adar I: Shevat 5 or Adar 6 in a common year).
            (Skip::Backward, true) => self.first_of(year, Month::new(n)),
            (Skip::Forward, true) => self.first_of(year, Month::new(n + 1)),
            (Skip::Backward, false) => self.first_of(year, Month::new(n.checked_sub(1)?)),
            (Skip::Forward, false) => self.first_of(year, Month::new(n + 1)),
        }
    }
    /// Day `day` (negative: from the end) of the month starting at
    /// `first`, or where it has no such day, as SKIP says.
    fn day_in<'a>(&'a self, first: &CalDate<'a>, day: i32, skip: Skip) -> Option<CalDate<'a>> {
        let length = i32::from(first.days_in_month());
        let n = if day < 0 { length + 1 + day } else { day };
        if (1..=length).contains(&n) {
            return Some(self.plus(first, i64::from(n - 1)));
        }
        match skip {
            Skip::Omit => None,
            Skip::Backward => Some(self.plus(first, i64::from(if n < 1 { 0 } else { length - 1 }))),
            // The first day of the next month.
            Skip::Forward => Some(self.plus(first, i64::from(if n < 1 { 0 } else { length }))),
        }
    }
    /// Every day of the month starting at `first`.
    fn month_days<'a>(&'a self, first: &CalDate<'a>) -> Vec<CalDate<'a>> {
        (0..i64::from(first.days_in_month()))
            .map(|i| self.plus(first, i))
            .collect()
    }
}

fn weekday_of(scale: &Scale, d: &CalDate) -> Option<chrono::Weekday> {
    scale.naive(d).map(|n| n.weekday())
}

/// The days of one month the rule picks (BYMONTHDAY, BYDAY with or
/// without ordinals, else the start's day).
fn days_of_month<'a>(
    scale: &'a Scale,
    rule: &ScaleRule,
    first: &CalDate<'a>,
    start_day: u8,
) -> Vec<CalDate<'a>> {
    let mut out: Vec<CalDate<'a>> = if !rule.by_month_day.is_empty() {
        rule.by_month_day
            .iter()
            .filter_map(|d| scale.day_in(first, *d, rule.skip))
            .collect()
    } else if !rule.by_day.is_empty() {
        let all = scale.month_days(first);
        let mut picked = Vec::new();
        for (nth, wd) in &rule.by_day {
            let matching: Vec<&CalDate> = all
                .iter()
                .filter(|d| weekday_of(scale, d) == Some(*wd))
                .collect();
            match *nth {
                0 => picked.extend(matching.into_iter().copied()),
                n if n > 0 => picked.extend(matching.get(n as usize - 1).map(|d| **d)),
                n => picked.extend(
                    matching
                        .len()
                        .checked_sub(n.unsigned_abs() as usize)
                        .and_then(|i| matching.get(i))
                        .map(|d| **d),
                ),
            }
        }
        picked
    } else {
        scale
            .day_in(first, i32::from(start_day), rule.skip)
            .into_iter()
            .collect()
    };
    // BYDAY with BYMONTHDAY narrows the days (RFC 5545 §3.3.10).
    if !rule.by_month_day.is_empty() && !rule.by_day.is_empty() {
        out.retain(|d| {
            weekday_of(scale, d).is_some_and(|w| rule.by_day.iter().any(|(_, x)| *x == w))
        });
    }
    out
}

fn set_pos<T: Clone>(list: Vec<T>, positions: &[i32]) -> Vec<T> {
    if positions.is_empty() {
        return list;
    }
    let n = list.len() as i32;
    let mut out = Vec::new();
    for p in positions {
        let i = if *p > 0 { p - 1 } else { n + p };
        if (0..n).contains(&i) {
            out.push(list[i as usize].clone());
        }
    }
    out
}

/// The start times of a series whose RRULE has RSCALE (RFC 7529), from
/// `from` to `to` (as `full_starts` gives them), its RDATEs among them.
/// `None` for a calendar Picacho doesn't know or a rule it can't read.
pub(super) fn rscale_starts(series: &Event, from: i64, to: i64) -> Option<Vec<i64>> {
    let rule = parse_rule(&series.recurrence)?;
    let scale = Scale::of(rule.scale);
    // The start's wall clock, in its zone (all-day and UTC: as UTC).
    let zone: Option<chrono_tz::Tz> = if series.all_day || series.utc {
        None
    } else {
        series.tzid.parse().ok()
    };
    let local = |t: i64| -> Option<NaiveDateTime> {
        let utc = chrono::DateTime::from_timestamp(t, 0)?;
        Some(match zone {
            Some(z) => utc.with_timezone(&z).naive_local(),
            None if series.all_day || series.utc => utc.naive_utc(),
            None => utc.with_timezone(&chrono::Local).naive_local(),
        })
    };
    let instant = |d: NaiveDate| -> Option<i64> {
        let at = d.and_time(local(series.start)?.time());
        match zone {
            Some(z) => z.from_local_datetime(&at).earliest().map(|t| t.timestamp()),
            None if series.all_day || series.utc => Some(at.and_utc().timestamp()),
            None => chrono::Local
                .from_local_datetime(&at)
                .earliest()
                .map(|t| t.timestamp()),
        }
    };
    let start_local = local(series.start)?;
    let start = scale.date(start_local.date())?;
    let start_month = start.month().to_input();
    let start_key = (start_month.number(), start_month.is_leap());
    let start_day = start.day_of_month().0;
    let to = to.min(series.start + 100 * 366 * 86_400);
    let last_day = local(to)?.date() + chrono::Days::new(1);
    let mut dates: Vec<NaiveDate> = Vec::new();
    let push = |d: &CalDate, dates: &mut Vec<NaiveDate>| -> bool {
        match scale.naive(d) {
            Some(n) if n > last_day => false,
            Some(n) => {
                if n >= start_local.date() {
                    dates.push(n);
                }
                true
            }
            None => true,
        }
    };
    // Bounded: each period yields its days in order, and periods go on
    // until past `to` or the count is reached, at most this many.
    const PERIODS: usize = 20_000;
    let enough = |dates: &Vec<NaiveDate>| rule.count.is_some_and(|c| dates.len() > c as usize);
    let year0 = start.year().extended_year();
    match rule.freq.as_str() {
        "YEARLY" => {
            for i in 0..PERIODS {
                let Some(year) = (i as i32)
                    .checked_mul(rule.interval as i32)
                    .and_then(|n| n.checked_add(year0))
                else {
                    break;
                };
                let mut period: Vec<CalDate> = Vec::new();
                if !rule.by_year_day.is_empty() {
                    let Some(first) = scale.first_of(year, Month::new(1)) else {
                        continue;
                    };
                    let length = i32::from(first.days_in_year());
                    for d in &rule.by_year_day {
                        let n = if *d < 0 { length + 1 + d } else { *d };
                        if (1..=length).contains(&n) {
                            period.push(scale.plus(&first, i64::from(n - 1)));
                        }
                    }
                } else {
                    let months = if rule.by_month.is_empty() {
                        vec![start_key]
                    } else {
                        rule.by_month.clone()
                    };
                    for m in months {
                        if let Some(first) = scale.month_start(year, m, rule.skip) {
                            period.extend(days_of_month(&scale, &rule, &first, start_day));
                        }
                    }
                }
                period.sort_by_key(|d| d.to_rata_die().to_i64_date());
                let mut past = false;
                for d in set_pos(period, &rule.by_set_pos) {
                    past |= !push(&d, &mut dates);
                }
                if past || enough(&dates) {
                    break;
                }
            }
        }
        "MONTHLY" => {
            let mut first = scale.plus(&start, -i64::from(start_day - 1));
            for i in 0..PERIODS {
                if i > 0 {
                    for _ in 0..rule.interval {
                        first = scale.plus(&first, i64::from(first.days_in_month()));
                        // Past the end already: no need to step further.
                        if scale.naive(&first).is_some_and(|n| n > last_day) {
                            break;
                        }
                    }
                }
                let m = first.month().to_input();
                if !rule.by_month.is_empty() && !rule.by_month.contains(&(m.number(), m.is_leap()))
                {
                    if scale.naive(&first).is_some_and(|n| n > last_day) {
                        break;
                    }
                    continue;
                }
                let mut past = false;
                for d in set_pos(
                    days_of_month(&scale, &rule, &first, start_day),
                    &rule.by_set_pos,
                ) {
                    past |= !push(&d, &mut dates);
                }
                if past || enough(&dates) {
                    break;
                }
            }
        }
        "WEEKLY" | "DAILY" => {
            let step = if rule.freq == "WEEKLY" { 7 } else { 1 };
            let week_start = if step == 7 {
                scale.plus(
                    &start,
                    -i64::from(start_local.weekday().num_days_from_monday()),
                )
            } else {
                start
            };
            for i in 0..PERIODS * 5 {
                let base = scale.plus(&week_start, i as i64 * step * i64::from(rule.interval));
                let days: Vec<CalDate> = if step == 7 {
                    let wanted: Vec<chrono::Weekday> = if rule.by_day.is_empty() {
                        vec![start_local.weekday()]
                    } else {
                        rule.by_day.iter().map(|(_, w)| *w).collect()
                    };
                    (0..7)
                        .map(|k| scale.plus(&base, k))
                        .filter(|d| weekday_of(&scale, d).is_some_and(|w| wanted.contains(&w)))
                        .collect()
                } else {
                    vec![base]
                };
                let mut past = false;
                for d in days {
                    let m = d.month().to_input();
                    let day = i32::from(d.day_of_month().0);
                    let length = i32::from(d.days_in_month());
                    let month_ok = rule.by_month.is_empty()
                        || rule.by_month.contains(&(m.number(), m.is_leap()));
                    let day_ok = rule.by_month_day.is_empty()
                        || rule
                            .by_month_day
                            .iter()
                            .any(|x| *x == day || *x == day - length - 1);
                    let wd_ok = step == 7
                        || rule.by_day.is_empty()
                        || weekday_of(&scale, &d)
                            .is_some_and(|w| rule.by_day.iter().any(|(_, x)| *x == w));
                    if month_ok && day_ok && wd_ok {
                        past |= !push(&d, &mut dates);
                    } else if scale.naive(&d).is_some_and(|n| n > last_day) {
                        past = true;
                    }
                }
                if past || enough(&dates) {
                    break;
                }
            }
        }
        _ => return None,
    }
    dates.dedup();
    let mut starts: Vec<i64> = Vec::new();
    // The first time counts (RFC 5545: DTSTART is an occurrence), and
    // COUNT counts from it.
    let mut all: Vec<i64> = dates.into_iter().filter_map(instant).collect();
    if !all.contains(&series.start) {
        all.insert(0, series.start);
    }
    all.sort_unstable();
    all.dedup();
    if let Some(c) = rule.count {
        all.truncate(c as usize);
    }
    if let Some(u) = rule.until {
        all.retain(|t| *t <= u);
    }
    all.extend(series.rdates.iter().copied());
    all.sort_unstable();
    all.dedup();
    let after = from.max(series.start) - 1;
    for t in all {
        if t > to {
            break;
        }
        if t >= after {
            starts.push(t);
        }
    }
    if series.start >= from && series.start < to && !starts.contains(&series.start) {
        starts.insert(0, series.start);
    }
    Some(starts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(t: i64) -> String {
        chrono::DateTime::from_timestamp(t, 0)
            .unwrap()
            .format("%Y%m%d")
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
    fn first(e: &Event, n: usize) -> Vec<String> {
        rscale_starts(e, e.start, e.start + 20 * 366 * 86_400)
            .unwrap()
            .into_iter()
            .take(n)
            .map(day)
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
        assert!(known_scale("islamic-umalqura") && !known_scale("martian"));
    }
}
