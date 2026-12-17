//! VALARM extensions (RFC 9074): a reminder's UID (§4), when it was last
//! dismissed (ACKNOWLEDGED, §6), snoozing it (a sibling VALARM related to
//! it by RELTYPE=SNOOZE, §7), reminders on arriving at or leaving a place
//! (PROXIMITY with VLOCATIONs, §8); and the calendar's default reminders
//! (CalDAV's `default-alarm-vevent-*` properties and DEFAULT-ALARM,
//! draft-daboo-valarm-extensions §11, as Apple's servers and apps use them).
//!
//! The plain reminders Picacho edits are `Event::alarms` with their RFC
//! 9074 properties in `Event::alarm_states`; the others stay in
//! `Event::kept` and are read here from there.
use super::{
    AlarmState, Event, MOST_REPEATS, Trigger, escape, extended, fold, param, parse, parse_duration,
    parse_time, split_line, stamp, unescape, unfold, write_event,
};

/// The trigger RFC 9074 §8 has proximity reminders carry, which no
/// calendar acts on: TRIGGER is required, the time ignored.
pub const NEVER: &str = "19760401T005545Z";
/// The most VALARMs read from one component, and VLOCATIONs from one
/// VALARM: a component naming thousands is cut short.
const MOST_ALARMS: usize = 64;
const MOST_PLACES: usize = 16;
/// The longest alarm UID followed: a UID names, it doesn't carry.
pub const MOST_UID: usize = 255;

/// A VALARM as written (RFC 5545 §3.6.6 with RFC 9074's additions).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Valarm {
    /// ACTION, uppercase.
    pub action: String,
    pub trigger: Option<Trigger>,
    pub repeat: u32,
    pub interval: i64,
    pub description: String,
    pub summary: String,
    pub attendees: Vec<String>,
    pub uid: String,
    pub acknowledged: Option<i64>,
    /// PROXIMITY, uppercase.
    pub proximity: String,
    pub places: Vec<extended::Place>,
    /// RELATED-TO;RELTYPE=SNOOZE: the UID of the reminder it snoozes.
    pub snooze_of: String,
    pub default: bool,
}

impl Valarm {
    /// Reads a VALARM block (its BEGIN and END lines included, unfolded).
    pub fn read(block: &[String]) -> Valarm {
        let mut a = Valarm::default();
        let mut depth = 0usize;
        for line in block {
            let upper = line.to_ascii_uppercase();
            if upper.starts_with("BEGIN:") {
                depth += 1;
                continue;
            }
            if upper.starts_with("END:") {
                depth = depth.saturating_sub(1);
                continue;
            }
            if depth != 1 {
                continue;
            }
            let Some((name, params, value)) = split_line(line) else {
                continue;
            };
            match name.as_str() {
                "ACTION" => a.action = value.trim().to_ascii_uppercase(),
                "TRIGGER" => a.trigger = trigger_of(&params, &value),
                "REPEAT" => a.repeat = value.trim().parse().unwrap_or(0),
                "DURATION" => a.interval = parse_duration(&value).unwrap_or(0),
                "DESCRIPTION" => a.description = unescape(&value),
                "SUMMARY" => a.summary = unescape(&value),
                "ATTENDEE" => a
                    .attendees
                    .push(super::attendee(line, &value, &params).email),
                "UID" => a.uid = value.trim().to_owned(),
                "X-WR-ALARMUID" if a.uid.is_empty() => a.uid = value.trim().to_owned(),
                "ACKNOWLEDGED" => a.acknowledged = parse_time(&value, &[]).map(|(t, _)| t),
                "PROXIMITY" => a.proximity = value.trim().to_ascii_uppercase(),
                "RELATED-TO"
                    if param(&params, "RELTYPE")
                        .is_some_and(|r| r.eq_ignore_ascii_case("SNOOZE")) =>
                {
                    a.snooze_of = value.trim().to_owned()
                }
                "DEFAULT-ALARM" | "X-APPLE-DEFAULT-ALARM" => {
                    a.default |= value.trim().eq_ignore_ascii_case("TRUE")
                }
                _ => {}
            }
        }
        let inner = if block.len() >= 2 {
            &block[1..block.len() - 1]
        } else {
            &[][..]
        };
        a.places = extended::blocks(inner, "VLOCATION")
            .into_iter()
            .take(MOST_PLACES)
            .map(extended::place_of)
            .collect();
        a
    }

