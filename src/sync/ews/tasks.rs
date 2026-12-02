//! Exchange's tasks through EWS: the Tasks folder and the task folders
//! inside it as task lists (made, renamed and deleted), and their tasks
//! read, made, changed, done and deleted as `ical::Event`s with `task`
//! set, as every other source's tasks are.
//!
//! An Exchange task keeps a name, notes, categories, a three-step
//! importance, a due *date* (MS-OXOTASK: a day, not a time), a reminder at
//! a time, a status and a recurrence. What Picacho's tasks have beyond
//! that — a stable UID, a parent (subtasks), a link (an email's `mid:`),
//! an exact priority and a due time — is kept on the task itself, in named
//! properties of Picacho's own property set (MS-OXPROPS), so every
//! computer reads them back and Outlook leaves them alone.
//!
//! Repeating tasks (EWS's `Recurrence`) are read as RRULEs: daily, weekly,
//! monthly and yearly patterns, absolute or relative ("the second Tuesday",
//! "the last weekday"), with their end (a date or a number of times), and
//! the regenerating ones ("a week after it's done") as their frequency.
//! A rule is written back only when it was changed, so what Picacho can't
//! say (regeneration) stays as it was. Done, a repeating task goes on to
//! its next occurrence: Exchange moves it on itself, leaving a done copy;
//! where it doesn't, Picacho does the same (`next_due`).
//!
//! What was read of a task that writing it back depends on (its status,
//! start date, reminder and rule as Exchange had them) rides along in its
//! `kept` text as one `X-PICACHO-EWS` line (`ReadState`), so a change sends
//! only what changed of those.
use super::*;
use crate::sync::ical::{Event, Rule};
use serde::{Deserialize, Serialize};

/// Picacho's property set for its named properties on Exchange items.
pub const PROPERTY_SET: &str = "6B1E2F4A-93C7-4D58-A0E1-7F2C5B8D9E34";
/// The task's UID (stable as it moves; its item id isn't).
const UID: &str = "PicachoUid";
/// The UID of the task it's a subtask of.
const PARENT: &str = "PicachoParent";
/// Where there's more about it (an email's `mid:` link).
const URL: &str = "PicachoUrl";
/// Its priority, 1 the highest to 9 the lowest (Exchange keeps three steps).
const PRIORITY: &str = "PicachoPriority";
/// When it's due, to the second (Exchange keeps the day).
const DUE: &str = "PicachoDue";

/// The most of a task's notes kept here, in bytes: longer notes are cut
/// (and not written back unless changed, so Exchange keeps them whole).
pub const MOST_NOTES: usize = 256 * 1024;
/// The most task folders read.
const MOST_FOLDERS: usize = 500;
/// Tasks read in one GetItem: their notes come along.
const TASK_BATCH: usize = 50;
/// The longest name Exchange takes for a task or a folder.
const MOST_NAME: usize = 255;
/// The most categories written on a task.
const MOST_CATEGORIES: usize = 64;
/// The longest kept property value read back (UIDs, links).
const MOST_PROPERTY: usize = 4096;
/// The `kept` line carrying what was read (`ReadState`).
const STATE_LINE: &str = "X-PICACHO-EWS:";

/// A task folder: the default one (Tasks) or one inside it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaskFolder {
    pub id: String,
    pub name: String,
    /// Exchange's own Tasks folder, which can't be renamed or deleted.
    pub default: bool,
}

/// A task as read from Exchange.
#[derive(Clone, Debug, Default)]
pub struct ExchangeTask {
    pub id: String,
    pub change_key: String,
    /// The folder it's in.
    pub folder: String,
    /// The task, its `kept` carrying `read`.
    pub event: Event,
    pub read: ReadState,
}

/// What was read of a task that writing it back depends on.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadState {
    /// Its status as Exchange said it (`NotStarted`, `Completed`…).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    /// Its start date (Unix seconds; 0 none).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub start_date: i64,
    /// When its reminder is (none: no reminder).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminder: Option<i64>,
    /// Its recurrence as an RRULE ("" none), as `Event::recurrence` had it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub rule: String,
    /// It regenerates: the next one is due an interval after this is done.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub regenerate: bool,
    /// Its recurrence's first day (Unix seconds, midnight UTC).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub recurrence_start: i64,
    /// Its notes were cut (`MOST_NOTES`): the cut text's hash, so notes
    /// left as read aren't written back cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes_cut: Option<u64>,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

impl ReadState {
    /// As a `kept` line.
    pub fn to_kept(&self) -> String {
        use base64::Engine as _;
        let json = serde_json::to_vec(self).unwrap_or_default();
        format!(
            "{STATE_LINE}{}\r\n",
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json)
        )
    }
    /// What `to_kept` wrote, from a task's `kept` text; none where there
    /// isn't such a line (a task not read from Exchange).
    pub fn from_kept(kept: &str) -> Option<Self> {
        use base64::Engine as _;
        let unfolded = kept.replace("\r\n ", "").replace("\n ", "");
        let line = unfolded
            .lines()
            .find_map(|l| l.trim_end().strip_prefix(STATE_LINE))?;
        if line.len() > 16 * 1024 {
            return None;
        }
        let json = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(line.trim())
            .ok()?;
        serde_json::from_slice(&json).ok()
    }
}

/// `kept` without its `X-PICACHO-EWS` line: for a task leaving Exchange.
pub fn without_state(kept: &str) -> String {
    if !kept.contains(STATE_LINE) {
        return kept.to_owned();
    }
    let unfolded = kept.replace("\r\n ", "").replace("\n ", "");
    unfolded
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with(STATE_LINE))
        .map(|l| format!("{l}\r\n"))
        .collect()
}

/// FNV-1a: a hash that stays the same from one build to the next.
fn stable_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Text as XML takes it: without the characters XML 1.0 can't hold
/// (controls other than tab and line breaks), escaped.
fn xml_text(s: &str) -> String {
    let clean: String = s
        .chars()
        .filter(|c| {
            matches!(c, '\t' | '\n' | '\r') || (*c >= ' ' && !matches!(c, '\u{FFFE}' | '\u{FFFF}'))
        })
        .collect();
    esc(&clean)
}

/// At most `most` characters of `s`.
fn at_most(s: &str, most: usize) -> &str {
    match s.char_indices().nth(most) {
        Some((at, _)) => &s[..at],
        None => s,
    }
}

/// A time as Exchange writes it: RFC 3339, or without a zone (UTC).
fn when(s: &str) -> i64 {
    let s = s.trim();
    if s.is_empty() {
        return 0;
    }
    if let Ok(t) = chrono::DateTime::parse_from_rfc3339(s) {
        return t.timestamp();
    }
    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S"] {
        if let Ok(t) = chrono::NaiveDateTime::parse_from_str(s, format) {
            return t.and_utc().timestamp();
        }
    }
    0
}

/// A date as EWS's `xs:date` writes it (`2026-11-24`, maybe with a zone)
/// as midnight UTC of that day.
fn date_of(s: &str) -> i64 {
    s.trim()
        .get(..10)
        .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .map_or(0, |d| d.and_utc().timestamp())
}

/// The day (midnight UTC) Exchange's due date `t` names: Exchange keeps a
/// day (MS-OXOTASK), given in UTC without a time zone context; a server
/// that gives it at local midnight is read to the nearest day.
fn due_day(t: i64) -> i64 {
    (t + 43_200).div_euclid(86_400) * 86_400
}

/// The date (midnight UTC) of `e`'s due time as written to Exchange: an
/// all-day task's own date, a timed one's local date.
pub fn due_date(e: &Event) -> Option<i64> {
    if e.start == 0 {
        return None;
    }
    let at = chrono::DateTime::from_timestamp(e.start, 0)?;
    let day = if e.all_day {
        at.date_naive()
    } else {
        at.with_timezone(&chrono::Local).date_naive()
    };
    Some(day.and_hms_opt(0, 0, 0)?.and_utc().timestamp())
}

/// Whether `exact` (a due time kept by Picacho) falls on `day`, locally.
fn on_day(exact: i64, day: i64) -> bool {
    chrono::DateTime::from_timestamp(exact, 0).map(|t| t.with_timezone(&chrono::Local).date_naive())
        == chrono::DateTime::from_timestamp(day, 0).map(|d| d.date_naive())
}

// --- Recurrence ---------------------------------------------------------------

