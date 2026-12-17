//! Series of events, tasks and journal entries
//! (draft-ietf-calext-icalendar-series-03): a series master (SRULE, SDATE,
//! SXDATE, LAST-SERIES-ID, SERIES-UID) and members made from it ahead of
//! time, each a component of its own with its own UID, a SERIES-ID (the
//! start the pattern gave it) and RELATED-TO;RELTYPE=SERIES-MASTER naming
//! the master.
//!
//! Members are ordinary components: apps that don't know series show them
//! as such, and Picacho does too. What this module adds is reading which
//! component is a master or a member, and making the next members
//! (`next_members`, `member_text`) and the master's new LAST-SERIES-ID
//! (`with_last_series_id`), so a client can extend a series as §8.2 has
//! one do. A master whose start or rule is changed is split (§5.1,
//! `split_kept`): its SRULE ends at the last member made and says
//! SPLIT=YES, and no more members are made from it.
use super::{Event, occurrences, param, parse_duration, parse_time, split_line, unfold};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};

/// The most members a series has ahead of now (a system limit, §8.2):
/// LOOKAHEAD-COUNT may ask fewer, never more.
pub const MAX_AHEAD_MEMBERS: usize = 26;
/// How far ahead members are made without LOOKAHEAD-PERIOD, and the
/// furthest with it.
pub const DEFAULT_AHEAD: i64 = 90 * 86_400;
pub const MAX_AHEAD: i64 = 400 * 86_400;
/// Members whose start passed more than this long ago aren't made: a
/// series nobody extended for a while picks up from now.
const PAST_GRACE: i64 = 86_400;
/// The most SDATE and SXDATE values read of a master.
const MAX_DATES: usize = 1000;
/// The longest SRULE and UID kept.
const MAX_TEXT: usize = 1024;

/// A series master, as its own properties say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Series {
    /// VEVENT, VTODO or VJOURNAL.
    pub kind: String,
    /// The master's UID, which members name (RELATED-TO).
    pub uid: String,
    /// SERIES-UID: the whole series', the same in every member.
    pub series_uid: String,
    /// The master's DTSTART, as `parse_time` reads it, and how it's
    /// written (a date, its zone, UTC).
    pub start: i64,
    pub all_day: bool,
    pub tzid: String,
    pub utc: bool,
    /// SRULE's value (an RRULE), empty where only SDATEs give times.
    pub rule: String,
    /// SRULE;SPLIT=YES: no more members are made from it.
    pub split: bool,
    /// LOOKAHEAD-COUNT and LOOKAHEAD-PERIOD (seconds).
    pub lookahead_count: Option<usize>,
    pub lookahead_period: Option<i64>,
    /// SDATE and SXDATE times.
    pub dates: Vec<i64>,
    pub excluded: Vec<i64>,
    /// LAST-SERIES-ID: the last member's start made so far.
    pub last: Option<i64>,
}

/// A series member: the master it was made from and its SERIES-ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Member {
    pub master: String,
    pub id: i64,
}

/// A component's own property lines (unfolded), whether `text` is the
/// component with its BEGIN and END or just its lines (`Event::kept`).
fn own_lines(text: &str) -> Vec<String> {
    let lines = unfold(text);
    let wrapped = lines
        .first()
        .is_some_and(|l| l.to_ascii_uppercase().starts_with("BEGIN:"));
    let base = usize::from(wrapped);
    let mut depth = 0usize;
    let mut out = Vec::new();
    for line in lines {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
        } else if depth == base {
            out.push(line);
        }
    }
    out
}

/// The first VEVENT, VTODO or VJOURNAL of an iCalendar object that isn't
/// a changed occurrence (RECURRENCE-ID), BEGIN and END included.
pub fn first_component(text: &str) -> Option<String> {
    let lines = unfold(text);
    let (from, to) = first_component_at(&lines)?;
    Some(lines[from..=to].join("\r\n") + "\r\n")
}

