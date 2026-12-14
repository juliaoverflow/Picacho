# Backups (manage/backup.rs), importing from other mail apps
# (manage/importers), cross-device settings sync (manage/settings_sync.rs),
# Maildir storage (manage/maildir.rs), and Settings → Backup & Sync
# (display/migration.rs).

manage-backup-exported = Backed up { $accounts ->
        [one] 1 account
       *[other] { $accounts } accounts
    } and { $settings ->
        [one] 1 setting
       *[other] { $settings } settings
    }.
manage-backup-imported = Restored { $accounts ->
        [one] 1 account
       *[other] { $accounts } accounts
    } and { $settings ->
        [one] 1 setting
       *[other] { $settings } settings
    }.
manage-backup-with-credentials = { $count ->
        [one] 1 password or key went with them.
       *[other] { $count } passwords and keys went with them.
    }
manage-backup-accounts-kept = { $count ->
        [one] 1 account was here already and was left as it was.
       *[other] { $count } accounts were here already and were left as they were.
    }
manage-backup-damaged = This backup is damaged, or isn’t complete.
manage-backup-unsealed-credentials = This backup holds passwords and keys without a passphrase protecting them, which Picacho never writes; it wasn't read.
manage-backup-credentials-need-passphrase = A backup with passwords in it needs a passphrase.
manage-backup-passphrase-too-short = The passphrase needs at least { $min } characters.
manage-backup-couldnt-seal = Couldn’t encrypt the backup.
manage-backup-too-large = This file is too large to be a Picacho backup.
manage-backup-not-one = This isn’t a Picacho backup.
manage-backup-newer-version = This backup was made by a newer Picacho ({ $version }). Update Picacho to restore it.
manage-backup-needs-passphrase = This backup is encrypted. Type its passphrase.
manage-backup-wrong-passphrase = That passphrase doesn’t open this backup.

manage-importers-files = Mail files
manage-importers-ost-unsupported = Outlook’s offline files (.ost) can’t be read. Export the mail to a PST file from Outlook (File › Open & Export › Import/Export), then import that.
manage-importers-nothing-found = No mail, accounts, address books or calendars were found in { $path }.
manage-importers-no-folder = The folder for imported mail couldn’t be made on the server.
manage-importers-imported-mail = Imported { $count ->
        [one] 1 message
       *[other] { $count } messages
    } from { $mailboxes ->
        [one] 1 mailbox
       *[other] { $mailboxes } mailboxes
    }.
manage-importers-skipped = { $count ->
        [one] 1 message was left out.
       *[other] { $count } messages were left out.
    }
manage-importers-failed = Some couldn’t be imported: { $error }
manage-importers-in-local-folders = They’re in Local Folders, in “{ $folder }”.
manage-importers-already = { $count ->
        [one] 1 message was there already and wasn’t imported again.
       *[other] { $count } messages were there already and weren’t imported again.
    }
manage-importers-marked-deleted = { $count ->
        [one] 1 message marked deleted in the other app was kept.
       *[other] { $count } messages marked deleted in the other app were kept.
    }
