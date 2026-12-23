use super::text::confirmation;
use super::*;
use crate::manage::model::{Folder, Mailbox};
use crate::manage::parcels::Sighting;
use chrono::{NaiveDate, NaiveTime};

/// 2027-01-10 00:00 UTC: when the test mail was sent.
const SENT: i64 = 1_799_539_200;

fn mail<'a>(subject: &'a str, text: &'a str, html: Option<&'a str>, from: &'a str) -> MailText<'a> {
    MailText {
        subject,
        text,
        html,
        from,
        sent: SENT,
    }
}

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_time(NaiveTime::from_hms_opt(h, min, 0).unwrap())
}

fn sighting(id: &str, sent: i64) -> Sighting {
    Sighting {
        account: "a".into(),
        mail_id: id.into(),
        message_id: format!("<{id}@example.com>"),
        mailbox: Mailbox::Standard(Folder::Inbox),
        subject: format!("Subject {id}"),
        sender: "Airline".into(),
        sent,
    }
}

const FLIGHT_MARKUP: &str = r#"<html><head><script type="application/ld+json">
[{
  "@context": "http://schema.org",
  "@type": "FlightReservation",
  "reservationNumber": "RXJ34P",
  "reservationStatus": "http://schema.org/ReservationConfirmed",
  "underName": {"@type": "Person", "name": "Eva Green"},
  "checkinUrl": "https://airline.example/checkin?pnr=RXJ34P",
  "airplaneSeat": "14C",
  "reservationFor": {
    "@type": "Flight",
    "flightNumber": "110",
    "airline": {"@type": "Airline", "name": "United", "iataCode": "UA"},
    "departureAirport": {"@type": "Airport", "name": "San Francisco Airport", "iataCode": "SFO"},
    "departureTime": "2027-03-15T08:30:00-07:00",
    "departureGate": "F12",
    "departureTerminal": "3",
    "boardingTime": "2027-03-15T07:50:00-07:00",
    "webCheckinTime": "2027-03-14T08:30:00-07:00",
    "arrivalAirport": {"@type": "Airport", "name": "John F. Kennedy International Airport", "iataCode": "JFK"},
    "arrivalTime": "2027-03-15T17:05:00-04:00"
  }
},
{
  "@context": "http://schema.org",
  "@type": "FlightReservation",
  "reservationNumber": "RXJ34P",
  "reservationFor": {
    "@type": "Flight",
    "flightNumber": "UA111",
    "airline": {"@type": "Airline", "name": "United", "iataCode": "UA"},
    "departureAirport": {"@type": "Airport", "iataCode": "JFK"},
    "departureTime": "2027-03-22T18:00:00-04:00",
    "arrivalAirport": {"@type": "Airport", "iataCode": "SFO"},
    "arrivalTime": "2027-03-22T21:15:00-07:00"
  }
}]
</script></head><body>Your trip</body></html>"#;

#[test]
fn flights_in_markup() {
    let found = find(&mail(
        "Your United flight confirmation",
        "",
        Some(FLIGHT_MARKUP),
        "United <unitedairlines@united.com>",
    ));
    assert_eq!(found.len(), 2);
    let out = &found[0];
    assert_eq!(out.kind, Kind::Flight);
    assert_eq!(out.source, Source::Markup);
    assert_eq!(out.number.as_deref(), Some("UA 110"));
    assert_eq!(out.provider.as_deref(), Some("United"));
    assert_eq!(out.confirmation.as_deref(), Some("RXJ34P"));
    assert_eq!(out.from.as_ref().unwrap().code.as_deref(), Some("SFO"));
    assert_eq!(out.to.as_ref().unwrap().code.as_deref(), Some("JFK"));
    let start = out.start.unwrap();
    assert_eq!(start.local, at(2027, 3, 15, 8, 30));
    assert_eq!(start.offset, Some(-7 * 3600));
    assert_eq!(out.gate.as_deref(), Some("F12"));
    assert_eq!(out.terminal.as_deref(), Some("3"));
    assert_eq!(out.seat.as_deref(), Some("14C"));
    assert_eq!(out.boarding.unwrap().local, at(2027, 3, 15, 7, 50));
    assert_eq!(out.check_in.unwrap().local, at(2027, 3, 14, 8, 30));
    assert_eq!(out.passenger.as_deref(), Some("Eva Green"));
    assert_eq!(
        out.check_in_url.as_deref(),
        Some("https://airline.example/checkin?pnr=RXJ34P")
    );
    assert_eq!(out.title(), "UA 110 · SFO → JFK");
    let back = &found[1];
    assert_eq!(back.number.as_deref(), Some("UA111"));
    assert_eq!(back.end.unwrap().local, at(2027, 3, 22, 21, 15));
}

