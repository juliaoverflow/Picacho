//! Proton Calendar, for a Proton account signed in without Bridge: the
//! same session and keys as its mail.
//!
//! Each calendar has its own key, unlocked with the member address's keys
//! (`mobile::calendar::keys`, which verifies the passphrase's signature).
//! An event is kept as parts, each a calendar object of its own, as
//! Proton's apps split it (`getVeventParts`): what Proton's servers need
//! signed in the clear (times, rule, organizer), the rest encrypted with
//! one session key and signed; the calendar's own (status, busy) signed;
//! and its guests encrypted, each with a token (`X-PM-TOKEN`) Proton keeps
//! their answer by. The session key is wrapped to the calendar key
//! (`SharedKeyPacket`) or, for invitations not yet moved over, to the
//! address's (`AddressKeyPacket`). Reminders are each member's own
//! (`Notifications`).
//!
//! Events with guests: the organizer's copy lists each guest with their
//! token and answer; guests who are Proton users get the event in their
//! calendar at once (`spec::PROP_ADDED_INTERNAL_ATTENDEES`, its session
//! key wrapped to their address key), and everyone gets the invitation by
//! mail, which Picacho sends as Proton's apps do (Proton's servers send
//! none). A guest's answer is recorded at Proton (their token's status)
//! and mailed to the organizer, marked as between Proton users where it
//! is (`spec::ICAL_INTERNAL_REPLY_LINE`).
//!
//! Calendars are made with a new calendar key (`create_calendar_key`),
//! renamed and recoloured as the member's own, and deleted (or left, when
//! shared with the account) as Proton's settings do.
//!
//! Every call goes to Proton Calendar's API host (`spec::
//! CALENDAR_API_BASE_URL`) with the session's tokens, which the library
//! renews when Proton refuses them.
use super::pim::{inside, merge, property, text, unfold};
use super::{Explained, Session, block_on, spec};
use crate::sync::ical::{self, Event, PartStat};
use anyhow::{Context, Result, bail, ensure};
use protected_email_bridge::config::limits::mobile as limits;
use protected_email_bridge::crypto::{self as pcrypto, KeyRing, SessionKey, UnlockedKey};
use protected_email_bridge::mobile::calendar::{
    self as pcal, Bootstrap, CalendarEvent, Notification, NotificationsUpdate, keys as pkeys,
    part_type,
};
use protected_email_bridge::util::{b64, b64_decode};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A member's permission to change events (`CALENDAR_PERMISSIONS.WRITE`).
const WRITE: i64 = 16;
/// Calendar types (`CALENDAR_TYPE`): the member's own or shared with it,
/// subscribed to by address, and Proton's holidays.
const PERSONAL: i64 = 0;
const SUBSCRIPTION: i64 = 1;
const HOLIDAYS: i64 = 2;
/// Proton's bounds (`MAX_ATTENDEES`, `MAX_CHARS_API`).
const MAX_ATTENDEES: usize = 100;
const MAX_NOTIFICATIONS: usize = 10;
const MAX_CALENDAR_NAME: usize = 100;
const MAX_UID: usize = 191;
/// Why an event is deleted as it moves to another calendar
/// (`DELETION_REASON.CHANGE_CALENDAR`).
const CHANGE_CALENDAR: i64 = 1;
/// Answers to invitations, as Proton keeps them (`ATTENDEE_STATUS_API`).
const NEEDS_ACTION: i64 = 0;
const TENTATIVE: i64 = 1;
const DECLINED: i64 = 2;
const ACCEPTED: i64 = 3;

/// Where a changed occurrence keeps its own Proton id, in `Event::kept`.
pub const PROTON_ID: &str = "X-PICACHO-PROTON-ID:";
/// Marks, in `Event::kept`, an invitation between Proton users
/// (`spec::PROP_INTERNAL_INVITE_FLAG`), so its answer says so.
pub const PROTON_INVITE: &str = "X-PICACHO-PROTON-INVITE:1";

/// The properties of an event's parts, as Proton's apps split them
/// (`SHARED_SIGNED_FIELDS` and the others, `calendar/constants.ts`).
const SHARED_SIGNED: &[&str] = &[
    "UID",
    "DTSTAMP",
    "DTSTART",
    "DTEND",
    "RECURRENCE-ID",
    "RRULE",
    "EXDATE",
    "ORGANIZER",
    "SEQUENCE",
    "X-PM-CONFERENCE-ID",
];
const SHARED_ENCRYPTED: &[&str] = &[
    "UID",
    "DTSTAMP",
    "CREATED",
    "DESCRIPTION",
    "SUMMARY",
    "LOCATION",
    "X-PM-CONFERENCE-URL",
];
const CALENDAR_SIGNED: &[&str] = &["UID", "DTSTAMP", "EXDATE", "STATUS", "TRANSP"];
/// Its encrypted calendar part's (a guest's note): not written here.
const CALENDAR_ENCRYPTED: &[&str] = &["UID", "DTSTAMP", "COMMENT"];
const ATTENDEES_ENCRYPTED: &[&str] = &["UID", "ATTENDEE"];

/// A calendar of the account's, as the member it is shared with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProtonCalendar {
    pub id: String,
    pub name: String,
    pub color: String,
    pub writable: bool,
    /// The account's membership: its id, and the address it's shared with
    /// (its id and email).
    pub member: String,
    pub address: String,
    pub email: String,
    /// The account owns it (rather than having it shared with it).
    pub owned: bool,
    /// Its type: the account's own, subscribed, or holidays.
    pub kind: i64,
}

impl ProtonCalendar {
    /// The account's own calendar (not shared with it, subscribed or
    /// holidays), which it may share and give public links.
    pub fn shareable(&self) -> bool {
        self.owned && self.kind == PERSONAL
    }
    /// One of Proton's holiday calendars.
    pub fn holidays(&self) -> bool {
        self.kind == HOLIDAYS
    }
}

/// An event as read: the series (or single event) and its changed
/// occurrences, its calendar and id, and when it last changed.
#[derive(Clone, Debug, Default)]
pub struct ProtonEvent {
    pub event: Event,
    pub overrides: Vec<Event>,
    pub calendar: String,
    pub id: String,
    pub version: String,
}

/// An event to write to a calendar: its series (or single event) and
/// changed occurrences, and where it is at Proton so far.
#[derive(Clone, Copy, Debug)]
pub struct EventWrite<'a> {
    pub series: &'a Event,
    pub overrides: &'a [Event],
    /// The series' Proton id, where it's at Proton already (in `from`).
    pub series_id: Option<&'a str>,
    /// The Proton ids of its changed occurrences as last read: those
    /// still among `overrides` are changed in place, the others deleted.
    pub known_occurrences: &'a [String],
    /// The calendar it's in so far, when it moves from another of the
    /// account's; `None`: the one written to.
    pub from: Option<&'a ProtonCalendar>,
    /// Organized from one of your accounts: a new event with guests is
    /// the calendar address's to organize.
    pub organized_here: bool,
}

/// An event as written: its Proton ids, and the series and changed
/// occurrences as Proton has them now (organizer, ids in `kept`).
#[derive(Clone, Debug, Default)]
pub struct SavedEvent {
    pub series_id: String,
    pub series: Event,
    pub overrides: Vec<Event>,
}

/// An event's parts as Proton keeps them: each a calendar object of its
/// own, its guests' part `None` without guests, and each guest's token
/// and answer (Proton's numbers).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    pub shared_signed: String,
    pub shared_encrypted: String,
    pub calendar_signed: String,
    pub attendees: Option<String>,
    pub clear: Vec<(String, i64)>,
}

