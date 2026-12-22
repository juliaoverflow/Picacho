# The Gmail API and Microsoft Graph (`Account::api`, Gmail and Outlook accounts only)

The Gmail API and Microsoft Graph (`Account::api`, Gmail and Outlook accounts only): `sync/gmail.rs` and `sync/graph.rs` are the clients, over `sync/rest.rs` (the token, errors, throttling, and a loopback test server);
`sync/graph/dav.rs` is Exchange's calendars, contacts and directory. `manage/gmail.rs` and `manage/graph.rs` are what each account operation does for such an account, dispatched from `manage/backend.rs` the way Proton's API and JMAP are (`Account::gmail_api`, `Account::graph`);
`manage/api_filters.rs` turns Picacho's filter rules into Gmail's filters and Outlook's inbox rules.
`Backend::with_imap` refuses these accounts, so nothing reaches IMAP by mistake.
Their fakes (`sync/gmail/tests.rs`, `sync/graph/tests.rs`) serve `manage/gmail_tests.rs` and `manage/graph_tests.rs`.
Tests point an account at a fake by its incoming server (`127.0.0.1`); release builds always use the providers' own addresses.