#[test]
fn hotels_trains_and_cars_in_markup() {
    let html = r#"<script type="application/ld+json">{"@context":"https://schema.org","@graph":[
      {"@type":"LodgingReservation","reservationNumber":"4012345678",
       "reservationFor":{"@type":"LodgingBusiness","name":"Hotel Aurora",
         "address":{"@type":"PostalAddress","streetAddress":"Via Roma 1","addressLocality":"Rome","addressCountry":"IT"}},
       "checkinDate":"2027-03-19T15:00:00+01:00","checkoutDate":"2027-03-21T11:00:00+01:00"},
      {"@type":"TrainReservation","reservationNumber":"TX99A1",
       "reservedTicket":{"@type":"Ticket","ticketedSeat":{"@type":"Seat","seatNumber":"45","seatSection":"12"}},
       "reservationFor":{"@type":"TrainTrip","trainNumber":"597","trainName":"ICE",
         "provider":{"@type":"Organization","name":"Deutsche Bahn"},
         "departureStation":{"@type":"TrainStation","name":"Berlin Hbf"},
         "arrivalStation":{"@type":"TrainStation","name":"München Hbf"},
         "departurePlatform":"7",
         "departureTime":"2027-03-20T08:30:00+01:00","arrivalTime":"2027-03-20T12:41:00+01:00"}},
      {"@type":"RentalCarReservation","reservationNumber":"CAR777","reservationStatus":"ReservationCancelled",
       "provider":{"@type":"Organization","name":"Hertz"},
       "reservationFor":{"@type":"Car","name":"Economy"},
       "pickupLocation":{"@type":"Place","name":"Rome Fiumicino"},
       "pickupTime":"2027-03-21T12:00:00+01:00",
       "dropoffLocation":{"@type":"Place","name":"Rome Fiumicino"},
       "dropoffTime":"2027-03-24T12:00:00+01:00"}
    ]}</script>"#;
    let found = find(&mail(
        "Your itinerary",
        "",
        Some(html),
        "Trips <trips@example.com>",
    ));
    assert_eq!(found.len(), 3, "{found:#?}");
    let hotel = found.iter().find(|s| s.kind == Kind::Hotel).unwrap();
    assert_eq!(hotel.name.as_deref(), Some("Hotel Aurora"));
    assert_eq!(hotel.address.as_deref(), Some("Via Roma 1, Rome, IT"));
    assert_eq!(hotel.start.unwrap().local, at(2027, 3, 19, 15, 0));
    assert_eq!(hotel.end.unwrap().local, at(2027, 3, 21, 11, 0));
    let train = found.iter().find(|s| s.kind == Kind::Train).unwrap();
    assert_eq!(train.number.as_deref(), Some("ICE 597"));
    assert_eq!(train.platform.as_deref(), Some("7"));
    assert_eq!(train.seat.as_deref(), Some("Coach 12, seat 45"));
    assert_eq!(
        train.from.as_ref().unwrap().name.as_deref(),
        Some("Berlin Hbf")
    );
    let car = found.iter().find(|s| s.kind == Kind::Car).unwrap();
    assert_eq!(car.status, Status::Cancelled);
    assert_eq!(car.provider.as_deref(), Some("Hertz"));
}

