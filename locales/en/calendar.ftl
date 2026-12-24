# src/display/calendar.rs and nearby views.

# When an event is here, then in its own time zone: "Mon, Nov 23, 9:00 – 10:00 (16:00 – 17:00 in Asia/Tokyo)"
calendar-when-in-its-zone = { $when } ({ $start } – { $end } in { $zone })

calendar-all-day = { $first } – { $last }, all day

calendar-all-day-2 = { $day }, all day

calendar-cancelled = Cancelled

calendar-answer-to-your-invitation = Answer to your invitation

calendar-new-time-proposed = New time proposed

calendar-your-proposed-time-wasnt-taken = Your proposed time wasn't taken

calendar-a-guest-asks-for-the-latest = A guest asks for the latest version

calendar-more-times-added = More times added

calendar-event = Event

calendar-updated-invitation = Updated invitation

calendar-invitation = Invitation

calendar-optional = { $name }, optional

calendar-yes = { $name } (yes)

calendar-no = { $name } (no)

calendar-maybe = { $name } (maybe)

calendar-delegated = { $name } (delegated)

calendar-no-title = (No title)

calendar-when = When

calendar-repeats = Repeats

calendar-yes-on-a-schedule-of-its = Yes, on a schedule of its own (each time is listed in your calendar)

calendar-yes-2 = Yes

calendar-where = Where

calendar-organizer = Organizer

calendar-guests = Guests

calendar-accept = Accept

calendar-maybe-2 = Maybe

calendar-decline = Decline

calendar-remove-from-calendar = Remove from Calendar

calendar-add-to-calendar = Add to Calendar

calendar-was = was { $when }

calendar-was-at = was at { $location }

calendar-changed-since-its-in-your-calendar = Changed since it's in your calendar.

calendar-changed = Changed: { $changes }.

calendar-update-my-calendar = Update My Calendar

calendar-propose-a-new-time = Propose a New Time…

calendar-note-their-answer = Note Their Answer

calendar-now = Now: { $before }

calendar-move-the-event = Move the Event

calendar-keep-the-time = Keep the Time

calendar-send-it-again = Send It Again

calendar-note = Note

calendar-you-answered = You answered: { $verb }

calendar-the-organizer-was-told = { $verb }, and the organizer was told

calendar-removed-from-your-calendar = Removed from your calendar

calendar-write-the-times-as-2026-11 = Write the times as 2026-11-24 10:00.

calendar-your-proposed-time-was-sent-to = Your proposed time was sent to the organizer

calendar-the-event-moved-told = { $n ->
        [one] The event moved; { $n } guest was told
       *[other] The event moved; { $n } guests were told
    }

calendar-added-to-your-calendar = Added to your calendar

calendar-read-events = { $n ->
        [one] Read { $n } event
       *[other] Read { $n } events
    }

calendar-isnt-a-time-zone-picacho-knows = “{ $trim }” isn't a time zone Picacho knows. Write it as Europe/Berlin or America/New_York, or a city such as Tokyo.

calendar-picacho-couldnt-tell-when-it-starts = Picacho couldn't tell when it starts. Try “tomorrow at 10”, or 2026-11-24 10:00.

calendar-write-the-start-as-2026-11 = Write the start as 2026-11-24 10:00, or 2026-11-24 for all day. (Settings → Local AI → Understand dates reads “tomorrow at 10” too.)

calendar-write-the-end-the-same-way = Write the end the same way as the start, or leave it empty for an hour.

calendar-add-an-email-account-first-invitations = Add an email account first: invitations are sent from it.

calendar-event-saved-and-invited = { $n ->
        [one] Event saved, and { $n } guest invited
       *[other] Event saved, and { $n } guests invited
    }

calendar-event-saved = Event saved

calendar-event-deleted-told-its-cancelled = Event deleted; { $told } told it's cancelled

calendar-event-deleted = Event deleted

calendar-read-events-from = { $n ->
        [one] Read { $n } event from { $email }
       *[other] Read { $n } events from { $email }
    }

calendar-write-the-new-name-in-the = Write the new name in the field first.

calendar-renamed-the-calendar = Renamed the calendar { $name }

calendar-attach = Attach

calendar-attached-the-file-to-the-event = Attached the file to the event

calendar-removed-the-attachment = Removed the attachment

calendar-replaced-the-attachment = Replaced the attachment

