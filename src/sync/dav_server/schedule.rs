//! CalDAV scheduling (RFC 6638 §3): what an app writes to a calendar is
//! scheduled by the server, as apps expect of a server saying
//! `calendar-auto-schedule`, where the repository sends iTIP messages
//! (`Repository::schedules`; Picacho by iMIP, from the account of the
//! address).
//!
//! As the organizer (ORGANIZER is one of `addresses`): a new event or task
//! invites its attendees (REQUEST); a change invites again those whose
//! part of it changed, those added, and those named with
//! `SCHEDULE-FORCE-SEND=REQUEST`; attendees taken off and every attendee
//! of one deleted are told it's cancelled (CANCEL). As an attendee: a
//! change of one's own PARTSTAT answers the organizer (REPLY), and
//! deleting one declines it, unless `Schedule-Reply: F`. Each attendee's
//! part is the components naming them; a repeat they're left out of is an
//! EXDATE of theirs. `SCHEDULE-AGENT` other than SERVER on the ORGANIZER
//! or an ATTENDEE leaves it to the app. The result goes in the kept copy
//! as `SCHEDULE-STATUS` (RFC 6638 §3.2.9), on the attendees told or on
//! the organizer answered; what an app gives of it, and of
//! `SCHEDULE-FORCE-SEND`, isn't kept.
//!
//! An item with an ORGANIZER has a `Schedule-Tag` (§3.2.10): a hash of
//! what scheduling changes, so attendees' answers (PARTSTAT), alarms and
//! stamps leave it as it is; `If-Schedule-Tag-Match` (§8.3) holds a PUT
//! or DELETE to it.
//!
//! Messages arriving go to Picacho's mail, not to the scheduling inbox,
//! which stays empty: Picacho shows and answers them there.
use super::*;
use crate::sync::ical::{fold, unfold};

/// The most people one item's change is sent to; more is refused (403
/// `max-attendees-per-instance`).
pub const MAX_RECIPIENTS: usize = 100;
/// The most components of an item scheduled.
const MAX_COMPONENTS: usize = 1_000;

/// A content line's name and parameters split where no quote holds them,
/// and its value.
fn parts(line: &str) -> (Vec<&str>, &str) {
    let mut quoted = false;
    let mut cuts = Vec::new();
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => cuts.push(i),
            ':' if !quoted => {
                let head = &line[..i];
                let mut out = Vec::with_capacity(cuts.len() + 1);
                let mut at = 0;
                for cut in cuts {
                    out.push(&head[at..cut]);
                    at = cut + 1;
                }
                out.push(&head[at..]);
                return (out, &line[i + 1..]);
            }
            _ => {}
        }
    }
    (vec![line], "")
}

fn name(line: &str) -> String {
    parts(line).0[0].trim().to_ascii_uppercase()
}

fn param(line: &str, wanted: &str) -> Option<String> {
    parts(line).0.into_iter().skip(1).find_map(|p| {
        let (k, v) = p.split_once('=')?;
        k.trim()
            .eq_ignore_ascii_case(wanted)
            .then(|| v.trim().trim_matches('"').to_owned())
    })
}

/// `line` without the parameters `drop` names.
fn without_params(line: &str, drop: &[&str]) -> String {
    let (head, value) = parts(line);
    let mut out = head[0].to_owned();
    for p in &head[1..] {
        let key = p.split_once('=').map_or(*p, |(k, _)| k).trim();
        if !drop.iter().any(|d| key.eq_ignore_ascii_case(d)) {
            out.push(';');
            out.push_str(p);
        }
    }
    out.push(':');
    out.push_str(value);
    out
}

/// `line` with parameter `key` set to `value` (in place of any it had).
fn with_param(line: &str, key: &str, value: &str) -> String {
    let (head, rest) = parts(line);
    let mut out = format!("{};{key}={value}", head[0]);
    for p in &head[1..] {
        let k = p.split_once('=').map_or(*p, |(k, _)| k).trim();
        if !k.eq_ignore_ascii_case(key) {
            out.push(';');
            out.push_str(p);
        }
    }
    out.push(':');
    out.push_str(rest);
    out
}

/// A calendar user's address as compared: `mailto:` left out, lower case.
fn address(value: &str) -> String {
    let v = value.trim();
    let v = match v.get(..7) {
        Some(p) if p.eq_ignore_ascii_case("mailto:") => &v[7..],
        _ => v,
    };
    v.to_lowercase()
}

/// Who an ORGANIZER or ATTENDEE line names, and how they're scheduled.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Party {
    address: String,
    /// `SCHEDULE-AGENT`, upper case: SERVER where it says none.
    agent: String,
    partstat: String,
    force: String,
}

impl Party {
    fn of(line: &str) -> Self {
        let upper = |k: &str, default: &str| {
            param(line, k).map_or_else(|| default.to_owned(), |v| v.to_ascii_uppercase())
        };
        Party {
            address: address(parts(line).1),
            agent: upper("SCHEDULE-AGENT", "SERVER"),
            partstat: upper("PARTSTAT", "NEEDS-ACTION"),
            force: upper("SCHEDULE-FORCE-SEND", ""),
        }
    }
    fn by_server(&self) -> bool {
        self.agent == "SERVER"
    }
}

