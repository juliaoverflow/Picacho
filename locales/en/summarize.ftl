# src/display/summarize.rs: summaries in the reader, and Settings → Local
# AI → Summaries.

## The reader

# A button: summarize the open message
summarize-summarize = Summarize

# A button: summarize the open message's whole conversation
summarize-catch-me-up = Catch Me Up

summarize-offer = Get a short summary, written on this device.

summarize-working-message = Summarizing this message…

summarize-working-thread = Summarizing this conversation…

summarize-stop = Stop

# The heading above a message's summary
summarize-label-message = Summary

# The heading above a conversation's summary
summarize-label-thread = Conversation summary

# Under a summary: who wrote it ("Qwen3 1.7B", "Apple Foundation Models")
summarize-written-by = Written on this device by { $service }. Summaries can miss or misread things, and repeat what a sender claims: check what matters in the mail itself.

summarize-hide = Hide

summarize-short-message = This message is short enough to read as it is.

summarize-short-thread = This conversation is short enough to read as it is.

summarize-needs-download = Summaries in { $language } need { $model } ({ $size }), downloaded once and run on this device.

summarize-download = Download

summarize-downloading = Downloading { $model }… { $percent }%

summarize-couldnt = Couldn't summarize: { $error }

summarize-try-again = Try Again

summarize-unavailable = Nothing on this device writes summaries in { $language }.

## Settings → Local AI → Summaries

summarize-summaries = Summaries

summarize-summarize-mail = Summarize mail

summarize-summarize-mail-caption = Short summaries of a message, a conversation or the day's mail, in your language, written on this device. Mail never leaves it.

summarize-who = Who summarizes

summarize-checking = Checking…

summarize-ready = { $service } writes your summaries, in { $language }.

summarize-plan-download = Download { $model } to summarize mail in { $language }.

# The services tried, first to last ("Apple Foundation Models, Qwen3 1.7B")
summarize-order = Tried in this order: { $services }.

summarize-local-downloaded = Downloaded · { $size }

summarize-local-not-downloaded = Not downloaded · { $size } download

summarize-local-downloading = Downloading… { $percent }% of { $size }

summarize-delete = Delete

# "Use Qwen3 1.7B first"
summarize-local-first = Use { $model } first

summarize-local-first-caption = Ask it before the system's model, where there is one, once it's downloaded.

summarize-arrivals = Summarize new mail as it arrives

summarize-arrivals-caption = New conversations, and conversations with a new message, are summarized in the background, so their summaries show as soon as you open them. Only with a model already on this device.

summarize-digest = Daily digest

# Settings → Local AI → Summaries: where daily digests are set up
summarize-digest-where = Each inbox's Summary has a Daily digest: a summary of the day's mail, written at the times you set there and kept for a week. All Accounts' Summary has one for every inbox.

summarize-digest-yesterday = Yesterday's mail

summarize-digest-today = Today's mail so far

summarize-digest-add = Add a Time

summarize-digest-remove = Remove

summarize-digest-no-schedule = No times set: no digest is written for this inbox.

# The Daily digest page: the heading over its times
summarize-digest-schedule = When it's written

# A time of every inbox's digest, shown in an account's Summary where All Accounts isn't shown
summarize-digest-every-inbox = (every inbox)

# The Summary's Daily digest widget, before any time is set
summarize-digest-not-set-up = A summary of the day's mail: what needs you, a line per conversation in Primary (VIPs first), purchases, bills and travel, and how many newsletters and promotions came. Mail waiting in the Screener is left out.

# A button in the widget: adds the first time (7:00, of yesterday's mail)
summarize-digest-set-up = Set Up

# The widget before its first digest
summarize-digest-first = The first digest is written at the next time set.

# The widget's footer: when the next digest is written ("Next: Today, 6:00 PM")
summarize-digest-next = Next: { $when }

summarize-digest-next-today = Today, { $time }

summarize-digest-next-tomorrow = Tomorrow, { $time }

# "Sat, Dec 6, 7:00 AM"
summarize-digest-next-on = { $day }, { $time }

# The digest page's heading: the day shown
summarize-digest-named-today = Today

summarize-digest-named-yesterday = Yesterday

# Under the day: how much of it the digest tells of ("Dec 1 · Up to 6:00 PM")
summarize-digest-up-to = Up to { $time }

summarize-digest-so-far = So far

summarize-digest-whole-day = Whole day

# Buttons beside the day: the digest before it, and the one after
summarize-digest-older = Earlier Digest

