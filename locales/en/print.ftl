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

print-too-many-pages = Too many pages: what doesn't fit in 1,000 pages (or 200 for one message) is left out.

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