/// An event or task of an item: its lines, BEGIN to END, with what's
/// inside it.
#[derive(Clone, Debug)]
struct Comp {
    lines: Vec<String>,
}

impl Comp {
    /// Its own properties (not those of its alarms), by index.
    fn own(&self) -> impl Iterator<Item = (usize, &String)> {
        let last = self.lines.len().saturating_sub(1);
        let mut depth = 0usize;
        self.lines.iter().enumerate().filter(move |(i, l)| {
            if *i == 0 || *i == last {
                return false;
            }
            match name(l).as_str() {
                "BEGIN" => {
                    depth += 1;
                    false
                }
                "END" => {
                    depth = depth.saturating_sub(1);
                    false
                }
                _ => depth == 0,
            }
        })
    }
    fn prop(&self, wanted: &str) -> Option<&String> {
        self.own().find(|(_, l)| name(l) == wanted).map(|(_, l)| l)
    }
    /// Its RECURRENCE-ID as written (None: the master).
    fn rid(&self) -> Option<String> {
        self.prop("RECURRENCE-ID")
            .map(|l| parts(l).1.trim().to_ascii_uppercase())
    }
    fn organizer(&self) -> Option<Party> {
        self.prop("ORGANIZER").map(|l| Party::of(l))
    }
    fn attendees(&self) -> Vec<Party> {
        self.own()
            .filter(|(_, l)| name(l) == "ATTENDEE")
            .map(|(_, l)| Party::of(l))
            .collect()
    }
    fn attendee(&self, who: &str) -> Option<Party> {
        self.attendees().into_iter().find(|p| p.address == who)
    }
    /// Its lines with `change` made to each of its own.
    fn map_own(&self, mut change: impl FnMut(&str) -> Option<String>) -> Comp {
        let mut own = vec![false; self.lines.len()];
        for (i, _) in self.own() {
            own[i] = true;
        }
        let lines = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(i, l)| if own[i] { change(l) } else { Some(l.clone()) })
            .collect();
        Comp { lines }
    }
    /// Its lines without the components inside it (alarms).
    fn without_alarms(&self) -> Comp {
        let mut lines = vec![self.lines[0].clone()];
        lines.extend(self.own().map(|(_, l)| l.clone()));
        lines.extend(self.lines.last().cloned());
        Comp { lines }
    }
    /// A property put before its END.
    fn push(&mut self, line: String) {
        let at = self.lines.len().saturating_sub(1);
        // Before any alarm, as properties come first.
        let at = self
            .lines
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, l)| name(l) == "BEGIN")
            .map_or(at, |(i, _)| i);
        self.lines.insert(at, line);
    }
}

/// An item's text read for scheduling: the VCALENDAR's own properties,
/// its time zones, and its events and tasks.
#[derive(Clone, Debug, Default)]
struct Object {
    head: Vec<String>,
    zones: Vec<Vec<String>>,
    comps: Vec<Comp>,
    /// Each component's index by its RECURRENCE-ID (None: the master),
    /// the first of each.
    by_rid: std::collections::HashMap<Option<String>, usize>,
}