/// Where `first_component`'s lines are among `lines`: its BEGIN and END.
fn first_component_at(lines: &[String]) -> Option<(usize, usize)> {
    let mut start = None;
    let mut depth = 0usize;
    let mut occurrence = false;
    for (i, line) in lines.iter().enumerate() {
        let upper = line.to_ascii_uppercase();
        match start {
            None if matches!(
                upper.trim_end(),
                "BEGIN:VEVENT" | "BEGIN:VTODO" | "BEGIN:VJOURNAL"
            ) =>
            {
                start = Some(i);
                depth = 0;
                occurrence = false;
            }
            None => {}
            Some(first) => {
                if upper.starts_with("BEGIN:") {
                    depth += 1;
                } else if upper.starts_with("END:") && depth > 0 {
                    depth -= 1;
                } else if upper.starts_with("END:") {
                    if !occurrence {
                        return Some((first, i));
                    }
                    start = None;
                } else if depth == 0 && upper.starts_with("RECURRENCE-ID") {
                    occurrence = true;
                }
            }
        }
    }
    None
}

/// Times of a list property (SDATE, SXDATE) as `parse_time` reads them;
/// a PERIOD's start.
fn times(value: &str, params: &[(String, String)], into: &mut Vec<i64>) {
    let plain: Vec<(String, String)> = params
        .iter()
        .filter(|(k, v)| k != "VALUE" || v.eq_ignore_ascii_case("DATE"))
        .cloned()
        .collect();
    for v in value.split(',') {
        if into.len() >= MAX_DATES {
            return;
        }
        let v = v.split('/').next().unwrap_or(v);
        if let Some((t, _)) = parse_time(v, &plain) {
            into.push(t);
        }
    }
}