    /// Whether it is a reminder Picacho shows at a time: one to display or
    /// sound (an email one is the server's to send), not one for a place.
    pub fn shown_at_a_time(&self) -> bool {
        matches!(self.action.as_str(), "DISPLAY" | "AUDIO" | "") && self.proximity.is_empty()
    }

    /// When it goes off for an occurrence from `start` to `end`: its
    /// trigger, then its repeats (REPEAT and DURATION together, RFC 5545
    /// §3.8.6.2; at most `MOST_REPEATS`).
    pub fn fires(&self, start: i64, end: i64) -> Vec<i64> {
        let Some(at) = self.trigger.map(|t| match t {
            Trigger::At(at) => at,
            Trigger::FromStart(d) => start.saturating_add(d),
            Trigger::FromEnd(d) => end.saturating_add(d),
        }) else {
            return Vec::new();
        };
        let repeats = if self.interval > 0 {
            self.repeat.min(MOST_REPEATS)
        } else {
            0
        };
        (0..=repeats)
            .map(|n| at.saturating_add(i64::from(n).saturating_mul(self.interval)))
            .collect()
    }

    /// As `Event::reminders` lists it, for an event from `start` to `end`.
    pub(super) fn to_alarm(&self, start: i64, end: i64) -> super::Alarm {
        let before = match self.trigger {
            Some(Trigger::At(at)) => start - at,
            Some(Trigger::FromStart(d)) => -d,
            Some(Trigger::FromEnd(d)) => -(d + (end - start).max(0)),
            None => 0,
        };
        super::Alarm {
            action: self.action.clone(),
            before,
            repeat: self.repeat,
            interval: self.interval,
            description: self.description.clone(),
            summary: self.summary.clone(),
            attendees: self.attendees.clone(),
            acknowledged: self.acknowledged.is_some(),
            acknowledged_at: self.acknowledged,
            uid: self.uid.clone(),
            proximity: self.proximity.clone(),
            places: self.places.clone(),
            snooze_of: self.snooze_of.clone(),
            default: self.default,
        }
    }
}

fn trigger_of(params: &[(String, String)], value: &str) -> Option<Trigger> {
    if param(params, "VALUE").is_some_and(|v| v.eq_ignore_ascii_case("DATE-TIME")) {
        return parse_time(value, &[]).map(|(t, _)| Trigger::At(t));
    }
    let d = parse_duration(value)?;
    Some(
        if param(params, "RELATED").is_some_and(|r| r.eq_ignore_ascii_case("END")) {
            Trigger::FromEnd(d)
        } else {
            Trigger::FromStart(d)
        },
    )
}

/// The VALARM blocks directly in `lines` (an event's kept lines, outside
/// any other sub-component), at most `MOST_ALARMS`.
pub(super) fn valarm_blocks(lines: &[String]) -> Vec<&[String]> {
    extended::blocks(lines, "VALARM")
        .into_iter()
        .take(MOST_ALARMS)
        .collect()
}

/// How a proximity reminder reads in an event's details: "arriving at
/// Office", "leaving Home, Gym", "connecting to the car".
pub fn describe_proximity(a: &super::Alarm) -> String {
    let places = a
        .places
        .iter()
        .map(|p| {
            if p.name.is_empty() {
                p.url.clone()
            } else {
                p.name.clone()
            }
        })
        .filter(|n| !n.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    match a.proximity.as_str() {
        "ARRIVE" => t!("sync-ical-on-arriving", places = places),
        "DEPART" => t!("sync-ical-on-leaving", places = places),
        "CONNECT" => t!("sync-ical-on-connecting").to_owned(),
        "DISCONNECT" => t!("sync-ical-on-disconnecting").to_owned(),
        other => other.to_lowercase(),
    }
}

/// One time a reminder goes off (`Event::firings`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firing {
    /// When, Unix seconds.
    pub at: i64,
    /// The reminder's UID, where it has one.
    pub alarm: String,
    /// For a plain reminder (`Event::alarms`): its seconds before the start.
    pub before: Option<i64>,
    /// It goes off at a time of its own (an absolute trigger: a snooze),
    /// the same for every occurrence.
    pub absolute: bool,
}

