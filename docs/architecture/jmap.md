# JMAP (RFC 8620/8621)

JMAP (RFC 8620/8621): the HTTP/JSON client is `sync/jmap.rs` (requests over RFC 8887 WebSockets where offered, `Session::over_socket` over the session's one WebSocket, `sync/jmap/link.rs` (a thread owning it, matching answers to requests by id and handing StateChanges to `listen_websocket`), with `sync/websocket.rs` (`Transport`: its own TLS connection with the HTTP/1.1 Upgrade, `connect`, or a stream of the web client's HTTP/2 connection, `connect_h2`, RFC 8441 through reqwest patch 0002;
`Session::open_websocket` picks; HTTP/2 tests in `sync/jmap/h2_tests.rs`), else `over_http`;
`/query` pages by anchor, `Session::paged`; sessions without mail, `Session::has_mail`;
writes conditional on the state read, `ifInState`, in `sync/jmap/states.rs`; messages made from their parts, Email/set `create`, in `sync/jmap/structured.rs`;
folder sharing by `shareWith` in `sync/jmap/mail_sharing.rs`, shown by `manage/mailbox_acl.rs`'s dialog as ACL letters;
files kept on the server, FileNode, in `sync/jmap/filenode.rs`; one call a request with result references followed here, `call_one_by_one`, and REST calls to `apiUrlRest`, `rest_address`, for JMAP Essential and REST servers);
`manage/jmap.rs` is what each account operation does for a JMAP account, dispatched from `manage/backend.rs` the way Proton's API is.
See [SYNCHRONIZATION.md](SYNCHRONIZATION.md#jmap).
