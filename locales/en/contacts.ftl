# src/display/contacts.rs and nearby views.

contacts-contacts = Contacts

contacts-in-your-address-book-the-composer = { $count ->
        [0] No addresses saved.
        [one] { $count } address saved.
       *[other] { $count } addresses saved.
    }

contacts-contacts-server-carddav = Contacts server (CardDAV or LDAP)

contacts-signed-in-as-read-read-again = { $how ->
        [account] { $user }, through your { $email } account · Read { $synced }
        [anonymous] Without signing in · Read { $synced }
        [kerberos] With Kerberos · Read { $synced }
        [browser] Signed in with the browser · Read { $synced }
       *[password] { $user } · Read { $synced }
    }

contacts-reading = Reading…

contacts-read-now = Read Now

contacts-disconnect = Disconnect

contacts-new-address-book = New address book

contacts-make-address-book = Make Address Book

contacts-read-and-edit-your-address-books = Fastmail, iCloud, Nextcloud, Radicale or another CardDAV server, or an LDAP directory such as Active Directory or OpenLDAP.

contacts-server = Server

contacts-user-name = User name

contacts-password = Password

# Optional field: only for Sign In with Browser on servers whose sign-in service doesn't let apps register.
contacts-client-id = Client ID

contacts-connecting = Connecting…

contacts-connect = Connect

contacts-files = Files

contacts-vcard-files = vCard, CSV and LDIF files

contacts-files-hint = Import reads vCard (2.1, 3.0 and 4.0), CSV (from Google, Outlook or Thunderbird) and LDIF files.

contacts-import = Import…

contacts-export = Export…

contacts-export-csv = Export CSV…

contacts-export-ldif = Export LDIF…

contacts-export-vcard21 = Export vCard 2.1…

contacts-remove-those-on-this-computer = Remove Those on This Device

contacts-read-contacts = { $n ->
        [one] Read { $n } contact
       *[other] Read { $n } contacts
    }

contacts-import-2 = Import

contacts-imported-contacts = { $n ->
        [one] Imported { $n } contact
       *[other] Imported { $n } contacts
    }

contacts-contacts-vcf = Contacts.vcf

contacts-contacts-csv = Contacts.csv

contacts-contacts-ldif = Contacts.ldif

contacts-exported-contacts = { $n ->
        [one] Exported { $n } contact
       *[other] Exported { $n } contacts
    }

contacts-read-contacts-from = { $n ->
        [one] Read { $n } contact from { $email }
       *[other] Read { $n } contacts from { $email }
    }

contacts-the-server-has-no-one-else = The server has no one else by that.

contacts-found-1-more-on-the-server = Found 1 more on the server

contacts-found-more-on-the-server = Found { $n } more on the server

contacts-write-the-new-name-in-the = Write the new name in the field first.

contacts-renamed-the-address-book = Renamed the address book { $name }

contacts-deleted-the-address-book = Deleted the address book

contacts-made-the-address-book = Made the address book { $name }

contacts-saved = Saved { $name }

contacts-address-books = Address books

contacts-rename-or-delete-the-servers-address = Rename or delete the server's address books.

contacts-show = Show

contacts-new-contacts-go-here = { $name } (new contacts go here)

contacts-rename = Rename

contacts-delete = Delete

contacts-the-server-keeps-mb-of-yours = { $used } MB used, { $left } MB left.

contacts-rename-uses-the-name-written-in = Rename uses the name in the field above.

contacts-new-contact = New contact

contacts-edit-contact = Edit contact

contacts-new-contact-2 = New Contact

contacts-edit-contact-2 = Edit Contact

contacts-name = Name

contacts-email-addresses = Email addresses

contacts-phone-numbers = Phone numbers

contacts-organization = Organization

contacts-note = Note

contacts-postal-addresses = Postal addresses

contacts-birthday = Birthday

contacts-job-title = Job title

contacts-nicknames = Nicknames

contacts-web-and-chat = Web and chat

contacts-anniversary = Anniversary

contacts-members-makes-it-a-group = Members (makes it a group)

contacts-saved-to-your-contacts-server = Saved to your contacts server.

contacts-saved-on-this-computer = Saved on this device.

contacts-save = Save

contacts-cancel = Cancel

contacts-no-contacts-yet = No contacts yet.

contacts-no-one-matches = No one matches.

contacts-search-the-server = Search the server

contacts-people = People

contacts-showing-200-of-type-to-narrow = Showing 200 of { $total }. Type to narrow them down.

# When the server hasn't been read yet ("Read never")
contacts-never = never

contacts-more-address-books = More Address Books

contacts-add-another-account = Add another account's contacts beside these: a mail account's provider, signed in as it already is, or another contacts server.

contacts-add-address-books = Add Address Books

contacts-address-book-removed = Address book removed

contacts-remove = Remove

contacts-source-caption = { $kind ->
        [google] Google Contacts · Read { $synced }
        [proton] Proton Contacts · Read { $synced }
        [exchange] Exchange · Read { $synced }
        [jmap] JMAP · Read { $synced }
        [ldap] Directory (LDAP) · Read { $synced }
       *[carddav] CardDAV · Read { $synced }
    }

