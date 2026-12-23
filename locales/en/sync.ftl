# Text from src/sync (the protocols: IMAP, SMTP, JMAP, POP, DAV, OAuth,
# …): mostly errors, shown when signing in, syncing or sending fails, and
# some labels and prompts. Ids name the source file. Protocol names,
# commands, header names and codes in [brackets] stay as they are.
# Variants keyed by a word ([sign-in], [copy]…) keep their keys; plural
# variants ([one], [other]) take your language's plural forms instead.

# src/sync/auth.rs

sync-auth-dns-isnt-available = DNS isn't available

sync-auth-dns-didnt-answer-in-time = DNS didn't answer in time

sync-auth-s-mail-servers-dns-records-fail = { $domain }'s mail servers' DNS records fail DNSSEC validation

sync-auth-s-dane-records-fail-dnssec-validation = { $host }'s DANE records fail DNSSEC validation, so mail to { $domain } can't be delivered securely

sync-auth-not-an-address = Not an address

# src/sync/caldav.rs

sync-caldav-the-calendar-server-didnt-list-your = The calendar server didn't list your tasks.

sync-caldav-the-server-couldnt-say-when-free = The server couldn't say when { $people } { $count ->
        [one] is
       *[other] are
    } free.

sync-caldav-the-servers-answer-couldnt-be-read = The server's answer couldn't be read.

sync-caldav-the-time-asked-about-ends-before = The time asked about ends before it starts.

sync-caldav-this-calendar-takes-at-most-guests = This calendar takes at most { $most } guests an event.

sync-caldav-this-calendar-doesnt-take-events-at = This calendar doesn't take events at that date.

sync-caldav-this-calendar-takes-at-most-repeats = This calendar takes at most { $most } repeats of an event. Give the repeats an end.

sync-caldav-the-event-has-no-identifier = The event has no identifier.

sync-caldav-this-event-is-too-large-for = This event is too large for the calendar ({ $kilobytes } KB at most). Shorten its notes or remove guests.

sync-caldav-give-the-calendar-a-name = Give the calendar a name.

sync-caldav-save-the-event-before-attaching-files = Save the event before attaching files.

sync-caldav-this-calendar-server-cant-keep-attachments = This calendar server can't keep attachments.

sync-caldav-this-event-has-as-many-attachments = This event has as many attachments as the server allows ({ $most }).

sync-caldav-this-attachment-isnt-kept-by-the = This attachment isn't kept by the calendar server.

sync-caldav-this-event-has-no-resource-name = This event has no resource name.
sync-caldav-this-calendar-server-cant-show-one-event = This calendar server can't show one event in several calendars.

sync-caldav-this-file-is-too-large-to-mb = This file is too large to attach to this event ({ $megabytes } MB at most).

sync-caldav-this-file-is-too-large-to-kb = This file is too large to attach to this event ({ $kilobytes } KB at most).

# src/sync/carddav.rs

sync-carddav-write-something-to-look-for = Write something to look for.
sync-carddav-no-resource-name = This contact has no name on the server to move it by.

sync-carddav-give-the-address-book-a-name = Give the address book a name.

sync-carddav-no-address-book-on-the-server = No address book on the server can take new contacts.

sync-carddav-this-contact-is-too-large-for = This contact is too large for the address book ({ $kilobytes } KB at most). Use a smaller photo.

# src/sync/dav.rs

sync-dav-the-servers-answer-couldnt-be-read = The server's answer couldn't be read.

sync-dav-couldnt-reach = Couldn't reach { $host }

sync-dav-the-server-is-out-of-storage = The server is out of storage for your account. Free some space there and try again.

sync-dav-the-server-didnt-accept-the-user = The server didn't accept the user name and password.

sync-dav-this-was-changed-on-the-server = This was changed on the server meanwhile. Read it again and try again.

sync-dav-the-server-sent-picacho-to-an = The server sent Picacho to an address without encryption.

sync-dav-the-server-sent-picacho-to-outside = The server sent Picacho to { $host }, outside its domain; enter that address instead if it's right.

sync-dav-the-server-redirected-too-many-times = The server redirected too many times.

sync-dav-this-server-doesnt-say-where-your = This server doesn't say where your collections go.

sync-dav-this-server-cant-say-when-people = This server can't say when people are free (no scheduling outbox).

sync-dav-the-server-refused = The server refused { $properties }.

sync-dav-the-server-didnt-say-the-saved = The server didn't say the saved version's ETag.

sync-dav-the-server-didnt-accept-the-new = The server didn't accept the new name or colour.

sync-dav-this-server-has-no-scheduling-inbox = This server has no scheduling inbox.

sync-dav-the-server-has-no-room-for = The server has no room for this attachment.

sync-dav-the-server-didnt-change-the-attachment = The server didn't change the attachment ({ $status }).

sync-dav-a-copy-or-move-stays-on = A copy or move stays on one server.

sync-dav-the-server-didnt-all-of-it = { $action ->
        [copy] The server didn't copy all of it.
       *[move] The server didn't move all of it.
    }

sync-dav-the-server-didnt-say-the-locks = The server didn't say the lock's token.
sync-dav-someone-else-is-editing-this-on = Someone else is editing this on the server. Try again once they're done.

sync-dav-the-servers-answer-is-too-large = The server's answer is too large.

sync-dav-the-servers-changes-came-without-a = The server's changes came without a sync token.

sync-dav-enter-the-servers-address = Enter the server's address.

sync-dav-the-servers-address-isnt-valid = The server's address isn't valid.

sync-dav-the-servers-address-must-start-with = The server's address must start with https://.

sync-dav-this-server-doesnt-list-any-for = This server doesn't list any for your account.

sync-dav-nothing-was-found-on-the-server = Nothing was found on the server for your account.

sync-dav-the-server-no-longer-knows-what = The server no longer knows what changed since the last sync.

sync-dav-the-server = the server

sync-dav-another-server = another server

sync-dav-this-file-is-larger-than-the = This file is larger than the calendar server takes.

sync-dav-this-event-has-as-many-attachments = This event has as many attachments as the server allows.

sync-dav-that-attachment-is-no-longer-on = That attachment is no longer on the event. Read it again.

sync-dav-that-occurrence-isnt-part-of-the = That occurrence isn't part of the event.

sync-dav-the-calendar-server-refused-the-attachment = The calendar server refused the attachment.

sync-dav-the-server-doesnt-allow-this-change = The server doesn't allow this change.

sync-dav-another-address = another address

sync-dav-the-server-has-no-such-item = The server has no such item (404).

sync-dav-the-server-answered = The server answered { $status }.

sync-dav-the-server-is-busy-seconds = The server is busy; try again in { $seconds ->
        [one] { $seconds } second
       *[other] { $seconds } seconds
    }.

sync-dav-the-server-is-busy-minutes = The server is busy; try again in { $minutes ->
        [one] { $minutes } minute
       *[other] { $minutes } minutes
    }.

sync-dav-the-server-moved-this-to = The server moved this to { $host }.

# src/sync/dsn.rs

# What a delivery report says of one recipient.
sync-dsn-status = { $action ->
        [failed] { $recipient } couldn't be delivered.
        [delayed] { $recipient } is delayed; the server is still trying.
        [delivered] { $recipient } was delivered.
        [relayed] { $recipient } was passed on to a server that doesn't report delivery.
        [expanded] { $recipient } was delivered and passed on to other addresses.
        [transferred] { $recipient } was passed on to another server that tracks mail.
        [opaque] { $recipient } may or may not have reached this server; it won't say.
       *[other] { $recipient } has an unknown status.
    }

# The same for a failure or delay, with the reason.
sync-dsn-status-why = { $action ->
        [failed] { $recipient } couldn't be delivered: { $why }.
       *[delayed] { $recipient } is delayed; the server is still trying: { $why }.
    }

# src/sync/fido.rs

sync-fido-proton-didnt-say-which-security-keys = Proton didn't say which security keys to use.

sync-fido-proton-sent-no-challenge = Proton sent no challenge.

sync-fido-proton-didnt-name-itself-for-the = Proton didn't name itself for the key.

sync-fido-proton-asked-for-a-security-key = Proton asked for a security key for { $rp_id }, which isn't Proton.

sync-fido-this-security-key-is-locked-after = This security key is locked after too many wrong PINs. Unplug it and plug it in again, or reset it.

sync-fido-the-security-key-wasnt-touched-in = The security key wasn't touched in time. Try again.

sync-fido-using-the-security-key-was-cancelled = Using the security key was cancelled.

sync-fido-picacho-isnt-allowed-to-use-bluetooth = Picacho isn't allowed to use Bluetooth or USB security keys here. Allow it in the system settings and try again.

sync-fido-a-passkey-on-another-device-needs = A passkey on another device needs Bluetooth on, here and there, to know it's nearby. Turn Bluetooth on (and allow Picacho to use it in Settings → Privacy & Security → Bluetooth), or use a security key.

sync-fido-a-passkey-on-a-phone-needs = A passkey on a phone needs Bluetooth on this computer, to know the phone is nearby. Turn Bluetooth on, or use a security key.

sync-fido-that-key-or-passkey-isnt-registered = That key or passkey isn't registered with this Proton account. Use another, or the code from your authenticator app.

sync-fido-the-connection-to-the-security-key = The connection to the security key was lost. Keep it in place until it's done, and try again.

sync-fido-the-security-key-or-passkey-didnt = The security key or passkey didn't work ({ $error }).

sync-fido-windows-hello-isnt-available-on-this = Windows Hello isn't available on this version of Windows.

sync-fido-that-security-key-couldnt-be-used = That security key couldn't be used. Keep it in place until it's done, or try another.

sync-fido-no-security-key-was-found-plug = No security key was found. Plug one in and try again.

sync-fido-flatpak-cant-see-security-keys = No security key was found: this Flatpak can't see USB security keys unless you let it see your devices. Run `flatpak override --user --device=all tech.pinal.picacho`, start Picacho again, and try again.

sync-fido-sign-in-cancelled = Sign-in cancelled.
sync-fido-use-a-security-key-here = Use a security key here.

sync-fido-your-phone-didnt-connect-in-time = Your phone didn't connect in time. Try again, with Bluetooth on on both devices.

sync-fido-proton-named-itself-oddly-for-the = Proton named itself oddly for the key.

sync-fido-windows-hello-stopped-unexpectedly = Windows Hello stopped unexpectedly ({ $error }).

sync-fido-that-security-key-couldnt-be-used-2 = That security key couldn't be used. Hold it in place until it's done, or try another.

sync-fido-use-a-security-key = Use a security key

sync-fido-use-a-passkey = Use a passkey

sync-fido-use-a-passkey-on-another-device = Use a passkey on another device

sync-fido-use-a-passkey-on-your-phone = Use a passkey on your phone

sync-fido-use-a-passkey-or-security-key = Use a passkey or security key

sync-fido-connecting-to-your-phone = Connecting to your phone…

sync-fido-confirm-the-sign-in-on-your = Confirm the sign-in on your phone.

sync-fido-talking-to-your-phone = Talking to your phone…

sync-fido-that-pin-isnt-right-enter-your = That PIN isn't right. Enter your security key's PIN.

sync-fido-this-security-key-has-a-pin = This security key has a PIN. Enter it to use the key.

sync-fido-that-pin-isnt-the-right-length = That PIN isn't the right length. Enter your security key's PIN.

sync-fido-plug-in-your-security-key-or = Plug in your security key, or turn on NFC to hold it against your phone…

sync-fido-plug-in-your-security-key = Plug in your security key…

sync-fido-keep-holding-your-security-key = Keep holding your security key…

sync-fido-that-security-key-couldnt-be-used-3 = That security key couldn't be used.

sync-fido-the-security-key-didnt-sign-in = The security key didn't sign in.

# src/sync/forwarding.rs

sync-forwarding-enter-the-servers-address-like-https = Enter the server's address, like https://…

sync-forwarding-the-server-must-use-https = The server must use https://.

sync-forwarding-enter-an-api-key = Enter an API key.

sync-forwarding-the-api-key-has-a-line = The API key has a line break in it.

sync-forwarding-could-not-reach = Couldn't reach { $label }

sync-forwarding-did-not-accept-the-api-key = { $label } didn't accept the API key. Check it and try again.

sync-forwarding-answered = { $label } answered { $status }{ $detail }

sync-forwarding-sent-a-reply-picacho-cant-read = { $label } sent a reply Picacho can't read

sync-forwarding-firefox-relay-sent-an-unexpected-reply = Firefox Relay sent an unexpected reply

sync-forwarding-simplelogin-wont-make-more-aliases-on = SimpleLogin won't make more aliases on this plan.

sync-forwarding-simplelogin-no-longer-offers-that-domain = SimpleLogin no longer offers that domain. Choose another.

sync-forwarding-simplelogin-has-no-mailbox-to-forward = SimpleLogin has no mailbox to forward the alias to

sync-forwarding-the-new-alias-was-made-but = The new alias was made, but its address was missing from the reply

sync-forwarding-answered-2 = { $label } answered { $status }

sync-forwarding-simplelogin-did-not-change-the-alias = SimpleLogin didn't change the alias

sync-forwarding-only-simplelogin-has-reverse-aliases = Only SimpleLogin has reverse aliases

sync-forwarding-listing-the-reverse-aliases-failed = Listing the reverse aliases failed

sync-forwarding-only-simplelogin-lists-an-aliass-activity = Only SimpleLogin lists an alias's activity

sync-forwarding-reading-the-aliass-activity-failed = Reading the alias's activity failed

sync-forwarding-only-simplelogin-contacts-can-be-blocked = Only SimpleLogin contacts can be blocked

sync-forwarding-simplelogin-did-not-say-whether-the = SimpleLogin didn't say whether the contact is blocked

sync-forwarding-only-simplelogin-contacts-can-be-deleted = Only SimpleLogin contacts can be deleted

sync-forwarding-simplelogin-did-not-give-an-address = SimpleLogin didn't give an address for the contact

sync-forwarding-firefox-relay-aliases-have-no-display = Firefox Relay aliases have no display name

sync-forwarding-firefox-relay-aliases-cant-be-pinned = Firefox Relay aliases can't be pinned

sync-forwarding-an-alias-needs-somewhere-to-forward = An alias needs somewhere to forward to.

sync-forwarding-firefox-relay-forwards-to-your-accounts = Firefox Relay forwards to your account's address

sync-forwarding-only-simplelogin-encrypts-forwarded-mail-per = Only SimpleLogin encrypts forwarded mail per alias

sync-forwarding-simplelogin-did-not-give-an-address-2 = SimpleLogin didn't give an address for writing to { $contact }

# src/sync/gss.rs

sync-gss-kerberos-sign-in-failed-get-a = Kerberos sign-in failed: { $detail }. Get a ticket for your realm first (kinit, or sign in to your domain), then try again.

sync-gss-this-computer-has-no-kerberos-gss = This computer has no Kerberos (GSS-API) library{ $detail }. Install your system's Kerberos package (krb5 or heimdal).

sync-gss-the-kerberos-library-lacks = The Kerberos library lacks { $function }

sync-gss-the-kerberos-library-doesnt-name-host = The Kerberos library doesn't name host-based services

sync-gss-the-kerberos-library-has-no-host = The Kerberos library has no host-based service name type.

sync-gss-the-kerberos-sign-in-was-already = The Kerberos sign-in was already complete.

sync-gss-the-servers-kerberos-answer-was-replayed = The server's Kerberos answer was replayed or out of order; not signed in.

sync-gss-the-server-didnt-prove-it-is = The server didn't prove it is the service it claims to be (no Kerberos mutual authentication); not signed in.

sync-gss-the-kerberos-sign-in-has-no = The Kerberos sign-in has no integrity protection; not signed in.

sync-gss-the-kerberos-sign-in-isnt-complete = The Kerberos sign-in isn't complete.

sync-gss-the-servers-kerberos-message-couldnt-be = The server's Kerberos message couldn't be read: { $error }

sync-gss-picacho-couldnt-sign-its-kerberos-answer = Picacho couldn't sign its Kerberos answer: { $error }

sync-gss-the-servers-kerberos-message-couldnt-be-2 = The server's Kerberos message couldn't be read (SSPI { $status }).

sync-gss-the-servers-kerberos-message-couldnt-be-3 = The server's Kerberos message couldn't be read.

sync-gss-picacho-couldnt-sign-its-kerberos-answer-2 = Picacho couldn't sign its Kerberos answer (SSPI { $status }).

