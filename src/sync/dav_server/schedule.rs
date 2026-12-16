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
        out
    }
    fn organizer(&self) -> Option<Party> {
        self.comps.iter().find_map(Comp::organizer)
    }
    fn master(&self) -> Option<&Comp> {
        self.comps.iter().find(|c| c.rid().is_none())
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
        let named = |c: &Comp| c.attendee(who).is_some_and(|p| p.by_server());
        let in_master = self.master().is_some_and(named);
        let mut out = Vec::new();
        for c in &self.comps {
            if !named(c) {
                continue;
            }
            let mut c = c.without_alarms();
            if in_master && c.rid().is_none() {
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
            for who in &recipients {
                let part = now.part_of(who);
                let forced = now
                    .comps
                    .iter()
                    .filter_map(|c| c.attendee(who))
                    .any(|p| p.force == "REQUEST");
                let changed = was
                    .as_ref()
                    .is_none_or(|w| signature(&w.part_of(who)) != signature(&part));
                if changed || forced {
                    add(&mut messages, "REQUEST", &me, who, part);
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
pub(super) fn on_delete(repo: &dyn Repository, r: &Request, id: &str, text: &str) -> Result<()> {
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
                .schedule_reply
                .as_deref()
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
