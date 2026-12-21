//! iMIP's components besides events (RFC 6047, RFC 5546 §3.3–§3.5): tasks
//! (VTODO), journal entries (VJOURNAL) and free/busy (VFREEBUSY) sent by
//! mail, and the free/busy answer Picacho sends to a request.
//!
//! Tasks are read as `parse` reads them (`Event::task`); journal entries
//! as `caldav::parse_journal` reads a notebook's, each in a calendar object
//! of its own with the time zones the message defines, without METHOD.
use super::{
    Attendee, Calendar, Event, attendee, fold, param, param_value, parse_duration, parse_time,
    split_line, stamp, unescape, unfold,
};
use crate::sync::caldav::Journal;

/// The most of each kind of component read from one message.
const MOST: usize = 64;
/// The most periods read from one VFREEBUSY.
const MOST_PERIODS: usize = 4096;
/// The most of a message's time zones copied into each journal entry
/// read from it, in octets.
const MOST_ZONES: usize = 256 * 1024;
/// The most octets of one journal entry read, as a notebook's are.
const MAX_RESOURCE: usize = 1024 * 1024;
/// The most attendees read from one VFREEBUSY.
const MOST_ATTENDEES: usize = 256;
/// The longest span a free/busy answer covers, in days.
pub const MOST_FREE_BUSY_DAYS: i64 = 92;
/// The span answered where a request gives none, in days.
const DEFAULT_FREE_BUSY_DAYS: i64 = 14;

/// What a FREEBUSY period says (FBTYPE, RFC 5545 §3.2.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusyKind {
    Busy,
    Tentative,
    /// Outside working hours (BUSY-UNAVAILABLE).
    Unavailable,
}

/// One busy period of a VFREEBUSY.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Busy {
    pub start: i64,
    pub end: i64,
    pub kind: BusyKind,
}

/// A VFREEBUSY sent by mail: published (PUBLISH), asked for (REQUEST) or
/// an answer to one (REPLY).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BusyTimes {
    pub uid: String,
    /// Who asks (REQUEST), or whose times they are (PUBLISH, REPLY).
    pub organizer: Option<Attendee>,
    pub attendees: Vec<Attendee>,
    /// The span it covers (DTSTART, DTEND); 0 where not said.
    pub start: i64,
    pub end: i64,
    /// Busy periods, in order; free ones (FBTYPE=FREE) are left out.
    pub busy: Vec<Busy>,
    pub comment: String,
}

impl BusyTimes {
    /// Whose times these are: the attendee in a REPLY, the organizer in a
    /// PUBLISH.
    pub fn whose(&self, method: &str) -> Option<&Attendee> {
        match method {
            "REPLY" => self.attendees.first().or(self.organizer.as_ref()),
            _ => self.organizer.as_ref().or(self.attendees.first()),
        }
    }
    /// The span to answer a request for: its own, at most
    /// `MOST_FREE_BUSY_DAYS`, from `now` where it starts earlier or says
    /// none.
    pub fn answer_span(&self, now: i64) -> (i64, i64) {
        let from = self.start.max(now);
        let most = from + MOST_FREE_BUSY_DAYS * 86_400;
        let to = if self.end > from {
            self.end.min(most)
        } else {
            from + DEFAULT_FREE_BUSY_DAYS * 86_400
        };
        (from, to)
    }
}

/// Fills in `cal`'s tasks, journal entries and free/busy from `lines`,
/// the unfolded object it was read from; its events' tasks move to
/// `tasks`.
pub(crate) fn read_other_components(cal: &mut Calendar, lines: &[String]) {
    let (tasks, events): (Vec<Event>, Vec<Event>) = std::mem::take(&mut cal.events)
        .into_iter()
        .partition(|e| e.task);
    cal.events = events;
    cal.tasks = tasks.into_iter().take(MOST).collect();
    let has = |kind: &str| {
        lines
            .iter()
            .any(|l| l.trim_end().eq_ignore_ascii_case(&format!("BEGIN:{kind}")))
    };
    // A task with no time at all (an answer to one, RFC 5546 §3.4.3, or one
    // without a due date) isn't among the events: read as a task alone.
    if cal.tasks.is_empty() && has("VTODO") {
        cal.tasks = super::parse_tasks(&lines.join("\r\n"))
            .into_iter()
            .take(MOST)
            .collect();
    }
    if has("VJOURNAL") {
        cal.journals = journals_in(lines);
    }
    if has("VFREEBUSY") {
        cal.free_busy = busy_times_in(lines);
    }
}

