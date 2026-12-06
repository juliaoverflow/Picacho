# src/display/trips.rs (the Summary's Trips widget and page) and
# src/manage/trips (bookings found in mail, and their calendar events).

# The Summary's Trips widget and page, and their title
trips-trips = Trips

# What is booked, beside a booking's name
trips-flight = Flight

trips-train = Train

trips-bus = Bus

trips-hotel = Hotel

trips-car-rental = Car rental

# A trip's name: where it goes ("Trip to New York")
trips-trip-to = Trip to { $place }

# A trip's days: "Mar 15 – Mar 23, 2027"
trips-dates = { $start } – { $end }

trips-bookings = { $count ->
        [one] { $count } booking
       *[other] { $count } bookings
    }

trips-upcoming-in-all = { $upcoming } upcoming · { $count } in all

trips-in-all = { $count } in all

# Under the Trips widget's list: how many it shows of the trips ahead
trips-of = { $shown } of { $count }

trips-view-all = View all…

trips-looking-through-your-mail = Looking through your mail for trips…

trips-no-upcoming-trips = No upcoming trips

trips-no-trips-in-this-mail = No trips in this mail

# The Trips page's sections
trips-upcoming = Upcoming

trips-past = Past

trips-show-earlier = { $count ->
        [one] Show { $count } earlier trip
       *[other] Show { $count } earlier trips
    }

trips-leave-out-hidden = Leave Out { $hidden } Hidden

trips-show-hidden = Show { $hidden } Hidden

trips-found-in-emails-on-this-device = { $count ->
        [one] Found in { $shown } email on this device. Times are local to where each booking happens; nothing is looked up online.
       *[other] Found in { $shown } emails on this device. Times are local to where each booking happens; nothing is looked up online.
    }

# On the Trips page when no calendar is connected
trips-no-calendar-saves-file = No calendar is connected: Add to Calendar saves a calendar file to open in any calendar app.

trips-cancelled = Cancelled

# Buttons and links
trips-add-to-calendar = Add to Calendar

trips-add-trip-to-calendar = Add Trip to Calendar

trips-update-in-calendar = Update in Calendar

# A booking already added to the calendar
trips-in-calendar = In Calendar ✓

# A trip already added to the calendar: adding it again updates it
trips-in-calendar-update = In Calendar · Update

trips-check-in-online = Check In Online

trips-open-email = Open Email

trips-open-email-of = { $count ->
        [one] Open Email
       *[other] Open Latest of { $count } Emails
    }

trips-open-latest-email = Open Latest Email

trips-copy-confirmation = Copy Confirmation { $code }

trips-copy-confirmation-code = Copy confirmation code

trips-copied-confirmation = Confirmation code copied

trips-hide = Hide

trips-show = Show

trips-hide-trip = Hide Trip

trips-show-trip = Show Trip

# After Add to Calendar
trips-added-to-calendar = { $count ->
        [one] Added to your calendar
       *[other] Added { $count } bookings to your calendar
    }

trips-saved-calendar-file = Saved the calendar file: open it in your calendar app to add the trip.

trips-nothing-to-add = Nothing to add: these bookings were cancelled.

# A booking's times on its row ($time: "8:30 AM", or a day and time)
trips-departs-at = Departs { $time }

trips-arrives-at = Arrives { $time }

trips-check-in-at = Check-in { $time }

trips-check-out-at = Check-out { $time }

trips-pick-up-at = Pick-up { $time }

trips-drop-off-at = Drop-off { $time }

trips-boarding-at = Boarding { $time }

# When a flight's online check-in opens
trips-check-in-opens-at = Check-in opens { $time }

trips-gate = Gate { $gate }

trips-terminal = Terminal { $terminal }

trips-platform = Platform { $platform }

trips-seat-short = Seat { $seat }

# A train's reserved seat
trips-coach-seat = Coach { $coach }, seat { $seat }

trips-coach = Coach { $coach }

# Calendar events made from bookings: their titles ($what: "UA 123: SFO → JFK")
trips-event-flight = Flight { $what }

trips-event-train = Train { $what }

trips-event-bus = Bus { $what }

trips-event-hotel = Hotel: { $name }

trips-event-car = Car rental: { $name }

# The category calendar events made from bookings are in
trips-travel = Travel

# Lines of a calendar event's notes ($time: "2027-03-15 08:30")
trips-confirmation = Confirmation: { $code }

trips-from = From: { $place }

trips-to = To: { $place }

trips-departs = Departs: { $time }

trips-arrives = Arrives: { $time }

trips-check-in = Check-in: { $time }

trips-check-out = Check-out: { $time }

trips-pick-up = Pick-up: { $time }

trips-drop-off = Drop-off: { $time }

trips-boarding = Boarding: { $time }

trips-check-in-opens = Check-in opens: { $time }

trips-seat = Seat: { $seat }

trips-passenger = Passenger: { $name }