const DAYS: [(&str, chrono::Weekday, &str); 7] = [
    ("Sunday", chrono::Weekday::Sun, "SU"),
    ("Monday", chrono::Weekday::Mon, "MO"),
    ("Tuesday", chrono::Weekday::Tue, "TU"),
    ("Wednesday", chrono::Weekday::Wed, "WE"),
    ("Thursday", chrono::Weekday::Thu, "TH"),
    ("Friday", chrono::Weekday::Fri, "FR"),
    ("Saturday", chrono::Weekday::Sat, "SA"),
];
const INDEXES: [(&str, i32); 5] = [
    ("First", 1),
    ("Second", 2),
    ("Third", 3),
    ("Fourth", 4),
    ("Last", -1),
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 5] = ["MO", "TU", "WE", "TH", "FR"];
const WEEKEND: [&str; 2] = ["SA", "SU"];
const EVERY_DAY: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];

/// A repeating task's recurrence, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recurrence {
    /// As an RRULE (RFC 5545 §3.3.10).
    pub rule: String,
    /// The next one is due an interval after this one is done.
    pub regenerate: bool,
    /// Its first day (midnight UTC).
    pub start: i64,
}

/// A day name list (`DaysOfWeek`) as RRULE's BYDAY, and BYSETPOS where an
/// index applies to a set ("the second weekday").
fn by_day(days: &str, index: Option<i32>) -> Option<String> {
    let days: Vec<&str> = days.split_whitespace().collect();
    let set = |codes: &[&str]| -> String {
        let mut out = format!("BYDAY={}", codes.join(","));
        if let Some(n) = index {
            out.push_str(&format!(";BYSETPOS={n}"));
        }
        out
    };
    match days.as_slice() {
        ["Day"] => Some(set(&EVERY_DAY)),
        ["Weekday"] => Some(set(&WEEKDAYS)),
        ["WeekendDay"] => Some(set(&WEEKEND)),
        _ => {
            let codes: Vec<&str> = days
                .iter()
                .filter_map(|d| DAYS.iter().find(|(n, _, _)| n == d).map(|(_, _, c)| *c))
                .collect();
            if codes.is_empty() {
                return None;
            }
            Some(match index {
                Some(n) if codes.len() == 1 => format!("BYDAY={n}{}", codes[0]),
                Some(_) => set(&codes),
                None => format!("BYDAY={}", codes.join(",")),
            })
        }
    }
}

/// A `Recurrence` element (`t:Recurrence`) as read; none for a pattern
/// Exchange's schema doesn't have.
pub fn recurrence_of(n: Node) -> Option<Recurrence> {
    let mut parts: Vec<String> = Vec::new();
    let mut regenerate = false;
    let mut start = 0;
    let mut end = String::new();
    let interval = |p: Node| -> u32 {
        text(p, "Interval")
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=999).contains(n))
            .unwrap_or(1)
    };
    let with_interval = |freq: &str, p: Node| -> String {
        match interval(p) {
            1 => format!("FREQ={freq}"),
            n => format!("FREQ={freq};INTERVAL={n}"),
        }
    };
    let index = |p: Node| -> Option<i32> {
        let i = text(p, "DayOfWeekIndex");
        INDEXES
            .iter()
            .find(|(name, _)| *name == i.trim())
            .map(|(_, n)| *n)
    };
    let month = |p: Node| -> Option<usize> {
        let m = text(p, "Month");
        MONTHS
            .iter()
            .position(|name| *name == m.trim())
            .map(|i| i + 1)
    };
    let day_of_month = |p: Node| -> Option<u32> {
        text(p, "DayOfMonth")
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|d| (1..=31).contains(d))
    };
    for p in n.children().filter(|c| c.is_element()) {
        match p.tag_name().name() {
            "DailyRecurrence" => parts.push(with_interval("DAILY", p)),
            "WeeklyRecurrence" => {
                parts.push(with_interval("WEEKLY", p));
                parts.extend(by_day(&text(p, "DaysOfWeek"), None));
            }
            "AbsoluteMonthlyRecurrence" => {
                parts.push(with_interval("MONTHLY", p));
                parts.push(format!("BYMONTHDAY={}", day_of_month(p)?));
            }
            "RelativeMonthlyRecurrence" => {
                parts.push(with_interval("MONTHLY", p));
                parts.push(by_day(&text(p, "DaysOfWeek"), Some(index(p)?))?);
            }
            "AbsoluteYearlyRecurrence" => {
                parts.push("FREQ=YEARLY".into());
                parts.push(format!("BYMONTH={}", month(p)?));
                parts.push(format!("BYMONTHDAY={}", day_of_month(p)?));
            }
            "RelativeYearlyRecurrence" => {
                parts.push("FREQ=YEARLY".into());
                parts.push(format!("BYMONTH={}", month(p)?));
                parts.push(by_day(&text(p, "DaysOfWeek"), Some(index(p)?))?);
            }
            kind @ ("DailyRegeneration"
            | "WeeklyRegeneration"
            | "MonthlyRegeneration"
            | "YearlyRegeneration") => {
                regenerate = true;
                // "Daily" … "Yearly": RRULE's DAILY … YEARLY.
                let freq = kind.trim_end_matches("Regeneration").to_ascii_uppercase();
                parts.push(with_interval(&freq, p));
            }
            "NoEndRecurrence" => start = date_of(&text(p, "StartDate")),
            "EndDateRecurrence" => {
                start = date_of(&text(p, "StartDate"));
                let until = date_of(&text(p, "EndDate"));
                if until != 0 {
                    end = format!(
                        "UNTIL={}",
                        chrono::DateTime::from_timestamp(until, 0)?.format("%Y%m%d")
                    );
                }
            }
            "NumberedRecurrence" => {
                start = date_of(&text(p, "StartDate"));
                let count: u32 = text(p, "NumberOfOccurrences")
                    .trim()
                    .parse()
                    .ok()
                    .filter(|n| (1..=999).contains(n))?;
                end = format!("COUNT={count}");
            }
            _ => {}
        }
    }
    if parts.is_empty() {
        return None;
    }
    if !end.is_empty() {
        parts.insert(1, end);
    }
    Some(Recurrence {
        rule: parts.join(";"),
        regenerate,
        start,
    })
}

