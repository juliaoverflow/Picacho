# Archiving by date and folder cleanup

Archiving by date and folder cleanup: `manage/retention.rs` (a `Backend` submodule;
the `retention` preference, `RetentionSettings`, not shared by `settings_sync` since it names this computer's accounts;
run records in `retention_runs`). `Backend::change_many` sends `Change::Move(Folder::Archive)` through `archive_dated`, which groups mail by `Granularity::segments` and resolves each period's folder with `dated_archive_folder` (IMAP: `child_folder_name` inside `Connection::standard_folder`'s Archive, or `Archives` at the top on Gmail;
JMAP: `Mailbox/set` under the archive role; Proton, Gmail's API, Graph and EWS: `create_remote_folder` under `Archives`), then moves with `change_many_now` (`MoveTo`), falling back to the plain Archive folder when no folder can be had.
Undo finds dated archives through `dated_archive_target` (IMAP) or the cached row (by-id providers, `undo_by_id`, which restores with `change_many_now` so nothing is refiled).
Cleanup rules (`Policy`) run through `apply_policy`: server searches (`search_server` with `before:` and an everything query for keep-latest), `choose` (exact cutoff, sparing, oldest first, `BATCH` at a time), then `delete_forever` or a move to Trash.
`retention::upkeep` runs the most overdue rule, one per call, from the background monitor's `upkeep` and the window's 20-second timer (`MailApp::retention_tick`), claimed in its run record first and guarded per store in-process.
`empty_on_exit` empties Trash/Spam per account on threads with a deadline, from `MailApp::begin_closing` (phones: `quit_after_emptying`).
Rules follow `rename_remote_folder` and go with `delete_remote_folder`. The UI is `display/retention.rs` (Settings → Rules & Layout's last cards, the mailbox menu's Cleanup Rule…).
