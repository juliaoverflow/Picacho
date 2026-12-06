//! What every message says of each booking, gathered: one entry per flight,
//! ride, stay or car (a confirmation, a gate change and a check-in reminder
//! are one flight, the latest email saying what's current, the earlier ones
//! filling in what it leaves out), and the entries gathered into trips.
//!
//! Segments make one trip when, in time order, each starts within
//! `JOIN_GAP` of where the trip got to, shares a confirmation code with it,
//! or (while the trip is away from where it began) leaves from where the
//! last ride arrived within `AWAY_DAYS`: an outbound flight and the return a
//! week later are one trip, with or without a hotel between.
use super::{Kind, Place, Segment, Status};
use crate::manage::parcels::Sighting;
use chrono::NaiveDate;
use std::collections::{HashMap, HashSet};

/// The preference holding the trips hidden by hand: their segments' keys
/// (a JSON list).
pub const HIDDEN_PREFERENCE: &str = "hidden_trips";
/// How long after a trip's last segment the next may start and still be
/// the same trip.
const JOIN_GAP: i64 = 2 * 86_400;
/// How long a trip may be away from where it began, for a ride back (or on)
/// from where the last one arrived to join it.
const AWAY_DAYS: i64 = 30;
/// Segments one trip holds at most.
const MAX_TRIP_SEGMENTS: usize = 40;
/// Emails one segment keeps at most (the newest).
const MAX_EMAILS: usize = 20;

/// A booking as the Summary lists it: what its emails say, and the emails,
/// newest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Booked {
    pub segment: Segment,
    pub emails: Vec<Sighting>,
}

impl Booked {
    pub fn key(&self) -> String {
        self.segment.key()
    }
    /// Its newest email.
    pub fn newest(&self) -> &Sighting {
        &self.emails[0]
    }
    pub fn cancelled(&self) -> bool {
        self.segment.status == Status::Cancelled
    }
}

/// A trip: its bookings in time order.
#[derive(Clone, Debug, PartialEq)]
pub struct Trip {
    pub segments: Vec<Booked>,
    /// Hidden by hand (see `apply_hidden`).
    pub hidden: bool,
}

impl Trip {
    /// What it is known by: its first segment's key.
    pub fn key(&self) -> String {
        self.segments.first().map(Booked::key).unwrap_or_default()
    }
    /// When it starts (Unix seconds).
    pub fn start(&self) -> i64 {
        self.segments
            .iter()
            .filter_map(|b| b.segment.start_instant())
            .min()
            .unwrap_or_default()
    }
    /// When it ends (Unix seconds).
    pub fn end(&self) -> i64 {
        self.segments
            .iter()
            .filter_map(|b| b.segment.end_instant())
            .max()
            .unwrap_or_default()
    }
    /// Its first and last days, at the places they happen.
    pub fn days(&self) -> (Option<NaiveDate>, Option<NaiveDate>) {
        let first = self
            .segments
            .iter()
            .filter_map(|b| b.segment.start.map(|w| w.day()))
            .min();
        let last = self
            .segments
            .iter()
            .filter_map(|b| b.segment.last().map(|w| w.day()))
            .max();
        (first, last)
    }
    /// Whether it isn't over at `now` (Unix seconds): it ends after it, or
    /// on its day.
    pub fn upcoming(&self, now: i64) -> bool {
        self.end() + 12 * 3600 >= now
    }
    /// Whether every booking in it was cancelled.
    pub fn cancelled(&self) -> bool {
        self.segments.iter().all(Booked::cancelled)
    }
    /// Its next booking at `now`: the first not over, still standing.
    pub fn next(&self, now: i64) -> Option<&Booked> {
        self.segments
            .iter()
            .filter(|b| !b.cancelled())
            .find(|b| b.segment.end_instant().is_some_and(|e| e >= now))
    }
    /// Where it goes: where its first rides (with their connections) end,
    /// else its first hotel's name.
    pub fn destination(&self) -> Option<String> {
        let rides: Vec<&Segment> = self
            .segments
            .iter()
            .map(|b| &b.segment)
            .filter(|s| s.kind.travels() && s.status != Status::Cancelled)
            .collect();
        if let Some(first) = rides.first() {
            // Connections: rides leaving within a day of the last arriving.
            let mut last = *first;
            for s in &rides[1..] {
                let (Some(arrived), Some(leaves)) = (last.end_instant(), s.start_instant()) else {
                    break;
                };
                let origin = first.from.as_ref();
                let back = s.to.as_ref().zip(origin).is_some_and(|(to, o)| to.same(o));
                if leaves - arrived > 86_400 || back {
                    break;
                }
                last = s;
            }
            if let Some(city) = last.to.as_ref().and_then(Place::city) {
                return Some(city);
            }
        }
        self.segments
            .iter()
            .find(|b| b.segment.kind == Kind::Hotel)
            .and_then(|b| b.segment.name.clone())
    }
    /// The confirmation codes its bookings have, each once, in order.
    pub fn confirmations(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for b in &self.segments {
            if let Some(c) = b.segment.confirmation.as_deref()
                && !out.contains(&c)
            {
                out.push(c);
            }
        }
        out
    }
    /// How it's named: "Trip to New York", else its first booking's title.
    pub fn title(&self) -> String {
        match self.destination() {
            Some(place) => t!("trips-trip-to", place = place),
            None => self
                .segments
                .first()
                .map(|b| b.segment.title())
                .unwrap_or_default(),
        }
    }
    /// Its days, in the language shown: "Mar 15 – Mar 23, 2027", or one day.
    pub fn date_range(&self) -> String {
        use crate::i18n::dates::Local as _;
        match self.days() {
            (Some(a), Some(b)) if a != b => t!(
                "trips-dates",
                start = a.local(t!("dates-month-day")),
                end = b.local(t!("dates-month-day-year"))
            ),
            (Some(a), _) => a.local(t!("dates-month-day-year")),
            _ => String::new(),
        }
    }
    /// Its newest email.
    pub fn newest(&self) -> Option<&Sighting> {
        self.segments
            .iter()
            .map(Booked::newest)
            .max_by_key(|s| s.sent)
    }
}

