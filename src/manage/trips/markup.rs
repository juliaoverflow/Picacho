//! Bookings in schema.org markup: the JSON-LD airlines, railways, hotels and
//! booking sites put in their mail for Gmail's trip cards
//! (developers.google.com/gmail/markup/reference): `FlightReservation`,
//! `TrainReservation`, `BusReservation`, `LodgingReservation` and
//! `RentalCarReservation`, alone, in a list, in an `@graph` or in a
//! `ReservationPackage`'s `subReservation`.
//!
//! Bounded: blocks larger than `MAX_BLOCK` are skipped unread, at most
//! `MAX_BLOCKS` are read, and the JSON is followed `MAX_DEPTH` deep.
use super::when::{When, parse_iso};
use super::{Kind, Place, Segment, Source, Status, places};
use regex::Regex;
use serde_json::Value;

/// JSON-LD blocks in HTML.
static JSON_LD: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
        r#"(?is)<script\b[^>]*\btype\s*=\s*["']?application/ld\+json["']?[^>]*>(.*?)</script\s*>"#,
    )
    .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// A block's size read at most, in bytes.
const MAX_BLOCK: usize = 512 * 1024;
/// Blocks read at most in one message.
const MAX_BLOCKS: usize = 16;
/// How deep the markup is followed.
const MAX_DEPTH: usize = 10;
/// Reservations read at most in one message.
const MAX_RESERVATIONS: usize = 48;

/// The bookings a message's markup tells of.
pub(super) fn from_markup(html: &str) -> Vec<Segment> {
    let mut out = Vec::new();
    for caps in JSON_LD.get().captures_iter(html).take(MAX_BLOCKS) {
        let raw = caps[1].trim();
        if raw.len() > MAX_BLOCK {
            continue;
        }
        let raw = raw
            .trim_start_matches("<!--")
            .trim_end_matches("-->")
            .trim_start_matches("<![CDATA[")
            .trim_end_matches("]]>")
            .trim();
        let Ok(value) = serde_json::from_str::<Value>(raw) else {
            continue;
        };
        walk(&value, 0, &mut out);
        if out.len() >= MAX_RESERVATIONS {
            break;
        }
    }
    out
}

/// Every reservation in `value`, added to `out`.
fn walk(value: &Value, depth: usize, out: &mut Vec<Segment>) {
    if depth > MAX_DEPTH || out.len() >= MAX_RESERVATIONS {
        return;
    }
    match value {
        Value::Array(items) => {
            for v in items {
                walk(v, depth + 1, out);
            }
        }
        Value::Object(map) => {
            let kind = if is_type(value, "FlightReservation") {
                Some(Kind::Flight)
            } else if is_type(value, "TrainReservation") {
                Some(Kind::Train)
            } else if is_type(value, "BusReservation") {
                Some(Kind::Bus)
            } else if is_type(value, "LodgingReservation") {
                Some(Kind::Hotel)
            } else if is_type(value, "RentalCarReservation") {
                Some(Kind::Car)
            } else {
                None
            };
            match kind {
                Some(kind) => out.extend(reservation(value, kind)),
                // A package's reservations, a graph's items, and whatever
                // else holds them.
                None => {
                    for v in map.values() {
                        walk(v, depth + 1, out);
                    }
                }
            }
        }
        _ => {}
    }
}

