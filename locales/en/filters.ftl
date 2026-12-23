# src/display/filters.rs and nearby views.

filters-text-to-look-for = Text to look for

filters-header-name = Header name

filters-address-reason-or-label = Address, reason or label

filters-out-of-office = Out of office

filters-im-away-until-monday-and-will = I'm away until Monday and will reply when I'm back.

filters-2026-12-20-optional = 2026-12-20 (optional)

filters-2026-12-31-optional = 2026-12-31 (optional)

filters-type-what-the-filter-looks-for = Type what the filter looks for.

filters-choose-what-the-filter-does = Choose what the filter does.

filters-name-the-header-the-filter-looks = Name the header the filter looks at.

filters-enter-the-address-mail-is-sent = Enter the address mail is sent on to.

filters-write-why-mail-is-refused = Write why mail is refused.

filters-name-the-label = Name the label.

filters-filters-saved-on-the-server = Filters saved on the server

filters-from-the-server = From the server: { $t }

filters-server-administrator = Server administrator: { $t }

filters-this-server-also-offers-this-mailbox = This server also offers this mailbox over JMAP ({ $host }), which syncs faster and gets changes pushed.

filters-switch-to-jmap = Switch to JMAP

filters-made-while-offline-will-reach-the = { $count ->
        [one] One change
       *[other] { $shown } changes
    } made while offline will reach the server with the next connection.

filters-asking-the-server = Asking the server…

filters-asking-the-server-for-its-filters = Asking the server for its filters…

filters-this-server-doesnt-offer-filters-managesieve = This server doesn't offer filters (ManageSieve).

filters-try-again = Try Again

filters-archive = Archive

filters-spam = Spam

filters-trash = Trash

filters-keep-in-the-inbox = keep in the inbox

filters-move-to = move to { $folder }

filters-mark-as-read = mark as read

filters-send-a-copy-to = send a copy to { $to }

filters-send-on-to = send on to { $to }

filters-label = label “{ $l }”

filters-header = Header { $header }

filters-has-picacho-can-show = “{ $other }” has { $n ->
        [one] { $n } filter
       *[other] { $n } filters
    } Picacho can show{ $left_out ->
        [0] {""}
       *[other] , and { $left_out } more it can't
    }.

filters-edit-them-here = Edit Them Here

filters-keep-running = Keep running “{ $other }”

filters-another-apps-filters-are-on-picachos = Another app's filters are on. Picacho's filters can run them first, so both apply.

filters-another-apps-filters-are-on-this = Another app's filters (“{ $other }”) are on. This server can run only one set, so saving Picacho's turns those off.

filters-no-filters-yet-mail-arriving-on = No filters yet. Mail arriving on the server is sorted by them, even while Picacho is closed.

filters-then-stop = Then stop

filters-then-continue = Then continue

filters-remove-filter = @Remove filter

filters-filters = Filters

filters-delete = Delete

filters-star = Star

filters-mark-read = Mark read

filters-label-2 = Label

filters-send-on = Send on

filters-refuse = Refuse

filters-move-to-folder = Move to folder

filters-new-filter-when = New filter: when

filters-make-a-folder-in-the-sidebar = Make a folder in the sidebar first; filters move mail into the account's own folders.

filters-add-filter = Add Filter

filters-vacation-reply = Vacation reply

filters-the-server-answers-mail-to-this = The server answers mail to this account while you're away, once per sender.

filters-the-server-answers-mail-to-this-2 = The server answers mail to this account's addresses while you're away, once per sender in the days chosen below.

filters-subject = Subject

filters-message = Message

filters-answer-each-sender-once-every = Answer each sender once every

filters-day = Day

filters-3-days = 3 days

filters-week = Week

filters-2-weeks = 2 weeks

filters-only-between = Only between

filters-leave-empty-to-answer-from-now = Leave empty to answer from now until you turn it off.

filters-picachos-filters-are-on-for-this = Picacho's filters are on for this account.

filters-save-to-turn-these-filters-on = Save to turn these filters on.

filters-saving = Saving…

filters-save-filters = Save Filters

# A filter, in the list: "From contains “ana@example.com”: move to Work".
# $field: what it looks at; $negate: yes for "doesn't"; $matching: how it
# compares; $text: the text it looks for; $what: what it does.
# What a filter does, in the list of filters
filters-act-star = star

filters-act-delete = delete

# Sends the message back to its sender
filters-act-refuse = refuse

filters-kept-as-they-are = { $n ->
        [one] { $n } filter made elsewhere has more than Picacho's filters can say; it's kept as it is.
       *[other] { $n } filters made elsewhere have more than Picacho's filters can say; they're kept as they are.
    }

filters-test = { $field } { $negate ->
        [yes] { $matching ->
            [contains] doesn't contain
            [is] doesn't equal
            [matches] doesn't match
           *[pattern] doesn't match the pattern
        }
       *[no] { $matching ->
            [contains] contains
            [is] is
            [matches] matches
           *[pattern] matches the pattern
        }
    } “{ $text }”

filters-test-larger = { $negate ->
        [yes] not larger than { $kb } KB
       *[no] larger than { $kb } KB
    }

filters-test-smaller = { $negate ->
        [yes] not smaller than { $kb } KB
       *[no] smaller than { $kb } KB
    }

filters-test-attachment = { $negate ->
        [yes] has no attachments
       *[no] has attachments
    }

filters-rule = { $tests }: { $what }

filters-and = and

filters-or = or

filters-then = then

filters-add-test = Add Test

filters-add-action = Add Action

