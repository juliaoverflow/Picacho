# src/display/reader.rs and nearby views.

# Some senders' names, and how many others there are
reader-names-and-more = { $count ->
        [one] { $names } and { $shown } more
       *[other] { $names } and { $shown } more
    }

reader-message = Message

reader-messages-selected = { $count ->
        [one] { $shown } message selected
       *[other] { $shown } messages selected
    }

reader-unread-from = { $count ->
       *[other] { $shown } unread · from { $who }
    }

reader-from = From { $who }

reader-mark-as-read = Mark as read

reader-mark-as-unread = Mark as unread

reader-unstar = Unstar

reader-star = Star

reader-archive = Archive

reader-move-to-inbox = Move to Inbox

reader-move-to-spam = Move to spam

reader-move-to-trash = Move to trash

reader-move-to-folder = Move to folder…

reader-copy-to-folder = Copy to folder…

reader-clear-selection = Clear selection

reader-no-message-selected = No message selected

reader-message-actions = Message actions

reader-back-to-messages = @Back to messages

reader-reply = Reply

reader-reply-all = @Reply all

reader-reply-all-2 = Reply all

reader-reply-list = @Reply to list

reader-reply-list-2 = Reply to list

reader-mailing-list = Mailing list

reader-list-help = Help

reader-list-subscribe = Subscribe

reader-list-unsubscribe = Unsubscribe

reader-list-post = Post

reader-list-owner = Owner

reader-list-archive = Archive

reader-list-on-the-web = { $kind } (web)

reader-list-by-email = { $kind } (email)

# Link to this message's copy in a mailing list's web archive.
reader-view-in-archive = View in archive

reader-forward = Forward

reader-open-in-new-window = @Open in new window

reader-archive-message = @Archive message

reader-snooze-until = @Snooze until…

reader-remind-me-if-no-reply = @Remind me if no reply…

reader-mark-read-unread = @Mark read / unread

reader-move-to-trash-2 = @Move to trash

reader-delete-permanently = @Delete permanently…

reader-preview = Preview

reader-save = Save

# Keeps an attachment in the files your JMAP mail server keeps.
reader-keep-on-server = Keep on Server

reader-failed = Failed

reader-delayed = Delayed

reader-delivered = Delivered

reader-relayed = Relayed

reader-expanded = Expanded

reader-transferred = Passed on

reader-opaque = Not known

reader-unknown = Unknown

reader-delivery-report = Delivery report

reader-this-message-is-encrypted = This message is encrypted

reader-enter-your-pinal-password-to-read = Enter your Pinal password to read encrypted mail on this device. After a password reset, use your previous password or your recovery key.

reader-password-or-recovery-key = Password or recovery key

reader-unlocking = Unlocking…

reader-unlock = Unlock

reader-loading-message = Loading message…

# Mail whose sender said it loses its validity then (RFC 10080's Expires).
# $date: a full date and time
reader-expired-on = Expired on { $date }

# Said by screen readers for an expired message's row
reader-expired = Expired

# Under a message: the emoji people reacted to it with. Said by screen readers.
reader-reactions = Reactions

# A message that is an emoji reaction to another one.
# $emoji: the emoji it reacted with
reader-reacted = Reacted with { $emoji }

# One emoji under a message and how many reacted with it, for screen readers.
# $emoji: the emoji
reader-reaction-chip = { $count ->
        [one] { $emoji }, 1 reaction
       *[other] { $emoji }, { $count } reactions
    }

# In the list of who reacted with an emoji: the person reading.
reader-reaction-you = You

reader-reaction-add = Add reaction

# Shows every emoji in the row of emoji to react with.
reader-reaction-more = More emoji

reader-reaction-fewer = Fewer emoji

# $error: why it wasn't sent
reader-reaction-failed = Reaction not sent: { $error }

reader-hide-details = Hide details

reader-show-details = Show details

reader-message-details = Message details

reader-checking-the-sender = Checking the sender…

reader-check-sender = Check sender