impl Object {
    fn read(text: &str) -> Self {
        let mut out = Object::default();
        let mut depth = 0usize;
        let mut open: Option<(String, Vec<String>)> = None;
        for l in unfold(text) {
            let n = name(&l);
            let what = parts(&l).1.trim().to_ascii_uppercase();
            if n == "BEGIN" {
                depth += 1;
                if depth == 2 {
                    open = Some((what, vec![l]));
                    continue;
                }
            }
            match open.as_mut() {
                Some((_, lines)) => lines.push(l.clone()),
                None if depth == 1 && n != "BEGIN" && n != "END" => out.head.push(l.clone()),
                None => {}
            }
            if n == "END" {
                if depth == 2
                    && let Some((kind, lines)) = open.take()
                {
                    match kind.as_str() {
                        "VTIMEZONE" => out.zones.push(lines),
                        "VEVENT" | "VTODO" if out.comps.len() < MAX_COMPONENTS => {
                            out.comps.push(Comp { lines })
                        }
                        _ => {}
                    }
                }
                depth = depth.saturating_sub(1);
            }
        }
        for (i, c) in out.comps.iter().enumerate() {
            out.by_rid.entry(c.rid()).or_insert(i);
        }
        out
    }
    fn organizer(&self) -> Option<Party> {
        self.comps.iter().find_map(Comp::organizer)
    }
    /// The component of repeat `rid` (None: the master).
    fn at(&self, rid: Option<&str>) -> Option<&Comp> {
        self.by_rid
            .get(&rid.map(str::to_owned))
            .map(|i| &self.comps[*i])
    }
    fn master(&self) -> Option<&Comp> {
        self.at(None)
    }
    /// Those attendees the server schedules, the organizer left out.
    fn recipients(&self, organizer: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .comps
            .iter()
            .flat_map(Comp::attendees)
            .filter(|p| p.by_server() && p.address != organizer && !p.address.is_empty())
            .map(|p| p.address)
            .collect();
        out.sort();
        out.dedup();
        out
    }
    /// Recipient `who`'s part: the components naming them, the master's
    /// repeats they're left out of as its EXDATEs; alarms left out.
    fn part_of(&self, who: &str) -> Vec<Comp> {
        self.part(who, true)
    }
    /// `part_of`, with the EXDATEs of repeats `who` is left out of where
    /// `exdates`.
    fn part(&self, who: &str, exdates: bool) -> Vec<Comp> {
        let named = |c: &Comp| c.attendee(who).is_some_and(|p| p.by_server());
        let in_master = self.master().is_some_and(named);
        let mut out = Vec::new();
        for c in &self.comps {
            if !named(c) {
                continue;
            }
            let mut c = c.without_alarms();
            if exdates && in_master && c.rid().is_none() {
                for skipped in self.comps.iter().filter(|o| o.rid().is_some() && !named(o)) {
                    if let Some(rid) = skipped.prop("RECURRENCE-ID") {
                        let (head, value) = parts(rid);
                        let params: String = head[1..]
                            .iter()
                            .filter(|p| !p.trim().to_ascii_uppercase().starts_with("RANGE="))
                            .map(|p| format!(";{p}"))
                            .collect();
                        c.push(format!("EXDATE{params}:{}", value.trim()));
                    }
                }
            }
            out.push(c);
        }
        out
    }
    /// The values the master leaves out (EXDATE), upper case.
    fn exdates(&self) -> std::collections::HashSet<String> {
        self.master()
            .map(|m| {
                m.own()
                    .filter(|(_, l)| name(l) == "EXDATE")
                    .flat_map(|(_, l)| {
                        parts(l)
                            .1
                            .split(',')
                            .map(|v| v.trim().to_ascii_uppercase())
                            .collect::<Vec<_>>()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
    /// Whether `who` takes part in repeat `rid` (a RECURRENCE-ID value):
    /// named in its override where it has one, else in the master, but
    /// for a repeat left out.
    fn takes_part(
        &self,
        who: &str,
        rid: &str,
        exdates: &std::collections::HashSet<String>,
    ) -> bool {
        let named = |c: &Comp| c.attendee(who).is_some_and(|p| p.by_server());
        match self.at(Some(rid)) {
            Some(c) => named(c),
            None => self.master().is_some_and(named) && !exdates.contains(rid),
        }
    }
    /// The repeats with an override, here or in `other`.
    fn rids_with(&self, other: &Object) -> Vec<String> {
        let mut out: Vec<String> = self
            .by_rid
            .keys()
            .chain(other.by_rid.keys())
            .filter_map(Clone::clone)
            .collect();
        out.sort();
        out.dedup();
        out
    }
    /// Repeat `rid` of this item as cancelled for `who` (RFC 5546
    /// §3.2.5, one instance): its override, else the master's details at
    /// that time.
    fn cancelled_repeat(&self, who: &str, rid: &str) -> Option<Comp> {
        const KEPT: &[&str] = &["UID", "SEQUENCE", "SUMMARY", "ORGANIZER"];
        let base = self.at(Some(rid)).or_else(|| self.master())?;
        let mut lines = vec![base.lines[0].clone()];
        let mut attendee = None;
        let mut start_params = String::new();
        for (_, l) in base.own() {
            let n = name(l);
            if KEPT.contains(&n.as_str()) {
                lines.push(l.clone());
            } else if n == "ATTENDEE" && address(parts(l).1) == who {
                attendee = Some(l.clone());
            } else if n == "DTSTART" {
                start_params = parts(l).0[1..].iter().map(|p| format!(";{p}")).collect();
            }
        }
        lines.push(format!("RECURRENCE-ID{start_params}:{rid}"));
        lines.push(format!("DTSTART{start_params}:{rid}"));
        lines.push(attendee.unwrap_or_else(|| format!("ATTENDEE:mailto:{who}")));
        lines.push("STATUS:CANCELLED".into());
        lines.extend(base.lines.last().cloned());
        Some(Comp { lines })
    }
}

/// What of a part scheduling compares: the lines but stamps, answers and
/// what the server writes.
fn signature(part: &[Comp]) -> Vec<String> {
    let mut out = Vec::new();
    for c in part {
        for l in &c.lines {
            match name(l).as_str() {
                "DTSTAMP" | "LAST-MODIFIED" => {}
                "ATTENDEE" | "ORGANIZER" => out.push(without_params(
                    l,
                    &["PARTSTAT", "RSVP", "SCHEDULE-STATUS", "SCHEDULE-FORCE-SEND"],
                )),
                _ => out.push(l.clone()),
            }
        }
    }
    out.sort();
    out
}

/// The Schedule-Tag of item text `text`: None where it has no ORGANIZER.
pub(super) fn tag(text: &str) -> Option<String> {
    use sha2::Digest;
    let o = Object::read(text);
    o.organizer()?;
    let comps: Vec<Comp> = o.comps.iter().map(Comp::without_alarms).collect();
    let digest = sha2::Sha256::digest(signature(&comps).join("\n").as_bytes());
    let hex: String = digest.iter().take(12).map(|b| format!("{b:02x}")).collect();
    Some(format!("\"{hex}\""))
}

/// Whether `If-Schedule-Tag-Match` (where sent, and tags are given)
/// holds for item text `text` (None: there's none of the name).
pub(super) fn tag_matches(repo: &dyn Repository, r: &Request, text: Option<&str>) -> bool {
    let Some(wanted) = r.if_schedule_tag_match.as_deref().map(str::trim) else {
        return true;
    };
    if !repo.schedules() {
        return true;
    }
    text.and_then(tag).is_some_and(|t| t == wanted)
}

/// Whose an item is to schedule, as asked by the calendar user.
enum Role {
    /// The organizer, by address.
    Organizer(String),
    /// An attendee, by address, answering the organizer.
    Attendee(String, String),
}

fn role(repo: &dyn Repository, o: &Object) -> Option<Role> {
    let organizer = o.organizer()?;
    if organizer.address.is_empty() {
        return None;
    }
    let mine: Vec<String> = repo.addresses().iter().map(|a| address(a)).collect();
    if mine.contains(&organizer.address) {
        return organizer
            .by_server()
            .then_some(Role::Organizer(organizer.address));
    }
    if !organizer.by_server() {
        return None;
    }
    let me = o
        .comps
        .iter()
        .flat_map(Comp::attendees)
        .find(|p| mine.contains(&p.address))?;
    me.by_server()
        .then_some(Role::Attendee(me.address, organizer.address))
}

/// A message to send, and to whom.
struct Message {
    method: &'static str,
    from: String,
    to: Vec<String>,
    comps: Vec<Comp>,
}

/// What a change schedules, and where the outcome is written.
pub(super) struct Plan {
    messages: Vec<Message>,
    /// Statuses go on the ORGANIZER (an attendee's answer) rather than the
    /// ATTENDEEs told.
    on_organizer: bool,
    /// Statuses the kept copy had, by address, for those not told now.
    before: Vec<(String, String)>,
    /// The item's VCALENDAR properties and time zones, for the messages.
    head: Vec<String>,
    zones: Vec<Vec<String>>,
    /// More recipients than `MAX_RECIPIENTS`: nothing's worked out.
    too_many: bool,
}

impl Plan {
    fn new(o: &Object, messages: Vec<Message>, on_organizer: bool) -> Self {
        Plan {
            messages,
            on_organizer,
            before: Vec::new(),
            head: o.head.clone(),
            zones: o.zones.clone(),
            too_many: false,
        }
    }
}

fn statuses_in(o: &Object) -> Vec<(String, String)> {
    o.comps
        .iter()
        .flat_map(|c| c.own().map(|(_, l)| l.clone()).collect::<Vec<_>>())
        .filter(|l| matches!(name(l).as_str(), "ATTENDEE" | "ORGANIZER"))
        .filter_map(|l| Some((address(parts(&l).1), param(&l, "SCHEDULE-STATUS")?)))
        .collect()
}

/// What writing `after` over `before` (None: a new item) schedules; None
/// where it isn't the server's to schedule.
fn plan_change(repo: &dyn Repository, before: Option<&str>, after: &str) -> Option<Plan> {
    let now = Object::read(after);
    let was = before.map(Object::read);
    let role = role(repo, &now)?;
    let kept = was.as_ref().map(statuses_in).unwrap_or_default();
    let mut plan = match role {
        Role::Organizer(me) => {
            let mut messages = Vec::new();
            let recipients = now.recipients(&me);
            let gone: Vec<String> = was
                .as_ref()
                .map(|w| w.recipients(&me))
                .unwrap_or_default()
                .into_iter()
                .filter(|who| !recipients.contains(who))
                .collect();
            // Counted before anyone's part is worked out.
            if recipients.len() + gone.len() > MAX_RECIPIENTS {
                let mut plan = Plan::new(&now, Vec::new(), false);
                plan.too_many = true;
                return Some(plan);
            }
            let now_exdates = now.exdates();
            let was_exdates = was.as_ref().map(Object::exdates).unwrap_or_default();
            for who in &recipients {
                let part = now.part_of(who);
                let forced = now
                    .comps
                    .iter()
                    .filter_map(|c| c.attendee(who))
                    .any(|p| p.force == "REQUEST");
                // Repeats they took part in and no longer do: cancelled
                // one by one, not invited to again.
                let dropped: Vec<String> = was
                    .as_ref()
                    .map(|w| {
                        w.rids_with(&now)
                            .into_iter()
                            .filter(|rid| {
                                w.takes_part(who, rid, &was_exdates)
                                    && !now.takes_part(who, rid, &now_exdates)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                // Repeats they're back in count as a change.
                let rejoined = was.as_ref().is_some_and(|w| {
                    w.rids_with(&now).iter().any(|rid| {
                        !w.takes_part(who, rid, &was_exdates)
                            && now.takes_part(who, rid, &now_exdates)
                    })
                });
                let changed = rejoined
                    || was.as_ref().is_none_or(|w| {
                        let before: Vec<Comp> = w
                            .part(who, false)
                            .into_iter()
                            .filter(|c| c.rid().is_none_or(|r| !dropped.contains(&r)))
                            .collect();
                        signature(&before) != signature(&now.part(who, false))
                    });
                if changed || forced {
                    add(&mut messages, "REQUEST", &me, who, part);
                }
                if let Some(w) = &was {
                    let repeats: Vec<Comp> = dropped
                        .iter()
                        .filter_map(|rid| w.cancelled_repeat(who, rid))
                        .collect();
                    add(&mut messages, "CANCEL", &me, who, repeats);
                }
            }
            if let Some(w) = &was {
                for who in &gone {
                    add(&mut messages, "CANCEL", &me, who, cancelled(w.part_of(who)));
                }
            }
            Plan::new(&now, messages, false)
        }
        Role::Attendee(me, organizer) => {
            // One's earlier answer for each repeat (None: the master).
            let earlier: std::collections::HashMap<Option<String>, Party> = was
                .as_ref()
                .map(|w| {
                    w.comps
                        .iter()
                        .filter_map(|x| Some((x.rid(), x.attendee(&me)?)))
                        .collect()
                })
                .unwrap_or_default();
            let answer = |c: &Comp| -> Option<Comp> {
                let mine = c.attendee(&me)?;
                let earlier = earlier
                    .get(&c.rid())
                    .or_else(|| earlier.get(&None))
                    .cloned();
                let before = earlier.map_or_else(|| "NEEDS-ACTION".to_owned(), |p| p.partstat);
                (mine.partstat != before || mine.force == "REPLY").then(|| reply(c, &me, None))
            };
            let comps: Vec<Comp> = now.comps.iter().filter_map(answer).collect();
            let mut messages = Vec::new();
            if !comps.is_empty() {
                messages.push(Message {
                    method: "REPLY",
                    from: me,
                    to: vec![organizer],
                    comps,
                });
            }
            Plan::new(&now, messages, true)
        }
    };
    plan.before = kept;
    Some(plan)
}

/// Adds `part` for `who` to the message of `method` carrying the same,
/// else as a message of its own.
fn add(messages: &mut Vec<Message>, method: &'static str, from: &str, who: &str, part: Vec<Comp>) {
    if part.is_empty() {
        return;
    }
    let same = messages
        .iter_mut()
        .find(|m| m.method == method && signature(&m.comps) == signature(&part));
    match same {
        Some(m) => m.to.push(who.to_owned()),
        None => messages.push(Message {
            method,
            from: from.to_owned(),
            to: vec![who.to_owned()],
            comps: part,
        }),
    }
}

/// A part as cancelled (RFC 5546 §3.2.5).
fn cancelled(part: Vec<Comp>) -> Vec<Comp> {
    part.into_iter()
        .map(|c| {
            let mut c = c.map_own(|l| (name(l) != "STATUS").then(|| l.to_owned()));
            c.push("STATUS:CANCELLED".into());
            c
        })
        .collect()
}

/// An attendee's answer for one component (RFC 5546 §3.2.3): what says
/// which it is, the organizer, and their own ATTENDEE, with `partstat` in
/// place of theirs where given.
fn reply(c: &Comp, me: &str, partstat: Option<&str>) -> Comp {
    const KEPT: &[&str] = &[
        "UID",
        "RECURRENCE-ID",
        "SEQUENCE",
        "DTSTART",
        "DTEND",
        "DUE",
        "DURATION",
        "SUMMARY",
        "ORGANIZER",
    ];
    let mut lines = vec![c.lines[0].clone()];
    for (_, l) in c.own() {
        let n = name(l);
        if KEPT.contains(&n.as_str()) {
            lines.push(l.clone());
        } else if n == "ATTENDEE" && address(parts(l).1) == me {
            let l = without_params(l, &["RSVP"]);
            lines.push(match partstat {
                Some(p) => with_param(&l, "PARTSTAT", p),
                None => l,
            });
        }
    }
    lines.push(c.lines.last().cloned().unwrap_or_default());
    Comp { lines }
}

/// The iTIP text of a message (RFC 5546): METHOD, the item's time zones,
/// the components stamped now and without what only the server reads.
fn itip(plan: &Plan, m: &Message) -> String {
    let (head, zones) = (&plan.head, &plan.zones);
    let now = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let mut lines = vec!["BEGIN:VCALENDAR".to_owned()];
    lines.extend(
        head.iter()
            .filter(|l| !matches!(name(l).as_str(), "METHOD" | "VERSION"))
            .cloned(),
    );
    if !head.iter().any(|l| name(l) == "PRODID") {
        lines.push("PRODID:-//Pinal Technologies//Picacho//EN".into());
    }
    lines.push("VERSION:2.0".into());
    lines.push(format!("METHOD:{}", m.method));
    for z in zones {
        lines.extend(z.iter().cloned());
    }
    for c in &m.comps {
        let mut c = c.map_own(|l| match name(l).as_str() {
            "DTSTAMP" => None,
            "ATTENDEE" | "ORGANIZER" => Some(without_params(
                l,
                &["SCHEDULE-STATUS", "SCHEDULE-FORCE-SEND", "SCHEDULE-AGENT"],
            )),
            _ => Some(l.to_owned()),
        });
        c.push(format!("DTSTAMP:{now}"));
        lines.extend(c.lines);
    }
    lines.push("END:VCALENDAR".into());
    lines.iter().map(|l| fold(l)).collect()
}

/// `text` as kept: what an app gives of SCHEDULE-STATUS and
/// SCHEDULE-FORCE-SEND left out, the statuses the copy had kept for those
/// not told now, and `told`'s put where they go.
fn stamped(text: &str, plan: &Plan, told: &[(String, String)]) -> String {
    let by_address = |list: &'_ [(String, String)]| {
        let mut map = std::collections::HashMap::new();
        for (a, s) in list {
            map.entry(a.clone()).or_insert_with(|| s.clone());
        }
        map
    };
    let (told, before) = (by_address(told), by_address(&plan.before));
    let mut depth = 0usize;
    let mut out = Vec::new();
    for l in unfold(text) {
        let n = name(&l);
        match n.as_str() {
            "BEGIN" => depth += 1,
            "END" => depth = depth.saturating_sub(1),
            _ => {}
        }
        let party = depth == 2 && matches!(n.as_str(), "ATTENDEE" | "ORGANIZER");
        if !party {
            out.push(l);
            continue;
        }
        let mut line = without_params(&l, &["SCHEDULE-STATUS", "SCHEDULE-FORCE-SEND"]);
        let who = address(parts(&line).1);
        let goes_here = (n == "ORGANIZER") == plan.on_organizer;
        let status = told
            .get(&who)
            .filter(|_| goes_here)
            .or_else(|| before.get(&who));
        if let Some(s) = status {
            line = with_param(&line, "SCHEDULE-STATUS", s);
        }
        out.push(line);
    }
    out.iter().map(|l| fold(l)).collect()
}

/// A change about to be written: what it schedules and the text kept
/// with each recipient's status as sent (`1.1`, RFC 6638 §3.2.9); the
/// text as given where nothing's the server's to schedule. Err: the
/// refusal (too many recipients).
pub(super) fn before_write(
    repo: &dyn Repository,
    before: Option<&str>,
    after: &str,
) -> Result<(Option<Plan>, String), Response> {
    if !repo.schedules() {
        return Ok((None, after.to_owned()));
    }
    let Some(plan) = plan_change(repo, before, after) else {
        return Ok((None, after.to_owned()));
    };
    if plan.too_many {
        return Err(refused(403, "<c:max-attendees-per-instance/>"));
    }
    let sent: Vec<(String, String)> = plan
        .messages
        .iter()
        .flat_map(|m| m.to.iter().map(|t| (t.clone(), SENT.to_owned())))
        .collect();
    let text = stamped(after, &plan, &sent);
    Ok((Some(plan), text))
}

/// Sent, not known to have been delivered (RFC 6638 §3.2.9).
pub const SENT: &str = "1.1";
/// Couldn't be delivered.
pub const FAILED: &str = "5.1";
/// Not a calendar user a message can reach.
pub const INVALID: &str = "3.7";

/// Sends what `plan` schedules for item `name` of collection `id`, just
/// written as `given` (ETag `etag`): each recipient's status. Where one
/// differs from `1.1`, the copy is written again with it; its ETag then.
pub(super) fn send(
    repo: &dyn Repository,
    id: &str,
    name: &str,
    plan: &Plan,
    given: &str,
    etag: String,
) -> Result<String> {
    if plan.messages.is_empty() {
        return Ok(etag);
    }
    let told = deliver_all(repo, id, plan);
    if told.iter().all(|(_, s)| s == SENT) {
        return Ok(etag);
    }
    let text = stamped(given, plan, &told);
    match repo.write(id, name, &text, &Condition::Match(etag.clone())) {
        Ok(e) => Ok(e),
        // Changed meanwhile: what was sent stands, the copy as it is.
        Err(e) if e.downcast_ref::<Precondition>().is_some() => Ok(etag),
        Err(e) => Err(e),
    }
}

fn deliver_all(repo: &dyn Repository, id: &str, plan: &Plan) -> Vec<(String, String)> {
    let mut told = Vec::new();
    for m in &plan.messages {
        let outgoing = Outgoing {
            method: m.method.to_owned(),
            from: m.from.clone(),
            to: m.to.clone(),
            text: itip(plan, m),
        };
        let answered = repo.deliver(id, &outgoing).unwrap_or_default();
        for who in &m.to {
            let status = answered
                .iter()
                .find(|(a, _)| address(a) == *who)
                .map(|(_, s)| s.clone())
                .filter(|s| valid_status(s))
                .unwrap_or_else(|| FAILED.to_owned());
            told.push((who.clone(), status));
        }
    }
    told
}

/// Whether `s` is a status code as SCHEDULE-STATUS carries it (`2.0`).
fn valid_status(s: &str) -> bool {
    let mut it = s.split('.');
    let class = it.next().and_then(|c| c.parse::<u8>().ok());
    matches!(class, Some(1..=5))
        && it.all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()))
        && s.len() <= 11
}

/// What deleting item text `text` schedules: its attendees told it's
/// cancelled where it's the calendar user's to organize; the organizer
/// told it's declined where the user's invited, unless `Schedule-Reply:
/// F` (§8.1). Sent before it's removed; the outcome goes nowhere.
pub(super) fn on_delete(
    repo: &dyn Repository,
    r: Option<&Request>,
    id: &str,
    text: &str,
) -> Result<()> {
    if !repo.schedules() {
        return Ok(());
    }
    let o = Object::read(text);
    let Some(role) = role(repo, &o) else {
        return Ok(());
    };
    let mut messages = Vec::new();
    match role {
        Role::Organizer(me) => {
            let recipients = o.recipients(&me);
            if recipients.len() > MAX_RECIPIENTS {
                return Ok(());
            }
            for who in recipients {
                add(
                    &mut messages,
                    "CANCEL",
                    &me,
                    &who,
                    cancelled(o.part_of(&who)),
                );
            }
        }
        Role::Attendee(me, organizer) => {
            let quiet = r
                .and_then(|r| r.schedule_reply.as_deref())
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("F"));
            let comps: Vec<Comp> = o
                .comps
                .iter()
                .filter(|c| c.attendee(&me).is_some_and(|p| p.partstat != "DECLINED"))
                .map(|c| reply(c, &me, Some("DECLINED")))
                .collect();
            if !quiet && !comps.is_empty() {
                messages.push(Message {
                    method: "REPLY",
                    from: me,
                    to: vec![organizer],
                    comps,
                });
            }
        }
    }
    let plan = Plan::new(&o, messages, false);
    deliver_all(repo, id, &plan);
    Ok(())
}

/// A content line as compared for an attendee's change: its name, its
/// parameters sorted (what only the server writes left out), its value.
fn canonical(line: &str) -> String {
    let (head, value) = parts(line);
    let mut params: Vec<String> = head[1..]
        .iter()
        .filter_map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            let k = k.trim().to_ascii_uppercase();
            (!matches!(k.as_str(), "SCHEDULE-STATUS" | "SCHEDULE-FORCE-SEND"))
                .then(|| format!("{k}={}", v.trim()))
        })
        .collect();
    params.sort();
    format!(
        "{};{}:{}",
        head[0].trim().to_ascii_uppercase(),
        params.join(";"),
        value.trim()
    )
}

/// What of a component an attendee `me` may not change (RFC 6638
/// §3.2.2.1): its properties but stamps, SEQUENCE, TRANSP, a task's
/// PERCENT-COMPLETE and COMPLETED, `X-` ones, their own ATTENDEE, the
/// delegates they add, and those `skip` names; alarms aren't in it.
fn organizers_part(c: &Comp, me: &str, skip: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = c
        .own()
        .filter(|(_, l)| {
            let n = name(l);
            if n.starts_with("X-")
                || skip.contains(&n.as_str())
                || matches!(
                    n.as_str(),
                    "DTSTAMP"
                        | "LAST-MODIFIED"
                        | "CREATED"
                        | "SEQUENCE"
                        | "TRANSP"
                        | "PERCENT-COMPLETE"
                        | "COMPLETED"
                )
            {
                return false;
            }
            if n == "ATTENDEE" {
                let own = address(parts(l).1) == me;
                let delegate = param(l, "DELEGATED-FROM").is_some_and(|f| {
                    f.split(',')
                        .any(|f| address(f.trim().trim_matches('"')) == me)
                });
                return !own && !delegate;
            }
            true
        })
        .map(|(_, l)| canonical(l))
        .collect();
    out.sort();
    out
}

/// Whether writing `after` over `before` changes only what an attendee
/// may (RFC 6638 §3.2.2.1), where the copy kept is one the calendar user
/// is invited to and the server schedules: their own answer, alarms,
/// TRANSP, a task's progress, `X-` properties; a repeat left out
/// (EXDATE, or its override taken away for one) or one of their own
/// added (an override of the master's repeat, at its time). False where
/// anything else changed.
pub(super) fn attendee_may_write(repo: &dyn Repository, before: &str, after: &str) -> bool {
    if !repo.schedules() {
        return true;
    }
    let was = Object::read(before);
    let Some(Role::Attendee(me, _)) = role(repo, &was) else {
        return true;
    };
    let now = Object::read(after);
    let has_me = |c: &Comp| c.attendee(&me).is_some();
    let was_exdates = was.exdates();
    let now_exdates = now.exdates();
    if !was_exdates.is_subset(&now_exdates) {
        return false;
    }
    // The master and the overrides there were.
    for w in &was.comps {
        let rid = w.rid();
        match now.at(rid.as_deref()) {
            Some(c) => {
                if has_me(c) != has_me(w)
                    || organizers_part(c, &me, &["EXDATE"]) != organizers_part(w, &me, &["EXDATE"])
                {
                    return false;
                }
            }
            // An override taken away: only for a repeat left out.
            None => {
                if rid.is_none_or(|r| !now_exdates.contains(&r)) {
                    return false;
                }
            }
        }
    }
    // Overrides added: the master's repeat at its own time, but for one's
    // own answer, alarms and the like.
    const TIMES: &[&str] = &[
        "RECURRENCE-ID",
        "DTSTART",
        "DTEND",
        "DUE",
        "DURATION",
        "RRULE",
        "RDATE",
        "EXDATE",
        "EXRULE",
    ];
    let Some(master) = was.master() else {
        return now.comps.iter().all(|c| was.by_rid.contains_key(&c.rid()));
    };
    for c in now
        .comps
        .iter()
        .filter(|c| !was.by_rid.contains_key(&c.rid()))
    {
        let Some(rid) = c.rid() else {
            return false;
        };
        let at = c
            .prop("DTSTART")
            .map(|l| parts(l).1.trim().to_ascii_uppercase());
        if at.as_deref() != Some(rid.as_str())
            || has_me(c) != has_me(master)
            || organizers_part(c, &me, TIMES) != organizers_part(master, &me, TIMES)
        {
            return false;
        }
    }
    true
}

/// Writes item `name` of collection `id` (`text`, on `when`), scheduling
/// what it changes as a PUT does where it's a calendar's: for the phone's
/// own apps (`android_bridge`), which write without a request. Its ETag.
pub fn write_scheduled(
    repo: &dyn Repository,
    id: &str,
    name: &str,
    text: &str,
    when: &Condition,
) -> Result<String> {
    if collection(repo, Kind::Calendar, id)?.is_none() || !repo.schedules() {
        return repo.write(id, name, text, when);
    }
    let before = repo.read(id, name)?.map(|(_, t)| t);
    let Ok((plan, kept)) = before_write(repo, before.as_deref(), text) else {
        return Err(Forbidden(t!(
            "sync-caldav-this-calendar-takes-at-most-guests",
            most = MAX_RECIPIENTS
        ))
        .into());
    };
    let etag = repo.write(id, name, &kept, when)?;
    match &plan {
        Some(plan) => send(repo, id, name, plan, text, etag),
        None => Ok(etag),
    }
}

/// Removes item `name` of collection `id` as DELETE does, telling those
/// it concerns where it's a calendar's (`write_scheduled`'s).
pub fn remove_scheduled(
    repo: &dyn Repository,
    id: &str,
    name: &str,
    if_match: Option<&str>,
) -> Result<()> {
    let scheduled = repo.schedules() && collection(repo, Kind::Calendar, id)?.is_some();
    let text = if scheduled {
        repo.read(id, name)?.map(|(_, t)| t)
    } else {
        None
    };
    let bound_elsewhere = scheduled && repo.bound(id, name)?.is_some_and(|b| b.parents.len() > 1);
    repo.remove(id, name, if_match)?;
    if let Some(text) = text.filter(|_| !bound_elsewhere) {
        on_delete(repo, None, id, &text)?;
    }
    Ok(())
}

/// Whether `who` (a recipient's address, as an app or the repository
/// gives it) can be sent to: an address, nothing that could start
/// another header.
pub fn deliverable(who: &str) -> bool {
    let a = address(who);
    !a.is_empty()
        && a.len() <= 254
        && a.contains('@')
        && !a.contains(|c: char| c.is_control() || c.is_whitespace() || "<>,;\"".contains(c))
}

/// `schedule-tag` (§3.2.10) and `schedule-calendar-transp` (§9.1).
pub(super) fn value(
    repo: &dyn Repository,
    path: &str,
    resource: &Resource,
    p: &Prop,
) -> Option<String> {
    match resource {
        Resource::Item(Kind::Calendar, ..) if p.is(CALDAV, "schedule-tag") && repo.schedules() => {
            let Target::Item(_, id, name) = target(path) else {
                return None;
            };
            let (_, text) = repo.read(id, name).ok()??;
            tag(&text).map(|t| format!("<c:schedule-tag>{}</c:schedule-tag>", escape(&t)))
        }
        Resource::Collection(c, _)
            if c.kind == Kind::Calendar
                && c.components.iter().any(|k| k == "VEVENT")
                && p.is(CALDAV, "schedule-calendar-transp") =>
        {
            Some(format!(
                "<c:schedule-calendar-transp><c:{}/></c:schedule-calendar-transp>",
                if c.transparent {
                    "transparent"
                } else {
                    "opaque"
                }
            ))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;