summarize-digest-newer = Later Digest

# A button: shows when the digest is written and what it holds
summarize-digest-customize = Customize

# The Customize panel
summarize-digest-includes = What it includes

summarize-digest-include-counts = How much other mail came

summarize-digest-length = Conversations in Primary

summarize-digest-notify-title = Notifications

summarize-digest-notify = Notify me when it's written

# Counts under the digest's overview
summarize-digest-stat-needs-you = { $count ->
    [one] 1 needs you
   *[other] { $count } need you
}

summarize-digest-stat-primary = { $count ->
    [one] 1 conversation
   *[other] { $count } conversations
}

summarize-digest-stat-other = { $count ->
    [one] 1 other message
   *[other] { $count } other messages
}

# After Primary's conversations past those shown: opens the inbox
summarize-digest-open-inbox = Open Inbox

# The widget's link to the Daily digest page
summarize-digest-view-more = View more…

# How many of Primary's conversations a digest shows: 5, 10, or every one kept (20)
summarize-digest-length-brief = Brief

summarize-digest-length-standard = Standard

summarize-digest-length-full = Full

summarize-digest-all-inboxes = All inboxes

summarize-digest-removed-inbox = A removed inbox

## The daily digest (src/manage/summarize/digest.rs, src/display/digest.rs)

# "Yesterday's mail · Sun, Nov 29"
summarize-digest-day-whole = { $date }

# "Today so far · Mon, Nov 30"
summarize-digest-day-so-far = { $date }, so far

summarize-digest-needs-you = Needs you

summarize-digest-primary = Primary

summarize-digest-transactions = Purchases and deliveries

summarize-digest-finance = Bank and bills

summarize-digest-travel = Travel

summarize-digest-other = Also

# Primary's conversations past those listed
summarize-digest-more = { $count ->
    [one] And 1 more conversation.
   *[other] And { $count } more conversations.
}

summarize-digest-vip = VIP

# A Needs you item, said as the sender's request ("Ana asks: reply by Friday")
summarize-digest-needs-line = { $sender } asks: { $what }

# A line by template: who and what ("Ana: Plans for the offsite")
summarize-digest-line-mail = { $sender }: { $subject }

# "UPS: Out for delivery · 1 luggage item"
summarize-digest-line-parcel = { $sender }: { $status } · { $parcel }

# "Corner Bakery: $12.40 receipt"
summarize-digest-line-receipt = { $merchant }: { $amount } receipt

summarize-digest-line-refund = { $merchant }: { $amount } refund

summarize-digest-overview-empty = Nothing new came to your inbox.

summarize-digest-overview-template = { $conversations ->
    [one] 1 conversation
   *[other] { $conversations } conversations
} in Primary, { $needs ->
    [0] none waiting on you
    [one] 1 waiting on you
   *[other] { $needs } waiting on you
}, and { $others ->
    [one] 1 other message.
   *[other] { $others } other messages.
}

summarize-digest-no-inbox = That inbox is no longer here.

summarize-digest-busy = This digest is being written already.

summarize-digest-none = No digest yet. One is written at the times above, or now with Write One Now.

summarize-digest-none-unscheduled = No digest yet. Add a time above to have one written every day, or write one now with Write One Now.

summarize-digest-off = Turn on Summaries in Settings → Local AI to have a digest written every day.

# A button: writes today's digest so far now
summarize-digest-build-now = Write One Now

# A button: writes the shown digest again (where a model's lines were left out for lack of time)
summarize-digest-rebuild = Write It Again

summarize-digest-writing = Writing the digest…

summarize-digest-partial = Some lines are templates: there wasn't time to write them all. Write it again to finish them.

summarize-digest-memory-only = This digest held encrypted mail, so it was kept only while Picacho ran. Write it again to see it.

summarize-digest-encrypted = Holds encrypted mail: kept in memory only, never on disk.

# Under the digest: who wrote it
summarize-digest-written-by = Lines and overview written on this device by { $service }. Each line opens its conversation. Summaries can miss or misread things, and repeat what a sender claims.

summarize-digest-templates = Written from what Picacho already found in your mail. Each line opens its conversation.

summarize-digest-couldnt = Couldn't write the digest: { $error }

summarize-deleted-model = Deleted { $model }

# In the confirmation before the summary model is deleted
summarize-delete-sheet-note = Summaries go on with the system's model where there is one; otherwise they ask to download this one again.
