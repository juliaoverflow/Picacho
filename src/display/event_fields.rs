//! The event editor's further details, as text and back: who takes part
//! (PARTICIPANT), places (VLOCATION) and things used (VRESOURCE) of RFC
//! 9073, links (LINK), concepts (CONCEPT), groups (REFID) and relations
//! with a gap (RELATED-TO, GAP) of RFC 9253, data for programs
//! (STRUCTURED-DATA), a description with formatting (STYLED-DESCRIPTION,
//! inline or by address, read when asked), and reminders on arriving at or
//! leaving a place (RFC 9074 PROXIMITY).
//!
//! Each row is a value with what it is in front, as the contact editor's
//! are: `speaker: Bo Ek <bo@example.se>`, `parking: Garage P3
//! <https://…>`, `describedby: Agenda <https://…>`, `finishtostart PT15M:
//! other-uid`. A row shown unchanged is written back as it came
//! (`raw`), with everything it had that isn't shown.
use super::lazy_input::LazyInput;
use super::multi_input::{MultiField, MultiInput};
use super::*;
use crate::sync::ical::{
    Event,
    alarms::LocationReminder,
    extended::{
        EventResource, Extended, Link, Participant, Place, Relation, StructuredData,
        StyledDescription, gap_value, parse_gap,
    },
};

/// PARTICIPANT-TYPE values (RFC 9073 §6.2).
const PARTICIPANT_TYPES: [&str; 10] = [
    "ACTIVE",
    "INACTIVE",
    "SPONSOR",
    "CONTACT",
    "BOOKING-CONTACT",
    "EMERGENCY-CONTACT",
    "PUBLICITY-CONTACT",
    "PLANNER-CONTACT",
    "PERFORMER",
    "SPEAKER",
];
/// RELTYPE values (RFC 5545 §3.2.15, RFC 9253 §5.2) other than the
/// parent a task's subtask names (`Event::parent`).
const RELATION_TYPES: [&str; 11] = [
    "CHILD",
    "SIBLING",
    "FINISHTOSTART",
    "FINISHTOFINISH",
    "STARTTOFINISH",
    "STARTTOSTART",
    "FIRST",
    "NEXT",
    "DEPENDS-ON",
    "REFID",
    "CONCEPT",
];
/// PROXIMITY values (RFC 9074 §8.1).
const PROXIMITY: [&str; 4] = ["ARRIVE", "DEPART", "CONNECT", "DISCONNECT"];

/// The event editor's further fields.
pub(super) struct EventExtras {
    pub participants: MultiInput,
    pub places: MultiInput,
    pub resources: MultiInput,
    pub links: MultiInput,
    pub concepts: MultiInput,
    pub groups: MultiInput,
    pub relations: MultiInput,
    pub data: MultiInput,
    pub nearby: MultiInput,
    /// The description with formatting (its text, or its address).
    pub styled: LazyInput,
    /// What the event held when shown: rows shown unchanged are written
    /// back as they came.
    pub held: Extended,
    pub held_nearby: Vec<LocationReminder>,
    /// The notes as shown, to tell whether they were changed.
    pub held_notes: String,
    /// Shown (the editor's "More details").
    pub open: bool,
    /// A formatted description by address, read when asked: its text, or
    /// why it couldn't be read.
    pub loaded: Option<Result<String, String>>,
}

impl EventExtras {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let mut multi = |placeholder: &str| MultiInput::new(placeholder, window, cx);
        Self {
            participants: multi(t!("calendar-fields-participant-placeholder")),
            places: multi(t!("calendar-fields-place-placeholder")),
            resources: multi(t!("calendar-fields-resource-placeholder")),
            links: multi(t!("calendar-fields-link-placeholder")),
            concepts: multi(t!("calendar-fields-concept-placeholder")),
            groups: multi(t!("calendar-fields-group-placeholder")),
            relations: multi(t!("calendar-fields-relation-placeholder")),
            data: multi(t!("calendar-fields-data-placeholder")),
            nearby: multi(t!("calendar-fields-nearby-placeholder")),
            styled: LazyInput::new(
                || t!("calendar-fields-formatted-placeholder").to_string(),
                false,
            ),
            held: Extended::default(),
            held_nearby: Vec::new(),
            held_notes: String::new(),
            open: false,
            loaded: None,
        }
    }
    pub(super) fn lazy(&self) -> [&LazyInput; 1] {
        [&self.styled]
    }
    /// Its fields, to make again in another window.
    pub(super) fn fields_mut(&mut self) -> ([&mut LazyInput; 1], [&mut MultiInput; 9]) {
        (
            [&mut self.styled],
            [
                &mut self.participants,
                &mut self.places,
                &mut self.resources,
                &mut self.links,
                &mut self.concepts,
                &mut self.groups,
                &mut self.relations,
                &mut self.data,
                &mut self.nearby,
            ],
        )
    }
}

