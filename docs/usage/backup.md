# Backup, import and settings sync

Backups, archives, importing from other apps, Settings Sync, Maildir, Mbox.

- Settings → **Backup & Sync** → Backup: **Back Up…** writes one `.picacho-backup` file with the app's settings, the preferences that are choices and lists (rules, signatures, saved searches, workspaces, inbox control, contacts, events and tasks kept here, OpenPGP and S/MIME settings), the accounts' settings, the keyboard shortcuts and custom themes;
  caches and this computer's own states (folders listed, sync states, the app lock, Maildir storage) are left out, and so is mail, which comes back from the servers.
  With a passphrase (8 characters or more) the contents are encrypted (Argon2id, 64 MiB and three passes, then AES-256-GCM).
  **Include passwords and keys** adds the keychain entries Picacho keeps (accounts' passwords and tokens, OpenPGP and S/MIME keys, calendar and address book passwords, large attachments' storage, forwarding services' tokens) and needs a passphrase.
  **Restore…** reads a backup (asking for its passphrase if it has one) and restores, as chosen, settings, accounts and passwords: accounts already here (by id, or by address and kind) are kept as they are and the backup's preferences about them follow them;
  the backup's settings replace these. Only keychain entries Picacho itself writes are ever restored (keys and passwords this profile has already, such as its OpenPGP keyring, are kept rather than replaced), and backups larger than 256 MB, from newer versions, or damaged are refused.
- Settings → **Backup & Sync** → Backup → Full Archive: **Export Archive…** writes the whole profile to one ZIP file (encrypted as `.picacho-archive` when a passphrase is typed;
  **Include passwords and keys** puts them in its settings backup, and needs a passphrase).
  Inside, under `Picacho Archive <date>/`: `Mail/<account>/<folder>.mbox` for every folder of every account (mboxrd, oldest first;
  a folder's subfolders in a directory of its name beside it, as `Projects.mbox` and `Projects/2024.mbox`), every message the server has (listed whole on the server as archiving to Local Folders does, downloaded where it wasn't, attachments in the messages, and what was downloaded only for the archive let go again once written, so archiving doesn't fill the device;
  POP3 mail and drafts, which only this device has, are kept; an account whose server is out of reach gives the mail on this computer, and the notice says so), exactly as delivered but for Pinal Mail's storage encryption, which is opened;
  `Local Folders/` in its tree (but the Trash); `Calendars/<calendar>.ics` with each calendar's events and tasks;
  `Contacts/<source>.vcf`; `Notes/<notebook>.ics` (VJOURNAL) and `Notes/<notebook>/<title>.md`, and `Notes/Message notes.json`;
  `settings.picacho-backup`, which **Restore…** reads; a `README.txt` and a `manifest.json` listing each account's mailboxes with their files and counts.
  The sealed format: `PICACHO-ARCHIVE` and a JSON header (the Argon2id parameters and salt, as backups use), then the ZIP file in 64 KiB chunks, each sealed with AES-256-GCM under a nonce of a random prefix, the chunk's number and whether it's the last, the header bound to each, so chunks can't be reordered, dropped or cut off unseen;
  it's written and read as a stream, never unencrypted on disk. **Open Encrypted Archive…** (with its passphrase typed) writes the ZIP file back out.
  **Stop** ends an archive being written, leaving no file.
- Settings → **Backup & Sync** → Scheduled Backups: **How Often** (Off, Daily, Weekly), **What** (Settings and Accounts, a `.picacho-backup` as Back Up… writes;
  or Everything, a sealed full archive), **Where** (a folder chosen: on an iPhone or iPad the app's own Documents, shown in Files › On My iPhone › Picacho › Backups, and on Android a folder chosen with the system's document picker, which Picacho keeps access to;
  or the cloud storage set up in Settings → Composing → Large attachments, whichever it is (Nextcloud, WebDAV, Google Drive, OneDrive, Proton Drive, Dropbox, S3 or iCloud Drive), in its folder's `Backups` subfolder), **Keep** (the newest 3, 7, 14 or 30, or all: older backups Picacho made, by their names `Picacho Backup <date> <time>` and `Picacho Archive <date> <time>`, are deleted;
  nothing else is touched) and **Include passwords and keys**. Scheduled backups are always encrypted with the **Backup Passphrase** saved here (kept in the keychain, never in backups;
  restoring needs it typed). The window and the background process (desktop, Android's service) look every minute or so and make one when due on a thread of its own, so checking mail goes on;
  the one making it holds a lock file in the data folder (`backup-schedule.lock`), made new so only one process can hold it and written again every minute, so the other leaves it be and takes over once it has been quiet for five minutes (a process that quit, whose half-written file is removed).
  A failed backup is tried again after an hour, and the page says when the last one was made and where, or why it failed, with **Back Up Now**.
  A backup bound for the cloud (or an Android folder) is written encrypted to the data folder first, and removed once put there;
  the cloud is signed in to only then, so a long archive doesn't outlast a token.
  The schedule and how it went are this computer's own: backups and Settings Sync leave them out.
- Settings → **Backup & Sync** → Import from Another App: **Look for Mail Apps** finds Thunderbird's profiles (also its Flatpak and Snap), Apple Mail's folder and Apple's Contacts on macOS, Outlook's PST files where Outlook keeps them, and on Windows the accounts of Outlook's mail profiles, Outlook for Mac's `.olm` archives in Downloads, Documents and the Desktop, and Evolution and KMail (also their Flatpaks, Evolution 2's `~/.evolution` and KDE 4's `~/.kde`);
  **Choose a Folder or File…** reads a Thunderbird profile folder (or its `prefs.js`), an Apple Mail folder or exported mailbox, a PST or `.olm` file, Evolution's or KDE's settings or data folder, a KMail Maildir, a Google Takeout download (its `.zip` or `.tgz`, every part of one found beside the one chosen, or the `Takeout` folder it unpacks to, or Gmail's mbox from it), a Maildir or mbox files instead.
  Nothing in the other app is changed, and Thunderbird, Evolution and KMail may stay open.
  For each profile it lists:
  - its accounts (servers, ports, security, user name), each with **Set Up…**, which opens the usual account setup with them filled in (Gmail, Outlook.com and Microsoft 365, iCloud, Fastmail and Zoho accounts go to their own sign-in).
    Evolution's come from its `.source` files (each account's, its identity's, its outgoing server's and signature's), KMail's from Akonadi's IMAP, Gmail and POP3 resources with the identities and outgoing servers KMail names for them.
    Passwords aren't read: Thunderbird and Outlook keep them encrypted, Apple Mail in the keychain, Evolution in the desktop's keyring and KMail in KWallet;
    Apple Mail's accounts themselves are in the system's account store, which other apps can't read, so only its mail is offered, and Outlook for Mac's archives and Google Takeout hold no account settings;
  - its mailboxes kept on this computer (Thunderbird's Local Folders, POP3 accounts' mail and IMAP accounts' offline copies, in mbox or Maildir form;
    Apple Mail's `.emlx` mailboxes; a PST file's folders; an `.olm` archive's folders, each account's and On My Computer's;
    Evolution's On This Computer and IMAP accounts' offline copies, with their marks from its `folders.db`;
    KMail's local Maildirs (KMail 1's mbox folders too) and, where Akonadi's database is SQLite, IMAP accounts' offline copies with their marks — with MySQL or PostgreSQL that mail comes back from the server once the account is set up, which Settings says;
    Gmail's labels from Google Takeout, each a mailbox: a message is in the mailbox of each of its labels, and in Inbox, Sent or Drafts where it has those, in Trash or Spam alone, in Archive where it has none of those;
    unread and starred are its marks, Gmail's categories and Important are left out, and every label chosen is imported in one reading of the file), each ticked or not, imported into where is chosen under **Into**.
    An account: Inbox, Sent, Trash, Junk and Archive (by their usual names in these apps) into the account's own, the others into folders of their names inside an **Imported** folder (made if missing;
    a POP3 account keeps them all in its inbox). Or **Local Folders**, on this computer and belonging to no account (the only choice, and chosen already, before any account is added): each mailbox into a folder of its names inside **Imported** at the top of Local Folders, keeping the other app's tree (`Imported › Local Folders › Inbox › Receipts`), names no folder may have changed to ones it may;
    nothing is uploaded, a message whose Message-ID the folder has already isn't added twice, so importing again after **Stop** or a failure picks up where it ended.
    Either way with their read, flagged, answered and draft marks. **Stop** ends an import between messages;
  - its address books (Thunderbird's, the whole vCard where Thunderbird keeps one;
    Apple's Contacts; a PST file's contact folders, with each contact's names, addresses, phone numbers, birthday, anniversary, web pages, notes, categories and picture, and its distribution lists as groups of their members' addresses;
    an `.olm` archive's contacts with their names, addresses, phone numbers, company, title, birthday and notes;
    Evolution's address books, each card's whole vCard (those of Evolution 3.6 and older can't be read, which Settings says);
    KMail's vCard folders and files; Takeout's vCard files, a group each), added to the contacts kept on this computer;
  - its calendars and task lists kept on this computer (Thunderbird's "On My Computer" calendars, from `calendar-data/local.sqlite`;
    a PST file's calendar and task folders; an `.olm` archive's calendars and tasks;
    Evolution's calendars and task lists and KMail's iCalendar files and folders, read as they are;
    Takeout's calendars, and its Google Tasks lists with their notes, due days, subtasks and done ones), with **Events into** and **Tasks into** choosing the calendar and the task list they go to (where new ones go, unless another is chosen), and **Import Calendars**.
    Each item is read as iCalendar and saved as an event or task made here would be, with its time zone, repeat rule, occurrences taken out and changed, reminders, attendees, categories, privacy and free/busy;
    tasks keep their due and start dates, priority, progress, repeat rule and reminder, and done ones go to Completed.
    An item already in the calendar (by its UID; Outlook's meeting ids give them theirs) is replaced, or left as it is where the server has it beyond the time read here, so importing again adds nothing twice;
    no invitations are sent for the meetings among them (Microsoft 365 is given imported meetings without their attendees, as it would invite them).
    Outlook appointments' times are in their own zone, by the Windows name of Outlook's zone definition, else the zone whose offsets match its rule;
    Outlook's recurrence patterns (daily, every weekday, weekly, monthly on a day or the nth weekday, yearly) become RRULEs.
    **Stop** ends an import between items. Thunderbird's network calendars (CalDAV, subscriptions, Google) are on their servers, which Settings → Calendar connects to;
  - its message filters (Thunderbird's, each account's `msgFilterRules.dat`; Evolution's `filters.xml`;
    KMail's, which name folders by Akonadi's collection, found in its database where it's SQLite;
    Gmail's filters exported from its settings, `mailFilters.xml`, with plain words but not search operators), as rules applied here with **Import Filters**: each for the account of its address (Local Folders' for the POP3 accounts that deliver there;
    otherwise added turned off, for every account), moves and copies into that account's folders as its server names them.
    Tests on the sender, recipients, subject, text, a header, size and attachments are translated, with contains, is, begins and ends with, matches and their negations;
    actions to move, copy, delete, mark read, star, tag, mark as junk, forward and stop.
    A filter with a test rules can't make (age, status, priority, tags, address books, junk scores) isn't imported, so no rule matches more than its filter did;
    actions rules can't do (replying with a template, priority, ignoring or watching threads, moving to another account) are left out.
    Filters run only by hand are added turned off; filters for accounts not set up yet wait until they are.
    Importing again adds nothing twice;
  - its OpenPGP keys (Thunderbird 78 and later: `pubring.gpg`, `secring.gpg` and `openpgp.sqlite`), with **Import Keys**: your keys, unlocked with the passphrase Thunderbird made for them (kept encrypted in the profile's NSS key store, as its saved passwords are: PBES2 with PBKDF2-SHA256 and AES-256, or the older SHA-1 and 3DES), so they sign and decrypt here as keys imported unprotected do;
    a Primary Password, or a key's own passphrase, is typed in the field beside it.
    Other people's keys come as Thunderbird had them: accepted (verified or not) as if imported by hand, not yet decided as found keys (unverified), rejected ones not at all.
  Outlook for Mac's archives and Takeout's downloads are read where they are, an entry at a time, never unpacked to the disk;
  an `.olm` message is made into one from its fields (addresses, date, IDs, text, attachments by their Content-ID), given a Message-ID made from what it says where it has none, so importing it again adds nothing twice;
  password-protected archives are refused. PST files are read with Microsoft's `outlook-pst` (Unicode and older ANSI files): mail, meeting requests and reports, each made into a message from its properties as a `.msg` file is (messages attached to others are kept without their own attachments);
  folders are told apart by their kind (mail, calendar, tasks, contacts; notes and the journal aren't imported), and Exchange's offline `.ost` files are refused (export a PST from Outlook first).
  On macOS, reading Apple Mail's folder needs Full Disk Access for Picacho, which Settings says when it's missing.
  The Flatpak can't see other apps' folders: there, choose the Thunderbird profile folder (`~/.thunderbird/…`, or `~/.var/app/org.mozilla.Thunderbird/.thunderbird/…`) with **Choose a Folder or File…**, whose chooser gives Picacho access to it;
  the same for Evolution's (`~/.local/share/evolution`) and KDE's (`~/.config`, `~/.local/share`) folders.
- Settings → **Backup & Sync** → **Move Mail** copies or moves the mail of one account to another, server to server: to leave Gmail or Outlook for Fastmail, Pinal, Proton or Tuta, say.
  **From** is an IMAP account, or one reached through its API (Gmail's, Microsoft 365's Graph, Exchange's EWS, JMAP, Proton, Tuta, zero-access Pinal Mail, whose messages are opened here and copied readable;
  one not sealed yet is left for the next run), **To** any account that keeps mail on a server.
  Its folders are listed with Inbox, Sent, Archive, Spam and Trash first (Spam and Trash left out to begin with);
  Drafts aren't moved, nor are Gmail's own views (Starred, Important). Standard folders go into the destination's own (an IMAP server lacking one is asked to make it, else a folder of its name is made);
  others into folders of the same names and tree, made where missing. Each message keeps its read, starred and replied marks and when it arrived (the source's INTERNALDATE: as APPEND's date on IMAP, `receivedAt` on JMAP), and one the destination folder has already (by Message-ID, or by Date, From and Subject where it has none) isn't copied again.
  Gmail's labels are folders there, so a message under two labels is copied to both;
  All Mail goes last into Archive with only what no other folder had (archived mail), then Trash.
  Proton's and Tuta's labels are offered as folders too and go first; a JMAP message in two mailboxes is copied to each.
  The destination is asked what each folder has (IMAP, JMAP, Gmail's API, Graph, EWS, Proton and zero-access Pinal Mail list their Message-IDs;
  Tuta lists none, so what's cached here is used). **Remove from the old account** (asked first) removes each message once it's copied or found there already: deleted, or on Gmail its label taken off and All Mail's moved to Trash (Sent's stay until All Mail's turn);
  it is refused for mail going to Outlook or Tuta, which may leave parts of a message out; a JMAP message in another mailbox too leaves this one only; labels of Proton and Tuta are left as they are, their messages going with their folder.
  Messages over 40 MB and ones the destination refuses are left out and counted. A server limiting requests or dropping the connection is waited for (30 seconds, doubling to 15 minutes) and asked again;
  where the connection dropped while adding, the destination folder is asked first whether it kept the message, so none is added twice.
  The move is kept as it goes (an IMAP folder's UIDVALIDITY and the last UID handled;
  for the others, the ids of the messages handled), so **Stop**, closing the app or a folder that failed leaves it to **Resume** later from where it was;
  a folder the server renumbered is read again, nothing copied twice. **Forget** drops a move that hasn't finished;
  one finished is shown with its counts until **Dismiss**. Where both accounts keep server filters (Sieve over ManageSieve or JMAP, Gmail's filters, Microsoft 365's and Exchange's inbox rules), **Copy server filters** (on by default) adds the old account's rules after the new one's once the folders are done: a rule filing into a folder files into the folder that mail went to (made if missing;
  Spam, Trash and Archive into the new server's own), one the new account has already isn't added again, and one the new server can't say (Gmail has no patterns, Microsoft 365 no stars, a Sieve server may lack an extension) is left out and counted with the old server's filters Picacho can't read.
  The away reply isn't copied, and the old account's filters stay. It doesn't run where the new account's filters are a script written by hand, or another app's script runs there that Picacho's would turn off.
- Settings → **Backup & Sync** → Settings Sync keeps Picacho's settings the same on each of your computers, through one account chosen on each (any but POP3): **Appearance** (light or dark, theme, accent, motion, contrast, toolbars, text size), **Reading & Privacy** (language, sorting, All Mail, link cleaning and warnings, senders' logos, the proxy, reading defaults, senders whose remote content loads, trusted sites, print options) and **Rules & Inbox Control** (rules, blocked senders, saved searches, VIPs, the Screener, inbox categories, Keep in Touch), each on or off.
  They're kept as follow-up reminders and snoozes are: a private METADATA annotation on the inbox where the IMAP server offers it, otherwise a read message titled "Picacho: settings" in the Picacho folder (made the first time).
  Each setting carries when it last changed, so the newer change of each wins, setting by setting;
  a computer joining takes what the others share before adding its own. Only the settings listed above are ever taken from the server, whatever it holds.
  Sharing runs every ten minutes (soon after a change here), in the window and in the background;
  **Sync Now** runs it at once. **Encryption**: a passphrase (at least 10 characters, the same on each computer;
  it can't be recovered) encrypts what's synced on the computer before it reaches the server: the key is derived from it with Argon2id, salted with the sync account's address, and kept in the system keychain (never the passphrase);
  each list is deflated and sealed with AES-256-GCM. The copy in the clear is replaced by a marker, so another computer (of this version) without the passphrase shares nothing in the clear and asks for it.
  Encrypted, five more groups can be chosen: **Workspaces** (accounts by address, calendars, notifications and schedules;
  which workspace is on, and the address books each shows, stay on each computer), **Cleanup Rules** (folder cleanup rules, emptying Trash and Spam on closing, archiving by date;
  accounts by address), **Local AI Learning** (how mail was moved to inbox categories, the newer computer's learning winning whole, and each suggested reply chosen or turned away) and **Junk Filter** (its settings, and the newest 1,000 messages marked as junk or not, by Message-ID, and those taken back: each computer teaches its own filter from its own copy of each message, once it has one) and **Notebooks** (the Notes view's notebooks on this computer and their notes: the way to have the same notes on each computer with Gmail, Outlook, Exchange, iCloud or JMAP, whose calendars keep no journals.
  Notebooks and notes are merged, never taken over: each note's newer change wins (two changes within the same second end the same on every computer), a notebook's newer name, and one deleted on one computer is deleted on the others, but for a notebook deleted on one while a note was added to it on another, which stays with that note, under its name.
  The newest notes are shared, as many as fit in 2 MB compressed (what one request to every service takes);
  older ones past that stay on the computer they're on, and the Notebooks switch says how many.
  Notebooks on CalDAV servers have their server and aren't shared this way; neither is what another app's server kept in a note moved here).
  An account another computer has and this one doesn't is kept for the others rather than taken away.
  **Change Passphrase** re-encrypts everything with the new one, which the other computers then ask for;
  what can't be decrypted (a wrong passphrase, or changed on the server) is never taken or written over, and sharing waits 15 minutes before trying again by itself.
  **Turn Off Encryption** forgets the passphrase here and shares the first three groups in the clear again.
  Lists too long for a METADATA annotation go in a note, the annotation pointing at it.
  Settings taken from another computer show in the open window at once, but for Appearance and Reading & Privacy, which apply at the next launch.
- Settings → **Backup & Sync** → Storage → **Keep downloaded mail as Maildir files** keeps each downloaded message as a file in `Maildir` inside the data folder rather than in the database: a Maildir++ folder per account (named by its address), the inbox at its top and the other folders as `.Sent`, `.Archive`, `.Work.Clients`…, file names in Maildir's form with flags that follow the message's marks (`S` read, `F` starred, `R` answered, `D` draft), so mutt, notmuch, grep or a backup tool read them.
  The database still keeps every message's index (search, lists, threads). Turning it on or off moves the messages already downloaded a few hundred at a time in the window and in the background, saying how many are left;
  moved, removed and re-marked messages have their files moved, removed and renamed shortly after, and files nothing names are swept daily.
  Not available while the database is encrypted (the files would be readable); encrypting it moves the mail back inside first.
  **Show Folder** opens it.
- **Export as Mbox…** and **Import Messages…** in a mailbox's right-click menu.
  Exports write every cached message of the mailbox (downloading those only known by their headers), oldest first, to one mboxrd file;
  Pinal Mail's are decrypted first, so the file opens anywhere. A message that can't be read (not available offline) is left out and counted in the notice.
  Imports take `.mbox` files (mboxrd or mboxo), single `.eml`, Outlook `.msg` or Apple Mail `.emlx` messages, and Maildir or Apple Mail mailbox folders, up to 40 MB a message, and add them read: with IMAP APPEND, JMAP Email/import, Proton's import, or, for POP3, to this computer.
  Starred, All Mail and Drafts take no imports.
