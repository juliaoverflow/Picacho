//! Trips in mail: the flights, trains, buses, hotel stays and rental cars
//! an account's mail says are booked, found without contacting anyone, for
//! each Summary's Trips section, and as calendar events on request.
//!
//! Where a message's bookings come from, in order of trust:
//!
//! 1. **Markup.** Airlines, railways, hotels and booking sites put
//!    schema.org reservations (`FlightReservation`, `TrainReservation`,
//!    `BusReservation`, `LodgingReservation`, `RentalCarReservation`) in
//!    their mail as JSON-LD, for Gmail's trip cards: the confirmation code,
//!    flight or train number, where from and to, departure and arrival
//!    times with their offsets, gate, terminal, seat, boarding and check-in
//!    times, as the sender states them (`markup`).
//! 2. **Text.** Mail about a trip (by its subject or sender) whose sender
//!    gave no markup is read line by line (`text`): flight numbers
//!    ("UA 123", with an airline's designator or a "Flight" label), routes
//!    of airport codes ("SFO → JFK", "San Francisco (SFO)"), train numbers
//!    and stations, a hotel's check-in and check-out, and labelled values
//!    ("Gate B22", "Boarding 7:50 AM", "Confirmation code: ABC123") in the
//!    languages Picacho speaks.
//!
//! `summarize` gathers every message's bookings into one per segment (a
//! confirmation, a gate change and a check-in reminder are one flight, the
//! latest saying what's current) and the segments into trips: consecutive
//! ones close in time, sharing a confirmation code, or continuing from where
//! the last one arrived. `calendar` makes each segment an event.
//!
//! Nothing here looks a booking up: the airline's check-in page is only a
//! link (http or https), opened on request.
pub mod calendar;
mod markup;
mod places;
mod summary;
#[cfg(test)]
mod tests;
mod text;
mod when;

use serde::{Deserialize, Serialize};

pub use places::{airport_city, airport_zone};
pub use summary::{Booked, HIDDEN_PREFERENCE, Trip, apply_hidden, summarize};
pub use when::When;

/// Bookings one message may hold at most (a long itinerary's flights, its
/// hotels and its car); past this the rest is left out.
const MAX_SEGMENTS: usize = 24;
/// The longest text kept in any field (names, addresses, codes).
const MAX_FIELD: usize = 160;
/// The longest a booking lasts, in days (a long stay or rental).
const MAX_LENGTH_DAYS: i64 = 92;

/// What is booked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    Flight,
    Train,
    Bus,
    Hotel,
    /// A rental car: picked up (`start`, `from`) and dropped off (`end`, `to`).
    Car,
}

impl Kind {
    /// Whether it takes you from one place to another.
    pub fn travels(self) -> bool {
        matches!(self, Self::Flight | Self::Train | Self::Bus)
    }
    /// The icon the Summary shows it with.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Flight => "plane",
            Self::Train => "train-front",
            Self::Bus => "bus",
            Self::Hotel => "bed-double",
            Self::Car => "car",
        }
    }
    /// Its name, as a booking's row says it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Flight => t!("trips-flight"),
            Self::Train => t!("trips-train"),
            Self::Bus => t!("trips-bus"),
            Self::Hotel => t!("trips-hotel"),
            Self::Car => t!("trips-car-rental"),
        }
    }
    /// Its name for other programs and in keys, in every language.
    pub fn id(self) -> &'static str {
        match self {
            Self::Flight => "flight",
            Self::Train => "train",
            Self::Bus => "bus",
            Self::Hotel => "hotel",
            Self::Car => "car",
        }
    }
}

/// Whether a booking still stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    #[default]
    Confirmed,
    Cancelled,
}

impl Status {
    /// Its name for other programs, in every language.
    pub fn id(self) -> &'static str {
        match self {
            Self::Confirmed => "confirmed",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Where a booking was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// The sender's schema.org markup.
    Markup,
    /// The message's subject and text.
    Text,
}

impl Source {
    /// Its name for other programs, in every language.
    pub fn id(self) -> &'static str {
        match self {
            Self::Markup => "markup",
            Self::Text => "text",
        }
    }
}

