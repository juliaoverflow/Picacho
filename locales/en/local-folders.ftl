# src/manage/local_folders.rs and src/display/local_folders.rs: Local
# Folders, mail kept on this computer apart from any account.

## Checking names and places

local-folders-enter-a-name = Enter a folder name.

local-folders-name-too-long = A folder name can be at most { $max } bytes long.

local-folders-name-characters = A folder name can't contain / \ : * ? " < > | or control characters.

local-folders-name-dots = A folder name can't start or end with a dot.

local-folders-name-reserved = “{ $name }” is a name this computer keeps for itself; choose another.

local-folders-too-deep = Folders can be nested at most { $max } deep.

local-folders-folder-exists = There's already a folder called “{ $name }” here.

local-folders-folder-missing = The local folder { $path } isn't there anymore.

local-folders-cant-move-into-itself = A folder can't be moved into itself or one of its own folders.

local-folders-already-there = These messages are already in this folder.

local-folders-cant-remove-from-mailbox = Mail can be archived from this mailbox, but not removed from the server: its messages are kept in other folders.

local-folders-message-missing = This message isn't in its local folder anymore.

local-folders-message-too-large = This message is too large to open.

local-folders-couldnt-write = Couldn't write to { $path }.

local-folders-couldnt-delete = Couldn't delete { $path }.

## Where the folders are kept

local-folders-location-unavailable = Local Folders' location, { $path }, isn't available. Connect its disk, or choose another location.

local-folders-location-not-absolute = Choose a folder by its full path.

local-folders-location-not-a-folder = That isn't a folder.

local-folders-location-overlaps = Local Folders can't be kept there: choose a folder outside Picacho's data, and not a whole disk.

local-folders-location-not-empty = Choose an empty folder, or one that holds only Maildir folders: Local Folders treats every folder in it as mail.

## Kept in sync by another app (mbsync, isync, offlineimap)

local-folders-synced = Kept in Sync by Another App (mbsync, offlineimap)

local-folders-synced-on = Local Folders' files stay plain for the app that syncs them, and changes it makes show here as they happen.

local-folders-synced-off = Local Folders' files are encrypted again while Picacho's data is.

local-folders-synced-needs-location = Only a location you chose can be kept in sync by another app.

local-folders-layout-nested = Folders Inside Folders (mbsync “Verbatim”)

local-folders-layout-maildir-plus = Maildir++: Inbox at the Top, .Folder.Subfolder

local-folders-layout-flat = Flat: Folder.Subfolder (offlineimap)

local-folders-name-dots-flat = Folder names can't hold a dot here: this location separates folders with dots.

local-folders-inbox-is-the-root = In a Maildir++ location the inbox is the location itself: it has no folders inside it, and no other folder may be called INBOX.

local-folders-synced-zero-access = This message's own encryption can't be kept in a folder another app syncs: it would reach that app's server readable.

## The page

local-folders-title = Local Folders

local-folders-more = More

local-folders-search = Search senders, recipients and subjects

local-folders-folder-name = Folder name

local-folders-new-folder = New Local Folder…

local-folders-new-folder-inside = New Folder Inside…

local-folders-move-folder = Move Folder To…

local-folders-to-the-top = To the Top

local-folders-show-in-files = Show in File Manager

local-folders-change-location = Change Location…

local-folders-default-location = Keep in Picacho's Data Folder

local-folders-choose = Choose

local-folders-location-set = Local Folders are now kept in { $path }.

local-folders-none = No local folders yet. Make one to keep mail on this computer, apart from any account.

local-folders-intro = Choose a folder. Mail kept here belongs to no account: archive a mailbox here from its menu, or copy messages here from theirs.

local-folders-all-folders = All Folders

local-folders-folder-actions = Folder Actions

local-folders-message-actions = Message Actions

local-folders-close-preview = Close Preview