manage-importers-personal-address-book = Personal Address Book
manage-importers-collected-addresses = Collected Addresses
manage-importers-apple-full-disk-access = Apple Mail’s folder couldn’t be read. To import from it, allow Picacho Full Disk Access in System Settings › Privacy & Security, then look again.
manage-importers-on-my-mac = On My Mac
manage-importers-apple-account = Account { $n }
manage-importers-apple-contacts = Contacts
manage-importers-pst-unreadable = This file couldn’t be read as an Outlook Data File (PST): { $error }
manage-importers-pst-folder-gone = That folder isn’t in the Outlook Data File any more.
manage-importers-archive-unreadable = This archive couldn’t be read: { $error }
manage-importers-archive-encrypted = This archive is encrypted with a password, which Picacho can’t open. Unpack it with the password first, then choose the folder it made.
manage-importers-archive-entry-gone = That file isn’t in the archive any more.
manage-importers-archive-entry-too-large = A file in the archive is too large to import.
manage-importers-olm-unreadable = This file couldn’t be read as an Outlook for Mac archive (.olm): { $error }
manage-importers-olm-on-my-computer = On My Computer
manage-importers-evolution-on-this-computer = On This Computer
manage-importers-evolution-personal = Personal
manage-importers-evolution-old-address-book = Evolution’s address books are from a version older than 3.8, whose files can’t be read. Export them as vCard files from Evolution (File › Save Address Book as vCard), then import those in Contacts.
manage-importers-kmail-local-folders = Local Folders
manage-importers-kmail-akonadi = KMail keeps IMAP accounts’ mail in Akonadi’s database, which isn’t read: it comes back from the server once the account is set up here.
manage-importers-takeout-gmail = Gmail
manage-importers-takeout-tasks = Tasks
manage-importers-takeout-unreadable = This Google Takeout mailbox couldn’t be read: { $error }
manage-importers-thunderbird-calendar = Calendar
manage-importers-thunderbird-calendar-old = This Thunderbird calendar is from a version older than Thunderbird 3, whose calendars can’t be read. Open it in a newer Thunderbird first, or export it as an .ics file and import that in the calendar.
manage-importers-thunderbird-keys-unreadable = Thunderbird’s OpenPGP keys couldn’t be read.
manage-importers-thunderbird-primary-password = Thunderbird’s keys are protected with its Primary Password. Type it, then import the keys again.
manage-importers-imported-calendars = Imported { $events ->
        [one] 1 event
       *[other] { $events } events
    } and { $tasks ->
        [one] 1 task
       *[other] { $tasks } tasks
    }.
manage-importers-calendar-already = { $count ->
        [one] 1 was in the calendar already and was left as it was.
       *[other] { $count } were in the calendar already and were left as they were.
    }
manage-importers-calendar-left-out = { $count ->
        [one] 1 item couldn’t be read and was left out.
       *[other] { $count } items couldn’t be read and were left out.
    }
manage-importers-calendar-failed = { $count ->
        [one] The calendar didn’t take 1 item.
       *[other] The calendar didn’t take { $count } items.
    }
manage-importers-imported-rules = { $count ->
        [one] Added 1 rule.
       *[other] Added { $count } rules.
    }
manage-importers-rules-already = { $count ->
        [one] 1 was there already.
       *[other] { $count } were there already.
    }
manage-importers-rules-waiting = { $count ->
        [one] 1 is for an account that isn’t set up yet: set it up, then import the filters again.
       *[other] { $count } are for accounts that aren’t set up yet: set them up, then import the filters again.
    }
manage-importers-rules-left-out = { $count ->
        [one] 1 filter tests or does what rules can’t, and was left out.
       *[other] { $count } filters test or do what rules can’t, and were left out.
    }

manage-settings-sync-no-account = That account isn’t in Picacho any more.
manage-settings-sync-account-cant = Settings can’t be kept on { $email }’s server: choose an account that isn’t POP3.
manage-settings-sync-choose-account-first = Choose the account settings are synced through first.
manage-settings-sync-needs-passphrase = Synced settings are encrypted. Enter the sync passphrase you set on your other computer to sync them here.
manage-settings-sync-wrong-passphrase = Synced settings are encrypted with another passphrase: it may have been changed on another computer. Enter it here to go on syncing.
manage-settings-sync-damaged = Synced settings on the server couldn’t be decrypted: they were changed there. Nothing was taken or written over.
manage-settings-sync-passphrase-too-short = The sync passphrase needs at least { $min } characters.
manage-settings-sync-passphrase-too-long = That sync passphrase is too long.
manage-settings-sync-couldnt-seal = Synced settings couldn’t be encrypted.
manage-shared-list-too-long = What Picacho keeps on the server is too long to read.
manage-shared-list-unreadable = What Picacho keeps on the server couldn’t be read; it may be from a newer version of Picacho.
manage-shared-remove-old-notes = remove notes it no longer needs