#[test]
fn markup_is_bounded_and_links_checked() {
    let evil = r#"<script type="application/ld+json">{"@type":"FlightReservation","reservationNumber":"AB12CD",
      "checkinUrl":"javascript:alert(1)",
      "reservationFor":{"@type":"Flight","flightNumber":"9","airline":{"iataCode":"LH"},
      "departureAirport":{"iataCode":"FRA"},"arrivalAirport":{"iataCode":"MUC"},
      "departureTime":"2027-02-01T10:00:00+01:00"}}</script>"#;
    let found = find(&mail("Flight", "", Some(evil), "x <x@lufthansa.com>"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].check_in_url, None);
    assert_eq!(found[0].provider.as_deref(), Some("Lufthansa"));
    // A deep or huge block reads nothing, and doesn't fail.
    let deep = format!(
        r#"<script type="application/ld+json">{}{}</script>"#,
        "[".repeat(5000),
        "]".repeat(5000)
    );
    assert!(find(&mail("Flight", "", Some(&deep), "x <x@lufthansa.com>")).is_empty());
    // A date long before the email was sent is a misreading.
    let old = evil.replace("2027-02-01", "2020-02-01");
    assert!(find(&mail("Flight", "", Some(&old), "x <x@lufthansa.com>")).is_empty());
}

const UNITED_TEXT: &str = "Thanks for choosing United.
Confirmation number: K7XQ2M

Mon, Mar 15, 2027
Flight UA 1234
San Francisco (SFO) to New York (JFK)
Depart 8:30 AM    Arrive 5:05 PM
Seat 14C
Terminal 3 · Gate F12
Boarding 7:50 AM

Mon, Mar 22, 2027
Flight UA 1235
New York (JFK) to San Francisco (SFO)
Depart 10:30 PM    Arrive 1:45 AM +1
Seat 22A

Online check-in opens 24 hours before departure.";

#[test]
fn flights_in_text() {
    let found = find(&mail(
        "Your flight confirmation",
        UNITED_TEXT,
        None,
        "United Airlines <unitedairlines@united.com>",
    ));
    assert_eq!(found.len(), 2, "{found:#?}");
    let out = &found[0];
    assert_eq!(out.source, Source::Text);
    assert_eq!(out.number.as_deref(), Some("UA 1234"));
    assert_eq!(out.provider.as_deref(), Some("United Airlines"));
    assert_eq!(out.confirmation.as_deref(), Some("K7XQ2M"));
    let from = out.from.as_ref().unwrap();
    assert_eq!(from.code.as_deref(), Some("SFO"));
    assert_eq!(from.name.as_deref(), Some("San Francisco"));
    assert_eq!(out.start.unwrap().local, at(2027, 3, 15, 8, 30));
    assert_eq!(out.end.unwrap().local, at(2027, 3, 15, 17, 5));
    assert_eq!(out.boarding.unwrap().local, at(2027, 3, 15, 7, 50));
    assert_eq!(out.gate.as_deref(), Some("F12"));
    assert_eq!(out.terminal.as_deref(), Some("3"));
    assert_eq!(out.seat.as_deref(), Some("14C"));
    let back = &found[1];
    assert_eq!(back.number.as_deref(), Some("UA 1235"));
    assert_eq!(back.start.unwrap().local, at(2027, 3, 22, 22, 30));
    // Arriving after midnight.
    assert_eq!(back.end.unwrap().local, at(2027, 3, 23, 1, 45));
    assert_eq!(back.seat.as_deref(), Some("22A"));
    // Check-in opens a day before departure.
    assert_eq!(back.check_in.unwrap().local, at(2027, 3, 21, 22, 30));
}

