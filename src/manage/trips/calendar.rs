//! Bookings as calendar events, for the Trips page's Add to Calendar: a
//! flight from its departure to its arrival (with its gate, terminal,
//! seat, boarding and check-in times and confirmation code in its notes,
//! and a reminder three hours before), a train or bus ride likewise (an
//! hour before), a hotel stay from check-in to check-out, a rental car from
//! pick-up to drop-off.
//!
//! Times are put in the zone of the place they happen where it's known (an
//! airport's, or the offset the markup gave), so a calendar anywhere shows
//! them right; else they float, the wall time written. Each booking's event
//! has a UID made from its key, so adding it again (after a gate change)
//! updates the event rather than adding another.
use super::{Kind, Segment, Status, When};
use crate::sync::ical::{self, Event};
use sha2::{Digest, Sha256};

/// A flight's reminder, before it leaves (seconds).
const FLIGHT_ALARM: i64 = 3 * 3600;
/// A train's or bus's reminder, before it leaves.
const RIDE_ALARM: i64 = 3600;
/// How long a ride lasts in the calendar when its arrival isn't known.
const UNKNOWN_LENGTH: i64 = 3600;

/// The UID of a booking's event: the same for every email about it.
pub fn uid(s: &Segment) -> String {
    let digest = Sha256::digest(s.key().as_bytes());
    let hex: String = digest[..12].iter().map(|b| format!("{b:02x}")).collect();
    format!("trip-{hex}@picacho.pinal.tech")
}

/// A booking as a calendar event; None for one cancelled, or without a day.
pub fn event(s: &Segment) -> Option<Event> {
    if s.status == Status::Cancelled {
        return None;
    }
    let start = s.start?;
    let mut e = Event {
        uid: uid(s),
        summary: summary(s),
        location: location(s),
        description: description(s),
        ..Event::default()
    };
    let start_zone = s.start_zone();
    let end_zone = s.end_zone();
    let all_day =
        start.date_only || (s.kind == Kind::Hotel && s.end.is_some_and(|end| end.date_only));
    if all_day {
        // All-day: from its first day to the day after its last.
        e.all_day = true;
        e.start = midnight(start);
        let last = s.end.unwrap_or(start);
        e.end = midnight(last).max(e.start) + 86_400;
    } else {
        let exact = start.exact(start_zone);
        e.start = start.instant(start_zone);
        e.end = match s.end {
            // Both wall times (no zone): the end on the same clock.
            Some(end) if !exact => end.instant(None),
            Some(end) => end.instant(end_zone),
            None => e.start + UNKNOWN_LENGTH,
        };
        if e.end <= e.start {
            e.end = e.start + UNKNOWN_LENGTH;
        }
        match (start_zone, start.offset) {
            (Some(zone), _) => e.tzid = zone.name().to_owned(),
            (None, Some(_)) => e.utc = true,
            // Neither: the wall time written, wherever it's read.
            (None, None) => e.floating = true,
        }
        let alarm = match s.kind {
            Kind::Flight => Some(FLIGHT_ALARM),
            Kind::Train | Kind::Bus => Some(RIDE_ALARM),
            Kind::Hotel | Kind::Car => None,
        };
        e.alarms = alarm.into_iter().collect();
    }
    e.categories = vec![t!("trips-travel").to_owned()];
    e.url = s.check_in_url.clone().unwrap_or_default();
    Some(e)
}

/// Midnight UTC of a moment's day, as all-day events start.
fn midnight(w: When) -> i64 {
    w.day()
        .and_hms_opt(0, 0, 0)
        .map_or(0, |t| t.and_utc().timestamp())
}

/// An event's title: "Flight UA 123: SFO → JFK", "Hotel: The Grand".
fn summary(s: &Segment) -> String {
    let route = match (&s.from, &s.to) {
        (Some(f), Some(t)) => Some(format!("{} → {}", f.short(), t.short())),
        _ => None,
    };
    match s.kind {
        Kind::Hotel => t!(
            "trips-event-hotel",
            name = s
                .name
                .clone()
                .or_else(|| s.provider.clone())
                .unwrap_or_default()
        ),
        Kind::Car => t!(
            "trips-event-car",
            name = s
                .provider
                .clone()
                .or_else(|| s.name.clone())
                .unwrap_or_default()
        ),
        kind => {
            let what = [s.number.clone(), route]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(": ");
            match kind {
                Kind::Train => t!("trips-event-train", what = what),
                Kind::Bus => t!("trips-event-bus", what = what),
                _ => t!("trips-event-flight", what = what),
            }
        }
    }
}

