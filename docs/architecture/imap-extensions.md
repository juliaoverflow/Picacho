# IMAP extensions and the session stream (COMPRESS, IDLE waits)

IMAP extensions and the session stream (COMPRESS, IDLE waits): `sync/imap.rs` and `sync/stream.rs`;
the session itself (`ImapSession`) is `sync/imap_session.rs`, imap-next's `Client` driven over that stream, their replies read with imap-codec (patched in Picacho-Patches);
Manage's `connection.rs` caches capabilities, namespace and rights per connection.
Push for new mail lives in `manage/watch.rs`; draft sync in `Backend::sync_drafts`, with the server's copies in `manage/draft_copies.rs`.
Servers' `[ALERT]`s: noted in `sync/imap_alerts.rs`, told by `manage/server_alerts.rs`.
Older mail's flags without CONDSTORE: `manage/older_flags.rs`. Mailboxes whose UIDs don't last (UIDNOTSTICKY): `manage/changed_uids.rs`, `store_rekey.rs`.
Lists the server keeps current (CONTEXT=SORT/SEARCH): `sync/imap_context.rs` (`open`, `changes`, `Context::apply`, `cancel`) under `manage/live_context.rs` (`Backend::keep_live`, `LiveQuery`, `LiveEvent`;
one connection of its own, in IDLE), driven by `display/server_extras.rs`'s `keep_list_live` (`LiveKey`, from the server order or a one-folder server search).
CONVERT and URLFETCH are `imap_extra.rs`'s `available_conversions`/`convert_part` and `urlfetch_binary`, used by `Backend::converted_attachment` (the preview, `attachment_preview::server_previewable`) and `Backend::fetch_url_part` (`imap://` links, `links.rs`'s `open_imap_link`).
See [SYNCHRONIZATION.md](SYNCHRONIZATION.md).