/// The series master `text` is (a component, or its lines), if it is one:
/// it has an SRULE or SDATE (§5.2).
pub fn master_in(text: &str) -> Option<Series> {
    let lines = unfold(text);
    let kind = lines
        .first()
        .and_then(|l| {
            l.to_ascii_uppercase()
                .strip_prefix("BEGIN:")
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "VEVENT".to_owned());
    let mut s = Series {
        kind,
        ..Default::default()
    };
    let mut master = false;
    for line in own_lines(text) {
        let Some((name, params, value)) = split_line(&line) else {
            continue;
        };
        match name.as_str() {
            "UID" => s.uid = value.trim().chars().take(MAX_TEXT).collect(),
            "SERIES-UID" => s.series_uid = value.trim().chars().take(MAX_TEXT).collect(),
            "DTSTART" => {
                if let Some((t, date)) = parse_time(&value, &params) {
                    s.start = t;
                    s.all_day = date;
                    s.tzid = super::zone_name(&params).unwrap_or_default();
                    s.utc = value.trim().ends_with('Z');
                }
            }
            "SRULE" if value.trim().len() <= MAX_TEXT => {
                master = true;
                s.rule = value.trim().to_owned();
                s.split = param(&params, "SPLIT").is_some_and(|v| v.eq_ignore_ascii_case("YES"));
                s.lookahead_count = param(&params, "LOOKAHEAD-COUNT").and_then(|v| v.parse().ok());
                s.lookahead_period = param(&params, "LOOKAHEAD-PERIOD")
                    .and_then(parse_duration)
                    .filter(|d| *d > 0);
            }
            "SDATE" => {
                master = true;
                times(&value, &params, &mut s.dates);
            }
            "SXDATE" => times(&value, &params, &mut s.excluded),
            "LAST-SERIES-ID" => s.last = parse_time(&value, &params).map(|(t, _)| t),
            _ => {}
        }
    }
    master.then_some(s)
}

/// The series member `text` is (a component, or its lines), if it is
/// one: a SERIES-ID and RELATED-TO;RELTYPE=SERIES-MASTER (§5.3).
pub fn member_in(text: &str) -> Option<Member> {
    let mut id = None;
    let mut master = None;
    for line in own_lines(text) {
        let Some((name, params, value)) = split_line(&line) else {
            continue;
        };
        match name.as_str() {
            "SERIES-ID" => id = parse_time(&value, &params).map(|(t, _)| t),
            "RELATED-TO"
                if param(&params, "RELTYPE")
                    .is_some_and(|r| r.eq_ignore_ascii_case("SERIES-MASTER")) =>
            {
                master = Some(value.trim().to_owned());
            }
            _ => {}
        }
    }
    Some(Member {
        master: master.filter(|m| !m.is_empty())?,
        id: id?,
    })
}

impl Event {
    /// The series it's the master of (draft-ietf-calext-icalendar-series),
    /// from its source as read, else what's kept of it.
    pub fn series(&self) -> Option<Series> {
        if self.source.is_empty() {
            master_in(&self.kept)
        } else {
            master_in(&self.source)
        }
    }
    /// The series it's a member of: its master's UID and its SERIES-ID.
    pub fn series_member(&self) -> Option<Member> {
        member_in(&self.kept)
    }
}

/// The members to make of `series` at `now` (their SERIES-IDs, in
/// order), `existing` being those already made (their SERIES-IDs, found
/// by their RELATED-TO): the rule's times and SDATEs after LAST-SERIES-ID
/// (else the master's start, itself the first member), none left out by
/// SXDATE, none made already, none passed, as far ahead as LOOKAHEAD-PERIOD
/// (else `DEFAULT_AHEAD`, at most `MAX_AHEAD`) and as many ahead of now as
/// LOOKAHEAD-COUNT (at most `MAX_AHEAD_MEMBERS`). Nothing for a split one.
pub fn next_members(series: &Series, existing: &[i64], now: i64) -> Vec<i64> {
    if series.split || series.start == 0 {
        return Vec::new();
    }
    let after = series.last.unwrap_or(series.start).max(series.start);
    let ahead = series
        .lookahead_period
        .unwrap_or(DEFAULT_AHEAD)
        .clamp(0, MAX_AHEAD);
    let end = now.saturating_add(ahead);
    if end <= after {
        return Vec::new();
    }
    let mut at: Vec<i64> = Vec::new();
    if !series.rule.is_empty() {
        let probe = Event {
            start: series.start,
            end: series.start,
            all_day: series.all_day,
            tzid: series.tzid.clone(),
            utc: series.utc,
            floating: !series.all_day && !series.utc && series.tzid.is_empty(),
            recurrence: series.rule.clone(),
            ..Default::default()
        };
        at.extend(
            occurrences(&probe, &[], after.saturating_add(1), end.saturating_add(1))
                .into_iter()
                .map(|o| o.start),
        );
    }
    at.extend(series.dates.iter().copied());
    at.retain(|t| {
        *t > after
            && *t <= end
            && *t != series.start
            && *t >= now - PAST_GRACE
            && !series.excluded.contains(t)
    });
    at.sort_unstable();
    at.dedup();
    let most = series
        .lookahead_count
        .unwrap_or(MAX_AHEAD_MEMBERS)
        .min(MAX_AHEAD_MEMBERS);
    let mut ahead_now = existing.iter().filter(|t| **t >= now).count();
    let mut out = Vec::new();
    for t in at {
        if existing.contains(&t) {
            continue;
        }
        // Only those ahead of now count toward the lookahead.
        if t >= now {
            if ahead_now >= most {
                break;
            }
            ahead_now += 1;
        }
        out.push(t);
    }
    out
}

/// A time's wall clock as a property of the master's writes it
/// (`params` and `value`): a date, UTC, in its zone, or floating.
fn naive_like(params: &[(String, String)], value: &str, t: i64) -> NaiveDateTime {
    let at = DateTime::from_timestamp(t, 0).unwrap_or_default();
    let value = value.trim();
    if is_date(params, value) || value.ends_with('Z') {
        return at.naive_utc();
    }
    match super::zone_name(params).and_then(|z| z.parse::<chrono_tz::Tz>().ok()) {
        Some(zone) => at.with_timezone(&zone).naive_local(),
        None if param(params, "TZID").is_some() => {
            // A zone the calendar defines itself: moved by as much as the
            // time moved from the value's own.
            let written = parse_time(value, params).map_or(t, |(w, _)| w);
            naive(value).unwrap_or_default() + chrono::Duration::seconds(t - written)
        }
        None => at.with_timezone(&chrono::Local).naive_local(),
    }
}

fn is_date(params: &[(String, String)], value: &str) -> bool {
    param(params, "VALUE").is_some_and(|v| v.eq_ignore_ascii_case("DATE"))
        || value.trim().len() == 8
}

/// A DATE or DATE-TIME value's wall clock (a date at midnight).
fn naive(value: &str) -> Option<NaiveDateTime> {
    let value = value.trim().trim_end_matches('Z');
    if value.len() == 8 {
        return NaiveDate::parse_from_str(value, "%Y%m%d")
            .ok()?
            .and_hms_opt(0, 0, 0);
    }
    NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S").ok()
}

/// `at` written as `value` is (a date, a time, with its Z).
fn written(value: &str, params: &[(String, String)], at: NaiveDateTime) -> String {
    if is_date(params, value) {
        at.format("%Y%m%d").to_string()
    } else if value.trim().ends_with('Z') {
        at.format("%Y%m%dT%H%M%SZ").to_string()
    } else {
        at.format("%Y%m%dT%H%M%S").to_string()
    }
}

/// A property's line with a new value, its name and parameters as they were.
fn with_value(line: &str, value: &str) -> String {
    match super::quote_aware_colon(line) {
        Some(colon) => format!("{}:{value}", &line[..colon]),
        None => line.to_owned(),
    }
}

/// What a master says that a member doesn't: the pattern, the master's own
/// identity and history, and its link to an earlier master.
fn master_only(name: &str, params: &[(String, String)]) -> bool {
    matches!(
        name,
        "UID"
            | "DTSTAMP"
            | "CREATED"
            | "LAST-MODIFIED"
            | "SEQUENCE"
            | "SRULE"
            | "SDATE"
            | "SXDATE"
            | "LAST-SERIES-ID"
            | "SERIES-ID"
            | "RRULE"
            | "RDATE"
            | "EXDATE"
            | "EXRULE"
            | "RECURRENCE-ID"
    ) || (name == "RELATED-TO"
        && param(params, "RELTYPE").is_some_and(|r| r.eq_ignore_ascii_case("SERIES-MASTER")))
}

/// The member of the master `component` (its text, BEGIN to END) that
/// starts at `at` (its SERIES-ID), with UID `uid`, written at `now`: the
/// master's properties and sub-components but its pattern and identity,
/// its start moved there (on the wall clock, so a member keeps the local
/// time across daylight saving changes) and its end or due date with it,
/// a SERIES-ID written as its DTSTART is, and RELATED-TO naming the master.
pub fn member_text(component: &str, series: &Series, at: i64, uid: &str, now: i64) -> String {
    let lines = unfold(component);
    // How far the wall clock moves: from the master's start to the member's.
    let mut shift = chrono::Duration::zero();
    let mut start_line = None;
    for line in own_lines(component) {
        if let Some((name, params, value)) = split_line(&line)
            && name == "DTSTART"
            && let Some(from) = naive(&value)
        {
            shift = naive_like(&params, &value, at) - from;
            start_line = Some((params, value));
            break;
        }
    }
    let uid: String = uid.chars().filter(|c| !c.is_control()).collect();
    let stamp = DateTime::from_timestamp(now, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string();
    let mut out = Vec::new();
    let mut depth = 0usize;
    for line in &lines {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
            out.push(line.clone());
            if depth == 1 {
                out.push(format!("UID:{uid}"));
                out.push(format!("DTSTAMP:{stamp}"));
                out.push("SEQUENCE:0".to_owned());
                if let Some((params, value)) = &start_line {
                    let id = written(value, params, naive_like(params, value, at));
                    let head = line_head("SERIES-ID", params);
                    out.push(format!("{head}:{id}"));
                }
                out.push(format!(
                    "RELATED-TO;RELTYPE=SERIES-MASTER:{}",
                    series.uid.replace(['\r', '\n'], "")
                ));
            }
            continue;
        }
        if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
            out.push(line.clone());
            continue;
        }
        if depth != 1 {
            out.push(line.clone());
            continue;
        }
        let Some((name, params, value)) = split_line(line) else {
            out.push(line.clone());
            continue;
        };
        if master_only(&name, &params) {
            continue;
        }
        if matches!(name.as_str(), "DTSTART" | "DTEND" | "DUE")
            && let Some(was) = naive(&value)
        {
            out.push(with_value(line, &written(&value, &params, was + shift)));
            continue;
        }
        out.push(line.clone());
    }
    out.iter().map(|l| super::fold(l)).collect()
}