sync-gss-kerberos-sign-in-isnt-available-on = Kerberos sign-in isn't available on phones and tablets.

sync-gss-windows-has-no-kerberos-credentials-for = Windows has no Kerberos credentials for you (SSPI { $status })

sync-gss-sspi-refused = SSPI refused ({ $status })

# src/sync/ical.rs

sync-ical-this-invitation-has-no-identifier-to = This invitation has no identifier to answer.

sync-ical-this-invitation-doesnt-say-who-to = This invitation doesn't say who to answer.

sync-ical-the-time-proposed-ends-before-it = The time proposed ends before it starts.

sync-ical-accepted = Accepted

sync-ical-tentatively-accepted = Tentatively accepted

sync-ical-declined = Declined

sync-ical-invitation = Invitation

sync-ical-delegated = Delegated

sync-ical-completed = Completed

sync-ical-in-progress = In progress
# A task reply's subject starts with this: the assignee couldn't do it
sync-ical-failed = Failed

sync-ical-join = Join
sync-ical-join-meeting = Join Meeting
sync-ical-join-service = Join { $service }

sync-ical-where = Where

sync-ical-categories = Categories

sync-ical-travel-time = Travel time

# How long it takes to get to an event, before it starts. $minutes: a number
sync-ical-travel-minutes = { $minutes } min

sync-ical-privacy = Privacy

sync-ical-confidential = Confidential

sync-ical-private = Private

sync-ical-min-before = { $how ->
        [email] email { $minutes } min before
        [sound] sound { $minutes } min before
       *[other] other { $minutes } min before
    }

sync-ical-min-after = { $how ->
        [email] email { $minutes } min after
        [sound] sound { $minutes } min after
       *[other] other { $minutes } min after
    }

# A reminder ("Email 10 min before") that comes again
sync-ical-more-every-min = { $reminder }, { $repeat } more every { $minutes } min

sync-ical-reminders = Reminders

sync-ical-location-reminders = Reminders at a place

# $places names one or more places.
sync-ical-on-arriving = On arriving at { $places }

sync-ical-on-leaving = On leaving { $places }

sync-ical-on-connecting = On connecting to the car

sync-ical-on-disconnecting = On leaving the car

# A reminder's text where it has none of its own.
sync-ical-reminder = Reminder

sync-ical-formatted-notes = Formatted notes

sync-ical-not-a-description = That address doesn't give a description to show.

sync-ical-all-day = { $date }, all day

# How an event repeats (“Every 2 weeks on Monday, Wednesday, until
# Dec 24, 2026”), built from the messages below: sync-ical-every, then its
# details, each joined by sync-ical-repeat-detail or sync-ical-repeat-end
# (their order: the months, the days, then the end). Word and number keys
# ([day], [1], [-1]) stay; add plural forms ([one], [few]…) where your
# language needs them.

sync-ical-every = { $unit ->
        [day] { $interval ->
            [1] Every day
           *[other] Every { $interval } days
        }
        [week] { $interval ->
            [1] Every week
           *[other] Every { $interval } weeks
        }
        [month] { $interval ->
            [1] Every month
           *[other] Every { $interval } months
        }
       *[year] { $interval ->
            [1] Every year
           *[other] Every { $interval } years
        }
    }

sync-ical-month-name = { $month ->
        [1] January
        [2] February
        [3] March
        [4] April
        [5] May
        [6] June
        [7] July
        [8] August
        [9] September
        [10] October
        [11] November
       *[12] December
    }

sync-ical-in-months = in { $months }

# $pos: which of them in the month or year (-1 the last).
sync-ical-on-the-nth-kind-of-day = on { $pos ->
        [-1] the last
        [1] the first
        [2] the second
        [3] the third
        [4] the fourth
       *[other] the { $pos }th
    } { $kind ->
        [weekday] weekday
       *[weekend] weekend day
    }

sync-ical-weekday-name = { $day ->
        [0] Monday
        [1] Tuesday
        [2] Wednesday
        [3] Thursday
        [4] Friday
        [5] Saturday
       *[6] Sunday
    }

# $pos: which of them in the month or year (0 every one, -1 the last).
sync-ical-nth-weekday = { $pos ->
        [0] { $day }
        [-1] the last { $day }
        [1] the first { $day }
        [2] the second { $day }
        [3] the third { $day }
        [4] the fourth { $day }
       *[other] { $day } #{ $pos }
    }

sync-ical-month-day = { $kind ->
        [last] the last day
        [before-end] { $before_end ->
            [one] { $before_end } day before the end
           *[other] { $before_end } days before the end
        }
       *[day] day { $day }
    }

sync-ical-on-days = on { $days }

sync-ical-times = { $count ->
        [one] { $count } time
       *[other] { $count } times
    }

sync-ical-until = until { $date }

# How often an event repeats ("Every week") and one detail of it ("on
# Monday", "in March", "on the first weekday"), as one phrase. More details
# are joined one at a time.
sync-ical-repeat-detail = { $repeat } { $detail }

# How often an event repeats and when it stops ("5 times", "until Nov 26,
# 2026"), as one phrase
sync-ical-repeat-end = { $repeat }, { $end }

# src/sync/imap.rs

sync-imap-imap-tls-handshake-failed = IMAP TLS handshake failed: { $error }

sync-imap-doesnt-offer-kerberos-sign-in-auth = { $host } doesn't offer Kerberos sign-in (AUTH=GSSAPI). Turn off Kerberos for this account to use a password.

sync-imap-offers-no-sign-in-method-picacho = { $host } offers no sign-in method Picacho supports.

sync-imap-imap-authentication-failed = IMAP authentication failed
sync-imap-session-cant-send-command = That command can't be sent to the server.
sync-imap-session-idle-refused = The server refused to wait for new mail (IDLE).
sync-imap-session-cant-send-sign-in = The sign-in name or password can't be sent to this server.
sync-imap-session-sign-in-too-many-steps = Signing in took too many steps.

sync-imap-the-server-refused-the-token = The server refused the token ({ $reason })

sync-imap-imap-server-rejected-connection = IMAP server rejected connection

sync-imap-the-imap-server-refused-capability = The IMAP server refused CAPABILITY

sync-imap-the-imap-servers-reply-is-too = The IMAP server's reply is too long

sync-imap-the-imap-server-closed-the-connection = The IMAP server closed the connection

sync-imap-is-no-longer-on-the-server = “{ $name }” is no longer on the server.

sync-imap-is-one-of-the-mailboxs-standard = “{ $name }” is one of the mailbox's standard folders and can't be deleted.

sync-imap-has-folders-inside-it-delete-those = “{ $name }” has folders inside it. Delete those first.

sync-imap-enter-a-name-for-the-folder = Enter a name for the folder.

sync-imap-folder-names-cant-contain-line-breaks = Folder names can't contain line breaks or control characters.

sync-imap-folder-names-cant-contain-or = Folder names can't contain * or %.

sync-imap-folder-names-cant-contain = Folder names can't contain “{ $delimiter }”.

sync-imap-that-folder-name-is-too-long = That folder name is too long.

sync-imap-is-the-name-of-a-standard = “{ $label }” is the name of a standard folder. Choose another name.

sync-imap-theres-already-a-folder-named-there = There's already a folder named “{ $label }” there.

sync-imap-is-no-longer-on-the-server-2 = “{ $folder }” is no longer on the server.

sync-imap-folders-cant-be-made-inside = Folders can't be made inside “{ $folder }”.

sync-imap-the-server-doesnt-allow-folders-inside = The server doesn't allow folders inside “{ $folder }”.

sync-imap-is-one-of-the-mailboxs-standard-2 = “{ $folder }” is one of the mailbox's standard folders and can't be renamed.

sync-imap-all-mail-is-not-a-folder = All Mail isn't a folder on the server.

sync-imap-the-server-has-no-folder = The server has no { $label } folder.

sync-imap-invalid-imap-starttls-response = Invalid IMAP STARTTLS response

sync-imap-imap-starttls-was-rejected-credentials-were = IMAP STARTTLS was refused; your password wasn't sent

sync-imap-preauth-before-starttls = The IMAP server skipped STARTTLS (PREAUTH), so Picacho closed the unencrypted connection

sync-imap-unexpected-data-following-starttls = Unexpected data following STARTTLS

sync-imap-rights-are-written-as-letters-rfc = Rights are written as letters (RFC 4314 §2.1), such as “lrs”.

sync-imap-enter-a-name-for-the-label = Enter a name for the label.

sync-imap-labels-on-this-server-cant-contain = Labels on this server can't contain spaces, accents or ( ) {"{"} {"}"} % * " \ ]. Try “{ $suggestion }”.

sync-imap-is-used-by-mail-apps-themselves = “{ $label }” is used by mail apps themselves. Choose another name.

sync-imap-is-one-of-gmails-own-labels = “{ $label }” is one of Gmail's own labels.

sync-imap-invalid-mailbox-name-from-the-server = Invalid mailbox name from the server

sync-imap-the-server-did-not-supply-a = The server sent no valid UIDVALIDITY; mail here is kept.

sync-imap-invalid-imap-fetch = Invalid IMAP FETCH

sync-imap-invalid-imap-response = Invalid IMAP response

sync-imap-the-message-is-too-large-for = The message is too large for this server.

sync-imap-a-folder-with-that-name-already = A folder with that name already exists.

sync-imap-that-folder-doesnt-exist-on-the = That folder doesn't exist on the server any more.

sync-imap-the-folder-doesnt-exist-on-the = The folder doesn't exist on the server; make it first.

sync-imap-this-account-isnt-allowed-to-do = This account isn't allowed to do that here.

sync-imap-someone-or-something-else-is-using = Someone or something else is using that folder now; try again shortly.

sync-imap-the-server-cant-do-that-its = The server can't do that (its rules don't allow it).

sync-imap-that-goes-past-one-of-the = That goes past one of the server's limits.

sync-imap-some-of-those-messages-were-deleted = Some of those messages were deleted meanwhile.

sync-imap-the-server-says-that-folder-is = The server says that folder is damaged; ask its administrator.

sync-imap-the-server-failed-try-again-later = The server failed; try again later.

sync-imap-the-server-wants-an-encrypted-connection = The server wants an encrypted connection for that.

sync-imap-the-server-asks-you-to-contact = The server asks you to contact its administrator.

sync-imap-delete-the-folders-inside-it-first = Delete the folders inside it first.

sync-imap-that-folder-can-only-be-read = That folder can only be read, not changed.

sync-imap-this-folder-cant-keep-message-numbers = This folder can't keep message numbers; it may be read again whole.

sync-imap-the-server-cant-search-for-text = The server can't search for text in that alphabet.

# src/sync/imap_ext.rs

sync-imap-ext-the-server-only-accepts-utf-8 = The server only accepts UTF-8 sessions and refused to enable one.

sync-imap-ext-the-server-only-accepts-utf-8-2 = The server only accepts UTF-8 sessions and didn't enable one.

sync-imap-ext-invalid-imap-sequence-set = Invalid IMAP sequence set

sync-imap-ext-invalid-imap-uid-0 = Invalid IMAP UID 0

sync-imap-ext-the-servers-search-result-is-too = The server's search result is too large

sync-imap-ext-invalid-imap-search = Invalid IMAP search

sync-imap-context-no-result = The IMAP server sent no result for a search it keeps current

sync-imap-context-invalid-update = Invalid IMAP search update

sync-imap-ext-invalid-imap-uid-in-search-response = Invalid IMAP UID in search response

sync-imap-ext-invalid-imap-sort-response = Invalid IMAP SORT response

sync-imap-ext-invalid-imap-thread-response = Invalid IMAP THREAD response

sync-imap-ext-invalid-metadata-entry = Invalid METADATA entry

sync-imap-ext-the-server-didnt-describe-this-messages = The server didn't describe this message's parts.

sync-imap-ext-invalid-imap-section = Invalid IMAP section

sync-imap-ext-this-part-is-larger-than-picacho = This part is larger than Picacho downloads ({ $megabytes } MB).

sync-imap-ext-the-message-no-longer-exists-on = The message no longer exists on the server

sync-imap-ext-the-server-named-an-invalid-transfer = The server named an invalid transfer encoding.

sync-imap-ext-this-connection-cant-send-text-with = This connection can't send text with accents to the server's search.
sync-imap-extra-this-connection-cant-send-this-note = This connection can't send a note of several lines, or with accents, to the server.

# src/sync/jmap.rs

sync-jmap-the-jmap-server-sent-picacho-on = The JMAP server sent Picacho on to { $target } without https://, so it wasn't followed.

sync-jmap-the-jmap-server-sent-picacho-on-2 = The JMAP server sent Picacho on to { $target }; enter that as the server instead.

sync-jmap-jmap-failed = { $what ->
        [sign-in] JMAP sign-in failed
        [download] JMAP download failed
        [upload] JMAP upload failed
        [event-stream] JMAP event stream failed
       *[request] JMAP request failed
    }

sync-jmap-the-jmap-server-answered = The JMAP server answered { $status }: { $detail }

sync-jmap-enter-your-password-or-api-token = Enter your password or API token.

sync-jmap-your-sign-in-expired-reconnect-the = Your sign-in expired. Reconnect the account.

sync-jmap-the-jmap-server-redirected-without-saying = The JMAP server redirected without saying where.

sync-jmap-the-jmap-server-didnt-accept-the = The JMAP server didn't accept the sign-in. Check the password, or use an API token if the server asks for one.

sync-jmap-doesnt-offer-jmap-no-well-known = { $host } doesn't offer JMAP (no /.well-known/jmap).

sync-jmap-couldnt-read-the-jmap-servers-session = Couldn't read the JMAP server's session.

sync-jmap-the-jmap-servers-session-isnt-json = The JMAP server's session isn't JSON Picacho can read.

sync-jmap-the-jmap-server-redirected-too-many = The JMAP server redirected too many times.

sync-jmap-this-jmap-server-doesnt-offer-mail = This JMAP server doesn't offer mail.

sync-jmap-this-jmap-account-has-no-mail = This JMAP account has no mail.

sync-jmap-this-shared-mail-account-is-no = This shared mail account is no longer shared with you.

sync-jmap-the-jmap-session-has-no = The JMAP session has no { $key }.

sync-jmap-the-jmap-sessions-isnt-an-address = The JMAP session's { $key } isn't an address.

sync-jmap-the-jmap-servers-doesnt-use-https = The JMAP server's { $key } doesn't use https://.

sync-jmap-this-jmap-server-takes-only-method = { $max_calls ->
    [one] This JMAP server takes one method call at a time.
   *[other] This JMAP server takes only { $max_calls } method calls at a time.
}

sync-jmap-this-request-is-larger-than-the = This request is larger than the JMAP server takes ({ $max_request } bytes at most).

sync-jmap-the-jmap-server-no-longer-accepts = The JMAP server no longer accepts the sign-in.

sync-jmap-couldnt-read-the-jmap-servers-reply = Couldn't read the JMAP server's reply.

sync-jmap-the-jmap-servers-reply-isnt-json = The JMAP server's reply isn't JSON.

sync-jmap-the-jmap-servers-reply-has-no = The JMAP server's reply has no method responses.

sync-jmap-the-jmap-server-didnt-answer = The JMAP server didn't answer { $name }.

sync-jmap-the-jmap-servers-mailboxes-arent-in = The JMAP server's mailboxes aren't in a form Picacho can read.

sync-jmap-this-server-takes-folder-names-of = This server takes folder names of up to { $max_size_mailbox_name } bytes.

sync-jmap-this-server-makes-new-folders-only = This server makes new folders only inside others.

sync-jmap-you-may-not-make-folders-inside = You may not make folders inside “{ $name }”.

sync-jmap-this-server-takes-folders-only-deep = This server takes folders only { $most } deep.

sync-jmap-this-server-cant-sort-mail-so = This server can't sort mail that way.

sync-jmap-the-server-didnt-make-the-folder = The server didn't make the folder: { $error }

sync-jmap-the-server-didnt-say-which-folder = The server didn't say which folder it made.

sync-jmap-you-may-not-the-folder = { $what ->
        [rename] You may not rename the folder “{ $name }”.
        [move] You may not move the folder “{ $name }”.
       *[subscribe] You may not subscribe to the folder “{ $name }”.
    }

sync-jmap-the-server-didnt-the-folder = { $what ->
        [rename] The server didn't rename the folder: { $error }
        [move] The server didn't move the folder: { $error }
       *[subscribe] The server didn't subscribe to the folder: { $error }
    }

