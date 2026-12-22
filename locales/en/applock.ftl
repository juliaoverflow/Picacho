# src/display/applock.rs and nearby views.

applock-picacho-is-locked = Picacho is locked
applock-unlock-in-the-mail-window = Unlock it in the mail window

applock-passcode = Passcode

applock-current-passcode = Current passcode

applock-new-passcode = New passcode

applock-new-passcode-again = New passcode again

applock-turn-on-the-app-lock-in = Turn on the app lock in Settings → Privacy first

applock-couldnt-save-the-app-locks-settings = Couldn't save the app lock's settings: { $e }

applock-that-isnt-the-passcode = That isn't the passcode.

applock-unlock-your-mail = unlock your mail

applock-couldnt-save-the-setting = Couldn't save the setting: { $e }

applock-the-two-new-passcodes-arent-the = The two new passcodes aren't the same.

applock-enter-the-current-passcode = Enter the current passcode.

applock-picacho-will-ask-for-its-passcode = Picacho will ask for its passcode

applock-the-passcode-was-changed = The passcode was changed

applock-the-app-lock-is-off = The app lock is off

applock-encrypt-database = encrypt database

applock-the-local-database-is-encrypted = The local database is encrypted

applock-the-local-database-is-no-longer = The local database is no longer encrypted

applock-use-or-enter-your-passcode = Use { $label } or enter your passcode.

applock-enter-your-passcode = Enter your passcode.

applock-checking = Checking…

applock-unlock = Unlock

applock-use = Use { $title }

applock-your-passcode-or = your passcode or { $label }

applock-your-passcode = your passcode

applock-app-lock = App Lock

applock-lock-picacho = Lock Picacho

applock-ask-for-when-picacho-opens-and = Ask for { $unlocks } when Picacho opens.

applock-unlock-with = Unlock with { $title }

applock-set-up-touch-id-face-id = Set up biometric unlock in your device's settings to use it here.

applock-require-the-passcode = Require the passcode

applock-change-passcode = Change Passcode…

applock-lock-now = Lock Now

applock-hide-mail-outside-picacho = Hide mail outside Picacho

applock-notifications-and-widgets-say-how-much = Show only how much new mail there is.

applock-local-database = Local Database

applock-encrypt-the-local-database = Encrypt the local database

applock-mail-drafts-contacts-calendars-and-settings = Mail, contacts and settings on this device, with a key in the system keychain.

applock-decrypting-the-local-database = Decrypting the local database…

applock-encrypting-the-local-database = Encrypting the local database…

applock-encrypting-copies-the-whole-database-which = This can take a minute. If the system keychain loses the key, drafts and mail kept only on this device are lost.

applock-encrypt = Encrypt

applock-the-database-will-be-stored-without = The database will be stored unencrypted and its key removed from the keychain.

applock-decrypt = Decrypt

applock-cancel = Cancel

applock-choose-a-passcode-of-at-least = Choose a passcode of at least 4 characters. If you forget it, Picacho can't be unlocked without removing its data.

applock-turn-on = Turn On

applock-enter-the-current-passcode-then-the = Enter the current passcode, then the new one.

applock-change-passcode-2 = Change Passcode

applock-enter-the-passcode-to-turn-the = Enter the passcode to turn the app lock off.

applock-turn-off = Turn Off

applock-saving = Saving…

applock-minutes = { $minutes ->
        [one] { $minutes } minute
       *[other] { $minutes } minutes
    }

applock-seconds = { $seconds } seconds

applock-too-many-wrong-passcodes-try-again = Too many wrong passcodes. Try again in { $wait }.

applock-that-isnt-the-current-passcode = That isn't the current passcode.

applock-encrypting-stopped-part-way = Encrypting stopped part way.

applock-notifications-widgets = Notifications & Widgets

applock-show-mail-in-spotlight = Show mail in Spotlight

applock-spotlight-caption = Find messages by subject, people and text in Spotlight. Choosing one opens it in Picacho. Junk and Trash stay out.

