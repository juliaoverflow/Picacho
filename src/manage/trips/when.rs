//! Dates and times as bookings write them: a wall time at the place where
//! it happens (a flight leaves SFO at 08:30 San Francisco time), with the
//! UTC offset where the booking gives one (schema.org markup usually does).
//!
//! Text gives dates in many shapes ("Mon, Mar 15, 2027", "15 March 2027",
//! "15. März 2027", "15 de marzo de 2027", "2027-03-15", "15.03.2027",
//! "03/15/2027", "2027年3月15日") and times as "8:30 AM", "08:30", "8.30pm",
//! "14h30" or "3 PM". A date without a year is the nearest one on or after
//! a couple of weeks before the email was sent; "03/04/2027" is read month
//! first where the email writes 12-hour times (as American mail does), else
//! day first.
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// A moment as a booking gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct When {
    /// The wall time at the place it happens (midnight when only the date
    /// is known).
    pub local: NaiveDateTime,
    /// Only its date is known.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub date_only: bool,
    /// Its UTC offset in seconds (east of UTC), where the booking gives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
}

impl When {
    /// A day, without a time.
    pub fn day_only(day: NaiveDate) -> Self {
        Self {
            local: day.and_time(NaiveTime::MIN),
            date_only: true,
            offset: None,
        }
    }
    /// A day and its time.
    pub fn at(day: NaiveDate, time: NaiveTime) -> Self {
        Self {
            local: day.and_time(time),
            date_only: false,
            offset: None,
        }
    }
    /// Its day.
    pub fn day(&self) -> NaiveDate {
        self.local.date()
    }
    /// Its time of day, when known.
    pub fn time(&self) -> Option<NaiveTime> {
        (!self.date_only).then(|| self.local.time())
    }
    /// The moment as Unix seconds: by its offset where known, else in
    /// `zone`, else as a wall time of this computer's.
    pub fn instant(&self, zone: Option<chrono_tz::Tz>) -> i64 {
        if let Some(offset) = self.offset.and_then(chrono::FixedOffset::east_opt)
            && let Some(t) = offset.from_local_datetime(&self.local).single()
        {
            return t.timestamp();
        }
        if let Some(zone) = zone {
            // A time skipped by a clock change is read an hour on.
            if let Some(t) = zone
                .from_local_datetime(&self.local)
                .earliest()
                .or_else(|| {
                    zone.from_local_datetime(&(self.local + Duration::hours(1)))
                        .earliest()
                })
            {
                return t.timestamp();
            }
        }
        chrono::Local
            .from_local_datetime(&self.local)
            .earliest()
            .map_or_else(|| self.local.and_utc().timestamp(), |t| t.timestamp())
    }
    /// Whether `instant` is a moment everywhere (an offset or a zone is
    /// known), not a wall time read on this computer's clock.
    pub fn exact(&self, zone: Option<chrono_tz::Tz>) -> bool {
        self.offset.is_some() || zone.is_some()
    }
}

/// A date and time as schema.org markup writes it (ISO 8601): with an
/// offset ("2027-03-15T08:30:00-07:00", "…Z"), without one (a wall time at
/// the place), or a date alone.
pub fn parse_iso(raw: &str) -> Option<When> {
    let s = raw.trim();
    if s.is_empty() || s.len() > 40 {
        return None;
    }
    let zulu;
    let s = match s.strip_suffix(['Z', 'z']) {
        Some(rest) => {
            zulu = format!("{rest}+00:00");
            zulu.as_str()
        }
        None => s,
    };
    if let Ok(t) = DateTime::parse_from_rfc3339(s) {
        return Some(When {
            local: t.naive_local(),
            date_only: false,
            offset: Some(t.offset().local_minus_utc()),
        });
    }
    for f in [
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M%:z",
        "%Y-%m-%dT%H:%M:%S%z",
        "%Y-%m-%dT%H:%M%z",
        "%Y-%m-%d %H:%M:%S%:z",
        "%Y-%m-%d %H:%M%:z",
    ] {
        if let Ok(t) = DateTime::parse_from_str(s, f) {
            return Some(When {
                local: t.naive_local(),
                date_only: false,
                offset: Some(t.offset().local_minus_utc()),
            });
        }
    }
    for f in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(t) = NaiveDateTime::parse_from_str(s, f) {
            return Some(When {
                local: t,
                date_only: false,
                offset: None,
            });
        }
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .map(When::day_only)
}