filters-all-tests = All tests match

filters-any-test = Any test matches

filters-remove-part = Remove “{ $part }”

filters-one-folder-per-filter = A filter can move mail into one folder only

# Sieve's processcalendar (RFC 9671): the server reads invitations in mail
# and changes the person's calendar itself.
filters-add-to-calendar = Add to calendar

# What a filter does, in the list of filters
filters-act-calendar = add invitations to the calendar

# $options: the switches that are on, from the filters-act-calendar-* messages below
filters-act-calendar-with = add invitations to the calendar ({ $options })

filters-act-calendar-updates-only = only events already there

filters-act-calendar-public-events = events without invitations too

filters-act-calendar-delete-cancelled = cancelled events removed

# Switches under Add to calendar
filters-calendar-updates-only = Only update events already there

filters-calendar-public-events = Events without invitations too

filters-calendar-delete-cancelled = Remove cancelled events

filters-calendar-caption = Only for senders you trust: the server changes your calendar without asking.

filters-two-folders = moving mail into two folders

filters-two-redirects = sending mail on to two addresses

filters-these-tests-together = these tests together

filters-any-of-these-tests = any one of these tests

filters-write-filters-as = Write filters as

filters-write-filters-as-caption = Rules are made here. A script is Sieve written by hand, for what rules can't say: variables, notifications, spam scores and the server's other extensions.

filters-mode-rules = Rules

filters-mode-script = Script

filters-script = Script

filters-script-caption = Sieve (RFC 5228). Picacho checks its grammar and the extensions it requires; the server checks the rest when it's checked or saved.

filters-script-placeholder = require "fileinto";

filters-server-extensions = This server's Sieve extensions: { $list }

filters-server-didnt-list-extensions = This server didn't say which Sieve extensions it has.

filters-script-replaces-other = “{ $other }” is on. Saving this script turns it off, unless the script includes it.

filters-start-from = Start from “{ $other }”

filters-check-script = Check Script

filters-checking-script = Checking…

filters-script-checked = The server found no errors in the script.

filters-script-checked-with-warnings = The server found no errors in the script, with warnings: { $warnings }

filters-script-checked-here = Picacho found no errors in the script. This server can't check scripts itself; saving shows what it makes of it.

filters-script-saved-with-warnings = The server saved the script, with warnings: { $warnings }

filters-script-cant-be-read-as-rules = The script can't be read as rules. Switching to rules starts with none.

filters-script-parts-would-be-lost = { $n ->
        [one] One part of the script can't be shown as a rule and will be lost.
       *[other] { $n } parts of the script can't be shown as rules and will be lost.
    }

filters-keep-the-script = Keep the Script

filters-switch-anyway = Switch Anyway

filters-not-made-from-what-was-done-offline = Not done of what was done offline:

filters-dismiss = Dismiss

filters-filters-will-be-saved-on-the-server = Filters will be saved on the server with the next connection

# A JMAP server's own away reply, set by another app, shown beside Picacho's filters.
filters-server-reply = Away reply set on the server
filters-server-reply-on = On.
# $from, $until: days, as 2026-12-24
filters-server-reply-between = On from { $from } until { $until }.
filters-server-reply-until = On until { $until }.
filters-server-reply-subject = Subject: { $subject }
filters-server-reply-edit-here = Edit Here
filters-server-reply-turn-off = Turn Off

# The formatted (HTML) away reply a JMAP server keeps, sent in place of the text.
filters-vacation-formatted = Formatted version
filters-vacation-formatted-caption = Sent instead of the text by mail apps that show formatting. Change the text alone and this is made again from it; empty it to send the text only.
filters-vacation-html-placeholder = <p>I'm away until Monday.</p>

# Filters that look in an address book or list the server keeps (Sieve's extlists, RFC 6134).
# $field: what it looks at (From, To…); $negate: yes for “isn't”
filters-test-address-book = { $negate ->
        [yes] { $field } isn't in the address book
       *[no] { $field } is in the address book
    }

# $list: the list's address, such as tag:example.com,2011-01-01:friends
filters-test-list = { $negate ->
        [yes] { $field } isn't in the list “{ $list }”
       *[no] { $field } is in the list “{ $list }”
    }

filters-address-book-caption = The address book your mail server keeps for this account, which may differ from Picacho's contacts.

# Sieve's notify (RFC 5436): the server mails another address about a message.
filters-notify = Notify

# What a filter does, in the list of filters
filters-act-notify = notify { $to }

# $text: the notification's subject
filters-act-notify-with = notify { $to } with “{ $text }”

filters-notify-subject = Subject (optional)

filters-notify-caption = The server sends this address a short email for each message. Without a subject of its own, it has the message's.

# Beside Send on (Sieve's redirect-dsn, RFC 6009): a choice, on or off
filters-no-failure-notices = No failure notices

filters-no-failure-notices-caption = If mail can't be delivered to this address, nobody is told.

# $action: filters-send-on-to or filters-send-a-copy-to
filters-act-without-failure-notices = { $action }, without failure notices

# A filter's action, on a button
filters-snooze = Snooze

filters-snooze-time = Time, such as 08:00

filters-snooze-caption = Mail waits in Snoozed until this time on one of the days you choose, or on any day if you choose none. With a folder too, it comes back there.

# Lowercase: part of a sentence describing a filter. $time: a time of day, "08:00"
filters-act-snooze = snooze until { $time }

# $days: short weekday names, "Mon, Tue"
filters-act-snooze-days = snooze until { $time } ({ $days })