local-folders-count = { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

local-folders-picked = { $count ->
        [one] { $shown } picked
       *[other] { $shown } picked
    }

local-folders-none-match = No messages match the search.

local-folders-folder-empty = This folder is empty.

local-folders-unknown-sender = Unknown sender

local-folders-from = From

local-folders-to = To

local-folders-cc = Cc

local-folders-date = Date

local-folders-move = Move To…

local-folders-restore = Move to Account…

local-folders-stop = Stop

local-folders-stopped = stopped before the rest

local-folders-busy = Wait until this is done: { $job }

local-folders-save-file = Save as File…

local-folders-saved-file = Saved { $path }

## Menus

local-folders-copy-to-local = { $count ->
        [one] Copy to Local Folder…
       *[other] Copy to Local Folder…
    }

local-folders-move-to-local = { $count ->
        [one] Move to Local Folder…
       *[other] Move to Local Folder…
    }

local-folders-move-to-folder = { $count ->
        [one] Move to Folder…
       *[other] Move Picked to Folder…
    }

local-folders-copy-to-folder = { $count ->
        [one] Copy to Folder…
       *[other] Copy Picked to Folder…
    }

local-folders-copy-to-account = { $count ->
        [one] Copy to Account…
       *[other] Copy Picked to Account…
    }

local-folders-move-to-account = { $count ->
        [one] Move to Account…
       *[other] Move Picked to Account…
    }

local-folders-archive-mailbox = Archive to Local Folders…

local-folders-new-named = New folder { $folder }

## Dialogs

local-folders-new-folder-title = New Local Folder

local-folders-rename-title = Rename Local Folder

local-folders-create = Create

local-folders-new-at-top = A folder at the top of Local Folders.

local-folders-new-inside = A folder inside { $folder }.

local-folders-new-for-messages = { $count ->
        [one] A folder for this message, at the top of Local Folders.
       *[other] A folder for these { $shown } messages, at the top of Local Folders.
    }

local-folders-rename-caption = A new name for { $folder }.

local-folders-delete-folder-body = { $count ->
        [one] { $folder }, its { $shown } message and the folders inside it are deleted from this computer for good.
       *[other] { $folder }, its { $shown } messages and the folders inside it are deleted from this computer for good.
    }

local-folders-delete-body = { $count ->
        [one] This message is deleted from this computer for good. It's kept nowhere else unless you copied it.
       *[other] These { $shown } messages are deleted from this computer for good. They're kept nowhere else unless you copied them.
    }

local-folders-move-title = Move to Local Folder

local-folders-move-body = { $count ->
        [one] This message is saved in { $folder } on this computer, then deleted from its server (on Gmail, moved to Trash).
       *[other] These { $shown } messages are saved in { $folder } on this computer, then deleted from their servers (on Gmail, moved to Trash).
    }

local-folders-move-confirm = Move

local-folders-archive-title = Archive to Local Folders

local-folders-archive-intro = Saves { $mailbox } of { $account } on this computer, each message exactly as it was delivered, in a local folder that belongs to no account.

local-folders-into = Into

local-folders-which = Messages

local-folders-all-mail = All

local-folders-older-than = { $days ->
        [30] Older than a month
        [90] Older than 3 months
        [365] Older than a year
        [730] Older than 2 years
       *[other] Older than { $days } days
    }

local-folders-remove-from-server = Remove from the server

local-folders-remove-caption = Each message is deleted from the server once it's saved here (on Gmail, moved to Trash). Messages already in the folder count as saved.

local-folders-archive-whole = The whole mailbox is listed on the server first, so mail not downloaded to this computer yet is archived too.

local-folders-archive = Archive

local-folders-archive-and-remove = Archive and Remove

## Progress and results

local-folders-copying = { $count ->
        [one] Copying { $shown } message to { $place }…
       *[other] Copying { $shown } messages to { $place }…
    }

local-folders-moving = { $count ->
        [one] Moving { $shown } message to { $place }…
       *[other] Moving { $shown } messages to { $place }…
    }

local-folders-archiving = Archiving to { $place }…

local-folders-archiving-removing = Archiving to { $place } and removing from the server…

local-folders-importing = Importing into { $place }…

local-folders-restoring = { $count ->
        [one] Moving { $shown } message to { $place }…
       *[other] Moving { $shown } messages to { $place }…
    }

local-folders-copied-to = { $count ->
        [one] Copied { $shown } message to { $place }
       *[other] Copied { $shown } messages to { $place }
    }

local-folders-moved-to = { $count ->
        [one] Moved { $shown } message to { $place }
       *[other] Moved { $shown } messages to { $place }
    }

local-folders-restored-to = { $count ->
        [one] Added { $shown } message to { $place }
       *[other] Added { $shown } messages to { $place }
    }

local-folders-imported-into = { $count ->
        [one] Imported { $shown } message into { $place }
       *[other] Imported { $shown } messages into { $place }
    }

local-folders-exported = { $count ->
        [one] Exported { $shown } message
       *[other] Exported { $shown } messages
    }

local-folders-already-kept = { $count ->
        [one] { $shown } was there already
       *[other] { $shown } were there already
    }

local-folders-deleted = { $count ->
        [one] Deleted { $shown } message
       *[other] Deleted { $shown } messages
    }

local-folders-deleted-folder = { $count ->
        [one] Deleted { $folder } and { $shown } message
       *[other] Deleted { $folder } and { $shown } messages
    }

## Encryption

local-folders-key-missing = Local Folders' key isn't in this computer's keychain, so its encrypted messages can't be opened.

local-folders-key-not-saved = Couldn't keep Local Folders' key in the keychain, so nothing was encrypted.

local-folders-other-key = This message was encrypted on another computer or profile, with a key this one doesn't have.

local-folders-converting = Bringing Local Folders to the database's encryption…

local-folders-converted = Local Folders now follow the database's encryption.

## Trash

local-folders-trash-stays = Local Folders' Trash can't be renamed, moved or deleted; empty it instead.

local-folders-empty-trash-body = Everything in Local Folders' Trash is deleted from this computer for good.

local-folders-emptied = { $count ->
        [one] Emptied the Trash: { $shown } message deleted
       *[other] Emptied the Trash: { $shown } messages deleted
    }

local-folders-to-trash-menu = { $count ->
        [one] Move to Trash
       *[other] Move Picked to Trash
    }

local-folders-to-trash = { $count ->
        [one] Moved { $shown } message to the Trash
       *[other] Moved { $shown } messages to the Trash
    }

local-folders-folder-to-trash-menu = Move Folder to Trash

local-folders-delete-folder-for-good = Delete Folder Permanently…

local-folders-folder-to-trash = { $count ->
        [one] Moved { $folder } and its { $shown } message to the Trash
       *[other] Moved { $folder } and its { $shown } messages to the Trash
    }

## Archiving from the server

local-folders-unlisted = { $count ->
        [one] { $shown } message on the server couldn't be listed and was left there
       *[other] { $shown } messages on the server couldn't be listed and were left there
    }

local-folders-offline = the server couldn't be reached, so only mail on this computer was archived

## The preview

local-folders-show-html = Show Formatting

local-folders-plain-text = Plain Text

local-folders-load-remote = Load Remote Content

local-folders-save-attachment = Save { $name }