sync-jmap-you-may-not-delete-the-folder = You may not delete the folder “{ $name }”.

sync-jmap-the-folder-still-has-mail-in = The folder still has mail in it. Move or delete its mail first.

sync-jmap-the-folder-has-folders-inside-it = The folder has folders inside it. Delete those first.

sync-jmap-the-server-didnt-delete-the-folder = The server didn't delete the folder: { $error }

sync-jmap-the-jmap-server-didnt-answer-the = The JMAP server didn't answer the query.

sync-jmap-the-jmap-servers-messages-arent-in = The JMAP server's messages aren't in a form Picacho can read.

sync-jmap-you-may-not-put-messages-in = You may not put messages in the folder “{ $name }”.

sync-jmap-the-server-didnt-change = The server didn't change { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }: { $reasons }

sync-jmap-the-server-didnt-delete = The server didn't delete { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }: { $reasons }

sync-jmap-message-no-longer-exists-on-the = Message no longer exists on the server

sync-jmap-this-folder-is-no-longer-on = This folder is no longer on the server.

sync-jmap-this-jmap-server-doesnt-share-folders = This JMAP server doesn't share folders: it has no directory of people.

# $error: what the server said
sync-jmap-the-server-didnt-share-the-folder = The server didn't share the folder: { $error }

sync-jmap-message-exceeds-the-download-limit = Message exceeds the download limit.

sync-jmap-jmap-download-failed = JMAP download failed

sync-jmap-the-jmap-download-address-isnt-an = The JMAP download address isn't an address.

sync-jmap-the-jmap-server-redirected-the-download = The JMAP server redirected the download without saying where.

sync-jmap-the-jmap-server-redirected-the-download-2 = The JMAP server redirected the download to an address that isn't https://.

sync-jmap-the-jmap-server-redirected-the-download-3 = The JMAP server redirected the download too many times.

sync-jmap-the-message-is-larger-than-the = The message is larger than the server accepts.
sync-jmap-this-jmap-server-takes-no-uploads = This JMAP server takes no uploads.
sync-jmap-this-jmap-server-offers-no-downloads = This JMAP server offers no downloads.
sync-jmap-this-jmap-server-keeps-no-files = This JMAP server keeps no files.
sync-jmap-the-server-didnt-keep-the-file = The server didn't keep the file: { $error }
sync-jmap-the-server-has-no-place-for-files = The server has no folder Picacho may put files in.
sync-jmap-the-file-is-too-large-to-attach = The file is too large to attach.
sync-jmap-this-jmap-server-doesnt-snooze = This JMAP server doesn't snooze mail itself.
sync-jmap-the-server-didnt-snooze = The server didn't snooze the message: { $error }

sync-jmap-couldnt-read-the-jmap-servers-answer = Couldn't read the JMAP server's answer to the upload.

sync-jmap-the-jmap-uploads-reply-isnt-json = The JMAP upload's reply isn't JSON.

sync-jmap-the-jmap-server-didnt-say-where = The JMAP server didn't say where the upload went.

sync-jmap-this-server-keeps-a-message-in = { $most ->
        [one] This server keeps a message in at most { $most } folder.
       *[other] This server keeps a message in at most { $most } folders.
    }

sync-jmap-the-attachments-are-larger-than-this = The attachments are larger than this server sends ({ $megabytes } MB at most).

sync-jmap-this-jmap-server-doesnt-send-mail = This JMAP server doesn't send mail.

sync-jmap-the-jmap-servers-identities-arent-in = The JMAP server's identities aren't in a form Picacho can read.

sync-jmap-this-jmap-server-cant-promise-this = This JMAP server can't promise this message stays encrypted all the way (it doesn't offer REQUIRETLS), so it wasn't sent. Turn off Require encryption in transit (Settings → Sending) to send it anyway.

sync-jmap-this-jmap-server-cant-hold-a = This JMAP server can't hold a message that long before sending it.

sync-jmap-the-time-to-send-is-out = The time to send is out of range.

sync-jmap-the-account-has-neither-a-drafts = The account has neither a Drafts nor a Sent folder to send from.

sync-jmap-the-jmap-server-didnt-answer-the-2 = The JMAP server didn't answer the send.

sync-jmap-the-server-didnt-send-the-message = The server didn't send the message.

sync-jmap-the-server-didnt-send-the-message-2 = The server didn't send the message: { $error }

sync-jmap-the-server-didnt-say-whether-it = The server didn't say whether it sent the message.

sync-jmap-the-server-kept-its-record-of = The server kept its record of sending: { $error }

sync-jmap-the-server-couldnt-take-the-message = The server couldn't take the message back: { $error }

sync-jmap-the-server-didnt-change-the-sending = The server didn't change the sending address: { $error }

sync-jmap-the-server-doesnt-let-this-account = The server doesn't let this account send as { $email }.

sync-jmap-the-server-didnt-add-the-sending = The server didn't add the sending address: { $error }

sync-jmap-the-server-didnt-say-which-sending = The server didn't say which sending address it added.

sync-jmap-the-server-didnt-remove-the-sending = The server didn't remove the sending address: { $error }

sync-jmap-the-jmap-servers-reading-of-the = The JMAP server's reading of the message isn't in a form Picacho can read.

sync-jmap-the-server-didnt-take-the-data = The server didn't take the data: { $error }

sync-jmap-the-server-didnt-say-where-it = The server didn't say where it kept the data.

sync-jmap-the-servers-data-isnt-base64 = The server's data isn't base64.

sync-jmap-the-servers-data-doesnt-match-its = The server's data doesn't match its digest; it was changed on the way.

sync-jmap-this-jmap-server-cant-send-read = This JMAP server can't send read receipts.

sync-jmap-the-server-didnt-send-the-read = The server didn't send the read receipt: { $error }

sync-jmap-the-jmap-servers-away-reply-isnt = The JMAP server's away reply isn't in a form Picacho can read.

sync-jmap-this-jmap-server-doesnt-offer-an = This JMAP server doesn't offer an automatic reply while away.

sync-jmap-the-server-didnt-save-the-away = The server didn't save the away reply: { $error }

sync-jmap-this-jmap-server-doesnt-push-changes = This JMAP server doesn't push changes.

sync-jmap-the-jmap-event-stream-answered = The JMAP event stream answered { $status }.

sync-jmap-the-jmap-event-stream-sent-more = The JMAP event stream sent more than an event can be.

sync-jmap-this-jmap-server-doesnt-offer-server = This JMAP server doesn't offer server filters (JMAP for Sieve Scripts).

sync-jmap-the-jmap-servers-filter-scripts-arent = The JMAP server's filter scripts aren't in a form Picacho can read.

sync-jmap-these-filters-are-larger-than-the = These filters are larger than the server keeps ({ $most } bytes at most). Remove some rules.

sync-jmap-this-server-takes-filter-names-of = This server takes filter names of up to { $most } bytes.

sync-jmap-the-filter-server-rejected-the-filters = The filter server rejected the filters: { $error }

sync-jmap-the-server-keeps-at-most-filter = The server keeps at most { $most } filter scripts, and has that many. Remove one first.

sync-jmap-the-server-didnt-save-the-filters = The server didn't save the filters: { $error }

sync-jmap-the-server-didnt-take-the-message = The server didn't take the message: { $error }

sync-jmap-the-server-didnt-say-where-the = The server didn't say where the message went.

sync-jmap-the-jmap-server-didnt-answer-2 = The JMAP server didn't answer { $method }.

sync-jmap-another-server = another server

sync-jmap-couldnt-reach-the-jmap-server = Couldn't reach the JMAP server: { $error }

sync-jmap-the-server-didnt-copy-message = The server didn't copy message { $id }: { $error }

sync-jmap-the-jmap-event-stream-went-silent = The JMAP event stream went silent.

sync-jmap-the-jmap-server-is-limiting-requests = The JMAP server is limiting requests ({ $status }); background sync waits a while.

sync-jmap-the-jmap-server-refused-the-request = The JMAP server refused the request

sync-jmap-the-jmap-server-refused-method = The JMAP server refused { $method }

sync-jmap-this-account-is-shared-with-you = This account is shared with you read-only, so it can't be changed ({ $method }).

sync-jmap-the-jmap-server-cant-say-what = The JMAP server can't say what changed ({ $method }), so everything is read again.

sync-jmap-it-changed-on-the-server-meanwhile = It changed on the server meanwhile. Look at it again and try once more.

# src/sync/jscal.rs

sync-jscal-this-jmap-server-has-no-calendars = This JMAP server has no calendars.

sync-jscal-this-jmap-server-doesnt-keep-those = This JMAP server doesn't keep those.

sync-jscal-only-calendars-and-address-books-are = Only calendars, task lists and address books are shared this way.

sync-jscal-the-server-didnt-share-it = The server didn't share it: { $error }

sync-jscal-this-jmap-server-has-no-directory = This JMAP server has no directory of people.

sync-jscal-this-jmap-server-doesnt-share = This JMAP server doesn't share calendars, task lists or address books: it has no directory of people.

sync-jscal-not-an-id-the-server-gave = That isn't an id this server gave.

sync-jscal-address-books-have-no-free-busy = Address books are shared to read, or to read and write; free/busy is a calendar's.

sync-jscal-task-lists-have-no-free-busy = Task lists are shared to read, or to read and write; free/busy is a calendar's.

sync-jscal-the-server-no-longer-has-it = The server no longer has it. Read your calendars or address books again.

sync-jscal-its-yours-already = It's yours already: share it with someone else.

sync-jscal-the-server-didnt-change-the-event = The server didn't change the event: { $error }

sync-jscal-the-server-didnt-add-the-event = The server didn't add the event: { $error }

sync-jscal-the-server-didnt-say-which-event = The server didn't say which event it added.

sync-jscal-the-server-didnt-remove-the-event = The server didn't remove the event.

sync-jscal-the-server-didnt-make-the-calendar = The server didn't make the calendar: { $error }

sync-jscal-no-calendar-id = No calendar id.

sync-jscal-this-jmap-server-has-no-contacts = This JMAP server has no contacts.

sync-jscal-the-server-didnt-change-the-contact = The server didn't change the contact: { $error }

sync-jscal-no-address-book-on-the-server = No address book on the server can take new contacts.

sync-jscal-the-server-didnt-add-the-contact = The server didn't add the contact: { $error }

sync-jscal-no-contact-id = No contact id.

sync-jscal-this-contact-isnt-on-the-jmap = This contact isn't on the JMAP server.

sync-jscal-the-server-didnt-remove-the-contact = The server didn't remove the contact.

sync-jscal-the-server-didnt-make-the-address = The server didn't make the address book: { $error }

sync-jscal-no-address-book-id = No address book id.

sync-jscal-your-calendar-server-cant-say-when = Your calendar server can't say when others are free.

sync-jscal-the-server-didnt-rename-the-calendar = The server didn't rename the calendar: { $error }

sync-jscal-the-server-didnt-delete-the-calendar = The server didn't delete the calendar: { $error }

sync-jscal-the-server-didnt-rename-the-address = The server didn't rename the address book: { $error }

sync-jscal-the-server-didnt-delete-the-address = The server didn't delete the address book: { $error }

sync-jscal-this-jmap-server-doesnt-offer-calendars = This JMAP server doesn't offer calendars.

sync-jscal-this-jmap-server-doesnt-offer-contacts = This JMAP server doesn't offer contacts.

sync-jscal-someone = Someone

sync-jscal-a-calendar = a calendar

sync-jscal-stopped-sharing-with-you = { $who } stopped sharing { $name } with you.

sync-jscal-shared-with-you = { $who } shared { $name } with you.

sync-jscal-changed-what-you-may-do-with = { $who } changed what you may do with { $name }.

sync-jscal-an-event = an event

sync-jscal-added = { $who } added { $title }.

sync-jscal-removed = { $who } removed { $title }.

sync-jscal-changed = { $who } changed { $title }.

# Said when the server refuses without saying why.
sync-jscal-refused = refused

sync-jscal-this-jmap-server-has-no-tasks = This JMAP server has no tasks.

sync-jscal-the-server-didnt-make-the-task-list = The server didn't make the task list: { $error }
sync-jscal-the-server-didnt-rename-the-task-list = The server didn't rename the task list: { $error }
sync-jscal-the-server-didnt-delete-the-task-list = The server didn't delete the task list: { $error }

sync-jscal-no-task-list-id = No task list id.

sync-jscal-the-server-didnt-change-the-task = The server didn't change the task: { $error }

sync-jscal-the-server-didnt-add-the-task = The server didn't add the task: { $error }

sync-jscal-the-server-didnt-say-which-task = The server didn't say which task it added.

sync-jscal-the-server-didnt-remove-the-task = The server didn't remove the task.

sync-jscal-you-may-not-make-task-lists = This account doesn't let you make task lists.

# Who changed what, where a task's title isn't known: "Bo changed a task."
sync-jscal-a-task = a task

sync-jscal-enter-an-email-address = Enter an email address.
sync-jscal-the-server-didnt-add-the-invitation-address = The server didn't add the address: { $error }
sync-jscal-the-server-didnt-change-the-invitation-address = The server didn't change the address: { $error }
sync-jscal-the-server-didnt-remove-the-invitation-address = The server didn't remove the address: { $error }
sync-jscal-a-shared-calendar-cant-be-the-default = A calendar shared with you can't be your default on the server.
sync-jscal-the-server-didnt-keep-the-default = The server didn't keep the default: { $error }

# src/sync/keys.rs

sync-keys-the-key-found-is-too-large = The key found is too large.

sync-keys-keys-openpgp-org-couldnt-be-reached = keys.openpgp.org couldn't be reached.

sync-keys-keys-openpgp-org-answered = keys.openpgp.org answered { $status }.

sync-keys-enter-a-keyserver-address = Enter a keyserver address.

sync-keys-that-isnt-a-valid-keyserver-address = That isn't a valid keyserver address.

