# Reading (the newsletter stream)

Reading (the newsletter stream): `display/newsletters.rs` (tests in `newsletters_tests.rs`) lists the Inbox's subscription mail in the Subscriptions view's right pane in place of one sender's (`subs_stream`, `subs_mail_open`;
`reading_button`, the switch over the subscriptions, sends `Action::OpenReadingStream` or `CloseSubscription`).
`load_reading_stream` reads `Store::reading_rows` (each account's inbox along the `mailbox` index, `Subscription::of`, one copy each, senders in `unsubscribed` left out, newest `STREAM_LIMIT` across accounts) into the message list, so selection, moves and the reader are the list's;
`article_card` draws each row as a card in a `STREAM_WIDTH` column, and `article_bar` sits over an open article (Back, Archive).
In the stream a move out of the Inbox leaves the list (`apply`'s `leaves`), unlike a sender's mail.
`Place::reading` reopens it at launch and in tabs; phones show it in `mobile_subscriptions`.
It has no sidebar entry of its own. `ListEntry::subscription` (a flag from `subscriptions::offers`) and `in_reading` (not in `unsubscribed`) let `apply_filter` leave Reading's mail out of the Inbox, its `loaded_unread` and `count_tabs` while `hides_reading` (the `reading_hides_inbox` preference, off unless "1";
`ToggleReadingHidesInbox` from the stream's header or Settings → Rules & Layout's Reading card in `categories_settings`;
the Inbox only, unsearched).