/// Whether a Proton id may go in a path: Proton's are base64url.
fn safe_id(id: &str) -> Result<&str> {
    ensure!(
        !id.is_empty()
            && id.len() <= 512
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '=')),
        t!("sync-proton-calendar-not-a-proton-id")
    );
    Ok(id)
}

/// A calendar's name, checked as Proton takes it.
fn calendar_name(name: &str) -> Result<String> {
    let name: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_owned();
    ensure!(
        !name.is_empty(),
        t!("manage-calendar-give-the-calendar-a-name")
    );
    ensure!(
        name.chars().count() <= MAX_CALENDAR_NAME,
        t!(
            "sync-proton-calendar-name-too-long",
            most = MAX_CALENDAR_NAME as i64
        )
    );
    Ok(name)
}

/// An answer as Proton keeps it.
fn api_status(status: Option<PartStat>) -> i64 {
    match status {
        Some(PartStat::Accepted) => ACCEPTED,
        Some(PartStat::Tentative) => TENTATIVE,
        Some(PartStat::Declined) => DECLINED,
        _ => NEEDS_ACTION,
    }
}

/// Proton's answer as iCalendar's PARTSTAT.
fn partstat(status: i64) -> &'static str {
    match status {
        ACCEPTED => "ACCEPTED",
        TENTATIVE => "TENTATIVE",
        DECLINED => "DECLINED",
        _ => "NEEDS-ACTION",
    }
}

/// A content line's parameters: each name (uppercase) and value as
/// written, quotes kept.
type Params = Vec<(String, String)>;

/// A content line's name, parameters and value; `None` for one without a
/// value.
fn split_line(line: &str) -> Option<(String, Params, String)> {
    let mut quoted = false;
    let mut cuts = Vec::new();
    let mut value_at = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => cuts.push(i),
            ':' if !quoted => {
                value_at = Some(i);
                break;
            }
            _ => {}
        }
    }
    let value_at = value_at?;
    let head = &line[..value_at];
    let mut starts = vec![0];
    starts.extend(cuts.iter().map(|c| c + 1));
    let mut ends: Vec<usize> = cuts.clone();
    ends.push(head.len());
    let mut fields = starts.into_iter().zip(ends).map(|(s, e)| &head[s..e]);
    let name = fields.next()?.trim().to_ascii_uppercase();
    let params = fields
        .filter_map(|p| {
            let (k, v) = p.split_once('=')?;
            Some((k.trim().to_ascii_uppercase(), v.to_owned()))
        })
        .collect();
    Some((name, params, line[value_at + 1..].to_owned()))
}

/// The address of an ORGANIZER or ATTENDEE value (`mailto:`), lowercase;
/// `None` for one that isn't an address.
fn address_of(value: &str) -> Option<String> {
    let v = value.trim();
    let v = match v.get(..7) {
        Some(p) if p.eq_ignore_ascii_case("mailto:") => &v[7..],
        _ => v,
    };
    let v = v.trim().to_lowercase();
    (v.contains('@') && !v.contains(|c: char| c.is_whitespace() || c.is_control())).then_some(v)
}

/// A parameter's value without its quotes.
fn unquoted(v: &str) -> &str {
    v.trim().trim_matches('"')
}