#[test]
fn flights_in_other_languages_and_layouts() {
    let found = find(&mail(
        "Ihre Buchungsbestätigung",
        "Buchungscode: 6XK2LP\nLH 400  FRA – JFK\nAbflug: 15.03.2027 10:05\nAnkunft: 15.03.2027 12:45\nFlugsteig B44",
        None,
        "Lufthansa <noreply@lufthansa.com>",
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
    let f = &found[0];
    assert_eq!(f.number.as_deref(), Some("LH 400"));
    assert_eq!(f.confirmation.as_deref(), Some("6XK2LP"));
    assert_eq!(f.start.unwrap().local, at(2027, 3, 15, 10, 5));
    assert_eq!(f.end.unwrap().local, at(2027, 3, 15, 12, 45));
    assert_eq!(f.gate.as_deref(), Some("B44"));
    // A table's row: number, airports and times on one line.
    let found = find(&mail(
        "Your e-ticket receipt",
        "Booking reference: QW9ZT2\nDate: 2 April 2027\nBA 117 LHR 08:25 JFK 11:05\nBA 178 JFK 18:30 LHR 06:35",
        None,
        "British Airways <ba@email.ba.com>",
    ));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert_eq!(found[0].start.unwrap().local, at(2027, 4, 2, 8, 25));
    assert_eq!(found[1].from.as_ref().unwrap().code.as_deref(), Some("JFK"));
    assert_eq!(found[1].end.unwrap().local, at(2027, 4, 3, 6, 35));
}

#[test]
fn hotels_in_text() {
    let text = "Hi Eva, your booking is confirmed.
Confirmation number: 4012345678
Check-in: Friday, March 19, 2027 (from 3:00 PM)
Check-out: Sunday, March 21, 2027 (until 11:00 AM)
Address: Via Roma 1, 00100 Rome, Italy
2 nights, 1 room";
    let found = find(&mail(
        "Your booking is confirmed at Hotel Aurora",
        text,
        None,
        "Booking.com <noreply@booking.com>",
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
    let h = &found[0];
    assert_eq!(h.kind, Kind::Hotel);
    assert_eq!(h.name.as_deref(), Some("Hotel Aurora"));
    assert_eq!(h.provider, None, "a booking site is no hotel");
    assert_eq!(h.confirmation.as_deref(), Some("4012345678"));
    assert_eq!(h.start.unwrap().local, at(2027, 3, 19, 15, 0));
    assert_eq!(h.end.unwrap().local, at(2027, 3, 21, 11, 0));
    assert_eq!(h.address.as_deref(), Some("Via Roma 1, 00100 Rome, Italy"));
    // Nights instead of a check-out date; the hotel is the sender.
    let found = find(&mail(
        "Reservation confirmation",
        "Arrival date: 05/04/2027\n3 nights\nCheck-in time: from 14:00",
        None,
        "The Linden Inn <reservations@lindeninn.example>",
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].name.as_deref(), Some("The Linden Inn"));
    assert_eq!(found[0].start.unwrap().local, at(2027, 4, 5, 14, 0));
    assert_eq!(
        found[0].end.unwrap().day(),
        NaiveDate::from_ymd_opt(2027, 4, 8).unwrap()
    );
}

#[test]
fn trains_in_text() {
    let found = find(&mail(
        "Ihre Fahrkarte – Buchungsbestätigung",
        "Auftragsnummer: 734512\nHinfahrt am 20.03.2027\nBerlin Hbf 08:30 → München Hbf 12:41\nICE 597\nWagen 12, Platz 45\nGleis 7",
        None,
        "DB Fernverkehr <buchungsbestaetigung@bahn.de>",
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
    let t = &found[0];
    assert_eq!(t.kind, Kind::Train);
    assert_eq!(t.number.as_deref(), Some("ICE 597"));
    assert_eq!(t.from.as_ref().unwrap().name.as_deref(), Some("Berlin Hbf"));
    assert_eq!(t.to.as_ref().unwrap().name.as_deref(), Some("München Hbf"));
    assert_eq!(t.start.unwrap().local, at(2027, 3, 20, 8, 30));
    assert_eq!(t.end.unwrap().local, at(2027, 3, 20, 12, 41));
    assert_eq!(t.platform.as_deref(), Some("7"));
    assert_eq!(t.seat.as_deref(), Some("Coach 12, seat 45"));
}

#[test]
fn mail_that_holds_no_booking() {
    // Offers, replies and surveys.
    for subject in [
        "50% off flights to Rome",
        "Re: our flight on Friday",
        "How was your stay at Hotel Aurora?",
        "Fare alert: SFO to JFK from $99",
    ] {
        assert!(
            find(&mail(subject, UNITED_TEXT, None, "x <x@united.com>")).is_empty(),
            "{subject}"
        );
        assert!(!worth_reading(subject, "x <x@united.com>"), "{subject}");
    }
    // Not about a trip at all.
    assert!(
        find(&mail(
            "Quarterly report",
            "Meeting Mon, Mar 15, 2027 at 8:30 AM. Room AA 12.",
            None,
            "Boss <boss@company.example>"
        ))
        .is_empty()
    );
    // A time's AM isn't Aeroméxico, nor a postcode a flight.
    let found = find(&mail(
        "Your trip",
        "Mon, Mar 15, 2027\nPickup 10:30 AM 15 people\nAt 123 Main St, CA 94103",
        None,
        "Trips <trips@example.com>",
    ));
    assert!(found.is_empty(), "{found:#?}");
    assert!(worth_reading("Your flight to Rome", "x <x@example.com>"));
    assert!(worth_reading(
        "Hello",
        "Reservations <reservations@hotel.example>"
    ));
    assert!(worth_downloading(
        "Your flight confirmation",
        "x <x@example.com>"
    ));
    assert!(!worth_downloading("Hello", "x <x@united.com>"));
}

#[test]
fn cancellations() {
    let found = find(&mail(
        "Your flight has been cancelled",
        UNITED_TEXT,
        None,
        "United <x@united.com>",
    ));
    assert!(!found.is_empty());
    assert!(found.iter().all(|s| s.status == Status::Cancelled));
    let found = find(&mail(
        "Your booking is confirmed – free cancellation",
        "Check-in: March 19, 2027\nCheck-out: March 21, 2027",
        None,
        "The Linden Inn <reservations@lindeninn.example>",
    ));
    assert_eq!(found[0].status, Status::Confirmed);
}

#[test]
fn confirmation_codes() {
    assert_eq!(
        confirmation("", "Booking reference: ABC123"),
        Some("ABC123".into())
    );
    assert_eq!(
        confirmation("", "Record locator\nXYZ9Q1"),
        Some("XYZ9Q1".into())
    );
    assert_eq!(
        confirmation("Your trip (PNR: Q2W3E4)", ""),
        Some("Q2W3E4".into())
    );
    assert_eq!(
        confirmation("", "Código de reserva: LMN456"),
        Some("LMN456".into())
    );
    assert_eq!(
        confirmation("", "Reservierungsnummer: 98765432"),
        Some("98765432".into())
    );
    // Words after the label aren't codes.
    assert_eq!(confirmation("", "Booking STATUS: confirmed"), None);
    assert_eq!(confirmation("", "Your booking DETAILS"), None);
    assert_eq!(confirmation("", "Reservation 2027"), None);
}

#[test]
fn numbers_compare_without_spaces_or_zeros() {
    assert_eq!(normal_number("UA 0123"), "UA123");
    assert_eq!(normal_number("ua123"), "UA123");
    assert_eq!(normal_number("ICE 597"), "ICE597");
    assert_eq!(normal_number("2153"), "2153");
}

/// Bookings, each as an email sent at its time.
fn found_in(mails: &[(&str, i64, &str, &str)]) -> Vec<(Segment, Sighting)> {
    let mut out = Vec::new();
    for (id, sent, subject, text) in mails {
        let m = MailText {
            subject,
            text,
            html: None,
            from: "United <unitedairlines@united.com>",
            sent: *sent,
        };
        for s in find(&m) {
            out.push((s, sighting(id, *sent)));
        }
    }
    out
}

#[test]
fn updates_merge_and_segments_make_trips() {
    let hotel =
        "Check-in: Tuesday, March 16, 2027\nCheck-out: Sunday, March 21, 2027\nHotel: The Pierre";
    let found = found_in(&[
        ("booked", SENT, "Your flight confirmation", UNITED_TEXT),
        // A gate change for the first flight, a week later.
        (
            "gate",
            SENT + 7 * 86_400,
            "Gate change for your flight",
            "Flight UA 1234\nMon, Mar 15, 2027\nSFO → JFK\nDepart 8:30 AM\nGate G7",
        ),
        ("stay", SENT, "Your hotel reservation", hotel),
        // Another trip in May.
        (
            "may",
            SENT,
            "Your flight confirmation",
            "Confirmation: ZZ88YY\nFri, May 7, 2027\nFlight UA 2\nSFO → HNL\nDepart 9:00 AM Arrive 11:40 AM",
        ),
    ]);
    let mut trips = summarize(found);
    assert_eq!(trips.len(), 2, "{trips:#?}");
    let first = &trips[0];
    assert_eq!(first.segments.len(), 3);
    assert_eq!(first.destination().as_deref(), Some("New York"));
    let out = &first.segments[0];
    assert_eq!(
        out.segment.gate.as_deref(),
        Some("G7"),
        "the newest email's gate"
    );
    assert_eq!(
        out.segment.seat.as_deref(),
        Some("14C"),
        "the older email's seat"
    );
    assert_eq!(out.emails.len(), 2);
    assert_eq!(out.newest().mail_id, "gate");
    assert_eq!(first.segments[1].segment.kind, Kind::Hotel);
    assert_eq!(first.confirmations(), ["K7XQ2M"]);
    let (start, end) = first.days();
    assert_eq!(start, NaiveDate::from_ymd_opt(2027, 3, 15));
    assert_eq!(end, NaiveDate::from_ymd_opt(2027, 3, 23));
    assert_eq!(trips[1].destination().as_deref(), Some("Honolulu"));
    // Upcoming before it ends; the next segment is the first not over.
    let during = first.segments[1].segment.start_instant().unwrap();
    assert!(first.upcoming(during));
    assert_eq!(first.next(during).unwrap().segment.kind, Kind::Hotel);
    assert!(!first.upcoming(first.end() + 86_400));
    // Hidden by every segment's key.
    let keys: Vec<String> = first.segments.iter().map(Booked::key).collect();
    apply_hidden(&mut trips, &keys);
    assert!(trips[0].hidden && !trips[1].hidden);
}

#[test]
fn a_return_a_week_later_is_the_same_trip_and_cancelling_marks_it() {
    let out = "Confirmation: AAA111\nMon, Mar 15, 2027\nFlight UA 1\nSFO → JFK\nDepart 8:00 AM Arrive 4:30 PM";
    let back = "Confirmation: BBB222\nMon, Mar 22, 2027\nFlight UA 2\nJFK → SFO\nDepart 6:00 PM Arrive 9:30 PM";
    let found = found_in(&[
        ("out", SENT, "Your flight confirmation", out),
        ("back", SENT, "Your flight confirmation", back),
        (
            "cancel",
            SENT + 86_400,
            "Your flight has been cancelled",
            back,
        ),
    ]);
    let trips = summarize(found);
    assert_eq!(trips.len(), 1, "{trips:#?}");
    assert_eq!(trips[0].segments.len(), 2);
    assert!(trips[0].segments[1].cancelled());
    assert!(!trips[0].cancelled());
    // The same message in two accounts is one booking.
    let mut twice = found_in(&[("out", SENT, "Your flight confirmation", out)]);
    let mut copy = twice[0].clone();
    copy.1.account = "b".into();
    copy.1.mail_id = "other".into();
    twice.push(copy);
    let trips = summarize(twice);
    assert_eq!(trips[0].segments[0].emails.len(), 1);
}

#[test]
fn calendar_events() {
    let found = find(&mail(
        "Your United flight confirmation",
        "",
        Some(FLIGHT_MARKUP),
        "United <unitedairlines@united.com>",
    ));
    let e = calendar::event(&found[0]).unwrap();
    assert_eq!(e.summary, "Flight UA 110: SFO → JFK");
    assert_eq!(e.tzid, "America/Los_Angeles");
    // 08:30 in San Francisco, 17:05 in New York.
    assert_eq!(e.start, 1_805_124_600);
    assert_eq!(e.end, 1_805_144_700);
    assert_eq!(e.alarms, [3 * 3600]);
    assert!(
        e.location.contains("San Francisco Airport (SFO)"),
        "{}",
        e.location
    );
    assert!(e.location.contains("Gate F12"), "{}", e.location);
    assert!(e.description.contains("RXJ34P"));
    assert!(e.description.contains("14C"));
    assert_eq!(e.url, "https://airline.example/checkin?pnr=RXJ34P");
    // The same booking from another email has the same UID.
    assert_eq!(e.uid, calendar::uid(&found[0]));
    assert!(e.uid.starts_with("trip-") && e.uid.len() < 80);
    let ics = calendar::ics(&[e, calendar::event(&found[1]).unwrap()]);
    assert_eq!(ics.matches("BEGIN:VEVENT").count(), 2);
    assert!(ics.contains("BEGIN:VTIMEZONE"));
    assert!(ics.contains("SUMMARY:Flight UA 110: SFO → JFK"));
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
    // A hotel known by its days is all-day, through check-out.
    let mut stay = Segment::new(Kind::Hotel, Source::Text);
    stay.name = Some("Hotel Aurora".into());
    stay.start = Some(When::day_only(
        NaiveDate::from_ymd_opt(2027, 3, 19).unwrap(),
    ));
    stay.end = Some(When::day_only(
        NaiveDate::from_ymd_opt(2027, 3, 21).unwrap(),
    ));
    let e = calendar::event(&stay).unwrap();
    assert!(e.all_day);
    assert_eq!(e.end - e.start, 3 * 86_400);
    assert_eq!(e.summary, "Hotel: Hotel Aurora");
    // A cancelled booking makes no event.
    stay.status = Status::Cancelled;
    assert!(calendar::event(&stay).is_none());
    // Neither zone nor offset: a floating time.
    let mut ride = Segment::new(Kind::Train, Source::Text);
    ride.number = Some("ICE 597".into());
    ride.start = Some(When::at(
        NaiveDate::from_ymd_opt(2027, 3, 20).unwrap(),
        NaiveTime::from_hms_opt(8, 30, 0).unwrap(),
    ));
    let e = calendar::event(&ride).unwrap();
    assert!(e.floating && e.tzid.is_empty());
    assert_eq!(e.end - e.start, 3600);
}

#[test]
fn fields_are_bounded() {
    let long = "X".repeat(5000);
    let html = format!(
        r#"<script type="application/ld+json">{{"@type":"LodgingReservation","reservationNumber":"R12345",
        "reservationFor":{{"@type":"Hotel","name":"{long}","address":"a\u0000b\nc"}},
        "checkinDate":"2027-03-19","checkoutDate":"2027-03-21"}}</script>"#
    );
    let found = find(&mail(
        "Your stay",
        "",
        Some(&html),
        "Hotel <h@hotel.example>",
    ));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name.as_ref().unwrap().chars().count(), 160);
    assert_eq!(found[0].address.as_deref(), Some("a b c"));
}

/// Looks through a copy of a real mail cache for trips and prints only
/// counts (no mail). It clears the copy's saved findings, so never point it
/// at the live data folder: `PICACHO_DIAG_DIR=<dir with mail.sqlite3>
/// cargo test trips_in_a_real_cache -- --ignored --nocapture`.
#[test]
#[ignore]
fn trips_in_a_real_cache() {
    let Some(dir) = std::env::var_os("PICACHO_DIAG_DIR") else {
        return;
    };
    let path = std::path::Path::new(&dir);
    let store = crate::manage::store::Store::open(path).unwrap();
    let accounts: Vec<String> = store
        .accounts()
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    rusqlite::Connection::open(path.join("mail.sqlite3"))
        .unwrap()
        .execute("DELETE FROM trip_scan", [])
        .ok();
    let started = web_time::Instant::now();
    let scan = store.trips(&accounts).unwrap();
    let segments: usize = scan.trips.iter().map(|t| t.segments.len()).sum();
    println!(
        "{} trips ({segments} bookings) in {} emails, {} to download, in {:?}",
        scan.trips.len(),
        scan.scanned,
        scan.to_download.len(),
        started.elapsed()
    );
}

mod store_tests {
    use crate::manage::model::{Folder, Mail};

    #[test]
    fn trips_in_the_cache_and_those_to_download() {
        let dir = crate::sys::temp_dir().join(format!("trips-test-{}", uuid::Uuid::new_v4()));
        let store = crate::manage::store::Store::open(&dir).unwrap();
        let now = chrono::Utc::now();
        let soon = (now + chrono::Duration::days(20))
            .format("%a, %b %-d, %Y")
            .to_string();
        let body = format!(
            "Confirmation number: K7XQ2M\n{soon}\nFlight UA 1234\nSFO → JFK\nDepart 8:30 AM Arrive 5:05 PM\nGate F12"
        );
        let mail = |id: &str, subject: &str, body: Option<&str>| Mail {
            id: id.into(),
            account: "a".into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            from: "unitedairlines@united.com".into(),
            sender: "United".into(),
            subject: subject.into(),
            date: now.timestamp(),
            body: body.map(String::from).into(),
            message_id: format!("<{id}@united.com>"),
            ..Mail::default()
        };
        let mut sent = mail("sent", "Your flight confirmation", Some(&body));
        sent.folder = Folder::Sent;
        store
            .save_messages(&[
                mail("read", "Your flight confirmation", Some(&body)),
                mail("headers", "Your flight confirmation #2", None),
                mail("news", "Weekly news", None),
                sent,
            ])
            .unwrap();
        let scan = store.trips(&["a".into()]).unwrap();
        assert_eq!(scan.scanned, 3, "Sent isn't looked through");
        assert_eq!(scan.trips.len(), 1, "{:#?}", scan.trips);
        let b = &scan.trips[0].segments[0];
        assert_eq!(b.segment.gate.as_deref(), Some("F12"));
        assert_eq!(b.emails[0].mail_id, "read");
        let waiting: Vec<&str> = scan.to_download.iter().map(|(_, id)| id.as_str()).collect();
        assert_eq!(waiting, ["headers"]);
        // Read again from what was kept.
        let again = store.trips(&["a".into()]).unwrap();
        assert_eq!(again.trips, scan.trips);
        // What was found in mail that's gone goes too.
        store
            .commit_changes(
                &[mail("read", "Your flight confirmation", Some(&body))],
                true,
            )
            .unwrap();
        let gone = store.trips(&["a".into()]).unwrap();
        assert!(gone.trips.is_empty());
        let rows: i64 = rusqlite::Connection::open(dir.join("mail.sqlite3"))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM trip_scan WHERE id='read'", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0);
        drop(store);
        crate::sys::fs::remove_dir_all(dir).ok();
    }
}
