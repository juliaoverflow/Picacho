# src/display/composer.rs and nearby views.

composer-recipients = Recipients

composer-cc = Cc

composer-bcc = Bcc

composer-where-replies-go = Where replies go

composer-subject = Subject

composer-find-an-address = Find an address

composer-write-your-message = Write your message…

composer-forward = Forward

composer-reply = Reply

composer-new-message = New Message

composer-pasted-image = Pasted image.{ $extension }

composer-paste-without-formatting = Paste without formatting

composer-paste-with-formatting = Paste with formatting

composer-choose-a-time-in-the-future = Choose a time in the future.

composer-sends-only-as-its-aliases-choose = { $email } sends only as its aliases. Choose an alias in From.

composer-add-at-least-one-recipient = Add at least one recipient.

composer-reply-to = Reply-To: { $e }

composer-send-unencrypted = Send unencrypted?

composer-send-without-the-quote = Send Without the Quote

composer-keep-editing = Keep Editing

composer-this-message-has-no-subject = This message has no subject.

composer-the-message-mentions-an-attachment-but = The message mentions an attachment, but nothing is attached.

composer-recipients-outside-organization = { $count ->
        [one] 1 recipient is outside your organization: { $names }.
       *[other] { $count } recipients are outside your organization: { $names }.
    }

composer-recipients-outside-organization-more = { $count ->
        [one] 1 recipient is outside your organization: { $names } and { $more } more.
       *[other] { $count } recipients are outside your organization: { $names } and { $more } more.
    }

composer-reply-goes-to-many = { $count ->
        [one] This reply goes to 1 person.
       *[other] This reply goes to { $count } people.
    }

composer-schedule-anyway = Schedule anyway?

composer-send-anyway = Send anyway?

composer-schedule = Schedule

composer-send = Send

composer-not-sent = Not sent { $when }: { $send_error }

composer-scheduled-to-send-it-waits-in = Scheduled to send { $when }. It waits in Drafts until then while Picacho is open.

composer-dont-send-later = Don't Send Later

composer-remind-me-if-no-reply = Remind me if no reply

composer-reminds-you-if-no-reply = { $days ->
        [1] If nobody replies within a day, Picacho reminds you.
        [7] If nobody replies within a week, Picacho reminds you.
        [14] If nobody replies within two weeks, Picacho reminds you.
       *[other] If nobody replies within { $days } days, Picacho reminds you.
    }

composer-remind-me-if-nobody-replies = REMIND ME IF NOBODY REPLIES

composer-dont-remind-me = Don't Remind Me

composer-rich-text = Rich text

composer-send-later = Send Later

composer-send-later-2 = SEND LATER

composer-no-templates-yet-write-a-message = No templates yet. Write a message you send often, then save it here.

composer-save-this-message-as-a-template = Save This Message as a Template

composer-write-something-first-then-save-it = Write something first, then save it as a template

composer-template = Template

composer-attach = Attach

composer-save-draft = Save draft

composer-move-into-main-window = Move into main window

composer-restore = Restore

composer-minimize = Minimize

composer-exit-full-size = Exit full size

composer-full-size = Full size

composer-open-in-new-window = Open in new window

composer-pop-out-reply = Pop out reply

composer-save-and-close = Save and close

composer-new-alias-for = New { $label } alias for { $email }

composer-removed-address = Removed address

composer-this-address-was-removed-from-choose = This address was removed from { $email }. Choose another.

composer-sent-through = Sent through { $host }.

composer-sent-through-s-server = Sent through { $email }'s server.

composer-choose-an-alias = Choose an alias

composer-sends-only-as-its-aliases-settings = { $email } sends only as its aliases (Settings → Forwarding).

composer-no-longer-exists-choose-another-address = { $send_as } no longer exists. Choose another address.

composer-sent-through-from-recipients-see = Sent through { $label } from { $email }. Recipients see { $email2 }.

composer-from = From

composer-accounts = Accounts

