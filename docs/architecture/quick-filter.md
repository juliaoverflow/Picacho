# The Quick Filter bar

The Quick Filter bar: `display/quick_filter.rs`. `Criteria` (toggles as bits, tags picked, the text's words, `Scopes`) is what `apply_filter`'s `keep` asks through `Criteria::keeps`, on the list's filtering threads, with a `Lookup` of the open message, the address book's addresses (read off the UI thread by `load_quick_contacts`, again when the preferences' revision moved, from `refresh_counts`) and the Body scope's hits from `Store::body_text_matches` (the FTS5 index's `body` column, every word, bounded).
Text is cut to 256 characters and 16 words; matching avoids lowercasing ASCII text.
`Filter` doubles as the View menu's single filters (`Action::SetFilter`, `set_quick_only`);
the Filter menu and the bar toggle (`Action::QuickFilter`). The `quick_filter` window-state preference keeps shown, pinned and scopes (read leniently, at most 4 KB);
`quick_left_mailbox` clears the rest unless pinned, and a tab keeps its `Criteria` in `TabPlace::view`.