# Button beside a file attached to an event: puts another file in its place.
calendar-replace = Replace

calendar-deleted-the-calendar = Deleted the calendar

calendar-left-the-calendar = Left the calendar

calendar-made-the-calendar = Made the calendar { $name }

calendar-write-the-due-date-as-2026 = Write the due date as 2026-11-24 17:00 or 2026-11-24, or leave it empty. (Settings → Local AI → Understand dates reads “tomorrow 5pm” too.)

calendar-added-the-task = Added the task { $summary }

calendar-saved-the-task = Saved the task { $summary }

calendar-the-calendar-server-now-sends-your = The calendar server now sends your invitations

calendar-picacho-emails-your-invitations-again = Picacho emails your invitations again

calendar-invitations-sent-again-to = { $n ->
        [one] Invitations sent again to { $n } guest
       *[other] Invitations sent again to { $n } guests
    }

calendar-looking = Looking…

calendar-find-a-time-free = Everyone is free:

calendar-find-a-time-none = No time in working hours suits everyone that day.

calendar-is-free = { $attendee } is free

calendar-is-busy = { $attendee } is busy { $times }

calendar-taken-back-its-in-drafts = Taken back; it's in Drafts

calendar-it-had-already-been-sent = It had already been sent

# A file and its size
calendar-file-and-size = { $name } ({ $kb } KB)

calendar-attachment = Attachment

calendar-remove = Remove

calendar-the-server-couldnt-deliver-the-invitation = The server couldn't deliver the invitation to { $addresses }.

calendar-send-again = Send Again

calendar-thats-here = That's { $here } here.

calendar-propose-a-new-time-2 = Propose a new time

calendar-starts = Starts

calendar-ends = Ends

calendar-note-to-the-organizer-optional = Note to the organizer (optional)

calendar-send-proposal = Send Proposal

calendar-cancel = Cancel

calendar-or-use-your-email-providers-signed = Or use your email provider's, signed in as the account already is (Google asks once for access):

calendar-calendar-server-caldav = Calendar server (CalDAV)

calendar-fastmail-icloud-nextcloud-radicale-mailbox-org = Fastmail, iCloud, Nextcloud, Radicale, mailbox.org or another CalDAV server.

calendar-server = Server

calendar-user-name = User name

calendar-password = Password

# Optional field: only for Sign In with Browser on servers whose sign-in service doesn't let apps register.
calendar-client-id = Client ID

calendar-connecting = Connecting…

calendar-connect = Connect

calendar-calendar-server-jmap = Calendar server (JMAP)

calendar-read-read-again-each-time-picacho = { $how ->
        [jmap] { $user } · Read { $synced }
        [account] { $user }, through your { $email } account · Read { $synced }
        [browser] Signed in with the browser · Read { $synced }
       *[password] { $user } · Read { $synced }
    }

calendar-reading = Reading…

calendar-read-now = Read Now

calendar-disconnect = Disconnect

calendar-shared-calendars = Shared calendars

calendar-dismiss = Dismiss

calendar-new-events-go-to = New events go to

calendar-let-the-server-send-invitations = Let the server send invitations

calendar-new-calendar-or-task = New calendar or task

calendar-make-calendar = Make Calendar

calendar-add-task = Add Task

calendar-rename = Rename

# Buttons beside a calendar in Settings: where it is listed.
calendar-move-up = Move Up

calendar-move-down = Move Down

calendar-moved = Calendar moved.

calendar-delete = Delete

calendar-the-server-keeps-mb-of-yours = { $used } MB used, { $left } MB left.

calendar-calendars = Calendars

calendar-files = Calendar files
calendar-files-hint = Import adds the events in iCalendar (.ics) files to where new events go, or to a calendar below. Export writes events to one .ics file.
calendar-import = Import…
calendar-import-prompt = Import
calendar-export = Export…
calendar-export-all = Export All…
calendar-imported-events = { $n ->
        [one] Imported 1 event
       *[other] Imported { $n } events
    }
calendar-imported-some-failed = { $n ->
        [one] 1 event couldn't be saved: { $e }
       *[other] { $n } events couldn't be saved. The first: { $e }
    }
calendar-exported-events = { $n ->
        [one] Exported 1 event
       *[other] Exported { $n } events
    }

calendar-rename-uses-the-name-written-in = Rename uses the name in the field above.

