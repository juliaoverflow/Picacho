//! Task Extensions to iCalendar (RFC 10051), as far as a task list needs
//! them: how long a task should take (ESTIMATED-DURATION, §10.1), why its
//! status is what it is (VSTATUS components, §12.1, with REASON, SUBSTATE
//! and COMMENT), and what the organizer's side does with it by itself
//! (TASK-MODE, §10.4: `task_mode_outcome`), which Picacho does for tasks
//! you organize as their assignees answer. RFC 10051's STATUS values PENDING and FAILED and its
//! PARTSTAT=FAILED are read and written back in `ical.rs`; a VTODO's due
//! time may be its DTSTART and DURATION (§5.1), and a DURATION alone (§11.1)
//! leaves it without one.
//!
//! These properties live in `Event::kept` (written back as they came), and
//! are read from there.
use super::{Event, PartStat, parse_duration, parse_time, split_line, unescape, unfold};

/// The most VSTATUS components read of one task.
const MOST_NOTES: usize = 32;

/// One VSTATUS component (RFC 10051 §12.1): a status, with why and when.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusNote {
    /// STATUS, uppercase.
    pub status: String,
    /// SUBSTATE (§10.3): OK, ERROR, SUSPENDED or another, uppercase.
    pub substate: String,
    /// REASON (§10.2): a URI naming why.
    pub reason: String,
    /// SUMMARY and COMMENTs, as written.
    pub summary: String,
    pub comments: Vec<String>,
    /// DTSTAMP, Unix seconds.
    pub stamp: Option<i64>,
}

impl StatusNote {
    /// What it says for a person, one line: its summary or comments, else
    /// its reason.
    pub fn text(&self) -> String {
        let mut said: Vec<&str> = Vec::new();
        if !self.summary.trim().is_empty() {
            said.push(self.summary.trim());
        }
        said.extend(
            self.comments
                .iter()
                .map(|c| c.trim())
                .filter(|c| !c.is_empty()),
        );
        if said.is_empty() {
            self.reason.trim().to_owned()
        } else {
            said.join("; ").replace(['\r', '\n'], " ")
        }
    }
}

impl Event {
    /// ESTIMATED-DURATION (RFC 10051 §10.1): how long the task should take,
    /// in seconds; only a positive duration counts.
    pub fn estimated_duration(&self) -> Option<i64> {
        own_value(&self.kept, "ESTIMATED-DURATION")
            .and_then(|v| parse_duration(&v))
            .filter(|d| *d > 0)
    }
    /// TASK-MODE (RFC 10051 §10.4), uppercase: what the organizer's side
    /// does with the task's status by itself. None given is CLIENT.
    pub fn task_mode(&self) -> String {
        own_value(&self.kept, "TASK-MODE")
            .map(|v| v.trim().to_ascii_uppercase())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "CLIENT".to_owned())
    }
    /// Sets (or with `None` takes off) the task's ESTIMATED-DURATION, in
    /// what's kept and in its source, so it's written either way
    /// (`write_event`, `update_task`).
    pub fn set_estimated_duration(&mut self, seconds: Option<i64>) {
        let line = seconds
            .filter(|s| *s > 0)
            .map(|s| format!("ESTIMATED-DURATION:{}", super::extended::gap_value(s)));
        let own = |l: &str, depth: usize| {
            depth == 0 && split_line(l).is_some_and(|(name, ..)| name == "ESTIMATED-DURATION")
        };
        let mut kept: Vec<String> = Vec::new();
        let mut depth = 0usize;
        for l in unfold(&self.kept) {
            let upper = l.to_ascii_uppercase();
            if !own(&l, depth) {
                kept.push(l);
            }
            if upper.starts_with("BEGIN:") {
                depth += 1;
            } else if upper.starts_with("END:") {
                depth = depth.saturating_sub(1);
            }
        }
        kept.extend(line.clone());
        self.kept = if kept.is_empty() {
            String::new()
        } else {
            kept.join("\r\n") + "\r\n"
        };
        if self.source.is_empty() {
            return;
        }
        let mut source: Vec<String> = Vec::new();
        let mut nested: Option<usize> = None;
        for l in unfold(&self.source) {
            let upper = l.to_ascii_uppercase();
            let inside = nested == Some(0);
            if !(inside && own(&l, 0)) {
                source.push(l.clone());
            }
            match nested {
                None if upper == "BEGIN:VTODO" => {
                    nested = Some(0);
                    source.extend(line.clone());
                }
                Some(n) if upper.starts_with("BEGIN:") => nested = Some(n + 1),
                Some(0) if upper == "END:VTODO" => nested = None,
                Some(n) if upper.starts_with("END:") => nested = Some(n.saturating_sub(1)),
                _ => {}
            }
        }
        self.source = source.iter().map(|l| super::fold(l)).collect();
    }
    /// The task's VSTATUS components (RFC 10051 §12.1), oldest first: by
    /// DTSTAMP, those without one in the order written (§7.3 leaves the
    /// order to DTSTAMP).
    pub fn status_notes(&self) -> Vec<StatusNote> {
        let mut out = Vec::new();
        let mut current: Option<StatusNote> = None;
        let mut depth = 0usize;
        for line in unfold(&self.kept) {
            let upper = line.to_ascii_uppercase();
            if upper.starts_with("BEGIN:") {
                depth += 1;
                if depth == 1 && upper == "BEGIN:VSTATUS" {
                    current = Some(StatusNote::default());
                }
                continue;
            }
            if upper.starts_with("END:") {
                if depth == 1
                    && let Some(note) = current.take()
                    && out.len() < MOST_NOTES
                {
                    out.push(note);
                }
                depth = depth.saturating_sub(1);
                continue;
            }
            let (Some(note), 1) = (current.as_mut(), depth) else {
                continue;
            };
            let Some((name, params, value)) = split_line(&line) else {
                continue;
            };
            match name.as_str() {
                "STATUS" => note.status = value.trim().to_ascii_uppercase(),
                "SUBSTATE" => note.substate = value.trim().to_ascii_uppercase(),
                "REASON" => note.reason = value.trim().to_owned(),
                "SUMMARY" => note.summary = unescape(&value),
                "COMMENT" if note.comments.len() < MOST_NOTES => {
                    note.comments.push(unescape(&value))
                }
                "DTSTAMP" => note.stamp = parse_time(&value, &params).map(|(t, _)| t),
                _ => {}
            }
        }
        // Stable: those without a stamp keep their place among equals.
        out.sort_by_key(|n| n.stamp.unwrap_or(i64::MIN));
        out
    }
    /// The newest VSTATUS for the status the task has now: what it says
    /// about why, where it says anything.
    pub fn status_note(&self) -> Option<StatusNote> {
        let now = written_status(self);
        self.status_notes()
            .into_iter()
            .rev()
            .find(|n| n.status == now)
            .filter(|n| !n.text().is_empty() || n.substate == "SUSPENDED")
    }
}