composer-through = Through { $host }

composer-through-2 = Through { $email }

composer-aliases = { $label } aliases

composer-sends-through = Sends through { $email }

composer-through-3 = { $note } · through { $email }

composer-no-address-matches = No address matches.

composer-to = To

composer-reply-to-2 = Reply-To

composer-bold = Bold

composer-italic = Italic

composer-underline = Underline

composer-strikethrough = Strikethrough

composer-code = Code

composer-heading = Heading

composer-bulleted-list = Bulleted list

composer-numbered-list = Numbered list

composer-quote = Quote

composer-link = Link

composer-link-address = Link address

composer-remove-link = Remove link

composer-aligned-left-center = Aligned left: center

composer-centered-align-right = Centered: align right

composer-aligned-right-align-left = Aligned right: align left

composer-clear-formatting = Clear formatting

composer-no-spelling-suggestions = No suggestions

composer-learn-spelling = Learn spelling

composer-ignore-spelling = Ignore spelling

# The footer button's tooltip: the language this message's spelling is checked in.
composer-spelling-language = Spelling language: { $language }

# Spelling checked in the app's and the system's languages, none chosen.
composer-spelling-automatic = Automatic

composer-spelling-automatic-hint = The app's and system's languages

composer-check-spelling-in = Check this message's spelling in

composer-spelling-looking = Looking for dictionaries…

composer-spelling-no-dictionaries = No spelling dictionaries are installed

# A language chosen for the draft (on another computer, say) with no dictionary here.
composer-spelling-missing = { $language } (no dictionary here)

composer-cut = Cut

composer-copy = Copy

composer-paste = Paste

composer-select-all = Select All

composer-preview = Preview

composer-remove = Remove

composer-sending = Sending…

composer-draft-saved = Draft saved

composer-editing = Editing…

composer-send-later-3 = Send later…

composer-attach-files-or-drop-them-here = Attach files (or drop them here)

composer-templates = Templates

# The heading over the templates in the composer's templates menu, in capitals
composer-templates-heading = TEMPLATES

composer-formatting-on-sent-with-bold-lists = Formatting on: sent with bold, lists and links

composer-plain-text-turn-formatting-on = Plain text: turn formatting on

composer-signed-with-your-openpgp-key = Signed with your OpenPGP key

composer-sign-with-your-openpgp-key = Sign with your OpenPGP key

composer-signed-with-your-s-mime-certificate = Signed with your S/MIME certificate

composer-sign-with-your-s-mime-certificate = Sign with your S/MIME certificate

composer-normal-priority-mark-as-important = Normal priority: mark as important

composer-high-priority-mark-as-low-priority = High priority: mark as low priority

composer-low-priority-back-to-normal = Low priority: back to normal

composer-encrypted-to-each-recipients-openpgp-key = Encrypted to each recipient's OpenPGP key