/// An airport, station, stop or address a booking names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// Its IATA code ("SFO"), for an airport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Its name as the booking writes it ("San Francisco International",
    /// "Berlin Hbf").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl Place {
    /// An airport by its code.
    fn airport(code: &str) -> Self {
        Self {
            code: Some(code.to_owned()),
            name: None,
        }
    }
    /// A place by its name.
    fn named(name: &str) -> Option<Self> {
        let name = clean(name)?;
        Some(Self {
            code: None,
            name: Some(name),
        })
    }
    /// Its city: an airport's from its code, else its name.
    pub fn city(&self) -> Option<String> {
        self.code
            .as_deref()
            .and_then(airport_city)
            .map(str::to_owned)
            .or_else(|| self.name.clone())
    }
    /// How a booking's row names it: "SFO", else its name.
    pub fn short(&self) -> String {
        self.code
            .clone()
            .or_else(|| self.name.clone())
            .unwrap_or_default()
    }
    /// How it's named in full: "San Francisco (SFO)", or its name.
    pub fn long(&self) -> String {
        match (
            &self.code,
            self.name
                .as_deref()
                .or_else(|| self.code.as_deref().and_then(airport_city)),
        ) {
            (Some(code), Some(name)) if name != code => format!("{name} ({code})"),
            (Some(code), _) => code.clone(),
            (None, Some(name)) => name.to_owned(),
            (None, None) => String::new(),
        }
    }
    /// Whether two names are of one place, or of one city's airports (JFK
    /// and LGA are both New York).
    pub fn same(&self, other: &Self) -> bool {
        match (&self.code, &other.code) {
            (Some(a), Some(b)) if a == b => return true,
            (Some(a), Some(b)) => {
                return airport_city(a).is_some() && airport_city(a) == airport_city(b);
            }
            _ => {}
        }
        match (self.city(), other.city()) {
            (Some(a), Some(b)) => a.to_lowercase() == b.to_lowercase(),
            _ => false,
        }
    }
    fn is_empty(&self) -> bool {
        self.code.is_none() && self.name.is_none()
    }
}

/// One booking: a flight, a train or bus ride, a hotel stay or a rental
/// car, as one message tells of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segment {
    pub kind: Kind,
    #[serde(default)]
    pub status: Status,
    /// The confirmation code (an airline's PNR, "ABC123"), or the hotel's
    /// reservation number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<String>,
    /// The airline, railway, bus line, hotel chain or rental company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// The flight, train or bus number ("UA 123", "ICE 597").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// The hotel's name, or the car's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The hotel's address, or where the car is picked up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Where it leaves from (where a car is picked up).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Place>,
    /// Where it goes (where a car is dropped off).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Place>,
    /// When it leaves, a hotel's check-in, a car's pick-up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<When>,
    /// When it arrives, a hotel's check-out, a car's drop-off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<When>,
    /// When a flight's online check-in opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_in: Option<When>,
    /// When boarding begins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boarding: Option<When>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal: Option<String>,
    /// A train's platform (track).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<String>,
    /// Who travels, as the booking names them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passenger: Option<String>,
    /// The airline's online check-in page (http or https only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_in_url: Option<String>,
    pub source: Source,
}

impl Segment {
    /// A booking of `kind` with nothing known yet.
    fn new(kind: Kind, source: Source) -> Self {
        Self {
            kind,
            status: Status::Confirmed,
            confirmation: None,
            provider: None,
            number: None,
            name: None,
            address: None,
            from: None,
            to: None,
            start: None,
            end: None,
            check_in: None,
            boarding: None,
            gate: None,
            terminal: None,
            platform: None,
            seat: None,
            passenger: None,
            check_in_url: None,
            source,
        }
    }