reader-looks-up-spf-dkim-and-dmarc = Looks up SPF, DKIM, DMARC and the brand logo; the sender's DNS can see when.

reader-couldnt-check-the-sender-no-dns = Couldn't check the sender (no DNS answer)

reader-show-raw = Show raw

reader-light-email = Light email

reader-dark-email = Dark email

reader-formatted = Formatted

reader-show-the-senders-formatting = Show the sender's formatting

reader-plain-text = Plain text

reader-show-the-plain-text-version = Show the plain text version

reader-remote-images-and-styles-load-from = Remote images and styles load from the sender's servers

reader-remote-images-are-blocked-so-senders = Remote images are blocked so senders can't tell you opened this

reader-remote-images = Remote images

reader-trackers-blocked = { $count ->
        [one] Blocked { $shown } hidden tracking image that tells the sender when you open this
       *[other] Blocked { $shown } hidden tracking images that tell the sender when you open this
    }

reader-trackers-blocked-from = { $count ->
        [one] Blocked { $shown } tracker that tells the sender when you open this: { $providers }
       *[other] Blocked { $shown } trackers that tell the sender when you open this: { $providers }
    }

reader-trackers-separator = { ", " }

reader-trackers-sites-you-blocked = sites you blocked

reader-trackers-your-address = images carrying your email address

reader-view-headers = View headers

reader-view-html = View HTML

reader-view-raw = View raw

reader-couldnt-verify-the-signing-key-may = Couldn't verify (the signing key may have changed since)

reader-with-domain = { $to_uppercase } with domain { $d }