composer-encrypt-with-openpgp-picacho-looks-up = Encrypt with OpenPGP (Picacho looks up recipients' keys)

composer-encrypted-to-each-recipients-s-mime = Encrypted to each recipient's S/MIME certificate

composer-encrypt-with-s-mime-recipients-must = Encrypt with S/MIME (recipients must have sent you signed mail)

composer-the-subject-is-encrypted-too-others = The subject is encrypted too (others see “...”)

composer-encrypt-the-subject-too = Encrypt the subject too

composer-using-s-mime-switch-to-openpgp = Using S/MIME: switch to OpenPGP

composer-using-openpgp-switch-to-s-mime = Using OpenPGP: switch to S/MIME

composer-sent-as-inline-pgp = Sent as inline PGP (plain text, for apps without PGP/MIME): switch to PGP/MIME

composer-sent-as-pgp-mime = Sent as PGP/MIME: switch to inline PGP for apps that read only that

composer-discard-draft = Discard draft

composer-new-message-2 = New message

composer-slash-heading-1 = Heading 1

composer-slash-heading-1-detail = A large section title

composer-slash-heading-2 = Heading 2

composer-slash-heading-2-detail = A section title

composer-slash-heading-3 = Heading 3

composer-slash-heading-3-detail = A smaller title

composer-slash-bulleted-list = Bulleted list

composer-slash-bulleted-list-detail = A list with bullets

composer-slash-numbered-list = Numbered list

composer-slash-numbered-list-detail = A list with numbers

composer-slash-quote = Quote

composer-slash-quote-detail = Text set apart as quoted

composer-slash-code-block = Code block

composer-slash-code-block-detail = Text in a fixed-width font, as typed

composer-slash-table = Table

composer-slash-table-detail = A grid of 2 rows and 3 columns

composer-slash-divider = Divider

composer-slash-divider-detail = A line across the message

composer-slash-emoji = Emoji

composer-slash-emoji-detail = Choose an emoji

composer-slash-date = Today’s date

composer-slash-date-detail = The date, written out

composer-slash-time = The time

composer-slash-time-detail = The time now

composer-slash-no-match = No commands match

composer-slash-template = Template

composer-find = Find

composer-replace-with = Replace with

composer-replaced = { $count ->
        [one] Replaced 1 match
       *[other] Replaced { $count } matches
    }

composer-no-matches = No matches

composer-match-of = { $current } of { $count }

composer-previous-match = Previous

composer-next-match = Next

composer-match-case = Match case

composer-replace = Replace

composer-replace-all = Replace all

composer-close-find = Close find

composer-find-and-replace = Find and Replace

composer-find-an-emoji = Find an emoji

composer-recently-used = Recently used

composer-no-emoji-found = No emoji found

composer-insert-emoji = Insert emoji

composer-text-style = Text color, font and size

composer-automatic-color = Automatic

composer-no-highlight = No highlight

composer-default-font = The message’s font

composer-normal-size = Normal

composer-text-color = Text color

composer-highlight = Highlight

composer-size = Size

composer-font = Font

composer-table = Table

composer-insert-table = Insert table

composer-table-size = { $rows } × { $columns } table

composer-insert-row-above = Insert row above

composer-insert-row-below = Insert row below

composer-insert-column-left = Insert column left

composer-insert-column-right = Insert column right

composer-widen-column = Widen column

composer-narrow-column = Narrow column

composer-equal-columns = Equal column widths

composer-delete-row = Delete row

composer-delete-column = Delete column

composer-delete-table = Delete table

composer-drag-column-edges = Drag the edges between columns to resize them.

composer-pictures-size = Pictures: { $size }

composer-pictures-size-tip = How large pictures are sent: smaller ones go faster and fill less of everyone’s mailbox. Click to change.

composer-too-large-encrypted = These attachments may be too large to send, and an encrypted message can’t share them as links.

composer-too-large-shared = Too large to send by mail: the largest files go as links from { $host }.

composer-too-large-set-up-cloud = These attachments may be too large to send. Set up cloud storage in Settings → Composing to share them as links.

composer-more = More

composer-mail-merge = Mail merge

composer-mail-merge-2 = Mail merge…

composer-close-mail-merge = Close mail merge

composer-merge-explained = Send this message to each person in a spreadsheet saved as CSV. Put a column’s placeholder in the subject or text, and each message gets that person’s value.

composer-merge-choose = Choose a CSV file…

composer-merge-other-file = Other file…

composer-merge-file = { $file }: { $count ->
        [one] 1 row
       *[other] { $count } rows
    }

composer-merge-addresses-from = Addresses from the column

composer-merge-next-column = Use the next column

composer-merge-placeholders = Placeholders (put where the cursor is)

composer-merge-preview = Message { $current } of { $count }

composer-merge-to = To: { $to }

composer-merge-skipped = { $count ->
        [one] 1 row has no email address and is skipped.
       *[other] { $count } rows have no email address and are skipped.
    }

composer-merge-no-copies = Cc and Bcc aren’t used: each message goes only to its row’s address.

composer-merge-no-addresses = No row has an email address in the column chosen.

composer-merge-confirm = { $count ->
        [one] Send 1 personalized message?
       *[other] Send { $count } personalized messages?
    }

composer-merge-send = { $count ->
        [one] Send 1 message
       *[other] Send { $count } messages
    }

composer-merge-sending = Sending { $current } of { $count }…

composer-snippets = Snippets
# Headings in the templates menu: the sending Tuta account's own
composer-tuta-templates = Tuta templates
composer-tuta-knowledge-base = Knowledge base

composer-snippet = Snippet

composer-save-selection-as-snippet = Save selection as snippet

composer-select-text-for-a-snippet = Select the text to keep as a snippet first.

composer-ask-for-read-receipt = Ask for a read receipt

composer-ask-for-delivery-receipt = Ask for delivery reports

# RFC 10080's Expires header: when the message loses its validity. Recipients'
# apps may show it as expired after that; nothing is deleted.
composer-set-expiry-date = Set expiry date…

composer-change-expiry-date = Change expiry date…

# Heading of the date picker (a page on phones)
composer-expiry-date = Expiry Date

composer-expiry-date-2 = EXPIRY DATE

# The picker's button that confirms the date
composer-set-expiry = Set

# $when: a day and time, such as "Tomorrow at 5:00 PM"
composer-expires-on = Expires { $when }

composer-change-expiry = Change

composer-remove-expiry = Remove

composer-custom-headers = Custom headers

composer-custom-headers-add = Add custom headers…

composer-custom-headers-edit = { $count ->
        [one] Custom headers (1)…
       *[other] Custom headers ({ $count })…
    }

composer-custom-headers-summary = Custom headers: { $names }

composer-custom-headers-placeholder = X-Header-Name: value

composer-custom-headers-caption = One a line, as “X-Name: value”. Names start with “X-”.

composer-custom-headers-close = Close custom headers

composer-edit-html = Edit HTML

composer-html-source-back = Back to the formatted editor

composer-html-source-notice = Editing the HTML: it’s sent as written. Going back to the formatted editor may simplify what it can’t show, such as some layouts.

composer-autocrypt-tip-encrypt = Autocrypt suggests encrypting

composer-autocrypt-tip-discourage = Autocrypt discourages it: some recipients may not read encrypted mail

composer-autocrypt-tip-disable = No key is known yet for some recipients

composer-autocrypt-suggests-encrypting = Everyone you’re writing to can read encrypted mail and prefers it (Autocrypt).

composer-autocrypt-suggests-encrypting-reply = This answers encrypted mail, and everyone you’re writing to can read encrypted mail: encrypt the reply too?

composer-autocrypt-encrypt = Encrypt

composer-autocrypt-not-now = Not Now

composer-autocrypt-discourages-encrypting = Some recipients may not be able to read encrypted mail: their key is old (their mail has come without it for a while) or came only from someone else’s message.

composer-autocrypt-no-key-yet = No key is known yet for some recipients; Picacho looks for them when sending, and says who has none.
# $addresses: the recipients, comma-separated
composer-tuta-keys-changed = { $count ->
        [one] The key of { $addresses } changed. Tuta won't send until you accept it.
       *[other] Keys changed for { $addresses }. Tuta won't send until you accept them.
    }
composer-tuta-keys-accept = Accept new keys
composer-tuta-keys-accepting = Accepting…

composer-autocrypt-discouraged-doubt = Some recipients may not be able to read encrypted mail: their key is old or came only from someone else’s message (Autocrypt).

## Insert Available Times: free times from the calendar, written into the
## message.

# The More menu's entry
composer-available-times = Insert available times…
composer-available-title = Insert Available Times
composer-available-close = Close available times
composer-available-explained = Your free times within your working hours, from the calendar, written where the cursor is.
composer-available-length = Meeting length
# $minutes: a number of minutes
composer-available-minutes = { $minutes } min
composer-available-within = Within
# $days: a number of days (3, 7 or 14)
composer-available-days = { $days ->
        [one] 1 day
       *[other] { $days } days
    }
composer-available-also-in = Also show times in
composer-available-zone-hint = Their city or zone (optional)
composer-available-looking = Looking at your calendar…
composer-available-none = No free time in your working hours then.
composer-available-no-calendar = Connect a calendar to offer your free times.
composer-available-insert = Insert
composer-slash-available = Available times
composer-slash-available-detail = Your free times from the calendar

# Plus addressing (you+tag@domain) in From.
composer-plus-tag = +tag
composer-plus-tag-make = Send from a +tag address, made for whom this is to
composer-plus-tag-another = Make another tag
composer-plus-tag-remove = Send from the address without a tag
composer-plus-tag-placeholder = tag
composer-plus-tag-invalid = “{ $tag }” can't be a tag: use letters, digits, “-”, “_” or “.”, up to 40.

## Writing help (src/display/composer/assist.rs)

# The footer's button and its menu's name
composer-assist = Writing help

composer-assist-menu-caption = Works on what you selected, or on everything you wrote.

# Tasks, in the menu, the slash menu and the panel's heading
composer-assist-replies = Suggest replies

composer-assist-expand = Write it out

composer-assist-professional = Make it professional

composer-assist-friendly = Make it friendly

composer-assist-concise = Make it concise

composer-assist-proofread = Proofread

# Under each task in the slash menu
composer-assist-slash-detail = Writing help, on this device

composer-assist-working = Writing on this device…

composer-assist-stop = Stop

composer-assist-close = Close

composer-assist-try-again = Try again

composer-assist-replace = Replace

composer-assist-open-settings = Open Settings

composer-assist-unchanged = No corrections needed.

composer-assist-ready = A suggestion is ready.

composer-assist-replies-ready = { $count ->
        [one] { $count } reply suggested.
       *[other] { $count } replies suggested.
    }

# Above a proofreading's changes, struck through and written in
composer-assist-changes = { $count ->
        [one] { $count } change
       *[other] { $count } changes
    }

# $service: "Qwen3 1.7B", "Apple Foundation Models", "Gemini Nano"
composer-assist-written-by = Written by { $service }. Check it before you send it: it can get things wrong.

composer-assist-on-device = Runs on this device. Nothing is sent anywhere or kept.

composer-assist-not-in-html = Writing help works on the message’s text, not on hand-written HTML.

composer-assist-select-text = This part has pictures, tables or lines. Select the text to work on.

composer-assist-changed = The text changed since this was written. Try again.

composer-plus-tag-refused-before = This address's server refused its plus addresses before

## A Proton message's own options (More menu)

composer-proton-options = Password and expiration
composer-proton-password = Password for recipients outside Proton
composer-proton-hint = Password hint
composer-proton-password-caption = Recipients Proton can't encrypt for read it on Proton's site with this password. Tell them the password another way.
composer-proton-expires = Delete for everyone after
composer-proton-expires-never = Never
composer-proton-expires-hour = 1 hour
composer-proton-expires-day = 1 day
composer-proton-expires-week = 1 week
composer-proton-expires-four-weeks = 4 weeks
composer-proton-summary-both = Password protected, and deletes itself after sending
composer-proton-summary-password = Password protected for recipients outside Proton
composer-proton-summary-expires = Deletes itself for everyone after sending
composer-tuta-options = Password for recipients outside Tuta
composer-tuta-password = Password for recipients outside Tuta
composer-tuta-password-caption = Recipients without Tuta read it at Tuta with this password. Tell them the password another way.
composer-tuta-summary-password = Password protected for recipients outside Tuta

# Attaching a file the JMAP mail server keeps (its files).
composer-server-files-title = Attach from Server Files
composer-server-files-reading = Reading the server's files…
composer-server-files-none = The server keeps no files yet.
# $name: the file's name
composer-server-files-attach = Attach { $name }
