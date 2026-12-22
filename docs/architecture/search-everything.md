# Search Everything

Search Everything: `manage/everywhere.rs` (tests in `everywhere_tests.rs`) searches mail, attachments, events, tasks, contacts and notes for one query (`search`, a `Scope`: accounts, kinds, `per_kind`).
Mail comes from the full-text index (`Store::search_texts` for the order, `body_text_matches` and `attachment_text_matches` for which column matched;
one copy per Message-ID; Spam and Trash ranked lower), the rest from what's in memory (`cached_events`, `cached_tasks`, `contacts`, `user_notes`).
Every word must be found at a word's start (`terms`, `Prepared::find`; anywhere in scripts without spaces), case and accents folded;
`score` weighs where (a title most), plus nearness in time and the index's order.
`snippet` cuts the text around the first word found and marks the words (`Marked`), from the preview, the whole text (`fill_mail_snippets`) or the attachments' (`Store::attachment_texts`).
Each `Hit` has its `Target` and its `url` for a note's link. The window's side is `display/everywhere.rs` (`AppView::Search`, its field searched after a pause, a chip per kind, `found_row`, and `open_found` opening a `Target` where it lives);
programs ask the same as `find` (`automation/finding.rs`: `Scope::messages` keeps what `readable_by_programs` allows, `Scope::calendars` the calendars and task lists programs read, `Scope::contact_sources` the address books, never notes;
`Reply::Results`); the command palette lists the best few of each kind (no contacts, listed already) as `Kind::Found` items with a `fixed` score, and Search Everything for what's typed (`add_found_items`, `search_from_palette`).