    /// What it is known by across emails: its kind, number (or
    /// confirmation, or name, or route) and day.
    pub fn key(&self) -> String {
        let day = self
            .start
            .map(|w| w.day().format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let what = if let Some(n) = self.number.as_deref().filter(|_| self.kind.travels()) {
            normal_number(n)
        } else if let Some(c) = &self.confirmation {
            c.to_uppercase()
        } else if let Some(name) = &self.name {
            name.to_lowercase()
        } else {
            format!(
                "{}-{}",
                self.from.as_ref().map(Place::short).unwrap_or_default(),
                self.to.as_ref().map(Place::short).unwrap_or_default()
            )
            .to_lowercase()
        };
        format!("{}:{what}:{day}", self.kind.id())
    }

    /// When it ends, or else when it starts.
    pub fn last(&self) -> Option<When> {
        self.end.or(self.start)
    }

    /// The time zone of where it starts (a departure airport's).
    pub fn start_zone(&self) -> Option<chrono_tz::Tz> {
        place_zone(self.from.as_ref())
    }

    /// The time zone of where it ends (an arrival airport's); a hotel's
    /// and a car's are where they start.
    pub fn end_zone(&self) -> Option<chrono_tz::Tz> {
        if self.kind.travels() {
            place_zone(self.to.as_ref())
        } else {
            self.start_zone()
        }
    }

    /// When it starts, as Unix seconds (see `When::instant`).
    pub fn start_instant(&self) -> Option<i64> {
        self.start.map(|w| w.instant(self.start_zone()))
    }

    /// When it ends (or else starts), as Unix seconds.
    pub fn end_instant(&self) -> Option<i64> {
        match self.end {
            Some(w) => Some(w.instant(self.end_zone())),
            None => self.start_instant(),
        }
    }

    /// How a row names it: "UA 123 · SFO → JFK", "The Grand Hotel",
    /// "ICE 597 · Berlin Hbf → München Hbf".
    pub fn title(&self) -> String {
        let route = match (&self.from, &self.to) {
            (Some(f), Some(t)) if self.kind.travels() => {
                Some(format!("{} → {}", f.short(), t.short()))
            }
            _ => None,
        };
        let parts: Vec<String> = match self.kind {
            Kind::Hotel => vec![
                self.name
                    .clone()
                    .or_else(|| self.provider.clone())
                    .unwrap_or_else(|| Kind::Hotel.label().to_owned()),
            ],
            Kind::Car => vec![
                self.provider
                    .clone()
                    .or_else(|| self.name.clone())
                    .unwrap_or_else(|| Kind::Car.label().to_owned()),
            ],
            _ => {
                let mut parts: Vec<String> = Vec::new();
                parts.extend(self.number.clone());
                parts.extend(route);
                if parts.is_empty() {
                    parts.push(
                        self.provider
                            .clone()
                            .unwrap_or_else(|| self.kind.label().to_owned()),
                    );
                }
                parts
            }
        };
        parts.join(" · ")
    }

    /// When it starts, in the language shown: "Mon, Mar 15 8:30 AM", or
    /// its day alone.
    pub fn when_label(&self) -> Option<String> {
        use crate::i18n::dates::Local as _;
        let w = self.start?;
        let day = w.day().local(t!("dates-weekday-month-day"));
        Some(match w.time() {
            Some(_) => format!("{day} {}", w.local.local(t!("dates-time"))),
            None => day,
        })
    }

    /// Its gate, terminal, platform and seat, as a widget's row says them:
    /// "Gate F12 · Terminal 3 · Seat 14C".
    pub fn facts_label(&self) -> String {
        let mut facts: Vec<String> = Vec::new();
        facts.extend(
            self.gate
                .as_ref()
                .map(|g| t!("trips-gate", gate = g.clone())),
        );
        facts.extend(
            self.terminal
                .as_ref()
                .map(|t| t!("trips-terminal", terminal = t.clone())),
        );
        facts.extend(
            self.platform
                .as_ref()
                .map(|p| t!("trips-platform", platform = p.clone())),
        );
        facts.extend(
            self.seat
                .as_ref()
                .map(|x| t!("trips-seat-short", seat = x.clone())),
        );
        facts.join(" · ")
    }

    /// Fills what it lacks from `other` (an older email's), keeping what it
    /// says itself; a time beats a date alone on the same day.
    fn fill_from(&mut self, other: &Segment) {
        macro_rules! fill {
            ($($field:ident),*) => {$(
                if self.$field.is_none() {
                    self.$field = other.$field.clone();
                }
            )*};
        }
        fill!(
            confirmation,
            provider,
            number,
            name,
            address,
            check_in,
            boarding,
            gate,
            terminal,
            platform,
            seat,
            passenger,
            check_in_url
        );
        for (mine, theirs) in [(&mut self.from, &other.from), (&mut self.to, &other.to)] {
            match (mine.as_mut(), theirs) {
                (None, Some(t)) => *mine = Some(t.clone()),
                (Some(m), Some(t)) => {
                    if m.code.is_none() {
                        m.code = t.code.clone();
                    }
                    if m.name.is_none() {
                        m.name = t.name.clone();
                    }
                }
                _ => {}
            }
        }
        for (mine, theirs) in [(&mut self.start, &other.start), (&mut self.end, &other.end)] {
            match (mine.as_mut(), theirs) {
                (None, Some(t)) => *mine = Some(*t),
                (Some(m), Some(t)) if m.date_only && !t.date_only && m.day() == t.day() => {
                    *m = *t;
                }
                (Some(m), Some(t)) if m.offset.is_none() && m.local == t.local => {
                    m.offset = t.offset;
                }
                _ => {}
            }
        }
        if other.source == Source::Markup {
            self.source = Source::Markup;
        }
    }

    /// Bounds every field: text trimmed and cut to `MAX_FIELD`, codes
    /// uppercase, links checked. Returns None when it says too little to
    /// show (no day, or nothing that tells what it is).
    fn finish(mut self, sent: chrono::NaiveDate) -> Option<Self> {
        for field in [
            &mut self.confirmation,
            &mut self.provider,
            &mut self.number,
            &mut self.name,
            &mut self.address,
            &mut self.gate,
            &mut self.terminal,
            &mut self.platform,
            &mut self.seat,
            &mut self.passenger,
        ] {
            *field = field.as_deref().and_then(clean);
        }
        self.confirmation = self.confirmation.map(|c| c.to_uppercase());
        for place in [&mut self.from, &mut self.to] {
            if let Some(p) = place.as_mut() {
                p.code = p
                    .code
                    .as_deref()
                    .map(str::trim)
                    .filter(|c| c.len() == 3 && c.bytes().all(|b| b.is_ascii_alphabetic()))
                    .map(str::to_uppercase);
                p.name = p.name.as_deref().and_then(clean);
            }
            if place.as_ref().is_some_and(Place::is_empty) {
                *place = None;
            }
        }
        self.check_in_url = self.check_in_url.as_deref().and_then(web_url);
        let start = self.start?;
        if !when::plausible(start.day(), sent) {
            return None;
        }
        // An end before the start, or a time far from it (a misread), is
        // dropped: a stay or rental of months, a check-in or boarding days
        // before departure.
        if self.end.is_some_and(|e| {
            (e.local < start.local && e.day() < start.day())
                || (e.day() - start.day()).num_days() > MAX_LENGTH_DAYS
        }) {
            self.end = None;
        }
        for near in [&mut self.check_in, &mut self.boarding] {
            if near.is_some_and(|w| (start.day() - w.day()).num_days().abs() > 3) {
                *near = None;
            }
        }
        let known = match self.kind {
            Kind::Hotel => {
                self.name.is_some() || self.confirmation.is_some() || self.address.is_some()
            }
            Kind::Car => {
                self.provider.is_some() || self.confirmation.is_some() || self.from.is_some()
            }
            _ => self.number.is_some() || (self.from.is_some() && self.to.is_some()),
        };
        known.then_some(self)
    }
}

/// A flight or train number without spaces or leading zeros, uppercase,
/// for comparing: "UA 0123" and "ua123" are one.
pub(crate) fn normal_number(n: &str) -> String {
    let n: String = n
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase();
    let letters = n.len() - n.trim_start_matches(|c: char| !c.is_ascii_digit()).len();
    let (prefix, digits) = n.split_at(letters);
    let digits = digits.trim_start_matches('0');
    format!("{prefix}{}", if digits.is_empty() { "0" } else { digits })
}

/// The time zone of an airport a place names.
fn place_zone(place: Option<&Place>) -> Option<chrono_tz::Tz> {
    place?.code.as_deref().and_then(airport_zone)
}

/// Text as a field keeps it: one line, spaces as one, without control
/// characters, cut to `MAX_FIELD` characters. None when nothing's left.
fn clean(text: &str) -> Option<String> {
    let one: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let one = one.trim_matches(|c: char| {
        c.is_whitespace() || matches!(c, ':' | ',' | ';' | '|' | '·' | '-' | '–' | '—')
    });
    if one.is_empty() {
        return None;
    }
    Some(one.chars().take(MAX_FIELD).collect())
}

/// An address that opens in a browser, and nothing else (no `javascript:`).
fn web_url(link: &str) -> Option<String> {
    let link = link.trim();
    if link.len() > 2048 {
        return None;
    }
    let url = url::Url::parse(link).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str().is_some()).then(|| url.to_string())
}