/// Marks trips hidden: those whose every segment's key is in `hidden`.
pub fn apply_hidden(trips: &mut [Trip], hidden: &[String]) {
    let hidden: HashSet<&str> = hidden.iter().map(String::as_str).collect();
    for t in trips {
        t.hidden =
            !t.segments.is_empty() && t.segments.iter().all(|b| hidden.contains(b.key().as_str()));
    }
}

/// Whether two messages' bookings are one: the same kind on the same day,
/// and the same number, or else the same confirmation, name or route.
fn same(a: &Segment, b: &Segment) -> bool {
    if a.kind != b.kind || a.start.map(|w| w.day()) != b.start.map(|w| w.day()) {
        return false;
    }
    let eq = |x: &Option<String>, y: &Option<String>, f: fn(&str) -> String| match (x, y) {
        (Some(x), Some(y)) => Some(f(x) == f(y)),
        _ => None,
    };
    if a.kind.travels()
        && let Some(e) = eq(&a.number, &b.number, super::normal_number)
    {
        return e;
    }
    let route = match (&a.from, &a.to, &b.from, &b.to) {
        (Some(af), Some(at), Some(bf), Some(bt)) => Some(af.same(bf) && at.same(bt)),
        _ => None,
    };
    let confirmation = eq(&a.confirmation, &b.confirmation, str::to_uppercase);
    let name = eq(&a.name, &b.name, str::to_lowercase);
    match a.kind {
        Kind::Hotel => confirmation.or(name).unwrap_or(false),
        Kind::Car => confirmation
            .or_else(|| eq(&a.provider, &b.provider, str::to_lowercase))
            .unwrap_or(false),
        _ => route.or(confirmation).unwrap_or(false),
    }
}

/// The trips in `found`, soonest first: each booking once (the newest
/// email's word on it), and the same message in two accounts once.
pub fn summarize(found: Vec<(Segment, Sighting)>) -> Vec<Trip> {
    let mut found = found;
    // Oldest first, so later emails (gate changes, cancellations) win.
    found.sort_by_key(|(_, s)| s.sent);
    let mut seen_messages: HashSet<(String, String)> = HashSet::new();
    let mut booked: Vec<Booked> = Vec::new();
    // The bookings of each kind and day, by their place in `booked`: only
    // those can be the same (`same`).
    let mut by_day: HashMap<(Kind, Option<NaiveDate>), Vec<usize>> = HashMap::new();
    for (segment, sighting) in found {
        // One message read in two accounts (or twice) is read once; its
        // several bookings are each kept.
        if !sighting.message_id.is_empty()
            && !seen_messages.insert((sighting.message_id.clone(), segment.key()))
        {
            continue;
        }
        let bucket = by_day
            .entry((segment.kind, segment.start.map(|w| w.day())))
            .or_default();
        match bucket
            .iter()
            .copied()
            .find(|&i| same(&booked[i].segment, &segment))
        {
            Some(i) => {
                let b = &mut booked[i];
                let mut newer = segment;
                newer.fill_from(&b.segment);
                b.segment = newer;
                b.emails.insert(0, sighting);
                b.emails.truncate(MAX_EMAILS);
            }
            None => {
                bucket.push(booked.len());
                booked.push(Booked {
                    segment,
                    emails: vec![sighting],
                });
            }
        }
    }
    booked.sort_by(|a, b| {
        a.segment
            .start_instant()
            .cmp(&b.segment.start_instant())
            .then_with(|| a.key().cmp(&b.key()))
    });
    let mut trips: Vec<Trip> = Vec::new();
    for b in booked {
        let joins = trips.last().is_some_and(|t| joins(t, &b.segment));
        match trips.last_mut() {
            Some(t) if joins => t.segments.push(b),
            _ => trips.push(Trip {
                segments: vec![b],
                hidden: false,
            }),
        }
    }
    trips
}

/// Whether segment `s` (starting no earlier than any of `trip`'s) is part
/// of `trip`.
fn joins(trip: &Trip, s: &Segment) -> bool {
    if trip.segments.len() >= MAX_TRIP_SEGMENTS {
        return false;
    }
    let Some(starts) = s.start_instant() else {
        return false;
    };
    let ends = trip.end();
    if starts <= ends + JOIN_GAP {
        return true;
    }
    if let Some(code) = &s.confirmation
        && trip
            .confirmations()
            .iter()
            .any(|c| c.eq_ignore_ascii_case(code))
    {
        return true;
    }
    // Away from where the trip began: a ride from where the last arrived.
    if s.kind.travels() && starts <= ends + AWAY_DAYS * 86_400 {
        let rides: Vec<&Segment> = trip
            .segments
            .iter()
            .map(|b| &b.segment)
            .filter(|x| x.kind.travels() && x.status != Status::Cancelled)
            .collect();
        if let (Some(first), Some(last)) = (rides.first(), rides.last())
            && let (Some(origin), Some(at), Some(from)) = (&first.from, &last.to, &s.from)
        {
            return !at.same(origin) && from.same(at);
        }
    }
    false
}