impl Event {
    /// When this event's (or occurrence's) reminders go off, those
    /// dismissed since left out (ACKNOWLEDGED at or after the time, RFC
    /// 9074 §6). `kept` is the lines its reminders other than the plain
    /// ones are in: an occurrence is copied without them, so its series'
    /// (or its own, for one changed on its own). A task's `alarms` are
    /// already its reminders before it's due (`task_alarms`).
    pub fn firings(&self, kept: &str) -> Vec<Firing> {
        self.firings_with(&kept_valarms(kept))
    }

    /// `firings`, with the kept reminders already read (`kept_valarms`):
    /// read once for every occurrence of a series.
    pub fn firings_with(&self, kept: &[Valarm]) -> Vec<Firing> {
        let mut out: Vec<Firing> = self
            .alarms
            .iter()
            .filter_map(|before| {
                let at = self.start - before;
                let state = self.alarm_state(*before);
                if state
                    .and_then(|s| s.acknowledged)
                    .is_some_and(|ack| ack >= at)
                {
                    return None;
                }
                Some(Firing {
                    at,
                    alarm: state.map(|s| s.uid.clone()).unwrap_or_default(),
                    before: Some(*before),
                    absolute: false,
                })
            })
            .collect();
        if self.task {
            return out;
        }
        for a in kept {
            if !a.shown_at_a_time() {
                continue;
            }
            let absolute = matches!(a.trigger, Some(Trigger::At(_)));
            for at in a.fires(self.start, self.end) {
                if a.acknowledged.is_some_and(|ack| ack >= at) {
                    continue;
                }
                out.push(Firing {
                    at,
                    alarm: a.uid.clone(),
                    before: None,
                    absolute,
                });
            }
        }
        out
    }
}

/// The reminders in an event's kept lines (`Event::kept`), read. Kept
/// lines without any (most, and those with large inline attachments
/// among them) are passed over without being split into lines.
pub fn kept_valarms(kept: &str) -> Vec<Valarm> {
    const BEGIN: &[u8] = b"BEGIN:VALARM";
    if !kept
        .as_bytes()
        .windows(BEGIN.len())
        .any(|w| w.eq_ignore_ascii_case(BEGIN))
    {
        return Vec::new();
    }
    let lines = unfold(kept);
    valarm_blocks(&lines)
        .into_iter()
        .map(Valarm::read)
        .collect()
}

/// Dismissing or snoozing a reminder that went off (`acknowledge`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dismissal {
    /// When it went off.
    pub fires: i64,
    /// Its UID, where it has one; else it's the one going off then.
    pub alarm: String,
    /// Now: what ACKNOWLEDGED says.
    pub now: i64,
    /// Snoozed rather than dismissed: until when, and the snooze
    /// reminder's new UID (also the original's, where it has none, with
    /// "-a" added).
    pub snooze: Option<(i64, String)>,
}

/// A VALARM block's place in a component's lines, and what it says.
struct Found {
    begin: usize,
    end: usize,
    alarm: Valarm,
}