/// A property's name and parameters as written: `NAME;TZID=…;VALUE=DATE`.
fn line_head(name: &str, params: &[(String, String)]) -> String {
    let mut head = name.to_owned();
    for (k, v) in params {
        if k == "TZID" || k == "VALUE" {
            let quoted = v.contains([':', ';', ',']);
            if quoted {
                head.push_str(&format!(";{k}=\"{v}\""));
            } else {
                head.push_str(&format!(";{k}={v}"));
            }
        }
    }
    head
}

/// A property `name` for time `at`, written as a component's DTSTART
/// (`params`, `value`) is: the same zone and parameters, a date or a time.
pub fn property_like(name: &str, params: &[(String, String)], value: &str, at: i64) -> String {
    format!(
        "{}:{}",
        line_head(name, params),
        written(value, params, naive_like(params, value, at))
    )
}

/// `text` (an iCalendar object) with its first component (as
/// `first_component` finds it) replaced by `component`.
pub fn replace_first_component(text: &str, component: &str) -> String {
    let lines = unfold(text);
    let Some((from, to)) = first_component_at(&lines) else {
        return text.to_owned();
    };
    let mut out: Vec<String> = lines[..from].to_vec();
    out.extend(unfold(component));
    out.extend(lines[to + 1..].iter().cloned());
    out.iter().map(|l| super::fold(l)).collect()
}