/// RRULE `rule` as Exchange's `t:Recurrence`, starting on `start` (a
/// day's midnight UTC). Rules Exchange can't keep are refused, saying so.
pub fn recurrence_xml(rule: &str, start: i64) -> Result<String> {
    let cant = || anyhow::anyhow!(t!("sync-ews-tasks-exchange-cant-repeat-so"));
    let r = Rule::parse(rule).ok_or_else(cant)?;
    let upper = rule.to_ascii_uppercase();
    if !(r.rscale.is_empty() || r.rscale == "GREGORIAN")
        || [
            "BYYEARDAY",
            "BYWEEKNO",
            "BYHOUR",
            "BYMINUTE",
            "BYSECOND",
            "SKIP=",
        ]
        .iter()
        .any(|k| upper.contains(k))
        || r.by_month.len() > 1
        || r.by_month_day.len() > 1
        || r.by_set_pos.len() > 1
        || r.interval > 999
    {
        return Err(cant());
    }
    let day = chrono::DateTime::from_timestamp(start, 0)
        .ok_or_else(cant)?
        .date_naive();
    let names = |codes: &[chrono::Weekday]| -> String {
        codes
            .iter()
            .filter_map(|w| DAYS.iter().find(|(_, d, _)| d == w).map(|(n, _, _)| *n))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let index_name = |n: i32| -> Option<&'static str> {
        INDEXES.iter().find(|(_, i)| *i == n).map(|(name, _)| *name)
    };
    // A day set and its index: "the second Tuesday", "the last weekday".
    let relative = |r: &Rule| -> Option<(String, &'static str)> {
        match (r.by_day.as_slice(), r.by_set_pos.as_slice()) {
            ([(n, wd)], []) if *n != 0 => Some((names(&[*wd]), index_name(*n)?)),
            (days, [n]) if !days.is_empty() && days.iter().all(|(o, _)| *o == 0) => {
                let mut codes: Vec<&str> = days
                    .iter()
                    .filter_map(|(_, w)| DAYS.iter().find(|(_, d, _)| d == w).map(|(_, _, c)| *c))
                    .collect();
                codes.sort_unstable();
                let is = |set: &[&str]| {
                    let mut set = set.to_vec();
                    set.sort_unstable();
                    set == codes
                };
                let kind = if is(&EVERY_DAY) {
                    "Day".to_owned()
                } else if is(&WEEKDAYS) {
                    "Weekday".to_owned()
                } else if is(&WEEKEND) {
                    "WeekendDay".to_owned()
                } else if days.len() == 1 {
                    names(&[days[0].1])
                } else {
                    return None;
                };
                Some((kind, index_name(*n)?))
            }
            _ => None,
        }
    };
    let plain_days = r.by_day.iter().all(|(n, _)| *n == 0);
    let weekdays: Vec<chrono::Weekday> = r.by_day.iter().map(|(_, w)| *w).collect();
    let month_day = r.by_month_day.first().copied();
    if month_day.is_some_and(|d| !(1..=31).contains(&d)) {
        return Err(cant());
    }
    let month_day = month_day.map_or_else(|| chrono::Datelike::day(&day), |d| d as u32);
    let interval = r.interval.max(1);
    let pattern = match r.freq.as_str() {
        "DAILY" if r.by_day.is_empty() && r.by_month.is_empty() && r.by_month_day.is_empty() => {
            format!("<t:DailyRecurrence><t:Interval>{interval}</t:Interval></t:DailyRecurrence>")
        }
        // Every day on chosen weekdays: every week on those days.
        "DAILY"
            if interval == 1
                && plain_days
                && r.by_month.is_empty()
                && r.by_month_day.is_empty() =>
        {
            format!(
                "<t:WeeklyRecurrence><t:Interval>1</t:Interval><t:DaysOfWeek>{}</t:DaysOfWeek></t:WeeklyRecurrence>",
                names(&weekdays)
            )
        }
        "WEEKLY" if plain_days && r.by_month.is_empty() && r.by_month_day.is_empty() => {
            let days = if weekdays.is_empty() {
                names(&[chrono::Datelike::weekday(&day)])
            } else {
                names(&weekdays)
            };
            format!(
                "<t:WeeklyRecurrence><t:Interval>{interval}</t:Interval><t:DaysOfWeek>{days}</t:DaysOfWeek></t:WeeklyRecurrence>"
            )
        }
        "MONTHLY" if r.by_month.is_empty() => match relative(&r) {
            Some((days, index)) if r.by_month_day.is_empty() => format!(
                "<t:RelativeMonthlyRecurrence><t:Interval>{interval}</t:Interval><t:DaysOfWeek>{days}</t:DaysOfWeek><t:DayOfWeekIndex>{index}</t:DayOfWeekIndex></t:RelativeMonthlyRecurrence>"
            ),
            None if r.by_day.is_empty() && r.by_set_pos.is_empty() => format!(
                "<t:AbsoluteMonthlyRecurrence><t:Interval>{interval}</t:Interval><t:DayOfMonth>{month_day}</t:DayOfMonth></t:AbsoluteMonthlyRecurrence>"
            ),
            _ => return Err(cant()),
        },
        "YEARLY" => {
            let month = r
                .by_month
                .first()
                .copied()
                .unwrap_or_else(|| chrono::Datelike::month(&day));
            let month_name = MONTHS
                .get((month as usize).wrapping_sub(1))
                .ok_or_else(cant)?;
            match (relative(&r), interval) {
                (Some((days, index)), 1) if r.by_month_day.is_empty() => format!(
                    "<t:RelativeYearlyRecurrence><t:DaysOfWeek>{days}</t:DaysOfWeek><t:DayOfWeekIndex>{index}</t:DayOfWeekIndex><t:Month>{month_name}</t:Month></t:RelativeYearlyRecurrence>"
                ),
                (None, 1) if r.by_day.is_empty() && r.by_set_pos.is_empty() => format!(
                    "<t:AbsoluteYearlyRecurrence><t:DayOfMonth>{month_day}</t:DayOfMonth><t:Month>{month_name}</t:Month></t:AbsoluteYearlyRecurrence>"
                ),
                // Every n years is every 12n months, from a day in that
                // month (Exchange's yearly patterns have no interval).
                (relative, n)
                    if r.by_month.len() <= 1
                        && month == chrono::Datelike::month(&day)
                        && n <= 83 =>
                {
                    match relative {
                        Some((days, index)) if r.by_month_day.is_empty() => format!(
                            "<t:RelativeMonthlyRecurrence><t:Interval>{}</t:Interval><t:DaysOfWeek>{days}</t:DaysOfWeek><t:DayOfWeekIndex>{index}</t:DayOfWeekIndex></t:RelativeMonthlyRecurrence>",
                            n * 12
                        ),
                        None if r.by_day.is_empty() && r.by_set_pos.is_empty() => format!(
                            "<t:AbsoluteMonthlyRecurrence><t:Interval>{}</t:Interval><t:DayOfMonth>{month_day}</t:DayOfMonth></t:AbsoluteMonthlyRecurrence>",
                            n * 12
                        ),
                        _ => return Err(cant()),
                    }
                }
                _ => return Err(cant()),
            }
        }
        _ => return Err(cant()),
    };
    let first = day.format("%Y-%m-%d");
    let range = match (r.count, r.until) {
        (Some(n), _) => {
            ensure!((1..=999).contains(&n), cant());
            format!(
                "<t:NumberedRecurrence><t:StartDate>{first}</t:StartDate><t:NumberOfOccurrences>{n}</t:NumberOfOccurrences></t:NumberedRecurrence>"
            )
        }
        (None, Some(until)) => {
            let last = chrono::DateTime::from_timestamp(until, 0)
                .ok_or_else(cant)?
                .date_naive();
            ensure!(last >= day, cant());
            format!(
                "<t:EndDateRecurrence><t:StartDate>{first}</t:StartDate><t:EndDate>{}</t:EndDate></t:EndDateRecurrence>",
                last.format("%Y-%m-%d")
            )
        }
        (None, None) => {
            format!("<t:NoEndRecurrence><t:StartDate>{first}</t:StartDate></t:NoEndRecurrence>")
        }
    };
    Ok(format!("<t:Recurrence>{pattern}{range}</t:Recurrence>"))
}

/// When a repeating task done at `done_at` is due next, after `due` (its
/// due day, midnight UTC), as Exchange would move it on: the next
/// occurrence of its rule from its first day, or, for one that
/// regenerates, an interval after the day it was done. None once the
/// series is over.
pub fn next_due(read: &ReadState, due: i64, done_at: i64) -> Option<i64> {
    let rule = Rule::parse(&read.rule)?;
    if read.regenerate {
        let done = chrono::DateTime::from_timestamp(done_at, 0)?
            .with_timezone(&chrono::Local)
            .date_naive();
        let n = rule.interval.max(1);
        let next = match rule.freq.as_str() {
            "DAILY" => done.checked_add_days(chrono::Days::new(u64::from(n)))?,
            "WEEKLY" => done.checked_add_days(chrono::Days::new(7 * u64::from(n)))?,
            "MONTHLY" => done.checked_add_months(chrono::Months::new(n))?,
            _ => done.checked_add_months(chrono::Months::new(12 * n))?,
        };
        return Some(next.and_hms_opt(0, 0, 0)?.and_utc().timestamp());
    }
    let first = if read.recurrence_start != 0 {
        read.recurrence_start
    } else {
        due
    };
    let series = Event {
        start: first,
        end: first,
        all_day: true,
        utc: true,
        recurrence: read.rule.clone(),
        ..Default::default()
    };
    // A year ahead finds most; a rule every few years, further.
    for ahead in [400 * 86_400, 12 * 366 * 86_400] {
        if let Some(next) = crate::sync::ical::occurrences(&series, &[], due + 1, due + ahead)
            .into_iter()
            .map(|o| o.start)
            .find(|s| *s > due)
        {
            return Some(next);
        }
    }
    None
}

// --- Reading ------------------------------------------------------------------

fn named_uri(name: &str, kind: &str) -> String {
    format!(
        r#"<t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="{name}" PropertyType="{kind}"/>"#
    )
}

