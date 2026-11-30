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
manage-importers-nothing-found = No mail, accounts or address books were found in { $path }.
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
manage-importers-personal-address-book = Personal Address Book
manage-importers-collected-addresses = Collected Addresses
manage-importers-apple-full-disk-access = Apple Mail’s folder couldn’t be read. To import from it, allow Picacho Full Disk Access in System Settings › Privacy & Security, then look again.
manage-importers-on-my-mac = On My Mac
manage-importers-apple-account = Account { $n }
manage-importers-apple-contacts = Contacts
manage-importers-pst-unreadable = This file couldn’t be read as an Outlook Data File (PST): { $error }
manage-importers-pst-folder-gone = That folder isn’t in the Outlook Data File any more.

manage-settings-sync-no-account = That account isn’t in Picacho any more.
manage-settings-sync-account-cant = Settings can’t be kept on { $email }’s server: choose an account that isn’t POP3.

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
migration-other-apps-caption = Brings in accounts, mail kept on this computer and address books from Thunderbird, Apple Mail and Outlook (PST files). Nothing in the other app is changed.
migration-scan = Look for Mail Apps
migration-looking = Looking…
migration-choose = Choose a Folder or File…
migration-nothing-found = No Thunderbird, Apple Mail or Outlook profiles were found. Choose a profile folder, a PST file or mail files to import from instead.
migration-set-up = Set Up…
migration-account-added = Added
migration-mailboxes = Mailboxes kept on this computer
migration-mailboxes-caption = Each goes into the folder of the same name on the server (Inbox, Sent, Trash and the like into their own), the rest inside “Imported”.
migration-messages = { $count ->
        [one] 1 message
       *[other] { $count } messages
    }
migration-size = { $size } MB
migration-toggle-all = Select All or None
migration-into = Into
migration-into-caption = The account whose server keeps the imported mail.
migration-import-mail = Import Mail
migration-importing = Importing mailbox { $at } of { $total }…
migration-stop = Stop
migration-choose-account = Choose the account to import the mail into.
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
migration-sync-organizing-caption = Rules, blocked senders, saved searches, VIPs, the Screener and inbox categories.
migration-sync-last = Last synced { $when }
migration-sync-not-yet = Not synced yet
migration-sync-now = Sync Now
migration-sync-on = Settings sync is on.
migration-sync-off = Settings sync is off.
migration-synced = Settings synced.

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