/// `text` without anything that can't go in a one-line field.
fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

/// `name <target>`, or either alone.
fn named(name: &str, target: &str) -> String {
    match (name.trim().is_empty(), target.trim().is_empty()) {
        (false, false) => format!("{} <{}>", one_line(name), target),
        (false, true) => one_line(name),
        (true, false) => target.to_owned(),
        (true, true) => String::new(),
    }
}

/// `name <target>` read back: (name, target). A lone URI (or address,
/// where `address` says one counts) is the target.
fn read_named(text: &str, address: bool) -> (String, String) {
    let text = text.trim();
    if let Some(open) = text.rfind('<')
        && text.ends_with('>')
    {
        return (
            text[..open].trim().to_owned(),
            text[open + 1..text.len() - 1].trim().to_owned(),
        );
    }
    let lone = !text.contains(char::is_whitespace);
    if lone && (super::contact_fields::uri_like(text) || (address && text.contains('@'))) {
        return (String::new(), text.to_owned());
    }
    (text.to_owned(), String::new())
}

/// Splits `label: value` (at the first colon and space, so a label may
/// hold a URI) where the label passes `is_label`; otherwise it's all the
/// value.
fn split_label(line: &str, is_label: impl Fn(&str) -> bool) -> (String, String) {
    let line = line.trim();
    let split = match line.find(": ") {
        Some(at) => Some((&line[..at], &line[at + 2..])),
        None => line.strip_suffix(':').map(|label| (label, "")),
    };
    if let Some((label, rest)) = split
        && is_label(label.trim())
    {
        return (label.trim().to_owned(), rest.trim().to_owned());
    }
    (String::new(), line.to_owned())
}

/// A word of letters, digits and dashes.
fn token(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_')
}

/// A participant as the editor shows it: `speaker: Bo Ek <bo@example.se>`.
pub(super) fn write_participant(p: &Participant) -> String {
    let who = named(
        if p.name.is_empty() {
            &p.description
        } else {
            &p.name
        },
        &p.address,
    );
    if p.kind.is_empty() {
        who
    } else {
        format!("{}: {who}", p.kind.to_lowercase())
    }
}

/// A participant row read back; `Err` with the row where it names no one.
pub(super) fn read_participant(row: &str) -> Result<Participant, String> {
    let (kind, rest) = split_label(row, |l| {
        PARTICIPANT_TYPES.contains(&l.to_ascii_uppercase().replace(' ', "-").as_str())
    });
    let (name, address) = read_named(&rest, true);
    if name.is_empty() && address.is_empty() {
        return Err(row.to_owned());
    }
    Ok(Participant {
        kind: kind.to_ascii_uppercase().replace(' ', "-"),
        name,
        address: address
            .strip_prefix("mailto:")
            .unwrap_or(&address)
            .to_owned(),
        ..Default::default()
    })
}

/// A place: `parking, garage: Garage P3 <https://…>`.
pub(super) fn write_place(p: &Place) -> String {
    let what = named(
        if p.name.is_empty() {
            &p.description
        } else {
            &p.name
        },
        &p.url,
    );
    if p.kinds.is_empty() {
        what
    } else {
        format!("{}: {what}", p.kinds.join(", "))
    }
}