reader-not-checked-use-check-sender-in = Not checked (use Check sender in the message's details)

reader-not-recorded = Not recorded

reader-message-id = Message ID

reader-created-at = Created at

reader-from-2 = From

reader-sent-by = Sent by

reader-to = To

reader-subject = Subject

reader-domain-asks-to-failures = { $verdict } (domain asks to { $p } failures)

reader-note = Note

reader-only-the-start-of-the-message = Only the start of the message is signed; text after it could have been added.

reader-security = Security

reader-copy-to-clipboard = Copy to clipboard

reader-download-raw = Download raw

reader-this-message-has-no-html-part = This message has no HTML part; it is plain text.

reader-suggested-replies = Suggested replies

reader-suggested-by-local-ai-right-click = Suggested by Local AI. Right-click to stop suggesting it.

reader-couldnt-verify-key-may-have-changed = { $name } couldn't verify (key may have changed)

reader-conversation-messages = CONVERSATION · { $count } MESSAGES

reader-to-2 = to { $to }

reader-more-messages = { $hidden } more messages

reader-to-undisclosed-recipients = to undisclosed recipients

# Who a message went to, and who got copies
reader-to-cc = to { $to } · cc { $cc }

# A message sent to undisclosed recipients, with copies to some
reader-cc-only = to undisclosed recipients · cc { $cc }

reader-this-message-has-no-text-body = This message has no text body.

reader-hide-quoted-text = Hide quoted text

reader-show-quoted-text = Show quoted text

reader-show-mail-labeled = Show mail labeled “{ $shown }”

# The reader's own address, among a message's recipients ("to Ana, me")
reader-me = me

# The JMAP server's own check of a message's S/MIME signature (RFC 9219).
reader-server-check = server:
reader-the-server-verified-the-signature = The mail server verified the S/MIME signature.
reader-tuta-sender-verified = Tuta verified the sender's key.
reader-tuta-sender-verified-by-you = Tuta verified the sender's key, which you verified.
reader-tuta-sender-failed = Tuta couldn't verify the sender's key.
reader-tuta-sender-downgraded = Older encryption: the sender isn't verified.
reader-the-server-found-the-signature-isnt-valid = The mail server found the S/MIME signature isn't valid.
reader-signed-the-server-hasnt-checked-it = Signed with S/MIME; the mail server hasn't checked it yet.
reader-the-server-couldnt-check-the-signature = The mail server couldn't check the signature.
# What the server said of the signature when the message arrived, after what it says now (RFC 9219). $status is one of the three words below.
reader-smime-when-it-arrived = When it arrived: { $status }.
reader-smime-state-verified = verified
reader-smime-state-not-valid = not valid
reader-smime-state-not-checked = not checked
# $date: when the mail server last checked the signature
reader-smime-checked-at = Checked { $date }.

# An SMTP TLS report (RFC 8460): how mail servers' deliveries to your domain used TLS.
reader-tls-report = TLS report
reader-tls-report-from = TLS report from { $organization }, { $start } to { $end }
reader-tls-report-no-policy = no policy
reader-tls-report-sessions = { $successes } delivered over TLS, { $failures } failed

# A part of the message a server converted on the way (RFC 4141).
# $by: the server; $date: when, as written; $was: its form before; $now: its form now; $known: which of date and now are given
reader-converted-by = { $known ->
        [both] { $by } converted a part on { $date }, from { $was } to { $now }.
        [date] { $by } converted a part on { $date }, from { $was }.
        [now] { $by } converted a part from { $was } to { $now }.
       *[neither] { $by } converted a part from { $was }.
    }

reader-converted-a-server = A server

reader-converted-another-form = another form

reader-remote-content-for-this-sender = Remote content for this sender

reader-thread-show-as-tree = Tree

reader-thread-show-by-date = By date

# The open message, where a conversation's tree lists it
reader-thread-reading = Reading now

# A hunk of a patch in a message, quoted alone in a reply to comment under it
reader-quote-hunk = Quote in reply

reader-copy-hunk = Copy hunk

reader-hunk-copied = Hunk copied

reader-hunk-too-large-to-copy = The hunk is too large for Android's clipboard

reader-patch-more-lines = { $count ->
        [one] { $count } more line of the patch
       *[other] { $count } more lines of the patch
    }

# Bidirectional control characters ("Trojan Source") in a patch
reader-patch-reordering = This patch has { $count ->
        [one] a character
       *[other] { $count } characters
    } that reorder text, which can hide what a change does. They're shown as their codes.

# A DMARC aggregate report (RFC 7489): what a receiver saw of mail sent as your domain.
reader-dmarc-report = DMARC report
# $organization: who sent the report; $domain: the domain it is about; $start, $end: dates
reader-dmarc-report-from = DMARC report from { $organization } for { $domain }, { $start } to { $end }
# $messages, $passed, $failed, $quarantined, $rejected: counts of messages
reader-dmarc-report-totals = { $messages } messages: { $passed } passed DMARC, { $failed } failed ({ $quarantined } quarantined, { $rejected } rejected)
# $policy: what the domain asks done with failing mail (as reader-report-delivered, -quarantined, -rejected); $percent: to how much of it
reader-dmarc-report-policy = The domain's policy for mail that fails: { $policy }, for { $percent }% of it
# $policy: as in reader-dmarc-report-policy. Test mode is DMARC's t=y; np= covers subdomains that don't exist.
reader-dmarc-report-policy-all = The domain's policy for mail that fails: { $policy }
reader-dmarc-report-policy-testing = The domain's policy for mail that fails: { $policy }, in test mode
reader-dmarc-report-nonexistent = Subdomains that don't exist: { $policy }

## Report tables (TLS and DMARC reports): column headings and cells

reader-report-domain = Domain
reader-report-policy = Policy
reader-report-successful = Successful
reader-report-failed = Failed
reader-report-failures = Failures
reader-report-failure = Failure
reader-report-receiving-server = Receiving server
reader-report-sending-server = Sending server
reader-report-sessions = Sessions
reader-report-messages = Messages
# What the receiving server did with the mail
reader-report-applied = Applied
# The domain in the messages' From line
reader-report-from-domain = From domain
reader-report-pass = pass
reader-report-fail = fail
reader-report-neutral = neutral
reader-report-delivered = delivered
reader-report-quarantined = quarantined
reader-report-rejected = rejected
# $n: rows a report's table leaves out
reader-report-more = { $n } more not shown

# A feedback report (ARF, RFC 5965): a mail provider's word that a recipient marked mail as spam, or that it failed a sender check.
reader-feedback-report = Feedback report

# $kind: the report's kind, from the standard's registry
reader-feedback-report-kind = { $kind ->
        [abuse] Spam report
        [fraud] Fraud report
        [virus] Virus report
        [not-spam] Not-spam report
        [auth-failure] Authentication failure report
        *[other] Feedback report
    }

reader-feedback-report-says = { $kind ->
        [abuse] A recipient marked a message as spam.
        [fraud] A recipient reported a message as fraud or phishing.
        [virus] A message was reported as carrying a virus.
        [not-spam] A recipient marked a message as not spam.
        [auth-failure] A message failed a sender check (DKIM, SPF or DMARC).
        *[other] A mail provider sent feedback about a message.
    }

# Column headings of the report's table
reader-feedback-detail = Detail

reader-feedback-value = Value

reader-feedback-from = From

reader-feedback-to = To

reader-feedback-subject = Subject

reader-feedback-sent = Sent

reader-feedback-message-id = Message ID

# The sender the sending server gave, which can differ from the From line
reader-feedback-envelope-from = Envelope sender

reader-feedback-envelope-to = Envelope recipient

reader-feedback-arrived = Arrived

reader-feedback-failed-check = Failed check
# $check: the check that failed, from the standard's registry (RFC 6591)
reader-feedback-check = { $check ->
        [adsp] the domain says it signs all its mail (ADSP)
        [bodyhash] DKIM: the text changed after signing
        [revoked] DKIM: the key was revoked
        [signature] DKIM: the signature doesn't verify
        [spf] SPF
        [dmarc] DMARC
        *[other] other
    }
reader-feedback-unaligned = Not aligned
reader-feedback-dkim-signature = DKIM signature
# Whether the failed signature itself asked for reports (RFC 6651): the row's name and value
reader-feedback-requested = Report requested
reader-feedback-requested-by-signature = by the DKIM signature (r=y)
reader-feedback-spf-record = SPF record
reader-feedback-delivery = Delivery

reader-feedback-link = Link

reader-feedback-auth-results = Authentication results

reader-feedback-incidents = Times reported

reader-feedback-reported-by = Reported by

# The software that wrote the report
reader-feedback-reported-with = Reported with

## Proton messages in the reader

# $when: a date and time
proton-extras-deletes-itself = This message deletes itself for everyone on { $when }.
proton-extras-keep = Keep it
proton-extras-kept = It won't delete itself.
proton-extras-scheduled = Proton sends this message at its scheduled time.
proton-extras-tuta-scheduled = Tuta sends this message at its scheduled time.
proton-extras-take-back = Take back
proton-extras-taken-back = Taken back to Drafts.
proton-extras-eo-banner = This message links to a password-protected message.
proton-extras-eo-password = Password
proton-extras-eo-open = Open
proton-extras-eo-reply = Reply
proton-extras-eo-send-reply = Send Reply
proton-extras-eo-attach = Attach Files…
# $name: a file picked for the reply. The button leaves it out.
proton-extras-eo-remove-file = Remove { $name }
proton-extras-eo-replied = Reply sent through Proton.
proton-extras-eo-replied-tuta = Reply sent through Tuta.
proton-extras-eo-password-first = Type the message's password first.
tuta-report-spam = Report spam
tuta-report-phishing = Report phishing
tuta-reported-spam = Reported to Tuta as spam.
tuta-reported-phishing = Reported to Tuta as phishing.
tuta-report-asked-title = { $count ->
        [one] Report this message to Tuta as spam?
       *[other] Report { $count } messages to Tuta as spam?
    }
tuta-report-asked-body = Tuta can then read these messages, and no others, to improve its spam filter.
tuta-report-asked-report = Report
