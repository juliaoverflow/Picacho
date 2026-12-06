# src/display/print_preview.rs, src/manage/printing.rs and the printing in src/display/tools.rs.

print-preview-title = Print Preview

print-paper = Paper

print-paper-automatic = Automatic

print-paper-letter = Letter

print-paper-legal = Legal

print-orientation = Orientation

print-portrait = Portrait

print-landscape = Landscape

print-margins = Margins

print-margins-narrow = Narrow

print-margins-normal = Normal

print-margins-wide = Wide

print-scale = Scale

print-headers = Headers

print-header-full = Full

print-header-compact = Compact

print-header-none = None

print-footer = Footer

print-page-numbers = Page numbers

print-title-and-date = Title and date printed

print-messages = Messages

print-each-on-a-new-page = Start each message on a new page

print-page-of = Page { $page } of { $count }

print-messages-title = { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

print-message-count = { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

print-summary = { $count ->
        [one] { $count } message
       *[other] { $count } messages
    } · { $pages ->
        [one] { $pages } page
       *[other] { $pages } pages
    }

print-laying-out = Laying out pages…

print-updating = Updating…

print-more-pages-not-shown = { $count ->
        [one] { $count } more page prints, not shown here
       *[other] { $count } more pages print, not shown here
    }

print-too-many-pages = Too many pages: what doesn't fit in 5,000 pages (or 500 for one message) is left out, and the pages say so.

print-nothing-to-print = There's nothing to print.

print-save-as = Save as

print-text = Text

print-print = Print…

print-save-as-html = Save as HTML…

print-save-as-text = Save as Text…

print-print-selected = Print selected messages

print-select-messages-to-print = Select the messages to print first.

print-only-the-first = { $count ->
        [one] Only the first message is printed at once.
       *[other] Only the first { $count } messages are printed at once.
    }

print-some-couldnt-be-read = { $count ->
        [one] { $count } message couldn't be downloaded whole: its preview is printed instead.
       *[other] { $count } messages couldn't be downloaded whole: their previews are printed instead.
    }

print-saving = Saving…

print-saved-as-html = Saved as HTML

print-saved-as-text = Saved as text

print-couldnt-save = Couldn't save the file: { $e }

# A whole conversation printed or saved as one document: its subject (Re:
# and Fwd: taken off) and how many messages it has.
print-conversation-title = { $subject } ({ $count ->
        [one] { $count } message
       *[other] { $count } messages
    })

# The reader's and the message list's menus, the File menu and the command
# palette: the open message's whole conversation, oldest first, as one
# document.
print-print-conversation = Print Conversation…

print-save-conversation-as-pdf = Save Conversation as PDF…

# A header field, the message's own identifier (RFC 5322); kept as written.
print-message-id = Message-ID

# Above a message's subject when several are printed together.
print-message-of = Message { $number } of { $count }

# In a message's headers: it couldn't be downloaded whole, so what the
# list has of it was printed.
print-only-the-preview = Only this message's preview could be printed: it couldn't be downloaded whole.

# The contents page: the dates the messages were sent between.
print-date-span = { $first } – { $last }

# The contents page: who the messages are from.
print-people = People: { $people }

print-people-and-more = People: { $people } and { $count ->
        [one] { $count } other
       *[other] { $count } others
    }

# The contents page: when it was printed (a date and time).
print-printed-on = Printed { $date }

# The contents page's column headings, and its bookmark in the PDF.
print-subject = Subject

print-page = Page

print-contents = Contents

# The print preview's choices.
print-contents-page = Begin with a contents page

print-archival = Archival PDF (PDF/A-2b) when saving

# A notice on the pages, below a message cut short.
print-message-cut-short = This message continues past the most pages printed for one message: the rest of it is left out.

# A notice at the end of the pages.
print-messages-left-out = { $count ->
        [one] { $count } more message wasn't printed: what's printed at once stops at { $pages } pages.
       *[other] { $count } more messages weren't printed: what's printed at once stops at { $pages } pages.
    }

# While the print preview lays out several messages.
print-laying-out-messages = Laying out message { $done } of { $count }…

# While several messages are printed or saved.
print-progress = Preparing message { $done } of { $count }…

# Saved as an ordinary PDF: what it shows (a font that may not be
# embedded, a character no font has) can't be kept as PDF/A.
print-saved-not-archival = Saved as PDF; it couldn't be made archival (PDF/A), so it's an ordinary PDF.

# Printing or saving a conversation: its server is asked for the messages
# of it filed elsewhere or not listed yet first.
print-finding-conversation = Finding the rest of the conversation…

print-conversation-not-completed = The server couldn't be reached: only the conversation's messages on this device are included.

# Saved as PDF/A, with some text drawn as shapes: its font's license
# doesn't allow embedding it, which PDF/A requires.
print-saved-archival-outlined = Saved as an archival PDF (PDF/A). Some text is drawn as shapes, so it can't be searched: its font doesn't allow being embedded.