pub(super) fn read_place(row: &str) -> Result<Place, String> {
    let (kinds, rest) = split_label(row, |l| {
        l.split(',').all(|k| token(k.trim())) && !l.contains("://")
    });
    let (name, url) = read_named(&rest, false);
    if name.is_empty() && url.is_empty() {
        return Err(row.to_owned());
    }
    Ok(Place {
        name,
        url,
        kinds: kinds
            .split(',')
            .map(|k| k.trim().to_ascii_lowercase())
            .filter(|k| !k.is_empty())
            .collect(),
        ..Default::default()
    })
}

/// A thing used: `projector: Beamer`.
pub(super) fn write_resource(r: &EventResource) -> String {
    let name = one_line(if r.name.is_empty() {
        &r.description
    } else {
        &r.name
    });
    match (r.kind.is_empty(), name.is_empty()) {
        (true, _) => name,
        (false, true) => r.kind.to_lowercase(),
        (false, false) => format!("{}: {name}", r.kind.to_lowercase()),
    }
}

pub(super) fn read_resource(row: &str) -> Result<EventResource, String> {
    let (kind, name) = split_label(row, token);
    let row = row.trim();
    // A type alone (`projector`).
    let (kind, name) = if kind.is_empty() && token(&name) && name == row {
        (name, String::new())
    } else {
        (kind, name)
    };
    if kind.is_empty() && name.is_empty() {
        return Err(row.to_owned());
    }
    Ok(EventResource {
        kind: kind.to_ascii_uppercase(),
        name,
        ..Default::default()
    })
}

/// A link: `describedby: Agenda <https://…>`.
pub(super) fn write_link(l: &Link) -> String {
    let what = named(&l.label, &l.target);
    if l.rel.is_empty() || !token(&l.rel) {
        what
    } else {
        format!("{}: {what}", l.rel)
    }
}

pub(super) fn read_link(row: &str) -> Result<Link, String> {
    let (rel, rest) = split_label(row, token);
    let (label, target) = match read_named(&rest, false) {
        // Another component's UID alone.
        (name, t) if t.is_empty() && !name.contains(char::is_whitespace) => (String::new(), name),
        named => named,
    };
    if target.is_empty() || target.contains(char::is_whitespace) {
        return Err(row.to_owned());
    }
    // RFC 9253 §6.2: a URI, else another component's UID.
    let kind = if super::contact_fields::uri_like(&target) {
        "URI"
    } else {
        "UID"
    };
    Ok(Link {
        target,
        kind: kind.into(),
        rel,
        label,
        ..Default::default()
    })
}

/// A relation: `finishtostart PT15M: other-uid`.
pub(super) fn write_relation(r: &Relation) -> String {
    let mut label = r.kind.to_lowercase();
    if let Some(g) = r.gap.filter(|g| *g != 0) {
        label = format!("{label} {}", gap_value(g));
    }
    format!("{label}: {}", r.target)
}

pub(super) fn read_relation(row: &str) -> Result<Relation, String> {
    let (label, target) = split_label(row, |l| {
        let mut words = l.split_whitespace();
        let kind = words.next().unwrap_or_default().to_ascii_uppercase();
        let gap = words.next();
        words.next().is_none()
            && (RELATION_TYPES.contains(&kind.as_str()) || kind.starts_with("X-"))
            && gap.is_none_or(|g| parse_gap(g).is_some())
    });
    if label.is_empty() || target.is_empty() || target.contains(char::is_whitespace) {
        return Err(row.to_owned());
    }
    let mut words = label.split_whitespace();
    let kind = words.next().unwrap_or_default().to_ascii_uppercase();
    let gap = words.next().and_then(parse_gap);
    Ok(Relation {
        target,
        kind,
        gap,
        ..Default::default()
    })
}