/// What's asked of each task.
fn task_properties() -> String {
    let mut out: String = [
        "item:Subject",
        "item:Body",
        "item:Categories",
        "item:Importance",
        "item:ReminderIsSet",
        "item:ReminderDueBy",
        "item:ParentFolderId",
        "task:DueDate",
        "task:StartDate",
        "task:Status",
        "task:CompleteDate",
        "task:IsComplete",
        "task:Recurrence",
    ]
    .iter()
    .map(|f| format!(r#"<t:FieldURI FieldURI="{f}"/>"#))
    .collect();
    for (name, kind) in [
        (UID, "String"),
        (PARENT, "String"),
        (URL, "String"),
        (PRIORITY, "Integer"),
        (DUE, "SystemTime"),
    ] {
        out.push_str(&named_uri(name, kind));
    }
    out
}

/// A named property's value on item `n`, as read.
fn named_value(n: Node, name: &str) -> Option<String> {
    children(n, "ExtendedProperty").find_map(|p| {
        let uri = child(p, "ExtendedFieldURI")?;
        (uri.attribute("PropertyName") == Some(name)
            && uri
                .attribute("PropertySetId")
                .is_some_and(|s| s.eq_ignore_ascii_case(PROPERTY_SET)))
        .then(|| text(p, "Value"))
    })
}

/// A kept value as Picacho takes it back: one line, not too long, without
/// control characters; none otherwise.
fn clean_value(v: Option<String>) -> Option<String> {
    let v = v?.trim().to_owned();
    (!v.is_empty() && v.len() <= MOST_PROPERTY && !v.chars().any(char::is_control)).then_some(v)
}

/// EWS's status as RFC 5545's STATUS (and back, `status_out`).
fn status_in(status: &str) -> &'static str {
    match status {
        "InProgress" => "IN-PROCESS",
        "Completed" => "COMPLETED",
        "Deferred" => "DEFERRED",
        "WaitingOnOthers" => "WAITING-ON-OTHERS",
        _ => "NEEDS-ACTION",
    }
}
/// The status a task is written with.
fn status_out(e: &Event) -> &'static str {
    if e.completed {
        return "Completed";
    }
    match e.status.as_str() {
        "IN-PROCESS" => "InProgress",
        "DEFERRED" => "Deferred",
        "WAITING-ON-OTHERS" => "WaitingOnOthers",
        _ => "NotStarted",
    }
}

/// A `t:Task` element as read.
pub fn task_of(n: Node) -> ExchangeTask {
    let item = ItemId::of(n);
    let folder = child(n, "ParentFolderId")
        .and_then(|f| f.attribute("Id"))
        .unwrap_or_default()
        .to_owned();
    let mut notes = text(n, "Body").replace("\r\n", "\n");
    notes.truncate(notes.trim_end().len());
    let notes_cut = (notes.len() > MOST_NOTES).then(|| {
        let mut at = MOST_NOTES;
        while !notes.is_char_boundary(at) {
            at -= 1;
        }
        notes.truncate(at);
        stable_hash(&notes)
    });
    let categories: Vec<String> = child(n, "Categories")
        .map(|c| {
            children(c, "String")
                .filter_map(|s| s.text())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .take(MOST_CATEGORIES)
                .collect()
        })
        .unwrap_or_default();
    let importance = text(n, "Importance").to_ascii_lowercase();
    let kept_priority: Option<u8> = clean_value(named_value(n, PRIORITY))
        .and_then(|p| p.parse().ok())
        .filter(|p| (1..=9).contains(p));
    // Picacho's exact priority, unless the importance was changed elsewhere.
    let priority = match kept_priority {
        Some(p) if crate::sync::tasks::importance(p) == importance => p,
        _ => crate::sync::tasks::priority_of(&importance),
    };
    let due_read = when(&text(n, "DueDate"));
    let exact = clean_value(named_value(n, DUE))
        .map(|t| when(&t))
        .filter(|t| *t != 0);
    let (start, all_day) = if due_read == 0 {
        (0, false)
    } else {
        let day = due_day(due_read);
        match exact {
            Some(at) if on_day(at, day) => (at, false),
            _ => (day, true),
        }
    };
    let status = text(n, "Status");
    let completed = status == "Completed" || text(n, "IsComplete").trim() == "true";
    let reminder = (text(n, "ReminderIsSet").trim() == "true")
        .then(|| when(&text(n, "ReminderDueBy")))
        .filter(|t| *t != 0);
    let recurrence = child(n, "Recurrence").and_then(recurrence_of);
    let read = ReadState {
        status: status.clone(),
        start_date: when(&text(n, "StartDate")),
        reminder,
        rule: recurrence
            .as_ref()
            .map(|r| r.rule.clone())
            .unwrap_or_default(),
        regenerate: recurrence.as_ref().is_some_and(|r| r.regenerate),
        recurrence_start: recurrence.as_ref().map_or(0, |r| r.start),
        notes_cut,
    };
    let own = clean_value(named_value(n, UID)).filter(|u| u.len() <= MOST_NAME);
    let event = Event {
        uid: own.unwrap_or_else(|| item.id.clone()),
        summary: text(n, "Subject").trim().to_owned(),
        description: notes,
        start,
        end: start,
        all_day,
        task: true,
        utc: true,
        completed,
        completed_at: if completed {
            when(&text(n, "CompleteDate"))
        } else {
            0
        },
        status: status_in(&status).to_owned(),
        categories,
        priority,
        parent: clean_value(named_value(n, PARENT)).unwrap_or_default(),
        url: clean_value(named_value(n, URL)).unwrap_or_default(),
        recurrence: read.rule.clone(),
        alarms: match reminder {
            Some(at) if start != 0 => vec![start - at],
            _ => Vec::new(),
        },
        kept: read.to_kept(),
        ..Default::default()
    };
    ExchangeTask {
        id: item.id,
        change_key: item.change_key,
        folder,
        event,
        read,
    }
}

// --- Writing ------------------------------------------------------------------

/// A restriction on a task's status being (or not, `op`) Completed.
fn status_test(op: &str) -> String {
    format!(
        r#"<t:{op}><t:FieldURI FieldURI="task:Status"/><t:FieldURIOrConstant><t:Constant Value="Completed"/></t:FieldURIOrConstant></t:{op}>"#
    )
}

/// A named property set (`Some`) or taken off (`None`), for UpdateItem.
fn named_change(name: &str, kind: &str, value: Option<&str>) -> String {
    let uri = named_uri(name, kind);
    match value {
        Some(v) => format!(
            "<t:SetItemField>{uri}<t:Task><t:ExtendedProperty>{uri}<t:Value>{}</t:Value></t:ExtendedProperty></t:Task></t:SetItemField>",
            xml_text(v)
        ),
        None => format!("<t:DeleteItemField>{uri}</t:DeleteItemField>"),
    }
}
/// A field set to `inner` (its element, as XML), for UpdateItem.
fn set_field(uri: &str, inner: &str) -> String {
    format!(
        r#"<t:SetItemField><t:FieldURI FieldURI="{uri}"/><t:Task>{inner}</t:Task></t:SetItemField>"#
    )
}
fn delete_field(uri: &str) -> String {
    format!(r#"<t:DeleteItemField><t:FieldURI FieldURI="{uri}"/></t:DeleteItemField>"#)
}

/// What Picacho keeps on a task in its own properties: (name, type, value).
fn named_values(e: &Event, uid: bool) -> Vec<(&'static str, &'static str, Option<String>)> {
    let exact = (!e.all_day && e.start != 0).then(|| ews_time(e.start));
    vec![
        (
            UID,
            "String",
            (uid && !e.uid.is_empty()).then(|| at_most(&e.uid, MOST_NAME).to_owned()),
        ),
        (
            PARENT,
            "String",
            (!e.parent.is_empty()).then(|| at_most(&e.parent, MOST_NAME).to_owned()),
        ),
        (
            URL,
            "String",
            (!e.url.is_empty()).then(|| at_most(&e.url, MOST_PROPERTY).to_owned()),
        ),
        (
            PRIORITY,
            "Integer",
            (1..=9)
                .contains(&e.priority)
                .then(|| e.priority.to_string()),
        ),
        (DUE, "SystemTime", exact),
    ]
}

fn importance_of(e: &Event) -> &'static str {
    match crate::sync::tasks::importance(e.priority) {
        "high" => "High",
        "low" => "Low",
        _ => "Normal",
    }
}

fn categories_xml(e: &Event) -> Option<String> {
    let cats: Vec<String> = e
        .categories
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .take(MOST_CATEGORIES)
        .map(|c| format!("<t:String>{}</t:String>", xml_text(at_most(c, MOST_NAME))))
        .collect();
    (!cats.is_empty()).then(|| format!("<t:Categories>{}</t:Categories>", cats.concat()))
}

/// When `e`'s reminder is to be: before its due time as its alarms say;
/// without a due time, as it was (`before`).
fn reminder_of(e: &Event, before: Option<i64>) -> Option<i64> {
    if e.start == 0 {
        return before;
    }
    e.alarms.first().map(|a| e.start - a)
}