manage-maildir-bad-reference = A saved message names a file outside Picacho’s Maildir folder.
manage-maildir-file-missing = The message file { $path } is missing.
manage-maildir-couldnt-write = Couldn’t write a message file in { $path }.
manage-maildir-not-while-encrypted = Maildir storage keeps messages as readable files, so it isn’t available while the database is encrypted.

migration-profiles = Profiles
migration-profiles-caption = Each profile keeps its own accounts, settings and mail on this computer, and opens as a Picacho of its own. Picacho can also be started with a profile’s name: picacho --profile Work.
migration-profile-name = Profile name
migration-profile-made = Made the profile “{ $name }”.
migration-profile-opening = Opening “{ $name }”…
migration-profile-is-this-one = This is the profile open now. Open another profile to remove this one.
migration-this-profile = { $name } (this one)
migration-open = Open
migration-save-name = Save Name
migration-add-existing = Add a Folder…
migration-cancel = Cancel
migration-ask-caption = Shows the Profile Manager before Picacho opens. Starting Picacho with -P shows it once.

migration-backup = Backup
migration-backup-caption = A backup holds your settings, rules, signatures, contacts and calendars kept here, and your accounts, so another computer or profile can start where this one is. Mail isn’t in it: it comes back from your servers.
migration-passphrase = Passphrase
migration-passphrase-caption = Encrypts the backup. Needed to restore it, so keep it safe.
migration-include-credentials = Include passwords and keys
migration-include-credentials-caption = Your accounts’ passwords and sign-ins, OpenPGP and S/MIME keys, and calendar and address book passwords, so nothing needs signing in again. Needs a passphrase.
migration-export = Back Up…
migration-restore = Restore…
migration-restore-from = Restore { $name }
migration-restore-caption = Accounts already here are kept as they are; the backup’s settings replace these.
migration-restore-settings = Settings, rules and lists
migration-restore-accounts = Accounts
migration-restore-credentials = Passwords and keys
migration-restore-now = Restore
migration-working = Working…

migration-other-apps = Import from Another App
migration-other-apps-caption = Brings in accounts, mail kept on this computer, address books, calendars and tasks from Thunderbird, Apple Mail, Outlook (PST files), Outlook for Mac (.olm archives), Evolution and KMail, mail, contacts, calendars and tasks from a Google Takeout download, and Thunderbird’s, Evolution’s and KMail’s filters and Thunderbird’s OpenPGP keys. Nothing in the other app is changed.
migration-scan = Look for Mail Apps
migration-looking = Looking…
migration-choose = Choose a Folder or File…
migration-nothing-found = No Thunderbird, Apple Mail, Outlook, Evolution or KMail profiles were found. Choose a profile folder, a PST or .olm file, a Google Takeout download or mail files to import from instead.
migration-set-up = Set Up…
migration-account-added = Added
migration-mailboxes = Mailboxes kept on this computer
migration-mailboxes-caption = Each goes into the folder of the same name on the server (Inbox, Sent, Trash and the like into their own), the rest inside “Imported”.
migration-mailboxes-local-caption = Each goes into a folder of the same name inside “Imported” in Local Folders, kept in the same tree as in the other app.
migration-messages = { $count ->
        [one] 1 message
       *[other] { $count } messages
    }
migration-size = { $size } MB
migration-toggle-all = Select All or None
migration-into = Into
migration-into-caption = Where the imported mail is kept: an account’s server, or Local Folders on this computer, which belong to no account.
migration-into-local-folders = Local Folders
migration-import-mail = Import Mail
migration-importing = Importing mailbox { $at } of { $total }…
migration-stop = Stop
migration-choose-account = Choose an account or Local Folders to import the mail into.
migration-choose-mailboxes = Choose at least one mailbox to import.
migration-contacts = { $count ->
        [one] 1 contact
       *[other] { $count } contacts
    }
migration-import-contacts = Import Contacts
migration-contacts-imported = { $count ->
        [one] Imported 1 contact.
       *[other] Imported { $count } contacts.
    }
migration-calendars = { $events ->
        [one] 1 event
       *[other] { $events } events
    } and { $tasks ->
        [one] 1 task
       *[other] { $tasks } tasks
    }