/// A JMAP Task's `estimatedDuration` (RFC 8984 §5.2.3) as what
/// `Event::kept` holds of RFC 10051's ESTIMATED-DURATION.
pub fn kept_estimate(v: &serde_json::Value) -> String {
    v["estimatedDuration"]
        .as_str()
        .filter(|d| !d.contains(['\r', '\n']))
        .map(|d| format!("ESTIMATED-DURATION:{d}\r\n"))
        .unwrap_or_default()
}

/// The `estimatedDuration` to send for task `e` where it changed from
/// `current` (the Task as the server has it): a duration, or null to
/// take it off.
pub fn jmap_estimate(e: &Event, current: Option<&serde_json::Value>) -> Option<serde_json::Value> {
    let now = e.estimated_duration();
    let was = current
        .and_then(|c| c["estimatedDuration"].as_str())
        .and_then(parse_duration);
    (now != was).then(|| {
        now.map_or(serde_json::Value::Null, |d| {
            serde_json::Value::from(super::extended::gap_value(d))
        })
    })
}

/// What TASK-MODE (RFC 10051 §10.4) has the organizer's side do with
/// open task `e` at `now`: done (`COMPLETED`) once every assignee says
/// they're done (AUTOMATIC-COMPLETION), failed (`FAILED`) once one says
/// they couldn't, or once it's past due undone (AUTOMATIC-FAILURE);
/// AUTOMATIC does both, and SERVER's own rules are those here too.
/// CLIENT (the default) and modes unknown here leave it to people.
pub fn task_mode_outcome(e: &Event, now: i64) -> Option<&'static str> {
    if e.completed || e.cancelled {
        return None;
    }
    let mode = e.task_mode();
    let completes = matches!(
        mode.as_str(),
        "AUTOMATIC-COMPLETION" | "AUTOMATIC" | "SERVER"
    );
    let fails = matches!(mode.as_str(), "AUTOMATIC-FAILURE" | "AUTOMATIC" | "SERVER");
    let organizer = e.organizer.as_ref().map(|o| o.email.as_str()).unwrap_or("");
    let assignees: Vec<&super::Attendee> = e
        .attendees
        .iter()
        .filter(|a| !a.email.eq_ignore_ascii_case(organizer))
        .collect();
    if completes
        && !assignees.is_empty()
        && assignees
            .iter()
            .all(|a| a.status == Some(PartStat::Completed))
    {
        return Some("COMPLETED");
    }
    // Past its effective due time: DUE, or DTSTART and DURATION (`start`
    // as read); a date alone is due by its day's end.
    let due = match e.start {
        0 => None,
        t if e.all_day => Some(t + 86_400),
        t => Some(t),
    };
    let failed = assignees.iter().any(|a| a.status == Some(PartStat::Failed))
        || due.is_some_and(|d| now > d);
    (fails && failed && e.status != "FAILED").then_some("FAILED")
}