sync-keys-keyservers-must-use-https-or-hkps = Keyservers must use HTTPS (or hkps://).

sync-keys-keyserver-address-has-no-host = Keyserver address has no host.

sync-keys-couldnt-be-reached = { $host } couldn't be reached.

sync-keys-answered = { $host } answered { $status }.

sync-keys-no-email-addresses-on-your-keys = No email addresses on your keys could be exported for WKD.

sync-keys-keys-openpgp-org-answered-2 = keys.openpgp.org answered { $status }: { $why }

sync-keys-keys-openpgp-org-didnt-answer-as = keys.openpgp.org didn't answer as expected.

sync-keys-keys-openpgp-org-couldnt-send-the = keys.openpgp.org couldn't send the confirmation email ({ $status }).

sync-keys-a-whole-fingerprint-is-needed-to = A whole fingerprint is needed to look up a key.

sync-keys-the-addresss-own-domain-wkd = the address's own domain (WKD)

sync-keys-the-addresss-domains-dnssec-signed-dns = the address's domain's DNSSEC-signed DNS (OPENPGPKEY)

sync-keys-the-addresss-domains-dns-openpgpkey-unverified = the address's domain's DNS (OPENPGPKEY, unverified)

sync-keys-it-refused-the-key = it refused the key

# src/sync/mime.rs

sync-mime-end-to-end-encryption = End-to-end encryption

sync-mime-encrypted-but-not-decrypted-here = Encrypted, but not decrypted here

sync-mime-standard-encryption-tls = Standard encryption (TLS)

sync-mime-not-encrypted-in-transit = Not encrypted in transit

sync-mime-not-recorded = Not recorded

# src/sync/mime/strip.rs: Delete and Detach Attachment. The two notes are
# written into the message itself, in place of the attachment removed, in
# the language of outgoing mail.

sync-mime-attachment-deleted-note = The attachment "{ $name }" ({ $size }, { $kind }) was deleted from this message on { $date }.

sync-mime-attachment-detached-note = The attachment "{ $name }" ({ $size }, { $kind }) was detached from this message on { $date } and saved as: { $path }

sync-mime-choose-attachments-to-remove = Choose the attachments to remove.

sync-mime-the-attachment-is-no-longer-in = The attachment is no longer in this message. Open the message again.

sync-mime-only-attachments-can-be-removed = Only attachments can be removed from a message, not its text.

sync-mime-the-message-couldnt-be-rewritten = The message couldn't be rewritten without its attachments; it was left as it was.

sync-mime-still-holds-files = { $name } also holds { $files }. Remove those too, or keep it.

sync-mime-formatted-version-differs = { $name } isn't the same in the text and the formatted version, so it can't be removed.

sync-mime-line-endings-cant-be-kept = A file in this message would be changed by removing another, so nothing was removed.

sync-mime-saved-file-is-incomplete = The saved file wouldn't have everything this one has, so it stays in the message. You can still save or delete it.

# src/sync/models.rs

sync-models-couldnt-reach-the-model-download = Couldn't reach the model download

sync-models-the-model-download-answered = The model download answered { $status }

sync-models-the-model-download-is-larger-than = The model download is larger than expected

sync-models-the-model-download-was-interrupted = The model download was interrupted

# src/sync/msg.rs

sync-msg-this-msg-file-couldnt-be-read = This .msg file couldn't be read.

sync-msg-this-msg-file-is-too-large = This .msg file is too large to open.

sync-msg-embedded-msg-files-are-nested-too = Embedded .msg files are nested too deeply.

sync-msg-unexpected-end-of-msg-file = Unexpected end of .msg file

sync-msg-not-a-valid-outlook-msg-file = Not a valid Outlook .msg file (missing OLE2 header).

sync-msg-unsupported-msg-sector-size = Unsupported .msg sector size.

sync-msg-unsupported-msg-mini-sector-size = Unsupported .msg mini-sector size.

sync-msg-empty-msg-directory = Empty .msg directory.

sync-msg-missing-msg-stream = Missing .msg stream

sync-msg-this-msg-file-is-larger-than = This .msg file is larger than it says.

sync-msg-sector-overflow = Sector overflow

sync-msg-truncated-msg-sector = Truncated .msg sector

sync-msg-mini-sector-overflow = Mini-sector overflow

sync-msg-an-embedded-message-in-this-msg = An embedded message in this .msg file loops back on itself.

sync-msg-truncated-compressed-rtf = Truncated compressed RTF

sync-msg-compressed-rtf-too-large = Compressed RTF too large

sync-msg-unsupported-compressed-rtf-magic = Unsupported compressed RTF magic

# src/sync/mta_sts.rs

sync-mta-sts-the-policy-gives-twice = the policy gives { $key } twice

sync-mta-sts-unknown-policy-mode = unknown policy mode { $mode }

sync-mta-sts-max-age-isnt-a-number = max_age isn't a number

sync-mta-sts-not-an-stsv1-policy = not an STSv1 policy

sync-mta-sts-the-policy-has-no-mode = the policy has no mode

sync-mta-sts-the-policy-names-no-mail-servers = the policy names no mail servers

sync-mta-sts-the-policy-has-no-max-age = the policy has no max_age

sync-mta-sts-the-policys-max-age-is-too = the policy's max_age is too large

sync-mta-sts-isnt-a-domain-name-that-can = { $domain } isn't a domain name that can publish a policy

sync-mta-sts-couldnt-fetch = couldn't fetch { $url }

sync-mta-sts-answered = { $url } answered { $status }

sync-mta-sts-isnt-plain-text = { $url } isn't plain text

sync-mta-sts-couldnt-read = couldn't read { $url }

sync-mta-sts-is-too-large = { $url } is too large

sync-mta-sts-isnt-a-domain-name = { $domain } isn't a domain name

# src/sync/oauth.rs

sync-oauth-the-servers-sign-in-keys-jwks = The server's sign-in keys (jwks_uri) aren't served over https.

sync-oauth-the-servers-sign-in-doesnt-support = The server's sign-in doesn't support PKCE with S256, which Picacho requires.

sync-oauth-the-servers-sign-in-settings-have = The server's sign-in settings have no https authorization endpoint.

sync-oauth-the-servers-sign-in-settings-have-2 = The server's sign-in settings have no https token endpoint.

sync-oauth-doesnt-offer-browser-sign-in-for = { $host } doesn't offer browser sign-in for mail apps{ $detail }. Use a password or an API token instead.

sync-oauth-the-sign-in-services-address-isnt = The sign-in service's address isn't valid.

sync-oauth-the-sign-in-services-address-must = The sign-in service's address must start with https://.

sync-oauth-its-sign-in-settings-are-for = its sign-in settings are for { $named }, not { $issuer }

sync-oauth-isnt-a-sign-in-service-picacho = { $issuer } isn't a sign-in service Picacho can use{ $detail }. Check the address with your organization.

sync-oauth-its-sign-in-settings-name-no = its sign-in settings name no issuer

sync-oauth-its-sign-in-settings-are-for-2 = its sign-in settings are for { $issuer }, not { $origin }

sync-oauth-the-server-registered-picacho-without-a = The server registered Picacho without a client id.

sync-oauth-couldnt-reach-the-server-to-register = Couldn't reach the server to register Picacho for sign-in.

sync-oauth-the-server-didnt-register-picacho-for = The server didn't register Picacho for browser sign-in.

sync-oauth-tokens-are-only-given-up-over = Tokens are only given up over https.

sync-oauth-unexpected-profile-picture-address = Unexpected profile picture address

sync-oauth-could-not-open-the-system-browser = Couldn't open the system browser

sync-oauth-sign-in-cancelled = Sign-in cancelled.

sync-oauth-sign-in-timed-out-please-try = Sign-in timed out. Try again.

sync-oauth-the-sign-in-answered-for-another = The sign-in answered for another server ({ $given }); nothing was signed in.

sync-oauth-the-sign-ins-id-token-couldnt = The sign-in's ID token couldn't be read.

sync-oauth-the-sign-ins-id-token-came = The sign-in's ID token came from another server ({ $issuer }).

sync-oauth-the-sign-ins-id-token-was = The sign-in's ID token was issued to another app.

sync-oauth-the-sign-ins-id-token-doesnt = The sign-in's ID token doesn't say which of its apps it was issued to.

sync-oauth-the-sign-ins-id-token-has = The sign-in's ID token has no expiry.

sync-oauth-the-sign-ins-id-token-has-2 = The sign-in's ID token has expired. Check this device's clock.

sync-oauth-the-sign-ins-id-token-doesnt-2 = The sign-in's ID token doesn't belong to this sign-in.

sync-oauth-the-sign-ins-id-token-names = The sign-in's ID token names no account.

sync-oauth-only-google-accounts-are-asked-for = Only Google accounts, and Outlook accounts using Microsoft Graph, are asked for more access this way.

sync-oauth-doesnt-let-mail-apps-sign-in = { $host } doesn't let mail apps sign in in the browser without registering them first. Use a password or an API token instead.

sync-oauth-your-organizations-sign-in-doesnt-let = Your organization's sign-in doesn't let mail apps register themselves. Ask your administrator for a client id for Picacho (a public client with a http://127.0.0.1 redirect) and enter it under Server settings.

sync-oauth-the-sign-in-didnt-allow-everything = The sign-in didn't allow everything Picacho asked for ({ $scopes } wasn't granted). Sign in again and allow it.

sync-oauth-could-not-reach-pinal-accounts-check = Couldn't reach Pinal Accounts. Check your connection.

sync-oauth-pinal-accounts-is-not-answering-sign = Pinal Accounts isn't answering sign-in requests.

sync-oauth-pinal-accounts-is-misconfigured = Pinal Accounts is misconfigured

sync-oauth-pinal-accounts-returned-an-unexpected-sign = Pinal Accounts returned an unexpected sign-in address.

sync-oauth-pinal-accounts-answered-for-another-account = Pinal Accounts answered for another account.

sync-oauth-has-no-pinal-mail-address-pinal = { $account } has no Pinal Mail address. Pinal Mail is for accounts made with a @{ $domain } address.

sync-oauth-pinal-did-not-let-picacho-stay = Pinal didn't let Picacho stay signed in. Try again.

sync-oauth-sign-in-failed-at-the-token = Sign-in failed at the token step ({ $status }: { $code }{ $aadsts }). Try again.

sync-oauth-provider-did-not-return-an-access = The provider sent no access token

sync-oauth-the-sign-in-issued-a-token = The sign-in issued { $kind ->
        [untyped] an untyped token
       *[other] a { $kind } token
    }, which Picacho can't use; it needs a bearer token.

sync-oauth-your-sign-in-expired-reconnect-the = Your sign-in expired. Reconnect the account.

sync-oauth-no-issuer = no issuer

sync-oauth-dav-the-servers-sign-in-settings-must-be-https = The server's sign-in settings must be read over https.

sync-oauth-dav-the-servers-sign-in-settings-are-for-another = The server's sign-in settings are for another server.

sync-oauth-dav-the-server-doesnt-take-tokens-picacho-sends = The server doesn't take sign-in tokens the way Picacho sends them.

# $host is the calendar or contacts server's name.
sync-oauth-dav-doesnt-offer-browser-sign-in = { $host } doesn't offer browser sign-in. Use a password instead.

sync-oauth-dav-doesnt-let-apps-register = The server's sign-in doesn't let apps register. Enter the client ID its administrator gave for Picacho, or use a password.

sync-oauth-dav-sign-in-to-the-server-again = Your sign-in expired. Sign in to the server again.

sync-oauth-sign-in-was-cancelled = Sign-in was cancelled.

sync-oauth-sign-in-was-declined = Sign-in was declined: { $error }

sync-oauth-sign-in-complete-you-can-return = Signed in. Return to Picacho.

sync-oauth-sign-in-could-not-be-completed = Sign-in failed. Return to Picacho and try again.

sync-oauth-none-named = none named

sync-oauth-this-pinal-account = This Pinal account

# src/sync/pop.rs

sync-pop-incomplete-or-oversized-pop3-status = Incomplete or oversized POP3 status

sync-pop-invalid-pop3-status = Invalid POP3 status

sync-pop-invalid-pop3-message-number = Invalid POP3 message number

sync-pop-invalid-pop3-command = Invalid POP3 command

sync-pop-the-server-refused-the-token = The server refused the token ({ $reason })

sync-pop-invalid-pop3-sign-in-reply = Invalid POP3 sign-in reply

sync-pop-pop3-connection-closed-unexpectedly = POP3 connection closed unexpectedly

sync-pop-incomplete-pop3-response-line = Incomplete POP3 response line

sync-pop-pop3-response-exceeds-the-download-limit = POP3 response exceeds the download limit

sync-pop-invalid-pop3-stat-reply = Invalid POP3 STAT reply

sync-pop-invalid-pop3-uidl-encoding = Invalid POP3 UIDL encoding

sync-pop-invalid-pop3-uidl = Invalid POP3 UIDL

sync-pop-invalid-pop3-uidl-entry = Invalid POP3 UIDL entry

sync-pop-invalid-pop3-uidl-identity = Invalid POP3 UIDL identity

sync-pop-duplicate-pop3-uidl-identity-or-message = Duplicate POP3 UIDL identity or message number

sync-pop-doesnt-offer-encryption-stls-on-port = { $host } doesn't offer encryption (STLS) on port { $port }; Picacho won't sign in to it. Use port 995 with TLS from the start.

sync-pop-the-pop3-server-refused-to-start = The POP3 server refused to start encryption (STLS); your password wasn't sent

sync-pop-unexpected-data-from-the-pop3-server = Unexpected data from the POP3 server before encryption started

sync-pop-pop3-tls-handshake-failed = POP3 TLS handshake failed: { $error }

sync-pop-doesnt-take-sign-in-tokens-sasl = { $host } doesn't take sign-in tokens (SASL OAUTHBEARER or XOAUTH2). Ask your organization whether its POP3 server supports single sign-on.

sync-pop-doesnt-offer-kerberos-sign-in-sasl = { $host } doesn't offer Kerberos sign-in (SASL GSSAPI). Turn off Kerberos for this account to use a password.

sync-pop-offers-no-sign-in-method-picacho = { $host } offers no sign-in method Picacho supports.

sync-pop-cant-take-a-sign-in-name = { $host } can't take a sign-in name or password with non-ASCII characters (POP3 UTF8 USER).

sync-pop-the-pop3-mailbox-is-in-use = The POP3 mailbox is in use by another session

sync-pop-the-pop3-server-limits-how-often-this = The POP3 server limits how often this account signs in

sync-pop-the-pop3-server-has-a-temporary = The POP3 server has a temporary problem

sync-pop-the-pop3-server-has-a-lasting = The POP3 server has a lasting problem

sync-pop-the-pop3-server-cant-handle-utf-8 = The POP3 server can't handle UTF-8 here

sync-pop-pop3-server-rejected-the-request = POP3 server rejected the request

# src/sync/proton.rs

sync-proton-proton-ended-this-session-sign-in = Proton ended this session. Sign in again to keep using this account.

sync-proton-this-build-has-no-pass-registration = This copy of Picacho was built without a Proton Pass registration (PICACHO_PROTON_PASS_APP_TOKEN).

sync-proton-proton-wants-to-check-that-its = Proton wants to check that it's you, and its check wasn't passed. Try again to see it.

sync-proton-proton-didnt-accept-this-app-proton = Proton didn't accept this app ({ $message }). Proton Mail Bridge still works with this account.

sync-proton-proton-refused-this-sign-in-start = Proton refused this sign-in { $step } ({ $error }). Start again with your password.

sync-proton-protons-check-was-closed-before-it = Proton's check was closed before it finished. Sign in again to try it again.

sync-proton-proton-wants-to-check-that-its-2 = Proton wants to check that it's you, which needs Microsoft Edge WebView2. Install it from go.microsoft.com/fwlink/p/?LinkId=2124703 and sign in again.

sync-proton-couldnt-find-picacho-to-show-protons = Couldn't find Picacho to show Proton's check

sync-proton-couldnt-open-a-window-for-protons = Couldn't open a window for Proton's check

sync-proton-sign-in-cancelled = Sign-in cancelled.

sync-proton-proton-wants-to-check-that-its-3 = Proton wants to check that it's you, but its check couldn't be shown here. Use Proton Mail Bridge, or sign in once at account.proton.me and try again.

sync-proton-proton-still-asks-to-check-that = Proton still asks to check that it's you after { $checks } tries. Wait a while, then sign in again.

sync-proton-proton-didnt-accept-this-email-address = Proton didn't accept this email address and password.

sync-proton-protons-sign-in-couldnt-be-verified = Proton's sign-in couldn't be verified ({ $why }). Nothing was sent; try again.

sync-proton-couldnt-sign-in-to-proton = Couldn't sign in to Proton

sync-proton-enter-the-code-from-your-authenticator = Enter the code from your authenticator app.

sync-proton-proton-didnt-accept-that-code-enter = Proton didn't accept that code. Enter the current one from your authenticator app.

sync-proton-proton-didnt-accept-that-security-key = Proton didn't accept that security key or passkey. Use one registered with this account.

sync-proton-enter-the-mailbox-password = Enter the mailbox password.

sync-proton-sign-in-to-proton-again = Sign in to Proton again.

sync-proton-this-accounts-keys-changed-at-proton = This account's keys changed at Proton (a new password?). Sign in again.

sync-proton-this-message-is-no-longer-at = This message is no longer at Proton.

sync-proton-the-keys-of-the-address-this = The keys of the address this message was sent to are locked or gone.

sync-proton-that-attachment-is-no-longer-at = That attachment is no longer at Proton.

sync-proton-proton-sent-an-attachment-key-that = Proton sent an attachment key that couldn't be read.

sync-proton-that-folder-no-longer-exists-at = That folder no longer exists at Proton.

sync-proton-this-proton-account-has-no-address = This Proton account has no address to write from.

sync-proton-the-message-couldnt-be-read-to = The message couldn't be read to save it at Proton.

sync-proton-proton-didnt-say-whether-it-kept = Proton didn't say whether it kept the message.

sync-proton-isnt-one-of-this-proton-accounts = { $from } isn't one of this Proton account's addresses.

sync-proton-couldnt-reach-proton = Couldn't reach Proton: { $why }

# $date: when Proton's Key Transparency data in this build was taken
sync-proton-kt-data-old = Key Transparency data in this build is from { $date }, too old to check against. Update Picacho.
# $address: a recipient; $why: what the check found; $count: how many recipients failed
sync-proton-kt-recipient-failed = { $count ->
    [one] Not sent: Key Transparency couldn't verify the keys Proton gave for { $address } ({ $why }).
   *[other] Not sent: Key Transparency couldn't verify the keys Proton gave for { $address } and { $count } others ({ $why }).
}

# $host: a server name; $why: the connection's error
sync-proton-pin-mismatch = { $host } answered with a certificate that isn't Proton's, so Picacho didn't connect. Something on this network may be reading your connections. ({ $why })

# $message: Proton's own words; $step: at which step, for example "at the password"
sync-proton-proton-said-http-code = Proton refused this sign-in { $step }. Proton said: “{ $message }” (HTTP { $status }, code { $code }). Start again with your password.

sync-proton-http-code = Proton refused this sign-in { $step } (HTTP { $status }, code { $code }). Start again with your password.

sync-proton-at-the-password = at the password

sync-proton-at-the-authenticator-code = at the authenticator code

sync-proton-at-the-security-key = at the security key

sync-proton-that-mailbox-password-didnt-unlock-this = That mailbox password didn't unlock this account's keys.

sync-proton-the-password-signed-in-but-didnt = The password signed in, but didn't unlock this account's keys.

sync-proton-while-unlocking-the-account = while unlocking the account

sync-proton-this-sign-in-has-ended = This sign-in has ended. Start again with your password.

# src/sync/proton_push.rs

sync-proton-push-this-copy-of-picacho-has-no = This copy of Picacho has no Firebase project for push.

sync-proton-push-couldnt-make-the-push-device-key = Couldn't make the push device key: { $error }

sync-proton-push-couldnt-start-receiving-pushes = Couldn't start receiving pushes: { $error }

# src/sync/public_net.rs

sync-public-net-the-address-leads-to-a-local = The address leads to a local network.

sync-public-net-the-servers-answer-is-too-large = The server's answer is too large.

# src/sync/sasl.rs

sync-sasl-the-server-kept-asking-for-more = The server kept asking for more during sign-in.
sync-sasl-no-sign-in-can-act-as = { $host } offers no sign-in method that can act as { $name }.

sync-sasl-the-connections-channel-binding-isnt-known = The connection's channel binding isn't known.

sync-sasl-the-servers-kerberos-sign-in-didnt = The server's Kerberos sign-in didn't offer its security layers.

sync-sasl-the-servers-kerberos-security-layer-offer = The server's Kerberos security-layer offer is malformed.

sync-sasl-the-server-requires-a-kerberos-security = The server requires a Kerberos security layer Picacho doesn't use (it offers none without one).

sync-sasl-the-servers-scram-reply-isnt-text = The server's SCRAM reply isn't text.

sync-sasl-the-server-refused-the-sign-in = The server refused the sign-in ({ $error }).

sync-sasl-the-servers-scram-reply-has-no = The server's SCRAM reply has no signature.

sync-sasl-the-servers-scram-signature-isnt-base64 = The server's SCRAM signature isn't base64.

sync-sasl-the-server-couldnt-prove-it-knows = The server couldn't prove it knows your password (SCRAM signature mismatch); not signed in.

sync-sasl-the-server-sent-an-unexpected-challenge = The server sent an unexpected { $name } challenge.

sync-sasl-the-server-didnt-prove-it-knows = The server didn't prove it knows your password (no SCRAM signature); not signed in.

sync-sasl-the-server-accepted-the-kerberos-sign = The server accepted the Kerberos sign-in before proving who it is; not signed in.

sync-sasl-the-server-accepted-before-the-sign-in-ended = The server accepted the sign-in before it had finished, without proving who it is; not signed in.

sync-sasl-kerberos-made-a-malformed-first-token = Kerberos made a malformed first token.

sync-sasl-the-servers-scram-challenge-isnt-text = The server's SCRAM challenge isn't text.

sync-sasl-the-server-refused-the-sign-in-2 = The server refused the sign-in ({ $error }).

sync-sasl-the-server-asked-for-a-scram = The server asked for a SCRAM extension Picacho doesn't know.

sync-sasl-the-servers-scram-challenge-has-no = The server's SCRAM challenge has no nonce.

sync-sasl-the-servers-scram-nonce-doesnt-extend = The server's SCRAM nonce doesn't extend Picacho's; not signed in.

sync-sasl-the-servers-scram-challenge-has-no-2 = The server's SCRAM challenge has no salt.

sync-sasl-the-servers-scram-salt-isnt-base64 = The server's SCRAM salt isn't base64.

sync-sasl-the-servers-scram-challenge-has-no-3 = The server's SCRAM challenge has no iteration count.

sync-sasl-the-servers-scram-iteration-count-isnt = The server's SCRAM iteration count isn't a number.

sync-sasl-the-server-asked-for-scram-iterations = The server asked for { $iterations } SCRAM iterations; Picacho allows up to { $max_iterations }.

sync-sasl-the-password-has-a-character-scram = The password has a character SCRAM sign-in can't use.

sync-sasl-the-servers-sign-in-challenge-isnt = The server's sign-in challenge isn't base64.

sync-sasl-it-needs = { $status }; it needs: { $scope }

# src/sync/sieve.rs

sync-sieve-the-server-named-a-filter-script = The server named a filter script with a line break in it.

sync-sieve-this-server-cant-run-another-script = This server can't run another script from Picacho's.

sync-sieve-this-server-cant-send-vacation-replies = This server can't send vacation replies.

sync-sieve-write-the-vacation-replys-message = Write the vacation reply's message.

sync-sieve-enter-dates-like-2026-12-24 = Enter dates like 2026-12-24.

sync-sieve-this-server-cant-limit-vacation-replies = This server can't limit vacation replies to dates.

sync-sieve-enter-the-time-zone-like-0100 = Enter the time zone like +0100.

sync-sieve-this-server-cant-send-vacation-replies-2 = This server can't send vacation replies more often than daily.

sync-sieve-enter-the-address-the-vacation-reply = Enter the address the vacation reply comes from.

sync-sieve-this-server-cant-keep-copies-of = This server can't keep copies of vacation replies.

sync-sieve-each-filter-needs-something-to-look = Each filter needs something to look for.

sync-sieve-this-server-cant-match-patterns-in = This server can't match patterns in filters.

sync-sieve-this-server-cant-filter-on = This server can't filter on { $label } ({ $ext }).

sync-sieve-enter-a-size-in-kilobytes-such = Enter a size in kilobytes, such as 5000.

sync-sieve-name-the-header-the-filter-looks = Name the header the filter looks at.

sync-sieve-this-server-cant-file-mail-into = This server can't file mail into folders.

sync-sieve-isnt-a-folder-filters-can-use = “{ $folder }” isn't a folder filters can use.

sync-sieve-this-server-cant-mark-mail-read = This server can't mark mail read from a filter.

sync-sieve-this-server-cant-star-mail-from = This server can't star mail from a filter.

sync-sieve-enter-the-one-address-mail-is = Enter the one address mail is sent on to.

sync-sieve-this-server-cant-send-a-copy = This server can't send a copy and keep the message too.

sync-sieve-this-server-cant-refuse-mail-from = This server can't refuse mail from a filter.

sync-sieve-this-server-cant-label-mail-from = This server can't label mail from a filter.

sync-sieve-this-server-cant-add-invitations = This server can't add invitations to the calendar from a filter.

sync-sieve-only-one-filter-can-add = Only one filter can add invitations to the calendar.

sync-sieve-a-filter-that-refuses-mail = Filters can't refuse mail and add invitations to the calendar at once.

sync-sieve-the-filter-server-closed-the-connection = The filter server closed the connection.

sync-sieve-the-filter-servers-reply-is-too = The filter server's reply is too long.

sync-sieve-the-filter-server-sent-too-much = The filter server sent too much.

sync-sieve-the-filter-server-refused-to = { $what ->
        [start-encryption] The filter server refused to start encryption: { $explain }
        [list-scripts] The filter server refused to list filter scripts: { $explain }
        [read-filters] The filter server refused to read Picacho's filters: { $explain }
        [turn-off] The filter server refused to turn the filters off: { $explain }
        [remove] The filter server refused to remove the filters: { $explain }
       *[turn-on] The filter server refused to turn the filters on: { $explain }
    }

sync-sieve-offers-no-filter-server-managesieve-on = { $host } offers no filter server (ManageSieve) on port { $port }

sync-sieve-the-filter-server-refused-the-connection = The filter server refused the connection: { $text }

sync-sieve-s-filter-server-doesnt-offer-encryption = { $host }'s filter server doesn't offer encryption (STARTTLS); Picacho won't sign in to it.

sync-sieve-unexpected-data-from-the-filter-server = Unexpected data from the filter server before encryption started.

sync-sieve-tls-with-s-filter-server-failed = TLS with { $host }'s filter server failed: { $error }

sync-sieve-the-filter-server-failed-after-starttls = The filter server failed after STARTTLS: { $text }

sync-sieve-the-filter-server-offers-no-sign = The filter server offers no sign-in method Picacho supports.

sync-sieve-the-filter-server-is-busy-try = The filter server is busy; try again later.

sync-sieve-the-filter-server-refused-the-sign = The filter server refused the sign-in: { $reply }

sync-sieve-the-filter-server-isnt-answering = The filter server isn't answering: { $explain }

sync-sieve-the-filter-server-sends-this-account = The filter server sends this account to { $host }, outside its domain; Picacho won't sign in there.

sync-sieve-this-accounts-filters-are-kept-on = This account's filters are kept on { $authority }; set it as the filter server.

sync-sieve-the-filter-server-didnt-say-what = The filter server didn't say what its filters can do.

sync-sieve-the-filter-server-cant-take-the = The filter server can't take the filters: { $explain }

sync-sieve-the-filter-server-rejected-the-filters = The filter server rejected the filters: { $explain }

sync-sieve-the-filter-server-refused-to-save = The filter server refused to save the filters: { $explain }

sync-sieve-from = From

sync-sieve-to = To

sync-sieve-to-or-cc = To or Cc
sync-sieve-cc = Cc
sync-sieve-bcc = Bcc

sync-sieve-subject = Subject

sync-sieve-mailing-list = Mailing list

sync-sieve-text = Text

sync-sieve-larger-than-kb = Larger than (KB)

sync-sieve-header = Header

sync-sieve-delivered-to = Delivered to

# How a filter compares a message's field with its text
sync-sieve-contains = contains

sync-sieve-is = is

# With * and ? standing for any text
sync-sieve-matches = matches

sync-sieve-matches-the-pattern = matches the pattern

# A choice beside contains, is and matches: the address is in the address book. Short, on a narrow button
sync-sieve-address-book = address book

sync-sieve-this-server-cant-look-in-lists = This server can't look in address books or lists from this filter.

sync-sieve-isnt-a-list-filters-can-use = “{ $list }” isn't a list filters can use.

sync-sieve-this-server-cant-notify = This server can't notify anyone from a filter.

sync-sieve-this-server-cant-leave-out-failure-notices = This server can't turn off failure notices for mail a filter sends on.

sync-sieve-enter-the-address-notified = Enter the one address to notify.

sync-sieve-the-account-has-no-room-for = the account has no room for more filters

sync-sieve-the-server-is-busy-try-again = the server is busy; try again later

sync-sieve-the-script-doesnt-exist = the script doesn't exist

sync-sieve-a-script-by-that-name-already = a script by that name already exists

sync-sieve-the-script-is-in-use = the script is in use

sync-sieve-the-accounts-filters-are-kept-on = the account's filters are kept on another server ({ $server })

sync-sieve-the-accounts-filters-are-kept-on-unnamed = the account's filters are kept on another server (not named)

# src/sync/sieve_parse.rs

sync-sieve-parse-a-comment-in-the-script-isnt = A comment in the script isn't closed.

sync-sieve-parse-a-string-in-the-script-isnt = A string in the script isn't closed.

sync-sieve-parse-a-text-string-in-the-script = A text: string in the script isn't closed.

sync-sieve-parse-the-script-has-a-character-sieve = The script has a character Sieve doesn't use: { $character }

sync-sieve-parse-the-script-nests-too-deeply = The script nests too deeply.

sync-sieve-parse-line = Line { $line }

sync-sieve-parse-require-comes-first = “require” comes before every other command, outside any block.

sync-sieve-parse-require-names-extensions = “require” takes the names of the extensions the script uses, as a string or a list of strings.

sync-sieve-parse-this-server-doesnt-have = This server doesn't have the “{ $extension }” extension.

sync-sieve-parse-comes-only-after-an-if = “{ $command }” comes only right after an “if” or “elsif”.

sync-sieve-parse-needs-a-test-and-a-block = “{ $command }” isn't written as Sieve has it: “if” and “elsif” take a test and a block, “else” a block alone.

sync-sieve-parse-takes-no-test = “{ $command }” takes no test: is a “;” missing at its end?

# $command: the command, test or tag, as the script has it (fileinto, :copy)
sync-sieve-parse-needs-the-extension = “{ $command }” needs the “{ $extension }” extension in “require”.

sync-sieve-parse-ihave-names-extensions = “ihave” takes the names of extensions, as a string or a list of strings.

sync-sieve-parse-error-takes-a-message = “error” takes one message.

sync-sieve-parse-environment-takes = “environment” takes the name of an item and the values to compare it with.

sync-sieve-parse-convert-takes = “convert” takes the type to convert, the type to make and a list of parameters.

sync-sieve-parse-argument-doesnt-fit = “{ $command }” can't have “{ $argument }” here.

# $example: one or more values as a script has them, in quotes: "NEVER", "FAILURE,DELAY"
sync-sieve-parse-write-it-like = Write “{ $argument }” like this: { $example }

sync-sieve-parse-needs-a-time-limit = “{ $argument }” needs “:bytimerelative” or “:bytimeabsolute” beside it.

sync-sieve-the-script-is-too-long = The script is too long: Picacho uploads scripts of up to { $kb } KB.

sync-sieve-the-script-has-a-control-character = The script has a control character, which Sieve doesn't allow.

sync-sieve-parse-the-script-has-something-where-a = The script has something where a command should be.

sync-sieve-parse-a-block-in-the-script-isnt = A block in the script isn't closed.

sync-sieve-parse-a-command-in-the-script-doesnt = A command in the script doesn't end with ; or a block.

sync-sieve-parse-a-list-in-the-script-isnt = A list in the script isn't written right.

sync-sieve-parse-a-test-list-in-the-script = A test list in the script isn't written right.

sync-sieve-parse-the-script-has-something-where-a-2 = The script has something where a test should be.

sync-sieve-parse-the-script-has-an-unmatched-closing = The script has an unmatched closing brace.

# src/sync/smtp.rs

sync-smtp-the-address-this-message-is-from = The address this message is from was removed from { $email } (Settings → Sending). Choose another in From.

sync-smtp-the-address-in-from-isnt-valid = The address in From isn't valid.

sync-smtp-add-at-least-one-recipient = Add at least one recipient.

sync-smtp-isnt-a-valid-address = “{ $to }” isn't a valid address.

sync-smtp-enter-a-valid-reply-to-address = Enter a valid Reply-To address.

sync-smtp-the-picture-cant-be-read = The picture { $path } can't be read.

sync-smtp-attachments-are-too-large-to-send = Attachments are too large to send by email. Share them by link instead.

sync-smtp-the-attachment-cant-be-read = The attachment { $path } can't be read.

sync-smtp-the-outgoing-server-closed-the-connection = The outgoing server closed the connection.

sync-smtp-the-outgoing-server-sent-an-invalid = The outgoing server sent an invalid reply.

sync-smtp-invalid-smtp-command = Invalid SMTP command

sync-smtp-offers-no-sign-in-method-picacho = { $host } offers no sign-in method Picacho supports.

# $methods: the ones it offers, for example "PLAIN, XOAUTH2"
sync-smtp-offers-no-sign-in-method-it-offers = { $host } offers no sign-in method Picacho supports (it offers { $methods }).

sync-smtp-no-reply-to-the-message = No reply to the message

sync-smtp-tls-with-failed = TLS with { $host } failed: { $error }

sync-smtp-refused-the-connection = { $host } refused the connection: { $explained }

sync-smtp-doesnt-offer-starttls-on-port-picacho = { $host } doesn't offer STARTTLS on port { $port }; Picacho only sends over encrypted connections. If this server uses TLS from the start, turn on "TLS from the start" for it.

sync-smtp-refused-starttls = { $host } refused STARTTLS: { $explained }

sync-smtp-unexpected-data-from-before-encryption-started = Unexpected data from { $host } before encryption started; nothing was sent.

sync-smtp-the-message-went-to-its-other = The message went to its other recipients, but not to { $address }.

sync-smtp-this-message-is-with-its-attachments = This message is { $size } with its attachments; { $host } accepts up to { $limit }. Remove an attachment or share it by link.

sync-smtp-cant-promise-this-message-stays-encrypted = { $host } can't promise this message stays encrypted all the way (it doesn't offer REQUIRETLS), so it wasn't sent. Turn off Require encryption in transit (Settings → { $email } → Sending) to send it anyway.