migration-where-new-ones-go = Where new ones go
migration-events-into = Events into
migration-events-into-caption = The calendar the events go to. An event already there is replaced, so importing again adds nothing twice; nobody is sent invitations.
migration-tasks-into = Tasks into
migration-tasks-into-caption = The task list the tasks go to; done ones go to Completed.
migration-import-calendars = Import Calendars
migration-importing-calendar = Importing calendar { $at } of { $total }…
migration-rules = { $count ->
        [one] 1 filter as a rule
       *[other] { $count } filters as rules
    }
migration-import-rules = Import Filters
migration-keys = OpenPGP keys: { $own ->
        [one] 1 of yours
       *[other] { $own } of yours
    } and { $others ->
        [one] 1 of other people’s
       *[other] { $others } of other people’s
    }
migration-keys-caption = Your keys and the keys of people you write to. Keys Thunderbird accepted are trusted; others are kept as unverified.
migration-keys-caption-protected = Your keys are opened with the passphrase Thunderbird keeps for them. If Thunderbird asks for a Primary Password, or a key has a passphrase of its own, type it here.
migration-key-password = Primary Password or passphrase
migration-import-keys = Import Keys
migration-keys-imported = Imported { $own ->
        [one] 1 of your keys
       *[other] { $own } of your keys
    } and { $others ->
        [one] 1 key of other people’s
       *[other] { $others } keys of other people’s
    }.
migration-keys-undecided = { $count ->
        [one] 1 wasn’t accepted in Thunderbird yet and is kept as unverified.
       *[other] { $count } weren’t accepted in Thunderbird yet and are kept as unverified.
    }
migration-keys-rejected = { $count ->
        [one] 1 key rejected in Thunderbird was left out.
       *[other] { $count } keys rejected in Thunderbird were left out.
    }
migration-keys-need-primary-password = { $count ->
        [one] 1 of your keys needs Thunderbird’s Primary Password: type it, then import again.
       *[other] { $count } of your keys need Thunderbird’s Primary Password: type it, then import again.
    }
migration-keys-locked = { $count ->
        [one] 1 of your keys has a passphrase of its own: type it, then import again.
       *[other] { $count } of your keys have passphrases of their own: type them one at a time, importing again after each.
    }
migration-keys-unreadable = { $count ->
        [one] 1 key couldn’t be read.
       *[other] { $count } keys couldn’t be read.
    }

migration-settings-sync = Settings Sync
migration-sync-caption = Keeps Picacho’s settings the same on each of your computers, through one of your accounts: they’re kept privately on its server, where only your Picacho reads them.
migration-sync-through = Sync settings through
migration-sync-through-caption = Choose the same account on each computer.
migration-sync-off-choice = Off
migration-sync-appearance = Appearance
migration-sync-appearance-caption = Light or dark, the theme and accent, motion and contrast, toolbars and text size.
migration-sync-reading = Reading & Privacy
migration-sync-reading-caption = Language, sorting, link cleaning and warnings, senders’ logos, trusted sites, reading defaults and print options.
migration-sync-organizing = Rules & Inbox Control
migration-sync-organizing-caption = Rules, blocked senders, saved searches, VIPs, the Screener, inbox categories and Keep in Touch.
migration-sync-last = Last synced { $when }
migration-sync-not-yet = Not synced yet
migration-sync-now = Sync Now
migration-sync-on = Settings sync is on.
migration-sync-off = Settings sync is off.
migration-synced = Settings synced.
migration-sync-encryption = Encryption
migration-sync-encryption-off-caption = Set a passphrase to encrypt synced settings on this computer before they reach the server. Then workspaces, folder cleanup rules, what Local AI learned and the junk filter can be synced too. Use the same passphrase on each computer: it can’t be recovered.
migration-sync-encryption-on-caption = Synced settings are encrypted with your passphrase on this computer: the server keeps only what it can’t read. Use the same passphrase on each computer.
migration-sync-passphrase = Sync passphrase
migration-sync-encrypt = Encrypt
migration-sync-change-passphrase = Change Passphrase
migration-sync-turn-off-encryption = Turn Off Encryption
migration-sync-encrypted = Settings sync is encrypted.
migration-sync-passphrase-changed = The sync passphrase is changed. Enter the new one on your other computers.
migration-sync-unencrypted = Settings sync is no longer encrypted on this computer.
migration-sync-workspaces = Workspaces
migration-sync-workspaces-caption = Workspaces, their accounts (by address), calendars, notifications and schedules.
migration-sync-cleanup = Cleanup Rules
migration-sync-cleanup-caption = Folder cleanup rules, emptying Trash and Spam on closing, and archiving by date.
migration-sync-local-ai = Local AI Learning
migration-sync-local-ai-caption = How you sorted mail into inbox categories, and the suggested replies you chose or turned away.
migration-sync-junk = Junk Filter
migration-sync-junk-caption = The junk filter’s settings, and the mail you marked as junk or not: each computer learns from its own copy.
migration-sync-notebooks = Notebooks
migration-sync-notebooks-caption = The notebooks on this computer and their notes, the newest first, as many as fit (2 MB compressed). Notebooks on CalDAV servers have their server.
migration-sync-notebooks-left-out = { $count ->
        [one] The notebooks on this computer and their notes. 1 older note doesn’t fit (2 MB compressed) and stays on this computer.
       *[other] The notebooks on this computer and their notes. { $count } older notes don’t fit (2 MB compressed) and stay on this computer.
    }