/// `component` (a VEVENT or VTODO as text, or a calendar object holding
/// them) with the reminder `d` names dismissed or snoozed, RFC 9074 §6–§7:
///
/// * dismissed: ACKNOWLEDGED set on it; for a snooze reminder, also on
///   the one it snoozed, and the snooze reminder removed (§7 step 3b);
/// * snoozed: ACKNOWLEDGED set on the original (given a UID where it has
///   none), any earlier snooze of it removed, and a new reminder added
///   beside it at the time chosen, related to it by RELTYPE=SNOOZE.
///
/// `start` and `end` are the occurrence's (for a task, its DTSTART, else
/// when it's due, and when it's due), for reminders relative to them.
/// `None` where no reminder of it goes off then.
pub fn acknowledge(component: &str, start: i64, end: i64, d: &Dismissal) -> Option<String> {
    let lines = unfold(component);
    let mut found: Vec<Found> = Vec::new();
    // The components the reminders are in: depth 1 is VCALENDAR's, or an
    // event's own when given alone.
    let mut kinds: Vec<String> = Vec::new();
    let mut open: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        let upper = line.to_ascii_uppercase();
        if let Some(kind) = upper.strip_prefix("BEGIN:") {
            if kind == "VALARM"
                && kinds.last().is_some_and(|k| k == "VEVENT" || k == "VTODO")
                && open.is_none()
            {
                open = Some(i);
            }
            kinds.push(kind.to_owned());
        } else if let Some(kind) = upper.strip_prefix("END:") {
            kinds.pop();
            if kind == "VALARM"
                && kinds.last().is_some_and(|k| k == "VEVENT" || k == "VTODO")
                && let Some(begin) = open.take()
                && found.len() < MOST_ALARMS
            {
                found.push(Found {
                    begin,
                    end: i,
                    alarm: Valarm::read(&lines[begin..=i]),
                });
            }
        }
    }
    let by_uid = |uid: &str| {
        (!uid.is_empty())
            .then(|| found.iter().position(|f| f.alarm.uid == uid))
            .flatten()
    };
    let target = by_uid(&d.alarm).or_else(|| {
        found.iter().position(|f| {
            f.alarm.shown_at_a_time()
                && f.alarm.fires(start, end).contains(&d.fires)
                && f.alarm.acknowledged.is_none_or(|ack| ack < d.fires)
        })
    })?;
    // What happens to each block, by its place in `found`.
    let mut acknowledged: Vec<usize> = Vec::new();
    let mut removed: Vec<usize> = Vec::new();
    let mut uid_added: Option<(usize, String)> = None;
    let mut added: Option<(usize, String)> = None;
    let original = if found[target].alarm.snooze_of.is_empty() {
        Some(target)
    } else {
        by_uid(&found[target].alarm.snooze_of)
    };
    if let Some(o) = original {
        acknowledged.push(o);
    }
    if target != original.unwrap_or(usize::MAX) {
        // A snooze reminder: gone once acted on, dismissed or snoozed
        // again (§7 step 3b).
        removed.push(target);
    }
    if let Some((until, new_uid)) = &d.snooze {
        let original_uid = match original {
            Some(o) if !found[o].alarm.uid.is_empty() => found[o].alarm.uid.clone(),
            Some(o) => {
                let uid = format!("{new_uid}-a");
                uid_added = Some((o, uid.clone()));
                uid
            }
            None => found[target].alarm.snooze_of.clone(),
        };
        // Earlier snoozes of it, whatever became of them, give way.
        for (i, f) in found.iter().enumerate() {
            if f.alarm.snooze_of == original_uid && !removed.contains(&i) {
                removed.push(i);
            }
        }
        let from = original.unwrap_or(target);
        let description = [
            &found[from].alarm.description,
            &found[target].alarm.description,
        ]
        .into_iter()
        .find(|t| !t.is_empty())
        .cloned()
        .unwrap_or_else(|| t!("sync-ical-reminder").to_owned());
        let block = [
            "BEGIN:VALARM".to_owned(),
            format!("UID:{new_uid}"),
            "ACTION:DISPLAY".to_owned(),
            format!("DESCRIPTION:{}", escape(&description)),
            format!("TRIGGER;VALUE=DATE-TIME:{}", stamp(*until)),
            format!("RELATED-TO;RELTYPE=SNOOZE:{original_uid}"),
            "END:VALARM".to_owned(),
        ]
        .iter()
        .map(|l| fold(l))
        .collect::<String>();
        added = Some((from, block));
    }
    let mut out = String::with_capacity(component.len() + 256);
    let mut i = 0;
    while i < lines.len() {
        let Some(at) = found.iter().position(|f| f.begin == i) else {
            out.push_str(&fold(&lines[i]));
            i += 1;
            continue;
        };
        let f = &found[at];
        if !removed.contains(&at) {
            let ack = acknowledged.contains(&at);
            for (j, line) in lines[f.begin..=f.end].iter().enumerate() {
                let own = j > 0 && j < f.end - f.begin;
                if ack && own && split_line(line).is_some_and(|(n, ..)| n == "ACKNOWLEDGED") {
                    continue;
                }
                if j == f.end - f.begin && ack {
                    out.push_str(&fold(&format!("ACKNOWLEDGED:{}", stamp(d.now))));
                }
                out.push_str(&fold(line));
                if j == 0
                    && let Some((_, uid)) = uid_added.as_ref().filter(|(o, _)| *o == at)
                {
                    out.push_str(&fold(&format!("UID:{uid}")));
                }
            }
        }
        if let Some((_, block)) = added.as_ref().filter(|(from, _)| *from == at) {
            out.push_str(block);
        }
        i = f.end + 1;
    }
    Some(out)
}