sync-smtp-cant-send-to-or-from-addresses = { $host } can't send to or from addresses with accents or non-Latin letters (no SMTPUTF8).

sync-smtp-the-message-went-to-some-recipients = The message went to some recipients only.

sync-smtp-refused-to-start-another-message = { $host } refused to start another message: { $explained }

sync-smtp-the-server-refused-the-recipient = The server refused the recipient { $to }.

sync-smtp-the-message-went-to-some-recipients-2 = The message went to some recipients, but the server refused { $to }.

sync-smtp-took-none-of-this-messages-recipients = { $host } took none of this message's recipients (too many).

sync-smtp-isnt-a-valid-address-2 = “{ $address }” isn't a valid address.

sync-smtp-cant-promise-this-message-stays-encrypted-2 = { $host } can't promise this message stays encrypted all the way (no REQUIRETLS), so it wasn't sent.

sync-smtp-this-message-is-accepts-up-to = This message is { $size }; { $host } accepts up to { $limit }.

sync-smtp-cant-send-to-this-address-no = { $host } can't send to this address (no SMTPUTF8).

sync-smtp-cant-take-this-messages-8-bit = { $host } can't take this message's 8-bit content (no 8BITMIME).

sync-smtp-isnt-a-valid-address-3 = “{ $address }” isn't a valid address.

