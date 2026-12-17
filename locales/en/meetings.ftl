# src/display/meetings.rs (Settings → Calendar: Meeting polls, Booking
# links), src/manage/meeting_polls.rs, src/manage/booking_links.rs and
# src/sync/booking.rs.

## Answers to a meeting poll. These go into mail and are read back from
## replies in every language: each must be one word, lowercase.

meetings-answer-yes = yes
meetings-answer-maybe = maybe
meetings-answer-no = no

## The poll's message, written in the language chosen for outgoing mail.

# The subject. Picacho adds the poll's code after it, like "(#k2m3n4)"
meetings-poll-subject = Pick a time: { $title }
# $name: who sends the poll. $title: the meeting
meetings-poll-intro = { $name } is looking for a time for { $title }.
# $place: where the meeting is, as typed
meetings-poll-where = Where: { $place }
# Before the numbered list of times. $zone: their time zone, like "Berlin, CET"
meetings-poll-times = Which of these times work for you? ({ $zone })
# Use this language's words for yes, maybe and no (meetings-answer-…)
meetings-poll-how = Reply with yes, maybe or no after each number, or use the links.
# A link after each time: answers yes to it and no to the others
meetings-poll-only-this = Only this one works
# A link that opens a reply with every time listed
meetings-poll-answer = Answer for each time
# The first line of that reply. Use this language's words for yes, maybe and no
meetings-poll-form-intro = Change each answer to yes, maybe or no, then send.

## Settings → Calendar → Meeting polls

meetings-polls = Meeting polls
meetings-polls-about = Find a time with people outside your calendar
meetings-polls-about-caption = Propose a few times by mail. People answer by replying, and the invitation goes out once the answers are in.
meetings-poll-new = New poll
meetings-poll-check = Check answers
meetings-poll-checking = Checking…
meetings-poll-title = Title
meetings-poll-title-hint = Planning call
# Who the poll asks: email addresses
meetings-poll-people = Ask
meetings-poll-people-hint = ana@example.com, bo@example.com
meetings-poll-place = Where
meetings-poll-place-hint = A room or a video call link
# The account the poll is sent from
meetings-poll-from = Send from
meetings-poll-length = Length
meetings-minutes = { $minutes } min
meetings-days =
    { $days ->
        [one] { $days } day
       *[other] { $days } days
    }
meetings-poll-times-label = Times to propose
meetings-poll-times-caption = Free times in your working hours. Choose 2 to { $most }.
meetings-poll-looking = Looking for free times…
meetings-poll-no-free-times = No free times in the next two weeks.
meetings-poll-look-again = Look again
# How long people have to answer
meetings-poll-open-for = Open for
meetings-poll-auto = Send the invitation by itself
meetings-poll-auto-caption = Once everyone answers, or the poll closes, the best time goes out as an invitation.
meetings-poll-send = Send poll
meetings-poll-sent =
    { $count ->
        [one] Poll sent to { $count } person.
       *[other] Poll sent to { $count } people.
    }
# A poll's state, under its title. $closes: a date and time
meetings-poll-state-open = { $answered } of { $asked } answered · closes { $closes }
meetings-poll-state-ready = Answers are in. Pick a time.
meetings-poll-state-sending = Sending the invitation…
# $time: the time chosen, like "Mon 14 Dec, 10:00 – 10:30"
meetings-poll-state-scheduled = Invitation sent for { $time }
meetings-poll-state-no-time = No time works for everyone. Pick one anyway, or stop the poll.
meetings-poll-state-cancelled = Stopped
# Read out for each time of a poll
meetings-poll-tally = { $yes } yes, { $maybe } maybe, { $no } no
meetings-poll-pick-hint = Pick a time to send its invitation now.
meetings-poll-pick = Send invitation
meetings-poll-pick-title = Send the invitation?
meetings-poll-pick-body =
    { $count ->
        [one] { $title } at { $time } goes to the person asked.
       *[other] { $title } at { $time } goes to the { $count } people asked.
    }
meetings-poll-stop = Stop
meetings-poll-stop-title = Stop this poll?
meetings-poll-stop-body = Answers to { $title } won't be read anymore. Nobody is told.
meetings-poll-forget = Remove
meetings-poll-sent-invitation = Invitation sent.
meetings-poll-scheduled = Invitation sent for { $title }.
meetings-poll-ready = Answers are in for { $title }. Pick a time.
meetings-poll-no-time = No time works for everyone in { $title }.
# $why: what went wrong
meetings-poll-not-sent = Couldn't send the invitation for { $title }: { $why }

## Problems starting or finishing a poll

meetings-poll-gone = This poll is gone.
meetings-poll-no-account = The account this poll is sent from is gone.
meetings-poll-needs-title = Give the poll a title.
meetings-poll-bad-address = { $address } isn't an email address.
meetings-poll-needs-people = Add someone to ask.
meetings-poll-too-many-people = A poll can ask { $most } people at most.
meetings-poll-needs-times = Choose at least two times.
meetings-poll-too-many-times = A poll can propose { $most } times at most.
meetings-poll-already-sent = This poll's invitation was already sent.
meetings-poll-being-sent = This poll's invitation is being sent.

## Settings → Calendar → Booking links