/// A task's VTODO (`source`, as it came) with the reminder `d` names
/// dismissed or snoozed (`acknowledge`): reminders relative to its start
/// are to its DTSTART (to when it's due without one), as `task_alarms`
/// reads them.
pub fn acknowledge_task(source: &str, due: i64, d: &Dismissal) -> Option<String> {
    let start = super::own_start(source).map_or(due, |(t, ..)| t);
    acknowledge(source, start, due, d)
}

impl Event {
    /// The event with the reminder `d` names dismissed or snoozed
    /// (`acknowledge`), for an occurrence from `start` to `end`: written
    /// from its fields, edited, and its reminders read back. False where
    /// none of its reminders goes off then.
    pub fn acknowledge_alarm(&mut self, start: i64, end: i64, d: &Dismissal) -> bool {
        let text = write_event(self);
        let Some(edited) = acknowledge(&text, start, end, d) else {
            return false;
        };
        let wrapped = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{edited}END:VCALENDAR\r\n");
        let Some(again) = parse(&wrapped).events.into_iter().next() else {
            return false;
        };
        self.alarms = again.alarms;
        self.alarm_states = again.alarm_states;
        self.kept = again.kept;
        self.source.clear();
        true
    }

    /// Its default reminders (DEFAULT-ALARM) as the calendar's are now,
    /// `defaults` (seconds before the start), draft-daboo-valarm-extensions
    /// §11.2: a calendar's defaults stand in for those an event was given
    /// when made, and are what's written when it's next saved. An event
    /// without any keeps what it has. Whether anything changed.
    pub fn apply_default_alarms(&mut self, defaults: &[i64]) -> bool {
        let old: Vec<i64> = self
            .alarm_states
            .iter()
            .filter(|s| s.default && self.alarms.contains(&s.before))
            .map(|s| s.before)
            .collect();
        if old.is_empty() {
            return false;
        }
        let mut same = old.clone();
        same.sort_unstable();
        let mut now: Vec<i64> = defaults.to_vec();
        now.sort_unstable();
        now.dedup();
        if same == now {
            return false;
        }
        self.alarms.retain(|a| !old.contains(a));
        self.alarm_states.retain(|s| !old.contains(&s.before));
        for d in defaults {
            if self.alarms.contains(d) {
                continue;
            }
            self.alarms.push(*d);
            self.alarm_states.push(AlarmState {
                before: *d,
                default: true,
                ..Default::default()
            });
        }
        true
    }

    /// Marks its reminders as the calendar's defaults (an event made with
    /// them), so a change of the defaults later stands in for them.
    pub fn mark_default_alarms(&mut self) {
        for before in self.alarms.clone() {
            match self.alarm_states.iter_mut().find(|s| s.before == before) {
                Some(s) => s.default = true,
                None => self.alarm_states.push(AlarmState {
                    before,
                    default: true,
                    ..Default::default()
                }),
            }
        }
    }

    /// Whether any of its reminders is one of the calendar's defaults.
    pub fn has_default_alarms(&self) -> bool {
        self.alarm_states
            .iter()
            .any(|s| s.default && self.alarms.contains(&s.before))
            || self.no_default_alarm()
    }

