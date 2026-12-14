# src/display/storage.rs: Settings → Storage, what mail takes on its servers and on this device, and what to clean up first (src/manage/storage.rs); Strip and Detach for Local Folders' messages (src/display/local_folders.rs, src/manage/local_folders.rs).

storage-title = Storage

storage-caption = What your mail takes on its servers and on this device, and what to clean up first. Strip takes attachments out of a message, on its server too, leaving a short note in each one's place; Detach saves them to a file first.

storage-refresh = Refresh

storage-measuring = Measuring…

# $when is a date and time.
storage-measured = Measured { $when }

storage-couldnt-measure = Couldn't measure storage: { $e }

storage-mailboxes = Mailboxes

# What an account's mail takes as this device knows it (the servers' sizes, whether or not each message was downloaded). $shown is $count written out.
storage-account-here = { $count ->
        [one] { $shown } message here, { $size }
       *[other] { $shown } messages here, { $size }
    }

storage-account-attachments = { $size } in messages with attachments

# RFC 9208's DELETED-STORAGE: deleted mail the server keeps until it's expunged.
storage-deleted-storage = { $size } of it is deleted mail the server still keeps.

# RFC 9208's STATUS DELETED, where the server doesn't say their size.
storage-deleted-messages = { $count ->
        [one] { $shown } message on the server is marked deleted.
       *[other] { $shown } messages on the server are marked deleted.
    }

# A server's largest mailboxes and their sizes, as "Inbox 1.2 GB · Archive 800 MB".
storage-server-folders = On the server: { $folders }

storage-show-for = Show the lists for

storage-all-accounts = All Accounts

storage-on-this-device = On This Device

storage-device-total = Picacho takes { $size } on this device

storage-database = Mail database

# $size is what downloaded messages take inside the database.
storage-database-caption = Lists, text and settings, with { $size } of downloaded messages.

# Follows storage-database-caption where the database has free space.
storage-database-free = { $size } of it is free space that can be given back.

# Follows storage-database-caption where the database gives free space back only as Picacho quits (an older database).
storage-database-free-on-quit = { $size } of it is free space, given back when Picacho quits.

storage-give-back = Give Back Free Space

storage-giving-back = Giving Back…

storage-space-given-back = The mail database is { $size } smaller.

storage-nothing-to-give-back = There was no free space to give back yet. It's given back when Picacho quits.

storage-maildir = Maildir storage

storage-maildir-caption = Downloaded messages kept as files, as Backup & Sync's Maildir storage keeps them.

storage-local-folders-caption = Mail kept on this device apart from any account.

storage-models-caption = Models for sign-in codes, dates, categories and summaries.

storage-translation-models = Translation models

storage-translation-models-caption = Envoy Translate's languages, for translating mail on this device.

storage-opened = Opened attachments

storage-opened-caption = Copies made to open attachments in other apps, made again when needed.

storage-clear = Clear

storage-clearing = Clearing…

storage-opened-cleared = Cleared { $size } of opened attachments' copies.

storage-partials = Unfinished downloads

storage-partials-caption = Parts of large messages still downloading. They're removed a week after they stop.

storage-manage = Manage

storage-open = Open

# A folder's size where it held too many files to count them all.
storage-at-least = at least { $size }

storage-top-senders = Top Senders

storage-senders-caption = Whose mail takes the most room, as the servers measure it.

storage-unknown-sender = No sender

# $shown is $count written out.
storage-messages = { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

storage-show-mail = Show Mail

storage-largest-messages = Largest Messages

storage-largest-attachments = Largest Attachments

storage-strip-caption = Strip and Detach ask first. A message is rewritten without its attachments and put back where it was, with its marks and date, before the original goes.

storage-largest-local = Largest in Local Folders

storage-nothing-here = Nothing here yet.

storage-strip = Strip

storage-detach = Detach…

# Asked before detaching attachments from a message in Local Folders.
storage-local-detach-body = { $names } will be saved where you choose next, then removed from this message's file. A note in the message will say where each was saved. This can't be undone. If the message is signed, its signature is removed too.

# Asked before deleting attachments from a message in Local Folders.
storage-local-delete-body = { $names } will be removed from this message's file for good, leaving a short note in place of each. This can't be undone, so save anything you want to keep first. If the message is signed, its signature is removed too.

storage-local-changed = The message's file changed while its attachments were being removed, so nothing was removed. Try again.