/// What a piece of text says when: a day (with its time, if one is beside
/// it), or a time alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moment {
    At(When),
    Time(NaiveTime),
}

/// Reads dates and times in an email's text.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reader {
    /// The day the email was sent (dates without a year are near it).
    sent: NaiveDate,
    /// "03/04/2027" is the 3rd of April, not March 4th.
    day_first: bool,
}

/// Months' names and abbreviations in the languages read, lowercase, and
/// whether the word is a month only with a year after it ("mar", "set",
/// "out" are words of their own too).
#[rustfmt::skip]
const MONTHS: &[(&str, u32, bool)] = &[
    ("january", 1, false), ("jan", 1, false), ("januar", 1, false), ("januari", 1, false), ("janvier", 1, false),
    ("janv", 1, false), ("enero", 1, false), ("ene", 1, true), ("gennaio", 1, false), ("gen", 1, true), ("janeiro", 1, false),
    ("february", 2, false), ("feb", 2, false), ("februar", 2, false), ("februari", 2, false), ("février", 2, false),
    ("fevrier", 2, false), ("févr", 2, false), ("febrero", 2, false), ("febbraio", 2, false), ("fevereiro", 2, false), ("fev", 2, true),
    ("march", 3, false), ("mar", 3, false), ("märz", 3, false), ("maerz", 3, false), ("mrz", 3, false), ("maart", 3, false),
    ("mars", 3, false), ("marzo", 3, false), ("março", 3, false), ("marco", 3, true),
    ("april", 4, false), ("apr", 4, false), ("avril", 4, false), ("avr", 4, false), ("abril", 4, false), ("abr", 4, true),
    ("aprile", 4, false),
    ("may", 5, false), ("mai", 5, false), ("mayo", 5, false), ("maggio", 5, false), ("maio", 5, false), ("mei", 5, false),
    ("mag", 5, true),
    ("june", 6, false), ("jun", 6, false), ("juni", 6, false), ("juin", 6, false), ("junio", 6, false), ("giugno", 6, false),
    ("junho", 6, false), ("giu", 6, true),
    ("july", 7, false), ("jul", 7, false), ("juli", 7, false), ("juillet", 7, false), ("juil", 7, false), ("julio", 7, false),
    ("luglio", 7, false), ("julho", 7, false), ("lug", 7, true),
    ("august", 8, false), ("aug", 8, false), ("augustus", 8, false), ("août", 8, false), ("aout", 8, false), ("agosto", 8, false),
    ("ago", 8, true),
    ("september", 9, false), ("sep", 9, false), ("sept", 9, false), ("septembre", 9, false), ("septiembre", 9, false),
    ("settembre", 9, false), ("setembro", 9, false), ("set", 9, true),
    ("october", 10, false), ("oct", 10, false), ("oktober", 10, false), ("okt", 10, false), ("octobre", 10, false),
    ("octubre", 10, false), ("ottobre", 10, false), ("outubro", 10, false), ("out", 10, true), ("ott", 10, true),
    ("november", 11, false), ("nov", 11, false), ("novembre", 11, false), ("noviembre", 11, false), ("novembro", 11, false),
    ("december", 12, false), ("dec", 12, false), ("dezember", 12, false), ("dez", 12, false), ("décembre", 12, false),
    ("decembre", 12, false), ("diciembre", 12, false), ("dicembre", 12, false), ("dezembro", 12, false), ("dic", 12, true),
];

/// The month a word names, and whether only with a year after it.
fn month_of(word: &str) -> Option<(u32, bool)> {
    let word = word.trim_end_matches('.').to_lowercase();
    MONTHS
        .iter()
        .find(|(name, _, _)| *name == word)
        .map(|(_, m, needs_year)| (*m, *needs_year))
}

