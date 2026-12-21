# Notes' Markdown and links (backlinks)

Notes' Markdown and links (backlinks): `manage/note_links.rs` (tests in `note_links_tests.rs`).
A note's text is Markdown in the entry's DESCRIPTION; the Notes view edits it in the formatted composer's `RichEditor` (`to_html`, read with `richtext::html::parse`, whose `safe_href` keeps `mid:` and Picacho's own addresses;
`from_html` back, through htmd, a line break kept as a newline), saving the text as opened unless it changed (`NotesView::loaded`).
Links are addresses: `mid:` for an email, `picacho-event:` (`?at=` a repeat), `picacho-task:`, `picacho-contact:`, `picacho-note:` (`parse_url`, `event_url`…), and `mailto:`.
`Index::build` reads every note's links (and its entry's URL, as notes from email keep) into who links to what;
`linking` lists the notes for any of several (`thread_links`: a message and its `References`).
The view (`display/notes.rs`) builds the index with the notes it lists (`Shown::index`) and shows it in the event, task and contact editors and the reader (`linked_notes`, `linked_notes_card`, with the invitation's event), and under a note (its links, and **Linked from**).
**Link To…** (the toolbar, the slash menu's `SlashCommand::LinkTo`, and `[[`, `RichEditor::wiki_links`) searches with `everywhere` and writes the result's title linked (`insert_linked`).
`[[Title]]` in a note's text (`wiki_titles`, `Linked::Titled`) is resolved to the note so titled when the index is built (`Index::titled`).
A link ⌘/Ctrl-clicked in the editor comes as `RichEvent::OpenLink` (`RichEditor::opens_links`), and `caret_link` offers the one under the cursor;
opening another note or following a link saves the note being edited first (`keep_open_note`).
`draft_about` starts a note about an event, task or contact; an event's links its invitation emails (`event_mail`: the UID in an attachment's or a message's text).
