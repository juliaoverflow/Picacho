# Junk filter

Junk filter: `manage/junk.rs` (the `junk` preference, `JunkSettings`; `Judge` decides per message: taught already, then a trusted server's verdict, then the learned score, sparing known senders;
`verdicts` for new mail; `learn`, `learn_from_change`, `forget`, `train_from_mailboxes`, `sweep_inboxes`), `manage/junk/bayes.rs` (the tokenizer, salted SHA-256 token hashes, Robinson's chi-squared combining as SpamBayes does), `manage/junk/headers.rs` (`ServerVerdict` from the topmost SpamAssassin, Rspamd, Microsoft and bare spam headers, bounded and sanitized, kept on the row as `Mail::spam_report`;
IMAP's `LIST_HEADERS` and JMAP's listing ask for them, `sync/mime.rs` reads them), and `manage/store_junk.rs` (the `junk_meta`, `junk_tokens` and `junk_trained` tables, pruned to bounds).
New inbox mail is judged before rules (`organize::apply_to_arrivals` takes the `JunkSet`), by the window (`note_inbox` holds back announcements while `apply_arrival_rules` judges off the UI thread) and the background monitor (`background::arrived`);
Proton's pushes are judged too. User moves teach it in `MailApp::apply` (and Subscriptions' moves), undone moves forget in `undo_moves`, mirroring the `$Junk`/`$NotJunk` keywords the server is told (`junk::lesson_of`).
The window's side is `display/junk.rs`: Settings → Rules & Layout's cards and the reader's server-verdict banner.
