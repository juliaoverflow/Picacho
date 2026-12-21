# Local Folders (mail apart from any account)

Local Folders (mail apart from any account): `manage/local_folders.rs` (a `Backend` submodule;
tests in `local_folders_tests.rs`). The tree is `Local Folders` in the data directory or the `local_folders_root` preference's absolute path (not backed up;
`set_local_root` takes only an empty folder, one marked `.picacho-local-folders`, or one holding only Maildirs, never one overlapping the data directory or the Maildir tree).
A folder is a `FolderPath` (names checked by `check_name`: no separators, controls, leading or trailing dots, `cur`/`new`/`tmp` or Windows' device names;
at most `MAX_DEPTH` deep) whose directory holds a Maildir and its subfolders (Dovecot's `fs` layout).
Walks never follow links (`real_tree_dir` for every directory on a path; `files`/`children` by `DirEntry::file_type`) and are bounded (`MAX_FOLDERS`, `MAX_LISTED`, `SUMMARY_BYTES` read to list a file, `store::MAX_SOURCE` to open one).
A message is its file's unique name; marks are its Maildir flags, changed by renaming (`mark_local`).
Deliveries (`deliver`) write into `tmp`, sync, rename into `cur` and sync the directory, under the process-wide `TREE` lock that also covers folder renames, moves and deletions.
`copy_to_local` (and `archive_to_local` for a mailbox's cached rows, oldest first) copies `Backend::portable` sources, counts a Message-ID the folder has as kept, and with removal calls `archive::remove_copied` (shared with `move_to_account`) after each `CHUNK`;
`restore_from_local` goes through `import_one`. `manage/store_local.rs` keeps `local_index`, a cache of each file's summary keyed by (directory, unique name) and trusted while size and mtime match;
folder renames and moves carry their subtree's rows (`move_local_index`), and `local_folders` prunes folders gone only when the folder set changes (`PRUNED`).
The window's side is `display/local_folders.rs` (`AppView::LocalFolders`; `LocalView`, `LocalAction`, `LocalModal` for the name and archive dialogs;
`local_entries` adds Copy/Move to Local Folder… to message and selection menus, `mailbox_entries` Archive to Local Folders…);
long work is one `Job` at a time with a Stop flag, and local messages open in a message window through `show_mail_window`, as email files do.
Sealing is `manage/local_folders_seal.rs`: a file is sealed while the database is encrypted (`local_seals`) or when `ZERO_ACCESS` says so (Pinal Mail's decrypted sources, `copy_to_local`), with Local Folders' own AES-256-GCM key in the store's `KeyStore` (named by the `local_folders_key` preference, made on first need and read back before use;
a key fingerprint in each file's header tells another key's files from damaged ones);
every read goes through `local_read`/`local_open`, every write through `local_deliver`/`local_bytes`, and a sealed file's index row is sealed too (`row_data`/`row_summary`).
`local_upkeep` converts files when the database's encryption changes (`local_seal_pending` compares `local_folders_sealed` with it), from the background's `upkeep`, the window's `migration_tick` and as a job when the page opens.
Deleting goes through the Trash (`trash_of`: the top folder called Trash, case aside;
`delete_local`, `delete_local_folder` returning `Deleted`, `empty_local_trash`;
the Trash can't be relocated). `archive_to_local` lists the mailbox whole with `list_whole_mailbox` (pages of `search_server` with `before:` a day, overlapping by two days, `unlisted` counting what a too-full stretch left), falling back to cached rows when the server is unreachable and nothing is to be removed;
the Message-ID matched is the source's (`header_message_id`). The preview draws HTML in its own `HtmlView` (`LocalView::subscribe` routes its links through `open_email_link`), and `local_attachment` saves attachments.
A tree another app keeps in sync (mbsync, isync, offlineimap) is a chosen location with `SYNCED_PREFERENCE` on (`set_local_root` turns it on when `sync_tool_tree` finds mbsync's state files or `,U=` names;
the location menu's `LocalAction::ToggleSynced`): its files are never sealed (`local_seals`), zero-access mail is refused there (`local_bytes`), and `transfer_local` names moved files by `moved_unique` (without `,U=`/`,FMD5=`).
Every folder ↔ directory mapping goes through `local_folders_tree.rs`'s `Tree` (`Backend::local_tree`: the root and `Layout`, `local_folders_layout` for a chosen location, found by `tree::detect` when it's chosen): `Nested`, `MaildirPlus` (the root is `INBOX`, folders `.A.B`) and `Flat` (`A.B`), the dotted ones in modified UTF-7, with implied parents (no directory until `local_deliver` makes one);
`folders`, `children`, `exists`, `subtree` (each directory a rename or delete touches), `taken` and `trash`.
The page watches the tree once read (`manage/local_watch.rs`'s `TreeWatch`: `notify`'s recursive watch on desktops and Android, never following links, changes in `tmp` and other apps' hidden files (`NOT_FOLDERS`, any hidden name below the top) passed over;
`poll` compares `local_folders::tree_stamp`, the folders' directory times, where the system can't tell or may miss changes), and `MailApp::local_watch_tick`, once a second while the page shows, reads the folders again once a change has settled (`QUIET`, at most `MOST_WAIT`).