/// The VJOURNALs directly inside the VCALENDAR, each read on its own with
/// the VTIMEZONEs `lines` define.
fn journals_in(lines: &[String]) -> Vec<Journal> {
    let mut zones: Vec<&String> = Vec::new();
    let mut components: Vec<Vec<&String>> = Vec::new();
    let mut depth = 0usize;
    // The component directly inside the VCALENDAR, and its lines so far.
    let mut current: Option<(String, Vec<&String>)> = None;
    for line in lines {
        let upper = line.trim_end().to_ascii_uppercase();
        if let Some(kind) = upper.strip_prefix("BEGIN:") {
            depth += 1;
            if depth == 2 {
                current = Some((kind.to_owned(), Vec::new()));
            }
        }
        if depth >= 2
            && let Some((_, body)) = current.as_mut()
        {
            body.push(line);
        }
        if upper.starts_with("END:") {
            if depth == 2
                && let Some((kind, body)) = current.take()
            {
                match kind.as_str() {
                    "VTIMEZONE" => zones.extend(body),
                    "VJOURNAL" if components.len() < MOST => components.push(body),
                    _ => {}
                }
            }
            depth = depth.saturating_sub(1);
        }
    }
    // Each entry is read with the zones copied in: past a bound, without.
    let zone_size: usize = zones.iter().map(|l| l.len() + 2).sum();
    if zone_size > MOST_ZONES {
        zones.clear();
    }
    components
        .into_iter()
        .filter(|body| body.iter().map(|l| l.len() + 2).sum::<usize>() <= MAX_RESOURCE)
        .filter_map(|body| {
            let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
            text.push_str(concat!(
                "PRODID:-//Pinal Technologies//Picacho ",
                env!("CARGO_PKG_VERSION"),
                "//EN\r\n"
            ));
            for line in zones.iter().chain(&body) {
                text.push_str(&fold(line));
            }
            text.push_str("END:VCALENDAR\r\n");
            crate::sync::caldav::parse_journal(&text)
        })
        .collect()
}

