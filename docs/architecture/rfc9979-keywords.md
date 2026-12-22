# RFC 9979's keywords and mailbox attributes

`manage/keywords.rs` names the keywords (`Keywords`, a bit set) and what they mean here; each message keeps those its server set in `Mail::keywords` (`MailExtra::keywords`, stored as the number `keywords` in `messages.data`).
`$hasattachment` and `$hasnoattachment` aren't kept: they set `Mail::has_attachments` (`keywords::read`).
`$canunsubscribe` with an https List-Unsubscribe sets `Mail::one_click`.
Every RFC 9979 keyword is a system keyword in `sync/imap.rs` (`system_keyword`): never a label, and refused as a label's name.

Reading: IMAP's FETCH rows (`Row::keywords`, `keywords::read_row`, `store_keywords.rs`'s `FlagUpdate`), JMAP's Email `keywords` (`manage/jmap.rs`) and zero-access mail's flags (`manage/zero_access.rs`).
Writing: `Change::Keywords { add, remove }` (`manage/changes.rs`, where `Change` now lives): IMAP's UID STORE (`keywords::stores`; added only where the mailbox keeps them, `Selected::kept_keywords`), a JMAP patch (`keywords::jmap_patch`), zero-access flags.
Gmail, Graph, EWS, ActiveSync, Proton and Tuta keep them on this computer only (`keywords::kept_by` says where the window sets them at all).
`Change::Star(false)` also clears the three flag color keywords (§3.2) on every one of these.

- Flag colors: `Keywords::flag_color`, `display/keyword_marks.rs`'s `star_color` (the star in the list, table, reader and phone list) and the **Star Color** submenu (`MailGroup::StarColor`).
- Muted and followed conversations: `manage/thread_marks.rs` reads every cached message carrying `$muted` or `$followed` (`Store::thread_marked`, by the partial index `thread_marks`) into `Overlay::marks`, by conversation key and Message-ID.
  `Organizing::is_muted` and `is_watched` count them (followed wins); arriving mail in a muted or watched conversation gets the keyword (`Organizing::plan`).
  The window's toggles carry a mute or watch to the conversation's listed messages and to every cached one carrying the keyword removed (`MailApp::mark_thread`), and read the marks again after each list reload.
  A mute or watch made here and written to a server is noted in `Organizing::mirrored`; `follow_marks` confirms it once the cache shows the keyword and forgets it here once a confirmed keyword is gone (changed in another app).
  Where a mailbox takes no new keywords, reading its flags again keeps those set here (`keywords::merged`, `FlagUpdate::keeps_keywords`), as the server never shows them.
- `$new` emphasizes a row as unread does; `$notify` makes `Organizing::forces` announce it; opening a message clears both (`MailApp::clear_seen_keywords`).
- `$unsubscribed`: `Backend::mark_unsubscribed` (`manage/subscriptions.rs`) after an unsubscribe that didn't fail.
- `$istrusted`, `$autosent`, `$maskedemail`, `$imported`, `$unsubscribed`: the reader's line (`MailApp::keyword_line`).
- Memos: `Store`'s lists leave `$memo` messages out (`query_list_into`); `Backend::message_note` falls back to `memo_of` (`manage/memos.rs`) for a message carrying `$hasmemo`: over IMAP a search of the `\Memos` mailbox (else the message's own) for `$memo` with its Message-ID in In-Reply-To or References, over JMAP Email/query `inThread` with `hasKeyword`.
  Editing that note replaces the memo (`set_memo`, from `set_message_note`): IMAP APPENDs a reply-shaped message marked `\Seen $memo` to the `\Memos` mailbox (else the message's own, where it takes keywords) and erases the old ones; JMAP's Email/set creates it in the `memos` mailbox and destroys the old ones.
  Removing the note removes the memos and `$hasmemo`.

Mailbox attributes (§8): `sync/imap.rs`'s `marked_folder`; `\Memos` mailboxes aren't folders (`custom_folders`, and JMAP's `memos` role is a collection in `jmap::places`); `\Snoozed` is where snoozed mail waits (`snooze_folder`); `\Scheduled` is listed as any folder.