sync-smtp-the-server-refused-to-send-from = The server refused to send from { $address }: { $explained }

sync-smtp-the-server-refused-the-recipient-2 = The server refused the recipient { $address }: { $explained }

sync-smtp-enter-valid-recipient-email-addresses-separated = Enter valid recipient email addresses, separated by commas

sync-smtp-the-outgoing-server-cant-hold-this = The outgoing server can't hold this message until it's due.

sync-smtp-mb = { $megabytes } MB

sync-smtp-that-mailbox-doesnt-exist = That mailbox doesn't exist

sync-smtp-that-domain-doesnt-exist-or-takes = That domain doesn't exist or takes no mail

sync-smtp-that-address-isnt-valid = That address isn't valid

sync-smtp-that-person-has-moved-and-no = That person has moved and no longer gets mail there

sync-smtp-the-server-wont-send-from-this = The server won't send from this address

sync-smtp-that-domain-takes-no-mail-null = That domain takes no mail (null MX)

sync-smtp-that-mailbox-isnt-taking-mail-now = That mailbox isn't taking mail now

sync-smtp-that-mailbox-is-full = That mailbox is full

sync-smtp-the-message-is-too-large = The message is too large

sync-smtp-the-servers-storage-is-full = The server's storage is full

sync-smtp-the-recipients-server-couldnt-be-reached = The recipient's server couldn't be reached

sync-smtp-the-recipients-domain-couldnt-be-routed = The recipient's domain couldn't be routed to

sync-smtp-too-many-recipients-for-one-message = Too many recipients for one message

sync-smtp-the-server-cant-take-this-messages = The server can't take this message's format

sync-smtp-the-server-refused-this-by-its = The server refused this by its policy

sync-smtp-the-sign-in-wasnt-accepted = The sign-in wasn't accepted

sync-smtp-this-account-is-disabled = This account is disabled

sync-smtp-spf-says-this-server-may-not = SPF says this server may not send for this address

sync-smtp-the-message-failed-the-receiving-servers = The message failed the receiving server's sender checks

sync-smtp-the-server-cant-keep-the-message = The server can't keep the message encrypted all the way

sync-smtp-the-server-cant-take-this-now = The server can't take this now; it may later

sync-smtp-the-outgoing-server-refused-ehlo = The outgoing server refused EHLO: { $explained }

sync-smtp-refused-the-sign-in-with = { $host } refused the sign-in with { $name }: { $why }

sync-smtp-the-server-refused-the-message = The server refused the message: { $explained }

sync-smtp-the-server-couldnt-fetch-the-message = The server couldn't fetch the message to send: { $explained }

sync-smtp-smtp-delivery-failed-your-draft-has = SMTP sending failed. Your draft is kept; check the server and account settings.

sync-smtp-the-server-refused-to-send-from-2 = The server refused to send from { $from }: { $explained }

sync-smtp-encrypted-mail-with-bcc-cant-be = Encrypted mail with Bcc can't be sent through { $service } without showing who got a Bcc. Send to them separately, or turn off Encrypt.

# src/sync/stream.rs

sync-stream-mail-server-response-exceeds-the-32 = Mail server response exceeds the 32 MB session-command limit


sync-stream-compressed-imap-stream = Compressed IMAP stream: { $error }

sync-stream-the-server-ended-compression = the server ended compression

# src/sync/websocket.rs

sync-websocket-the-jmap-server-agreed-to-more = The JMAP server agreed to more than one WebSocket extension.

sync-websocket-the-jmap-server-turned-on-a = The JMAP server turned on a WebSocket extension that wasn't asked for.

sync-websocket-the-jmap-server-asked-for-a = The JMAP server asked for a smaller compression window than Picacho uses.

sync-websocket-the-jmap-server-agreed-to-websocket = The JMAP server agreed to WebSocket compression with a setting Picacho doesn't know.

sync-websocket-the-jmap-server-agreed-to-websocket-2 = The JMAP server agreed to WebSocket compression without what was asked.

sync-websocket-the-jmap-server-sent-a-websocket = The JMAP server sent a WebSocket message that doesn't inflate.

sync-websocket-the-jmap-server-sent-too-large = The JMAP server sent too large a WebSocket message.

sync-websocket-the-websocket-address-isnt-valid = The WebSocket address isn't valid.

sync-websocket-the-websocket-address-doesnt-use-wss = The WebSocket address doesn't use wss://.

sync-websocket-the-websocket-address-has-no-host = The WebSocket address has no host.

sync-websocket-tls-with-failed = TLS with { $host } failed: { $error }

sync-websocket-the-jmap-servers-websocket-address-isnt = The JMAP server's WebSocket address isn't valid.

sync-websocket-the-jmap-server-no-longer-accepts = The JMAP server no longer accepts the sign-in.

sync-websocket-the-jmap-server-didnt-open-the = The JMAP server didn't open the WebSocket: { $reply }

sync-websocket-the-jmap-servers-websocket-answer-is = The JMAP server's WebSocket answer is too long.

sync-websocket-the-jmap-servers-answer-didnt-upgrade = The JMAP server's answer didn't upgrade to a WebSocket.

sync-websocket-the-jmap-servers-websocket-answer-doesnt = The JMAP server's WebSocket answer doesn't match the request.

sync-websocket-the-jmap-server-didnt-agree-to = The JMAP server didn't agree to speak JMAP over the WebSocket.

sync-websocket-the-jmap-server-sent-a-websocket-2 = The JMAP server sent a WebSocket frame with reserved bits set.

sync-websocket-the-jmap-server-sent-a-masked = The JMAP server sent a masked WebSocket frame.

sync-websocket-the-jmap-server-sent-an-invalid = The JMAP server sent an invalid WebSocket control frame.

sync-websocket-the-jmap-server-sent-a-websocket-3 = The JMAP server sent a WebSocket continuation without a message.

sync-websocket-the-jmap-server-started-a-websocket = The JMAP server started a WebSocket message inside another.

sync-websocket-the-jmap-server-sent-a-binary = The JMAP server sent a binary WebSocket message.

sync-websocket-the-jmap-server-sent-text-that = The JMAP server sent text that isn't UTF-8.

sync-websocket-the-jmap-server-sent-an-unknown = The JMAP server sent an unknown WebSocket frame.

# src/sync/wire.rs

sync-wire-mail-server-response-exceeds-the-32 = Mail server response exceeds the 32 MB session-command limit

sync-wire-mail-server-command-timed-out = Mail server command timed out

# src/sync/rest.rs, src/sync/gmail.rs and src/sync/graph.rs.

sync-rest-it-no-longer-exists-at-the = It no longer exists at the server.

sync-rest-your-sign-in-expired-reconnect-the = Your sign-in expired. Reconnect the account in Settings.

sync-rest-the-server-pointed-elsewhere = { $service } pointed somewhere else; the request wasn't sent.

sync-rest-couldnt-reach = Couldn't reach { $service }. Check your connection.

sync-rest-didnt-accept-the-sign-in = { $service } didn't accept the sign-in: { $message }

sync-rest-is-limiting-requests = { $service } is limiting requests ({ $status }); Picacho will try again later.

sync-rest-answered = { $service } answered { $status }: { $message }

sync-rest-the-answer-was-too-large = The server's answer was too large.

sync-gmail-gmail-left-a-request-unanswered = Gmail left part of a request unanswered. Try again.

sync-gmail-gmail-sent-no-source = Gmail didn't send the message's source.

sync-gmail-gmail-answered-a-batch-in-a = Gmail answered in a form Picacho doesn't read.

sync-graph-signed-or-encrypted-mail-this-large = Signed or encrypted mail this large can't be sent through Microsoft 365 whole: turn off formatting (it then goes as inline PGP), send the files separately, or turn off Sign and Encrypt.

sync-graph-microsoft-gave-nowhere-to-upload = Microsoft 365 gave nowhere to upload the attachment.

sync-graph-the-message-is-too-large-to = The message is too large to save in one piece at Microsoft 365.

# src/sync/ews.rs.

sync-ews-couldnt-reach-the-exchange-server = Couldn't reach the Exchange server at { $url }. Check your connection.

sync-ews-exchange-didnt-accept-the-sign-in = Exchange didn't accept the sign-in. Check the user name (DOMAIN\name or name@domain) and password.

sync-ews-this-server-accepts-only-basic-sign-in = This Exchange server accepts only Basic sign-in, which sends your password itself instead of proof of it. If you trust the server, turn on “Allow Basic sign-in” and try again.

sync-ews-basic-sign-in-is-only-sent-over-https = Basic sign-in sends your password itself, so Picacho uses it only with the account's own Exchange server over HTTPS.

sync-ews-exchange-wont-hold-the-stream-open = Exchange (or something on the way to it) keeps ending the wait for new mail at once; the inbox is checked every half minute instead.

sync-ews-exchange-answered = Exchange answered { $status }: { $message }
sync-activesync-folders-changed = The server's folders changed. Try again.
sync-activesync-device-not-allowed = Exchange didn't let Picacho sync this mailbox. Your organization may need to allow this device.
sync-activesync-wipe-requested = Your organization asked to erase this device. Picacho didn't, and stopped syncing this account.
sync-activesync-policy-refused = Your organization requires a device password or encryption that Picacho doesn't enforce.
# $status: a number the server answered with
sync-activesync-answered = Exchange ActiveSync answered with status { $status }.
sync-activesync-not-offered = This server doesn't offer Exchange ActiveSync.

sync-feed-isnt-a-calendar-address = { $url } isn't a calendar's address: it starts with webcal://, https:// or http://.

sync-feed-couldnt-reach = Couldn't reach { $host }

sync-feed-answered = { $host } answered { $status }

sync-feed-is-too-large = The calendar at { $host } is too large to subscribe to.

sync-feed-isnt-a-calendar = What { $host } sent isn't a calendar.

sync-feed-proton-booking-page = That's a Proton Calendar booking page, for booking a time in a browser, not a calendar to subscribe to. A Proton calendar's public link ends in calendar.ics.

sync-google-youre-not-a-guest-of-this-event = Google doesn't list you as a guest of this event.

sync-google-photo-too-large = This contact's photo is too large to send to Google. Use a smaller one.

sync-google-photo-unreadable = This contact's photo isn't a picture Picacho can read, so it isn't sent to Google.

sync-proton-pim-proton-answered = Proton answered { $status } (code { $code }): { $message }

sync-proton-pim-this-contact-couldnt-be-read-whole = Part of this Proton contact couldn't be read or verified here, so it isn't changed here: saving it would lose that part. Edit it in Proton Mail.

sync-proton-pim-proton-didnt-take-the-contact = Proton didn't take the contact: { $message }

sync-proton-pim-proton-didnt-take-the-event = Proton didn't take the event: { $message }

sync-proton-pim-this-calendars-keys-couldnt-be = This calendar's keys couldn't be unlocked.

sync-proton-pim-this-proton-calendar-is-read-only = This Proton calendar is read-only.

sync-proton-pim-proton-didnt-delete-the-contact = Proton didn't delete the contact.

# src/sync/proton/calendar.rs: Proton Calendar. "Proton" stays as it is.

sync-proton-calendar-not-a-proton-id = Proton answered with an identifier Picacho doesn't take.

sync-proton-calendar-name-too-long = A Proton calendar's name is { $most } characters at most.

sync-proton-calendar-no-address-for-a-calendar = This Proton account has no address that can have a calendar.

sync-proton-calendar-not-an-address = Proton doesn't take { $email } as a guest's address.

sync-proton-calendar-too-many-guests = A Proton Calendar event has { $most } guests at most.

sync-proton-calendar-uid-unusable = This event's identifier can't be kept in Proton Calendar.

sync-proton-calendar-not-an-answer = Proton Calendar takes accepting, maybe and declining as answers.

sync-proton-calendar-not-a-guest = Proton Calendar doesn't list you as a guest of this event.
sync-proton-calendar-not-a-repeat = This event doesn't repeat at that time.
# $address: what was typed as an email address
sync-proton-share-not-an-address = { $address } isn't an email address.
sync-proton-share-purpose-too-long = Keep the label to { $most } characters.
sync-proton-share-only-your-own = Only your own Proton calendars can be shared or linked to.
sync-proton-share-not-with-yourself = This is one of your own addresses.
sync-proton-share-too-many = A Proton calendar can be shared with { $most } people at most.
sync-proton-share-not-a-proton-user = { $address } isn't a Proton user. Proton calendars are shared with Proton users only.
sync-proton-share-too-many-links = A Proton calendar can have { $most } links at most.
sync-proton-share-invitation-gone = This invitation is no longer there.
sync-proton-share-not-your-address = This calendar was shared with an address that isn't this account's.
# $from: the address of the person sharing the calendar
sync-proton-share-not-verified = The invitation's signature doesn't match the key pinned for { $from }, so it wasn't accepted.
sync-proton-meet-not-made = Proton Meet didn't make the meeting.
sync-proton-busy-bad-range = The time asked about ends before it starts.
sync-proton-group-needs-a-name = Give the group a name.
sync-proton-group-name-too-long = Keep the group's name to { $most } characters.
sync-proton-group-not-a-contact = Proton keeps groups apart from contacts. Make a new contact for the group.
sync-proton-group-gone = Proton no longer has this group. Read your contacts again.
# $name: a contact group's name
sync-proton-group-exists = There's a group called { $name } already.
sync-proton-group-only-proton-contacts = A Proton group can only have your Proton contacts in it.
# $message: Proton's reason
sync-proton-group-not-changed = Proton didn't change the group: { $message }

# src/sync/proton/aliases.rs: Proton's own aliases (hide-my-email aliases,
# kept in Proton Pass). "Proton Pass" stays as it is.

sync-proton-aliases-this-sign-in-has-no-pass-access = Proton didn't give Picacho's sign-in access to Proton Pass, where Proton keeps its aliases (missing: { $missing }).

sync-proton-aliases-pass-has-an-extra-password = Proton refused Proton Pass for this session (code 9108): it needs the account's Pass extra password (enter it with the Proton account in Settings → Forwarding), or, without one, a registration Proton gives Pass access to.

sync-proton-aliases-the-pass-extra-password-is-wrong = Proton didn't accept the Proton Pass extra password.

sync-proton-aliases-pass-is-locked = Proton Pass is locked with a PIN for this session. Unlock it in Proton Pass, then try again.

sync-proton-aliases-this-registration-has-no-pass-access = Proton gives the session Picacho uses for Proton Pass ({ $app }) no Pass access, and the account has no Pass extra password that would. Its scopes: { $scopes }.

sync-proton-aliases-sign-in-to-proton-pass = Sign in to Proton Pass to manage these aliases.

sync-proton-aliases-proton-ended-the-pass-session = Proton ended the Proton Pass session. Sign in to Proton Pass again to manage these aliases.

sync-proton-aliases-addresses-dont-have-that = { $email } is one of the account's own Proton addresses, which don't have that; only Proton Pass's aliases do.

sync-proton-aliases-proton-doesnt-let-this-account-delete-addresses = Proton doesn't let this account delete addresses. Turn it off instead.

sync-proton-aliases-not-a-proton-alias = { $email } isn't one of this Proton account's aliases.

sync-proton-aliases-not-a-proton-contact = That contact isn't one of a Proton alias's.

