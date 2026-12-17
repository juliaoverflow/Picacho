//! Repeats in other calendar systems (RFC 7529): an RRULE with RSCALE
//! repeats by the Hebrew, Chinese, Islamic, Ethiopic… calendar's years,
//! months and days (a birthday on 8 Adar I, Chinese New Year), with leap
//! months as `5L`, and SKIP saying what a date the calendar lacks in some
//! year becomes: left out (OMIT, as RFC 5545 has it), the day or month
//! before (BACKWARD), or after (FORWARD). `RSCALE=GREGORIAN` gives the
//! Gregorian calendar SKIP (29 February's anniversary on 1 March).
//!
//! Every FREQ is expanded, SECONDLY to YEARLY, with WKST, BYWEEKNO (weeks
//! of the rule's calendar year), BYYEARDAY, BYHOUR, BYMINUTE, BYSECOND
//! and BYSETPOS as RFC 5545 §3.3.10 has them. Days are worked out as rata
//! die (the same day count as chrono's `num_days_from_ce`), with ICU4X's
//! calendars (`icu_calendar`) asked only for where months begin.
use super::{Event, parse_time, weekday};
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Timelike, Weekday};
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

/// Whether `text` is an RSCALE rule this expander reads: a known
/// calendar and a FREQ.
pub(super) fn readable(text: &str) -> bool {
    parse_rule(text).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Skip {
    Omit,
    Backward,
    Forward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Freq {
    Secondly,
    Minutely,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}
impl Freq {
    fn seconds(self) -> i64 {
        match self {
            Self::Secondly => 1,
            Self::Minutely => 60,
            Self::Hourly => 3600,
            _ => 86_400,
        }
    }
}

/// A month of the rule's calendar: its number (and whether it's the
/// leap one, `5L`), its first day as rata die, and how many days it has.
#[derive(Clone, Copy, Debug)]
struct MonthSpan {
    code: (u8, bool),
    first: i64,
    len: i64,
}
impl MonthSpan {
    fn days(&self) -> std::ops::Range<i64> {
        self.first..self.first + self.len
    }
}

/// The parts of an RSCALE rule this expands.
#[derive(Debug)]
struct ScaleRule {
    scale: AnyCalendarKind,
    freq: Freq,
    interval: u32,
    count: Option<u32>,
    until: Option<i64>,
    /// (number, leap): `5L` is (5, true).
    by_month: Vec<(u8, bool)>,
    by_week_no: Vec<i32>,
    by_year_day: Vec<i32>,
    by_month_day: Vec<i32>,
    by_day: Vec<(i32, Weekday)>,
    by_hour: Vec<u32>,
    by_minute: Vec<u32>,
    by_second: Vec<u32>,
    by_set_pos: Vec<i32>,
    wkst: Weekday,
    skip: Skip,
    /// BYHOUR, BYMINUTE or BYSECOND named only times a Unix time can't
    /// be (BYSECOND=60, a leap second): the rule picks none but DTSTART.
    no_times: bool,
}

fn parse_rule(text: &str) -> Option<ScaleRule> {
    let mut rule = ScaleRule {
        scale: AnyCalendarKind::Gregorian,
        freq: Freq::Yearly,
        interval: 1,
        count: None,
        until: None,
        by_month: Vec::new(),
        by_week_no: Vec::new(),
        by_year_day: Vec::new(),
        by_month_day: Vec::new(),
        by_day: Vec::new(),
        by_hour: Vec::new(),
        by_minute: Vec::new(),
        by_second: Vec::new(),
        by_set_pos: Vec::new(),
        wkst: Weekday::Mon,
        skip: Skip::Omit,
        no_times: false,
    };
    if text.len() > MAX_RULE_TEXT {
        return None;
    }
    let mut scale = None;
    let mut freq = None;
    for part in text.trim().split(';') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        let list = || v.split(',').map(str::trim).filter(|x| !x.is_empty());
        let numbers = || list().filter_map(|d| d.parse().ok()).collect::<Vec<i32>>();
        let times = || list().filter_map(|d| d.parse().ok()).collect::<Vec<u32>>();
        match k.trim().to_ascii_uppercase().as_str() {
            "RSCALE" => scale = Some(kind_of(v)?),
            "FREQ" => {
                freq = Some(match v.trim().to_ascii_uppercase().as_str() {
                    "SECONDLY" => Freq::Secondly,
                    "MINUTELY" => Freq::Minutely,
                    "HOURLY" => Freq::Hourly,
                    "DAILY" => Freq::Daily,
                    "WEEKLY" => Freq::Weekly,
                    "MONTHLY" => Freq::Monthly,
                    "YEARLY" => Freq::Yearly,
                    _ => return None,
                })
            }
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
            "BYWEEKNO" => rule.by_week_no = numbers(),
            "BYMONTHDAY" => rule.by_month_day = numbers(),
            "BYYEARDAY" => rule.by_year_day = numbers(),
            "BYHOUR" => rule.by_hour = times(),
            "BYMINUTE" => rule.by_minute = times(),
            "BYSECOND" => rule.by_second = times(),
            "BYSETPOS" => rule.by_set_pos = numbers(),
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
            "WKST" => rule.wkst = weekday(&v.trim().to_ascii_uppercase())?,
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
        &mut rule.by_week_no,
        |w| *w != 0 && (-56..=56).contains(w),
        112,
    );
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
        |d| *d != 0 && (-MAX_SET_POS..=MAX_SET_POS).contains(d),
        780,
    );
    // RFC 5545 allows a leap second (BYSECOND=60), which Unix time skips:
    // it never happens, as a date a month lacks doesn't. A list left
    // empty so mustn't mean "the start's".
    let given = [
        !rule.by_hour.is_empty(),
        !rule.by_minute.is_empty(),
        !rule.by_second.is_empty(),
    ];
    tidy(&mut rule.by_hour, |h| *h < 24, 24);
    tidy(&mut rule.by_minute, |m| *m < 60, 60);
    tidy(&mut rule.by_second, |s| *s < 60, 60);
    rule.no_times = [&rule.by_hour, &rule.by_minute, &rule.by_second]
        .iter()
        .zip(given)
        .any(|(list, given)| given && list.is_empty());
    rule.by_day.retain(|(n, _)| (-53..=53).contains(n));
    rule.by_day
        .sort_by_key(|(n, w)| (*n, w.num_days_from_monday()));
    rule.by_day.dedup();
    rule.by_day.truncate(7 * 107);
    rule.scale = scale?;
    rule.freq = freq?;
    Some(rule)
}

/// The longest INTERVAL taken: a thousand years of months, weeks or
/// days, or ten thousand years.
const MAX_INTERVAL: u32 = 12_000;
/// The longest rule read; RRULEs written by people are far shorter.
const MAX_RULE_TEXT: usize = 4096;
/// The furthest BYSETPOS read: past a year of seconds no set reaches.
const MAX_SET_POS: i32 = 366 * 86_400;
/// The most candidate times gone through for one expansion, those before
/// the range asked for included: a rule repeating every second for a
/// century stops here rather than counting billions.
const MAX_STEPS: usize = 500_000;
/// The most start times returned at once.
const MAX_STARTS: usize = 5000;

type CalDate<'a> = Date<Ref<'a, AnyCalendar>>;

fn rd_of(d: &CalDate) -> i64 {
    d.to_rata_die().to_i64_date()
}
fn naive_of(rd: i64) -> Option<NaiveDate> {
    NaiveDate::from_num_days_from_ce_opt(i32::try_from(rd).ok()?)
}
fn rd_of_naive(d: NaiveDate) -> i64 {
    i64::from(d.num_days_from_ce())
}
/// Day 1 (1 January of year 1) was a Monday.
fn weekday_of(rd: i64) -> Weekday {
    Weekday::try_from((rd - 1).rem_euclid(7) as u8).unwrap_or(Weekday::Mon)
}
/// Days from `wkst` back to the start of `rd`'s week.
fn into_week(rd: i64, wkst: Weekday) -> i64 {
    i64::from((7 + weekday_of(rd).num_days_from_monday() - wkst.num_days_from_monday()) % 7)
}

/// Converts between rata die and the rule's calendar.
struct Scale {
    cal: AnyCalendar,
}
impl Scale {
    fn of(kind: AnyCalendarKind) -> Self {
        Self {
            cal: AnyCalendar::new(kind),
        }
    }
    fn at(&self, rd: i64) -> CalDate<'_> {
        Date::from_rata_die(RataDie::new(rd), Ref(&self.cal))
    }
    fn first_of(&self, year: i32, month: Month) -> Option<i64> {
        Date::try_new(YearInput::from(year), month, 1, Ref(&self.cal))
            .ok()
            .map(|d| rd_of(&d))
    }
    /// The month starting on day `first`.
    fn span(&self, first: i64) -> MonthSpan {
        let d = self.at(first);
        let m = d.month().to_input();
        MonthSpan {
            code: (m.number(), m.is_leap()),
            first,
            len: i64::from(d.days_in_month()),
        }
    }
    /// The month `rd` is in.
    fn span_of(&self, rd: i64) -> MonthSpan {
        let d = self.at(rd);
        self.span(rd - i64::from(d.day_of_month().0) + 1)
    }
    /// The months of `year`, in order.
    fn months(&self, year: i32) -> Option<Vec<MonthSpan>> {
        let first = self.first_of(year, Month::new(1))?;
        let count = self.at(first).months_in_year();
        let mut out = Vec::with_capacity(usize::from(count));
        let mut at = first;
        for _ in 0..count {
            let span = self.span(at);
            at += span.len;
            out.push(span);
        }
        Some(out)
    }
    /// Where week 1 of `year` begins: the week (from `wkst`) with at least
    /// four of the year's days (RFC 5545 §3.3.10, BYWEEKNO).
    fn week_one(&self, year: i32, wkst: Weekday) -> Option<i64> {
        let first = self.first_of(year, Month::new(1))?;
        let back = into_week(first, wkst);
        Some(if back > 3 {
            first - back + 7
        } else {
            first - back
        })
    }
}

