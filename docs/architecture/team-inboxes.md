# Team inboxes

Team inboxes: `manage/team.rs` (tests in `team_tests.rs`, METADATA and keyword paths against loopback IMAP).
Folders are turned on per computer (`team_folders` preference, `TeamFolder` by `Mailbox::key`).
A conversation is keyed by its first Message-ID (`thread_key`) and named in annotations by a SHA-256 prefix (`thread_hash`).
Status and assignee are labels sent with `Change::Label`, so every provider's label path carries them (`labels_for`, `state_of_labels`, `encode_address` escaping into an atom;
`is_team_label` keeps them out of `Store::labels`, `Mail::shown_labels` and the label pickers);
`thread_state` reopens a waiting or resolved conversation when a newer message came without labels, and `carry_thread_state` writes that back (and the assignee onto newer messages), for the open conversation and, every `CARRY_EVERY`, the newest `CARRY_ROWS` of each team folder (`carry_team_folder`, `Store::newest_summaries`).
Internal notes (`TeamNote`, a `Stampable` keyed `<thread hash>.<uuid>` so removals belong to a conversation) are kept here as the `team_notes:<account>` preference;
on IMAP with METADATA each conversation's are `/shared/vendor/tech.pinal.picacho/team-notes/<hash>` on the folder (read, merged, written back, `share_thread_notes`), on other IMAP servers a read note message (kind `team-notes`, keyword `$TeamNotes`, `is_notes_message` keeps it out of the window's list) in the team folder itself holding that folder's notes (`TeamNote::folder`, `of_folder`, `share_folder_notes`, read at most every `FOLDER_NOTES_EVERY_MS` unless forced;
a folder without new keywords or read-only falls through), else `TEAM_NOTES_LIST`, a `shared::ListKind` (note kind `team-notes`);
a refused SETMETADATA turns the account to the list (`team_metadata:<account>` = 0).
Who is replying is `/shared/vendor/tech.pinal.picacho/replying/<hash>` (`Replying` with `until`, `REPLYING_FOR_MS`), else a `$TeamReplying=<address>` label remembered in `team_replying_marks` and taken off by `clear_replying_marks` at start, or by a teammate with `clear_replying` (the panel's **Clear**, offered for marks without a time;
label marks are read from the listed rows, so they show while the account can't be reached).
Who the person is: `team_member` (the `team_member` preference, else the account's).
The window's side is `display/team.rs` (tests in `team_tests.rs`): `Team` state, `TeamAction`, the folder menu's `team_entry`, `team_chip` in `row_labels`, `team_panel` in the reader (status by `segmented`, assignee, the replying banner, notes), `check_team` (on open and every `RECHECK`), `team_replies_tick` (from the window's tick and composer events: resolves each reply composer's `reply_id` to a copy in a team folder, says it with `set_replying`, renews every `RENEW`, clears when the composer is gone, warns through a notice when someone else replies), and Settings → Composing's `team_settings`.