/// Where the event happens: where it leaves from (with its terminal and
/// gate, or platform), the hotel and its address, where the car is picked up.
fn location(s: &Segment) -> String {
    let mut parts: Vec<String> = Vec::new();
    match s.kind {
        Kind::Hotel => {
            parts.extend(s.name.clone());
            parts.extend(s.address.clone());
        }
        Kind::Car => {
            parts.extend(s.from.as_ref().map(|p| p.long()).filter(|p| !p.is_empty()));
            if parts.is_empty() {
                parts.extend(s.address.clone());
            }
        }
        _ => {
            parts.extend(s.from.as_ref().map(|p| p.long()).filter(|p| !p.is_empty()));
            parts.extend(
                s.terminal
                    .as_ref()
                    .map(|t| t!("trips-terminal", terminal = t.clone())),
            );
            parts.extend(s.gate.as_ref().map(|g| t!("trips-gate", gate = g.clone())));
            parts.extend(
                s.platform
                    .as_ref()
                    .map(|p| t!("trips-platform", platform = p.clone())),
            );
        }
    }
    parts.join(", ")
}

/// The event's notes: what the booking says, a line each.
fn description(s: &Segment) -> String {
    let time = |w: &When| match w.time() {
        Some(_) => w.local.format("%Y-%m-%d %H:%M").to_string(),
        None => w.local.format("%Y-%m-%d").to_string(),
    };
    let mut lines: Vec<String> = Vec::new();
    lines.extend(s.provider.clone());
    lines.extend(
        s.confirmation
            .as_ref()
            .map(|c| t!("trips-confirmation", code = c.clone())),
    );
    if s.kind.travels() {
        lines.extend(s.from.as_ref().map(|p| t!("trips-from", place = p.long())));
        lines.extend(s.to.as_ref().map(|p| t!("trips-to", place = p.long())));
        lines.extend(
            s.start
                .as_ref()
                .map(|w| t!("trips-departs", time = time(w))),
        );
        lines.extend(s.end.as_ref().map(|w| t!("trips-arrives", time = time(w))));
    } else if s.kind == Kind::Hotel {
        lines.extend(
            s.start
                .as_ref()
                .map(|w| t!("trips-check-in", time = time(w))),
        );
        lines.extend(
            s.end
                .as_ref()
                .map(|w| t!("trips-check-out", time = time(w))),
        );
        lines.extend(s.address.clone());
    } else {
        lines.extend(
            s.start
                .as_ref()
                .map(|w| t!("trips-pick-up", time = time(w))),
        );
        lines.extend(s.end.as_ref().map(|w| t!("trips-drop-off", time = time(w))));
        lines.extend(s.to.as_ref().map(|p| t!("trips-to", place = p.long())));
    }
    lines.extend(
        s.boarding
            .as_ref()
            .map(|w| t!("trips-boarding", time = time(w))),
    );
    lines.extend(
        s.check_in
            .as_ref()
            .map(|w| t!("trips-check-in-opens", time = time(w))),
    );
    lines.extend(
        s.terminal
            .as_ref()
            .map(|t| t!("trips-terminal", terminal = t.clone())),
    );
    lines.extend(s.gate.as_ref().map(|g| t!("trips-gate", gate = g.clone())));
    lines.extend(
        s.platform
            .as_ref()
            .map(|p| t!("trips-platform", platform = p.clone())),
    );
    lines.extend(s.seat.as_ref().map(|x| t!("trips-seat", seat = x.clone())));
    lines.extend(
        s.passenger
            .as_ref()
            .map(|p| t!("trips-passenger", name = p.clone())),
    );
    lines.extend(s.check_in_url.clone());
    lines.join("\n")
}

/// A calendar file holding `events`, for calendar apps to import.
pub fn ics(events: &[Event]) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    out.push_str(concat!(
        "PRODID:-//Pinal Technologies//Picacho ",
        env!("CARGO_PKG_VERSION"),
        "//EN\r\n"
    ));
    out.push_str("METHOD:PUBLISH\r\n");
    for e in events {
        out.push_str(&ical::write_event(e));
    }
    out.push_str("END:VCALENDAR\r\n");
    ical::with_timezones(&out)
}