/// A new task, as CreateItem takes it (`t:Task`, its fields in the
/// schema's order). `uid`: with Picacho's UID property.
pub fn task_xml(e: &Event, uid: bool) -> Result<String> {
    let mut x = String::from("<t:Task>");
    x.push_str(&format!(
        "<t:Subject>{}</t:Subject>",
        xml_text(at_most(e.summary.trim(), MOST_NAME))
    ));
    x.push_str(&format!(
        r#"<t:Body BodyType="Text">{}</t:Body>"#,
        xml_text(&e.description)
    ));
    if let Some(c) = categories_xml(e) {
        x.push_str(&c);
    }
    x.push_str(&format!(
        "<t:Importance>{}</t:Importance>",
        importance_of(e)
    ));
    match reminder_of(e, None) {
        Some(at) => x.push_str(&format!(
            "<t:ReminderDueBy>{}</t:ReminderDueBy><t:ReminderIsSet>true</t:ReminderIsSet>",
            ews_time(at)
        )),
        None => x.push_str("<t:ReminderIsSet>false</t:ReminderIsSet>"),
    }
    for (name, kind, value) in named_values(e, uid) {
        if let Some(v) = value {
            x.push_str(&format!(
                "<t:ExtendedProperty>{}<t:Value>{}</t:Value></t:ExtendedProperty>",
                named_uri(name, kind),
                xml_text(&v)
            ));
        }
    }
    if let Some(day) = due_date(e) {
        x.push_str(&format!("<t:DueDate>{}</t:DueDate>", ews_time(day)));
    }
    if !e.recurrence.trim().is_empty() {
        let first = due_date(e).context(t!("sync-ews-tasks-a-repeating-task-needs-a-due-date"))?;
        x.push_str(&recurrence_xml(&e.recurrence, first)?);
    }
    x.push_str(&format!("<t:Status>{}</t:Status>", status_out(e)));
    x.push_str("</t:Task>");
    Ok(x)
}

/// The changes making Exchange's task (as `before` was read) task `e`,
/// as UpdateItem takes them: everything Picacho edits, and of its status,
/// start date, reminder and rule only what changed.
pub fn task_changes(e: &Event, before: &ReadState) -> Result<Vec<String>> {
    let mut out = vec![set_field(
        "item:Subject",
        &format!(
            "<t:Subject>{}</t:Subject>",
            xml_text(at_most(e.summary.trim(), MOST_NAME))
        ),
    )];
    // Notes cut when read and left so: Exchange keeps them whole.
    let cut_and_kept = before
        .notes_cut
        .is_some_and(|h| h == stable_hash(&e.description));
    if !cut_and_kept {
        out.push(set_field(
            "item:Body",
            &format!(
                r#"<t:Body BodyType="Text">{}</t:Body>"#,
                xml_text(&e.description)
            ),
        ));
    }
    out.push(match categories_xml(e) {
        Some(c) => set_field("item:Categories", &c),
        None => delete_field("item:Categories"),
    });
    out.push(set_field(
        "item:Importance",
        &format!("<t:Importance>{}</t:Importance>", importance_of(e)),
    ));
    let reminder = reminder_of(e, before.reminder);
    if reminder != before.reminder {
        match reminder {
            Some(at) => {
                out.push(set_field(
                    "item:ReminderDueBy",
                    &format!("<t:ReminderDueBy>{}</t:ReminderDueBy>", ews_time(at)),
                ));
                out.push(set_field(
                    "item:ReminderIsSet",
                    "<t:ReminderIsSet>true</t:ReminderIsSet>",
                ));
            }
            None => out.push(set_field(
                "item:ReminderIsSet",
                "<t:ReminderIsSet>false</t:ReminderIsSet>",
            )),
        }
    }
    for (name, kind, value) in named_values(e, true) {
        out.push(named_change(name, kind, value.as_deref()));
    }
    let due = due_date(e);
    match due {
        Some(day) => {
            // A start after the due date is refused: it moves with it.
            if before.start_date != 0 && before.start_date > day {
                out.push(set_field(
                    "task:StartDate",
                    &format!("<t:StartDate>{}</t:StartDate>", ews_time(day)),
                ));
            }
            out.push(set_field(
                "task:DueDate",
                &format!("<t:DueDate>{}</t:DueDate>", ews_time(day)),
            ));
        }
        None => out.push(delete_field("task:DueDate")),
    }
    let rule = e.recurrence.trim();
    if rule != before.rule {
        if rule.is_empty() {
            out.push(delete_field("task:Recurrence"));
        } else {
            let first = due.context(t!("sync-ews-tasks-a-repeating-task-needs-a-due-date"))?;
            out.push(set_field("task:Recurrence", &recurrence_xml(rule, first)?));
        }
    }
    let status = status_out(e);
    if status != before.status {
        if before.status == "Completed" {
            // Done no longer: not 100% done either.
            out.push(set_field(
                "task:PercentComplete",
                "<t:PercentComplete>0</t:PercentComplete>",
            ));
        }
        out.push(set_field(
            "task:Status",
            &format!("<t:Status>{status}</t:Status>"),
        ));
    }
    Ok(out)
}

/// The changes moving a repeating task (as `read`, due on `due`) on to its
/// next occurrence `next`: to do again, its due date, start, reminder and
/// due time moved along.
pub fn advance_changes(task: &ExchangeTask, next: i64) -> Vec<String> {
    let due = task.event.start;
    let day = due_day(if due == 0 { next } else { due });
    let shift = next - day;
    let mut out = vec![
        set_field(
            "task:PercentComplete",
            "<t:PercentComplete>0</t:PercentComplete>",
        ),
        set_field("task:Status", "<t:Status>NotStarted</t:Status>"),
    ];
    if task.read.start_date != 0 {
        out.push(set_field(
            "task:StartDate",
            &format!(
                "<t:StartDate>{}</t:StartDate>",
                ews_time(task.read.start_date + shift)
            ),
        ));
    }
    out.push(set_field(
        "task:DueDate",
        &format!("<t:DueDate>{}</t:DueDate>", ews_time(next)),
    ));
    if let Some(at) = task.read.reminder {
        out.push(set_field(
            "item:ReminderDueBy",
            &format!(
                "<t:ReminderDueBy>{}</t:ReminderDueBy>",
                ews_time(at + shift)
            ),
        ));
        out.push(set_field(
            "item:ReminderIsSet",
            "<t:ReminderIsSet>true</t:ReminderIsSet>",
        ));
    }
    if !task.event.all_day && due != 0 {
        out.push(named_change(
            DUE,
            "SystemTime",
            Some(&ews_time(due + shift)),
        ));
    }
    out
}

// --- The session --------------------------------------------------------------

