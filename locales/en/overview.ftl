## The Summary's overview (src/display/overview.rs)

overview-good-morning = Good morning
overview-good-afternoon = Good afternoon
overview-good-evening = Good evening

# The briefing under the greeting: a few sentences, each about one thing.
# The $-arguments in braces become links (their text is the -link
# messages); keep each sentence whole, and leave out what you can't say.

# "3 unread messages"
overview-brief-unread = { $count ->
    [one] One unread message
   *[other] { $count } unread messages
}
# "2 things that need you"
overview-brief-needs = { $count ->
    [one] one thing that needs you
   *[other] { $count } things that need you
}
overview-brief-inbox = { $count ->
    [one] { $unread } is waiting in your inbox.
   *[other] { $unread } are waiting in your inbox.
}
overview-brief-inbox-and-needs = { $count ->
    [one] { $unread } is waiting in your inbox, and the latest digest found { $needs }.
   *[other] { $unread } are waiting in your inbox, and the latest digest found { $needs }.
}
overview-brief-read-but-needs = You're all caught up, though the latest digest found { $needs }.
# $inbox is the link "inbox"
overview-brief-all-read = Everything in your { $inbox } is read.
overview-brief-inbox-word = inbox
overview-brief-all-quiet = You're all caught up. Nothing is waiting on you today.

# "2 replies"
overview-brief-replies = { $count ->
    [one] a reply
   *[other] { $count } replies
}
# "1 is overdue"
overview-brief-overdue = { $count ->
    [one] { $all ->
        [one] it's overdue
       *[other] one is overdue
    }
   *[other] { $count } are overdue
}
overview-brief-waiting = You're waiting on { $replies }.
overview-brief-waiting-overdue = You're waiting on { $replies }, and { $overdue }.

# "Next up is Design review at 11:00 PM."
overview-brief-next-event = Next up is { $event }.
overview-brief-event = { $title } { $when }

# "1 package"
overview-brief-packages = { $count ->
    [one] A package
   *[other] { $count } packages
}
overview-brief-on-the-way = { $count ->
    [one] { $packages } is on its way.
   *[other] { $packages } are on their way.
}
# $when is a day: "today", "tomorrow", "Thursday", "Dec 12"
overview-brief-on-the-way-due = { $count ->
    [one] { $packages } is on its way, due { $when }.
   *[other] { $packages } are on their way, the first due { $when }.
}

# "2 snoozed messages come back, the first at 3:00 PM."
overview-brief-snoozed-link = { $count ->
    [one] A snoozed message
   *[other] { $count } snoozed messages
}
overview-brief-snoozed = { $count ->
    [one] { $snoozed } comes back { $when }.
   *[other] { $snoozed } come back this week, the first { $when }.
}

# "You've spent $54.20 this month, over 3 receipts."
overview-brief-spent = { $count ->
    [one] You've spent { $amount } this month, on one receipt.
   *[other] You've spent { $amount } this month, over { $count } receipts.
}

# "Your trip to New York starts tomorrow." ($when: "today", "tomorrow",
# a weekday or a date, as overview-brief-on-the-way-due has it)
overview-brief-trip-starts = { $trip } starts { $when }.

# "Your trip to New York is under way."
overview-brief-trip-under-way = { $trip } is under way.

# The link in those sentences
overview-brief-trip-to = Your trip to { $place }

overview-brief-next-trip = Your next trip

# When things are: "at 3:00 PM", "tomorrow", "on Thursday"
overview-brief-when-at = at { $time }
overview-brief-when-today = today
overview-brief-when-tomorrow = tomorrow
overview-brief-when-tomorrow-at = tomorrow at { $time }
overview-brief-when-on = on { $date }
overview-brief-when-on-at = on { $date } at { $time }

# Coming Up
overview-coming-up = Coming Up
overview-nothing-scheduled = Nothing on your calendar for the next two weeks.
overview-all-day = All day
overview-tomorrow = Tomorrow
overview-back-soon = Back from snooze
overview-open-calendar = Open Calendar

# Waiting for Replies
overview-waiting-for-replies = Waiting for Replies
overview-waiting-meta = { $count ->
    [one] 1 message
   *[other] { $count } messages
}
overview-waiting-meta-overdue = { $count ->
    [one] 1 message
   *[other] { $count } messages
} · { $overdue } overdue
# "To Alex Morgan · sent 3 days ago"
overview-to-sent = To { $to } · sent { $sent }
overview-overdue-tag = Overdue
# When you'll be reminded: "Remind Tue"
overview-remind = Remind { $when }
overview-more = { $count ->
    [one] 1 more
   *[other] { $count } more
}
overview-open-waiting = Open Waiting For

# Inbox Activity
overview-inbox-activity = Inbox Activity
overview-last-two-weeks = Last 14 days
overview-this-week = { $count ->
    [one] message in the last 7 days
   *[other] messages in the last 7 days
}
# Against the week before: "12% vs last week"
overview-vs-last-week = { $percent }% vs last week
# A bar's tooltip: "Mon, Nov 30: 8 messages"
overview-day-count = { $day }: { $count ->
    [one] 1 message
   *[other] { $count } messages
}
overview-top-senders = Who wrote most
overview-no-mail-lately = No new mail in the last two weeks.