/// The master `component` with LAST-SERIES-ID set to `at`, written as its
/// DTSTART is (§8.7), and its DTSTAMP and LAST-MODIFIED those of `now`.
pub fn with_last_series_id(component: &str, at: i64, now: i64) -> String {
    let stamp = DateTime::from_timestamp(now, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string();
    let lines = unfold(component);
    let start = own_lines(component).into_iter().find_map(|l| {
        split_line(&l)
            .filter(|(n, ..)| n == "DTSTART")
            .map(|(_, p, v)| (p, v))
    });
    let mut out = Vec::new();
    let mut depth = 0usize;
    for line in &lines {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            if depth == 1 {
                if let Some((params, value)) = &start {
                    let head = line_head("LAST-SERIES-ID", params);
                    out.push(format!(
                        "{head}:{}",
                        written(value, params, naive_like(params, value, at))
                    ));
                }
                out.push(format!("DTSTAMP:{stamp}"));
                out.push(format!("LAST-MODIFIED:{stamp}"));
            }
            depth = depth.saturating_sub(1);
        } else if depth == 1
            && split_line(line).is_some_and(|(n, ..)| {
                matches!(n.as_str(), "LAST-SERIES-ID" | "DTSTAMP" | "LAST-MODIFIED")
            })
        {
            continue;
        }
        out.push(line.clone());
    }
    out.iter().map(|l| super::fold(l)).collect()
}

/// `kept` (a master's lines Picacho doesn't edit) with its series split
/// (§5.1), for a master whose start was changed: its SRULE says SPLIT=YES
/// and ends (UNTIL) at the last member made, else at its start, so no
/// member is made from it again. Other lines are as they were.
pub fn split_kept(kept: &str, series: &Series) -> String {
    let until = series.last.unwrap_or(series.start);
    let until = DateTime::from_timestamp(until, 0)
        .unwrap_or_default()
        .with_timezone(&Utc);
    let until = if series.all_day {
        until.format("%Y%m%d").to_string()
    } else {
        until.format("%Y%m%dT%H%M%SZ").to_string()
    };
    let mut depth = 0usize;
    let mut out = String::with_capacity(kept.len() + 32);
    for line in kept.split("\r\n").filter(|l| !l.is_empty()) {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
        } else if depth == 0
            && let Some((name, params, value)) = split_line(line)
            && name == "SRULE"
        {
            let rule: Vec<&str> = value
                .trim()
                .split(';')
                .filter(|p| {
                    let k = p.split('=').next().unwrap_or("").trim();
                    !k.eq_ignore_ascii_case("UNTIL") && !k.eq_ignore_ascii_case("COUNT")
                })
                .collect();
            let mut head = "SRULE;SPLIT=YES".to_owned();
            for (k, v) in params.iter().filter(|(k, _)| k != "SPLIT") {
                // LOOKAHEAD-PERIOD is a quoted duration (§7.3).
                if k == "LOOKAHEAD-PERIOD" {
                    head.push_str(&format!(";{k}=\"{v}\""));
                } else {
                    head.push_str(&format!(";{k}={v}"));
                }
            }
            out.push_str(&format!("{head}:{};UNTIL={until}\r\n", rule.join(";")));
            continue;
        }
        out.push_str(line);
        out.push_str("\r\n");
    }
    out
}

/// A member's UID, the same wherever it's worked out (the window and the
/// background monitor both extend series): made from the master's and
/// the member's start, so the second to try finds it there already.
pub fn member_uid(master_uid: &str, at: i64) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(format!("{master_uid}\n{at}").as_bytes());
    let hex: String = hash.iter().take(16).map(|b| format!("{b:02x}")).collect();
    format!("{hex}{MEMBER_UID_SUFFIX}")
}

/// How the UIDs of members Picacho makes end.
pub const MEMBER_UID_SUFFIX: &str = "-series@picacho";

#[cfg(test)]
#[path = "series_tests.rs"]
mod tests;