contacts-delete-address-book-title = Delete Address Book?

contacts-delete-address-book-body = “{ $name }” and every contact in it are deleted from the server. This can't be undone.

contacts-delete-contact-title = Delete Contact?

contacts-delete-contact-body = “{ $name }” is deleted from your contacts. This can't be undone.

contacts-server-disconnected = Contacts server disconnected

contacts-imported-removed = Imported contacts removed

contacts-contact-deleted = Contact deleted

## The Contacts view.

contacts-contacts-settings = Contacts settings

contacts-optional = Optional

contacts-pronouns = Pronouns

contacts-grammatical-gender = Grammatical gender

contacts-gender-placeholder = feminine, masculine, neuter, common… (optional)

contacts-grammatical-gender-is-one-of = Grammatical gender is one of animate, common, feminine, inanimate, masculine or neuter.

contacts-language = Language

contacts-language-placeholder = en, de-CH… (optional)

contacts-contact-uris = Contact forms

contacts-social-profiles = Social profiles

contacts-birthplace = Birthplace

contacts-place-of-death = Place of death

contacts-date-of-death = Date of death

# Labels typed before an address or number, in the contact editor
contacts-labels-hint = Start a line with labels to file it: work: …, home: …, cell: …, pref: … for the one to use first.

contacts-alt-names = Name in other languages

contacts-alt-name-placeholder = sv: Ana Ek

# $text: what was typed
contacts-alt-name-invalid = Write a language code before the name, as in sv: { $text }

contacts-role = Role

# GENDER: a letter (M, F, O, N, U), then how they describe it
contacts-sex = Gender

contacts-sex-placeholder = M, F, O, N or U; then their words (optional)

contacts-categories = Tags

contacts-category-placeholder = Tag

contacts-langs = Languages they speak

# $text: what was typed
contacts-language-invalid = { $text } isn't a language code, such as en or de-CH.

contacts-tz = Time zone

contacts-tz-placeholder = Europe/Stockholm or +01:00 (optional)

# Where they are on the map
contacts-geo = Position

contacts-geo-placeholder = 59.33, 18.07 (optional)

contacts-geo-invalid = Write the position as latitude, longitude.

contacts-keys = Keys and certificates

contacts-key-placeholder = Where their key is: https://…

# A key kept in the card. $id: the end of its fingerprint
contacts-key-openpgp = OpenPGP key { $id }

# A certificate kept in the card. $id: the start of its SHA-256 fingerprint
contacts-key-smime = S/MIME certificate { $id }

contacts-key-other = Key

# $text: what was typed
contacts-key-invalid = { $text } isn't a key kept here or an address.

contacts-cal-uris = Calendars

contacts-fb-urls = Free and busy times

contacts-cal-adr-uris = Where invitations go

contacts-address-placeholder = https://…

contacts-invitations-placeholder = name@example.com

# $text: what was typed
contacts-address-invalid = { $text } isn't an address.

# RFC 6715: what they know, do and like
contacts-expertise = Expertise

contacts-expertise-placeholder = expert: chemistry (beginner, average or expert)

contacts-hobbies = Hobbies

contacts-hobby-placeholder = high: sailing (high, medium or low)

contacts-interests = Interests

contacts-interest-placeholder = medium: jazz (high, medium or low)

contacts-directories = Directories

contacts-logo = Logo

contacts-sound = Sound

contacts-media-placeholder = Its address: https://…

# A picture or sound kept in the card. $size: its size in KB
contacts-embedded-image = Picture kept in the card, { $size } KB

contacts-embedded-sound = Sound kept in the card, { $size } KB

# $text: what was typed
contacts-media-invalid = { $text } isn't kept here or an address.

contacts-address-book = Address book

contacts-all-address-books = All

## Settings → Contacts: people kept twice.

contacts-duplicates = Duplicates
contacts-duplicates-title = Duplicate contacts
contacts-duplicates-hint = Finds people kept more than once, by a shared email address, phone number or full name, in every address book.
contacts-find-duplicates = Find Duplicates
contacts-no-duplicates = No one is kept twice.
contacts-duplicates-found = { $n ->
        [one] 1 person is kept more than once. Each merges into the card shown first.
       *[other] { $n } people are kept more than once. Each merges into the card shown first.
    }
contacts-duplicates-close = Done
contacts-merge = Merge
contacts-merge-all = Merge All
contacts-merge-all-title = Merge every duplicate?
contacts-merge-all-body = { $n ->
        [one] The cards of 1 person will become one card, and the others will be deleted.
       *[other] The cards of { $n } people will each become one card, and the others will be deleted.
    }
contacts-merged = { $n ->
        [one] Merged into { $name }
       *[other] Merged { $n } cards into { $name }
    }
contacts-merged-all = { $n ->
        [one] Merged the cards of 1 person
       *[other] Merged the cards of { $n } people
    }

contacts-ldap-hint = For a directory: ldaps://ldap.example.com/dc=example,dc=com (or ldap://, which uses StartTLS), or ldap:///dc=example,dc=com to find its servers in DNS. Sign in as a DN or user@domain, with Kerberos, or with neither to read it without signing in.

