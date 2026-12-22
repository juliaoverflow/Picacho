//! Notes kept on a CalDAV server as journal entries (VJOURNAL, RFC 5545
//! §3.6.3): finding the calendars that take them, reading a calendar's
//! entries (only what changed since the last read, where the server can
//! say), writing one (conditionally on the version read, so another app's
//! change is never overwritten unseen), removing one, and making a
//! calendar for notes alone.
//!
//! An entry is written back with everything other apps put in it (their
//! own properties, attachments, a time zone) kept as it was: only the
//! properties Picacho edits are replaced.
use super::{Calendar, Server, client, data_type_of, query_for, refuses_name};
use crate::sync::{dav, ical, jcal};
use anyhow::{Context, Result, bail, ensure};

/// The largest entry read, in octets of iCalendar: a note is text, and a
/// larger resource (one carrying inline attachments) isn't worth parsing.
pub const MAX_RESOURCE: usize = 1024 * 1024;
/// The longest text kept of one property (in octets), cut at a character.
const MAX_TEXT: usize = 512 * 1024;
/// The most categories kept of an entry.
const MAX_CATEGORIES: usize = 64;
/// The most entries read of one calendar.
pub const MAX_ENTRIES: usize = 10_000;

/// The query for every journal entry of a calendar.
const QUERY: &str = "<?xml version=\"1.0\"?><c:calendar-query xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:prop><d:getetag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name=\"VCALENDAR\"><c:comp-filter name=\"VJOURNAL\"/></c:comp-filter></c:filter></c:calendar-query>";

/// The properties of an entry Picacho writes itself: replaced when it's
/// saved, the rest kept as read.
const OWN: &[&str] = &[
    "SUMMARY",
    "DESCRIPTION",
    "CATEGORIES",
    "URL",
    "LAST-MODIFIED",
    "DTSTAMP",
    "SEQUENCE",
];

/// A journal entry: a note.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Journal {
    pub uid: String,
    /// Its title (SUMMARY).
    #[serde(default)]
    pub summary: String,
    /// Its text (DESCRIPTION; several are joined by a blank line).
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    /// Where there's more about it: an email's `mid:` link.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub url: String,
    /// When it was made and last changed (Unix seconds; 0: not said).
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub modified: i64,
    /// The day it's about (DTSTART), 0 where it has none.
    #[serde(default)]
    pub date: i64,
    #[serde(default)]
    pub sequence: u32,
    /// The entry as last read from (or written to) the server, iCalendar
    /// text: what other apps put in it is written back from here.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

/// `text` no longer than `most` octets, cut at a character.
fn bounded(mut text: String, most: usize) -> String {
    if text.len() > most {
        let mut at = most;
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        text.truncate(at);
    }
    text
}

/// The first journal entry of iCalendar `text` that isn't a changed
/// occurrence of a repeating one (RECURRENCE-ID), if any.
pub fn parse(text: &str) -> Option<Journal> {
    if text.len() > MAX_RESOURCE {
        return None;
    }
    let lines = ical::unfold(text);
    let mut depth = 0usize;
    let mut inside = false;
    let mut current = Journal::default();
    let mut descriptions: Vec<String> = Vec::new();
    let mut occurrence = false;
    for line in &lines {
        let Some((name, params, value)) = ical::split_line(line) else {
            continue;
        };
        if name == "BEGIN" {
            if inside {
                depth += 1;
            } else if value.trim().eq_ignore_ascii_case("VJOURNAL") {
                inside = true;
                depth = 0;
                current = Journal::default();
                descriptions.clear();
                occurrence = false;
            }
            continue;
        }
        if name == "END" {
            if inside && depth > 0 {
                depth -= 1;
            } else if inside && value.trim().eq_ignore_ascii_case("VJOURNAL") {
                inside = false;
                if !occurrence && !current.uid.trim().is_empty() {
                    current.description = bounded(descriptions.join("\n\n"), MAX_TEXT);
                    current.source = text.to_owned();
                    return Some(current);
                }
            }
            continue;
        }
        // Properties of components inside the entry aren't its own.
        if !inside || depth > 0 {
            continue;
        }
        match name.as_str() {
            "UID" => current.uid = bounded(value.trim().to_owned(), 1024),
            "SUMMARY" => current.summary = bounded(ical::unescape(&value), MAX_TEXT),
            "DESCRIPTION" if descriptions.len() < 64 => {
                descriptions.push(bounded(ical::unescape(&value), MAX_TEXT))
            }
            "CATEGORIES" => {
                for c in ical::text_list(&value) {
                    let c = c.trim();
                    if !c.is_empty()
                        && current.categories.len() < MAX_CATEGORIES
                        && !current.categories.iter().any(|x| x.eq_ignore_ascii_case(c))
                    {
                        current.categories.push(bounded(c.to_owned(), 256));
                    }
                }
            }
            "URL" => current.url = bounded(value.trim().to_owned(), 4096),
            "CREATED" => current.created = ical::parse_time(&value, &params).map_or(0, |(t, _)| t),
            "LAST-MODIFIED" => {
                current.modified = ical::parse_time(&value, &params).map_or(0, |(t, _)| t)
            }
            "DTSTART" => current.date = ical::parse_time(&value, &params).map_or(0, |(t, _)| t),
            "SEQUENCE" => current.sequence = value.trim().parse().unwrap_or(0),
            "RECURRENCE-ID" => occurrence = true,
            _ => {}
        }
    }
    None
}