sync-proton-aliases-not-a-proton-mailbox = That isn't one of Proton's alias mailboxes.

sync-proton-aliases-a-pass-key-wouldnt-open = A Proton Pass key couldn't be opened with this account's keys.

sync-proton-aliases-proton-wont-make-more-aliases = Proton won't make more aliases on this plan.

sync-proton-aliases-proton-no-longer-offers-that-domain = Proton no longer offers that domain. Choose another.

sync-proton-aliases-proton-has-no-mailbox-to-forward = Proton has no mailbox to forward the alias to.

sync-proton-aliases-the-new-alias-was-made-but = The new alias was made, but Proton's reply couldn't be read. Refresh to see it.

sync-proton-aliases-proton-didnt-give-a-reverse-alias = Proton didn't give an address for writing to { $contact }.

sync-sieve-smaller-than-kb = Smaller than (KB)

sync-sieve-has-attachments = Has attachments

## WebDAV bindings and new members (RFC 5842, RFC 5995)

sync-dav-the-server-didnt-add-it = The server didn't add it.
sync-dav-the-server-didnt-say-where-it = The server didn't say where it put it.
sync-dav-that-name-cant-be-used = That name can't be used.
sync-dav-the-server-didnt-change-the-binding = The server didn't move or link it.
sync-dav-that-would-put-a-collection-inside = That would put a collection inside itself.
sync-dav-something-already-has-that-name = Something there already has that name.

## WebDAV access control (RFC 3744)

sync-dav-acl-that-conflicts-with-access-the = That conflicts with access the server keeps fixed.
sync-dav-acl-the-server-only-takes-simpler = The server only takes simpler sharing than that.
sync-dav-acl-the-server-doesnt-offer-that = The server doesn't offer that kind of access.
sync-dav-acl-the-server-doesnt-know-that = The server doesn't know that person.
sync-dav-acl-the-server-requires-an-entry = The server requires access it keeps for itself.
sync-dav-acl-the-server-didnt-change-who = The server didn't change who has access.

## jCal, jCard, xCal and xCard (RFC 7265, RFC 7095, RFC 6321, RFC 6351)

sync-jcal-the-data-is-malformed = The calendar or contact data is malformed.

## Time zone distribution service (RFC 7808)

sync-tzdist-the-answer-is-too-large = The time zone service's answer is too large.
sync-tzdist-the-address-isnt-valid = The time zone service's address isn't valid.
sync-tzdist-the-address-must-start-with-https = The time zone service's address must start with https://.
sync-tzdist-the-service-pointed-elsewhere = The time zone service pointed to another site.
sync-tzdist-couldnt-reach-the-time-zone-service = Couldn't reach the time zone service.
sync-tzdist-the-service-doesnt-have-that-zone = The time zone service doesn't have that time zone.
sync-tzdist-the-service-answered = The time zone service answered { $status }.
sync-tzdist-the-services-answer-couldnt-be-read = The time zone service's answer couldn't be read.
sync-tzdist-the-service-doesnt-offer-time-zones = The time zone service doesn't offer time zones.

## Calendar sharing and availability (RFC 3744, RFC 7953)

sync-caldav-share-type-a-name-or-address = Type a name or address.
sync-caldav-share-the-server-didnt-keep-your-hours = The calendar server didn't keep your working hours.

## iCalendar event publishing and relationships (RFC 9073, RFC 9253)

sync-ical-participants = Participants
sync-ical-places = Places
sync-ical-resources = Resources
sync-ical-links = Links
sync-ical-about = About

## Repeats in other calendar systems (RFC 7529)