applock-show-mail-in-windows-search = Show mail in Windows Search

applock-windows-search-caption = Find messages by subject, people and text from Start and File Explorer. Picacho keeps a small copy of each message’s text for Windows to index; junk and trash stay out.

applock-show-mail-in-phone-search = Show mail in phone search

applock-phone-search-caption = Find messages by subject, people and text from your phone’s search, where it shows what apps keep in Android’s AppSearch (Android 12 and later). Choosing one opens it in Picacho. Android keeps a copy of each message’s text in its index; junk and trash stay out, and where it runs out of room, the newest mail is kept.

applock-system-search-not-while-hidden = Not available while mail is hidden outside Picacho or the local database is encrypted.

applock-system-search-adding = { $count ->
        [one] Adding 1 message…
       *[other] Adding { $count } messages…
    }

applock-open-indexing-options = Open Indexing Options

applock-show-mail-in-desktop-search = Show mail in desktop search

applock-desktop-search-caption = Find messages by subject, people and text from GNOME’s and KDE’s searches while Picacho runs, in a window or in the background. Choosing one opens it in Picacho. Nothing is copied: Picacho answers from its own index. Junk and Trash stay out.

applock-show-mail-in-widgets-while-encrypted = Show mail in widgets while encrypted

applock-show-mail-in-widgets-while-encrypted-caption = Widgets read a file kept outside the encrypted database (and in backups). Off, it says how much mail came but not who sent it or what it’s about.

applock-answer-desktop-search-while-encrypted = Answer desktop search while encrypted

applock-answer-desktop-search-while-encrypted-caption = Any program on your desktop session can ask Picacho’s search. Off, desktop search finds no mail while the database is encrypted.

applock-system-authentication-caption = Accepts what your computer's sign-in accepts, such as your account's password.

applock-windows-hello-caption = Accepts your face, fingerprint or Windows Hello PIN.

# src/display/applock_keys.rs: security keys in the app lock and for the database.

applock-keys-security-key-pin = Security key PIN

applock-keys-that-key-doesnt-unlock = That security key doesn't unlock Picacho.

applock-keys-security-key-n = Security key { $n }

applock-keys-the-key-unlocks-picacho = The security key unlocks Picacho now

applock-keys-the-key-opens-the-database = The security key now opens the local database

applock-keys-the-keychain-keeps-the-key-again = The system keychain keeps the database key again

applock-keys-continue = Continue

applock-keys-use-security-key = Use Security Key

applock-keys-remove = Remove

applock-keys-unlock-with-a-security-key = Unlock with a security key

applock-keys-unlock-caption = Plug in a FIDO2 security key (YubiKey, Nitrokey, SoloKey, Token2…) and touch it, entering its PIN if it has one. It needs the hmac-secret extension, which most FIDO2 keys have.

applock-keys-require-a-security-key-to-open = Require a security key to open Picacho

applock-keys-database-off-caption = Keeps the database key only wrapped by your security key, not in the system keychain: Picacho opens once one is plugged in and touched. Mail isn't checked in the background until then. Set up a spare key too: without any, the database can't be read.

applock-keys-database-on-caption = The database key is kept only wrapped by these keys. Picacho opens once one is plugged in and touched, and mail isn't checked in the background until then. Removing the last key puts the database key back in the system keychain.

applock-keys-add-security-key = Add Security Key

applock-keys-add-another-key = Add Another Key

applock-keys-use-your-security-key-or = Use your security key, or enter your passcode.

applock-required-by-organization = Your organization requires the app lock, so it can’t be turned off.

applock-encryption-required-by-organization = Your organization requires the local database to be encrypted, so it can’t be decrypted.

applock-policy-encrypting = Your organization requires the local database to be encrypted: encrypting it now.

applock-policy-encryption-failed = Your organization requires the local database to be encrypted, but it couldn’t be: { $e }. Picacho tries again when it next opens.

applock-policy-choose-passcode = Choose a Passcode

applock-policy-choose-passcode-caption = Your organization requires a passcode of at least 4 characters to open Picacho.