/// Proton's token for a guest of event `uid`: the SHA-1 of the UID and
/// their canonical address, in hex (`generateAttendeeToken`).
pub fn attendee_token(uid: &str, canonical: &str) -> String {
    use sha1::Digest;
    sha1::Sha1::digest(format!("{uid}{canonical}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A guest as Proton keeps them (`getSupportedAttendee`,
/// `fromInternalAttendee`): name, role, whether asked to answer, and
/// their token; their answer goes apart, in the clear. `None` for one
/// without an address.
fn proton_attendee(line: &str, token_of: &dyn Fn(&str) -> String) -> Option<(String, String, i64)> {
    let (_, params, value) = split_line(line)?;
    let email = address_of(&value)?;
    let param = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    let status = api_status(param("PARTSTAT").map(|p| PartStat::parse(unquoted(p))));
    let token = token_of(&email);
    let mut out = String::from("ATTENDEE");
    match param("CN").filter(|cn| !unquoted(cn).is_empty()) {
        Some(cn) => out.push_str(&format!(";CN={cn}")),
        None => out.push_str(&format!(";CN=\"{email}\"")),
    }
    if let Some(role) = param("ROLE")
        .map(|r| unquoted(r).to_ascii_uppercase())
        .filter(|r| r == "REQ-PARTICIPANT" || r == "OPT-PARTICIPANT")
    {
        out.push_str(&format!(";ROLE={role}"));
    }
    if param("RSVP").is_some_and(|r| unquoted(r).eq_ignore_ascii_case("TRUE")) {
        out.push_str(";RSVP=TRUE");
    }
    out.push_str(&format!(";X-PM-TOKEN={token}:mailto:{email}"));
    Some((out, token, status))
}

/// A guest's line as read: their answer (from Proton's list, by token)
/// as its PARTSTAT, the token itself left out.
fn read_attendee(line: &str, answers: &HashMap<String, i64>) -> String {
    let Some((name, params, value)) = split_line(line) else {
        return line.to_owned();
    };
    let token = params
        .iter()
        .find(|(k, _)| k == "X-PM-TOKEN")
        .map(|(_, v)| unquoted(v).to_owned());
    let mut out = name;
    for (k, v) in &params {
        if k == "X-PM-TOKEN" || (k == "PARTSTAT" && token.is_some()) {
            continue;
        }
        out.push_str(&format!(";{k}={v}"));
    }
    if let Some(status) = token.as_ref().and_then(|t| answers.get(t)) {
        out.push_str(&format!(";PARTSTAT={}", partstat(*status)));
    }
    out.push(':');
    out.push_str(&value);
    out
}

/// A calendar object holding one VEVENT of `lines`.
fn wrap(prodid: &str, lines: &[String]) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    out.push_str(&ical::fold(&format!("PRODID:{prodid}")));
    out.push_str("BEGIN:VEVENT\r\n");
    for line in lines {
        out.push_str(&ical::fold(line));
    }
    out.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
    out
}

/// An event's parts put together, as one VEVENT in a calendar object,
/// each guest with their answer (`answers`, by token).
pub fn merged_event(parts: &[String], answers: &HashMap<String, i64>, prodid: &str) -> String {
    let lines: Vec<Vec<String>> = parts.iter().map(|p| inside(p, "VEVENT")).collect();
    let merged: Vec<String> = merge(
        &lines,
        &["UID", "DTSTAMP", "CREATED", "SEQUENCE", "DTSTART", "DTEND"],
    )
    .into_iter()
    .map(|l| {
        if property(&l) == "ATTENDEE" {
            read_attendee(&l, answers)
        } else {
            l
        }
    })
    .collect();
    let mut out = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:{prodid}\r\nBEGIN:VEVENT\r\n");
    for line in merged {
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
    out
}

/// An event (a VEVENT as `ical::write_event` writes it) split as Proton
/// keeps it. Properties no part names go in the encrypted shared part,
/// as Proton's apps put them; Picacho's own (`X-PICACHO-…`) and alarms
/// stay out (alarms are each member's own: `notifications`). Each guest
/// gets their token from `token_of` (by address).
pub fn split_event(vevent: &str, prodid: &str, token_of: &dyn Fn(&str) -> String) -> Parts {
    // Sub-components (alarms) are left out; the rest are single lines.
    let mut plain: Vec<String> = Vec::new();
    let mut depth = 0usize;
    for line in inside(vevent, "VEVENT") {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            plain.push(line);
        }
    }
    let named = |names: &[&str]| -> Vec<String> {
        plain
            .iter()
            .filter(|l| names.contains(&property(l).as_str()))
            .cloned()
            .collect()
    };
    let taken = |name: &str| {
        [
            SHARED_SIGNED,
            SHARED_ENCRYPTED,
            CALENDAR_SIGNED,
            CALENDAR_ENCRYPTED,
            ATTENDEES_ENCRYPTED,
        ]
        .iter()
        .any(|names| names.contains(&name))
            || name == "COLOR"
            || name.starts_with("X-PICACHO")
    };
    let mut secret = named(SHARED_ENCRYPTED);
    secret.extend(plain.iter().filter(|l| !taken(&property(l))).cloned());
    // Guests: each once (by token), with their token; answers apart.
    let mut seen = HashSet::new();
    let mut guests = Vec::new();
    let mut clear = Vec::new();
    for line in plain.iter().filter(|l| property(l) == "ATTENDEE") {
        if let Some((written, token, status)) = proton_attendee(line, token_of)
            && seen.insert(token.clone())
        {
            guests.push(written);
            clear.push((token, status));
        }
    }
    let attendees = (!guests.is_empty()).then(|| {
        let mut lines = named(&["UID"]);
        lines.extend(guests);
        wrap(prodid, &lines)
    });
    Parts {
        shared_signed: wrap(prodid, &named(SHARED_SIGNED)),
        shared_encrypted: wrap(prodid, &secret),
        calendar_signed: wrap(prodid, &named(CALENDAR_SIGNED)),
        attendees,
        clear,
    }
}

/// An event's reminders as Proton's notifications: a push each, its
/// trigger a duration before the start (after, for negative ones); the
/// first ten, as many as Proton keeps.
pub fn notifications(e: &Event) -> Vec<Notification> {
    e.alarms
        .iter()
        .take(MAX_NOTIFICATIONS)
        .map(|before| {
            let (sign, seconds) = if *before >= 0 {
                ("-", *before)
            } else {
                ("", -before)
            };
            let trigger = if seconds % 60 == 0 {
                format!("{sign}PT{}M", seconds / 60)
            } else {
                format!("{sign}PT{seconds}S")
            };
            Notification { kind: 1, trigger }
        })
        .collect()
}

/// Proton's notifications as alarm components, for reading with the rest.
fn alarm_lines(notifications: &[Notification]) -> Vec<String> {
    notifications
        .iter()
        .filter(|n| !n.trigger.trim().is_empty() && !n.trigger.contains(['\r', '\n']))
        .flat_map(|n| {
            [
                "BEGIN:VALARM".to_owned(),
                "ACTION:DISPLAY".to_owned(),
                format!("TRIGGER:{}", n.trigger.trim()),
                "END:VALARM".to_owned(),
            ]
        })
        .collect()
}

/// The Proton id a changed occurrence was read with, if any.
pub fn occurrence_id(e: &Event) -> Option<&str> {
    e.kept
        .lines()
        .find_map(|l| l.strip_prefix(PROTON_ID))
        .map(str::trim)
}

/// `e` with its Proton id in `kept` (in place of any other).
fn with_occurrence_id(mut e: Event, id: &str) -> Event {
    let mut kept: String = e
        .kept
        .lines()
        .filter(|l| !l.starts_with(PROTON_ID))
        .map(|l| format!("{l}\r\n"))
        .collect();
    kept.push_str(&format!("{PROTON_ID}{id}\r\n"));
    e.kept = kept;
    e
}

/// The PRODID of what Picacho writes to Proton Calendar and sends from a
/// Proton account (`spec::ical_prodid`): its client ID and version as its
/// `x-pm-appversion` names them.
pub fn prodid() -> String {
    let cfg = super::deployment();
    spec::ical_prodid(
        &format!("{}-{}", cfg.platform(), cfg.app_product_token),
        &cfg.app_version,
    )
}

/// An iCalendar object with Proton's PRODID in place of its own.
pub fn with_prodid(ics: &str) -> String {
    let ours = ical::fold(&format!("PRODID:{}", prodid()));
    let mut done = false;
    let mut out = String::with_capacity(ics.len() + ours.len());
    let mut lines = ics.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        if !done && line.to_ascii_uppercase().starts_with("PRODID:") {
            done = true;
            out.push_str(&ours);
            // Its folded continuation lines go with it.
            while lines.peek().is_some_and(|l| l.starts_with([' ', '\t'])) {
                lines.next();
            }
            continue;
        }
        out.push_str(line);
    }
    out
}

/// An event as Proton has it, with what writing over it needs.
struct Existing {
    id: String,
    raw: Value,
    event: CalendarEvent,
    session: SessionKey,
    /// The session key of its encrypted calendar part, if it has one.
    calendar_session: Option<SessionKey>,
    /// Its guests' addresses, lowercase.
    guests: Vec<String>,
    /// The account organizes it (not a guest's copy).
    organizer: bool,
}

impl Existing {
    /// A guest's note kept with their answer (by token), echoed as it is.
    fn comment(&self, token: &str) -> Value {
        self.raw["Attendees"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["Token"].as_str() == Some(token))
            .map(|a| a["Comment"].clone())
            .unwrap_or(Value::Null)
    }
    /// Its title as its encrypted shared part has it (the line, escaped).
    fn summary_line(&self) -> Option<String> {
        self.event
            .shared_events
            .iter()
            .filter(|p| p.is_encrypted())
            .filter_map(|p| b64_decode(&p.data).ok())
            .filter_map(|d| self.session.decrypt_data(&d).ok())
            .flat_map(|t| unfold(&String::from_utf8_lossy(&t)))
            .find(|l| property(l) == "SUMMARY")
    }
    /// Its encrypted calendar parts (a guest's note), as they are.
    fn calendar_secrets(&self) -> Vec<Value> {
        self.event
            .calendar_events
            .iter()
            .filter(|p| p.is_encrypted())
            .map(|p| json!({"Type": p.kind, "Data": p.data, "Signature": p.signature}))
            .collect()
    }
}

/// A calendar's keys: its own, unlocked, and its member address's.
pub(super) struct Keys {
    pub(super) calendar: UnlockedKey,
    pub(super) address: Arc<KeyRing>,
}

/// A part signed with the address's key, in the clear.
fn signed_part(text: &str, signer: &UnlockedKey) -> Result<Value> {
    let signature = pcrypto::armor_signature(&signer.sign_detached(text.as_bytes()).explained()?)
        .explained()?;
    Ok(json!({"Type": part_type::SIGNED, "Data": text, "Signature": signature}))
}

/// A part signed with the address's key and encrypted with `key`.
fn encrypted_part(text: &str, signer: &UnlockedKey, key: &SessionKey) -> Result<Value> {
    let signature = pcrypto::armor_signature(&signer.sign_detached(text.as_bytes()).explained()?)
        .explained()?;
    let data = b64(key.encrypt_data(text.as_bytes()).explained()?);
    Ok(json!({"Type": part_type::ENCRYPTED_SIGNED, "Data": data, "Signature": signature}))
}

/// `Notifications` as written: the event's reminders, or `null` for the
/// calendar's defaults where it has none.
fn notifications_value(e: &Event) -> Value {
    if e.alarms.is_empty() {
        Value::Null
    } else {
        json!(notifications(e))
    }
}

impl Session {
    /// The account's addresses, lowercase.
    pub fn own_addresses(&self) -> Vec<String> {
        self.ctx
            .addresses()
            .into_iter()
            .map(|a| a.email.to_lowercase())
            .filter(|e| !e.is_empty())
            .collect()
    }

    /// The account's calendars, as the member each is shared with.
    pub fn calendars(&self) -> Result<Vec<ProtonCalendar>> {
        let v = self.pim_get("/calendar/v1", &[])?;
        let mine: HashSet<String> = self.ctx.addresses().into_iter().map(|a| a.id).collect();
        Ok(v["Calendars"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| {
                let member = c["Members"]
                    .as_array()?
                    .iter()
                    .find(|m| mine.contains(&text(&m["AddressID"])))?;
                let kind = c["Type"].as_i64().unwrap_or_default();
                let email = text(&member["Email"]);
                // Proton's `getIsOwnedCalendar`.
                let owned = c["Owner"]["Email"]
                    .as_str()
                    .is_some_and(|o| !o.is_empty() && o.eq_ignore_ascii_case(&email));
                Some(ProtonCalendar {
                    id: text(&c["ID"]),
                    name: text(&member["Name"]),
                    color: text(&member["Color"]),
                    // Subscribed and holiday calendars are read-only.
                    writable: kind == PERSONAL
                        && member["Permissions"].as_i64().unwrap_or_default() & WRITE != 0,
                    member: text(&member["ID"]),
                    address: text(&member["AddressID"]),
                    email,
                    owned,
                    kind,
                })
            })
            .filter(|c| safe_id(&c.id).is_ok() && safe_id(&c.member).is_ok())
            .collect())
    }

    /// Whether any calendar's events or reminders changed since last asked,
    /// from each calendar's own change log (`GET /calendar/v1/{id}/
    /// modelevents/{cursor}`), as Proton's apps follow them. The first ask
    /// for a calendar only finds where its log is. The calendars followed
    /// are listed again every `RELIST_CALENDARS`; at most
    /// `MAX_FOLLOWED_CALENDARS`, `MAX_LOG_PAGES` pages each, and the logs
    /// read at most every `READ_LOGS_EVERY` (a request a calendar each time).
    pub fn calendar_changes(&self) -> Result<bool> {
        const RELIST_CALENDARS: std::time::Duration = std::time::Duration::from_secs(600);
        const READ_LOGS_EVERY: std::time::Duration = std::time::Duration::from_secs(60);
        {
            let mut read = self.calendar_logs_read.lock().unwrap();
            if read.is_some_and(|at| at.elapsed() < READ_LOGS_EVERY) {
                return Ok(false);
            }
            *read = Some(std::time::Instant::now());
        }
        const MAX_FOLLOWED_CALENDARS: usize = 50;
        const MAX_LOG_PAGES: usize = 10;
        const MAX_CURSOR: usize = 256;
        let listed = {
            let followed = self.calendars_followed.lock().unwrap();
            followed
                .as_ref()
                .filter(|(at, _)| at.elapsed() < RELIST_CALENDARS)
                .map(|(_, ids)| ids.clone())
        };
        let ids = match listed {
            Some(ids) => ids,
            None => {
                let ids: Vec<String> = self
                    .calendars()?
                    .into_iter()
                    .map(|c| c.id)
                    .take(MAX_FOLLOWED_CALENDARS)
                    .collect();
                *self.calendars_followed.lock().unwrap() =
                    Some((std::time::Instant::now(), ids.clone()));
                self.calendar_cursors
                    .lock()
                    .unwrap()
                    .retain(|id, _| ids.contains(id));
                ids
            }
        };
        let fits = |c: &str| {
            !c.is_empty()
                && c.len() <= MAX_CURSOR
                && c.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'=' | b'.'))
        };
        let mut changed = false;
        for id in ids {
            let cursor = self.calendar_cursors.lock().unwrap().get(&id).cloned();
            let Some(mut cursor) = cursor else {
                let v = self.pim_get(&format!("/calendar/v1/{id}/modelevents/latest"), &[])?;
                let latest = text(&v["CalendarModelEventID"]);
                if fits(&latest) {
                    self.calendar_cursors.lock().unwrap().insert(id, latest);
                }
                continue;
            };
            for _ in 0..MAX_LOG_PAGES {
                let v = self.pim_get(&format!("/calendar/v1/{id}/modelevents/{cursor}"), &[])?;
                let listed = |k: &str| v[k].as_array().is_some_and(|a| !a.is_empty());
                if v["Refresh"].as_i64().unwrap_or(0) != 0
                    || listed("CalendarEvents")
                    || listed("CalendarAlarms")
                {
                    changed = true;
                }
                let next = text(&v["CalendarModelEventID"]);
                let more = v["More"].as_i64().unwrap_or(0) != 0;
                if !fits(&next) || next == cursor {
                    break;
                }
                cursor = next;
                self.calendar_cursors
                    .lock()
                    .unwrap()
                    .insert(id.clone(), cursor.clone());
                if !more {
                    break;
                }
            }
        }
        Ok(changed)
    }

    /// Makes a calendar of the account's primary address, with a new
    /// calendar key (Proton's `setupCalendarHelper`): the key locked with
    /// a random passphrase, which is encrypted to and signed with the
    /// address's key. Returns it as the account's member.
    pub fn create_calendar(&self, name: &str, color: &str) -> Result<ProtonCalendar> {
        let name = calendar_name(name)?;
        let color = spec::closest_color(color).unwrap_or(spec::ACCENT_COLORS[0]);
        let address = self
            .ctx
            .addresses()
            .into_iter()
            .filter(|a| a.is_enabled() && !a.is_external() && a.send)
            .min_by_key(|a| a.order)
            .context(t!("sync-proton-calendar-no-address-for-a-calendar"))?;
        let ring = self.ctx.keyring(&address.id).explained()?;
        let made = self.pim(
            reqwest::Method::POST,
            "/calendar/v1",
            &[],
            Some(&json!({
                "Name": name,
                "Description": "",
                "Color": color,
                "Display": 1,
                "AddressID": address.id,
            })),
        )?;
        let id = text(&made["Calendar"]["ID"]);
        safe_id(&id)?;
        let setup = (|| -> Result<()> {
            let key = pkeys::create_calendar_key(&ring).explained()?;
            let message = pcrypto::to_binary(key.passphrase.as_bytes()).explained()?;
            let (key_packet, data_packet) = pcrypto::split_message(&message).explained()?;
            self.pim(
                reqwest::Method::POST,
                &format!("/calendar/v1/{id}/keys"),
                &[],
                Some(&json!({
                    "AddressID": address.id,
                    "Signature": key.signature,
                    "PrivateKey": key.private_key,
                    "Passphrase": {
                        "DataPacket": b64(&data_packet),
                        "KeyPacket": b64(&key_packet),
                    },
                })),
            )
            .map(drop)
        })();
        if let Err(e) = setup {
            // A calendar without a key can't be used: not left behind.
            let _ = self.pim(
                reqwest::Method::DELETE,
                &format!("/calendar/v1/{id}"),
                &[],
                None,
            );
            return Err(e);
        }
        Ok(self
            .calendars()?
            .into_iter()
            .find(|c| c.id == id)
            .unwrap_or(ProtonCalendar {
                id,
                name,
                color: color.to_owned(),
                writable: true,
                member: text(&made["Calendar"]["Members"][0]["ID"]),
                address: address.id,
                email: address.email,
                owned: true,
                kind: PERSONAL,
            }))
    }

    /// Renames a calendar and, with `color`, recolours it (to the nearest
    /// of Proton's colours): the account's member's own name and colour.
    pub fn update_calendar(
        &self,
        cal: &ProtonCalendar,
        name: &str,
        color: Option<&str>,
    ) -> Result<()> {
        let mut body = json!({"Name": calendar_name(name)?});
        if let Some(c) = color.and_then(spec::closest_color) {
            body["Color"] = c.into();
        }
        self.pim(
            reqwest::Method::PUT,
            &format!(
                "/calendar/v1/{}/members/{}",
                safe_id(&cal.id)?,
                safe_id(&cal.member)?
            ),
            &[],
            Some(&body),
        )
        .map(drop)
    }

    /// Deletes a calendar the account owns or subscribes to; Proton's
    /// holidays and calendars shared with it are left instead, as
    /// Proton's settings do.
    pub fn delete_calendar(&self, cal: &ProtonCalendar) -> Result<()> {
        let id = safe_id(&cal.id)?;
        let path = if cal.owned || cal.kind == SUBSCRIPTION {
            format!("/calendar/v1/{id}")
        } else if cal.kind == HOLIDAYS {
            format!("/calendar/v1/{id}/managed")
        } else {
            format!("/calendar/v1/{id}/members/{}", safe_id(&cal.member)?)
        };
        self.pim(reqwest::Method::DELETE, &path, &[], None)
            .map(drop)
    }

    /// A calendar's primary key, unlocked with the member address's keys
    /// (its passphrase's signature verified), and those keys.
    pub(super) fn calendar_keys(&self, cal: &ProtonCalendar) -> Result<Keys> {
        let v = self.pim_get(
            &format!("/calendar/v1/{}/bootstrap", safe_id(&cal.id)?),
            &[],
        )?;
        let bootstrap: Bootstrap = serde_json::from_value(v)?;
        let member = bootstrap.member().explained()?;
        let address = self.ctx.keyring(&member.address_id).explained()?;
        let calendar = pkeys::unlock_calendar_key(&bootstrap, &address)
            .explained()
            .context(t!("sync-proton-pim-this-calendars-keys-couldnt-be"))?;
        Ok(Keys { calendar, address })
    }

    /// The address keys an event was encrypted for: its own address's
    /// where it names one (an invitation), else the member's.
    fn event_ring(&self, e: &CalendarEvent, keys: &Keys) -> Arc<KeyRing> {
        e.address_id
            .as_deref()
            .filter(|a| !a.is_empty())
            .and_then(|a| self.ctx.keyring(a).ok())
            .unwrap_or_else(|| keys.address.clone())
    }

    /// The events of `cal` that happen between `from` and `to`, decrypted,
    /// each series with its changed occurrences.
    pub fn events_in(&self, cal: &ProtonCalendar, from: i64, to: i64) -> Result<Vec<ProtonEvent>> {
        let keys = self.calendar_keys(cal)?;
        let size = limits::CALENDAR_EVENTS_PAGE_SIZE;
        let mut raw: Vec<CalendarEvent> = Vec::new();
        let mut seen = HashSet::new();
        // Proton lists part-day and all-day events apart, each those in
        // the range and those from before that may reach into it.
        for kind in 0..4 {
            for page in 0..50 {
                let v = self.pim_get(
                    &format!("/calendar/v1/{}/events", safe_id(&cal.id)?),
                    &[
                        ("Start", from.to_string()),
                        ("End", to.to_string()),
                        ("Timezone", "UTC".into()),
                        ("Type", kind.to_string()),
                        ("Page", page.to_string()),
                        ("PageSize", size.to_string()),
                    ],
                )?;
                let found: Vec<CalendarEvent> =
                    serde_json::from_value(v["Events"].clone()).unwrap_or_default();
                let more = found.len() == size;
                for e in found {
                    if seen.insert(e.id.clone()) {
                        raw.push(e);
                    }
                }
                if !more {
                    break;
                }
            }
        }
        let prodid = prodid();
        let mut read: Vec<(String, String, Event)> = raw
            .iter()
            .filter_map(|e| {
                let version = e
                    .extra
                    .get("LastEditTime")
                    .and_then(Value::as_i64)
                    .unwrap_or_default()
                    .to_string();
                let ring = self.event_ring(e, &keys);
                Some((
                    e.id.clone(),
                    version,
                    event_of(e, &ring, &keys.calendar, &prodid)?,
                ))
            })
            .collect();
        // Series first, then their changed occurrences beside them.
        read.sort_by_key(|(_, _, e)| e.recurrence_id.is_some());
        let mut out: Vec<ProtonEvent> = Vec::new();
        for (id, version, event) in read {
            if event.recurrence_id.is_some()
                && let Some(series) = out.iter_mut().find(|s| s.event.uid == event.uid)
            {
                series.overrides.push(with_occurrence_id(event, &id));
                continue;
            }
            let mut event = event;
            event.recurrence_id = None;
            out.push(ProtonEvent {
                event,
                overrides: Vec::new(),
                calendar: cal.id.clone(),
                id,
                version,
            });
        }
        Ok(out)
    }

    /// An event of `cal` as Proton has it, decrypted far enough to write
    /// over it.
    fn existing(&self, cal: &ProtonCalendar, keys: &Keys, id: &str) -> Result<Existing> {
        let v = self.pim_get(
            &format!("/calendar/v1/{}/events/{}", safe_id(&cal.id)?, safe_id(id)?),
            &[],
        )?;
        let raw = v["Event"].clone();
        let event: CalendarEvent = serde_json::from_value(raw.clone())?;
        let ring = self.event_ring(&event, keys);
        let decryptor =
            pkeys::EventDecryptor::new(&event, &ring, Some(&keys.calendar)).explained()?;
        let calendar_session = raw["CalendarKeyPacket"]
            .as_str()
            .filter(|p| !p.is_empty())
            .map(|p| -> Result<SessionKey> {
                let ring = KeyRing::new(vec![keys.calendar.duplicate()]);
                ring.decrypt_session_key(&b64_decode(p).explained()?)
                    .explained()
            })
            .transpose()?;
        let guests = event
            .attendees_events
            .iter()
            .filter_map(|p| decryptor.decrypt_part(p).ok())
            .flat_map(|t| unfold(&t))
            .filter(|l| property(l) == "ATTENDEE")
            .filter_map(|l| split_line(&l).and_then(|(_, _, v)| address_of(&v)))
            .collect();
        let organizer = raw["IsOrganizer"].as_i64().unwrap_or(1) != 0;
        Ok(Existing {
            id: id.to_owned(),
            raw,
            session: decryptor.session_key,
            event,
            calendar_session,
            guests,
            organizer,
        })
    }

    /// Each address's canonical form at Proton (by lowercase address),
    /// which guests' tokens are made from.
    fn canonical_addresses(&self, emails: &[String]) -> Result<HashMap<String, String>> {
        if emails.is_empty() {
            return Ok(HashMap::new());
        }
        let found = block_on(protected_email_bridge::manage::addresses::canonical(
            &self.ctx.client,
            emails,
        ))
        .explained()?;
        let mut out = HashMap::new();
        for c in found {
            let email = c.email.to_lowercase();
            let canonical = c
                .canonical
                .filter(|c| !c.trim().is_empty())
                .with_context(|| {
                    t!("sync-proton-calendar-not-an-address", email = email.clone())
                })?;
            out.insert(email, canonical);
        }
        for e in emails {
            ensure!(
                out.contains_key(e),
                t!("sync-proton-calendar-not-an-address", email = e.clone())
            );
        }
        Ok(out)
    }

    /// The address keys of those of `emails` who are Proton users (an
    /// invitation between Proton users is encrypted to it), by address;
    /// anyone else isn't listed. The keys are Proton's, as for mail sent
    /// to them. Looked up a few at a time.
    /// With Key Transparency on, a guest whose keys the log contradicts
    /// isn't given the event's key (they still get the invitation by mail,
    /// which the send checks again).
    fn internal_keys(&self, emails: &[String]) -> HashMap<String, pgp::composed::SignedPublicKey> {
        use futures::StreamExt as _;
        const AT_ONCE: usize = 8;
        let client = &self.ctx.client;
        let kt = self.kt_if_on().ok().flatten();
        let kt = kt.as_ref();
        block_on(
            futures::stream::iter(emails.iter().cloned())
                .map(|email| async move {
                    let found = protected_email_bridge::manage::lookup::verified_keys(
                        client, kt, &email, true,
                    )
                    .await
                    .ok()?;
                    let key = (!found.external)
                        .then(|| found.keys.into_iter().next())
                        .flatten()?;
                    Some((email, key))
                })
                .buffer_unordered(AT_ONCE)
                .filter_map(|found| async move { found })
                .collect::<HashMap<_, _>>(),
        )
    }

    /// Writes an event (a series with its changed occurrences) to `cal`:
    /// in place where it's there already, moved there from `from` where
    /// it moves, else new. Guests are listed with their tokens; those
    /// newly added who are Proton users get it in their calendar, and
    /// those taken off are named so Proton takes it out of theirs.
    pub fn save_event(&self, cal: &ProtonCalendar, w: &EventWrite) -> Result<SavedEvent> {
        ensure!(
            cal.writable,
            t!("sync-proton-pim-this-proton-calendar-is-read-only")
        );
        let from = w.from.filter(|f| f.id != cal.id);
        let uid = w.series.uid.trim().to_owned();
        ensure!(
            !uid.is_empty() && uid.len() <= MAX_UID && !uid.contains(|c: char| c.is_control()),
            t!("sync-proton-calendar-uid-unusable")
        );
        let keys = self.calendar_keys(cal)?;
        let old_keys = match from {
            Some(f) => Some(self.calendar_keys(f)?),
            None => None,
        };
        let me = self
            .ctx
            .address(&cal.address)
            .context(t!("sync-proton-calendar-no-address-for-a-calendar"))?;
        let mine: HashSet<String> = self.own_addresses().into_iter().collect();
        let prodid = prodid();

        // What's written, with its id so far.
        let known: HashSet<&str> = w.known_occurrences.iter().map(String::as_str).collect();
        let mut writes: Vec<(Event, Option<String>)> =
            vec![(w.series.clone(), w.series_id.map(str::to_owned))];
        for o in w.overrides {
            let id = occurrence_id(o)
                .filter(|i| known.contains(i))
                .map(str::to_owned);
            writes.push((
                Event {
                    uid: uid.clone(),
                    ..o.clone()
                },
                id,
            ));
        }
        let used: HashSet<String> = writes.iter().filter_map(|(_, i)| i.clone()).collect();
        let gone: Vec<String> = w
            .known_occurrences
            .iter()
            .filter(|i| !used.contains(*i) && !i.is_empty())
            .cloned()
            .collect();
        for (e, _) in &writes {
            ensure!(
                e.attendees.len() <= MAX_ATTENDEES,
                t!(
                    "sync-proton-calendar-too-many-guests",
                    most = MAX_ATTENDEES as i64
                )
            );
        }

        // Each as Proton has it so far.
        let mut existing: Vec<Option<Existing>> = Vec::new();
        for (_, id) in &writes {
            existing.push(match id {
                Some(id) => {
                    let (c, k) = match (from, &old_keys) {
                        (Some(f), Some(k)) => (f, k),
                        _ => (cal, &keys),
                    };
                    Some(self.existing(c, k, id)?)
                }
                None => None,
            });
        }
        // Organized here: the calendar address organizes those with guests.
        for ((e, _), x) in writes.iter_mut().zip(&existing) {
            let organizes = x.as_ref().map_or(w.organized_here, |x| x.organizer);
            if organizes && !e.attendees.is_empty() {
                let kept = e.organizer.take().unwrap_or_default();
                e.organizer = Some(ical::Attendee {
                    email: me.email.clone(),
                    name: if me.display_name.trim().is_empty() {
                        kept.name
                    } else {
                        me.display_name.clone()
                    },
                    ..Default::default()
                });
            }
            e.attendees.retain(|g| address_of(&g.email).is_some());
        }
        // Guests' tokens, from their canonical addresses.
        let mut emails: Vec<String> = writes
            .iter()
            .flat_map(|(e, _)| e.attendees.iter())
            .filter_map(|g| address_of(&g.email))
            .collect();
        emails.sort();
        emails.dedup();
        let canonical = self.canonical_addresses(&emails)?;

        let signer = keys.address.first().explained()?;
        let calendar_public = keys.calendar.public_key();
        let mut operations: Vec<Value> = gone
            .iter()
            .filter(|_| from.is_none())
            .map(|id| json!({"ID": id}))
            .collect();
        let deletions = operations.len();
        let mut personal: Vec<(usize, Value)> = Vec::new();
        for (i, ((e, _), x)) in writes.iter().zip(&existing).enumerate() {
            let organizes = x.as_ref().map_or(w.organized_here, |x| x.organizer);
            let token_of = |email: &str| -> String {
                let lower = email.to_lowercase();
                attendee_token(&uid, canonical.get(&lower).map_or(&lower, |c| c))
            };
            let parts = split_event(&ical::write_event(e), &prodid, &token_of);
            let session = x
                .as_ref()
                .map(|x| x.session.clone())
                .unwrap_or_else(SessionKey::generate);
            let color = x.as_ref().map_or(Value::Null, |x| x.raw["Color"].clone());
            // A guest's copy, in place: only their reminders are theirs.
            if let Some(x) = x.as_ref().filter(|x| !x.organizer && from.is_none()) {
                personal.push((i, json!({"ID": x.id, "Color": color})));
                continue;
            }
            let mut body = json!({
                "Permissions": 1,
                "IsOrganizer": if organizes { 1 } else { 0 },
                "Notifications": notifications_value(e),
                "Color": color,
            });
            let mut calendar_content = vec![signed_part(&parts.calendar_signed, signer)?];
            if let Some(x) = x {
                calendar_content.extend(x.calendar_secrets());
            }
            body["CalendarEventContent"] = json!(calendar_content);
            // A guest's copy moving: the organizer's content isn't theirs
            // to write.
            if organizes || x.is_none() {
                body["SharedEventContent"] = json!([
                    signed_part(&parts.shared_signed, signer)?,
                    encrypted_part(&parts.shared_encrypted, signer, &session)?,
                ]);
                if let Some(a) = &parts.attendees {
                    body["AttendeesEventContent"] = json!([encrypted_part(a, signer, &session)?]);
                }
                body["Attendees"] = json!(
                    parts
                        .clear
                        .iter()
                        .map(|(token, status)| json!({
                            "Token": token,
                            "Status": status,
                            "Comment": x.as_ref().map_or(Value::Null, |x| x.comment(token)),
                        }))
                        .collect::<Vec<_>>()
                );
            }
            // Its Proton Meet meeting renamed with it, where its title is
            // new (Proton's apps send the title only then).
            if organizes && let Some(m) = super::meet::event_meet(e) {
                let title_line = |text: &str| {
                    inside(text, "VEVENT")
                        .into_iter()
                        .find(|l| property(l) == "SUMMARY")
                };
                let new = title_line(&parts.shared_encrypted);
                if x.as_ref().is_none_or(|x| x.summary_line() != new)
                    && let Some(title) = self.meet_title(&m, &e.summary)
                {
                    body["VideoConferencingData"] = json!({"MeetEncryptedTitle": title});
                }
            }
            if organizes {
                let now: HashSet<String> = e
                    .attendees
                    .iter()
                    .filter_map(|g| address_of(&g.email))
                    .collect();
                let before: HashSet<String> = x
                    .as_ref()
                    .map(|x| x.guests.iter().cloned().collect())
                    .unwrap_or_default();
                let removed: Vec<&String> = before.difference(&now).collect();
                if !removed.is_empty() {
                    body["RemovedAttendeeAddresses"] = json!(removed);
                }
                let mut added: Vec<String> = now
                    .difference(&before)
                    .filter(|g| !mine.contains(*g))
                    .cloned()
                    .collect();
                added.sort();
                let keys = self.internal_keys(&added);
                let mut internal = Vec::new();
                for email in &added {
                    if let Some(key) = keys.get(email) {
                        internal.push(json!({
                            "Email": email,
                            "AddressKeyPacket": b64(session.encrypt_to(key).explained()?),
                        }));
                    }
                }
                if !internal.is_empty() {
                    body[spec::PROP_ADDED_INTERNAL_ATTENDEES] = json!(internal);
                }
            }
            let operation = match (x, from) {
                // In place.
                (Some(x), None) => json!({"ID": x.id, "Event": body}),
                // New, or moved here (linked to what it was, Proton's
                // way of moving an event between calendars).
                (x, _) => {
                    body["SharedKeyPacket"] =
                        b64(session.encrypt_to(&calendar_public).explained()?).into();
                    if let Some(cs) = x.as_ref().and_then(|x| x.calendar_session.as_ref()) {
                        body["CalendarKeyPacket"] =
                            b64(cs.encrypt_to(&calendar_public).explained()?).into();
                    }
                    if let (Some(x), Some(f)) = (x, from) {
                        body["SourceCalendarID"] = f.id.clone().into();
                        body["UID"] = uid.clone().into();
                        body["SharedEventID"] = x.raw["SharedEventID"].clone();
                    }
                    json!({"Overwrite": 0, "Event": body})
                }
            };
            operations.push(operation);
        }

        // The writes, each answer by its place.
        let written: Vec<usize> = (0..writes.len())
            .filter(|i| !personal.iter().any(|(p, _)| p == i))
            .collect();
        let answers = if operations.is_empty() {
            Vec::new()
        } else {
            self.sync_events(cal, operations)?
        };
        let answer_at = |n: usize| -> Option<&Value> {
            answers
                .iter()
                .find(|a| a["Index"].as_u64() == Some(n as u64))
                .or_else(|| {
                    answers
                        .iter()
                        .all(|a| a["Index"].is_null())
                        .then(|| answers.get(n))
                        .flatten()
                })
        };
        let mut ids: Vec<String> = writes
            .iter()
            .map(|(_, id)| id.clone().unwrap_or_default())
            .collect();
        for (n, i) in written.iter().enumerate() {
            let answer = answer_at(deletions + n)
                .map(|a| &a["Response"])
                .unwrap_or(&Value::Null);
            ensure!(
                answer["Code"].as_i64() == Some(1000),
                t!(
                    "sync-proton-pim-proton-didnt-take-the-event",
                    message = text(&answer["Error"])
                )
            );
            let id = text(&answer["Event"]["ID"]);
            safe_id(&id)
                .with_context(|| t!("sync-proton-pim-proton-didnt-take-the-event", message = ""))?;
            ids[*i] = id;
        }
        // A guest's own reminders; the rest is the organizer's, so the
        // event is as Proton has it, with them.
        for (i, p) in &personal {
            let wanted = NotificationsUpdate::Replace(notifications(&writes[*i].0));
            let color = p["Color"].as_str();
            self.put_personal(&cal.id, &text(&p["ID"]), color, &wanted)?;
            if let Some(x) = &existing[*i] {
                let ring = self.event_ring(&x.event, &keys);
                if let Some(mut theirs) = event_of(&x.event, &ring, &keys.calendar, &prodid) {
                    theirs.alarms = writes[*i].0.alarms.clone();
                    let mut seen = HashSet::new();
                    theirs.kept = theirs
                        .kept
                        .lines()
                        .chain(
                            writes[*i]
                                .0
                                .kept
                                .lines()
                                .filter(|l| l.starts_with("X-PICACHO")),
                        )
                        .filter(|l| !l.is_empty() && seen.insert(l.to_owned()))
                        .map(|l| format!("{l}\r\n"))
                        .collect();
                    if *i == 0 {
                        theirs.recurrence_id = None;
                    }
                    writes[*i].0 = theirs;
                }
            }
        }
        // Moved: taken out of the calendar it was in, as moved (and the
        // occurrences no longer changed, as deleted).
        if let Some(f) = from {
            let mut out: Vec<Value> = writes
                .iter()
                .filter_map(|(_, id)| id.as_ref())
                .map(|id| json!({"ID": id, "DeletionReason": CHANGE_CALENDAR}))
                .collect();
            out.extend(gone.iter().map(|id| json!({"ID": id})));
            if !out.is_empty() {
                self.sync_events(f, out)?;
            }
        }
        let mut written_events = writes.into_iter().map(|(e, _)| e);
        let series = written_events.next().unwrap_or_default();
        let overrides = written_events
            .zip(ids.iter().skip(1))
            .map(|(e, id)| with_occurrence_id(e, id))
            .collect();
        let series_id = ids.first().cloned().unwrap_or_default();
        safe_id(&series_id)
            .with_context(|| t!("sync-proton-pim-proton-didnt-take-the-event", message = ""))?;
        Ok(SavedEvent {
            series_id,
            series,
            overrides,
        })
    }

    /// Deletes events (by their Proton ids) from `cal`.
    pub fn delete_events(&self, cal: &ProtonCalendar, ids: &[String]) -> Result<()> {
        let writes: Vec<Value> = ids
            .iter()
            .filter(|i| safe_id(i).is_ok())
            .map(|id| json!({"ID": id}))
            .collect();
        if writes.is_empty() {
            return Ok(());
        }
        // An occurrence gone with its series is as asked.
        self.sync_events(cal, writes).map(drop)
    }

    /// Answers an invitation in whichever of `cals` has it (the event
    /// `uid`; with `recurrence_id`, only that occurrence) as whichever of
    /// `mine` it invites, as Proton's apps record an answer: the event
    /// moved over to the calendar key if it's still the address's, the
    /// guest's answer set, and their reminders kept, set or taken off
    /// (Proton's alarm policy); a series' changed occurrences whose answer
    /// now disagrees are asked again. Returns whether one of `cals` has it.
    pub fn answer(
        &self,
        cals: &[ProtonCalendar],
        uid: &str,
        recurrence_id: Option<i64>,
        mine: &[String],
        status: PartStat,
    ) -> Result<bool> {
        let answer = match status {
            PartStat::Accepted => ACCEPTED,
            PartStat::Tentative => TENTATIVE,
            PartStat::Declined => DECLINED,
            _ => bail!(t!("sync-proton-calendar-not-an-answer")),
        };
        let size = limits::CALENDAR_EVENTS_PAGE_SIZE;
        let mut query = vec![
            ("UID", uid.to_owned()),
            ("Page", "0".to_owned()),
            ("PageSize", size.to_string()),
            ("CalendarType", PERSONAL.to_string()),
        ];
        if let Some(at) = recurrence_id {
            query.push(("RecurrenceID", at.to_string()));
        }
        let v = self.pim_get("/calendar/v1/events", &query)?;
        let mut events: Vec<CalendarEvent> =
            serde_json::from_value(v["Events"].clone()).unwrap_or_default();
        // One repeat: its own event where it is one, else made one.
        if let Some(at) = recurrence_id {
            events.retain(|e| split::repeat_of(e) == Some(at));
            if !events
                .iter()
                .any(|e| cals.iter().any(|c| c.id == e.calendar_id))
            {
                return self.answer_one_repeat(cals, uid, at, mine, status);
            }
        }
        // The calendar it's in (the parent's), and only its copies there.
        let Some(cal) = events
            .first()
            .and_then(|e| cals.iter().find(|c| c.id == e.calendar_id))
        else {
            return Ok(false);
        };
        events.retain(|e| e.calendar_id == cal.id && safe_id(&e.id).is_ok());
        let Some(target) = events.first() else {
            return Ok(false);
        };
        let keys = self.calendar_keys(cal)?;
        // The guest answering: their token, from the event's guest list.
        let ring = self.event_ring(target, &keys);
        let decryptor =
            pkeys::EventDecryptor::new(target, &ring, Some(&keys.calendar)).explained()?;
        let mine: Vec<String> = mine.iter().map(|m| m.trim().to_lowercase()).collect();
        let token = target
            .attendees_events
            .iter()
            .filter_map(|p| decryptor.decrypt_part(p).ok())
            .flat_map(|t| unfold(&t))
            .filter(|l| property(l) == "ATTENDEE")
            .filter_map(|l| split_line(&l))
            .find(|(_, _, value)| address_of(value).is_some_and(|a| mine.contains(&a)))
            .and_then(|(_, params, _)| {
                params
                    .into_iter()
                    .find(|(k, _)| k == "X-PM-TOKEN")
                    .map(|(_, v)| unquoted(&v).to_owned())
            })
            .filter(|t| !t.is_empty())
            .context(t!("sync-proton-calendar-not-a-guest"))?;
        let calendar_public = keys.calendar.public_key();
        let now = chrono::Utc::now().timestamp();
        for (i, e) in events.iter().enumerate() {
            // A cancelled occurrence of a series isn't answered.
            let cancelled = e
                .calendar_events
                .iter()
                .filter(|p| !p.is_encrypted())
                .flat_map(|p| unfold(&p.data))
                .any(|l| l.eq_ignore_ascii_case("STATUS:CANCELLED"));
            if cancelled {
                continue;
            }
            let Some(current) = e.attendees.iter().find(|a| a.token == token) else {
                if i == 0 {
                    bail!(t!("sync-proton-calendar-not-a-guest"));
                }
                continue;
            };
            let new = if i == 0 {
                answer
            } else if current.status == answer || current.status == NEEDS_ACTION {
                continue;
            } else {
                NEEDS_ACTION
            };
            let event_id = safe_id(&e.id)?;
            let cal_id = safe_id(&cal.id)?;
            // Still the address's: moved over to the calendar key, which
            // outlives the address key being rotated away.
            if let Some(packet) = e.address_key_packet.as_deref().filter(|p| !p.is_empty()) {
                let ring = self.event_ring(e, &keys);
                let session = ring
                    .decrypt_session_key(&b64_decode(packet).explained()?)
                    .explained()?;
                let shared = b64(session.encrypt_to(&calendar_public).explained()?);
                self.pim(
                    reqwest::Method::PUT,
                    &format!("/calendar/v1/{cal_id}/events/{event_id}/upgrade"),
                    &[],
                    Some(&json!({"SharedKeyPacket": shared})),
                )?;
            }
            self.pim(
                reqwest::Method::PUT,
                &format!(
                    "/calendar/v1/{cal_id}/events/{event_id}/attendees/{}",
                    safe_id(&current.id)?
                ),
                &[],
                Some(&json!({"Status": new, "UpdateTime": now, "Comment": Value::Null})),
            )?;
            let notifies = |s: i64| s == TENTATIVE || s == ACCEPTED;
            let alarms = match (notifies(current.status), notifies(new)) {
                (false, true) if !e.has_alarms() => Some(NotificationsUpdate::Defaults),
                (true, false) => Some(NotificationsUpdate::Replace(Vec::new())),
                _ => None,
            };
            if let Some(n) = alarms {
                self.put_personal(cal_id, event_id, e.color.as_deref(), &n)?;
            }
        }
        Ok(true)
    }

    /// A member's own colour and reminders for one event (Proton's
    /// personal part): the colour always sent, as it is.
    fn put_personal(
        &self,
        calendar: &str,
        event: &str,
        color: Option<&str>,
        n: &NotificationsUpdate,
    ) -> Result<()> {
        self.pim(
            reqwest::Method::PUT,
            &format!(
                "/calendar/v1/{}/events/{}/personal",
                safe_id(calendar)?,
                safe_id(event)?
            ),
            &[],
            Some(&pcal::personal_body(color, n)),
        )
        .map(drop)
    }

    /// Proton's batch of event changes for one calendar; each answer.
    fn sync_events(&self, cal: &ProtonCalendar, events: Vec<Value>) -> Result<Vec<Value>> {
        let v = self.pim(
            reqwest::Method::PUT,
            &format!("/calendar/v1/{}/events/sync", safe_id(&cal.id)?),
            &[],
            Some(&json!({"MemberID": cal.member, "Events": events})),
        )?;
        Ok(v["Responses"].as_array().cloned().unwrap_or_default())
    }
}