calendar-tasks = Tasks

calendar-no-due-date = no due date

calendar-due = { $summary }, due { $due }

calendar-no-due-date-2 = No due date

calendar-overdue = Overdue: { $due }

calendar-due-2 = Due { $due }

calendar-edit = Edit

calendar-done = Done

calendar-edit-task = Edit task

calendar-edit-task-2 = Edit Task

calendar-task = Task

calendar-due-2026-11-24-17-00 = Due (2026-11-24 17:00, a date, words like “tomorrow 5pm” with Understand dates, or empty for none)

calendar-notes = Notes

calendar-notes-too-long = The notes are too long to save: keep them under 1 MB.

calendar-save = Save

calendar-held-to-send-later = Held to send later

calendar-messages-handed-to-the-server-to = Messages the server holds to send later.

calendar-nothing-is-waiting = Nothing is waiting.

calendar-waiting = { $count } waiting.

calendar-show = Show

calendar-no-subject = (No subject)

calendar-goes = Goes { $when }

calendar-take-back = Take Back

calendar-new-event = New event

calendar-edit-event = Edit event

calendar-new-event-2 = New Event

calendar-edit-event-2 = Edit Event

calendar-title = Title

calendar-starts-2026-11-24-10-00 = Starts (2026-11-24 10:00, a date for all day, or words like “tomorrow at 10” with Understand dates)

calendar-ends-empty-an-hour-later = Ends (empty: an hour later)

calendar-time-zone-the-times-above-are = Time zone (the times above are in it)

calendar-guests-invited-by-mail = Guests (invited by mail)

calendar-find-a-time = Find a Time

calendar-remind-me = Remind me

calendar-never = Never

calendar-10-minutes-before = 10 minutes before

calendar-an-hour-before = An hour before

calendar-a-day-before = A day before

calendar-this-event-repeats-change = This event repeats. Change

calendar-only-this-one = Only this one

calendar-every-repeat = Every repeat

calendar-daily = Daily

calendar-weekly = Weekly

calendar-monthly = Monthly

calendar-yearly = Yearly

calendar-as-it-was = As it was

calendar-attach-file = Attach File
calendar-locked-while-you-edit = No one else can change this event on the server while you edit it.
calendar-someone-else-is-editing-it = Someone else is editing this event on the server. Saving it may not work until they're done.
calendar-also-in = Also In
calendar-also-in-working = Changing…
calendar-the-same-event-in-each = The same event in each calendar: a change in one is in all of them.
# For a task, note or contact, in the editors' Also In row.
calendar-the-same-item-in-each = The same item in each: a change in one is in all of them.
calendar-locked-while-you-edit-item = No one else can change this on the server while you edit it.
calendar-someone-else-is-editing-item = Someone else is editing this on the server. Saving it may not work until they're done.
# Editors' row of other calendars, notebooks or address books on the same server to copy the item to.
calendar-copy-to = Copy To
calendar-copying = Copying…
calendar-a-copy-of-its-own = A copy of its own: changing one doesn't change the other.
# $name is the calendar, notebook or address book.
calendar-copied-to = Copied to { $name }.

calendar-coming-up = Coming up

calendar-coming-events = Coming events

calendar-nothing-coming-up = Nothing coming up.

# When the server hasn't been read yet ("Read never")
calendar-never-read = never

calendar-more-calendars = More Calendars

calendar-add-another-account = Add another account's calendars beside these: a mail account's provider, signed in as it already is, or another calendar server.

calendar-add-calendars = Add Calendars

calendar-calendar-removed = Calendar removed

calendar-calendars-google = Calendars (Google)

calendar-calendars-proton = Calendars (Proton)

calendar-source-caption = { $kind ->
        [feed] Subscribed feed, read-only · Read { $synced }
        [google] Google Calendar · Read { $synced }
        [proton] Proton Calendar · Read { $synced }
        [exchange] Exchange · Read { $synced }
        [jmap] JMAP · Read { $synced }
       *[caldav] CalDAV · Read { $synced }
    }