/// "2027-03-15".
static ISO_DATE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"\b(\d{4})-(\d{1,2})-(\d{1,2})\b").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// "2027年3月15日".
static CJK_DATE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"(\d{4})年\s?(\d{1,2})月\s?(\d{1,2})日").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// "March 15, 2027", "Mar. 15th", "Mar 15 2027".
static MONTH_FIRST: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\b(\p{L}{3,10})\.?\s+(\d{1,2})(?:st|nd|rd|th)?\b(?:,?\s+(\d{4})\b)?")
            .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// "15 March 2027", "15. März 2027", "15 de marzo de 2027", "1er mars".
static DAY_FIRST: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r"(?i)\b(\d{1,2})(?:st|nd|rd|th|er|º|\.)?\s+(?:de\s+)?(\p{L}{3,10})\.?(?:,?\s+(?:de\s+)?(\d{4})\b)?",
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// "15.03.2027", "03/15/2027", "15-03-2027", "15.03.27".
static NUMERIC_DATE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"\b(\d{1,2})([./-])(\d{1,2})([./-])(\d{4}|\d{2})\b").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// "8:30", "08:30 AM", "8.30pm", "14h30", "8:30 a.m.".
static TIME: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)\b([01]?\d|2[0-3])([:.h])([0-5]\d)(?::[0-5]\d)?(?:\s?([ap])\.?\s?m\b\.?)?(\s?(?:uhr|h)\b)?")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// "3 PM", "11am".
static HOUR_ONLY: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"(?i)\b(1[0-2]|0?[1-9])\s?([ap])\.?\s?m\b\.?").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// A 12-hour time anywhere: the email writes times the American way.
static TWELVE_HOUR: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"(?i)\b(?:1[0-2]|0?[1-9])(?::[0-5]\d)?\s?[ap]\.?\s?m\b").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);

/// Text standing between a date and its time: "at", "um", "à", ",", "·"…
static BETWEEN: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(r"(?i)^[\s,·|\-–—/()]*(?:at|um|à|a\s+las|alle|às|om|kl\.?|from|ab|dès|desde|dalle|vanaf|until|by|bis|hasta|jusqu.à|fino\s+alle|até|tot)?[\s,·|\-–—:()]*$")
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);

impl Reader {
    /// A reader for an email sent at `sent` (Unix seconds) whose text (its
    /// first part) is `head`.
    pub fn new(sent: i64, head: &str) -> Self {
        let sent = DateTime::from_timestamp(sent.max(0), 0)
            .map(|t| t.date_naive())
            .unwrap_or_default();
        Self {
            sent,
            day_first: !TWELVE_HOUR.get().is_match(head),
        }
    }

    /// A day given without its year: the first on or after two weeks
    /// before the email was sent, within a year and a half.
    fn complete(&self, month: u32, day: u32) -> Option<NaiveDate> {
        let floor = self.sent - Duration::days(14);
        (self.sent.year() - 1..=self.sent.year() + 1)
            .filter_map(|y| NaiveDate::from_ymd_opt(y, month, day))
            .find(|d| *d >= floor)
    }

    /// A day, with its year where given (two digits are this century's).
    fn day(&self, year: Option<i32>, month: u32, day: u32) -> Option<NaiveDate> {
        match year {
            Some(y) if y < 100 => NaiveDate::from_ymd_opt(2000 + y, month, day),
            Some(y) => NaiveDate::from_ymd_opt(y, month, day),
            None => self.complete(month, day),
        }
    }