/// The most entries of a repeating note listed at once.
pub const MAX_OCCURRENCES: usize = 400;

/// One entry of a repeating journal entry (RRULE, RDATE): when it is (its
/// RECURRENCE-ID), and its title and text, its own where it was changed
/// on its own (an override), else the series'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Occurrence {
    pub at: i64,
    /// The series' DTSTART is a date.
    pub all_day: bool,
    pub summary: String,
    pub description: String,
    pub changed: bool,
}

/// The entry's series and its changed occurrences, read as events (a
/// VJOURNAL repeats as a VEVENT does, RFC 5545 §3.8.5), where it repeats.
fn series_of(source: &str) -> Option<(ical::Event, Vec<ical::Event>)> {
    if source.len() > MAX_RESOURCE {
        return None;
    }
    let mut lines = Vec::new();
    let mut other = 0usize;
    for line in ical::unfold(source) {
        let upper = line.trim_end().to_ascii_uppercase();
        // Only the entries: other components in it aren't its occurrences.
        if matches!(upper.as_str(), "BEGIN:VEVENT" | "BEGIN:VTODO") {
            other += 1;
        }
        if other > 0 {
            if matches!(upper.as_str(), "END:VEVENT" | "END:VTODO") {
                other -= 1;
            }
            continue;
        }
        lines.push(match upper.as_str() {
            "BEGIN:VJOURNAL" => "BEGIN:VEVENT".to_owned(),
            "END:VJOURNAL" => "END:VEVENT".to_owned(),
            _ => line,
        });
    }
    let mut events = ical::parse(&lines.join("\r\n")).events;
    let at = events.iter().position(|e| e.recurrence_id.is_none())?;
    let series = events.remove(at);
    if series.recurrence.trim().is_empty() && series.rdates.is_empty() {
        return None;
    }
    let overrides = events
        .into_iter()
        .filter(|e| e.uid == series.uid && e.recurrence_id.is_some())
        .collect();
    Some((series, overrides))
}

/// Whether entry `j` repeats, and by what rule (its RRULE, empty where
/// only RDATEs give its times).
pub fn repeat_rule(j: &Journal) -> Option<String> {
    series_of(&j.source).map(|(s, _)| s.recurrence)
}

/// The entries of repeating entry `j` from `from` to `to`, oldest first,
/// at most `MAX_OCCURRENCES` (the latest kept); none for one that doesn't
/// repeat.
pub fn occurrences(j: &Journal, from: i64, to: i64) -> Vec<Occurrence> {
    let Some((series, overrides)) = series_of(&j.source) else {
        return Vec::new();
    };
    let mut out: Vec<Occurrence> = ical::occurrences(&series, &overrides, from, to)
        .into_iter()
        .filter_map(|o| {
            let at = o.recurrence_id?;
            let changed = overrides.iter().find(|c| c.recurrence_id == Some(at));
            Some(match changed {
                Some(c) => Occurrence {
                    at,
                    all_day: series.all_day,
                    summary: bounded(c.summary.clone(), MAX_TEXT),
                    description: bounded(c.description.clone(), MAX_TEXT),
                    changed: true,
                },
                None => Occurrence {
                    at,
                    all_day: series.all_day,
                    summary: j.summary.clone(),
                    description: j.description.clone(),
                    changed: false,
                },
            })
        })
        .collect();
    out.sort_by_key(|o| o.at);
    if out.len() > MAX_OCCURRENCES {
        out.drain(..out.len() - MAX_OCCURRENCES);
    }
    out
}