/// `task_mode_outcome` done on `e`: whether it changed.
pub fn apply_task_mode(e: &mut Event, now: i64) -> bool {
    match task_mode_outcome(e, now) {
        Some("COMPLETED") => {
            e.completed = true;
            e.completed_at = now;
            e.status = "COMPLETED".to_owned();
            true
        }
        Some(status) => {
            e.status = status.to_owned();
            true
        }
        None => false,
    }
}

/// The status `update_task` and `write_event` write for `e`.
fn written_status(e: &Event) -> String {
    if e.completed {
        "COMPLETED".to_owned()
    } else if e.cancelled {
        "CANCELLED".to_owned()
    } else if matches!(e.status.as_str(), "IN-PROCESS" | "PENDING" | "FAILED") {
        e.status.clone()
    } else {
        "NEEDS-ACTION".to_owned()
    }
}

/// The value of a property of the component itself (not of one inside
/// it) in lines as `Event::kept` holds them.
fn own_value(kept: &str, property: &str) -> Option<String> {
    let mut depth = 0usize;
    for line in unfold(kept) {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
        } else if depth == 0
            && let Some((name, _, value)) = split_line(&line)
            && name == property
        {
            return Some(value);
        }
    }
    None
}

/// When a VTODO (its lines, BEGIN and END included) is due: its DUE, else
/// its DTSTART and DURATION together (RFC 5545 §3.6.2, RFC 10051 §5.1).
/// A DURATION alone gives no due time (§11.1).
pub(super) fn task_due(todo: &[String]) -> Option<(i64, bool)> {
    let mut due = None;
    let mut start = None;
    let mut duration = None;
    let mut nested = 0;
    for l in todo.iter().skip(1).take(todo.len().saturating_sub(2)) {
        let u = l.to_ascii_uppercase();
        if u.starts_with("BEGIN:") {
            nested += 1;
        } else if u.starts_with("END:") {
            nested -= 1;
        } else if nested == 0
            && let Some((name, params, value)) = split_line(l)
        {
            match name.as_str() {
                "DUE" => due = parse_time(&value, &params),
                "DTSTART" => start = parse_time(&value, &params),
                "DURATION" => duration = parse_duration(&value),
                _ => {}
            }
        }
    }
    due.or_else(|| {
        let (at, all_day) = start?;
        Some((at.checked_add(duration?)?, all_day))
    })
}

/// A VSTATUS for a task's new status, where its source (`lines`) has
/// VSTATUS components, or a TASK-MODE other than CLIENT (§10.4 sets the
/// status by adding one), and its STATUS changed: RFC 10051 §7.3 has the
/// two change together, so the newest VSTATUS never says another status
/// than STATUS does.
pub(super) fn status_followed(lines: &[String], e: &Event) -> Vec<String> {
    let mut inside = false;
    let mut nested = 0usize;
    let mut was = "NEEDS-ACTION".to_owned();
    let mut noted = false;
    for line in lines {
        let upper = line.to_ascii_uppercase();
        if !inside {
            inside = upper == "BEGIN:VTODO";
        } else if upper.starts_with("BEGIN:") {
            nested += 1;
            noted |= nested == 1 && upper == "BEGIN:VSTATUS";
        } else if upper.starts_with("END:") {
            if nested == 0 {
                break;
            }
            nested -= 1;
        } else if nested == 0
            && let Some((name, _, value)) = split_line(line)
            && name == "STATUS"
        {
            was = value.trim().to_ascii_uppercase();
        }
    }
    let now = written_status(e);
    if !(noted || e.task_mode() != "CLIENT") || was == now {
        return Vec::new();
    }
    vec![
        "BEGIN:VSTATUS".to_owned(),
        format!("STATUS:{now}"),
        format!("DTSTAMP:{}", super::stamp(chrono::Utc::now().timestamp())),
        "END:VSTATUS".to_owned(),
    ]
}

#[cfg(test)]
#[path = "task_ext_tests.rs"]
mod tests;