    /// Whether it says its default reminder was taken off (a default
    /// VALARM with ACTION:NONE, draft-daboo-valarm-extensions §11.3).
    pub fn no_default_alarm(&self) -> bool {
        let lines = unfold(&self.kept);
        valarm_blocks(&lines).into_iter().any(|b| {
            let a = Valarm::read(b);
            a.action == "NONE" && a.default
        })
    }

    /// Says (or no longer says) that its default reminder was taken off:
    /// without it, the calendar's defaults would stand in for none.
    pub fn set_no_default_alarm(&mut self, on: bool) {
        let lines = unfold(&self.kept);
        let marker = |b: &[String]| {
            let a = Valarm::read(b);
            a.action == "NONE" && a.default
        };
        let mut out: Vec<String> = Vec::with_capacity(lines.len() + 6);
        let mut depth = 0usize;
        let mut i = 0;
        while i < lines.len() {
            let upper = lines[i].to_ascii_uppercase();
            if depth == 0 && upper == "BEGIN:VALARM" {
                let end = (i..lines.len())
                    .find(|&j| lines[j].eq_ignore_ascii_case("END:VALARM"))
                    .unwrap_or(lines.len() - 1);
                if !marker(&lines[i..=end]) {
                    out.extend(lines[i..=end].iter().cloned());
                }
                i = end + 1;
                continue;
            }
            if upper.starts_with("BEGIN:") {
                depth += 1;
            } else if upper.starts_with("END:") {
                depth = depth.saturating_sub(1);
            }
            out.push(lines[i].clone());
            i += 1;
        }
        if on {
            out.extend(
                [
                    "BEGIN:VALARM",
                    "ACTION:NONE",
                    &format!("TRIGGER;VALUE=DATE-TIME:{NEVER}"),
                    "DEFAULT-ALARM:TRUE",
                    "X-APPLE-DEFAULT-ALARM:TRUE",
                    "END:VALARM",
                ]
                .map(str::to_owned),
            );
        }
        self.kept = if out.is_empty() {
            String::new()
        } else {
            out.join("\r\n") + "\r\n"
        };
    }

    /// Its reminders on arriving at or leaving a place (PROXIMITY, RFC
    /// 9074 §8), each with its lines as they came.
    pub fn location_reminders(&self) -> Vec<LocationReminder> {
        let lines = unfold(&self.kept);
        valarm_blocks(&lines)
            .into_iter()
            .filter_map(|b| {
                let a = Valarm::read(b);
                (!a.proximity.is_empty()).then(|| LocationReminder {
                    kind: a.proximity,
                    places: a.places,
                    raw: b.join("\r\n"),
                })
            })
            .collect()
    }

    /// Replaces its reminders on arriving or leaving with `list`: those
    /// with their lines as they came (`raw`) written so, new ones made.
    pub fn set_location_reminders(&mut self, list: &[LocationReminder]) {
        let lines = unfold(&self.kept);
        let proximity: Vec<(usize, usize)> = {
            let mut out = Vec::new();
            let mut depth = 0usize;
            let mut start = None;
            for (i, l) in lines.iter().enumerate() {
                let upper = l.to_ascii_uppercase();
                if upper.starts_with("BEGIN:") {
                    if depth == 0 && upper == "BEGIN:VALARM" {
                        start = Some(i);
                    }
                    depth += 1;
                } else if upper.starts_with("END:") {
                    depth = depth.saturating_sub(1);
                    if depth == 0
                        && let Some(s) = start.take()
                        && !Valarm::read(&lines[s..=i]).proximity.is_empty()
                    {
                        out.push((s, i));
                    }
                }
            }
            out
        };
        let mut out: Vec<String> = Vec::with_capacity(lines.len());
        let mut i = 0;
        while i < lines.len() {
            if let Some((_, end)) = proximity.iter().find(|(s, _)| *s == i) {
                i = end + 1;
                continue;
            }
            out.push(lines[i].clone());
            i += 1;
        }
        for r in list {
            if r.raw.is_empty() {
                out.extend(r.lines(&self.summary));
            } else {
                out.extend(unfold(&r.raw));
            }
        }
        self.kept = if out.is_empty() {
            String::new()
        } else {
            out.join("\r\n") + "\r\n"
        };
    }
}