/// Entry `j` with its occurrence `at` (a RECURRENCE-ID of it) given its
/// own title and text, written at `now`: the override already there for
/// it changed, else one added (its RECURRENCE-ID and DTSTART written as
/// the series' DTSTART is). Everything else of its source stays.
pub fn with_occurrence(
    j: &Journal,
    at: i64,
    summary: &str,
    description: &str,
    now: i64,
) -> Result<Journal> {
    ensure!(
        series_of(&j.source).is_some(),
        t!("sync-caldav-journal-not-repeating")
    );
    let lines = ical::unfold(&j.source);
    let mut start: Option<(Vec<(String, String)>, String)> = None;
    // Each entry's lines: where it begins and ends, its RECURRENCE-ID.
    let mut entries: Vec<(usize, usize, Option<i64>)> = Vec::new();
    let mut inside: Option<(usize, Option<i64>)> = None;
    let mut depth = 0usize;
    for (i, line) in lines.iter().enumerate() {
        let upper = line.trim_end().to_ascii_uppercase();
        match inside.as_mut() {
            None if upper == "BEGIN:VJOURNAL" => {
                inside = Some((i, None));
                depth = 0;
            }
            None => {}
            Some(_) if upper.starts_with("BEGIN:") => depth += 1,
            Some(_) if upper.starts_with("END:") && depth > 0 => depth -= 1,
            Some((first, id)) if upper == "END:VJOURNAL" => {
                entries.push((*first, i, *id));
                inside = None;
            }
            Some((_, id)) if depth == 0 => {
                if let Some((name, params, value)) = ical::split_line(line) {
                    match name.as_str() {
                        "RECURRENCE-ID" => {
                            *id = ical::parse_time(&value, &params).map(|(t, _)| t);
                        }
                        "DTSTART" if start.is_none() => start = Some((params, value)),
                        _ => {}
                    }
                }
            }
            Some(_) => {}
        }
    }
    let (params, value) = start.with_context(|| t!("sync-caldav-journal-not-repeating"))?;
    let own = |out: &mut Vec<String>| {
        out.push(format!("DTSTAMP:{}", stamp(now)));
        out.push(format!("LAST-MODIFIED:{}", stamp(now)));
        if !summary.trim().is_empty() {
            out.push(format!("SUMMARY:{}", ical::escape(summary.trim())));
        }
        if !description.is_empty() {
            out.push(format!("DESCRIPTION:{}", ical::escape(description)));
        }
    };
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 8);
    match entries.iter().find(|(_, _, id)| *id == Some(at)) {
        Some(&(first, last, _)) => {
            let mut depth = 0usize;
            for (i, line) in lines.iter().enumerate() {
                if i > first && i < last {
                    let upper = line.to_ascii_uppercase();
                    if upper.starts_with("BEGIN:") {
                        depth += 1;
                    } else if upper.starts_with("END:") {
                        depth = depth.saturating_sub(1);
                    } else if depth == 0
                        && ical::split_line(line).is_some_and(|(n, ..)| {
                            matches!(
                                n.as_str(),
                                "DTSTAMP" | "LAST-MODIFIED" | "SUMMARY" | "DESCRIPTION"
                            )
                        })
                    {
                        continue;
                    }
                }
                if i == last {
                    own(&mut out);
                }
                out.push(line.clone());
            }
        }
        None => {
            // After the last entry, so it stays inside the VCALENDAR.
            let after = entries.last().map_or(lines.len(), |(_, last, _)| last + 1);
            out.extend(lines[..after].iter().cloned());
            out.push("BEGIN:VJOURNAL".to_owned());
            out.push(format!("UID:{}", clean_uid(&j.uid)));
            out.push(ical::series::property_like(
                "RECURRENCE-ID",
                &params,
                &value,
                at,
            ));
            out.push(ical::series::property_like("DTSTART", &params, &value, at));
            out.push(format!("SEQUENCE:{}", j.sequence));
            own(&mut out);
            out.push("END:VJOURNAL".to_owned());
            out.extend(lines[after..].iter().cloned());
        }
    }
    Ok(Journal {
        source: out.iter().map(|l| ical::fold(l)).collect(),
        modified: now.max(j.modified + 1),
        ..j.clone()
    })
}