migration-storage = Storage
migration-maildir = Keep downloaded mail as Maildir files
migration-maildir-caption = Each message is kept as a file in a Maildir folder, which mutt, notmuch and backup tools read, rather than inside Picacho’s database. Picacho’s search and lists work the same.
migration-maildir-on = Downloaded mail is now kept as Maildir files.
migration-maildir-off = Downloaded mail is now kept in the database.
migration-maildir-moving-out = Moving { $count ->
        [one] 1 message
       *[other] { $count } messages
    } into Maildir files…
migration-maildir-moving-in = Moving { $count ->
        [one] 1 message
       *[other] { $count } messages
    } back into the database…
migration-maildir-kept = { $count ->
        [one] 1 message is kept as a Maildir file.
       *[other] { $count } messages are kept as Maildir files.
    }
migration-maildir-in-database = Downloaded mail is kept in Picacho’s database.
migration-show-folder = Show Folder
migration-restore-or-import = Restore a backup or import from another app

# Full archives (manage/profile_archive.rs) and scheduled backups
# (manage/backup_schedule.rs), and their rows in Settings → Backup & Sync.
manage-archive-folder-name = Picacho Archive
manage-archive-calendar = Calendar
manage-archive-untitled-note = Untitled Note
manage-archive-readme = This archive was made by Picacho. Mail is in “Mail”, one folder per account, each mail folder an mbox file (its subfolders in a folder of the same name beside it), which Thunderbird, Apple Mail, mutt and Picacho can import. “Local Folders” holds the mail kept on that computer, in the same way. Calendars and tasks are iCalendar files (.ics), contacts are vCard files (.vcf), and notes are iCalendar journal files and Markdown files. “settings.picacho-backup” restores the settings and accounts in Settings → Backup & Sync. “manifest.json” says what is where.
manage-archive-made = Archived { $messages ->
        [one] 1 message
       *[other] { $messages } messages
    } in { $mailboxes ->
        [one] 1 mailbox
       *[other] { $mailboxes } mailboxes
    }, { $events ->
        [one] 1 event or task
       *[other] { $events } events and tasks
    }, { $contacts ->
        [one] 1 contact
       *[other] { $contacts } contacts
    } and { $notes ->
        [one] 1 note
       *[other] { $notes } notes
    }.
manage-archive-left-out = { $count ->
        [one] 1 message couldn’t be read and was left out.
       *[other] { $count } messages couldn’t be read and were left out.
    }
manage-archive-not-listed = { $count ->
        [one] The server couldn’t list 1 message, which isn’t in the archive.
       *[other] The servers couldn’t list { $count } messages, which aren’t in the archive.
    }