/// The month of `code` among `months`, or where the year lacks it (a leap
/// month), the one SKIP moves it to (RFC 7529 §4.1: 5L, Adar I, is
/// Shevat 5 or Adar 6 in a common year).
fn month_in(months: &[MonthSpan], (n, leap): (u8, bool), skip: Skip) -> Option<MonthSpan> {
    let find = |code: (u8, bool)| months.iter().find(|m| m.code == code).copied();
    if let Some(m) = find((n, leap)) {
        return Some(m);
    }
    match (skip, leap) {
        (Skip::Omit, _) => None,
        (Skip::Backward, true) => find((n, false)),
        (Skip::Forward, true) => find((n + 1, false)),
        (Skip::Backward, false) => find((n.checked_sub(1)?, false)),
        (Skip::Forward, false) => find((n + 1, false)),
    }
}

/// Day `day` (negative: from the end) of `month`, or where it has no such
/// day, as SKIP says.
fn day_in(month: &MonthSpan, day: i32, skip: Skip) -> Option<i64> {
    let len = month.len;
    let n = if day < 0 {
        len + 1 + i64::from(day)
    } else {
        i64::from(day)
    };
    if (1..=len).contains(&n) {
        return Some(month.first + n - 1);
    }
    // RFC 7529 §4.1: the valid day before or after. Before the 1st (a
    // negative day past the month's start) that's the last day of the
    // month before, or the 1st; past the end, the last day, or the first
    // of the next month.
    match skip {
        Skip::Omit => None,
        Skip::Backward => Some(if n < 1 {
            month.first - 1
        } else {
            month.first + len - 1
        }),
        Skip::Forward => Some(month.first + if n < 1 { 0 } else { len }),
    }
}