impl Session {
    /// The task folders: Tasks first, then the task folders inside it.
    pub fn task_folders(&self) -> Result<Vec<TaskFolder>> {
        let answer = self.call(
            &format!(r#"<m:GetFolder><m:FolderShape><t:BaseShape>IdOnly</t:BaseShape><t:AdditionalProperties><t:FieldURI FieldURI="folder:DisplayName"/></t:AdditionalProperties></m:FolderShape><m:FolderIds>{}</m:FolderIds></m:GetFolder>"#, folder_id("tasks")),
            &[],
        )?;
        let doc = roxmltree::Document::parse(&answer)?;
        let top = find(doc.root(), "FolderId")
            .and_then(|f| f.attribute("Id"))
            .context(t!("sync-ews-tasks-exchange-has-no-tasks-folder"))?
            .to_owned();
        let name = find(doc.root(), "DisplayName")
            .and_then(|n| n.text())
            .unwrap_or("Tasks")
            .to_owned();
        let mut out = vec![TaskFolder {
            id: top,
            name,
            default: true,
        }];
        let mut offset = 0;
        loop {
            let answer = self.call(
                &format!(r#"<m:FindFolder Traversal="Deep"><m:FolderShape><t:BaseShape>IdOnly</t:BaseShape><t:AdditionalProperties><t:FieldURI FieldURI="folder:DisplayName"/><t:FieldURI FieldURI="folder:FolderClass"/></t:AdditionalProperties></m:FolderShape><m:IndexedPageFolderView MaxEntriesReturned="200" Offset="{offset}" BasePoint="Beginning"/><m:ParentFolderIds>{}</m:ParentFolderIds></m:FindFolder>"#, folder_id("tasks")),
                &[],
            )?;
            let doc = roxmltree::Document::parse(&answer)?;
            let mut page = 0;
            for f in doc.descendants().filter(|n| {
                n.is_element()
                    && n.tag_name().name().ends_with("Folder")
                    && child(*n, "FolderId").is_some()
            }) {
                page += 1;
                let class = text(f, "FolderClass");
                // Task folders only (Outlook's IPF.Task, and its kinds).
                if !(f.tag_name().name() == "TasksFolder" || class.starts_with("IPF.Task")) {
                    continue;
                }
                let id = child(f, "FolderId")
                    .and_then(|i| i.attribute("Id"))
                    .unwrap_or_default()
                    .to_owned();
                if id.is_empty() || out.iter().any(|o| o.id == id) {
                    continue;
                }
                out.push(TaskFolder {
                    id,
                    name: text(f, "DisplayName").trim().to_owned(),
                    default: false,
                });
            }
            let last = find(doc.root(), "RootFolder")
                .and_then(|r| r.attribute("IncludesLastItemInRange"))
                != Some("false");
            offset += page;
            if last || page == 0 || out.len() >= MOST_FOLDERS {
                break;
            }
        }
        out.truncate(MOST_FOLDERS);
        Ok(out)
    }
    /// Makes a task folder inside Tasks; its id.
    pub fn create_task_folder(&self, name: &str) -> Result<String> {
        let answer = self.call(
            &format!(r#"<m:CreateFolder><m:ParentFolderId>{}</m:ParentFolderId><m:Folders><t:TasksFolder><t:DisplayName>{}</t:DisplayName></t:TasksFolder></m:Folders></m:CreateFolder>"#, folder_id("tasks"), xml_text(at_most(name, MOST_NAME))),
            &[],
        )?;
        let doc = roxmltree::Document::parse(&answer)?;
        let id = find(doc.root(), "FolderId")
            .and_then(|f| f.attribute("Id"))
            .unwrap_or_default()
            .to_owned();
        ensure!(
            !id.is_empty(),
            t!("sync-ews-tasks-exchange-didnt-say-which-folder")
        );
        Ok(id)
    }
    /// The ids of a task folder's tasks to do, at most `most`.
    pub fn open_task_ids(&self, folder: &str, most: usize) -> Result<Vec<String>> {
        let restriction = format!(
            "<m:Restriction>{}</m:Restriction>",
            status_test("IsNotEqualTo")
        );
        Ok(self
            .find_tasks(folder, &restriction, "", most)?
            .into_iter()
            .map(|(id, _)| id)
            .collect())
    }
    /// The tasks done in a task folder since `since`, the latest first:
    /// (id, when it was done). At most `most`; only their ids and times
    /// are read, so the latest of every folder can be picked before the
    /// tasks themselves are.
    pub fn done_task_ids(
        &self,
        folder: &str,
        since: i64,
        most: usize,
    ) -> Result<Vec<(String, i64)>> {
        let restriction = format!(
            r#"<m:Restriction><t:And>{}<t:IsGreaterThanOrEqualTo><t:FieldURI FieldURI="task:CompleteDate"/><t:FieldURIOrConstant><t:Constant Value="{}"/></t:FieldURIOrConstant></t:IsGreaterThanOrEqualTo></t:And></m:Restriction>"#,
            status_test("IsEqualTo"),
            ews_time(since)
        );
        let order = r#"<m:SortOrder><t:FieldOrder Order="Descending"><t:FieldURI FieldURI="task:CompleteDate"/></t:FieldOrder></m:SortOrder>"#;
        self.find_tasks(folder, &restriction, order, most)
    }
    /// A task folder's tasks as `restriction` and `order` pick them: (id,
    /// when done, or 0). At most `most`.
    fn find_tasks(
        &self,
        folder: &str,
        restriction: &str,
        order: &str,
        most: usize,
    ) -> Result<Vec<(String, i64)>> {
        let mut out: Vec<(String, i64)> = Vec::new();
        if most == 0 {
            return Ok(out);
        }
        // Items other than tasks count for the next page's offset too.
        let mut offset = 0;
        loop {
            let answer = self.call(
                &format!(r#"<m:FindItem Traversal="Shallow"><m:ItemShape><t:BaseShape>IdOnly</t:BaseShape><t:AdditionalProperties><t:FieldURI FieldURI="task:CompleteDate"/></t:AdditionalProperties></m:ItemShape><m:IndexedPageItemView MaxEntriesReturned="500" Offset="{offset}" BasePoint="Beginning"/>{restriction}{order}<m:ParentFolderIds>{}</m:ParentFolderIds></m:FindItem>"#, folder_id(folder)),
                &[],
            )?;
            let doc = roxmltree::Document::parse(&answer)?;
            let root = find(doc.root(), "RootFolder");
            let mut listed = 0;
            if let Some(items) = root.and_then(|r| child(r, "Items")) {
                for n in items.children().filter(|c| c.is_element()) {
                    listed += 1;
                    // Only tasks: a task request or a message filed here isn't one.
                    let id = ItemId::of(n).id;
                    if named(n, "Task") && !id.is_empty() {
                        out.push((id, when(&text(n, "CompleteDate"))));
                    }
                }
            }
            offset += listed;
            let last = root.and_then(|r| r.attribute("IncludesLastItemInRange")) != Some("false");
            if last || listed == 0 || out.len() >= most || offset >= 4 * most.max(500) {
                break;
            }
        }
        out.truncate(most);
        Ok(out)
    }
    /// The tasks `ids` that are still there.
    pub fn tasks(&self, ids: &[String]) -> Result<Vec<ExchangeTask>> {
        let properties = task_properties();
        let mut out = Vec::new();
        for chunk in ids.chunks(TASK_BATCH) {
            let answer = self.call(
                &format!(r#"<m:GetItem><m:ItemShape><t:BaseShape>IdOnly</t:BaseShape><t:BodyType>Text</t:BodyType><t:AdditionalProperties>{properties}</t:AdditionalProperties></m:ItemShape><m:ItemIds>{}</m:ItemIds></m:GetItem>"#, item_ids(chunk)),
                &["ErrorItemNotFound", "ErrorInvalidIdMalformed"],
            )?;
            let doc = roxmltree::Document::parse(&answer)?;
            out.extend(
                doc.descendants()
                    .filter(|n| named(*n, "Task") && child(*n, "ItemId").is_some())
                    .map(task_of),
            );
        }
        Ok(out)
    }
    /// One task, if it's still there.
    pub fn task(&self, id: &str) -> Result<Option<ExchangeTask>> {
        Ok(self.tasks(&[id.to_owned()])?.into_iter().next())
    }
    /// Makes a task (`task_xml`) in `folder`; its id.
    pub fn create_task(&self, folder: &str, task_xml: &str) -> Result<String> {
        let answer = self.call(
            &format!(r#"<m:CreateItem><m:SavedItemFolderId>{}</m:SavedItemFolderId><m:Items>{task_xml}</m:Items></m:CreateItem>"#, folder_id(folder)),
            &[],
        )?;
        let doc = roxmltree::Document::parse(&answer)?;
        let id = find(doc.root(), "ItemId")
            .and_then(|i| i.attribute("Id"))
            .unwrap_or_default()
            .to_owned();
        ensure!(
            !id.is_empty(),
            t!("manage-tasks-the-service-didnt-say-which-task")
        );
        self.kinds.lock().unwrap().insert(id.clone(), "Task".into());
        Ok(id)
    }
    /// Changes a task (`task_changes`, `advance_changes`).
    pub fn update_task(&self, id: &str, changes: &[String]) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        self.call(
            &format!(r#"<m:UpdateItem ConflictResolution="AlwaysOverwrite"><m:ItemChanges><t:ItemChange><t:ItemId Id="{}"/><t:Updates>{}</t:Updates></t:ItemChange></m:ItemChanges></m:UpdateItem>"#, esc(id), changes.concat()),
            &[],
        )?;
        Ok(())
    }
    /// Deletes a task (every occurrence of a repeating one) into Deleted
    /// Items, as Outlook does; one already gone is fine.
    pub fn delete_task(&self, id: &str) -> Result<()> {
        match self.call(
            &format!(r#"<m:DeleteItem DeleteType="MoveToDeletedItems" AffectedTaskOccurrences="AllOccurrences"><m:ItemIds>{}</m:ItemIds></m:DeleteItem>"#, item_ids(&[id.to_owned()])),
            &[],
        ) {
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            other => other.map(drop),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(xml: &str) -> ExchangeTask {
        let wrapped = format!(r#"<r xmlns:t="{TYPES}">{xml}</r>"#);
        let doc = roxmltree::Document::parse(&wrapped).unwrap();
        task_of(find(doc.root(), "Task").unwrap())
    }
    fn rule_of(xml: &str) -> Option<Recurrence> {
        let wrapped = format!(r#"<r xmlns:t="{TYPES}">{xml}</r>"#);
        let doc = roxmltree::Document::parse(&wrapped).unwrap();
        recurrence_of(find(doc.root(), "Recurrence").unwrap())
    }
    fn day(y: i32, m: u32, d: u32) -> i64 {
        chrono::NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp()
    }

    #[test]
    fn tasks_are_read_with_what_picacho_keeps_on_them() {
        let due = day(2026, 12, 3);
        let exact = chrono::Local
            .from_local_datetime(
                &chrono::NaiveDate::from_ymd_opt(2026, 12, 3)
                    .unwrap()
                    .and_hms_opt(17, 0, 0)
                    .unwrap(),
            )
            .earliest()
            .unwrap()
            .timestamp();
        use chrono::TimeZone as _;
        let t = parsed(&format!(
            r#"<t:Task><t:ItemId Id="AAMkT1" ChangeKey="ck1"/><t:ParentFolderId Id="f-tasks"/><t:Subject>Pay rent</t:Subject><t:Body BodyType="Text">Before noon&#13;
please</t:Body><t:Categories><t:String>Home</t:String></t:Categories><t:Importance>High</t:Importance><t:ReminderDueBy>2026-12-03T08:00:00Z</t:ReminderDueBy><t:ReminderIsSet>true</t:ReminderIsSet><t:ExtendedProperty><t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="PicachoUid" PropertyType="String"/><t:Value>u1@picacho</t:Value></t:ExtendedProperty><t:ExtendedProperty><t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="PicachoPriority" PropertyType="Integer"/><t:Value>2</t:Value></t:ExtendedProperty><t:ExtendedProperty><t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="PicachoDue" PropertyType="SystemTime"/><t:Value>{}</t:Value></t:ExtendedProperty><t:ExtendedProperty><t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="PicachoUrl" PropertyType="String"/><t:Value>mid:a@b</t:Value></t:ExtendedProperty><t:DueDate>2026-12-03T00:00:00Z</t:DueDate><t:Status>InProgress</t:Status></t:Task>"#,
            ews_time(exact)
        ));
        assert_eq!((t.id.as_str(), t.change_key.as_str()), ("AAMkT1", "ck1"));
        assert_eq!(t.folder, "f-tasks");
        let e = &t.event;
        assert_eq!(e.uid, "u1@picacho");
        assert_eq!(e.summary, "Pay rent");
        assert_eq!(e.description, "Before noon\nplease");
        assert_eq!(e.categories, ["Home"]);
        assert_eq!(e.priority, 2);
        assert_eq!(e.url, "mid:a@b");
        assert_eq!((e.start, e.all_day), (exact, false));
        assert_eq!(e.status, "IN-PROCESS");
        assert!(!e.completed);
        assert_eq!(e.alarms, [exact - day(2026, 12, 3) - 8 * 3600]);
        assert_eq!(ReadState::from_kept(&e.kept).unwrap(), t.read);
        // A day alone (and an importance changed elsewhere wins over the
        // kept priority); a local-midnight due date is that day.
        let t = parsed(&format!(
            r#"<t:Task><t:ItemId Id="AAMkT2" ChangeKey="c"/><t:Subject>File</t:Subject><t:Importance>Low</t:Importance><t:ExtendedProperty><t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="PicachoPriority" PropertyType="Integer"/><t:Value>1</t:Value></t:ExtendedProperty><t:DueDate>2026-12-02T23:00:00Z</t:DueDate><t:Status>Completed</t:Status><t:CompleteDate>2026-12-01T10:00:00Z</t:CompleteDate></t:Task>"#
        ));
        assert_eq!(t.event.uid, "AAMkT2");
        assert_eq!((t.event.start, t.event.all_day), (due, true));
        assert_eq!(t.event.priority, 9);
        assert!(t.event.completed);
        assert_eq!(t.event.completed_at, day(2026, 12, 1) + 36_000);
    }

    #[test]
    fn exchange_patterns_are_rrules_and_back() {
        let cases = [
            (
                "<t:DailyRecurrence><t:Interval>2</t:Interval></t:DailyRecurrence><t:NoEndRecurrence><t:StartDate>2026-12-01</t:StartDate></t:NoEndRecurrence>",
                "FREQ=DAILY;INTERVAL=2",
            ),
            (
                "<t:WeeklyRecurrence><t:Interval>1</t:Interval><t:DaysOfWeek>Monday Wednesday</t:DaysOfWeek></t:WeeklyRecurrence><t:NumberedRecurrence><t:StartDate>2026-11-30</t:StartDate><t:NumberOfOccurrences>10</t:NumberOfOccurrences></t:NumberedRecurrence>",
                "FREQ=WEEKLY;COUNT=10;BYDAY=MO,WE",
            ),
            (
                "<t:AbsoluteMonthlyRecurrence><t:Interval>1</t:Interval><t:DayOfMonth>15</t:DayOfMonth></t:AbsoluteMonthlyRecurrence><t:EndDateRecurrence><t:StartDate>2026-12-15Z</t:StartDate><t:EndDate>2027-06-15Z</t:EndDate></t:EndDateRecurrence>",
                "FREQ=MONTHLY;UNTIL=20270615;BYMONTHDAY=15",
            ),
            (
                "<t:RelativeMonthlyRecurrence><t:Interval>1</t:Interval><t:DaysOfWeek>Tuesday</t:DaysOfWeek><t:DayOfWeekIndex>Second</t:DayOfWeekIndex></t:RelativeMonthlyRecurrence><t:NoEndRecurrence><t:StartDate>2026-12-08</t:StartDate></t:NoEndRecurrence>",
                "FREQ=MONTHLY;BYDAY=2TU",
            ),
            (
                "<t:RelativeMonthlyRecurrence><t:Interval>1</t:Interval><t:DaysOfWeek>Weekday</t:DaysOfWeek><t:DayOfWeekIndex>Last</t:DayOfWeekIndex></t:RelativeMonthlyRecurrence><t:NoEndRecurrence><t:StartDate>2026-12-31</t:StartDate></t:NoEndRecurrence>",
                "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
            ),
            (
                "<t:AbsoluteYearlyRecurrence><t:DayOfMonth>5</t:DayOfMonth><t:Month>March</t:Month></t:AbsoluteYearlyRecurrence><t:NoEndRecurrence><t:StartDate>2027-03-05</t:StartDate></t:NoEndRecurrence>",
                "FREQ=YEARLY;BYMONTH=3;BYMONTHDAY=5",
            ),
            (
                "<t:RelativeYearlyRecurrence><t:DaysOfWeek>Thursday</t:DaysOfWeek><t:DayOfWeekIndex>Fourth</t:DayOfWeekIndex><t:Month>November</t:Month></t:RelativeYearlyRecurrence><t:NoEndRecurrence><t:StartDate>2026-11-26</t:StartDate></t:NoEndRecurrence>",
                "FREQ=YEARLY;BYMONTH=11;BYDAY=4TH",
            ),
        ];
        for (xml, rule) in cases {
            let r = rule_of(&format!("<t:Recurrence>{xml}</t:Recurrence>")).unwrap();
            assert_eq!(r.rule, rule, "{xml}");
            assert!(!r.regenerate);
            // Written back: the same pattern, read the same.
            let back = recurrence_xml(&r.rule, r.start).unwrap();
            assert_eq!(rule_of(&back).unwrap(), r, "{back}");
        }
        let regenerating = rule_of("<t:Recurrence><t:WeeklyRegeneration><t:Interval>2</t:Interval></t:WeeklyRegeneration><t:NoEndRecurrence><t:StartDate>2026-12-01</t:StartDate></t:NoEndRecurrence></t:Recurrence>").unwrap();
        assert_eq!(regenerating.rule, "FREQ=WEEKLY;INTERVAL=2");
        assert!(regenerating.regenerate);
        assert_eq!(regenerating.start, day(2026, 12, 1));
        // Every day on weekdays is every week on them; every two years
        // every 24 months; the weekday of a weekly rule without days is
        // the start's.
        assert!(
            recurrence_xml("FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR", day(2026, 12, 1))
                .unwrap()
                .contains("<t:DaysOfWeek>Monday Tuesday Wednesday Thursday Friday</t:DaysOfWeek>")
        );
        assert!(
            recurrence_xml("FREQ=YEARLY;INTERVAL=2", day(2026, 12, 1))
                .unwrap()
                .contains("<t:Interval>24</t:Interval><t:DayOfMonth>1</t:DayOfMonth>")
        );
        assert!(
            recurrence_xml("FREQ=WEEKLY", day(2026, 12, 1))
                .unwrap()
                .contains("<t:DaysOfWeek>Tuesday</t:DaysOfWeek>")
        );
        // What Exchange can't keep is refused.
        for rule in [
            "FREQ=MONTHLY;BYMONTHDAY=1,15",
            "FREQ=YEARLY;BYWEEKNO=20",
            "FREQ=DAILY;INTERVAL=2;BYDAY=MO",
            "FREQ=HOURLY",
            "RSCALE=HEBREW;FREQ=YEARLY",
            "FREQ=MONTHLY;BYMONTHDAY=-1",
        ] {
            assert!(recurrence_xml(rule, day(2026, 12, 1)).is_err(), "{rule}");
        }
        // A pattern Exchange's schema doesn't have, and nonsense, read as none.
        assert!(rule_of("<t:Recurrence><t:HourlyRecurrence/></t:Recurrence>").is_none());
        assert!(rule_of("<t:Recurrence><t:AbsoluteMonthlyRecurrence><t:DayOfMonth>40</t:DayOfMonth></t:AbsoluteMonthlyRecurrence></t:Recurrence>").is_none());
    }

    #[test]
    fn repeating_tasks_move_on_as_exchange_would() {
        let weekly = ReadState {
            rule: "FREQ=WEEKLY;COUNT=3;BYDAY=TU".into(),
            recurrence_start: day(2026, 12, 1),
            ..Default::default()
        };
        assert_eq!(
            next_due(&weekly, day(2026, 12, 1), 0),
            Some(day(2026, 12, 8))
        );
        assert_eq!(
            next_due(&weekly, day(2026, 12, 8), 0),
            Some(day(2026, 12, 15))
        );
        // The third was the last.
        assert_eq!(next_due(&weekly, day(2026, 12, 15), 0), None);
        let yearly = ReadState {
            rule: "FREQ=YEARLY;INTERVAL=4;BYMONTH=2;BYMONTHDAY=29".into(),
            recurrence_start: day(2028, 2, 29),
            ..Default::default()
        };
        assert_eq!(
            next_due(&yearly, day(2028, 2, 29), 0),
            Some(day(2032, 2, 29))
        );
        // Regenerating: from the day it was done.
        let again = ReadState {
            rule: "FREQ=DAILY;INTERVAL=3".into(),
            regenerate: true,
            ..Default::default()
        };
        let done = chrono::Local
            .from_local_datetime(
                &chrono::NaiveDate::from_ymd_opt(2026, 12, 10)
                    .unwrap()
                    .and_hms_opt(12, 0, 0)
                    .unwrap(),
            )
            .earliest()
            .unwrap()
            .timestamp();
        use chrono::TimeZone as _;
        assert_eq!(
            next_due(&again, day(2026, 12, 1), done),
            Some(day(2026, 12, 13))
        );
    }

    #[test]
    fn changes_send_only_what_changed_of_what_exchange_decides() {
        let read = ReadState {
            status: "InProgress".into(),
            start_date: day(2026, 12, 5),
            reminder: Some(day(2026, 12, 3) + 8 * 3600),
            rule: "FREQ=WEEKLY;BYDAY=TU".into(),
            recurrence_start: day(2026, 12, 1),
            ..Default::default()
        };
        let e = Event {
            uid: "u@picacho".into(),
            summary: "Water <plants> & \u{7}more".into(),
            start: day(2026, 12, 3),
            end: day(2026, 12, 3),
            all_day: true,
            status: "IN-PROCESS".into(),
            recurrence: "FREQ=WEEKLY;BYDAY=TU".into(),
            alarms: vec![-8 * 3600],
            task: true,
            ..Default::default()
        };
        let changes = task_changes(&e, &read).unwrap().concat();
        assert!(
            changes.contains("<t:Subject>Water &lt;plants&gt; &amp; more</t:Subject>"),
            "{changes}"
        );
        // The rule, reminder and status are as read: not sent. The start
        // after the new due date moves to it.
        assert!(!changes.contains("task:Recurrence"));
        assert!(!changes.contains("ReminderDueBy"));
        assert!(!changes.contains("task:Status"));
        assert!(changes.contains(r#"FieldURI="task:StartDate""#));
        assert!(changes.contains("<t:DueDate>2026-12-03T00:00:00Z</t:DueDate>"));
        // An all-day task has no due time; no priority, no link.
        assert!(changes.contains(&format!(
            r#"<t:DeleteItemField><t:ExtendedFieldURI PropertySetId="{PROPERTY_SET}" PropertyName="PicachoDue""#
        )));
        // Done, without its rule: both sent.
        let done = Event {
            completed: true,
            recurrence: String::new(),
            ..e.clone()
        };
        let changes = task_changes(&done, &read).unwrap().concat();
        assert!(changes.contains(r#"<t:DeleteItemField><t:FieldURI FieldURI="task:Recurrence"/>"#));
        assert!(changes.contains("<t:Status>Completed</t:Status>"));
        // To do again after being done: 0% done.
        let reopened = task_changes(
            &e,
            &ReadState {
                status: "Completed".into(),
                ..read.clone()
            },
        )
        .unwrap()
        .concat();
        assert!(
            reopened.find("<t:PercentComplete>0").unwrap()
                < reopened.find("<t:Status>InProgress").unwrap()
        );
        // A repeating task needs a due date.
        let undated = Event {
            start: 0,
            end: 0,
            recurrence: "FREQ=DAILY".into(),
            ..e.clone()
        };
        assert!(task_changes(&undated, &ReadState::default()).is_err());
        assert!(task_xml(&undated, true).is_err());
        // Made: the fields in the schema's order.
        let made = task_xml(&e, true).unwrap();
        let at = |s: &str| made.find(s).unwrap_or_else(|| panic!("{s} in {made}"));
        assert!(at("<t:Subject>") < at("<t:Body"));
        assert!(at("<t:Importance>") < at("<t:ReminderDueBy>"));
        assert!(at("<t:ReminderDueBy>") < at("<t:ReminderIsSet>"));
        assert!(at("<t:ReminderIsSet>") < at("<t:ExtendedProperty>"));
        assert!(at("<t:ExtendedProperty>") < at("<t:DueDate>"));
        assert!(at("<t:DueDate>") < at("<t:Recurrence>"));
        assert!(at("<t:Recurrence>") < at("<t:Status>"));
        assert!(made.contains("u@picacho"));
        assert!(!task_xml(&e, false).unwrap().contains("u@picacho"));
    }

    #[test]
    fn notes_too_long_are_cut_and_kept_whole_at_exchange() {
        let long = "x".repeat(MOST_NOTES + 10);
        let t = parsed(&format!(
            r#"<t:Task><t:ItemId Id="A" ChangeKey="c"/><t:Subject>Long</t:Subject><t:Body BodyType="Text">{long}</t:Body><t:Status>NotStarted</t:Status></t:Task>"#
        ));
        assert_eq!(t.event.description.len(), MOST_NOTES);
        assert!(t.read.notes_cut.is_some());
        let left = task_changes(&t.event, &t.read).unwrap().concat();
        assert!(!left.contains("item:Body"));
        let changed = Event {
            description: "short".into(),
            ..t.event.clone()
        };
        assert!(
            task_changes(&changed, &t.read)
                .unwrap()
                .concat()
                .contains("item:Body")
        );
    }

    #[test]
    fn kept_state_comes_back_and_goes() {
        let read = ReadState {
            status: "NotStarted".into(),
            rule: "FREQ=DAILY".into(),
            ..Default::default()
        };
        let kept = format!("X-OTHER:1\r\n{}", read.to_kept());
        assert_eq!(ReadState::from_kept(&kept), Some(read));
        assert_eq!(without_state(&kept), "X-OTHER:1\r\n");
        assert_eq!(ReadState::from_kept("X-PICACHO-EWS:!!!"), None);
        assert_eq!(ReadState::from_kept(""), None);
    }
}