/// A reminder on arriving at or leaving places, or on connecting to or
/// disconnecting from a car (RFC 9074 §8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocationReminder {
    /// PROXIMITY: ARRIVE, DEPART, CONNECT, DISCONNECT, uppercase.
    pub kind: String,
    pub places: Vec<extended::Place>,
    /// Its VALARM's lines as they came (CRLF between them); empty for a
    /// new one.
    pub raw: String,
}

impl LocationReminder {
    /// A new one's VALARM, unfolded: shown with `summary`.
    fn lines(&self, summary: &str) -> Vec<String> {
        let description = if summary.trim().is_empty() {
            t!("sync-ical-reminder").to_owned()
        } else {
            summary.to_owned()
        };
        let mut out = vec![
            "BEGIN:VALARM".to_owned(),
            format!("UID:{}", uuid::Uuid::new_v4()),
            "ACTION:DISPLAY".to_owned(),
            format!("DESCRIPTION:{}", escape(&description)),
            format!("TRIGGER;VALUE=DATE-TIME:{NEVER}"),
            format!("PROXIMITY:{}", self.kind.to_ascii_uppercase()),
        ];
        for p in &self.places {
            out.extend(extended::place_lines(p));
        }
        out.push("END:VALARM".to_owned());
        out
    }
}

/// The reminders of a CalDAV default-alarm property (VALARMs alone,
/// draft-daboo-valarm-extensions §11.1): seconds before the start (for an
/// all-day event, before its day's midnight) of those to show at a time
/// relative to the start, in order. Empty for an empty property.
pub fn default_alarms_in(text: &str) -> Vec<i64> {
    let lines = unfold(text);
    let mut out = Vec::new();
    for block in valarm_blocks(&lines) {
        let a = Valarm::read(block);
        if !a.shown_at_a_time() {
            continue;
        }
        if let Some(Trigger::FromStart(d)) = a.trigger
            && !out.contains(&-d)
        {
            out.push(-d);
        }
    }
    out
}

/// The reminders of a CalDAV task default-alarm property
/// (`default-alarm-vtodo-*`): seconds before the task is due, of those to
/// show at a time relative to it (or to its start, which a new task
/// without one has as its due time), in order.
pub fn default_task_alarms_in(text: &str) -> Vec<i64> {
    let lines = unfold(text);
    let mut out = Vec::new();
    for block in valarm_blocks(&lines) {
        let a = Valarm::read(block);
        if !a.shown_at_a_time() {
            continue;
        }
        if let Some(Trigger::FromStart(d) | Trigger::FromEnd(d)) = a.trigger
            && !out.contains(&-d)
        {
            out.push(-d);
        }
    }
    out
}

/// A CalDAV task default-alarm property's value for `alarms` (seconds
/// before it's due): a display reminder each, relative to when it's due
/// (RFC 5545 §3.8.6.3: a VTODO without DTSTART has them so).
pub fn default_task_alarms_text(alarms: &[i64]) -> String {
    alarms
        .iter()
        .map(|before| {
            format!(
                "BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:{}\r\nTRIGGER;RELATED=END:{}\r\nEND:VALARM\r\n",
                escape(t!("sync-ical-reminder")),
                super::trigger(*before)
            )
        })
        .collect()
}

/// A CalDAV default-alarm property's value for `alarms` (seconds before
/// the start): a display reminder each. Empty for none (no defaults).
pub fn default_alarms_text(alarms: &[i64]) -> String {
    alarms
        .iter()
        .map(|before| {
            format!(
                "BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:{}\r\nTRIGGER:{}\r\nEND:VALARM\r\n",
                escape(t!("sync-ical-reminder")),
                super::trigger(*before)
            )
        })
        .collect()
}

#[cfg(test)]
#[path = "alarms_tests.rs"]
mod tests;