    /// The dates in `s`, each with where it is, in order, not overlapping.
    pub fn dates(&self, s: &str) -> Vec<(NaiveDate, Range<usize>)> {
        let mut found: Vec<(NaiveDate, Range<usize>)> = Vec::new();
        let mut add = |d: Option<NaiveDate>, r: Range<usize>| {
            if let Some(d) = d
                && !found
                    .iter()
                    .any(|(_, f)| f.start < r.end && r.start < f.end)
            {
                found.push((d, r));
            }
        };
        for c in ISO_DATE.get().captures_iter(s) {
            let n = |i: usize| c[i].parse::<u32>().ok();
            let d = (|| self.day(Some(c[1].parse().ok()?), n(2)?, n(3)?))();
            add(d, c.get(0).map_or(0..0, |m| m.range()));
        }
        for c in CJK_DATE.get().captures_iter(s) {
            let n = |i: usize| c[i].parse::<u32>().ok();
            let d = (|| self.day(Some(c[1].parse().ok()?), n(2)?, n(3)?))();
            add(d, c.get(0).map_or(0..0, |m| m.range()));
        }
        for c in MONTH_FIRST.get().captures_iter(s) {
            let Some((month, needs_year)) = month_of(&c[1]) else {
                continue;
            };
            let year = c.get(3).and_then(|y| y.as_str().parse().ok());
            if needs_year && year.is_none() {
                continue;
            }
            let d = c[2].parse().ok().and_then(|day| self.day(year, month, day));
            add(d, c.get(0).map_or(0..0, |m| m.range()));
        }
        for c in DAY_FIRST.get().captures_iter(s) {
            let Some((month, needs_year)) = month_of(&c[2]) else {
                continue;
            };
            let year = c.get(3).and_then(|y| y.as_str().parse().ok());
            if needs_year && year.is_none() {
                continue;
            }
            let d = c[1].parse().ok().and_then(|day| self.day(year, month, day));
            add(d, c.get(0).map_or(0..0, |m| m.range()));
        }
        for c in NUMERIC_DATE.get().captures_iter(s) {
            if c[2] != c[4] || (&c[2] == "-" && c[5].len() != 4) {
                continue;
            }
            let (Ok(a), Ok(b), Ok(y)) = (
                c[1].parse::<u32>(),
                c[3].parse::<u32>(),
                c[5].parse::<i32>(),
            ) else {
                continue;
            };
            // Dots and dashes are day first; slashes as the email's clock.
            let (day, month) = if &c[2] != "/" || a > 12 {
                (a, b)
            } else if b > 12 || !self.day_first {
                (b, a)
            } else {
                (a, b)
            };
            add(
                self.day(Some(y), month, day),
                c.get(0).map_or(0..0, |m| m.range()),
            );
        }
        found.sort_by_key(|(_, r)| r.start);
        found
    }

    /// The times of day in `s` outside `taken` (dates), each with where it
    /// is, in order.
    pub fn times(&self, s: &str, taken: &[Range<usize>]) -> Vec<(NaiveTime, Range<usize>)> {
        let free = |r: &Range<usize>| !taken.iter().any(|t| t.start < r.end && r.start < t.end);
        let mut found: Vec<(NaiveTime, Range<usize>)> = Vec::new();
        for c in TIME.get().captures_iter(s) {
            let whole = c.get(0).map_or(0..0, |m| m.range());
            if !free(&whole) {
                continue;
            }
            let (Ok(mut hour), Ok(minute)) = (c[1].parse::<u32>(), c[3].parse::<u32>()) else {
                continue;
            };
            let meridiem = c.get(4).map(|m| m.as_str().to_ascii_lowercase());
            // "12.50" is an amount: a dot or an "h" only with AM, PM or Uhr.
            if &c[2] != ":" && meridiem.is_none() && c.get(5).is_none() && &c[2] != "h" {
                continue;
            }
            // Not part of a longer number ("1:30:2", "10.12.2027").
            let after = &s[whole.end..];
            if after.starts_with(['.', ':'])
                && after[1..].starts_with(|ch: char| ch.is_ascii_digit())
            {
                continue;
            }
            match meridiem.as_deref() {
                Some(_) if hour == 0 || hour > 12 => continue,
                Some("p") if hour < 12 => hour += 12,
                Some("a") if hour == 12 => hour = 0,
                _ => {}
            }
            if let Some(t) = NaiveTime::from_hms_opt(hour, minute, 0) {
                found.push((t, whole));
            }
        }
        for c in HOUR_ONLY.get().captures_iter(s) {
            let whole = c.get(0).map_or(0..0, |m| m.range());
            if !free(&whole)
                || found
                    .iter()
                    .any(|(_, r)| r.start < whole.end && whole.start < r.end)
            {
                continue;
            }
            let Ok(mut hour) = c[1].parse::<u32>() else {
                continue;
            };
            match c[2].to_ascii_lowercase().as_str() {
                "p" if hour < 12 => hour += 12,
                "a" if hour == 12 => hour = 0,
                _ => {}
            }
            if let Some(t) = NaiveTime::from_hms_opt(hour, 0, 0) {
                found.push((t, whole));
            }
        }
        found.sort_by_key(|(_, r)| r.start);
        found
    }