contacts-ldap-kept-offline = People kept on this device

contacts-ldap-kept-offline-hint = The directory's people with an address, for suggestions as you type. Search it for anyone else.

contacts-ldap-search-only = Search only

# $n: how many people
contacts-ldap-people = { $n }

contacts-ldap-kerberos = Sign in with Kerberos

contacts-ldap-kerberos-hint = For a directory: uses this computer's Kerberos ticket (kinit, or a Windows domain sign-in) instead of a password.

contacts-ldap-live = Look up as you type

contacts-ldap-live-hint = Ask the directory for people as recipients are typed, beside those kept on this device.

contacts-ldap-live-on = The directory is asked as you type.

contacts-ldap-live-off = The directory is no longer asked as you type.

# $who: who the server says is signed in: a DN or a user name
contacts-ldap-signed-in-as = Signed in as { $who }

contacts-ldap-signed-in-as-no-one = The directory takes you for an anonymous user.

contacts-ldap-password = Directory password

contacts-ldap-password-hint = Changes it in the directory, for everything that uses it.

contacts-ldap-change-password = Change Password

contacts-ldap-current-password = Current password

contacts-ldap-new-password = New password

contacts-ldap-new-password-again = New password again

contacts-ldap-passwords-differ = The new passwords don't match.

contacts-ldap-password-changed = Password changed

# $error: what the keychain said
contacts-ldap-password-not-saved = The password was changed, but this device couldn't save it. Write it down: Picacho forgets it when you quit. { $error }

# $directory: a server and where in it people are looked for, as ldap.example.com (ou=Staff,dc=example,dc=com); $error: what the keychain said
contacts-ldap-password-not-saved-for = The new password couldn't be saved for { $directory }, which has the same sign-in. Write it down: Picacho forgets it when you quit. { $error }

contacts-ldap-password-chosen = The directory chose another password

contacts-ldap-password-chosen-hint = This is your password now. It is shown only here.

# Copies the password
contacts-ldap-password-copy = Copy

contacts-ldap-password-done = Done

# Contacts' tabs.
crm-people = People

crm-companies = Companies

crm-keep-in-touch = Keep in Touch

crm-keep-in-touch-due = Keep in Touch · { $count } due

# How often to keep in touch with someone.
crm-cadence-7 = Weekly

crm-cadence-14 = Every 2 weeks

crm-cadence-30 = Monthly

crm-cadence-90 = Every 3 months

crm-cadence-180 = Every 6 months

crm-cadence-365 = Yearly

crm-cadence-other = { $days ->
        [one] Every day
       *[other] Every { $days } days
    }

crm-off = Off

crm-never-written = Not emailed yet

crm-last-written = { $days ->
        [0] Last emailed today
        [1] Last emailed yesterday
       *[other] Last emailed { $days } days ago
    }

crm-due-today = Due today

crm-overdue = { $days ->
        [one] { $days } day overdue
       *[other] { $days } days overdue
    }

crm-due-in = { $days ->
        [one] Due in { $days } day
       *[other] Due in { $days } days
    }

crm-snooze = Snooze a Week

crm-done = Mark as In Touch

crm-stop = Stop Keeping in Touch

crm-keep-in-touch-empty = No one yet. Choose how often to keep in touch on a contact.

crm-no-companies = No companies yet. Type a domain to open one.

# A row that opens the company page of a domain typed ("Open acme.com").
crm-open-domain = Open { $domain }

crm-people-count = { $count ->
        [one] { $count } person
       *[other] { $count } people
    }

crm-everyone-at = Everyone at { $domain }

crm-all-companies = All companies

crm-conversations = Conversations

crm-meetings = Meetings

crm-company-no-people = No one here yet

crm-company-no-mail = No mail with them

crm-company-no-attachments = No attachments shared

crm-company-no-meetings = No meetings with them

## A Proton contact's sending preferences (the contact editor)

contacts-pgp = Encryption through Proton
contacts-pgp-encrypt = Encrypt mail to them
contacts-pgp-sign = Sign mail to them
contacts-pgp-scheme = Format
# Leaves a setting to Proton
contacts-pgp-default = Proton's default
contacts-pgp-always = Always
contacts-pgp-never = Never
contacts-pgp-mime = PGP/MIME
contacts-pgp-inline = Inline
contacts-pgp-pinned = A public key is pinned for them.
contacts-pgp-pins = Encrypting pins the public key Picacho has for them.
# Chooses which of the contact's addresses the settings below change
contacts-pgp-for = Settings for
contacts-pgp-all = All addresses
contacts-pgp-mime-type = Send as
contacts-pgp-mime-type-caption = Used where mail to them isn't signed or encrypted.
contacts-pgp-plain = Plain text
contacts-pgp-html = HTML

contacts-tuta-shares-lists = Tuta shares contact lists with other Tuta users, not your contacts.
contacts-tuta-list-invitations = Contact lists shared with you
contacts-tuta-list-accepted = Contact list added.

contacts-write-the-servers-address = Write the server's address first.

# Button beside Connect: signs in on the server's own page, for servers that take no password.
contacts-sign-in-with-browser = Sign In with Browser
