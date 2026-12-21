# Trips

Trips: `manage/trips/` finds bookings in a message (`find`, tests in `tests.rs`): `markup.rs` reads schema.org `FlightReservation`, `TrainReservation`, `BusReservation`, `LodgingReservation` and `RentalCarReservation` JSON-LD (blocks of at most 512 KiB, 16 of them, 10 deep);
else, where `text::about_travel` (a trip's subject phrases or a travel sender: `categories::TRAVEL_DOMAINS` and more, `reservations@`-style addresses), `text.rs` reads the first 40,000 characters line by line: `groups` anchors each flight by its number (an airline designator of `places::AIRLINES`, or any two characters after a "Flight" label;
not after a time) and route (named `(SFO)` codes, `SFO → JFK`, or two airports of `places::AIRPORTS` on a line), `bodies` gives each the lines to the next (a date heading above the next is the next's), and `times` reads labelled departure, arrival, boarding and check-in ("24 hours before departure" counted back) or else the first two times, a lone time taking the group's (or the previous group's) day and an arrival before departure (or `+1`) the next day;
trains likewise by train numbers and stations; a hotel by its check-in date and its check-out date or nights.
`when.rs` reads dates in many shapes and languages (a yearless date the first on or after two weeks before sending;
`03/04` month first only where the mail writes 12-hour times) and keeps each moment as the place's wall time with its offset where known (`When`).
`Segment::finish` bounds every field (160 characters, codes uppercase, links http(s) only, a day within a month before to 18 months after sending, ends and boarding near the start) and needs a day and what the booking is.
`summarize` merges each booking's emails (bucketed by kind and day; `same`: number, else confirmation, name or route;
the newest email's fields win, older ones fill in) and groups them into `Trip`s (`joins`: within two days, a shared confirmation code, or within 30 days a ride from where the trip got to while it's away).
`calendar.rs` makes events (`uid` from the booking's key, so adding again updates;
the departure airport's `TZID` from `places`, else UTC by the markup's offset, else floating) and `.ics` files.
`store_trips.rs` keeps findings in `trip_scan` (by message id, indexed by account, versioned by `TRIP_SCAN`;
rows of mail gone deleted by id), and `Store::summary_scan` lists each account's messages once for parcels, receipts and trips.
`display/trips.rs` (tests in `summary_tests.rs`) is the Summary's Trips widget and page (`summary_trips`), hiding (`hidden_trips`, by segment keys) and Add to Calendar (`add_trip_to_calendar`: `Backend::save_event` to the default calendar off the window's thread, else `ask_save_file` and an `.ics`);
the snapshot's `WidgetTrip`s (`widgets::upcoming_trips`, redacted with the rest) feed the desktop widget window's Trips tab and the KDE widget `tech.pinal.picacho.trips`.
