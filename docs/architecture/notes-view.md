# Notes view

Notes view: `manage/journal.rs` (notebooks on this computer, or VJOURNAL calendars in a CalDAV calendar source or, with Notes turned on for it (`set_account_notes`, the `calendar_notes` preference), a zero-access Pinal or a Proton one;
`NoteServer` says which, `on_note_server`/`ns_*`; `sync_notes` writes what waits, then reads), `manage/journal_pinal.rs` (sealed notebooks through `za_collections`, `za_dav_changes` and `za_dav_put`), `manage/proton_pim.rs` (Proton Drive's;
see [proton-tasks-and-notes.md](proton-tasks-and-notes.md)), Settings → Calendar's `account_switches`, `sync/caldav/journal.rs` (VJOURNAL parsed and written back keeping others' properties;
discovery, read, conditional PUT/DELETE, MKCALENDAR for VJOURNAL), `store_notes.rs` (`journal_notebooks`, `journal_notes` with their state;
`journal_revision` tells the view when to read them again).