/// The VFREEBUSYs directly inside the VCALENDAR.
fn busy_times_in(lines: &[String]) -> Vec<BusyTimes> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut current: Option<BusyTimes> = None;
    for line in lines {
        let Some((name, params, value)) = split_line(line) else {
            continue;
        };
        match name.as_str() {
            "BEGIN" => {
                depth += 1;
                if depth == 2 && value.trim().eq_ignore_ascii_case("VFREEBUSY") {
                    current = Some(BusyTimes::default());
                }
                continue;
            }
            "END" => {
                if depth == 2
                    && let Some(mut fb) = current.take()
                    && out.len() < MOST
                {
                    fb.busy.sort_by_key(|b| (b.start, b.end));
                    out.push(fb);
                }
                depth = depth.saturating_sub(1);
                continue;
            }
            _ => {}
        }
        let Some(fb) = current.as_mut().filter(|_| depth == 2) else {
            continue;
        };
        match name.as_str() {
            "UID" => fb.uid = value.trim().chars().take(1024).collect(),
            "ORGANIZER" => fb.organizer = Some(attendee(line, &value, &params)),
            "ATTENDEE" if fb.attendees.len() < MOST_ATTENDEES => {
                fb.attendees.push(attendee(line, &value, &params))
            }
            "DTSTART" => fb.start = parse_time(&value, &params).map_or(0, |(t, _)| t),
            "DTEND" => fb.end = parse_time(&value, &params).map_or(0, |(t, _)| t),
            "COMMENT" if fb.comment.is_empty() => fb.comment = unescape(&value),
            "FREEBUSY" => {
                let kind = match param(&params, "FBTYPE")
                    .unwrap_or("BUSY")
                    .to_ascii_uppercase()
                    .as_str()
                {
                    "FREE" => continue,
                    "BUSY-TENTATIVE" => BusyKind::Tentative,
                    "BUSY-UNAVAILABLE" => BusyKind::Unavailable,
                    _ => BusyKind::Busy,
                };
                for period in value.split(',') {
                    if fb.busy.len() >= MOST_PERIODS {
                        break;
                    }
                    let Some((from, to)) = period.split_once('/') else {
                        continue;
                    };
                    let Some((start, _)) = parse_time(from, &[]) else {
                        continue;
                    };
                    let end = parse_time(to, &[])
                        .map(|(t, _)| t)
                        .or_else(|| parse_duration(to).map(|d| start.saturating_add(d)));
                    if let Some(end) = end.filter(|&e| e > start) {
                        fb.busy.push(Busy { start, end, kind });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The answer to a free/busy request (RFC 5546 §3.3.3): `me` is busy over
/// `busy` between `from` and `to`.
pub fn free_busy_reply(
    request: &BusyTimes,
    me: &str,
    my_name: &str,
    from: i64,
    to: i64,
    busy: &[(i64, i64)],
) -> anyhow::Result<String> {
    let organizer = request
        .organizer
        .as_ref()
        .filter(|o| !o.email.is_empty())
        .ok_or_else(|| anyhow::anyhow!(t!("sync-ical-this-invitation-doesnt-say-who-to")))?;
    let cn = |name: &str| {
        if name.is_empty() {
            String::new()
        } else {
            format!(";CN={}", param_value(name))
        }
    };
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        concat!(
            "PRODID:-//Pinal Technologies//Picacho ",
            env!("CARGO_PKG_VERSION"),
            "//EN"
        )
        .to_owned(),
        "VERSION:2.0".to_owned(),
        "METHOD:REPLY".to_owned(),
        "BEGIN:VFREEBUSY".to_owned(),
        format!(
            "UID:{}",
            if request.uid.is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                request.uid.clone()
            }
        ),
        format!("DTSTAMP:{}", stamp(chrono::Utc::now().timestamp())),
        format!("DTSTART:{}", stamp(from)),
        format!("DTEND:{}", stamp(to)),
        format!(
            "ORGANIZER{}:mailto:{}",
            cn(&organizer.name),
            organizer.email
        ),
        format!("ATTENDEE{}:mailto:{me}", cn(my_name)),
    ];
    let periods: Vec<String> = busy
        .iter()
        .filter(|(s, e)| e > s && *e > from && *s < to)
        .take(MOST_PERIODS)
        .map(|&(s, e)| format!("{}/{}", stamp(s.max(from)), stamp(e.min(to))))
        .collect();
    // One period a line: some readers take only the first of a list.
    lines.extend(
        periods
            .into_iter()
            .map(|p| format!("FREEBUSY;FBTYPE=BUSY:{p}")),
    );
    lines.push("END:VFREEBUSY".to_owned());
    lines.push("END:VCALENDAR".to_owned());
    Ok(lines.iter().map(|l| fold(l)).collect())
}

/// The ORGANIZER's address in a component's text, where it names one.
pub fn organizer_in(source: &str) -> Option<String> {
    let mut depth = 0usize;
    for line in unfold(source) {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
        } else if depth <= 2
            && upper.starts_with("ORGANIZER")
            && let Some((name, params, value)) = split_line(&line)
            && name == "ORGANIZER"
        {
            let a = attendee(&line, &value, &params);
            return (!a.email.is_empty()).then_some(a.email);
        }
    }
    None
}

#[cfg(test)]
#[path = "imip_tests.rs"]
mod tests;