applock-policy-lock-after-caption = { $minutes ->
        [0] Your organization requires the passcode as soon as Picacho is left.
        [one] Your organization allows at most { $minutes } minute.
       *[other] Your organization allows at most { $minutes } minutes.
    }

applock-policy-title = Managed by Your Organization

applock-policy-explained = Your organization’s policy sets these, and they can’t be changed here:

applock-policy-read-from = Read from { $sources }.

applock-policy-sets-encryption = The local database is encrypted.

applock-policy-sets-lock = The app lock is on.

applock-policy-sets-lock-after = { $minutes ->
        [0] Picacho locks as soon as it’s left.
        [one] Picacho locks after at most { $minutes } minute away.
       *[other] Picacho locks after at most { $minutes } minutes away.
    }

applock-policy-sets-no-external-ai = Mail is never sent to translation or AI services outside this device.

applock-policy-sets-no-cloud = Large attachments aren’t shared from cloud storage.

applock-policy-sets-cloud-only = Large attachments are shared only from { $storages }.

applock-policy-sets-proxy-locked = Connections go the way it sets (Settings → Network).

applock-policy-sets-proxy-default = Connections go the way it suggests until you choose another (Settings → Network).

applock-policy-sets-authorities = { $count ->
        [one] { $count } certificate authority is trusted (Settings → Network).
       *[other] { $count } certificate authorities are trusted (Settings → Network).
    }

applock-policy-sets-sso = Addresses at { $domains } sign in with { $issuer }.

# $labels: the labels, such as SECRET, separated by commas
applock-policy-sets-security-labels = Security labels offered when writing: { $labels }.

applock-policy-sets-no-cli-automation = Programs can’t ask Picacho about mail through its command line.

applock-policy-sets-no-mcp = AI agents (Model Context Protocol servers) can’t ask Picacho about mail.

applock-policy-sets-no-automation = Programs can’t ask Picacho about mail.

applock-policy-sets-automation-scopes = Programs can be given only { $scopes }.

applock-policy-unreadable = The policy at { $source } couldn’t be read: { $error }

applock-policy-insecure = { $path } can be changed by others than the system’s administrators, so it isn’t used.

applock-policy-invalid = The policy’s { $key } isn’t valid, so it isn’t used.

applock-policy-invalid-restricting = The policy’s { $key } isn’t valid, so programs on this computer are allowed nothing it could have allowed.

applock-policy-unknown = The policy’s { $key } isn’t a setting Picacho knows.

applock-policy-certificate = The policy’s certificate { $entry } isn’t trusted: { $error }

applock-policy-path-not-absolute = a certificate file is named by its full path

applock-policy-too-large = it’s too large

applock-policy-not-an-object = it isn’t a JSON object

applock-programs-title = Programs on This Computer

applock-programs-pause = Pause Agent Access

applock-programs-pause-caption = Stops scripts and AI agents getting anything about your mail at once, whatever you allow below. Your choices are kept for when you turn it off.

applock-programs-pause-on-caption = Agent access is paused: programs get nothing about your mail until you turn this off. They can still lock Picacho.

applock-programs-scope = What programs can ask

applock-programs-scope-off = Nothing

applock-programs-scope-read-metadata = Counts and senders

applock-programs-scope-read-body = Read mail

applock-programs-scope-triage-and-drafts = Read and draft

applock-programs-scope-pim-write = Read, draft and calendars

applock-programs-scope-off-caption = Programs running as you, such as scripts and AI agents using “picacho”, get nothing about your mail. They can still lock Picacho.

applock-programs-scope-read-metadata-caption = Programs can count unread mail, check for new mail and search by sender, subject, date, folder and marks. They never see what a message says.

applock-programs-scope-read-body-caption = Programs can also search what messages say and see their previews, read messages, and read the summaries, digests, action items, parcels, receipts and trips Picacho found in them.

applock-programs-scope-triage-and-drafts-caption = Programs can also write, change and delete drafts and open new messages for you to finish. Nothing is sent without you.