manage-archive-offline = { $count ->
        [one] 1 account’s server couldn’t be reached: the mail on this computer was archived.
       *[other] { $count } accounts’ servers couldn’t be reached: the mail on this computer was archived.
    }
manage-archive-not-sealed-archive = This isn’t an encrypted Picacho archive.
manage-archive-damaged = This archive is damaged, or isn’t complete.
manage-archive-newer-version = This archive was made by a newer Picacho ({ $version }). Update Picacho to open it.
manage-archive-needs-passphrase = Type the archive’s passphrase in Passphrase first.
manage-archive-wrong-passphrase = That passphrase doesn’t open this archive.

manage-backup-schedule-off = Off
manage-backup-schedule-daily = Daily
manage-backup-schedule-weekly = Weekly
manage-backup-schedule-settings = Settings and Accounts
manage-backup-schedule-everything = Everything
manage-backup-schedule-needs-passphrase = Scheduled backups are encrypted: save a passphrase for them first.
manage-backup-schedule-choose-folder = Choose a folder for the backups.
manage-backup-schedule-folder-unwritable = The backups’ folder can’t be written to.
manage-backup-schedule-no-cloud = No cloud storage is set up. Set one up in Settings → Composing → Large attachments.
manage-backup-schedule-cloud-unsupported = This cloud storage can’t be used on this device.

migration-archive = Full Archive
migration-archive-caption = Everything in one ZIP file: all your accounts’ mail in every folder, kept in its tree, with the attachments, Local Folders, calendars and tasks, contacts, notes and settings. Mail not yet downloaded is downloaded for it, and let go again once written. With a passphrase the archive is encrypted, and opens here again into its ZIP file.
migration-archive-export = Export Archive…
migration-archive-open = Open Encrypted Archive…
migration-archive-opened = The archive was opened into a ZIP file.
migration-archiving = Archiving mailbox { $at } of { $total }…

migration-schedule = Scheduled Backups
migration-schedule-caption = Picacho backs up on its own, encrypted with the passphrase saved here, while it’s open or running in the background, and keeps the newest backups.
migration-schedule-how-often = How Often
migration-schedule-what = What
migration-schedule-settings-caption = Settings, rules, signatures, contacts and calendars kept here, and accounts: small and quick.
migration-schedule-everything-caption = A full archive: all mail, calendars, contacts, notes and settings. It can be large and take a while.
migration-schedule-where = Where
migration-schedule-folder = Folder
migration-schedule-cloud = Cloud Storage
migration-schedule-no-folder = No folder chosen yet.
migration-schedule-device-folder = In Files › On My iPhone › Picacho › Backups.
migration-schedule-choose-folder = Choose Folder…
migration-schedule-cloud-caption = In the “Backups” folder of { $place }.
migration-schedule-cloud-none = Set up a cloud storage in Settings → Composing → Large attachments first.
migration-schedule-keep = Keep
migration-schedule-keep-caption = How many backups are kept; older ones are deleted.
migration-schedule-keep-all = All
migration-schedule-credentials-caption = Your accounts’ passwords and sign-ins, and your keys, in each backup.
migration-schedule-passphrase = Backup Passphrase
migration-schedule-passphrase-kept = A passphrase is saved in this computer’s keychain. Restoring a backup needs it, so keep it somewhere safe too.
migration-schedule-passphrase-needed = Scheduled backups are always encrypted. Save the passphrase they’re encrypted with; restoring one needs it.
migration-schedule-save-passphrase = Save Passphrase
migration-schedule-change-passphrase = Change Passphrase
migration-schedule-forget-passphrase = Forget Passphrase
migration-schedule-passphrase-saved = The passphrase is saved for scheduled backups.
migration-schedule-now = Back Up Now
migration-schedule-making = Backing up…
migration-schedule-never = No backup made yet.
migration-schedule-last = Last backup { $when }, to { $place }.
migration-schedule-failed = The backup of { $when } couldn’t be made: { $error }
migration-schedule-made = Backed up as { $name }, to { $place }.
migration-schedule-already-running = A backup is being made already.
migration-schedule-stopped = The backup was stopped.
