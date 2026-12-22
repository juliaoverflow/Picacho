# Settings sync

Settings sync: `manage/settings_sync.rs`, a `shared::ListKind` like follow-ups and snoozes, through one chosen account (`SettingsSync`);
`Group::keys` lists the only settings ever taken from the server, and `Group::sealed_only` the groups never shared in the clear (Workspaces, Cleanup, LocalAi, Junk, Notebooks).
With a passphrase (`settings_sync_seal.rs`: Argon2id salted with the account's address, HKDF into a sealing key and key id kept in the store's `KeyStore`;
lists deflated and sealed with AES-256-GCM, the list's name as associated data), settings go in `SEALED_SETTINGS_LIST` and `settings_sync_learning.rs`'s `AI_LIST` (learned category layer as `Learned::to_compact`, replies' use per intent) and `JUNK_LIST` (lessons by Message-ID, stamped when taught;
tombstones from `store_junk`'s `junk_forgotten`; taught here from each computer's own copy by `apply_lessons`) and `settings_sync_notebooks.rs`'s `NOTEBOOKS_LIST` (notebooks on this computer and their notes, `journal_share.rs`'s `shared_notebooks` and `take_shared_notebooks`, which applies the merge as changes under `journal`'s `EDITS`;
removals in `notebooks_shared_gone`), and the clear list is replaced by `SEALED_MARKER`, which `check_plain` turns into `SyncProblem::NeedsPassphrase` elsewhere.
`shared::Codec` seals and opens a list; one that can't be opened is an error before anything merges.
Settings naming accounts travel by address (`settings_sync_portable.rs`, carrying over what names accounts not here).
Groups join one by one (`Joined`). `shared` puts a list longer than `METADATA_MAX`, or one the server won't annotate, in a note with `POINTER` in the annotation.
`settings_sync::applied_at` tells the window (`adopt_synced_settings`) which groups to read again.
Run by the window's `migration_tick` and the background's `upkeep`.