    /// What `s` says when, in order: each date with the time beside it (just
    /// after, or just before), and the times beside no date.
    pub fn moments(&self, s: &str) -> Vec<(Moment, Range<usize>)> {
        let dates = self.dates(s);
        let taken: Vec<Range<usize>> = dates.iter().map(|(_, r)| r.clone()).collect();
        let times = self.times(s, &taken);
        let mut used = vec![false; times.len()];
        let mut out: Vec<(Moment, Range<usize>)> = Vec::new();
        for (i, (day, r)) in dates.iter().enumerate() {
            let next_date = dates.get(i + 1).map_or(s.len(), |(_, n)| n.start);
            // A time just after the date, before any other date…
            let after = times.iter().enumerate().find(|(j, (_, t))| {
                !used[*j]
                    && t.start >= r.end
                    && t.start < next_date
                    && t.start - r.end <= 32
                    && BETWEEN.get().is_match(&s[r.end..t.start])
            });
            // …or just before it ("08:30, Mon 15 Mar").
            let before = || {
                times.iter().enumerate().rev().find(|(j, (_, t))| {
                    !used[*j]
                        && t.end <= r.start
                        && r.start - t.end <= 16
                        && BETWEEN.get().is_match(&s[t.end..r.start])
                })
            };
            match after.or_else(before) {
                Some((j, (t, tr))) => {
                    used[j] = true;
                    out.push((
                        Moment::At(When::at(*day, *t)),
                        r.start.min(tr.start)..r.end.max(tr.end),
                    ));
                }
                None => out.push((Moment::At(When::day_only(*day)), r.clone())),
            }
        }
        for (j, (t, r)) in times.iter().enumerate() {
            if !used[j] {
                out.push((Moment::Time(*t), r.clone()));
            }
        }
        out.sort_by_key(|(_, r)| r.start);
        out
    }

    /// The first moment `s` says.
    pub fn first(&self, s: &str) -> Option<Moment> {
        self.moments(s).into_iter().next().map(|(m, _)| m)
    }
}