/// Whether `rd` is the `nth` of its weekday from `first` to `last`
/// (negative: from the end).
fn nth_in(rd: i64, nth: i32, first: i64, last: i64) -> bool {
    match nth {
        0 => true,
        n if n > 0 => (rd - first) / 7 + 1 == i64::from(n),
        n => (last - rd) / 7 + 1 == i64::from(n.unsigned_abs()),
    }
}

/// Whether day `n` of `len` is in a BYMONTHDAY or BYYEARDAY list.
fn numbered(list: &[i32], n: i64, len: i64) -> bool {
    list.is_empty()
        || list
            .iter()
            .any(|x| i64::from(*x) == n || i64::from(*x) == n - len - 1)
}

/// The days of one month the rule picks (BYMONTHDAY, BYDAY with or
/// without ordinals, else the start's day), with SKIP.
fn days_of_month(rule: &ScaleRule, month: &MonthSpan, start_day: i32) -> Vec<i64> {
    let mut out: Vec<i64> = if !rule.by_month_day.is_empty() {
        rule.by_month_day
            .iter()
            .filter_map(|d| day_in(month, *d, rule.skip))
            .collect()
    } else if !rule.by_day.is_empty() {
        let last = month.first + month.len - 1;
        month
            .days()
            .filter(|d| {
                rule.by_day
                    .iter()
                    .any(|(n, w)| weekday_of(*d) == *w && nth_in(*d, *n, month.first, last))
            })
            .collect()
    } else {
        day_in(month, start_day, rule.skip).into_iter().collect()
    };
    // BYDAY with BYMONTHDAY narrows the days (RFC 5545 §3.3.10).
    if !rule.by_month_day.is_empty() && !rule.by_day.is_empty() {
        out.retain(|d| rule.by_day.iter().any(|(_, w)| weekday_of(*d) == *w));
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The days of one year of the rule's calendar it picks.
fn days_of_year(
    scale: &Scale,
    rule: &ScaleRule,
    year: i32,
    start_month: (u8, bool),
    start_day: i32,
) -> Vec<i64> {
    let Some(months) = scale.months(year) else {
        return Vec::new();
    };
    let (Some(first), Some(last_month)) = (months.first(), months.last()) else {
        return Vec::new();
    };
    let year_first = first.first;
    let year_last = last_month.first + last_month.len - 1;
    let year_len = year_last - year_first + 1;
    // Weeks, days of the year, or weekdays counted through the year: each
    // day is tried against every part. Otherwise month by month, where
    // SKIP moves the dates a month lacks.
    let whole_year = !rule.by_week_no.is_empty()
        || !rule.by_year_day.is_empty()
        || (!rule.by_day.is_empty() && rule.by_month.is_empty() && rule.by_month_day.is_empty());
    if !whole_year {
        let chosen: Vec<MonthSpan> = if !rule.by_month.is_empty() {
            rule.by_month
                .iter()
                .filter_map(|m| month_in(&months, *m, rule.skip))
                .collect()
        } else if !rule.by_month_day.is_empty() || !rule.by_day.is_empty() {
            months.clone()
        } else {
            month_in(&months, start_month, rule.skip)
                .into_iter()
                .collect()
        };
        let mut out: Vec<i64> = chosen
            .iter()
            .flat_map(|m| days_of_month(rule, m, start_day))
            .collect();
        out.sort_unstable();
        out.dedup();
        return out;
    }
    // Week numbers: a day may be in the last week of the year before or
    // the first of the next.
    let weeks = if rule.by_week_no.is_empty() {
        None
    } else {
        let one = |y: i32| scale.week_one(y, rule.wkst);
        match (one(year - 1), one(year), one(year + 1), one(year + 2)) {
            (Some(a), Some(b), Some(c), Some(d)) => Some([a, b, c, d]),
            _ => return Vec::new(),
        }
    };
    let week_ok = |rd: i64| -> bool {
        let Some(w) = weeks else { return true };
        let (from, next) = if rd < w[1] {
            (w[0], w[1])
        } else if rd < w[2] {
            (w[1], w[2])
        } else {
            (w[2], w[3])
        };
        let n = (rd - from) / 7 + 1;
        let count = (next - from) / 7;
        rule.by_week_no
            .iter()
            .any(|x| i64::from(*x) == n || i64::from(*x) == n - count - 1)
    };
    let mut out = Vec::new();
    for m in &months {
        if !rule.by_month.is_empty() && !rule.by_month.contains(&m.code) {
            continue;
        }
        let last = m.first + m.len - 1;
        for rd in m.days() {
            let day_ok = rule.by_day.is_empty()
                || rule.by_day.iter().any(|(n, w)| {
                    weekday_of(rd) == *w
                        && (!rule.by_week_no.is_empty()
                            || if rule.by_month.is_empty() {
                                nth_in(rd, *n, year_first, year_last)
                            } else {
                                nth_in(rd, *n, m.first, last)
                            })
                });
            if day_ok
                && numbered(&rule.by_year_day, rd - year_first + 1, year_len)
                && numbered(&rule.by_month_day, rd - m.first + 1, m.len)
                && week_ok(rd)
            {
                out.push(rd);
            }
        }
    }
    out
}

/// Whether day `rd` passes the rule's day parts as limits (DAILY and
/// shorter: RFC 5545 §3.3.10's table).
fn day_allowed(scale: &Scale, rule: &ScaleRule, rd: i64) -> bool {
    if rule.by_month.is_empty()
        && rule.by_month_day.is_empty()
        && rule.by_year_day.is_empty()
        && rule.by_day.is_empty()
    {
        return true;
    }
    let d = scale.at(rd);
    let m = d.month().to_input();
    (rule.by_month.is_empty() || rule.by_month.contains(&(m.number(), m.is_leap())))
        && numbered(
            &rule.by_month_day,
            i64::from(d.day_of_month().0),
            i64::from(d.days_in_month()),
        )
        && numbered(
            &rule.by_year_day,
            i64::from(d.day_of_year().0),
            i64::from(d.days_in_year()),
        )
        && (rule.by_day.is_empty() || rule.by_day.iter().any(|(_, w)| weekday_of(rd) == *w))
}

/// Every pairing of hours, minutes and seconds, in order.
fn times(hours: &[u32], minutes: &[u32], seconds: &[u32]) -> Vec<NaiveTime> {
    let mut out = Vec::with_capacity(hours.len() * minutes.len() * seconds.len());
    for h in hours {
        for m in minutes {
            for s in seconds {
                out.extend(NaiveTime::from_hms_opt(*h, *m, *s));
            }
        }
    }
    out
}

/// Takes the occurrences in order, keeping those in the range asked for,
/// until the rule ends (COUNT, UNTIL), the range does, or a bound is met.
struct Sink<'a> {
    start: NaiveDateTime,
    instant: &'a dyn Fn(NaiveDateTime) -> Option<i64>,
    count: Option<u64>,
    until: Option<i64>,
    to: i64,
    keep_from: i64,
    /// Days before this can't be kept, and with no COUNT, needn't be
    /// counted either.
    skip_before: Option<NaiveDate>,
    taken: u64,
    steps: usize,
    last: Option<NaiveDateTime>,
    seen_first: bool,
    out: Vec<i64>,
    done: bool,
}
impl Sink<'_> {
    fn take(&mut self, at: NaiveDateTime) -> bool {
        self.steps += 1;
        if self.steps > MAX_STEPS {
            self.done = true;
            return false;
        }
        if at < self.start || self.last.is_some_and(|l| at <= l) {
            return true;
        }
        self.last = Some(at);
        if !self.seen_first {
            self.seen_first = true;
            // RFC 5545: DTSTART is the first occurrence, counted by COUNT
            // even where the rule doesn't pick it.
            if at != self.start {
                self.taken += 1;
            }
        }
        if self.count.is_some_and(|c| self.taken >= c) {
            self.done = true;
            return false;
        }
        let Some(t) = (self.instant)(at) else {
            return true;
        };
        if self.until.is_some_and(|u| t > u) || t > self.to {
            self.done = true;
            return false;
        }
        self.taken += 1;
        if t >= self.keep_from {
            self.out.push(t);
            if self.out.len() >= MAX_STARTS {
                self.done = true;
                return false;
            }
        }
        true
    }
    /// One period's occurrences: each day at each time, in order, those
    /// BYSETPOS picks where it's given.
    fn period(&mut self, days: &[i64], times: &[NaiveTime], set_pos: &[i32]) -> bool {
        let at = |rd: i64, t: NaiveTime| naive_of(rd).map(|d| d.and_time(t));
        if set_pos.is_empty() {
            for rd in days {
                if let Some(before) = self.skip_before
                    && naive_of(*rd).is_some_and(|d| d < before)
                {
                    continue;
                }
                for t in times {
                    if let Some(a) = at(*rd, *t)
                        && !self.take(a)
                    {
                        return false;
                    }
                }
            }
            return true;
        }
        // Positions in the period's days × times without listing them all
        // (a day of every second is 86,400 of them).
        let n = (days.len() * times.len()) as i64;
        if n == 0 {
            return true;
        }
        let mut picked: Vec<i64> = set_pos
            .iter()
            .map(|p| {
                if *p > 0 {
                    i64::from(*p) - 1
                } else {
                    n + i64::from(*p)
                }
            })
            .filter(|i| (0..n).contains(i))
            .collect();
        picked.sort_unstable();
        picked.dedup();
        let per_day = times.len() as i64;
        for i in picked {
            let (d, t) = (i / per_day, i % per_day);
            if let Some(a) = at(days[d as usize], times[t as usize])
                && !self.take(a)
            {
                return false;
            }
        }
        true
    }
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
    // A wall time a clock change skips is the same time after it (RFC
    // 5545 §3.3.5: by the offset before the gap).
    let instant = |at: NaiveDateTime| -> Option<i64> {
        fn by<Z: TimeZone>(z: &Z, at: NaiveDateTime) -> Option<i64> {
            z.from_local_datetime(&at)
                .earliest()
                .or_else(|| {
                    z.from_local_datetime(&(at + chrono::TimeDelta::hours(1)))
                        .earliest()
                })
                .map(|t| t.timestamp())
        }
        match zone {
            Some(z) => by(&z, at),
            None if series.all_day || series.utc => Some(at.and_utc().timestamp()),
            None => by(&chrono::Local, at),
        }
    };
    let start_local = local(series.start)?;
    let start_rd = rd_of_naive(start_local.date());
    let start_date = scale.at(start_rd);
    let start_month = start_date.month().to_input();
    let start_key = (start_month.number(), start_month.is_leap());
    let start_day = i32::from(start_date.day_of_month().0);
    let to = to.min(series.start + 100 * 366 * 86_400);
    let interval = i64::from(rule.interval);
    // Without COUNT, the periods before `from` needn't be gone through
    // (a day's margin for clock changes).
    let from_local = local(from).filter(|_| rule.count.is_none() && from > series.start);
    let ahead = |period: i64| -> i64 {
        from_local.map_or(0, |f| {
            ((f - start_local).num_seconds() - 86_400).max(0) / (period * interval)
        })
    };
    let mut sink = Sink {
        start: start_local,
        instant: &instant,
        count: rule.count.map(u64::from),
        until: rule.until,
        to,
        keep_from: from.max(series.start) - 1,
        skip_before: from_local.map(|f| f.date() - chrono::Days::new(1)),
        taken: 0,
        steps: 0,
        last: None,
        seen_first: false,
        out: Vec::new(),
        done: false,
    };
    // All-day events have no time of day to repeat at.
    let pick = |by: &[u32], own: u32| -> Vec<u32> {
        if by.is_empty() || series.all_day {
            vec![own]
        } else {
            by.to_vec()
        }
    };
    let day_times = if rule.no_times && !series.all_day {
        Vec::new()
    } else {
        times(
            &pick(&rule.by_hour, start_local.hour()),
            &pick(&rule.by_minute, start_local.minute()),
            &pick(&rule.by_second, start_local.second()),
        )
    };
    let past = |rd: i64, sink: &Sink| -> bool {
        naive_of(rd).is_none_or(|d| {
            (instant)(d.and_time(NaiveTime::MIN)).is_none_or(|t| t > sink.to + 86_400)
        })
    };
    match rule.freq {
        Freq::Yearly => {
            let year0 = start_date.year().extended_year();
            for i in 0..MAX_STEPS as i64 {
                let Some(year) = i32::try_from(i * interval)
                    .ok()
                    .and_then(|n| n.checked_add(year0))
                else {
                    break;
                };
                let days = days_of_year(&scale, &rule, year, start_key, start_day);
                if !sink.period(&days, &day_times, &rule.by_set_pos) || sink.done {
                    break;
                }
                // Past the end once a whole year starts after it.
                if scale
                    .first_of(year.saturating_add(1), Month::new(1))
                    .is_none_or(|next| past(next, &sink))
                {
                    break;
                }
            }
        }
        Freq::Monthly => {
            let mut month = scale.span_of(start_rd);
            for i in 0..MAX_STEPS {
                if i > 0 {
                    for _ in 0..rule.interval {
                        month = scale.span(month.first + month.len);
                        // Past the end already: no need to step further.
                        if past(month.first, &sink) {
                            break;
                        }
                    }
                }
                if past(month.first, &sink) {
                    break;
                }
                if !rule.by_month.is_empty() && !rule.by_month.contains(&month.code) {
                    continue;
                }
                let days = days_of_month(&rule, &month, start_day);
                if !sink.period(&days, &day_times, &rule.by_set_pos) || sink.done {
                    break;
                }
            }
        }
        Freq::Weekly | Freq::Daily => {
            let weekly = rule.freq == Freq::Weekly;
            let step = if weekly { 7 } else { 1 };
            let first = if weekly {
                start_rd - into_week(start_rd, rule.wkst)
            } else {
                start_rd
            };
            let wanted: Vec<Weekday> = if rule.by_day.is_empty() {
                vec![weekday_of(start_rd)]
            } else {
                rule.by_day.iter().map(|(_, w)| *w).collect()
            };
            let skip = ahead(step * 86_400);
            for i in skip..skip + MAX_STEPS as i64 {
                let base = first + i * step * interval;
                if past(base, &sink) {
                    break;
                }
                let days: Vec<i64> = if weekly {
                    (base..base + 7)
                        .filter(|d| wanted.contains(&weekday_of(*d)))
                        .filter(|d| day_allowed(&scale, &rule, *d))
                        .collect()
                } else if day_allowed(&scale, &rule, base) {
                    vec![base]
                } else {
                    Vec::new()
                };
                if !sink.period(&days, &day_times, &rule.by_set_pos) || sink.done {
                    break;
                }
            }
        }
        Freq::Hourly | Freq::Minutely | Freq::Secondly if rule.no_times => {}
        Freq::Hourly | Freq::Minutely | Freq::Secondly => {
            let unit = rule.freq.seconds();
            let skip = ahead(unit);
            let minutes_kept = rule.freq <= Freq::Minutely;
            let seconds_kept = rule.freq == Freq::Secondly;
            let mut allowed: Option<(i64, bool)> = None;
            for i in skip..skip + MAX_STEPS as i64 {
                let Some(base) = i
                    .checked_mul(unit * interval)
                    .and_then(|s| start_local.checked_add_signed(chrono::TimeDelta::seconds(s)))
                else {
                    break;
                };
                let rd = rd_of_naive(base.date());
                if past(rd, &sink) {
                    break;
                }
                let day_ok = match allowed {
                    Some((d, ok)) if d == rd => ok,
                    _ => {
                        let ok = day_allowed(&scale, &rule, rd);
                        allowed = Some((rd, ok));
                        ok
                    }
                };
                // Limits: the hour always, the minute for MINUTELY and
                // SECONDLY, the second for SECONDLY; the rest expand.
                let limited = |by: &[u32], v: u32| by.is_empty() || by.contains(&v);
                if !day_ok
                    || !limited(&rule.by_hour, base.hour())
                    || (minutes_kept && !limited(&rule.by_minute, base.minute()))
                    || (seconds_kept && !limited(&rule.by_second, base.second()))
                {
                    // An unmatched period still counts toward the budget.
                    sink.steps += 1;
                    if sink.steps > MAX_STEPS {
                        break;
                    }
                    continue;
                }
                let minutes = if minutes_kept {
                    vec![base.minute()]
                } else {
                    pick(&rule.by_minute, base.minute())
                };
                let seconds = if seconds_kept {
                    vec![base.second()]
                } else {
                    pick(&rule.by_second, base.second())
                };
                let in_period = times(&[base.hour()], &minutes, &seconds);
                if !sink.period(&[rd], &in_period, &rule.by_set_pos) || sink.done {
                    break;
                }
            }
        }
    }
    let mut all = sink.out;
    all.extend(series.rdates.iter().copied());
    all.sort_unstable();
    all.dedup();
    let after = from.max(series.start) - 1;
    let mut starts: Vec<i64> = all
        .into_iter()
        .filter(|t| *t >= after && *t <= to)
        .collect();
    // The first time counts (RFC 5545: DTSTART is an occurrence).
    if series.start >= from && series.start < to && !starts.contains(&series.start) {
        starts.insert(0, series.start);
    }
    Some(starts)
}

#[cfg(test)]
#[path = "rscale_tests.rs"]
mod tests;