meetings-booking-links = Booking links
meetings-booking-add = Add booking pages from
meetings-booking-add-caption = Pages where people book a time with you. Share them from Insert Available Times in the composer.
# A service of booking links kept by hand, for calendars without booking pages
meetings-booking-kept = Your own link
meetings-booking-calcom-about = Make an API key in Cal.com under Settings → Developer → API keys.
meetings-booking-nextcloud-about = Appointments from Nextcloud's Calendar app. Make an app password under Settings → Security.
meetings-booking-proton-about = Booking pages from Proton Calendar, through your Proton account.
meetings-booking-kept-about = CalDAV and Pinal calendars have no booking pages. Keep a page you made elsewhere here to share it.
meetings-booking-api-key = API key
meetings-booking-calcom-server = API server (self-hosted only)
meetings-booking-app-password = App password
meetings-booking-proton-account = Proton account
meetings-booking-connect = Add
meetings-booking-count =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
meetings-booking-new = New page
meetings-booking-remove = Remove
meetings-booking-remove-title = Remove this service?
meetings-booking-remove-body = { $service } and its pages stay as they are. Picacho forgets its sign-in.
meetings-booking-title = Title
meetings-booking-title-hint = Intro call
# The page's web address
meetings-booking-address = Address
meetings-booking-make = Add page
# After a page's length, for a page visitors don't see
meetings-booking-hidden = hidden
meetings-booking-no-link = No link here
meetings-booking-copy = Copy link
meetings-booking-open = Open
meetings-booking-hide = Hide
meetings-booking-show = Show
meetings-booking-delete-title = Delete this page?
meetings-booking-delete-body = { $title } is deleted at its service. Times already booked stay.
# Read out for a booking link in Insert Available Times
meetings-booking-insert = Insert { $title }
# A Proton booking page whose title couldn't be read
meetings-booking-untitled = Booking page
meetings-booking-edit = Edit
meetings-booking-notes = Notes
meetings-booking-notes-hint = What the meeting is about
meetings-booking-place = Place
meetings-booking-place-hint = Where you meet
meetings-booking-calendar = Bookings go in
meetings-booking-calendar-caption = The calendar new bookings are added to.
meetings-booking-save = Save page
meetings-booking-changed = Page changed.
# After a Proton booking page's length and link, when each booking gets a Proton Meet link
meetings-booking-with-meet = Proton Meet
meetings-booking-notice = Book at least
meetings-booking-notice-caption = How soon before a time people may book it.
meetings-booking-notice-none = Any time
meetings-booking-notice-two-hours = 2 hours ahead
meetings-booking-notice-next-day = From the next day
meetings-booking-notice-two-days = 2 days ahead
meetings-booking-busy-from = Busy time from
meetings-booking-busy-from-caption = Events in these calendars keep people from booking. The page's own calendar always counts.
meetings-booking-reading-calendars = Reading your calendars…
meetings-booking-meet = Add a Proton Meet link
meetings-booking-meet-caption = Proton makes a video meeting for each booking.

## Problems with booking links

meetings-booking-bad-link = Enter the page's address, starting with https://.
meetings-booking-service-gone = This service is no longer set up.
meetings-booking-sign-in-again = Its key or password isn't in the keychain. Remove it and add it again.
meetings-booking-too-many-services = You can add { $most } services at most.
meetings-booking-too-many-links = You can keep { $most } links at most.
meetings-booking-needs-proton = Choose a Proton account signed in here.
meetings-booking-needs-title = Give the page a title.
sync-proton-booking-no-calendar = Make a calendar of your own in Proton Calendar first.
meetings-booking-no-hours = Your working hours leave no time for this page.
meetings-booking-cant-hide = This service can't hide a page.
meetings-booking-cant-change = This service's pages can't be changed here.
meetings-booking-page-gone = This page is no longer there. Read the pages again.
sync-proton-booking-bad-notice = Choose how soon people may book.
sync-proton-booking-not-your-calendar = Choose calendars of this Proton account.
sync-proton-booking-too-many-calendars = Choose { $most } calendars at most.
sync-proton-booking-page-gone = Proton no longer has this page. Read the pages again.
sync-proton-booking-cant-open = This page's link can't be opened here, so it can't be changed here.
sync-booking-bad-server = Enter the server's address, like https://cloud.example.com.
sync-booking-https-only = The server must use HTTPS.
sync-booking-unreachable = Couldn't reach { $service }.
sync-booking-refused-sign-in = { $service } didn't accept the key or password.
# $status: an HTTP status code. $detail: the service's reason, after a colon, or nothing
sync-booking-answered = { $service } answered { $status }{ $detail }.
sync-booking-unreadable = { $service } sent an answer Picacho can't read.
sync-booking-needs-key = Enter an API key.
sync-booking-needs-password = Enter the user name and app password.
sync-booking-bad-page = That isn't a page of this service.
meetings-no-poll-in-message = This message has no poll.
meetings-poll-was-cancelled = This poll was cancelled.
meetings-poll-is-closed = Voting in this poll has ended.
meetings-vote-first = Choose yes, maybe or no for a time first.
meetings-poll-other-mode = This poll asks for a kind of vote Picacho can't send.