/// Whether a date is one a booking in an email sent on `sent` may be for:
/// from a month before it (a reminder after the trip began, a receipt
/// after) to a year and a half after.
pub(super) fn plausible(day: NaiveDate, sent: NaiveDate) -> bool {
    let days = (day - sent).num_days();
    (-31..=550).contains(&days)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader(head: &str) -> Reader {
        // Sent on 2027-01-10.
        Reader::new(1_799_539_200, head)
    }
    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }
    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn iso_with_and_without_offsets() {
        let w = parse_iso("2027-03-15T08:30:00-07:00").unwrap();
        assert_eq!(w.local, d(2027, 3, 15).and_time(t(8, 30)));
        assert_eq!(w.offset, Some(-7 * 3600));
        assert_eq!(w.instant(None), 1_805_124_600);
        let w = parse_iso("2027-03-15T15:30Z").unwrap();
        assert_eq!(w.offset, Some(0));
        let w = parse_iso("2027-03-15T08:30").unwrap();
        assert_eq!((w.offset, w.date_only), (None, false));
        // In the place's zone: 08:30 in Los Angeles.
        assert_eq!(
            w.instant(Some(chrono_tz::America::Los_Angeles)),
            1_805_124_600
        );
        assert!(parse_iso("2027-03-15").unwrap().date_only);
        assert!(parse_iso("next tuesday").is_none());
        assert!(parse_iso(&"9".repeat(200)).is_none());
    }

    #[test]
    fn dates_in_many_shapes() {
        let r = reader("Depart 8:30 AM");
        let day = |s: &str| r.dates(s).first().map(|(d, _)| *d);
        assert_eq!(day("Mon, Mar 15, 2027"), Some(d(2027, 3, 15)));
        assert_eq!(day("Monday, March 15th"), Some(d(2027, 3, 15)));
        assert_eq!(day("15 March 2027"), Some(d(2027, 3, 15)));
        assert_eq!(day("15. März 2027"), Some(d(2027, 3, 15)));
        assert_eq!(day("15 de marzo de 2027"), Some(d(2027, 3, 15)));
        assert_eq!(day("1er mars 2027"), Some(d(2027, 3, 1)));
        assert_eq!(day("2027-03-15"), Some(d(2027, 3, 15)));
        assert_eq!(day("2027年3月15日"), Some(d(2027, 3, 15)));
        assert_eq!(day("15.03.2027"), Some(d(2027, 3, 15)));
        // 12-hour times: month first.
        assert_eq!(day("03/04/2027"), Some(d(2027, 3, 4)));
        assert_eq!(
            reader("Abflug 08:30").dates("03/04/2027")[0].0,
            d(2027, 4, 3)
        );
        assert_eq!(day("25/03/2027"), Some(d(2027, 3, 25)));
        // Without a year: the next one (sent in January), or one of the
        // two weeks before sending (a reminder of a trip under way).
        assert_eq!(day("Dec 20"), Some(d(2027, 12, 20)));
        assert_eq!(day("Dec 28"), Some(d(2026, 12, 28)));
        assert_eq!(day("Jan 2"), Some(d(2027, 1, 2)));
        // Words that are months only with a year.
        assert_eq!(day("set 5"), None);
        assert_eq!(day("5 set 2027"), Some(d(2027, 9, 5)));
        assert_eq!(day("Gate 15 opens"), None);
    }

    #[test]
    fn times_and_the_dates_they_belong_to() {
        let r = reader("8:30 AM");
        let time = |s: &str| r.times(s, &[]).first().map(|(t, _)| *t);
        assert_eq!(time("Depart 8:30 AM"), Some(t(8, 30)));
        assert_eq!(time("arrive 11:05pm"), Some(t(23, 5)));
        assert_eq!(time("12:15 a.m."), Some(t(0, 15)));
        assert_eq!(time("Abfahrt 14:30 Uhr"), Some(t(14, 30)));
        assert_eq!(time("départ 14h30"), Some(t(14, 30)));
        assert_eq!(time("boards at 3 PM"), Some(t(15, 0)));
        assert_eq!(time("8.30pm"), Some(t(20, 30)));
        // Amounts and dates aren't times.
        assert_eq!(time("Total 12.50"), None);
        assert_eq!(time("15.03.2027"), None);
        let m = r.moments("Mon, Mar 15, 2027 at 8:30 AM — arrives 5:05 PM");
        assert_eq!(m[0].0, Moment::At(When::at(d(2027, 3, 15), t(8, 30))));
        assert_eq!(m[1].0, Moment::Time(t(17, 5)));
        let m = r.moments("08:30, 15 Mar 2027");
        assert_eq!(m[0].0, Moment::At(When::at(d(2027, 3, 15), t(8, 30))));
        assert_eq!(m.len(), 1);
    }

    #[test]
    fn plausible_dates() {
        let sent = d(2027, 1, 10);
        assert!(plausible(d(2027, 3, 15), sent));
        assert!(plausible(d(2026, 12, 20), sent));
        assert!(!plausible(d(2026, 10, 1), sent));
        assert!(!plausible(d(2029, 1, 1), sent));
    }
}
