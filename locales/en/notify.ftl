# src/display/notify.rs and nearby views.

notify-new-messages = { $count ->
        [1] New message
       *[other] { $count } new messages
    }

notify-a-snoozed-message-is-back-in = A snoozed message is back in the inbox

notify-snoozed-messages-are-back-in-the = { $count } snoozed messages are back in the inbox

notify-back-from-snooze = Back from snooze

notify-scheduled-message-sent = Scheduled message sent

notify-no-reply-yet = No reply yet

notify-a-message-without-a-reply = A message you're waiting on has no reply

notify-messages-without-a-reply = { $count } messages you're waiting on have no reply

notify-to = { $subject } — to { $to }

notify-a-scheduled-message-wasnt-sent = A scheduled message wasn't sent

notify-its-in-drafts = It's in Drafts.

notify-its-in-drafts-2 = { $subject }: { $error } It's in Drafts.

notify-no-subject = (No subject)

notify-upcoming-event = Upcoming event

notify-calendar = Calendar

notify-open = Open

notify-actions = Actions

# Buttons on a new message's notification.
notify-mark-as-read = Mark as Read

notify-archive = Archive

notify-delete = Delete

notify-reply = Reply
notify-join-meeting = Join Meeting

# Buttons on a notification of several new messages.
notify-mark-all-as-read = Mark All as Read

notify-archive-all = Archive All

notify-delete-all = Delete All

notify-the-account-is-gone = The account is gone

# The daily digest's notification title ("Your digest · Yesterday's mail, Sun, Nov 29")
notify-digest-title = Your digest · { $day }

# The digest's notification, where its overview isn't shown (mail hidden
# outside Picacho, or a digest of encrypted mail)
notify-digest-ready = { $count ->
    [one] Your digest of 1 conversation or message is ready.
   *[other] Your digest of { $count } conversations and messages is ready.
}

notify-digest-ready-needs = { $needs ->
    [one] Your digest of { $count } conversations and messages is ready; 1 needs you.
   *[other] Your digest of { $count } conversations and messages is ready; { $needs } need you.
}

notify-outbox-message-sent = Message from the Outbox sent

notify-an-outbox-message-wasnt-sent = A message in the Outbox couldn't be sent

notify-its-in-the-outbox = It's waiting in the Outbox.

notify-its-in-the-outbox-2 = { $subject }: { $error } It's waiting in the Outbox.

notify-picacho-is-locked-with-a-security-key = Picacho is locked with a security key

notify-open-picacho-and-unlock-it = Mail isn't checked until you open Picacho and unlock it with your security key.

notify-keep-in-touch = Keep in touch

notify-keep-in-touch-one = Time to write to { $name }

notify-keep-in-touch-many = { $count } people to get back in touch with

notify-keep-in-touch-someone = Time to write to someone you keep in touch with

notify-contacts = Contacts

notify-dismiss = Dismiss

notify-snooze-minutes = Snooze 10 Minutes
