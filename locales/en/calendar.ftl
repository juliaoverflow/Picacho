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

calendar-deleted-the-calendar = Deleted the calendar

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

calendar-connecting = Connecting…

calendar-connect = Connect

calendar-calendar-server-jmap = Calendar server (JMAP)

calendar-read-read-again-each-time-picacho = { $how ->
        [jmap] { $user } · Read { $synced }
        [account] { $user }, through your { $email } account · Read { $synced }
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

calendar-every-hour = Hourly

calendar-every-6-hours = Every 6 Hours

calendar-every-day = Daily

calendar-every-week = Weekly

calendar-delete-calendar-title = Delete Calendar?

calendar-delete-calendar-body = “{ $name }” and every event in it are deleted from the calendar server. This can't be undone.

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
