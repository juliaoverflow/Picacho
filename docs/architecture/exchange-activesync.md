# Exchange ActiveSync (`Account::activesync`, an Exchange account whose `ews_url` is `/Microsoft-Server-ActiveSync`)

Exchange ActiveSync (`Account::activesync`, an Exchange account whose `ews_url` is `/Microsoft-Server-ActiveSync`): `sync/ews/activesync.rs` is the client (`Session`: OPTIONS, Provision, FolderSync, Sync, ItemOperations, MoveItems, SendMail, Ping, GetItemEstimate;
`State` holds the device id and keys, kept through `Session::open`'s callback), `sync/ews/activesync/wbxml.rs` the WBXML codec, sign-in shared with EWS through `send_as`.
`manage/activesync.rs` does the account operations; the `*_ews` functions in `manage/ews.rs` hand over to it, `check_ews` falls back to it where the server has no EWS, and `ews_session` refuses what only EWS does.
Tests: the EWS fake answers ActiveSync too (`sync/ews/activesync/tests.rs`, `manage/activesync_tests.rs`).