/// A message as `find` reads it.
pub struct MailText<'a> {
    pub subject: &'a str,
    /// Its plain text, or the text of its HTML, or its preview.
    pub text: &'a str,
    pub html: Option<&'a str>,
    /// Its sender, as "Name <address>".
    pub from: &'a str,
    /// When it was sent (Unix seconds).
    pub sent: i64,
}

/// The bookings a message holds: its markup's, or else (for mail about a
/// trip) what its text says. A message whose subject says a booking was
/// cancelled marks every booking it holds cancelled.
pub fn find(mail: &MailText<'_>) -> Vec<Segment> {
    if text::rejected(mail.subject) {
        return Vec::new();
    }
    let sent = chrono::DateTime::from_timestamp(mail.sent.max(0), 0)
        .map(|t| t.date_naive())
        .unwrap_or_default();
    let mut found = mail.html.map(markup::from_markup).unwrap_or_default();
    if found.is_empty() && text::about_travel(mail.subject, mail.from) {
        found = text::from_text(mail.subject, mail.text, mail.from, mail.sent);
    } else if !found.is_empty() {
        // Markup without a confirmation code: the text's.
        if let Some(code) = text::confirmation(mail.subject, mail.text) {
            for s in found.iter_mut().filter(|s| s.confirmation.is_none()) {
                s.confirmation = Some(code.clone());
            }
        }
    }
    let cancelled = text::cancelled(mail.subject);
    let mut out: Vec<Segment> = Vec::new();
    for mut s in found {
        if cancelled {
            s.status = Status::Cancelled;
        }
        let Some(s) = s.finish(sent) else { continue };
        if !out.iter().any(|o| o.key() == s.key()) {
            out.push(s);
        }
        if out.len() >= MAX_SEGMENTS {
            break;
        }
    }
    out
}

/// Whether a message may hold a booking by what is known before it is read
/// whole: its subject reads like a trip's, or its sender books trips.
pub fn worth_reading(subject: &str, from: &str) -> bool {
    !text::rejected(subject) && text::about_travel(subject, from)
}

/// Whether mail known only by its headers is worth downloading to read its
/// bookings: its subject says it is about one.
pub fn worth_downloading(subject: &str, from: &str) -> bool {
    !text::rejected(subject) && text::travel_subject(subject) && text::about_travel(subject, from)
}