# A repeat's detail: the calendar system it repeats by, as CLDR names it
# (hebrew, chinese, islamic-civil, ethiopic…).
sync-ical-in-the-calendar = { $calendar ->
    [hebrew] in the Hebrew calendar
    [chinese] in the Chinese calendar
    [dangi] in the Korean calendar
    [ethiopic] in the Ethiopian calendar
    [ethioaa] in the Ethiopian calendar
    [coptic] in the Coptic calendar
    [persian] in the Persian calendar
    [indian] in the Indian national calendar
    [buddhist] in the Buddhist calendar
    [japanese] in the Japanese calendar
    [roc] in the Minguo calendar
    [julian] in the Julian calendar
    [islamic] in the Islamic calendar
    [islamic-civil] in the Islamic calendar
    [islamic-tbla] in the Islamic calendar
    [islamic-rgsa] in the Islamic calendar
    [islamic-umalqura] in the Islamic (Umm al-Qura) calendar
   *[other] in the { $calendar } calendar
}
# A month of another calendar system, by its number; $leap is yes for
# its leap month (Adar I is leap month 5).
sync-ical-numbered-month = { $leap ->
    [yes] leap month { $month }
   *[no] month { $month }
}
# What a repeat does in a year without its date (RFC 7529 SKIP).
sync-ical-skip = { $skip ->
    [backward] (earlier when the date doesn't exist)
   *[forward] (later when the date doesn't exist)
}
sync-caldav-this-calendar-cant-repeat-events-in = This calendar can't repeat events by the { $calendar } calendar.

## Web Push (RFC 8291) and JMAP push subscriptions (RFC 8620 §7.2, RFC 9749)

sync-webpush-the-push-message-is-malformed = A push message from the server is malformed.
sync-webpush-the-push-message-couldnt-be-decrypted = A push message from the server couldn't be decrypted.
sync-jmap-push-the-push-address-isnt-valid = The push address isn't a valid https:// address.
sync-jmap-push-the-server-refused-the-subscription = The JMAP server refused the push subscription: { $reason }

## More IMAP extensions (RFC 5466, RFC 6785, RFC 8437)

sync-imap-extra-that-filter-name-cant-be-used = That name can't be used.
sync-imap-extra-the-server-didnt-sign-out = The IMAP server didn't sign out.
sync-imap-extra-the-server-wont-run-scripts-for = The server won't run filters for this folder.
sync-imap-this-accounts-mail-is-on = This account's mail is on { $host }. Change the incoming server to it.
sync-imap-that-folder-is-kept-on-another = That folder is kept on another server.

## SMTP: ETRN (RFC 1985), ODMR (RFC 2645)

sync-smtp-thats-not-a-domain-name = That's not a domain name.
sync-smtp-the-server-cant-start-delivering-queued = { $host } can't be asked to deliver waiting mail (no ETRN).
sync-smtp-the-server-refused-to-deliver-queued = The server refused to deliver the waiting mail: { $explained }
sync-smtp-odmr-doesnt-relay-mail-on-demand = { $host } doesn't relay mail on demand (no ATRN).
sync-smtp-odmr-the-relay-refused = The relay refused to hand over the mail: { $explained }
sync-smtp-odmr-the-relay-closed-the-connection = The relay closed the connection.
sync-smtp-odmr-a-relayed-message-is-too-large = A relayed message is too large.
sync-smtp-odmr-the-relay-sent-too-many-messages = The relay sent too many messages at once.
sync-ical-related-to = Related to
sync-ical-related = { $kind } { $target }
sync-ical-related-with-gap = { $kind } { $target } ({ $minutes } min)
sync-ical-groups = Groups
sync-ical-data = Data

# src/sync/smtp/mtqp.rs

sync-smtp-mtqp-not-a-tracking-server = The server didn't answer as a message tracking server.

sync-smtp-mtqp-the-server-closed-the-connection = The tracking server closed the connection.

sync-smtp-mtqp-the-answer-is-too-long = The tracking server's answer is too long.

# $host: the tracking server; $explained: what it said
sync-smtp-mtqp-refused = { $host } refused to track mail: { $explained }

sync-smtp-mtqp-wouldnt-say = { $host } wouldn't say what became of the message: { $explained }

sync-smtp-mtqp-data-before-encryption = { $host } sent data before encryption started.

sync-smtp-mtqp-couldnt-find = Couldn't find the tracking server { $host }.

# $error: why
sync-smtp-mtqp-couldnt-connect = Couldn't connect to the tracking server { $host }: { $error }

sync-smtp-mtqp-not-tracked = This message wasn't sent with tracking.

sync-ldap-the-directory-sent-an-answer = The directory sent an answer that couldn't be read.

sync-ldap-an-answer-from-the-directory-was-too-large = An answer from the directory was too large to read.

# $filter: the search filter as written
sync-ldap-isnt-a-search-filter = “{ $filter }” isn't a search filter, such as (objectClass=person).

# $url: the address as written
sync-ldap-isnt-an-ldap-address = “{ $url }” isn't a directory address, such as ldaps://ldap.example.com/dc=example,dc=com.

# $name: the extension the address names
sync-ldap-the-address-asks-for-an-extension = The directory address requires the extension { $name }, which Picacho doesn't support.

sync-ldap-the-directory-didnt-accept-the-user = The directory didn't accept the user name or password.

sync-ldap-the-directory-wants-a-stronger-sign = The directory requires a stronger sign-in than a password over this connection.

# $base: the base DN searched
sync-ldap-the-directory-has-no-entry = The directory has no entry { $base }. Check the base DN in its address.

sync-ldap-the-directory-doesnt-let-this-user = The directory doesn't let this user read its people.

# $to: the server it named
sync-ldap-the-directory-sent-picacho-to-another = The directory referred Picacho to another server ({ $to }). Use that server's address instead.

# $message: what the server said
sync-ldap-the-directory-is-busy-or-unavailable = The directory is busy or unavailable: { $message }

# $code: the LDAP result code; $message: what the server said
sync-ldap-the-directory-answered = The directory answered with error { $code }: { $message }

# $message: what the server said, if anything
sync-ldap-the-directory-closed-the-connection = The directory closed the connection. { $message }

# $error: why
sync-ldap-couldnt-connect-securely-to-the-directory = Couldn't connect securely to the directory: { $error }

# $message: what the server said
sync-ldap-a-client-certificate-needs-tls = Signing in with a client certificate needs an encrypted connection: an ldaps:// address, or a directory offering StartTLS.

sync-ldap-the-directory-doesnt-offer-starttls = The directory doesn't offer StartTLS, so its connection can't be encrypted. Use an ldaps:// address if it has one. { $message }

sync-ldap-sign-in-with-both-a-user-and = Give both a user (a DN, or user@domain for Active Directory) and a password, or neither to read the directory without signing in.

sync-ldap-the-directory-didnt-say-where-its = The directory didn't say where its people are. Add a base DN to its address, such as ldaps://ldap.example.com/dc=example,dc=com.

sync-ldap-type-part-of-a-name-or-address = Type part of a name or address to search the directory for.

sync-ldap-no-directory-server-was-found = No directory server was found.

sync-ldap-name-the-directorys-server-or-its = Name the directory's server (ldaps://ldap.example.com), or give a base DN with its domain (ldap:///dc=example,dc=com) or sign in as user@domain so it can be found.

sync-ldap-the-current-password-is-wrong = The current password is wrong.

# $message: what the server said, if anything
sync-ldap-the-directory-refused-the-new-password = { $said ->
        [nothing] The directory refused the new password.
       *[why] The directory refused the new password: { $message }
    }

sync-ldap-the-directory-doesnt-let-you-change = The directory doesn't let you change this password.

sync-ldap-changing-the-password-needs-encryption = The password can only be changed over an encrypted connection.

sync-ldap-the-directory-doesnt-change-passwords = The directory doesn't offer changing passwords.

sync-ldap-the-directory-didnt-say-whether-the-password = The directory didn't say whether the password was changed. If the old one stops working, use the new one.

sync-ldap-write-a-new-password = Write a new password.

# src/sync/google/share.rs, src/sync/graph/share.rs and src/sync/ews/share.rs:
# sharing calendars and contacts at Google, Microsoft 365 and Exchange.
# "Google Workspace" stays as it is.

sync-google-share-not-someone-to-share-with = That isn't someone to share with: type their address.

sync-google-share-its-yours-already = It's yours already; share it with someone else.

# Who a calendar shared publicly is shared with.
sync-google-share-anyone = Anyone (public)

# $domain: an organization's domain, such as example.org
sync-google-share-everyone-at = Everyone at { $domain }

sync-google-share-contacts-arent-delegated = Google doesn't let this account delegate its contacts: Google Workspace lets only accounts its administrators allow do that, and other Google accounts can't.

sync-graph-share-exchange-doesnt-allow-that-access = Exchange doesn't allow that access for them.

sync-graph-share-your-organization = Your organization

sync-graph-share-its-yours-already = It's yours already; share it with someone else.

sync-graph-share-not-an-address = Type the address of the person to share with.

sync-ews-share-only-calendars-have-free-busy = Only calendars are shared as free/busy; share this to read, or to read and write.

sync-ews-share-no-such-folder = Exchange didn't find that folder.

sync-ews-share-this-folder-isnt-shared = Only calendars and contact folders are shared from here.

# $most: a number
sync-ews-share-too-many-entries = This folder is shared with more than { $most } people and groups; change its sharing in Outlook.

sync-ews-share-an-entry-names-no-one = Exchange listed someone this folder is shared with without saying who, so its sharing isn't changed here; change it in Outlook.

sync-ews-share-everyone-in-your-organization = Everyone in your organization

sync-ews-share-people-outside-your-organization = People outside your organization

sync-ews-share-its-yours-already = It's yours already; share it with someone else.

sync-ews-share-not-an-address = Type the address of the person to share with.

sync-oauth-dropbox-port-busy = Another app is using port { $port }, where Dropbox sends its sign-in back. Close it and try again.

sync-oauth-dropbox-not-registered = This build of Picacho has no Dropbox app key (PICACHO_DROPBOX_APP_KEY in Settings → Developer → Config).

sync-proton-drive-no-access = Proton gives the session Picacho signed in with ({ $app }) no Proton Drive access. Its scopes: { $scopes }.

# src/sync/fido_secret.rs: security keys' hmac-secret.

fido-secret-this-security-key-isnt-set-up = This security key isn't one set up for this. Use another, or set this one up in Settings → Privacy.

fido-secret-this-security-key-has-no-hmac-secret = This security key can't keep a secret for Picacho (it lacks FIDO2's hmac-secret extension). Most FIDO2 keys have it; older U2F-only keys don't.

fido-secret-this-security-key-no-longer-verifies = This security key was set up with its PIN, but has none now (was it reset?). Set a PIN on it again, or use another key.

fido-secret-the-security-key-didnt-answer = The security key didn't answer. Try again.

sync-smtp-the-plus-address-tag-isnt-valid = “{ $tag }” can't be a plus-address tag: use letters, digits, “-”, “_” or “.”, up to 40, on an address without a “+” of its own.

sync-dav-server-collections-made-elsewhere = Calendars, task lists, notebooks and address books are made in Picacho or at their account.
sync-dav-server-collections-deleted-elsewhere = Calendars, task lists, notebooks and address books are deleted in Picacho or at their account.
sync-dav-server-read-only = This collection is read-only for this app.
sync-dav-server-utf8 = Items are sent as UTF-8 text.
sync-dav-server-wrong-kind = That isn't an item of this collection's kind.
sync-dav-server-report-of-collection = Reports are asked of a calendar or address book.
sync-dav-server-report-not-offered = That report isn't offered.
sync-dav-server-this-device-only = Only apps on this device may connect.
sync-dav-server-no-web-pages = Web pages may not connect.
sync-dav-server-sign-in = Sign in with the user name and app password Picacho gave this app.
sync-dav-server-too-large = That's too large to take.
sync-dav-server-wrong-password = That isn't an app password Picacho gave, or it was revoked.
sync-dav-server-not-answered = The request couldn't be answered.
sync-dav-server-not-kept = Properties aren't kept here.
sync-dav-server-gone = That item is no longer there.
sync-dav-server-not-bound = Items can't be put in more than one collection here.
sync-dav-server-sharing-off = Apps may not share collections. Turn it on in Picacho's settings.
sync-dav-server-no-free-busy = Free and busy times aren't answered here.
sync-dav-server-no-attachments = Files aren't kept for items here.
sync-dav-server-items-only = Only items are copied, moved and bound. Calendars and address books stay where they are.

sync-tuta-tuta-ended-this-session-sign-in = Tuta ended this session. Sign in again.
sync-tuta-couldnt-reach-tuta = Couldn't reach Tuta: { $why }
sync-tuta-tuta-doesnt-accept-this-version = Tuta doesn't accept this version of Picacho. Update Picacho.
sync-tuta-tuta-says-this-account-cant = Tuta says this account can't be used right now.
sync-tuta-tuta-didnt-accept-that-email = Tuta didn't accept that email address and password.
sync-tuta-this-sign-in-has-ended = This sign-in has ended. Start again.
sync-tuta-no-security-key-picacho-can-use = None of this account's security keys can be used here. Approve the sign-in on another device instead.
sync-tuta-tuta-didnt-accept-that-security-key = Tuta didn't accept that security key.
sync-tuta-not-approved-in-time = The sign-in wasn't approved in time. Try again.
sync-tuta-the-sign-in-was-declined = The sign-in was declined or has ended. Start again.
sync-tuta-enter-the-code-from-your = Enter the code from your authenticator app.
sync-tuta-tuta-didnt-accept-that-code = Tuta didn't accept that code. Enter the current one.
sync-tuta-this-tuta-account-has-no = This Tuta account has no mailbox.
sync-tuta-that-folder-no-longer-exists = That folder no longer exists at Tuta.
sync-tuta-that-attachment-is-no-longer = That attachment is no longer at Tuta.
sync-tuta-the-message-couldnt-be-read = The message couldn't be read.
sync-tuta-isnt-one-of-this-tuta = { $from } isn't one of this Tuta account's addresses.
sync-tuta-shared-folder-fixed = A shared mailbox's own folders can't be renamed or deleted.
# $most: a number
sync-tuta-too-many-rules = Tuta keeps at most { $most } inbox rules.
sync-tuta-these-addresses-dont-exist = These addresses don't exist: { $addresses }
sync-tuta-this-message-is-no-longer = This message is no longer at Tuta.

sync-proton-unavailable = This copy of Picacho has no Proton app registration, so Proton Mail connects only through Proton Mail Bridge. One can be added in Settings → Developer.
sync-tuta-unavailable = This copy of Picacho has no Tuta client version, so Tuta Mail can't be added. One can be set in Settings → Developer.

sync-tuta-the-contact-couldnt-be-read = The contact couldn't be read.
sync-tuta-that-calendar-no-longer-exists = That calendar no longer exists at Tuta.
sync-tuta-the-event-couldnt-be-read = The event couldn't be read.

sync-tuta-only-shares-with-tuta-users = { $address } isn't a Tuta address. Tuta shares calendars with Tuta users only.
sync-tuta-cant-leave-own-calendar = This calendar is yours. Delete it instead.
# $address: what was typed as a member of a Tuta contact list
sync-tuta-list-not-an-address = { $address } isn't an email address.
sync-tuta-list-too-long = A contact list holds at most { $most } addresses.
sync-tuta-list-name-it = Name the contact list.
sync-tuta-list-gone = That contact list no longer exists.
sync-tuta-list-read-only = This contact list was shared with you to read only.
sync-tuta-template-name-it = Give it a title.
sync-tuta-template-too-long = That's too long to keep at Tuta.
# A template's shortcut tag, typed to insert it in Tuta's apps
sync-tuta-template-tag = The shortcut can't have spaces and is at most 64 characters.
sync-tuta-template-language = Use a language code such as en or de, once each.
sync-tuta-template-write-it = Write its text first.
sync-tuta-template-gone = It no longer exists at Tuta.
sync-tuta-template-group-gone = That template group no longer exists.
sync-tuta-template-read-only = This template group was shared with you to read only.
sync-tuta-template-not-yours-to-share = Only its owner, or someone they let share it, can share this template group.
sync-proton-address-invalid = That isn't a valid address.
sync-proton-already-sent = Proton already sent this message.
sync-proton-color-invalid = Choose a color like #3366ff.
sync-proton-domain-invalid = That isn't a valid domain name.
sync-proton-eo-too-large = This password-protected message is too large to open here.
sync-proton-eo-unreadable = This password-protected message couldn't be read.
sync-proton-expiration-too-soon = Choose an expiration at least 15 minutes from now.
# $most: a number of characters
sync-proton-hint-too-long = Keep the password hint under { $most } characters.
sync-proton-import-host-invalid = That isn't a valid server name.
sync-proton-import-refused = Proton didn't start the import.
sync-proton-no-such-recipient = { $address } doesn't exist.
# $least: a number of characters
sync-proton-password-too-short = Use a password of at least { $least } characters.
sync-proton-reply-too-long = The automatic reply is too long.
sync-proton-schedule-in-the-past = Choose a time in the future.
sync-proton-signature-too-long = The signature is too long.
sync-proton-undo-too-late = Too late to undo: the message was sent.
sync-proton-wrong-password = Wrong password.
sync-proton-eo-reply-empty = Write a reply first.
sync-proton-eo-reply-too-long = That reply is too long.
sync-proton-eo-too-many-replies = Proton takes no more replies to this message.
# $line, $column: numbers; $message: Proton's words
sync-proton-sieve-problem = Line { $line }, column { $column }: { $message }

sync-proton-security-needs-password = Proton wants your password for this. Type it in the password field and try again.
sync-proton-security-wrong-password = Proton didn't accept that password.
sync-proton-security-needs-code = Proton wants the code from your authenticator app for this. Type it beside the password and try again.
sync-proton-security-no-such-level = That isn't a sign-in log setting.
sync-proton-security-not-this-session = This is Picacho's own session. Remove the account to end it.
sync-proton-security-no-such-session = That session isn't there anymore.
sync-proton-security-no-such-address = That address isn't this account's anymore.
sync-proton-security-key-not-usable = That key isn't one Picacho can use. Unlock it in Proton's settings first.
sync-proton-security-compromised-not-primary = A key marked compromised can't be the primary key.
sync-proton-security-primary-stays = The primary key can't be marked or deleted. Make another key primary first.
sync-proton-security-not-a-private-key = Paste an armored OpenPGP private key.
sync-proton-security-key-passphrase-wrong = That passphrase doesn't unlock the key.
# $why: the error from reading the key
sync-proton-security-key-unreadable = The key couldn't be read: { $why }
sync-proton-security-encryption-fixed = Proton doesn't let this address's encryption change.
sync-proton-aliases-pass-has-no-pgp = Proton Pass aliases have no PGP setting: their mail is kept encrypted in your Proton mailbox.

sync-proton-drive-no-such-item = That item isn't in Proton Drive anymore.
sync-proton-drive-bad-name = That name can't be used in Proton Drive.
sync-proton-drive-not-a-file = Only files can be uploaded.
sync-proton-drive-download-failed = The download failed.
sync-proton-drive-damaged = The file arrived damaged, so it wasn't saved.
sync-proton-pass-vault = Vault
sync-proton-pass-username = Username
sync-proton-pass-email = Email
sync-proton-pass-password = Password
sync-proton-pass-passkeys = Passkeys
sync-proton-pass-cardholder = Cardholder
sync-proton-pass-card-number = Card number
sync-proton-pass-expires = Expires
sync-proton-pass-security-code = Security code
sync-proton-pass-pin = PIN
sync-proton-pass-full-name = Full name
sync-proton-pass-phone = Phone
sync-proton-pass-birthdate = Birthdate
sync-proton-pass-organization = Organization
sync-proton-pass-address = Address
sync-proton-pass-postal-code = Postal code
sync-proton-pass-city = City
sync-proton-pass-region = State or region
sync-proton-pass-country = Country
sync-proton-pass-company = Company
sync-proton-pass-job-title = Job title
sync-proton-pass-website = Website
sync-proton-pass-social-security = Social security number
sync-proton-pass-passport = Passport number
sync-proton-pass-license = License number
sync-proton-pass-public-key = Public key
sync-proton-pass-private-key = Private key
sync-proton-pass-network = Network
sync-proton-pass-alias = Alias
sync-proton-pass-too-long = Too long to save.
sync-proton-pass-needs-title = Give it a title.
sync-proton-pass-no-such-item = That item isn't in Proton Pass anymore.
sync-proton-pass-change-in-pass = Change this kind of item in Proton Pass.
sync-tuta-bad-calendar-address = That isn't a calendar address Picacho can read.
sync-tuta-calendar-name-too-long = Give the calendar a shorter name.
sync-tuta-too-many-reminders = A calendar keeps at most 10 default reminders.
# $domain: what was typed as a domain name
sync-tuta-not-a-domain = { $domain } isn't a domain name.
# $local: the part of the address typed before the @
sync-tuta-not-an-alias = { $local } can't start an address. Use letters, digits, dots, hyphens and underscores.
sync-tuta-alias-not-available = { $address } isn't available.
sync-tuta-no-more-aliases = Your Tuta plan has no more aliases.
sync-tuta-primary-stays = The primary address can't be turned off.
sync-tuta-name-too-long = Use a shorter name.
sync-tuta-name-the-signature = Give the signature a name.
sync-tuta-signature-too-long = That signature is too long.
sync-tuta-choose-a-signature = Choose a signature for new mail.
sync-tuta-bad-reminder = Tuta keeps reminders in whole minutes before the start.
sync-tuta-password-too-short = Use a password of at least { $least } characters.
sync-tuta-password-too-long = That password is too long.
sync-tuta-recipient-keys-changed = Nothing was sent. These recipients' keys changed since you checked them: { $addresses }
sync-tuta-message-too-large = This message is too large for Tuta.
sync-tuta-too-many-failed-sends = Too many sends failed. Try again later.
sync-tuta-no-passwords-from-shared = A shared mailbox can't send password-protected mail. Remove the password, or send from your own address.
sync-tuta-too-late-to-take-back = Too late: Tuta has sent it.
sync-tuta-wrong-external-password = Tuta didn't accept that password.
sync-tuta-link-outdated = This link is out of date. Open the newest one you got.
sync-tuta-not-a-protected-link = That isn't a link to a password-protected Tuta message.
sync-tuta-reply-empty = Write a reply first.
sync-tuta-reply-too-long = That reply is too long.
sync-reply-too-many-files = A reply carries at most { $most } files.
sync-reply-files-too-large = A reply's files come to at most { $most } MB.
sync-tuta-cant-reply-from-here = This message can't be answered from its Tuta mailbox.
sync-tuta-drive-none = This Tuta account has no Tuta Drive.
sync-tuta-drive-unreadable = Tuta Drive's folders couldn't be decrypted.
sync-tuta-drive-link-gone = That file is no longer shared from Tuta Drive.
sync-tuta-drive-link-password-empty = Type a password for the links.
sync-tuta-drive-link-password-invalid = Use a shorter link password, without tabs or line breaks.
# $address: someone's address; $why: what Key Transparency found
sync-proton-kt-key-failed = Key Transparency couldn't verify the keys Proton gave for { $address } ({ $why }).
sync-proton-drive-cant-move-there = Items can only move into another folder of the same drive.
sync-proton-pass-totp = One-time code secret
sync-proton-pass-bad-date = Write the date as YYYY-MM-DD.
sync-proton-pass-bad-totp = That isn't a one-time code secret or otpauth:// address.
sync-proton-pass-file-too-large = That file is too large to download here.
sync-tuta-label-name = Type a label name without "/".
sync-tuta-not-a-label = That's a folder, not a label.
# $name: a label's name
sync-tuta-label-exists = There's already a label named { $name }.
sync-tuta-other-mailbox = A folder can only move inside its own mailbox.
sync-tuta-folder-holds-no-folders = That folder can't hold other folders.
sync-tuta-unsubscribe-link = That unsubscribe link isn't a secure web link.
sync-tuta-too-many-reported = Report fewer messages at once.
sync-tuta-this-session = That's Picacho's own session. Remove the account to end it.
sync-tuta-wrong-password = Wrong password.
sync-tuta-code-doesnt-match = That code doesn't match. Check the key in your app and try again.
sync-tuta-identity-key-not-made = Tuta didn't keep the new identity key. Try again.
sync-tuta-not-an-address = Enter one email address.
sync-tuta-fingerprint-changed = The key changed while you compared it. Look it up again.
sync-tuta-no-identity-key = Tuta has no identity key for { $address }.
sync-caldav-journal-not-repeating = This note doesn't repeat.
sync-dav-sharing-the-server-didnt-share-it = The server didn't change who it's shared with.
sync-dav-sharing-invitation-gone = That invitation is no longer on the server.
sync-dav-sharing-the-server-didnt-take-the-answer = The server didn't take your answer.
# $name is the person the calendar or address book was shared with.
sync-dav-sharing-invited = { $name } (invited)
sync-dav-sharing-declined = { $name } (declined)
sync-dav-sharing-unknown = { $name } (unknown to the server)
sync-dav-sharing-free-busy-isnt-shared-here = This server shares calendars to read or change, not free/busy alone.
sync-dav-push-the-push-couldnt-be-read = The calendar server's push couldn't be read.
sync-dav-push-the-server-didnt-subscribe = The server didn't subscribe to pushes.
sync-caldav-proxy-the-server-has-no-delegates = This calendar server doesn't have delegates.
sync-caldav-proxy-not-your-own-delegate = You can't be your own delegate.
sync-caldav-proxy-the-server-didnt-change-it = The server didn't change your delegates.

# Copying an event, task, note or contact to a calendar or address book that has one with the same identity.
sync-dav-edit-that-collection-has-it-already = It's in that one already.
sync-fido-the-key-made-an-odd-credential = The key's answer couldn't be read. Try another key.
sync-fido-the-key-made-a-credential-for-another-site = The key answered for another site.
sync-fido-the-key-cant-make-the-kind-of = Tuta needs a P-256 key, and this key made another kind.
sync-tuta-new-key-not-asked-for = Tuta didn't ask for the new key.
# $why: what went wrong checking the key
sync-tuta-new-key-removed = The key wasn't kept, as it couldn't sign in: { $why }
# $why: what went wrong checking the key
sync-tuta-new-key-not-removed = The key couldn't sign in, and couldn't be removed again. Remove it under Two-step sign-in. { $why }
sync-dav-out-of-time = There wasn't time to finish reading the server.

sync-dns-address-invalid = That isn't a DNS over HTTPS address.

sync-dns-address-not-https = The address must start with https://.

sync-dns-not-found = The name wasn't found.

sync-dns-address-not-tls = Give the service's name, such as dns.example, or a tls:// address.

sync-dns-tls-address-invalid = That isn't a DNS over TLS address.

sync-dns-address-not-quic = Give the service's name, such as dns.example, or a quic:// address.

sync-dns-quic-address-invalid = That isn't a DNS over QUIC address.

sync-dns-quic-port-refused = DNS over QUIC can't use port 53.

sync-dns-service-without-quic = This service doesn't offer DNS over QUIC.

sync-dns-encrypted-unavailable = The encrypted DNS service can't be used.

sync-dns-encrypted-timed-out = The encrypted DNS service didn't answer in time.

sync-dns-service-records-unavailable = The encrypted DNS service couldn't look up how to reach { $host }.

sync-oauth-signed-request-needs-key = This sign-in only takes signed requests. Give the app's private key in place of its client secret.

sync-oauth-exchange-not-an-access-token = The sign-in server didn't give an access token for this server.

sync-oauth-key-kind-unsupported = Picacho takes RSA keys of 2048 bits or more, and P-256, Ed25519 and Ed448 keys.

# $alg: the kind of key, such as Ed25519
sync-oauth-key-alg-not-taken = The sign-in service doesn't take { $alg } keys. Ask your administrator for an RSA or P-256 key.

sync-oauth-token-bound-to-another-certificate = The sign-in service tied its token to another certificate.

sync-oauth-key-unreadable = The file has no private key Picacho can read. Keys protected with a passphrase aren't supported.

sync-oauth-pushed-request-refused = The sign-in service didn't accept the sign-in request.

sync-oauth-service-account-unreadable = That isn't a service account key file.

sync-oauth-service-account-google-only = Service account keys work with Google accounts only.

sync-oauth-service-account-needs-address = Enter the address the service account acts for.

sync-oauth-device-unreadable = The sign-in service sent a code Picacho can't use.

sync-oauth-device-expired = The code expired. Try again.

sync-oauth-device-not-offered = This account can't sign in on another device.

sync-oauth-step-up-sign-in-again = The server wants a newer or stronger sign-in. Sign in again.

sync-oauth-step-up-still-refused = The server still doesn't accept this sign-in. Ask its administrator what it needs.

sync-oauth-step-up-unmet = The sign-in service can't sign you in the way the server wants. Ask your administrator.

sync-sieve-enter-the-time-mail-comes-back = Enter the time mail comes back, such as 08:00.

sync-sieve-this-server-cant-snooze = This server can't snooze mail from a filter.

sync-sieve-a-filter-cant-refuse-and-snooze = A filter can't refuse mail and snooze it too.

sync-sieve-parse-snooze-takes-times = “snooze” takes one list of times.
