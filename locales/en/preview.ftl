# src/display/attachment_preview.rs and src/manage/preview: the attachment
# preview, which shows an attachment (a PDF's pages, text, code, a table,
# a document's text) inside Picacho, read only.

# The button that opens an attachment in the preview, in the attachment
# browser's side panel.
preview-view = View

# The preview's views of an attachment (tabs).
preview-pages = Pages
preview-text = Text
preview-table = Table
# An HTML file's source, beside its text.
preview-source = Source

# PDF zoom (tooltips), and back to the width that fits.
preview-zoom-out = Zoom out
preview-zoom-in = Zoom in
preview-fit = Fit width

# Wraps long lines of text, rather than scrolling sideways.
preview-wrap = Wrap lines

# What the attachment is, beside the tabs.
preview-summary-pdf = { $pages ->
        [one] PDF · { $pages } page
       *[other] PDF · { $pages } pages
    }
preview-summary-table = { $rows ->
        [one] { $rows } row
       *[other] { $rows } rows
    } × { $columns ->
        [one] { $columns } column
       *[other] { $columns } columns
    }
# $encoding: the text's encoding (UTF-8, windows-1252…).
preview-summary-text = { $encoding } · { $lines ->
        [one] { $lines } line
       *[other] { $lines } lines
    }
preview-summary-document = Text read from the document (its layout isn't kept)

# Notes above what is shown.
# $error: why the pages can't be shown (preview-pdf-… below).
preview-pdf-no-pages = { $error } Its text is shown instead.
preview-more-pages = { $count ->
        [one] { $count } more page isn't shown.
       *[other] { $count } more pages aren't shown.
    }
preview-truncated = This file is long: only its beginning is shown.
# Characters that reverse or reorder the text after them (used to disguise
# text, as in "Trojan Source" attacks).
preview-bidi = { $count ->
        [one] This text has a character that changes the order text is shown in. It's shown as its code (like ⟨U+202E⟩), so it can't disguise the text.
       *[other] This text has { $count } characters that change the order text is shown in. They're shown as their codes (like ⟨U+202E⟩), so they can't disguise the text.
    }

preview-loading = Opening { $name }…
preview-pdf-text-loading = Reading the PDF's text…
preview-page-of = Page { $page } of { $count }

# At the foot of the preview.
preview-read-only = Read-only preview: nothing in this file is run, and nothing it links to is loaded.
preview-copy-text = Copy Text
preview-copied = Copied the text to the clipboard.
preview-open-elsewhere = Open in Another App

# Why an attachment (or a page) can't be shown.
preview-file-too-large = This file is too large to preview. Open it in another app or save it.
preview-not-text = This file isn't text, so it can't be shown as text.
preview-no-text = No text could be read from this file.
preview-pdf-invalid = This isn't a PDF Picacho can read, or it's damaged.
preview-pdf-encrypted = This PDF is protected with a password, so its pages can't be shown.
preview-pdf-no-such-page = This page isn't in the PDF.
preview-pdf-page-size-invalid = This page's size isn't valid.
preview-pdf-page-unreadable = This page couldn't be drawn.
preview-pdf-too-slow = This page took too long to draw, so drawing it was stopped.
preview-pdf-renderer-stopped = The PDF's pages couldn't be drawn: drawing them stopped, perhaps because the file needs too much memory.