applock-programs-scope-pim-write-caption = Programs can also change calendars, contacts and tasks, where Picacho lets them.

applock-programs-scopes-by-organization = Your organization chooses which of these programs can be given.

applock-programs-scope-not-allowed = Your organization doesn’t let programs be given this.

applock-programs-cli-off-by-organization = Your organization doesn’t let programs ask Picacho about mail through its command line.

applock-programs-mcp-off-by-organization = Your organization doesn’t let AI agents ask Picacho about mail through “picacho mcp”.

applock-programs-accounts = Accounts programs see

applock-programs-accounts-caption = Programs know nothing of an account turned off here. Accounts you add later are turned off once you’ve turned one off.

applock-programs-choose-folders = Choose Folders

applock-programs-hide-folders = Hide Folders

applock-programs-hide-codes = Hide sign-in codes from programs

applock-programs-hide-codes-caption = Codes in what programs read are shown as dots.

applock-programs-hide-secrets = Hide passwords and keys from programs

applock-programs-hide-secrets-caption = Passwords, tokens and keys in what programs read are taken out.

applock-programs-allowed-folders = Hidden folders programs may use

applock-programs-allowed-folders-caption = Programs can’t attach files from, or save attachments in, folders whose name starts with a dot (such as .ssh or .config), where keys and settings are kept. Add a folder here to let them use it anyway; hidden folders inside it stay off limits.

applock-programs-add-allowed-folder = Add Folder…

applock-programs-choose-allowed-folder = Choose a folder programs may use

applock-programs-remove-allowed-folder = Remove

applock-programs-folder-refused = Programs can’t be given “{ $path }” ({ $reason }): it’s one of the system’s folders, an app’s own data or Picacho’s own.

applock-programs-too-many-folders = Programs can be given at most { $max } folders.

applock-programs-locked-and-encrypted = While Picacho is locked, programs see no mail. They never see what mail encrypted end to end says, nor mail in Proton or zero-access Pinal Mail mailboxes.

applock-activity-title = Agent Activity

applock-activity-log = Requests from programs

applock-activity-caption = What scripts and AI agents asked Picacho on this computer: when, from which profile, what they asked for, the account and how it ended. What mail says and what was searched for are never recorded. The newest { $kept } requests are kept.

applock-activity-refresh = Refresh

applock-activity-clear = Clear Log

applock-activity-show-more = Show More

applock-activity-loading = Loading…

applock-activity-empty = No programs have asked Picacho anything yet.

applock-activity-client-cli = Command line

applock-activity-client-mcp = AI agent (MCP)

applock-activity-client-other = Another program

applock-activity-all-accounts = All accounts

applock-activity-in-profile = { $account } · profile “{ $profile }”

applock-activity-status-ok = Answered

applock-activity-status-partial = Partly done

applock-activity-status-dry-run = Checked, not done

applock-activity-status-paused = Refused: agent access paused

applock-activity-status-scope = Refused: not allowed

applock-activity-status-policy = Refused by your organization

applock-activity-status-locked = Refused: Picacho was locked

applock-activity-status-no-such-account = No such account

applock-activity-status-no-such-message = No such message

applock-activity-status-declined = Not done: you didn't allow it

applock-activity-status-confirmation-required = Not done: needed your confirmation

applock-activity-status-failed = Failed ({ $code })

applock-activity-unknown-command = Unreadable request

applock-activity-status-busy = Refused: too many at once

applock-activity-status-cancelled = Cancelled

applock-activity-status-unreadable = Refused: couldn’t be read

applock-keys-name = Name

applock-keys-name-it = Give the security key a name.

applock-keys-save = Save

applock-keys-rename = Rename

applock-policy-sets-no-dav-server = Apps on this device can't connect to Picacho's calendars, contacts, tasks and notes.
applock-policy-sets-no-system-bridges = Picacho’s calendars, contacts, tasks and notes aren’t shown in the phone’s own apps.
applock-policy-android-managed = Android’s managed configuration
applock-policy-ios-managed = iOS’s managed app configuration