/// The booking a reservation of `kind` is.
fn reservation(r: &Value, kind: Kind) -> Option<Segment> {
    let mut s = Segment::new(kind, Source::Markup);
    let what = r.get("reservationFor").map(first).unwrap_or(&Value::Null);
    s.confirmation = text(r, "reservationNumber")
        .or_else(|| text(r, "confirmationNumber"))
        .or_else(|| text(r, "reservationId"));
    s.status = match text(r, "reservationStatus") {
        Some(st)
            if st
                .rsplit(['/', ':'])
                .next()
                .is_some_and(|n| n.eq_ignore_ascii_case("ReservationCancelled")) =>
        {
            Status::Cancelled
        }
        _ => Status::Confirmed,
    };
    s.passenger = r.get("underName").and_then(name_of);
    s.check_in_url = text(r, "checkinUrl").or_else(|| text(what, "checkinUrl"));
    s.seat = seat(r);
    match kind {
        Kind::Flight => {
            let airline = what.get("airline").or_else(|| what.get("provider"));
            let code = airline.and_then(|a| text(a, "iataCode"));
            s.provider = airline
                .and_then(name_of)
                .or_else(|| code.as_deref().and_then(places::airline).map(str::to_owned));
            s.number = text(what, "flightNumber").map(|n| match &code {
                // "110" and "UA" are "UA 110"; "UA110" stays.
                Some(code) if n.chars().all(|c| c.is_ascii_digit()) => format!("{code} {n}"),
                _ => n,
            });
            s.from = what.get("departureAirport").and_then(place);
            s.to = what.get("arrivalAirport").and_then(place);
            s.start = time(what, "departureTime");
            s.end = time(what, "arrivalTime");
            s.gate = text(what, "departureGate").or_else(|| text(r, "departureGate"));
            s.terminal = text(what, "departureTerminal").or_else(|| text(r, "departureTerminal"));
            s.boarding = time(what, "boardingTime").or_else(|| time(r, "boardingTime"));
            s.check_in = time(what, "webCheckinTime").or_else(|| time(r, "webCheckinTime"));
        }
        Kind::Train | Kind::Bus => {
            let (number, name, from, to) = if kind == Kind::Train {
                (
                    "trainNumber",
                    "trainName",
                    "departureStation",
                    "arrivalStation",
                )
            } else {
                ("busNumber", "busName", "departureBusStop", "arrivalBusStop")
            };
            s.provider = what.get("provider").and_then(name_of);
            s.number = text(what, number).map(|n| match text(what, name) {
                // "ICE" and "597" are "ICE 597".
                Some(train) if n.chars().all(|c| c.is_ascii_digit()) && train.len() <= 12 => {
                    format!("{train} {n}")
                }
                _ => n,
            });
            s.from = what.get(from).and_then(place);
            s.to = what.get(to).and_then(place);
            s.start = time(what, "departureTime");
            s.end = time(what, "arrivalTime");
            s.platform = text(what, "departurePlatform");
        }
        Kind::Hotel => {
            s.name = name_of(what);
            s.provider = what
                .get("brand")
                .and_then(name_of)
                .or_else(|| r.get("provider").and_then(name_of));
            s.address = what.get("address").and_then(address);
            s.start = ["checkinTime", "checkinDate", "checkInTime", "checkInDate"]
                .iter()
                .find_map(|k| time(r, k));
            s.end = [
                "checkoutTime",
                "checkoutDate",
                "checkOutTime",
                "checkOutDate",
            ]
            .iter()
            .find_map(|k| time(r, k));
        }
        Kind::Car => {
            s.name = name_of(what);
            s.provider = r
                .get("provider")
                .and_then(name_of)
                .or_else(|| what.get("brand").and_then(name_of))
                .or_else(|| r.get("broker").and_then(name_of));
            s.from = r.get("pickupLocation").and_then(place);
            s.to = r.get("dropoffLocation").and_then(place);
            s.address = r
                .get("pickupLocation")
                .and_then(|p| p.get("address"))
                .and_then(address);
            s.start = time(r, "pickupTime");
            s.end = time(r, "dropoffTime");
        }
    }
    Some(s)
}

/// The first of a list, or the value itself.
fn first(value: &Value) -> &Value {
    match value {
        Value::Array(items) => items.first().unwrap_or(&Value::Null),
        v => v,
    }
}

/// Whether `value`'s `@type` is (or lists) `name`.
fn is_type(value: &Value, name: &str) -> bool {
    let matches = |t: &Value| {
        t.as_str()
            .is_some_and(|t| t.rsplit(['/', ':']).next() == Some(name))
    };
    match value.get("@type") {
        Some(Value::Array(types)) => types.iter().any(matches),
        Some(t) => matches(t),
        None => false,
    }
}

/// A string (or a number written as one) under `key`.
fn text(value: &Value, key: &str) -> Option<String> {
    let s = match value.get(key)? {
        Value::String(s) => s.trim().to_owned(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    (!s.is_empty()).then_some(s)
}

/// A thing's name, or the string it is given as.
fn name_of(value: &Value) -> Option<String> {
    match first(value) {
        Value::Object(_) => text(first(value), "name"),
        Value::String(s) => {
            let s = s.trim();
            (!s.is_empty()).then(|| s.to_owned())
        }
        _ => None,
    }
}

/// An airport, station, stop or place: its IATA code and name.
fn place(value: &Value) -> Option<Place> {
    let value = first(value);
    if let Value::String(name) = value {
        return Place::named(name);
    }
    let code = text(value, "iataCode").filter(|c| c.len() == 3);
    let name = text(value, "name");
    (code.is_some() || name.is_some()).then_some(Place { code, name })
}

/// A postal address as one line, or the string it is given as.
fn address(value: &Value) -> Option<String> {
    let value = first(value);
    if let Value::String(s) = value {
        let s = s.trim();
        return (!s.is_empty()).then(|| s.to_owned());
    }
    let parts: Vec<String> = [
        "streetAddress",
        "addressLocality",
        "addressRegion",
        "postalCode",
    ]
    .iter()
    .filter_map(|k| text(value, k))
    .chain(value.get("addressCountry").and_then(name_of))
    .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// A time under `key` (ISO 8601).
fn time(value: &Value, key: &str) -> Option<When> {
    text(value, key).as_deref().and_then(parse_iso)
}

/// A reserved seat: "14C", or a train's "Coach 12, Seat 45".
fn seat(r: &Value) -> Option<String> {
    if let Some(s) = text(r, "airplaneSeat") {
        return Some(s);
    }
    let ticket = r.get("reservedTicket").map(first)?;
    let seat = ticket.get("ticketedSeat").map(first)?;
    let number = text(seat, "seatNumber");
    let row = text(seat, "seatRow");
    let section = text(seat, "seatSection");
    match (section, row, number) {
        (Some(sec), _, Some(n)) => Some(t!("trips-coach-seat", coach = sec, seat = n)),
        (None, Some(row), Some(n)) if !n.starts_with(&row) => Some(format!("{row}{n}")),
        (_, _, Some(n)) => Some(n),
        _ => None,
    }
}