calendar-subscribe-caption = Subscribe to a calendar published at an address (webcal:// or .ics): holidays, sports fixtures, a team's schedule. It is shown beside your calendars, read again as often as you choose, and never changed here.

calendar-subscribe = Subscribe

calendar-write-the-feeds-address = Write the calendar's address (webcal:// or https://…ics) first.

calendar-write-the-servers-address = Write the server's address first.

# Button beside Connect: signs in on the server's own page, for servers that take no password.
calendar-sign-in-with-browser = Sign In with Browser

calendar-every-hour = Hourly

calendar-every-6-hours = Every 6 Hours

calendar-every-day = Daily

calendar-every-week = Weekly

calendar-delete-calendar-title = Delete Calendar?

calendar-delete-calendar-body = “{ $name }” and every event in it are deleted from the calendar server. This can't be undone.

# Leaving a calendar someone else shared with you
calendar-leave = Leave

calendar-leave-calendar-title = Leave Calendar?

calendar-leave-calendar-body = “{ $name }” is removed from your calendars. It stays with its owner, who can invite you again.

calendar-delete-task-title = Delete Task?

calendar-delete-task-body = “{ $name }” is deleted. This can't be undone.

calendar-delete-event-title = Delete Event?

calendar-delete-event-body = “{ $name }” is deleted from your calendar, and guests you invited are told it's cancelled. This can't be undone.

calendar-told-time-stays = They were told the time stays

calendar-sent-event-as-it-is = They were sent the event as it is now

calendar-added-times-in-calendar = The added times are in your calendar

calendar-has-new-version = Your calendar has the new version

calendar-server-disconnected = Calendar server disconnected

calendar-repeat-changed = This repeat was changed

calendar-repeat-deleted = This repeat was deleted

calendar-task-done = Task done

calendar-task-deleted = Task deleted

calendar-account-notes = Notes
calendar-pinal-notes-caption = Keeps notebooks in this account's end-to-end encrypted calendars, sealed on this device like its events. Turned off, they stay in the account and leave this device.
calendar-account-notes-on = { $n ->
        [one] Read { $n } note
       *[other] Read { $n } notes
    }
calendar-account-notes-off = This account's notes were removed from this device
calendar-proton-tasks = Tasks
calendar-proton-tasks-caption = Keeps task lists in this account's Proton Drive, end-to-end encrypted, a file per task in Picacho/Tasks. Proton's own apps don't show them. Turned off, they stay in Drive and leave this device.
calendar-proton-tasks-on = { $n ->
        [one] Read { $n } task
       *[other] Read { $n } tasks
    }
calendar-proton-tasks-off = This account's tasks were removed from this device
calendar-proton-notes-caption = Keeps notebooks in this account's Proton Drive, end-to-end encrypted, a file per note in Picacho/Notes. Proton's own apps don't show them. Turned off, they stay in Drive and leave this device.
calendar-tuta-tasks-caption = Keeps task lists in this account's Tuta Drive, end-to-end encrypted, a file per task in Picacho/Tasks. Tuta's own apps don't show them. Turned off, they stay in Drive and leave this device.

tuta-calendars-title = Tuta calendars
tuta-calendars-caption = Reminders new events start with, and calendars copied from an address.
tuta-calendars-subscribe = Subscribe in Tuta
tuta-calendars-subscribe-caption = A calendar in your Tuta account whose events are copied from an iCalendar address every half hour while Picacho runs.
tuta-calendars-name = Name
tuta-calendars-subscribe-button = Subscribe
tuta-calendars-type-an-address = Type the calendar's address first.
tuta-calendars-subscribed = Subscribed.
# $url: the address events are copied from
tuta-calendars-from = Copied from { $url }
# $when: a date
tuta-calendars-copied = Last read { $when }.
# $when: a date; $error: what went wrong
tuta-calendars-copy-failed = Couldn't read it at { $when }: { $error }
tuta-calendars-not-copied-yet = Not read yet.
tuta-calendars-refresh = Read now
tuta-calendars-refreshed = Calendar read again.
tuta-calendars-shared-name = Shared with you. Rename gives it a name only you see.
tuta-calendars-reminders = New events remind:
tuta-calendars-at-start = At the start
tuta-calendars-a-week-before = A week before
# $minutes: minutes before an event
tuta-calendars-minutes-before = { $minutes } minutes before
tuta-calendars-reminders-saved = Reminders saved.
tuta-calendars-invitations = Invitations to calendars
tuta-calendars-invitations-caption = Calendars other Tuta users shared with you. Accepting adds one to your calendars.
tuta-calendars-no-invitations = None waiting.
# $name: the calendar's name; $from: who shared it
tuta-calendars-invitation = “{ $name }” from { $from }
# $access: what accepting gives, such as "Read & write"
tuta-calendars-invitation-access = Access: { $access }
tuta-calendars-accept = Accept
tuta-calendars-decline = Decline
tuta-calendars-accepted = Calendar added.
tuta-calendars-declined = Invitation declined.

# The event editor's choice of how the event shows in free/busy.
calendar-show-as = Show me as
calendar-show-as-busy = Busy
calendar-show-as-free = Free
# The event editor: how long it takes to get there
calendar-travel-time = Travel time
calendar-travel-none = None
# A meeting poll's card above a message (VPOLL).
calendar-poll = Meeting poll
calendar-poll-votes = Votes in your poll
calendar-poll-standing = Poll results so far
calendar-poll-decided = Poll decided
calendar-poll-closed = Poll closed
calendar-poll-cancelled = Poll cancelled
calendar-poll-closes = Voting ends
# The time that won a poll. $when: the time
calendar-poll-winner = { $when } (chosen)
calendar-poll-tally = { $yes } yes, { $maybe } maybe, { $no } no
calendar-poll-yes = Yes
calendar-poll-maybe = Maybe
calendar-poll-no = No
calendar-poll-send = Send Votes
calendar-poll-votes-sent = Votes sent.
calendar-poll-you-voted = You sent your votes. Send again to change them.

# The reader's card for a task, note or free and busy times sent by mail
calendar-imip-task = Task
calendar-imip-task-assigned = Task for you
calendar-imip-task-answer = Answer about a task
calendar-imip-task-cancelled = Task cancelled
# $name: a person who is assigned the task
calendar-imip-task-done-by = { $name } (done)
calendar-imip-task-under-way-by = { $name } (under way)
calendar-imip-task-failed-by = { $name } (couldn't do it)
# Button on a task assigned to you: tell its sender you couldn't do it
calendar-imip-task-couldnt = Couldn't Do It
calendar-imip-due = Due
# How long the task should take
calendar-imip-estimate = Estimate
calendar-imip-priority = Priority
calendar-imip-priority-high = High
calendar-imip-priority-medium = Medium
calendar-imip-priority-low = Low
calendar-imip-assigned-by = From
calendar-imip-assigned-to = For
calendar-imip-add-to-tasks = Add to Tasks
calendar-imip-remove-from-tasks = Remove from Tasks
calendar-imip-added-to-tasks = Added to your tasks
calendar-imip-removed-from-tasks = Removed from your tasks
# $verb: the answer, such as "Accepted"
calendar-imip-organizer-told = { $verb }, and the sender was told
calendar-imip-note = Note
calendar-imip-note-cancelled = Note withdrawn
# The day a note is about
calendar-imip-note-date = Date
calendar-imip-add-to-notes = Add to Notes
calendar-imip-remove-from-notes = Remove from Notes
calendar-imip-added-to-notes = Added to your notes
calendar-imip-removed-from-notes = Removed from your notes
calendar-imip-free-busy = Free and busy times
calendar-imip-free-busy-request = Free and busy request
# $who: a person's name and address
calendar-imip-free-busy-asks = { $who } asks when you're busy
calendar-imip-free-busy-of = When { $who } is busy
# The days the times cover
calendar-imip-free-busy-span = Days
# $from and $to: dates
calendar-imip-free-busy-from-to = { $from } to { $to }
calendar-imip-busy = Busy
calendar-imip-free-throughout = Free throughout
# $when: a time, such as "Tue, Nov 24, 10:00 – 11:00"
calendar-imip-busy-tentative = { $when } (maybe)
calendar-imip-busy-away = { $when } (away)
# $count: how many more busy times aren't listed
calendar-imip-busy-more = { $count ->
        [one] { $count } more
       *[other] { $count } more
    }
calendar-imip-free-busy-what-is-sent = Only when you're busy is sent, not what your events are.
calendar-imip-send-free-busy = Send When I'm Busy
calendar-imip-free-busy-sent = Your busy times were sent.

calendar-default-reminders = Default reminders

calendar-default-reminders-caption = Reminders the server gives new events in each calendar, on every device.

calendar-fields-more = More Details

calendar-fields-fewer = Fewer Details

calendar-fields-participants = Taking part

# Placeholder. "speaker" is a role the app reads; leave it in English.
calendar-fields-participant-placeholder = speaker: Name <name@example.com>

calendar-fields-places = Places

# Placeholder. "parking" is a kind of place the app reads; leave it in English.
calendar-fields-place-placeholder = parking: Garage <https://…>

calendar-fields-resources = Equipment and rooms

# Placeholder. "projector" is a kind the app reads; leave it in English.
calendar-fields-resource-placeholder = projector: Name

calendar-fields-formatted = Formatted notes

calendar-fields-formatted-placeholder = HTML, or its https:// address

calendar-fields-formatted-load = Load Formatted Notes

calendar-fields-links = Links

# Placeholder. "describedby" is a link type the app reads; leave it in English.
calendar-fields-link-placeholder = describedby: Agenda <https://…>

calendar-fields-concepts = Topics

calendar-fields-concept-placeholder = https://… naming a topic

calendar-fields-groups = Groups

calendar-fields-group-placeholder = A key shared with related events

calendar-fields-relations = Related events

# Placeholder. "finishtostart" is a relation the app reads, PT15M a gap of 15 minutes; leave both in English.
calendar-fields-relation-placeholder = finishtostart PT15M: event UID

calendar-fields-data = Data for apps

# Placeholder. The type and schema the app reads; leave them in English.
calendar-fields-data-placeholder = application/ld+json https://schema.org: {"{"}…{"}"}

calendar-fields-nearby = Reminders at a place

# Placeholder. "arrive" (or "depart", "connect", "disconnect") is read by the app; leave it in English.
calendar-fields-nearby-placeholder = arrive: Office <geo:52.52,13.40>

# $what is a field's name, $row what was typed in it.
calendar-fields-invalid = { $what }: "{ $row }" doesn't read. See the example in the empty field.
dav-calendars-find-placeholder = Name or address
dav-calendars-invitations-read = { $n ->
        [0] No new invitations
        [one] { $n } new invitation
       *[other] { $n } new invitations
    }
dav-calendars-unnamed = Unnamed
dav-calendars-book-invitations = Invitations
dav-calendars-check-now = Check now
dav-calendars-invitations-caption = Calendars others on your server shared with you. Accepting adds one to your calendars.
share-invitations-add-comment = Add a comment
share-invitations-no-comment = No comment
share-invitations-comment-placeholder = Comment for the owner
# $length is how many characters it has, $most how many it may have.
share-invitations-comment-too-long = Shorten the comment ({ $length } of { $most }).
share-invitations-accepted = Invitation accepted.
share-invitations-task-list = Task list
# An invitation, or an answer to one, answered or removed elsewhere.
share-invitations-gone = It's no longer on the server.
share-invitations-refused = The server refused: { $error }
share-invitations-answers = Answers to your invitations
# $who was invited to the calendar, task list or address book $name.
share-invitations-answer-accepted = { $who } accepted “{ $name }”
share-invitations-answer-declined = { $who } declined “{ $name }”
share-invitations-answer-removed = Answer removed.
dav-calendars-push = Instant updates
dav-calendars-push-on = Your server tells Picacho when calendars change.
dav-calendars-push-off = Calendars are read when Picacho starts and when you ask.
dav-calendars-manage-delegates = Manage delegates
dav-calendars-delegates = Delegates
dav-calendars-delegates-caption = People who may read or change your calendars, and people whose calendars you manage.
dav-calendars-no-delegates = You have no delegates.
dav-calendars-new-delegates-may = New delegates may:
dav-calendars-already-delegate = Already a delegate
dav-calendars-add-delegate = Add
dav-calendars-delegate-for = Calendars you manage for others
dav-calendars-no-delegators = No one made you their delegate.
calendar-all-day-reminders = All-day events:
calendar-task-reminders = Tasks due at a time:
calendar-task-day-reminders = Tasks due on a day:
calendar-task-when-due = When it's due
calendar-all-day-on-the-day = On the day at 9:00
calendar-all-day-the-day-before = The day before at 9:00
calendar-all-day-a-week-before = A week before at 9:00

calendar-proton-meet = Add a Proton Meet link
calendar-proton-meet-caption = Proton makes a video meeting for this event. Guests get its link.
# A poll that takes busy times: whether yours go with your votes.
calendar-poll-share-busy = Send my busy times
calendar-poll-keep-busy = Don't send them