fn stamp(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// A UID as it may be written: one line, no characters that would end it.
fn clean_uid(uid: &str) -> String {
    uid.chars()
        .filter(|c| !c.is_control())
        .take(255)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The properties Picacho writes of `j`, as content lines (unfolded).
fn own_lines(j: &Journal, now: i64) -> Vec<String> {
    let mut lines = vec![
        format!("DTSTAMP:{}", stamp(now)),
        format!(
            "LAST-MODIFIED:{}",
            stamp(if j.modified > 0 { j.modified } else { now })
        ),
        format!("SEQUENCE:{}", j.sequence),
    ];
    if !j.summary.trim().is_empty() {
        lines.push(format!("SUMMARY:{}", ical::escape(j.summary.trim())));
    }
    if !j.description.is_empty() {
        lines.push(format!("DESCRIPTION:{}", ical::escape(&j.description)));
    }
    let categories: Vec<String> = j
        .categories
        .iter()
        .map(|c| c.trim())
        .filter(|c| !c.is_empty())
        .map(ical::escape)
        .collect();
    if !categories.is_empty() {
        lines.push(format!("CATEGORIES:{}", categories.join(",")));
    }
    let url = j.url.trim();
    if !url.is_empty() && !url.chars().any(char::is_control) {
        lines.push(format!("URL:{url}"));
    }
    lines
}

/// The iCalendar text of entry `j`, written at `now`: everything else of
/// its source (other apps' properties, time zones, changed occurrences)
/// as it was, where it has one.
pub fn to_text(j: &Journal, now: i64) -> String {
    let uid = clean_uid(&j.uid);
    let mut out = String::new();
    if j.source.trim().is_empty() {
        out.push_str("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Pinal Technologies//Picacho//EN\r\nBEGIN:VJOURNAL\r\n");
        out.push_str(&ical::fold(&format!("UID:{uid}")));
        let created = if j.created > 0 { j.created } else { now };
        out.push_str(&ical::fold(&format!("CREATED:{}", stamp(created))));
        // The day it's about: journal apps list entries by it.
        let day = if j.date > 0 { j.date } else { created };
        let date = chrono::DateTime::from_timestamp(day, 0)
            .unwrap_or_default()
            .format("%Y%m%d")
            .to_string();
        out.push_str(&format!("DTSTART;VALUE=DATE:{date}\r\n"));
        for line in own_lines(j, now) {
            out.push_str(&ical::fold(&line));
        }
        out.push_str("END:VJOURNAL\r\nEND:VCALENDAR\r\n");
        return out;
    }
    // The source, the entry's own properties replaced.
    let lines = ical::unfold(&j.source);
    let mut inside = false;
    let mut depth = 0usize;
    // Where each entry starts, to tell the one written (no RECURRENCE-ID).
    let mut entry_lines: Vec<(usize, usize, bool)> = Vec::new();
    let mut start = 0;
    let mut occurrence = false;
    for (i, line) in lines.iter().enumerate() {
        let upper = line.to_ascii_uppercase();
        if !inside && upper.trim_end() == "BEGIN:VJOURNAL" {
            inside = true;
            depth = 0;
            start = i;
            occurrence = false;
        } else if inside && upper.starts_with("BEGIN:") {
            depth += 1;
        } else if inside && depth > 0 && upper.starts_with("END:") {
            depth -= 1;
        } else if inside && upper.trim_end() == "END:VJOURNAL" {
            inside = false;
            entry_lines.push((start, i, occurrence));
        } else if inside && depth == 0 && upper.starts_with("RECURRENCE-ID") {
            occurrence = true;
        }
    }
    let master = entry_lines.iter().find(|(_, _, o)| !o).copied();
    let Some((master_start, master_end, _)) = master else {
        // No entry to change in it: written anew.
        return to_text(
            &Journal {
                source: String::new(),
                ..j.clone()
            },
            now,
        );
    };
    let mut depth = 0usize;
    for (i, line) in lines.iter().enumerate() {
        if i > master_start && i < master_end {
            let upper = line.to_ascii_uppercase();
            if upper.starts_with("BEGIN:") {
                depth += 1;
            } else if upper.starts_with("END:") {
                depth = depth.saturating_sub(1);
            } else if depth == 0 {
                let name = upper
                    .split([':', ';'])
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                if OWN.contains(&name.as_str()) {
                    continue;
                }
            }
        }
        if i == master_end {
            for own in own_lines(j, now) {
                out.push_str(&ical::fold(&own));
            }
        }
        out.push_str(&ical::fold(line));
    }
    out
}

/// What reading a calendar's entries found: those downloaded anew (href,
/// ETag, entry), the hrefs of those kept as they were, and the calendar's
/// new state.
pub struct JournalRead {
    pub fetched: Vec<(String, String, Journal)>,
    pub kept: std::collections::HashSet<String>,
    pub state: dav::State,
}

/// The account's calendars that take journal entries (those saying they
/// do, or that take any kind), in a form Picacho reads and writes.
pub fn journal_notebooks(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
) -> Result<Vec<Calendar>> {
    let c = client(server, password, tls)?;
    Ok(dav::discover(
        &c,
        &server.url,
        "caldav",
        "calendar",
        "calendar-home-set",
        dav::CALDAV,
    )?
    .into_iter()
    .filter(|c| {
        (c.components.is_empty() || c.components.iter().any(|k| k == "VJOURNAL"))
            && data_type_of(&c.limits).is_some()
    })
    .map(|c| Calendar {
        data_type: data_type_of(&c.limits).unwrap_or_default().to_owned(),
        add_member: c
            .add_member
            .as_ref()
            .map(|u| u.to_string())
            .unwrap_or_default(),
        href: c.href.to_string(),
        name: c.name,
        writable: c.writable,
        color: c.color.chars().take(7).collect(),
        state: dav::State {
            sync_token: c.sync_token,
            ctag: c.ctag,
        },
        components: c.components,
        max_size: c.max_size,
        limits: c.limits,
        description: c.description,
        ..Default::default()
    })
    .collect())
}

/// Reads calendar `cal`'s journal entries, downloading only what changed
/// since `previous` (its state when last read) where the server can say;
/// `known` is what was read then, as (href, ETag).
pub fn read_journals(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    cal: &Calendar,
    previous: Option<&dav::State>,
    known: &[(String, String)],
) -> Result<JournalRead> {
    let c = client(server, password, tls)?;
    let href = url::Url::parse(&cal.href)?;
    let collection = dav::Collection {
        href: href.clone(),
        name: cal.name.clone(),
        writable: cal.writable,
        components: Vec::new(),
        color: cal.color.clone(),
        sync_token: cal.state.sync_token.clone(),
        ctag: cal.state.ctag.clone(),
        max_size: 0,
        vcard_versions: Vec::new(),
        limits: cal.limits.clone(),
        add_member: None,
        timezone_id: String::new(),
        address_types: Vec::new(),
        transparent: false,
        default_alarms: Default::default(),
        shared_in: false,
        order: None,
        ordered_home: None,
        directory: false,
        description: String::new(),
    };
    let query = query_for(cal, QUERY);
    let read = dav::read_collection(
        &c,
        &collection,
        previous,
        known,
        |c| c.list(&href, &query, "calendar-data"),
        |c, hrefs| {
            c.multiget_as(
                &href,
                "calendar-multiget",
                dav::CALDAV,
                "calendar-data",
                &cal.data_type,
                hrefs,
            )
        },
    )?;
    let mut fetched = Vec::with_capacity(read.fetched.len());
    for r in read.fetched {
        // Only what's in the calendar asked about.
        if !dav::in_collection(r.href.as_str(), &href) || r.data.len() > MAX_RESOURCE {
            continue;
        }
        let text = if cal.data_type.is_empty() {
            r.data
        } else {
            match jcal::to_text(&cal.data_type, &r.data) {
                Ok(t) => t,
                Err(_) => continue,
            }
        };
        if let Some(j) = parse(&text) {
            fetched.push((r.href.to_string(), r.etag, j));
        }
        if fetched.len() >= MAX_ENTRIES {
            break;
        }
    }
    Ok(JournalRead {
        fetched,
        kept: read.kept,
        state: read.state,
    })
}

/// Writes entry `j` to calendar `cal`: new where `href` is empty, else a
/// change to the version `etag` (refused with `dav::Changed` where the
/// server's is another). Returns where it is, its ETag, and the entry as
/// the server stored it, where it said.
pub fn save_journal(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    cal: &Calendar,
    href: &str,
    etag: &str,
    j: &Journal,
) -> Result<(String, String, Journal)> {
    ensure!(
        !clean_uid(&j.uid).is_empty(),
        t!("sync-caldav-the-event-has-no-identifier")
    );
    let collection = url::Url::parse(&cal.href)?;
    let c = client(server, password, tls)?;
    let target = if href.is_empty() {
        dav::new_href(&collection, &clean_uid(&j.uid), "ics")?
    } else {
        let at = url::Url::parse(href)?;
        ensure!(
            dav::in_collection(at.as_str(), &collection),
            t!("sync-caldav-this-event-has-no-resource-name")
        );
        at
    };
    let now = chrono::Utc::now().timestamp();
    let text = to_text(j, now);
    if cal.max_size > 0 && text.len() as u64 > cal.max_size {
        bail!(t!(
            "sync-caldav-this-event-is-too-large-for",
            kilobytes = cal.max_size / 1024
        ));
    }
    let (content_type, body) = if cal.data_type.is_empty() {
        ("text/calendar; charset=utf-8", text.clone())
    } else {
        (
            cal.data_type.as_str(),
            jcal::from_text(&cal.data_type, &text)?,
        )
    };
    let written = match c.put_written(&target, content_type, etag, "", body.clone()) {
        Err(e)
            if href.is_empty()
                && refuses_name(&e)
                && let Some(add) = Some(cal.add_member.as_str())
                    .filter(|a| !a.is_empty())
                    .and_then(|a| url::Url::parse(a).ok()) =>
        {
            c.post_member(&add, content_type, body)?
        }
        other => other?,
    };
    // Where the server says it put it, if that's in the calendar.
    let at = written
        .href
        .clone()
        .filter(|h| dav::in_collection(h.as_str(), &collection))
        .unwrap_or(target);
    let stored = written
        .stored
        .as_deref()
        .and_then(|data| jcal::to_text(content_type, data).ok())
        .and_then(|data| parse(&data));
    let saved = stored.unwrap_or_else(|| Journal {
        source: text,
        ..j.clone()
    });
    let mut new_etag = written.etag;
    if new_etag.is_empty() {
        // Not said with the write: asked, so the next change is
        // conditional on this version; else the next read finds it.
        new_etag = c.etag_of(&at).map(|(e, _)| e).unwrap_or_default();
    }
    Ok((at.to_string(), new_etag, saved))
}

/// Removes the entry at `href` from the server, if it's still the version
/// `etag` (gone already is done).
pub fn delete_journal(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    collection: &str,
    href: &str,
    etag: &str,
) -> Result<()> {
    if href.is_empty() {
        return Ok(());
    }
    let collection = url::Url::parse(collection)?;
    let at = url::Url::parse(href)?;
    ensure!(
        dav::in_collection(at.as_str(), &collection),
        t!("sync-caldav-this-event-has-no-resource-name")
    );
    client(server, password, tls)?.delete(&at, etag)
}

/// Makes a calendar for notes alone (journal entries) named `name` in the
/// account's calendar home.
pub fn create_notebook(
    server: &Server,
    password: &str,
    tls: crate::sync::trust::Tls,
    name: &str,
) -> Result<Calendar> {
    let name = name.trim();
    ensure!(!name.is_empty(), t!("sync-caldav-give-the-calendar-a-name"));
    let setup = dav::CollectionSetup {
        components: vec!["VJOURNAL"],
        ..Default::default()
    };
    let mut made = super::create_calendar(server, password, tls, name, "", &setup)?;
    made.components = vec!["VJOURNAL".to_owned()];
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_reads_and_writes_back_keeping_what_others_wrote() {
        let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Other//EN\r\nBEGIN:VJOURNAL\r\nUID:j1@example.com\r\nDTSTAMP:20261101T100000Z\r\nDTSTART;VALUE=DATE:20261101\r\nSUMMARY:Groceries\\, weekly\r\nDESCRIPTION:Milk\\nEggs\r\nDESCRIPTION:Bread\r\nCATEGORIES:home,errands\\,misc\r\nX-OTHER-APP;X-P=1:kept\r\nLAST-MODIFIED:20261102T080000Z\r\nCREATED:20261101T100000Z\r\nSEQUENCE:3\r\nBEGIN:VALARM\r\nDESCRIPTION:not mine\r\nEND:VALARM\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
        let j = parse(text).unwrap();
        assert_eq!(j.uid, "j1@example.com");
        assert_eq!(j.summary, "Groceries, weekly");
        assert_eq!(j.description, "Milk\nEggs\n\nBread");
        assert_eq!(j.categories, ["home", "errands,misc"]);
        assert_eq!(j.sequence, 3);
        let at = |d: u32, h: u32| {
            chrono::NaiveDate::from_ymd_opt(2026, 11, d)
                .and_then(|d| d.and_hms_opt(h, 0, 0))
                .unwrap()
                .and_utc()
                .timestamp()
        };
        assert_eq!(j.modified, at(2, 8));
        assert_eq!(j.created, at(1, 10));
        assert!(j.created > 0 && j.date > 0);
        let mut edited = j.clone();
        edited.summary = "Groceries; edited".into();
        edited.description = "Only milk".into();
        edited.categories = vec!["home".into()];
        edited.sequence = 4;
        edited.modified = 1_800_000_000;
        let out = to_text(&edited, 1_800_000_000);
        assert!(out.contains("X-OTHER-APP;X-P=1:kept\r\n"), "{out}");
        assert!(out.contains("PRODID:-//Other//EN\r\n"));
        assert!(out.contains("SUMMARY:Groceries\\; edited\r\n"));
        assert!(!out.contains("Bread"));
        assert!(
            out.contains("DESCRIPTION:not mine"),
            "the alarm's own stays"
        );
        assert_eq!(out.matches("SEQUENCE:").count(), 1);
        let back = parse(&out).unwrap();
        assert_eq!(back.summary, "Groceries; edited");
        assert_eq!(back.description, "Only milk");
        assert_eq!(back.categories, ["home"]);
        assert_eq!(back.sequence, 4);
        assert_eq!(back.modified, 1_800_000_000);
    }

    #[test]
    fn a_new_entry_is_whole_and_folded_and_safe() {
        let j = Journal {
            uid: "n1@picacho\r\nX-INJECTED:1".into(),
            summary: "Line\r\nBREAK:yes".into(),
            description: "é".repeat(200),
            url: "mid:a@b".into(),
            categories: vec!["a,b".into(), " ".into()],
            ..Default::default()
        };
        let out = to_text(&j, 1_800_000_000);
        assert!(out.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(out.lines().all(|l| l.len() <= 76), "{out}");
        assert!(!out.contains("\r\nX-INJECTED"), "{out}");
        assert!(!out.contains("\r\nBREAK:yes"), "{out}");
        let back = parse(&out).unwrap();
        assert_eq!(back.summary, "Line\nBREAK:yes");
        assert_eq!(back.description, "é".repeat(200));
        assert_eq!(back.url, "mid:a@b");
        assert_eq!(back.categories, ["a,b"]);
        assert!(back.date > 0);
    }

    #[test]
    fn occurrences_and_huge_entries_are_not_read() {
        let occurrence = "BEGIN:VCALENDAR\r\nBEGIN:VJOURNAL\r\nUID:x\r\nRECURRENCE-ID:20260101T000000Z\r\nSUMMARY:o\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
        assert!(parse(occurrence).is_none());
        let huge = format!(
            "BEGIN:VCALENDAR\r\nBEGIN:VJOURNAL\r\nUID:x\r\nDESCRIPTION:{}\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n",
            "a".repeat(MAX_RESOURCE)
        );
        assert!(parse(&huge).is_none());
        assert!(
            parse("BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:t\r\nEND:VTODO\r\nEND:VCALENDAR")
                .is_none()
        );
    }

    #[test]
    fn notebooks_are_read_written_and_removed_over_caldav() -> Result<()> {
        let (port, server) = dav::test_server(8, |method, path, body| {
            match (method, path) {
            ("PROPFIND", "/") | ("PROPFIND", "/.well-known/caldav") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><d:current-user-principal><d:href>/p/ana/</d:href></d:current-user-principal></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/p/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/ana/</d:href><d:propstat><d:prop><c:calendar-home-set><d:href>/cal/ana/</d:href></c:calendar-home-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("PROPFIND", "/cal/ana/") => ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/journal/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Journal</d:displayname><c:supported-calendar-component-set><c:comp name=\"VJOURNAL\"/></c:supported-calendar-component-set><d:current-user-privilege-set><d:privilege><d:write/></d:privilege></d:current-user-privilege-set></d:prop></d:propstat></d:response><d:response><d:href>/cal/ana/events/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype><d:displayname>Events</d:displayname><c:supported-calendar-component-set><c:comp name=\"VEVENT\"/></c:supported-calendar-component-set></d:prop></d:propstat></d:response></d:multistatus>".into()),
            ("REPORT", "/cal/ana/journal/") => {
                assert!(body.contains("comp-filter name=\"VJOURNAL\""), "{body}");
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/journal/j1.ics</d:href><d:propstat><d:prop><d:getetag>\"e1\"</d:getetag><c:calendar-data>BEGIN:VCALENDAR\nBEGIN:VJOURNAL\nUID:j1\nSUMMARY:Ideas\nDESCRIPTION:One\nEND:VJOURNAL\nEND:VCALENDAR\n</c:calendar-data></d:prop></d:propstat></d:response><d:response><d:href>https://elsewhere.example/j2.ics</d:href><d:propstat><d:prop><d:getetag>\"e2\"</d:getetag><c:calendar-data>BEGIN:VCALENDAR\nBEGIN:VJOURNAL\nUID:j2\nEND:VJOURNAL\nEND:VCALENDAR\n</c:calendar-data></d:prop></d:propstat></d:response></d:multistatus>".into())
            }
            ("PUT", "/cal/ana/journal/j1.ics") => {
                assert!(body.contains("SUMMARY:Ideas 2"), "{body}");
                assert!(body.contains("DESCRIPTION:One"), "{body}");
                ("204 No Content", String::new())
            }
            ("PUT", "/cal/ana/journal/stale.ics") => ("412 Precondition Failed", String::new()),
            ("DELETE", "/cal/ana/journal/j1.ics") => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        }
        });
        let tls = || crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap());
        let srv = Server {
            url: format!("http://127.0.0.1:{port}"),
            user: "ana".into(),
            ..Default::default()
        };
        let books = journal_notebooks(&srv, "secret", tls())?;
        assert_eq!(books.len(), 1);
        assert_eq!(books[0].name, "Journal");
        let read = read_journals(&srv, "secret", tls(), &books[0], None, &[])?;
        assert!(read.kept.is_empty(), "read whole");
        assert_eq!(read.fetched.len(), 1, "another site's resource isn't taken");
        let (href, etag, mut j) = read.fetched[0].clone();
        assert_eq!(etag, "\"e1\"");
        assert_eq!(j.summary, "Ideas");
        j.summary = "Ideas 2".into();
        let (at, new_etag, saved) =
            save_journal(&srv, "secret", tls(), &books[0], &href, &etag, &j)?;
        assert_eq!(at, href);
        assert!(new_etag.starts_with("\"e-"), "{new_etag}");
        assert_eq!(saved.summary, "Ideas 2");
        let stale_href = href.replace("j1.ics", "stale.ics");
        let stale =
            save_journal(&srv, "secret", tls(), &books[0], &stale_href, "\"x\"", &j).unwrap_err();
        assert!(stale.is::<dav::Changed>(), "{stale:#}");
        delete_journal(&srv, "secret", tls(), &books[0].href, &href, &new_etag)?;
        // Outside the notebook: never sent.
        assert!(
            delete_journal(
                &srv,
                "secret",
                tls(),
                &books[0].href,
                "https://elsewhere.example/x.ics",
                ""
            )
            .is_err()
        );
        let seen = server.join().unwrap();
        assert!(
            seen.iter()
                .any(|(m, p, _)| m == "DELETE" && p.ends_with("j1.ics"))
        );
        Ok(())
    }
}

#[cfg(test)]
#[path = "journal_entries_tests.rs"]
mod entries_tests;