/// Data for programs: `application/ld+json https://schema.org: {…}`, or
/// by address `text/vcard: <https://…>`.
pub(super) fn write_data(d: &StructuredData) -> String {
    let value = if d.is_uri {
        format!("<{}>", d.value)
    } else {
        one_line(&d.value)
    };
    let label = [d.media_type.as_str(), d.schema.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if label.is_empty() {
        value
    } else {
        format!("{label}: {value}")
    }
}

pub(super) fn read_data(row: &str) -> Result<StructuredData, String> {
    // The media type has a slash; the schema, where given, is a URI.
    let (label, value) = split_label(row, |l| {
        let mut words = l.split_whitespace();
        let kind = words.next().unwrap_or_default();
        let schema = words.next();
        words.next().is_none()
            && kind.contains('/')
            && token(&kind.replace(['/', '+'], ""))
            && schema.is_none_or(super::contact_fields::uri_like)
    });
    let mut words = label.split_whitespace();
    let media_type = words.next().unwrap_or_default().to_ascii_lowercase();
    let schema = words.next().unwrap_or_default().to_owned();
    let value = value.trim();
    let uri = value
        .strip_prefix('<')
        .and_then(|v| v.strip_suffix('>'))
        .map(str::trim);
    match uri {
        Some(u) if super::contact_fields::uri_like(u) => Ok(StructuredData {
            media_type,
            schema,
            value: u.to_owned(),
            is_uri: true,
            ..Default::default()
        }),
        // RFC 9073 §6.6: inline data says what it is and its schema.
        None if !value.is_empty() && !media_type.is_empty() && !schema.is_empty() => {
            Ok(StructuredData {
                media_type,
                schema,
                value: value.to_owned(),
                is_uri: false,
                ..Default::default()
            })
        }
        _ => Err(row.to_owned()),
    }
}

/// A reminder on arriving or leaving: `arrive: Office <geo:40.4,-79.9>`,
/// `connect`.
pub(super) fn write_nearby(r: &LocationReminder) -> String {
    let places = r
        .places
        .iter()
        .map(|p| named(&p.name, &p.url))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("; ");
    let kind = r.kind.to_lowercase();
    if places.is_empty() {
        kind
    } else {
        format!("{kind}: {places}")
    }
}

pub(super) fn read_nearby(row: &str) -> Result<LocationReminder, String> {
    let row = row.trim();
    let (kind, rest) = match split_label(row, |l| {
        PROXIMITY.contains(&l.to_ascii_uppercase().as_str())
    }) {
        (k, r) if !k.is_empty() => (k, r),
        (_, r) if PROXIMITY.contains(&r.to_ascii_uppercase().as_str()) => (r, String::new()),
        _ => return Err(row.to_owned()),
    };
    let kind = kind.to_ascii_uppercase();
    let places: Vec<Place> = rest
        .split(';')
        .map(|p| read_named(p, false))
        .filter(|(n, u)| !n.is_empty() || !u.is_empty())
        .map(|(name, url)| Place {
            name,
            url,
            ..Default::default()
        })
        .collect();
    // §8.1: arriving and leaving are at a place.
    if matches!(kind.as_str(), "ARRIVE" | "DEPART") && places.is_empty() {
        return Err(row.to_owned());
    }
    Ok(LocationReminder {
        kind,
        places,
        raw: String::new(),
    })
}

/// A formatted description as the editor shows it: its text, or its
/// address.
pub(super) fn write_styled(d: &StyledDescription) -> String {
    d.value.clone()
}

/// What a list of rows reads as: each row shown unchanged is the item it
/// showed (`held`, as `write` shows it), the others read by `read`.
fn read_rows<T: Clone>(
    rows: Vec<String>,
    held: &[T],
    write: impl Fn(&T) -> String,
    read: impl Fn(&str) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let mut used = vec![false; held.len()];
    rows.iter()
        .map(|row| {
            if let Some(i) = held
                .iter()
                .enumerate()
                .position(|(i, h)| !used[i] && write(h) == *row)
            {
                used[i] = true;
                return Ok(held[i].clone());
            }
            read(row)
        })
        .collect()
}

impl MailApp {
    /// Shows `e`'s further details in the event editor.
    pub(super) fn show_event_extras(&mut self, e: &Event, w: &mut Window, cx: &mut Context<Self>) {
        let held = e.extended();
        let nearby = e.location_reminders();
        let x = &mut self.event_extras;
        x.participants
            .set_values(held.participants.iter().map(write_participant), w, cx);
        x.places
            .set_values(held.places.iter().map(write_place), w, cx);
        x.resources
            .set_values(held.resources.iter().map(write_resource), w, cx);
        x.links.set_values(held.links.iter().map(write_link), w, cx);
        x.concepts.set_values(held.concepts.clone(), w, cx);
        x.groups.set_values(held.refids.clone(), w, cx);
        x.relations
            .set_values(held.relations.iter().map(write_relation), w, cx);
        x.data.set_values(held.data.iter().map(write_data), w, cx);
        x.nearby.set_values(nearby.iter().map(write_nearby), w, cx);
        let styled = held
            .styled
            .iter()
            .find(|d| !d.derived)
            .map(write_styled)
            .unwrap_or_default();
        x.styled.update(w, cx, |i, w, cx| i.set_text(styled, w, cx));
        x.held_notes = e.description.clone();
        // Open where it has any of them.
        x.open = held != Extended::default() || !nearby.is_empty();
        x.held = held;
        x.held_nearby = nearby;
        x.loaded = None;
    }

    /// Reads the editor's further details into `event` (as read before the
    /// edit), its notes being `notes` as typed. `Err` says which row
    /// doesn't read.
    pub(super) fn read_event_extras(
        &self,
        event: &mut Event,
        notes: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let x = &self.event_extras;
        let invalid =
            |what: &str, row: String| t!("calendar-fields-invalid", what = what, row = row);
        let participants = read_rows(
            x.participants.values(cx),
            &x.held.participants,
            write_participant,
            read_participant,
        )
        .map_err(|r| invalid(t!("calendar-fields-participants"), r))?;
        let places = read_rows(x.places.values(cx), &x.held.places, write_place, read_place)
            .map_err(|r| invalid(t!("calendar-fields-places"), r))?;
        let resources = read_rows(
            x.resources.values(cx),
            &x.held.resources,
            write_resource,
            read_resource,
        )
        .map_err(|r| invalid(t!("calendar-fields-resources"), r))?;
        let links = read_rows(x.links.values(cx), &x.held.links, write_link, read_link)
            .map_err(|r| invalid(t!("calendar-fields-links"), r))?;
        let concepts = x
            .concepts
            .values(cx)
            .into_iter()
            .map(|c| {
                if super::contact_fields::uri_like(&c) || x.held.concepts.contains(&c) {
                    Ok(c)
                } else {
                    Err(invalid(t!("calendar-fields-concepts"), c))
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let relations = read_rows(
            x.relations.values(cx),
            &x.held.relations,
            write_relation,
            read_relation,
        )
        .map_err(|r| invalid(t!("calendar-fields-relations"), r))?;
        let data = read_rows(x.data.values(cx), &x.held.data, write_data, read_data)
            .map_err(|r| invalid(t!("calendar-fields-data"), r))?;
        let nearby = read_rows(
            x.nearby.values(cx),
            &x.held_nearby,
            write_nearby,
            read_nearby,
        )
        .map_err(|r| invalid(t!("calendar-fields-nearby"), r))?;
        // The description with formatting: unchanged, every form of it
        // stays; changed, it's the new one alone (the others were made
        // from the old, RFC 9073 §5.3), and the notes follow it where they
        // weren't changed themselves.
        let styled_text = x.styled.get(w, cx).read(cx).value().trim().to_owned();
        let primary = x.held.styled.iter().find(|d| !d.derived);
        let styled = if primary.map(write_styled).unwrap_or_default() == styled_text {
            x.held.styled.clone()
        } else if styled_text.is_empty() {
            Vec::new()
        } else {
            let is_uri = crate::sync::ical::extended::fetchable_styled(&styled_text).is_some();
            let media_type = primary
                .map(|p| p.media_type.clone())
                .filter(|_| !is_uri)
                .unwrap_or_else(|| "text/html".to_owned());
            if !is_uri && notes == x.held_notes {
                event.description = if media_type.contains("html") {
                    crate::sync::mime::html_to_text(&styled_text)
                        .trim()
                        .to_owned()
                } else {
                    styled_text.clone()
                };
            }
            vec![StyledDescription {
                media_type,
                value: styled_text,
                is_uri,
                ..Default::default()
            }]
        };
        event.set_extended(&Extended {
            participants,
            places,
            resources,
            styled,
            data,
            links,
            concepts,
            refids: x.groups.values(cx),
            relations,
        });
        event.set_location_reminders(&nearby);
        Ok(())
    }

    /// The event editor's further details, below a "More details" switch.
    pub(super) fn event_extras_rows(&self, busy: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let x = &self.event_extras;
        let toggle = self.button(
            "event-more",
            if x.open {
                t!("calendar-fields-fewer")
            } else {
                t!("calendar-fields-more")
            },
            if x.open { "chevron-up" } else { "chevron-down" },
            Action::EventMore,
            false,
            cx,
        );
        let mut out = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().flex().child(toggle));
        if !x.open {
            return out;
        }
        let multi = |f: MultiField, label: &str| self.multi_field(f, label, busy, cx);
        let label = |text: &'static str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text)
        };
        let styled_uri = x
            .held
            .styled
            .iter()
            .find(|d| !d.derived && d.is_uri)
            .map(|d| d.value.clone());
        let mut styled = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(label(t!("calendar-fields-formatted")))
            .child(
                div()
                    .id("event-formatted")
                    .debug_selector(|| "event-formatted".into())
                    .child(field(Input::new(x.styled.shown(cx)), c, busy)),
            );
        // RFC 9073 §9.1, §10.1: an address is read only when asked.
        if styled_uri.is_some() {
            styled = styled.child(div().flex().child(self.button(
                "event-formatted-load",
                t!("calendar-fields-formatted-load"),
                "download",
                Action::LoadFormattedNotes,
                false,
                cx,
            )));
        }
        if let Some(loaded) = &x.loaded {
            let (text, color) = match loaded {
                Ok(t) => (t.clone(), c.text),
                Err(e) => (e.clone(), c.danger),
            };
            styled = styled.child(
                div()
                    .id("event-formatted-loaded")
                    .max_h(px(240.))
                    .overflow_y_scroll()
                    .p_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.soft))
                    .text_size(c.ts(12.))
                    .text_color(rgb(color))
                    .child(text),
            );
        }
        out = out
            .child(multi(
                MultiField::EventParticipants,
                t!("calendar-fields-participants"),
            ))
            .child(multi(MultiField::EventPlaces, t!("calendar-fields-places")))
            .child(multi(
                MultiField::EventResources,
                t!("calendar-fields-resources"),
            ))
            .child(styled)
            .child(multi(MultiField::EventLinks, t!("calendar-fields-links")))
            .child(multi(
                MultiField::EventConcepts,
                t!("calendar-fields-concepts"),
            ))
            .child(multi(MultiField::EventGroups, t!("calendar-fields-groups")))
            .child(multi(
                MultiField::EventRelations,
                t!("calendar-fields-relations"),
            ))
            .child(multi(MultiField::EventData, t!("calendar-fields-data")))
            .child(multi(MultiField::EventNearby, t!("calendar-fields-nearby")));
        out
    }

    /// Whether the editor shows the event's further details: where its
    /// calendar keeps its iCalendar whole (CalDAV, Pinal), and the whole
    /// event is edited (they're the series', not one repeat's).
    pub(super) fn event_extras_shown(&self) -> bool {
        (self.event_occurrence.is_none()
            || self.event_all_repeats
            || self.event_repeat == super::calendar::Repeat::Never)
            && self
                .backend
                .keeps_icalendar(&self.item_editors.event_calendar)
    }

    /// Reads the formatted description the event gives by address, now
    /// that it's asked for, off the window's thread.
    pub(super) fn load_formatted_notes(&mut self, cx: &mut Context<Self>) {
        let Some(uri) = self
            .event_extras
            .held
            .styled
            .iter()
            .find(|d| !d.derived && d.is_uri)
            .map(|d| d.value.clone())
        else {
            return;
        };
        self.task(
            cx,
            move |b| b.fetch_styled_description(&uri),
            |this, result: anyhow::Result<String>, cx| {
                this.event_extras.loaded = Some(result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }
}

#[cfg(test)]
#[path = "event_fields_tests.rs"]
mod tests;