/// One event's parts, decrypted and put together, with its guests'
/// answers and the member's reminders. `None` for one whose session key
/// or parts can't be read.
fn event_of(
    e: &CalendarEvent,
    address: &KeyRing,
    key: &UnlockedKey,
    prodid: &str,
) -> Option<Event> {
    let decryptor = pkeys::EventDecryptor::new(e, address, Some(key)).ok()?;
    let mut parts: Vec<String> = e
        .shared_events
        .iter()
        .chain(&e.calendar_events)
        .chain(&e.attendees_events)
        .filter_map(|p| decryptor.decrypt_part(p).ok())
        .collect();
    if let Some(n) = &e.notifications {
        let alarms = alarm_lines(n);
        if !alarms.is_empty() {
            parts.push(format!(
                "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\n{}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
                alarms.join("\r\n")
            ));
        }
    }
    let answers: HashMap<String, i64> = e
        .attendees
        .iter()
        .map(|a| (a.token.clone(), a.status))
        .collect();
    let mut event = ical::parse(&merged_event(&parts, &answers, prodid))
        .events
        .into_iter()
        .next()?;
    event.source.clear();
    // Picacho's own lines are Picacho's to write: none come from the
    // event's author.
    event.kept = event
        .kept
        .lines()
        .filter(|l| !l.is_empty() && !l.to_ascii_uppercase().starts_with("X-PICACHO"))
        .map(|l| format!("{l}\r\n"))
        .collect();
    if e.is_internal_invite(spec::PROP_INTERNAL_INVITE_FLAG) {
        event.kept.push_str(&format!("{PROTON_INVITE}\r\n"));
    }
    Some(event)
}

mod busy;
mod share;
mod split;
pub use share::{CalendarShare, MAX_LINKS, PublicLink, ShareState, SharedInvitation};

#[cfg(test)]
mod tests;
