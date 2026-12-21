# Settings → Storage

Settings → Storage: `manage/storage.rs` makes the report (`Backend::storage_report`, off the window's thread, stopping between accounts and folders): per account, `Store::sender_bytes` (one pass grouping a message's copies by Gmail id or EMAILID, then by sender, inside SQLite;
only the largest kept, `TopN`), `largest_messages` (the `message_size` index on `(account, json_extract(data,'$.size'))`) and `largest_attachments` (`json_each` over the `with_attachments` rows), in `store_storage.rs`;
`local_largest` in `local_folders.rs` (every folder's files sized from their directories, only the largest read, from the index while unchanged);
and `DeviceUsage` (the database's file, journal, free pages and sources' lengths;
other folders by `storage::usage`, bounded at `MAX_ENTRIES` and never through a link).
`server_folder_sizes` is IMAP STATUS=SIZE per mailbox (`Connection::folder_sizes`, which `total_size_kib` sums), asked once per account until Refresh.
`display/storage.rs` draws it (`Page::Storage`, `StorageAction`): Strip and Detach go through the reader's `DeleteAttachments`/`DetachAttachments` and Local Folders' `AskRemoveAttachments`, their questions wrapped in `StorageAction::Resume` so confirming brings the Settings dialog back;
`storage_changed` measures again after a message is rewritten while the page is shown.
Local Folders' strip is `Backend::delete_local_attachments`/`detach_local_attachments_then` (`strip_local`): read and rewritten by `sync/mime/strip.rs` outside the tree's lock, then, under it and only if the file is still the one read (`FileStamp`: size, precise mtime, device and inode), written into `tmp` and renamed over it;
its index row is forgotten so the folder reads it again.
