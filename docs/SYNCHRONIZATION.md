# Synchronization contracts

Sync implements the wire protocols; Manage owns cache policy and per-account serialization. The cache is useful offline and is not evidence that a remote command succeeded. New protocol work should preserve these rules.

## Identities and snapshots

An IMAP identity is `(account, remote mailbox, UIDVALIDITY, UID)`. Never use message sequence numbers as persistent identities.
A missing or zero UIDVALIDITY is an error. Opening, downloading, or modifying cached mail selects its mailbox and checks the generation before using its UID.
A completed snapshot invalidates previous generations across standard, custom and virtual Starred views, including their raw bodies.

SEARCH describes the entire retention window. Only the newest requested headers need to be fetched (and only those not already cached;
cached ones get a flags-only FETCH); older cached messages within that window remain.
FETCH may contain unsolicited flag updates. Only requested UIDs with actual headers become summaries.
A second reply about one message isn't an error: its latest flags hold, and a part or source is taken from whichever reply has it.
If requested headers are missing, repeat SEARCH: confirmed expunges can be reconciled, while omitted but still-present messages fail the snapshot and preserve the cache.
A new message arriving after SEARCH is picked up on the next refresh.

One mailbox's header updates, old-generation removal, flag clearing and reconciliation commit in one SQLite transaction. Failure rolls the transaction back. Starred synchronization clears stale stars in that source mailbox, rather than deleting unrelated non-starred messages. Database failure tests deliberately abort writes after reconciliation has started.

POP3 uses `(account, UIDL)`, never the session's message number. Validate the entire UIDL response before retrieving mail: numbers must be positive and unique;
identities must be unique, printable ASCII and 1–70 bytes. Sort by message number, since response row order is not guaranteed.
Save the summary and raw bytes atomically. A cached identity without raw bytes is repaired by downloading again while preserving local folders/read/star flags.
Interrupted downloads never create a completed identity. Originals remain on the server unless the account removes them (`SyncSettings::pop_delete_after_days`, `pop_delete_with_local`;
both off by default). Then `DELE` is sent only for messages whose summary and raw source are committed, after the check's downloads are saved, and the deletion counts only once `QUIT` is confirmed (RFC 1939's UPDATE state);
a failure before that leaves every message on the server, and the next check decides again.
DELE is never replayed within a session. Ages count from when a message was first seen downloaded here (`pop_downloaded:<account>`), not from its date, so turning the setting on never removes older mail at once.

## Failure and retry boundaries

Display tracks failures per account and operation (each synchronized mailbox,
body downloads, reading, changes, and sending). A sidebar warning opens the
account's settings with the full error chain, time, and recovery controls.
Successful work clears its own failure; incoming synchronization also resolves
earlier incoming access failures, while an SMTP or rejected message change is
kept until its corresponding operation succeeds. Removed-account completions
cannot restore warnings. Account failures are session state, never credentials
or provider responses persisted to SQLite.

Rejected IMAP/POP3 logins, rejected OAuth grants, and Keychain failures have
typed access errors. Automatic incoming checks/downloads pause for those access
failures, while transient/protocol failures retain the mailbox's polling schedule.
Explicit retry reopens a previously denied Keychain entry; sign-in replacement
checks the same email address and preserves the account/cache/drafts/preferences.
Credentials and Keychain failures are cached per account in memory, and token
refresh, credential writes, and encryption-key updates share account serialization.
No Keychain read or browser-token refresh runs on the UI thread.

Polling coalesces in-flight requests by account and mailbox, independently of
global UI busy state. While the server limits an account (see Gmail below),
automatic checks, the catalog and body downloads pause; explicit refreshes and
opening a message still try.

An HTTP refusal explained with problem details (RFC 9457, `sync::problem`: JMAP's request errors, and those the Gmail API, Graph and the other REST clients get) is told by its `detail`, else its `title`, else its `type` unless that is `about:blank`.
JSON and the XML form are both read, up to 64 KB; a member of the wrong type counts as absent, and relative `type` and `instance` URIs are resolved against the address asked where it's known.
The HTTP status, never the body's `status`, decides what's done (429 and 503 pause, 401 signs in again); nothing is fetched from `type`.

## Incremental synchronization

Each server mailbox's last synchronization is saved in `mailbox_state`
(UIDVALIDITY, UIDNEXT, message count, HIGHESTMODSEQ, sync window), only after
the mail it describes has committed. A check SELECTs the mailbox (with
`(CONDSTORE)` when advertised) and then asks only for what changed:

- New mail: `UID FETCH <old UIDNEXT>:*`, keeping only UIDs at or above it
  (`n:*` always returns the newest message).
- Flags: with CONDSTORE, `UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE <modseq>)`,
  or nothing when HIGHESTMODSEQ is unchanged; without it, the flags of the
  newest cached messages.
- Older mail's flags (`manage/older_flags.rs`): without CONDSTORE, every ten minutes at most, `UID SEARCH UNSEEN` and `UID SEARCH FLAGGED` are compared with the cache, and the flags of the messages that differ are fetched (5,000 per check).
  Every flag of another 2,000 messages is read with them, going round the mailbox from the newest, which finds labels and other keywords changed elsewhere.
  A full snapshot does it too, on any server, since the state it saves says nothing of older changes; with CONDSTORE, by `CHANGEDSINCE` from the state before.
- Removals: without QRESYNC there is no list of expunged UIDs, but the count
  shows them. If EXISTS is not the old count plus the new messages, the check
  falls back to the full SEARCH snapshot above, which reconciles them.

The full snapshot also runs on the first check, after UIDVALIDITY or the sync
window changes, without UIDNEXT, or when more new mail arrived than a check
lists (the catalog lists the rest).
Where SELECT says `[UIDNOTSTICKY]` (RFC 4315: another UIDVALIDITY each time), the snapshot and the catalog first match cached mail to the server's by Message-ID (and size, where several share one) and move it to its new UIDs with its source (`manage/changed_uids.rs`).
Opening or changing a message after another selection finds it there the same way (`Connection::here`), its cached id kept until the next check: by `UID SEARCH HEADER Message-ID`, or for more than ten, or where that finds nothing, by reading every Message-ID.
Mail without a Message-ID is told by its size, sender and date; of copies alike, the one marked the same is taken, else the first.
Drafts and removals waiting follow what the Drafts folder held after the last check (`draft_places:<account>`), and moving an account's mail follows what it listed (`changed_uids::Followed`).
A confirmed MOVE lowers the source's saved
count, so moving mail does not force the next check into a search. An
unchanged mailbox costs one SELECT.

## Connections

Each account keeps one signed-in IMAP connection (`connection.rs`), taken by
an operation under the account lock and put back when it succeeds. A failed
operation drops it, with `LOGOUT` where the connection still works
(`Connection`'s `Drop`, `ImapSession::sign_off`). A watch stopped from another
thread has its read ended (`wire::Interrupter`), then sends `DONE` and `LOGOUT`
without waiting for the answer. On Windows, where nothing ends a waiting read
but closing, waits look every second whether they were stopped. A connection idle for 20 seconds is checked with NOOP
before use, so STORE/MOVE (never replayed) are not sent on a closed one; after
ten idle minutes it is replaced. The mailbox list (LIST) is read once per
connection except by sync, which refreshes the folder list, and a mailbox stays
selected between operations. Replacing an account's sign-in or removing it
signs the connection out.

`[ALERT]`s (RFC 9051 §7.1) are noted as the session reads them, by account (`sync/imap_alerts.rs`): in the greeting (not before STARTTLS, which anyone could write), signing in, any untagged or tagged reply, BYE and IDLE.
`Backend::tell_alerts` shows them as a notification, also where the account's notifications are off; the same text again within a day isn't shown again (`server_alerts:<account>`).

IMAP, POP3, SMTP and ManageSieve connections check the server's certificate names as RFC 9525 (which replaced RFC 6125) has it.
The host name configured or discovered for the account must be one of the certificate's DNS names (a `*` only as the whole leftmost label, standing for exactly one label), or for an address one of its IP addresses, octet for octet.
The subject's common name never counts, even where a platform's verifier would still take it; a server exception (Settings → Network → Certificates) is the configured pin RFC 9525 §6.6 allows.
SRV-IDs and URI-IDs aren't asked for.

## Server extensions

After signing in, a session sends `ID` where offered and turns on
`COMPRESS=DEFLATE` (raw deflate in both directions above TLS,
`sync/stream.rs`); neither is required. `CAPABILITY` decides the rest:

- `SPECIAL-USE`: LIST asks servers to mark standard folders by role
  (`RETURN (SPECIAL-USE)`), rather than guessing from names.
  Marked or found by name, a `\Noselect` or `\NonExistent` folder isn't one.
- `OBJECTID+` (draft-ietf-mailmaint-imap-objectid-bis-09, `sync/imap_objectid.rs`), only for servers without `OBJECTID`: turned on by `STATUS INBOX (OBJECTID)`, whose ACCOUNTID is one's own account.
  FETCH and STATUS ask for `OBJECTID`; replies are rewritten into RFC 8474's items before they're read.
  Ids are only unique within an account: another account's MAILBOXID is kept as `<ACCOUNTID>-<MAILBOXID>`, and its messages' ids are left out.
  Where one's own ACCOUNTID changes, the ids kept are forgotten (`Store::ids_belong_to`).
  SELECT by id isn't used.
- `OBJECTID` with `LIST-STATUS`: the listing's counters include each
  folder's `MAILBOXID` (RFC 8474 §4.1), and sync follows a folder renamed
  elsewhere from the listing before checking any folder
  (`Backend::follow_listed_renames`, docs/design-mailboxid-renames.md): its
  cache is re-keyed (`Store::rename_mailbox`), not downloaded again. A
  server refusing `MAILBOXID` there is listed again without it, and the
  rename is caught from SELECT's `[MAILBOXID]` when the new name is first
  checked, as on servers without `LIST-STATUS`.
- `NAMESPACE`: new top-level folders go in the personal namespace's prefix
  (`INBOX.` on servers that keep everything inside the inbox); without it,
  the folder list's own shape decides. Prefixes are kept in modified UTF-7 as folder names are, read as UTF-8 where UTF8=ACCEPT is on.
- `ACL`: `MYRIGHTS` is checked before folder changes (k, x), moves (i on the
  target, t and e on the source), deleting messages (t, e) and labels (w), so
  a refusal changes nothing and says which right is missing. RFC 2086's older
  `c` and `d` letters count too.
  A folder's **Sharing…** dialog (`manage/mailbox_acl.rs`) reads `MYRIGHTS`,
  then `GETACL` only with `a`; changes are `SETACL` (whole sets, or `+`/`-`
  for single rights and LISTRIGHTS' groups) and `DELETEACL`, each followed by
  reading the list again on the same connection. Identifiers are trimmed,
  bounded (256 bytes) and refused with control characters before anything is
  sent; rights are RFC 4314's letters and digits, each once. A name that isn't
  ASCII is sent UTF-8 quoted where UTF8=ACCEPT is on, else as a literal
  (LITERAL+ or LITERAL- where offered, else synchronizing), as searches are. What the server
  answers is cleaned (identifiers with control characters dropped, rights
  kept to letters and digits) and bounded (500 entries, 64 groups). Whether
  the server has ACL is noted (`imap_acl:<account>`) whenever a connection
  learns its capabilities, so the window offers sharing only where it works.
- `MOVE` (RFC 6851) is used when offered; otherwise `UID COPY`, then the moved
  messages are marked `\Deleted` and removed with `UID EXPUNGE` (UIDPLUS).
  Without UIDPLUS, a plain `EXPUNGE` is used only when `UID SEARCH DELETED`
  shows no other marked message; else the move is refused before the copy.
  Permanent deletion and emptying Trash/Spam use the same removal.
- `QUOTA`: `GETQUOTAROOT INBOX` reports storage for Settings. Settings → account → Storage limits (servers listing `QUOTASET`) lists the inbox's roots, asking `GETQUOTA "root"` for one the GETQUOTAROOT reply names without its limits (at most 16 roots), and sets a root's storage with `SETQUOTA "root" (STORAGE n MESSAGE m)`, its MESSAGE limit kept (SETQUOTA replaces every limit), then reads it back.
  Folder sizes (`STATUS=SIZE`) ask `DELETED` too where the server lists `QUOTA=RES-MESSAGE` (or speaks IMAP4rev2) and `DELETED-STORAGE` (in KiB) where it lists `QUOTA=RES-STORAGE` (RFC 9208 §4.2;
  `reads_status_deleted`); a server answering BAD to them is asked `SIZE` alone for the rest.
  A folder whose STATUS is refused is left out.
- `APPENDLIMIT`: drafts and sent copies larger than the server keeps are not
  uploaded.
- `PERMANENTFLAGS` says which flags and keywords a mailbox keeps (`Selected::keeps`): those listed, any with `\*`, and any where the server doesn't send it (RFC 9051 §7.1).
- Labels: Gmail's `X-GM-LABELS` (fetched with headers and flags, set with
  `UID STORE ±X-GM-LABELS`), else keywords among `FLAGS` (set with
  `±FLAGS.SILENT`, refused where the mailbox doesn't keep it). System
  keywords (`$Forwarded`, `$MDNSent`, junk markers…) aren't shown. Labels
  travel in the server's form; Gmail's are modified UTF-7 like folder names.
- Pins (`manage/pins.rs`): Pin to Top is the `$Pinned` keyword
  (`sync::imap::PINNED_KEYWORD`; no registered keyword says so), read with
  the flags and set with `UID STORE ±FLAGS.SILENT ($Pinned)` in the message's
  own mailbox, so a pin belongs to its folder. It isn't a label and can't
  be made one. Where the mailbox won't keep it (by its `PERMANENTFLAGS`,
  `[READ-ONLY]`, MYRIGHTS without `w`, or the STORE refused), the pin is kept on this
  computer instead (`shared_pins`, by Message-ID and folder), without a
  STORE, and shared with the account's other computers as a list
  (`pins::PINS_LIST`, through `backend::shared` as message notes are:
  `/private/vendor/tech.pinal.picacho/pins` with METADATA, else a `pins`
  note in Picacho's folder); Gmail's API and Proton keep theirs so too. Before a MOVE (or
  COPY), `$Pinned` is taken off the pinned messages, which MOVE would
  otherwise carry along; Undo pins the copy moved back (COPYUID). The
  sync window's SEARCH is `OR SINCE <date> KEYWORD $Pinned`, and the
  incremental check's removal of mail past the window spares pinned rows,
  so pinned mail stays cached whatever its age. A folder holds 2 to 5
  pins (`Organizing::pin_limit`), checked against what the cache has
  pinned there (`Store::pinned_in_folder`, the partial index `pinned`) and
  what the server has (`Backend::server_pinned_ids`: `UID SEARCH KEYWORD
  $Pinned`; JMAP's `Email/query` with `hasKeyword`; Graph's
  `singleValueExtendedProperties/Any` filter and EWS's `FindItem`
  restriction on PR_RENEW_TIME), so pins not cached here count. A server
  that doesn't answer leaves the cache to count.
- `$Junk` and `$NotJunk`: moving mail into Spam takes `$NotJunk` off, then sets `$Junk`; out of it (but to Trash) the other way.
  A message found with both, which together say nothing (RFC 9051 §2.3.2), has both taken off (`Connection::settle_junk`).
- RFC 9979's keywords (`manage/keywords.rs`, see `docs/architecture/rfc9979-keywords.md`) are read with the flags, case-insensitively, and kept on the message (`Mail::keywords`), never as labels.
  `Change::Keywords` sends `UID STORE -FLAGS.SILENT (...)` for what it removes and, where the mailbox keeps them, `+FLAGS.SILENT (...)` for what it adds, in the registered spelling (`$MailFlagBit0`, `$muted`…);
  elsewhere an addition stays on this computer.
  Unstarring is `-FLAGS.SILENT (\Flagged $MailFlagBit0 $MailFlagBit1 $MailFlagBit2)` (§3.2).
  `$hasattachment` and `$hasnoattachment` decide `has_attachments` over the header's guess.
  Flags read again keep the keywords set here that the mailbox doesn't keep (flag colors, `$muted`, `$followed`, `$unsubscribed`), which the server can't show.
  A mailbox marked `\Memos` isn't a folder here; `\Snoozed` is where snoozing moves mail.
  A message with `$hasmemo` and no note of Picacho's is searched for its memo when opened: `UID SEARCH KEYWORD $memo OR HEADER In-Reply-To <id> HEADER References <id>` in the `\Memos` mailbox (else the message's own), the newest read whole if it is at most 256 KB.
  Editing it APPENDs a new memo there with `(\Seen $memo)` (refused where the mailbox takes no new keywords) and erases the old ones (`+FLAGS.SILENT (\Deleted)`, UID EXPUNGE); removing it erases them and takes `$hasmemo` off the message.

- `THREAD` gives recent mail conversation ids (`t:` ids, within a mailbox), by the best algorithm the server lists: `THREAD=REFS` (References and In-Reply-To alone), else `THREAD=REFERENCES`, else `THREAD=ORDEREDSUBJECT` (base subjects alone, RFC 5256 §2.1: unrelated mail of the same subject joins);
  Gmail's `X-GM-THRID` and OBJECTID's `THREADID` come with headers and are permanent.
  Those two are searched for (`THREADID`, `X-GM-THRID` search keys; the `thread:` term): the reader completes an open conversation with its messages in Inbox, Sent, Archive and the folders it's listed in here (`Store::thread_folders`, by the covering index `server_thread_folders`;
  every folder with `MULTISEARCH`; Gmail's All Mail), and Show Whole Conversation searches All Mail's folders for it (`manage/server_thread.rs`).
  `PREVIEW (LAZY)` (RFC 8970 §3.1) fills snippets before bodies download where the server has them made, NIL leaving it to the body;
  `SAVEDATE` is kept. `METADATA` provides the server's `/shared/comment` and `/shared/admin` notes and stores snooze times.
- `NOTIFY`: the inbox watcher asks for every personal mailbox's changes.
- Subscriptions: folders made, renamed and deleted are subscribed to and unsubscribed from with them.
  A folder's **Subscribed** check sends `SUBSCRIBE` or `UNSUBSCRIBE` (a refusal is said, not ignored), then lists the folders again;
  Settings → account → Folder subscriptions reads `LSUB` (a rev2-only server's `LIST (SUBSCRIBED) "" "*"`).
  Each listing with LIST-EXTENDED asks `RETURN (SUBSCRIBED …)`, so every folder says whether it's subscribed to (`RemoteFolder::subscribed`);
  without it, `LSUB` is asked with the listing only for **Only subscribed folders**, and otherwise when Settings shows the list or after a change.
  Folders not subscribed to are kept in the folder list (`custom_folders`) for the window to leave out under Only subscribed folders, as JMAP's are;
  All Mail's checks and searches leave them out then (`shown_folders`). Offline, a change is queued (`SubscribeFolder`) and sent with the next connection.

The session (`sync/imap_session.rs`) drives imap-next's `Client` over Picacho's own stream.
Most commands go as text, cut at their literals into imap-next's fragments (`enqueue_raw_command`), and their reply comes back as the untagged responses' bytes as the server sent them (`Client::received_bytes`), each framed whole by its literals' sizes, with the tagged reply giving OK, or NO or BAD with the server's response code and text (`ImapError`).
LOGIN, AUTHENTICATE and IDLE go as imap-next's typed commands; an IDLE ends with DONE when its time is up or the server says anything, even what imap-codec can't read.
Replies are read with imap-codec (`imap::responses`): FETCH, LIST, STATUS, SEARCH, METADATA and SELECT's data from its types;
replies it has no model of (NAMESPACE, MYRIGHTS, ACL, ESEARCH, VANISHED (EARLIER)…) as text (`other_lines`, `untagged_replies`), each whole with its literals (RFC 9051 §4.3), so a NAMESPACE prefix or an ID value sent as a literal is read, and one that isn't UTF-8 has its bad bytes replaced.
A FETCH, LIST or STATUS that doesn't parse fails its command, once the rest of the reply was read, so the connection can still be used (`ImapError::Unreadable`).
[Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/vendor-split-dev) patches imap-types and imap-codec for Gmail's FETCH items, OBJECTID's (EMAILID, THREADID, STATUS MAILBOXID), PREVIEW, SAVEDATE, ANNOTATION, STATUS's `APPENDLIMIT` (RFC 7889), LIST's extended data (RFC 5258 §6), UIDONLY's UIDFETCH and BINARY's origin;
and imap-next for commands encoded by Picacho, a literal refused with NO, and each response's bytes.
Signing in again after UNAUTHENTICATE uses the same session (`ImapSession::login`, `authenticate`) and its stream (`get_ref`).

## Push (IDLE)

Each IMAP account whose server offers `IDLE` has one more connection
(`manage/watch.rs`), outside the connection pool and the account lock. It
opens the inbox read-only (`EXAMINE`) and waits in IDLE, renewed every nine
minutes. Any change it hears makes Display run the regular inbox check, so
the cache only changes under the usual rules. While waiting, the wire allows
reads to wait for the IDLE period instead of its usual limits; sending
anything restores them. Stopping a watch ends its read from another
thread, and it signs out (Connections). Failures back off from 30 seconds to 15 minutes (the longest for
rejected sign-ins and server limits) and trigger a check, since mail may
have arrived meanwhile. Polling continues as the fallback.

## Drafts

`Backend::sync_drafts` pairs local drafts with the server's Drafts folder
(`\Drafts`, or by name). Each uploaded copy carries an `X-Picacho-Draft`
header with the draft's id, and the draft records its copy's mailbox,
UIDVALIDITY and UID plus a fingerprint of what was uploaded. In order:

1. Copies of drafts sent or discarded here (queued by `discard_draft`, which
   reads the stored draft since a composer's copy may predate an upload) are
   removed with the safe expunge above. Where that can't be done yet, they're
   marked `\Deleted` and stay queued, holding nothing else up.
   Messages marked `\Deleted` aren't drafts: the folder is read with `UID SEARCH UNDELETED`.
2. A local draft whose copy is gone is deleted if unchanged since upload (it
   was sent or deleted elsewhere); a changed one uploads again.
3. Server messages no local draft claims (by UID or header id) become drafts,
   with recipients, Bcc, Reply-To, threading headers, text and attachments
   (saved under `draft-files/` in the data directory).
4. Drafts not uploaded in their current form are appended (`\Draft \Seen`);
   the new copy is found as the UID that appeared, and earlier copies of the
   same draft (by UID or header id) are removed. The upload is recorded first,
   and copies that can't be removed yet are marked and queued as in step 1,
   so it isn't uploaded again (`manage/draft_copies.rs`). If a composer saved a newer
   version meanwhile, it keeps its words and uploads next time.

It runs when the Drafts view opens or refreshes, when a composer closes or
is discarded, after sending, and with inbox checks at most every two minutes.

## Catalog and placeholder rows

There is no "Load more" step. The first full snapshot's SEARCH is the
mailbox's *layout*: every UID within the sync window, held in memory per
account and mailbox, updated by later checks and moves, and replaced when
UIDVALIDITY or the window changes. The message list draws a row for each
UID from the start (`Backend::listed`): cached messages, and placeholders
for the rest, in arrival (UID) order, newest first, so rows keep their places
and the scrollbar covers the whole mailbox while headers load. Without a
layout (Starred, POP3, before the first check) the list is cached mail by
date, as before.

Placeholders around the visible rows are listed first (`Backend::fill`, only
the latest visible range is kept while one request runs). `Backend::catalog`
lists the rest in the background, 200 headers per request, newest first,
reusing the layout rather than searching again; if no layout matches it
searches once and reconciles the cache with the result. Listed messages
replace their placeholders in place; a changed layout reloads the list.
Placeholders cannot be opened or selected, and filters and searches show only
listed mail. POP3 lists older messages by their headers (TOP) where the
server has it, 200 at a time; otherwise they are downloaded whole, 25 at
a time.

A mailbox of 10,000 messages or more seen for the first time, on a server with UIDBATCHES (RFC 10022), isn't searched whole for its first check (`full_sync::first_batch`).
`UIDBATCHES n 1:1` gives the UID range of its newest `n` messages (the list's length, at least 500 and at most MESSAGELIMIT; a MESSAGELIMIT under 500 skips it), and only that range is searched, within the sync window, and listed.
The mailbox's state is saved, so the next check reads its changes as usual, and the catalog's first batch searches it whole for the layout.
Anything cached for the mailbox, a refusal (TOOFEW, TOOMANY, LIMIT) or an empty reply falls back to the whole search.
UIDBATCHES is sent once per mailbox seen for the first time, never again on its own.

Headers are fetched as `BODY.PEEK[HEADER.FIELDS (FROM TO SUBJECT DATE
MESSAGE-ID CONTENT-TYPE)]` with FLAGS, RFC822.SIZE and INTERNALDATE. Full
headers (Received, DKIM and ARC chains) are often several times larger and
are only needed once a message is opened, when its whole source downloads.
The list loads cached messages without bodies (`Store::summaries`); opening a
message reads its body. When the list reloads, its scroll position stays on
the same message. Inbox polling timestamps only advance for inbox checks;
refreshing other folders cannot postpone inbox checks indefinitely.

## Bodies

Each account has its own body-download worker, with account locks released
between small batches. Only messages inside the account's offline range
(Settings → "Download for offline reading": one month by default, three
months, one year, all, or only when opened) download ahead of time; the rest
download when opened. Attachments don't download ahead of time unless the
account's "Download attachments too" is on (`SyncSettings::offline_attachments`,
`Prefetch` in `store.rs`, `prefetch_for` in `backend.rs`).

A folder can have a policy of its own instead (`manage/offline_policy.rs`,
the `offline_policies` preference, this device's own): its range and
whether its attachments come too. Each batch reads the account's `Plan`
(its range and each folder's), which `Store::missing_planned` turns into
one condition on the cache's `folder` and `date` columns, and how much of
each message to read is its folder's (`Plan::prefetch_of`); the sidebar's
counts use the same plan (`download_counts_planned`). With "Free up space
from older mail" (`SyncSettings::offline_trim`, or a folder policy's
`trim`), once a worker has nothing left to download it removes, a batch at
a time, the saved sources of mail older than the range
(`Store::trim_sources`): their text stays in `message_bodies`, the row is
no longer downloaded, and opening it downloads it again. Starred mail,
drafts and POP3 accounts are never trimmed, nor IMAP mail without a UID;
Gmail's copies under other labels aren't refilled from a downloaded one
when out of range (`share_gmail_raw_planned`). How each protocol reads a
message's text alone:

- IMAP fetches BODYSTRUCTURE for each batch. Mail with attachments (or
  pictures) has its header and text parts alone fetched (`read_parts_of`,
  without pictures) and kept as `Mail::partial` with its body; the rest,
  and encrypted mail, downloads whole. A signature part isn't counted.
  Multilingual mail (RFC 8255: a leaf whose parent is
  `multipart/multilingual`, `Leaf::multilingual`) downloads whole too:
  its languages are message parts, not files, and it's read in the
  person's language from its source.
- Mail with a file a Mac wrapped (application/applefile,
  application/mac-binhex40, application/x-macbinary or a name ending in `.hqx`, `mac::wrapped`)
  downloads whole on every protocol (`text_only_row`): the file's name is
  inside it.
- JMAP and Proton read the text alone (`read_jmap_parts`,
  `read_proton_parts`) of mail listed with attachments. JMAP's Email/get
  asks for `bodyStructure` as well; a `multipart/multilingual` in it (up
  to four levels in) has the message read whole instead
  (`sync/jmap/multilingual.rs`, `text_only_row`).
- Gmail's API, Graph and EWS read the text alone of mail listed with
  attachments (`sync/apart.rs`, `manage/api_parts.rs`), in batches: Gmail
  `format=full` (ten messages per batch request; text Gmail keeps as an
  attachment of its own is read from there), Graph the message's `body`
  and its attachments' names, types and sizes without their contents
  (ten messages, two requests each, per `$batch`), EWS `GetItem` with
  `item:Body` (HTML) and `item:Attachments` (twenty items per request).
  Each file is listed by the service's attachment id (`Attachment::section`),
  so saving one downloads that file alone (Gmail's `attachments/{id}`,
  Graph's `attachments/{id}/$value`, EWS `GetAttachment`). Mail is read
  whole instead where it carries no files after all (Gmail lists any
  `multipart/mixed` as if it did), is encrypted, is multilingual (Gmail's
  `multipart/multilingual`; Graph and EWS don't show the MIME tree, so
  theirs is read as Exchange gives it), has a part the service
  gives no id for, has text past 16 MB or a truncated body, or more than
  500 files. Links to files kept elsewhere (OneDrive) aren't files of the
  message. A message larger than one answer may carry whole (about 48 MB
  through Gmail, 64 MB through Graph, 120 MB through EWS) is read this way
  when opened, and its attachments download when saved.
- Files packed inside a part (`sync/mime/inside.rs`; winmail.dat, MS-OXTNEF, uuencoded text, and Mac files) are read from the message's source.
  Of a message read in parts because it is too large, opening it downloads the parts that may hold files (up to 100 MB each, 200 MB in all) and lists what is in them (`manage/packed_parts.rs`).
  A `partial` row of a smaller message lists winmail.dat itself, and shows the text as it is, until the message is downloaded whole.
  A TNEF stream is read up to 100 MB, 256 files, 16,384 attributes and as many properties of each object, and five attached messages deep.
  A message's packed files are listed up to 500, and its BinHex files decoded up to 100 MB in all.
- Opening a `partial` message small enough to keep downloads it whole;
  offline, the text read before is shown. `Store::missing` and
  `download_counts` leave out rows already read as far as the account goes.
- The Summary's shipping mail is read the same way (`read_ahead`).

Download errors retain their account/cause; selecting a stale or
inaccessible mailbox no longer silently pauses the downloader.

## Gmail

Gmail exposes labels as folders, so one message appears in INBOX, All Mail
and each label. With `X-GM-EXT-1`, header listing also reads `X-GM-MSGID`,
Gmail's permanent per-message id (`Mail::gmail_id`). Body downloads skip a
message whose id is already downloading, copy content already downloaded
under another label (`Store::share_gmail_raw`), and opening a message uses
such a copy instead of the network. The id is server-assigned, so unlike
Message-ID a sender cannot make two different messages share one. Parsing
it needs the patched `imap-codec`
([Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/HEAD/imap-codec)).

Gmail allows 2,500 MB of IMAP downloads per account per day and then slows
the account to a crawl. Background traffic (headers and bodies) is counted per
account per UTC day; at 1 GB the catalog and body downloads stop until the
next day, leaving room for opening messages and other mail apps. Responses
that report a server limit (`[THROTTLED]`, `[OVERQUOTA]`, "bandwidth limits",
"Too many simultaneous connections", `[UNAVAILABLE]`) pause background work
for the account for ten minutes, doubling while they continue (up to four
hours), and are shown as a typed `Throttled` account issue rather than a
connection failure.

- Account operations serialize, including token refresh and local changes. Separate accounts can continue independently.
- Read-only mailbox synchronization retries once on a fresh connection after a transient I/O failure, with a 250 ms delay.
  An IMAP or POP3 server that closes the connection during the TLS handshake (OpenSSL's "unexpected eof while reading", a reset) counts as transient;
  a handshake refused over the certificate does not. Protocol rejection, malformed responses, authentication rejection and certificate failures are not automatically replayed.
  The normal polling schedule or an explicit refresh can try again later.
- UID STORE/MOVE are never automatically replayed. Bulk changes use at most 200 UIDs per command; each acknowledged chunk commits immediately. If a later command fails, earlier confirmed changes remain. Display reloads confirmed cache state after a failed bulk operation.
- A disconnect after an acknowledged operation during LOGOUT/QUIT does not turn success into failure. POP3 cleanup has no pending deletions.
- SMTP acceptance is the send boundary. Filing a sent copy or cleaning up a draft cannot make an accepted message appear unsent. No automatic SMTP resend is attempted. If the server accepts DATA but its final reply is lost, delivery is ambiguous; exactly-once delivery cannot be guaranteed by SMTP.

## Gmail API and Microsoft Graph

An account with `api` set reaches Gmail or Microsoft 365 through their APIs alone. Rows are keyed by the provider's message id (`{account}:gmail:{id}`, `{account}:graph:{id}`), which survives moves (Graph is asked for immutable ids with `Prefer: IdType="ImmutableId"`), so a move changes a row instead of removing and re-listing it.

- Gmail: a sync first applies the mailbox's history since the saved `historyId` (only rows cached here are read again;
  deleted messages are removed); where Gmail no longer keeps that history (404), the cached rows of the mailbox being synced are read again.
  Then the newest `limit` ids of the mailbox are listed (a label, or a search for Archive: `-in:inbox -in:trash -in:spam -in:drafts -in:sent -has:userlabels`) and only those not cached are read, in batches of 50 through Gmail's batch endpoint, from their headers (`format=metadata`).
  Cached rows in the listed range that weren't listed are asked about: moved (their row changes) or gone.
- Pins (Graph and EWS): Pin to Top is Exchange's own, as Outlook pins: PR_RENEW_TIME (`SystemTime 0x0F02`, PidTagRenewTime) at 4500-09-01, which Outlook sorts by (PR_RECEIVED_OR_RENEW_TIME), so pins made in Outlook show here and the other way.
  A renew time from the year 4000 on is a pin (`sync::graph::pinned_time`). Graph can't remove an extended property, so unpinning sets it back to the message's arrival;
  EWS removes it (`DeleteItemField`). The property moves with an item, so a pinned message moved elsewhere is unpinned first.
- Graph: a listing carries everything a row shows (read, flagged, categories, last verb, size from PR_MESSAGE_SIZE, Exchange's pin), so a sync lists the newest `limit` messages of the folder and asks only about cached rows that weren't listed, in JSON batches of 20.
- Requests turned away for going too fast inside a batch are retried twice; a 429 or 503 reports `[THROTTLED]`, pausing background work as for IMAP. A refused token (401) drops the session and marks the account's sign-in as needing attention.
- Sending: Gmail's `messages/send` and Graph's `sendMail` take MIME with a Bcc header the provider removes; both file the message in Sent. Encrypted mail with Bcc is refused, as for Proton.
- Push: neither API's push (Gmail's Pub/Sub, Graph's webhooks) reaches a desktop app (Exchange Server's streaming does: see below). A watcher asks every 30 seconds for something that changes with the mailbox (Gmail's `historyId`; the inbox's counts and newest change at Microsoft) and says the inbox changed when it does; the regular sync then reads what changed.
- Push on iOS (Graph, `manage/graph_push.rs`, `docs/PUSH.md`): the inbox is subscribed to change notifications (`/subscriptions`: `created` messages of `me/mailFolders('inbox')/messages`, a random `clientState`, 4200 minutes) with an endpoint of Picacho's push relay as `notificationUrl` (`Kind::Graph`, under the account's random token);
  the relay echoes Graph's validation token and passes each notification on through APNs without its contents, and the Notification Service Extension checks the account.
  A subscription within a day of expiring is extended (`PATCH`), one Graph no longer has (404) made again, one to another endpoint deleted first;
  turning instant notifications off deletes them.
- Exchange calendars: the range is read with `calendarView`; occurrences of a series are grouped by `seriesMasterId` and their series read in one batch, its `recurrence` becoming an RRULE in its own zone (`originalStartTimeZone`, Windows names translated).
  Exceptions become overrides keyed by `originalStart`, and occurrences the rule expects but Exchange no longer lists become EXDATEs (within two hours, for daylight saving).
  Saving a series sends its rule only where it changed (sending it again would drop Exchange's exceptions);
  a changed or cancelled occurrence is found by `instances` around its original start and patched or deleted.
- Exchange reminders: a reminder dismissed or snoozed from its notification is dismissed (`dismissReminder`) or snoozed (`snoozeReminder`) at Microsoft 365 too, on the occurrence it was of, so Outlook stops reminding;
  over EWS by `PerformReminderAction` on the item (asked in Exchange 2013's schema, the operation being 2013's;
  an older server's refusal is passed over). Neither is read back, so both are also kept in the account's shared reminders list (below).
- Shared reminders list (`manage/calendar_reminders_shared.rs`, `REMINDERS_LIST`): for calendar sources whose format has no room for a dismissal (Google, Proton, Tuta) or doesn't read it back (Microsoft 365, Exchange), reminders dismissed and snoozed are a shared list of the source's account, kept as other shared lists are (IMAP METADATA `/private/vendor/tech.pinal.picacho/calendar-reminders`, else the note "Picacho: dismissed reminders").
  An entry is one occurrence (`{uid}@{start}`): reminders going off at or before its `acknowledged` are done with, and its `snoozed` time goes off;
  the newer change wins. Entries of occurrences started more than 30 days ago are let go;
  at most 2,000 an account; a list from another device with more, or with keys that aren't an occurrence's, is refused.
  It's shared with the window's reminder check (`share_calendar_reminders`) and at once after a dismissal here.
- Reminders showing (the last 200, for a day) are followed: one dismissed on another device since (its ACKNOWLEDGED, a JMAP alert's `acknowledged`, or the shared list), or whose event or task is gone, is taken back from the screen and notification center at the next check (`Backend::withdrawn_reminders`, `notify::withdraw_reminder`): CloseNotification on Linux and FreeBSD, the toast's tag and group on Windows (`ToastNotificationHistory`), the delivered notification on macOS and iOS, `NotificationManager.cancel` on Android.
  One dismissed here isn't followed further.
- Scheduled sending (Graph): a draft with PR_DEFERRED_SEND_TIME (`SystemTime 0x3FEF`), sent at once; Exchange holds it until then.
- Import and sent copies (Graph): made as items from their parts with PR_MESSAGE_FLAGS set (no MSGFLAG_UNSENT) and the dates in PR_CLIENT_SUBMIT_TIME and PR_MESSAGE_DELIVERY_TIME, so they aren't drafts; signed or encrypted ones go as MIME.

## Tuta

- Identity: a mail's `IdTuple` (`{account}:tuta:{list}/{element}`), unchanged by moves; folder from its mail sets (system kind or custom folder), labels from label sets; thread `tuta:{conversation list}`.
- Listing: a folder's mail-set entries, newest first, 100 a request (`folder_mails`); cached rows within the listed range that weren't listed are loaded by id, and removed when Tuta no longer has them.
- Changes: read state, moves (system folders by kind, custom folders by id), labels, answered/forwarded (reply type), permanent delete, stars.
  Tuta has no starred state: a star is a label named `Starred` in the mail's mailbox (`manage/tuta_stars.rs`): the account's own, or a shared one's (`<name>/Starred`, made in that mail group, `Session::create_label_in`, so its other members see it);
  one already there of that name, in any case, is taken, else it's made with the mailbox's first star.
  Until this device has handed Tuta the stars it kept before of a mailbox's mail (once per mailbox, at most 5,000, `tuta_stars_at_tuta:<account>[:<group>]`), its stars stay as cached, so a label made on another device loses none;
  then a mail's star is whether it has the label, which isn't listed among its labels.
  Where Tuta won't make the label, that mailbox's stars stay here. Receipts aren't kept;
  pins are Picacho's own, shared with the account's other devices through its Picacho folder (`pins::PINS_LIST`).
  Changes made offline queue and replay first.
- Sending (`sync/tuta/sending.rs`, `Session::send_with`): the raw message is parsed and made a draft as the library's submission pipeline does (`pipeline::draft_content`, envelope recipients missing from the headers as Bcc, the account's failure throttle), then sent (`send_draft`).
  It is confidential when every recipient has Tuta keys, or when each recipient without them has a password: the message's own (`Draft::message_password`, 8 to 1,024 characters), else, with `Account::tuta_contact_passwords`, their contact's pre-shared password (`external_recipients`);
  Tuta then makes each an outside recipient's mailbox (§11.10). A shared mailbox can't send that way (refused when the message has a password;
  contacts' passwords aren't used). A draft Tuta refused outright (unknown recipients, keys that changed, a 4xx) is deleted;
  one whose answer was lost stays. The same message (the library's fingerprint) to the same recipients within 30 minutes isn't sent again: the first send's mail is answered (`SendDedup`);
  taking a mail back (`unschedule`) forgets its entry, so it can go again. With outside recipients, the sender's name goes unencrypted for Tuta's notification mail (§11.8 [552]).
  Copies sent through another server are imported into Sent; the import is asynchronous, so the copy appears with a later sync.
- Scheduled sending: with `server_send_later`, `hand_to_server` sends with `send at` (milliseconds) once the plan has scheduled mail (`schedules_mail`, the plan configuration's flag, asked once a session;
  otherwise `NoServerHold` and it stays scheduled here). Tuta files it in its Scheduled set, listed here as the remote folder `Scheduled` (`tuta_send::SCHEDULED`, not nestable, never a move's destination, left out where the account has a folder of that name, and for shared mailboxes);
  `tuta_cancel_scheduled` checks it is still there and unschedules it (`DELETE senddraftservice` without a send job), which returns it to Drafts.
- Undo: the composer sends `UNDO_SECONDS` (10) before its undo delay ends with `allow undo`; the sent mail and its send job are remembered by draft in memory (`tuta_send::HELD`, at most 64), and Undo unschedules with the job and deletes Tuta's draft copy, since the composer has the message again. Past Tuta's hold, unscheduling answers that it's too late.
- Password-protected mail sent to the person (`external_link`, `open_external`): a `https://` link on Tuta's hosts (or the API's) whose fragment is `#mail/<user id><salt>[<kdf>]` (§8.10), found in the first 512 KiB of a message's text, at most 512 bytes.
  Opening signs in to that outside mailbox (`login_external`, not persistent) through the profile's network, reads its Inbox (at most 200 mails) and gives the mail received nearest the linking message as MIME (at most `MAX_DOWNLOAD`), then signs out;
  nothing is cached. A reply (`reply_external`) signs in the same way and, as that mailbox, writes a confidential draft to the message's sender alone (not the system sender) from the mailbox's address (else its user group info's), in the conversation by the Message-ID Tuta keeps for it, and sends it (the library's symmetric key data for post-quantum recipients, §11.10);
  the message is marked answered. Plain text, at most 100,000 characters, sent as escaped HTML, with the message's body quoted below it (`quote_html`: its HTML through the library's `mime::html::sanitize`, plain text escaped, in a `tutanota_quote` blockquote;
  left out where the two pass Tuta's 1 MiB body). Files (`sync::mime::ReplyFile`, at most `MAX_REPLY_FILES` (10) and `MAX_REPLY_FILE_BYTES` (25 MiB) together, `reply_files_fit`) go as the draft's attachments;
  files alone are a reply. Proton's password-protected replies (`reply_eo`) take the same files as `ReplyAttachment`s.
  The files are read as the reply goes (`manage/reply_files.rs`: regular files only, sizes checked before and while reading, names through `safe_file_name`, types by extension).
  A link made before the mailbox's password changed is refused (471) and its session ended.
- Push: the account's watcher holds Tuta's event channel (§9) open, through the account's proxy (`ProxyConnector`).
  Each batch says which folders gained or lost entries and which mails changed; those mailboxes are announced, and calendar events or contacts changing mark the account's PIM sources to be read again (`jmap_push::note_pim`, `refresh_pushed_pim`).
  The last batch per group is kept across reconnections, so batches missed meanwhile arrive first.
  A channel that fails three times within a minute gives way to asking for the inbox's newest entry every 30 seconds (`mailbox_signature`).
  While Picacho doesn't run, a push relay that follows Tuta's notification stream (SSE) for a push identifier of this device tells it to check the account (`tuta_push`, `docs/PUSH.md`).
- Drafts: as Proton's (`tuta:{list}/{element}` remote ids); a draft changed here is written over its copy at Tuta in place (`Session::update_draft`, `draftservice` PUT reusing the draft's session key and owner key version), keeping the copy's attachments the message still has: paired by name, size and content id (`pair_attachments`), then compared by SHA-256, from the digests kept for files this session uploaded (`attachment_digests`, at most 4,096, cleared when full) or else by reading the file at Tuta (at most `MAX_COMPARED`, 25 MB;
  larger ones are uploaded again); the rest are removed and the message's others uploaded.
  A copy Tuta no longer has (404/410), one in another mailbox than the new From's, or one with more than `MAX_DRAFT_ATTACHMENTS` attachments is saved as a new draft instead and the old one deleted.
- Folders and labels changed in place (`sync/tuta/labels.rs`): a folder moves under another of the same mailbox, or to that mailbox's top (`mailfolderservice` PUT, `Backend::move_remote_folder`, queued offline as JMAP's are);
  Tuta's own folders, a shared mailbox's own ones, folders of another mailbox and a folder's own subfolders are refused, the parents walked at most 32 deep.
  The cached rows of the folder and those inside it are renamed to their new paths.
  A label's name and colour (`#rrggbb`) go through `managelabelservice` PUT with the label's key material (`update_label`), names one line, without `/`, at most 256 characters (`Session::rename` on a label goes the same way).
  A label renamed or deleted reads the cached rows labelled with it again (at most 20,000).
- Reports and unsubscribing (`sync/tuta/reports.rs`, `manage/tuta_reports.rs`): Report Spam and Report Phishing send `reportmailservice` each mail's own session key (at most 100 a time;
  mails gone are skipped), and the window moves them to Spam. A move to Spam is reported as spam only where the mailbox properties' "report moved mails" ({M}#1195 [1202]) is 1 (automatically), read once a session and written from Settings;
  with 0 (ask) the window asks once a move whether to report what it took to Spam (Tuta mail only, at most 100 an account;
  not for Report Spam's own move or an Undo), with 3 (never) nothing is reported on a move;
  Report Spam doesn't report twice where the move reports. One-click unsubscribing from a verified `List-Unsubscribe-Post` (`unsubscribe_plan` notes the mail) is asked of `listunsubscribeservice` with the HTTPS link (no credentials, at most 2,048 bytes), then the mail's list-unsubscribe flag is cleared;
  a refusal falls back to asking from this device.
- Account security (`sync/tuta/security.rs`, `manage/tuta_security.rs`): sessions from the user's authentication data (signed-in ones, this one first, client and IP one line and bounded, at most 200), others ended with `closesessionservice` (this one refused);
  second factors listed (a key's credential id with it) and removed, an authenticator added with a fresh 16-byte secret only once a six-digit code from it verifies (`add_totp`);
  a security key added as Tuta's web app adds one (`Session::add_security_key`, after the password checks out): `webauthn::creation_request` asks for a credential for `tuta.com` (a test deployment's own host) with `webauthn.create` client data at `https://app.tuta.com`, a fresh 32-byte challenge, ES256 alone, presence without a PIN, not discoverable, no attestation, the keys added already excluded (at most 64), through `fido::register_for_site` (a USB or NFC key, a phone by QR code, Windows Hello);
  `read_registration` takes its attestation object (at most 64 KiB) only with the relying party's hash, the user present, attested credential data, the id the key gave and an EC2 P-256 ES256 COSE key, kept as `0x04 ‖ x ‖ y` with that id and `tuta.com` (`AccountManager::add_webauthn`, counter -1);
  then a sign-in with the password on a session of its own (not persistent) signs Tuta's challenge with the new key alone (`key_request_for`), and the session is cancelled whatever happens;
  a key Tuta doesn't take there is deleted again; the recovery code read or made (`authVerifier`) after the password typed is checked here: Tuta's salt for the primary address, the passphrase key derived, its verifier compared in constant time with the session's.
  Key rotations Tuta scheduled (`KeyRotation::pending`) run once a session from the inbox's check (`rotate_if_scheduled`, the session's `RotationJob`, failures left for the next session) and from Settings.
- Snoozes and notes: Picacho/Snoozed and Picacho at Tuta. A note is replaced only once Tuta filed the new one (imports are asynchronous).
- Calendars: each calendar group the user is a member of (`tuta:{group}`), named by its group info, coloured by the user's settings root ({M}#972 group settings, written back when a colour is chosen here);
  events in the shown range (repeating and long ones always), grouped by UID into the series and its changed occurrences, exchanged as iCalendar (`calendar::ics`), versioned by the export's digest without `DTSTAMP`.
  Each event's reminders are the user's own alarm infos (`sync/tuta/alarms.rs`, `Session::fill_alarms`): those of its alarm-info ids in the user's alarm info list (sys#1552's sys#1551), read for the whole range in batches (`load_multiple`, at most `MAX_ALARMS_READ`), their triggers (sys#1548's sys#1538) put on the event as VALARMs, each once, at most `MAX_EVENT_ALARMS`;
  other members' alarms aren't read. A failure to read them fails the read, so an event is never saved back without them.
  Saving updates the series in place (Tuta recreates it when the start moves) and writes its changed occurrences again;
  a move deletes it from the old calendar. Invitations go by mail (iMIP). Sharing: the user's own calendars, and those shared with them with the invite capability, are shared with other Tuta users by group invitation (read, read and write, or also invite: `ShareCapability` 0, 1, 2, as `Access::Read`, `ReadWrite`, `Share`;
  an unknown number reads as read-only); the members listed are the group's members with a capability (their addresses read unencrypted from their group infos);
  changing someone's access removes and invites them again. Invitations received (`GroupClient::received_invitations_up_to`: the user group root's sys#1602 list read in pages of 100, at most 200 read, one that can't be decrypted left out;
  calendars alone) are read with the calendars (a failure keeps those read before) and kept for Settings without their keys (`calendar_tuta_invitations`: id, calendar and inviter names with control and direction characters taken out, at most 256 bytes, and the access);
  a received invitation in the event channel reads the calendars again, and a change to the user (sys#84) reads their memberships again: where their groups changed (a calendar shared with them taken away by its owner, or accepted or left in another app), calendars and contacts are read again and the channel reconnects for the groups they have now, the batch ids of groups left dropped.
  Accepting reads the invitation alone by its id (`received_invitation`; none once answered or outside the user's list) and accepts it (`groupinvitationservice` PUT, the shared group key wrapped with the user group key), or declines it where the user is a member already;
  declining is `groupinvitationservice` DELETE. Delete on a calendar shared with the user (a membership with a capability) leaves it (`membershipservice` DELETE of their own user and the group), never `calendarservice` DELETE;
  their own calendar can't be left. Invitations sent and not answered (sys#195 from the group's sys#228) are listed as `tuta-invitation:{list}/{element}`;
  taking one back declines its received invitation (`groupinvitationservice` DELETE), only for one of that calendar's (its sys#203);
  changing its access takes it back and invites again.
- Calendar settings of the user's own ({M}#968 in the settings root, `sync/tuta/calendars.rs`): the colour ({M}#971), a name for a calendar shared with the user ({M}#1020;
  Rename on such a calendar writes it, on an owned one the group info), default reminders ({M}#1449 of {M}#1446 triggers `(\d+)(M|H|D|W)`, at most 10;
  new events in the editor start with them), and a subscription's source address ({M}#1468).
  A subscribed calendar (made with `create_calendar` and its source address) is read-only here;
  while syncing, and from the background monitor (`copy_due_tuta_subscriptions`, which asks Tuta nothing until one is due), each owned one is read with `feed::fetch` (ETag and Last-Modified kept) every 30 minutes, and its events copied (`sync_external`): parsed by the library, grouped by UID (at most 5,000), each UID's digest compared with the one last copied (`tuta_subscription:<account>:<group>`, this device only), changed or new ones saved, ones gone deleted.
- Birthdays (`sync/tuta/birthdays.rs`, `manage/tuta_birthdays.rs`): with each calendar read, the user's contacts (those a contacts source on the same account keeps, once it has read them, so nothing more is asked of Tuta;
  otherwise read from Tuta) go to `ContactClient::birthday_events`, which makes a yearly all-day event of each birthday (a year-less 29 February on 1972's, so leap years), at most `MAX_BIRTHDAYS`, named for the contact (else nickname, company, first address;
  control and direction characters taken out, at most 256 bytes). They're the calendar `tuta-birthdays:<account>` (`primary`, read-only, `no_sharing`, `transparent`), events `tuta-birthday:{list}/{element}`;
  nothing about them is written to Tuta (saving or deleting one, or moving one out, is refused).
  Each read of a contacts source on the account makes them again in every calendar source on it (`refresh_tuta_birthdays`, after the cards are kept, written only when an event or its version changed).
  Both it and the calendar read write the birthdays under one lock (`writing_birthdays`);
  the calendar read makes them again from the kept cards under it, so neither overwrites the other's newer events.
  A failure to read the contacts keeps the birthdays read before; a contact changing in the event channel reads the calendars again.
- Contact lists (`sync/tuta/lists.rs`, `manage/tuta_lists.rs`): each contact-list group the user is a member of (at most `MAX_LISTS`) is a group card `tuta-list:{group}` (uid `tuta-list-{group}`), named by its group info, its entries' addresses (read a page at a time up to `MAX_ENTRIES`, `sync/tuta/paged.rs`, an entry that doesn't decrypt whole failing the read;
  each checked) as `mailto:` members. Saving a group card to the source: new, `ContactListClient::create` and its addresses added a hundred a request (`create_multiple`;
  each also encrypted ahead under a key of its own, which is what's sent where Tuta refuses a batch and they go one at a time);
  else, for a list the user may change (their own, or a capability other than read), a changed name written to the group info, and entries removed and added by address (ignoring case;
  duplicates removed). Members that are contacts' UIDs go as their first address;
  members without an address are left out. Deleting: the user's own list `contactlistgroupservice` DELETE, one shared with them left (`membershipservice` DELETE of their membership).
  A failure to read the lists keeps those read before; contact list entries changing in the event channel read the contacts again.
- Templates and knowledge base (`sync/tuta/templates.rs`, `manage/tuta_templates.rs`): each template group the user is a member of (at most `MAX_GROUPS`) with its templates and knowledge base entries (read a page at a time, `sync/tuta/paged.rs`, at most `MAX_ITEMS` each, those that don't decrypt whole left out;
  texts over `MAX_TEXT` left out, at most `MAX_TOTAL` bytes of text in all; titles, tags and keywords cleaned as names are).
  Kept in `tuta_templates:<account>` for the composer; read when Settings asks, after each change made here, and with the inbox's check when a day has passed (a failure there waits an hour) or the event channel named templates or entries ({M}#1158, {M}#1171) changing.
  Templates are checked before they go (a title; a tag without spaces, at most 64 bytes;
  language codes `[A-Za-z0-9_-]{1,16}`, each once; at most 30 languages). Changes need a group the user may change, and an id in that group's list;
  a changed one is read alone by its id and written over, keeping what Picacho doesn't know of it.
  A template group of theirs is renamed through its group info and deleted with `templategroupservice` DELETE, one shared with them left.
  Sharing, for a group the user may share (their own, or one shared with the invite capability): its members and invitations not answered, by group invitation as calendars are (`tuta_group_shares`, `tuta_share_group`).
  Invitations received to template groups (`received_template_invitations`, at most 200) are kept with the templates (those read before where they can't be read), and accepted or declined as calendars' are (`answer_template_invitation`);
  a received invitation in the event channel reads them again.
- Tuta Drive (`sync/tuta/drive.rs`, large attachments and backups; `manage/tuta_drive.rs`): the user's file group (none: "no Tuta Drive"), its drive root (set up with `initialise` where Tuta answers 404), the folder path walked from the root folder through its file refs' folders (at most `MAX_SUBFOLDERS` each;
  made where missing). Files are streamed: `FileSource` reads a blob (10 MiB) at a time off the runtime's threads (`spawn_blocking`), each encrypted and uploaded before the next is read (`DriveClient::upload_from`);
  a refused blob (403) is sent again with a fresh write token, as Tuta's own clients do, and a file that ends early or grows while read fails.
  Names are cut to what Tuta takes (`fitting_name`, under `MAX_NAME_BYTES`) and kept apart from those there (`available_name`).
  A link: `share` with the password (`check_link_password`: not blank, no control characters, at most `MAX_LINK_PASSWORD` bytes) and the expiry (`expiry_ms`, at most `MAX_LINK_DAYS`), then `share_info` reads it back: `<API origin>/drivefile/<id>?fileShareAccessToken=<token>#shareKey=…[&salt=…]` as Tuta's web app writes it (its `driveFileShareBaseUrl`;
  every value form-encoded), the share key (or, with a password, the key wrapped with an Argon2id key of it) after the `#`.
  Links sent: `drive_links` lists the shared files of the storage folder's message folders (`is_message_folder`: `YYYY-MM-DD-<8 hex>`, newest first, at most `MAX_LINK_FOLDERS` folders and `MAX_LINKS_LISTED` links) with each share's expiry and whether it has a password;
  `drive_link` reads a link again (a protected share's password decrypted from its owner-encrypted copy with the file group key);
  `drive_change_link` sets the expiry (the link stays), a new password (`update_share`;
  a new link, the old one refused) or none (Tuta keeps a password until the share is made again: deleted and made anew, a new link);
  `drive_unshare` deletes the share. Removing a backup moves it to Drive's trash.
  Full storage (507, limit reached) reads as the storage being full; a share or file gone (404/410) as "no longer shared".
- Contacts: the contact list, exchanged as vCard (`contacts::export_vcards`/`parse_vcards`), versioned by digest.
- Quota: the customer's included and promotional storage (decimal GB) and the user's storage counter; not shown where the user can't read the customer (a member of another's).
- Shared mailboxes: every mail group the user is a member of besides their own (`AccountContext::load_mailboxes`, at most `MAX_SHARED`) is kept beside the account's mailbox.
  Its folders are listed inside a folder named after it (`shared_name`: its sender name, else its first address, `/` and control characters replaced, at most 64 characters;
  `… (shared)` where the account has a top-level folder of that name); its own Inbox, Sent, Drafts, Trash, Spam and Archive are listed by name inside it as folders (`Folder::system`) that can't be renamed, deleted or hold folders;
  its All Mail and Scheduled aren't listed. Mail sent from one of its addresses is sent, drafted and imported through that mailbox.
  Its addresses are offered as sending addresses in the account's Settings. Inbox rules, the out-of-office reply and Move Mail stay with the account's own mailbox.
- Inbox rules and the out-of-office reply (Settings → the account → Filters, `manage/tuta_filters.rs`): Tuta's expanded inbox rules ({M}#2003, in the mailbox properties' order) read as Picacho's rules where every condition and action has words here (From, To, Cc, Bcc, To or Cc as `AnyRecipientEquals`, Subject, a header, List-Id as a header pattern, attachments;
  values plain, a domain, or `/pattern/flags`; move to a folder, label, mark read, and keep in the inbox: `ExcludeFromSpamFilter` with a move to the Inbox, as Gmail's filters say it, read back as one action), the rest (a folder gone, a pattern with other flags) left as they are after Picacho's and counted.
  Every rule is "all of", and only the first that matches runs (`stop`). Saving changes the rules Picacho shows in place, makes or deletes the rest, makes labels a rule names, and orders them.
  The away reply is the out-of-office notification ({M}#1131): the same subject and HTML for mail from outside and from the organisation, between the first day's start and the day after the last, in the time zone chosen;
  Tuta answers each sender as it decides.
- Inbox processing: Tuta's server files nothing; new mail waits in the inbox marked "process needed" until the client Tuta's event channel names the leader (`LeaderStatus`) runs the spam decision and the first matching rule and hands it to `processinboxservice`.
  Picacho does this when its inbox check lists such mail and it leads, or no leader was named (the channel isn't followed, polling instead), for the account's mailbox and each shared one (`Session::process_inbox`, `sync/tuta/inbox.rs`), then lists the inbox again.
  Named the leader, the watcher has the inbox checked. The spam classifier is the library's network, trained here from the mailbox's training data (at most 1,000 records a class, at least 10 of each, 20 passes, trained again after a day);
  with too little, the server's decision stands. Once a week a thread of its own fills in training records for the last 90 days of filed mail (`populate_training_data`).
- Sign-in with a security key (`sync/tuta/webauthn.rs`, `Login::submit_key`): Tuta's keys are registered for `tuta.com` (and `tutanota.com`), which a browser signs for only at Tuta's own pages.
  CTAP2 gives the key the relying party's id and a hash of the client data, never the page, so Picacho writes the client data Tuta's web app would (`webauthn.get`, the challenge base64url, `https://app.tuta.com`, or `https://mail.tutanota.com` for `tutanota.com` keys) and asks the key (`fido::assert_for_site`: USB, NFC, a phone by QR code;
  Windows Hello with that origin; Android's Credential Manager isn't offered, as it only signs for apps a site names).
  Each site's keys are a request of their own, WebAuthn keys and U2F keys apart (`webauthn::key_requests`, at most 4), in the order Tuta's web app tries them, and the key is asked each in turn until it holds one (`fido::NotRegistered` moves on;
  any other failure stops); a U2F key's AppID (`https://tutanota.com/u2f-appid.json`) goes as the relying party's id over CTAP2, which hashes it alike, and as the `appid` extension to Windows Hello.
  Only Tuta's sites are signed for, whatever the server names (a development deployment's own `https` host or a domain above it);
  challenges are 16 to 1,024 bytes, at most 32 keys. The assertion goes to `secondfactorauthservice` (WebAuthn type).
  Any second factor can instead be approved in Tuta's app on a device signed in to the account (`Login::wait_for_approval`: Tuta holds each ask open, at most 70 s, five minutes in all, cancellable;
  declined there, the sign-in ends).
- Search: Tuta's server can't read mail, so a server search lists the mailbox (at most 20,000) and matches it here: words in the text of mail downloaded already (`Search::matches_in_text`), and for a search of what mail says, the newest 300 others that match the rest of the search are decrypted (text only, 8 at once, at most 1 MiB each) and kept as text rows, so the local full-text index has them for the next search, and the same search again decrypts the next 300.
- Free/busy (`manage/tuta_busy.rs`): Tuta has none. For the account's own addresses it's the busy time of the source's calendars here (not transparent ones such as Birthdays, cancelled ones, nor events it declined) with time outside working hours as away;
  for the owner of a calendar shared with the account (`Session::calendar_owners`: the group's members without a capability, at most 64 calendars), that calendar's busy time here.
  Anyone else isn't answered, and Find a Time shows them as not known.
- Scheduling (`manage/tuta_itip.rs`): Tuta's servers don't apply iTIP. With each inbox check of the account a Tuta calendar source is kept on, the newest mail with attachments from the last 30 days not looked at yet (at most 5 a check;
  500 remembered, `tuta_itip_seen:<account>`) is read for a calendar: about an event in one of its Tuta calendars, a guest's REPLY to an event the account organizes is noted (`apply_reply`), the organizer's CANCEL takes it out (`remove_cancelled`), and the organizer's changed REQUEST replaces it with the account's answer kept (`take_update`), each said in the calendar's notices.
  The checks are the reader's: from the guest or the organizer the calendar has, vouched for by DMARC, or for Tuta mail by Tuta's verified sender key (`EncryptionAuth::Verified`, which `require_vouched` now takes for any Tuta mail).
  New invitations aren't put in the calendar.
- Tasks (`sync/tuta/drive_pim.rs`, through `manage/proton_pim.rs`'s `PimStore` as Proton Drive's): Tuta has no VTODO.
  Where turned on for a Tuta source (Settings → Calendar → Tasks, `set_drive_tasks`), each list is a folder in Tuta Drive's `Picacho/Tasks`, each task a file of its own named by a hash of its UID.
  Tuta Drive replaces a file's content with a new file (a new id), so a file is named here by its folder and name (`pdrive:<list>.<element>.<name>`) and its revision is its id: a change is written only over the id read, checked just before writing, and refused as `dav::Changed` where it changed.
  A folder's listing is kept for one operation (`DriveListing`); names are hashes ending `.ics` (others in the folder are ignored, as are files that don't decrypt;
  the newest of a name is read), at most 200 lists, 10,000 tasks a list, 1 MiB a task.
- Sharing contacts (`manage/tuta_list_shares.rs`): Tuta can't share the address book itself.
  Settings → Contacts lists, beside `tuta:contacts`, the contact lists the account may share (its own, or shared with it with the invite capability;
  `Session::shareable_lists`) as `tuta-list:<group>`, shared by group invitation as calendars are (`calendar::tuta_group_shares`, `tuta_share_group`: to read, change or share on), renamed (`rename_contact_list`) and deleted or left there.
  Invitations to other people's contact lists (`received_list_invitations`, at most 200) are read with the contacts and kept for Settings without their keys (`contacts_tuta_list_invitations`), and answered there (`answer_list_invitation`).

## Proton Mail

A Proton account signed in without Bridge (`sync/proton.rs`, `sync/proton/mail_extras.rs`, `manage/proton_extras.rs`):

- Filters: Picacho's rules are one Sieve filter at Proton named "Picacho" (`/mail/v4/filters`), checked by Proton first (`PUT /mail/v4/filters/check`, its first issue shown with line and column), turned on when saved and deleted when no rule is left;
  a script written by hand is saved the same way. `fileinto` names Proton's labels and folders by name and its standard folders as `archive`, `spam`, `trash`, `inbox` (`proton_run`);
  the script's first line carries the rules as shown, so labels read back as labels.
  Proton's other filters keep running and are counted. The away reply is Proton's auto-responder (`PUT /mail/v4/settings/autoresponder`): between two days in the time zone it had (else this computer's), or permanent;
  a weekly or monthly schedule set in Proton's apps shows as on and stays until changed here.
  Plans without an auto-responder still have filters.
- Sending with options (`Session::send_with`): the draft is made and its attachments uploaded as Bridge does, each recipient's preferences resolved, and the packages built by the library's package builder, so `DeliveryTime` (Send Later with **Let the server send scheduled messages**: Proton holds it, at most 100 at a time), `DelaySeconds` (Picacho's undo delay, held by Proton;
  Undo is `cancel_send`, then Proton's draft is deleted and the composer comes back), `ExpirationTime` (at least 15 minutes ahead, from the composer's **Password and expiration**) and a message password (Encrypt-Outside, scheme 2: recipients Proton can't encrypt for get a token, the SRP verifier made with Proton's signed modulus and the password's hint;
  at least 8 characters) go with it. The password is never in the draft's JSON (`MessagePassword`, zeroized, not printed);
  for a message sent later it waits in the keychain (`proton-message-password:<draft>`) and is removed once sent.
  A plain send still goes through `pipeline::submit`.
- Snooze: mail in the inbox is snoozed by Proton itself, conversation by conversation (`PUT /mail/v4/conversations/snooze`), so Proton brings it back even with Picacho closed (`Snoozed::by_server`);
  Unsnooze calls `…/unsnooze`. Mail elsewhere, or that Proton refuses, uses Picacho/Snoozed as before.
  Proton's Snoozed (label 16) and Scheduled (12) are listed as folders that can't be renamed, deleted or hold folders (`PROTON_PLACES`);
  a message in Scheduled can be taken back to Drafts.
- Expiration: the reader asks once per message when it deletes itself (`ExpirationTime` from the message listing) and offers to keep it (`PUT /mail/v4/messages/expire` with null).
- Conversations: follow-ups read a conversation by Proton's conversation API (`GET /mail/v4/conversations/{id}`, at most 500 messages) rather than paging All Mail.
- Settings → the account → Proton: addresses in Proton's order (`PUT /core/v4/addresses/order`;
  the first sends by default), each address's display name and HTML signature (`PUT /core/v4/addresses/{id}`, at most 64 KiB), new addresses at Proton's domains, its premium short domain (pm.me) or the account's verified custom domains, each made with a new address key and signed key list (`KeyManager::create_address_key`);
  custom domains added, checked again (`Refresh=1`) and removed, with their TXT, MX, SPF, DKIM (and DKIM's CNAME records) and DMARC states, and each domain's catch-all address (`PUT /core/v4/domains/{id}/catchall`);
  mail settings (signing, the public key, PGP/MIME, formatted drafts, saving recipients, remote images, conversations, categories, emptying Spam and Trash after 30 days);
  folder and label colours (`PUT /core/v4/labels/{id}`, also kept in Picacho's label colours);
  labels renamed or deleted, their messages read again here (`Store::ids_labelled`, at most 20,000);
  Proton's newsletter subscriptions (`/mail/v4/newsletter-subscriptions`, at most 2,000: unsubscribe by Proton, archive their mail past and to come, forget);
  and Easy Switch imports over IMAP (`/importer/v1`: the server Proton suggests for the address, or the one typed;
  each folder into its counterpart, labelled with the address; running imports cancelled;
  reports listed). A part a plan lacks is named, the rest shown.
- One-click unsubscribing from Proton mail is asked of Proton (`POST /mail/v4/messages/{id}/unsubscribe`), so the sender doesn't see this device; where Proton can't, Picacho asks as for other accounts.
- Scribe: **Proton Scribe** turns Proton's server-side writing assistant on (`AIAssistantFlags` 2) and has writing help in this account's drafts ask it first (`compose_assist::write_with_scribe`, `/ai/v1/chat/completions`, streamed, answers cut at 64 KiB). It is never given an encrypted draft or a reply to mail kept only in memory, which Proton mail is.
- Password-protected messages from Proton users: a message linking to `https://…proton.me/eo/<id>` (Proton's own hosts, https only) shows a password field;
  the message is opened anonymously (`/mail/v4/eo/token`, `/mail/v4/eo/message`, its attachments), decrypted with the password, made MIME and shown in a window of its own, never kept.
  At most 50 MB with attachments. **Send Reply** answers it as Proton's page does (`POST /mail/v4/eo/reply`): the text as HTML, at most 64 KiB, encrypted to the sender's key as Proton serves it (Proton's page doesn't check it with Key Transparency either) and with the password, so it shows among the message's replies;
  Proton takes five.
- Transport (`sync/proton/routing.rs`): every bridge client (`api_client_for`, `session_client`), Proton Drive's storage hosts under `proton.me` (`DriveConfig::storage_tls_pins`/`storage_pinned_domains`, storage URLs HTTPS only;
  they follow the proxy but not alternative routing, which Proton's clients don't use for storage) and Picacho's own PIM client (`Session::pim`, `pim_client`) require one of Proton's SPKI pins for `*.proton.me` (`API_TLS_PINS`, Proton's SDK's current, hot and cold keys) on top of the platform verifier;
  a mismatch refuses the connection, is named in the error for five minutes (`mismatch_said`) and is reported (RFC 7469 form, `pinning::tls_report`) to `https://reports.proton.me/reports/tls` through the account's route at most once an hour a host (the bridge's own reporter ignores the proxy, so `tls_report_url` stays unset).
  After a request finds no way through, `Rerouting` races the API host against its relay (`d<base32 host>.protonpro.xyz`, its TXT and A/AAAA records over DNS-over-HTTPS from Cloudflare, Google and Quad9, the relays' own pins `ALT_TLS_PINS`), at most one race per five seconds, and moves the client to the winner;
  the PIM client follows to the same host's relay with `x-pm-doh-host`. Only where the account allows it (`SyncSettings::proton_alt_routing`, on by default), no proxy or Tor intercepts the API host and local lookups are allowed (`may_reroute`).
  Human verification asked mid-session (422/9001) is shown as at sign-in (`Verifier`, `ClientOptions::human_verifier`) by a process that has put Picacho's window up (`shows_checks`;
  the background process, the command line and iOS's extensions fail the request at once instead), one at a time, and the request repeated with its token;
  closed, it isn't shown again for ten minutes and the request fails with a plain error (no longer `AccessFailure::Authentication`).
- Security (`sync/proton/security.rs`, `manage/proton_security.rs`): Sentinel is `HighSecurity` (shown where `Eligible`), sessions `GET /auth/v4/sessions` (at most 200;
  revoking this one refused, others `DELETE /auth/v4/sessions/{uid}` or all but this one), the sign-in log the newest page of `GET /core/v4/logs/auth` (100) and `LogAuth` 0–2, address keys through the library's `KeyManager` (new v4 key, primary, compromised/obsolete flags, delete, import of an armored private key at most 256 KiB, each with a new signed key list).
  The post-quantum opt-in is `KeyManager::enable_post_quantum` (§17.6.2): the password scope taken first with `Manager::elevate` (the library adds the user key with a plain request), `SupportPgpV6Keys`, a v6 user key made primary, address-key tokens re-wrapped to it, a passwordless organisation's key re-activated (administrators), outgoing delegated accesses re-granted, then a v6 key for each address without one;
  no recovery file is passed (Picacho keeps none). Afterwards the user and addresses are read again and every ring unlocked anew.
  A failed address is counted and retried by running it again; a recovery phrase that was set (`MnemonicStatus` 3) is reported outdated.
  Active internal-encrypted forwardings (`forwardings_broken_by_v6`) are listed before turning it on.
  Changes that need a scope are re-authenticated with the password and TOTP code typed (`Reauth`, a `ReauthPrompt` that answers once;
  a second ask is a wrong password), zeroized after use. The per-address encryption switch is `PUT /core/v4/addresses/{id}/encryption` (`set_address_encryption`), offered only as Proton's `getAddressFlagsData` allows;
  it is Forwarding's PGP switch for the account's own addresses.
- Key Transparency (`sync/proton/kt.rs`): the log's constants are Proton's web client's (`kt_data.json`: VRF key, `keytransparency.ch`, Let's Encrypt and ZeroSSL roots, the CT log list with its timestamp, exempt domains), used in `Enforced` mode until 70 days after the CT list was taken, `Disabled` after.
  The setting is asked at most every five minutes (`kt_on`). With it on, Proton guests added to an event aren't given its key where the log contradicts theirs (`verified_keys` with the KT client), sharing a calendar refuses such a person (`refuse_unverified`), and `Session::send` and `send_with` first verify each recipient's served keys (`outbound::verify_recipient`, at most 100 a message;
  own addresses and recipients without keys skipped) and refuse to send on a contradiction.
  The self-audit (`SelfAudit::run`, verified epochs uploaded) runs with **Check now**, when the setting is turned on, and once a day from the events watcher (`proton_audit_if_due`);
  its summary is kept (`proton_kt_audit:<account>`), a new failure notified. Lists published lately are kept encrypted to the user key in `proton_kt_commitments:<account>` (at most 512 groups of 64 KiB), recorded on every key change made here (`KtRecorder`).
- Proton Drive (`sync/proton/drive_browse.rs`): every item named by its `Place` (volume and link id);
  My files, and what's shared with the account (`shared_with_me`, each item opened by `node` at its owner's volume, those that won't open counted), listed a folder at a time;
  moves within a volume (`move_node`, at most 500 at once, never into themselves);
  (`list_children`, at most 5,000 entries, names that don't decrypt counted), downloads streamed to `<file>.picacho-part` and renamed once whole (a SHA-1 mismatch refuses it;
  the manifest signature's verdict is reported), uploads streamed from the file (`find_available_name`), folders made, renamed, trashed (`trash_multiple`).
  Link ids are checked before they go in a path.
- Proton Pass items (`sync/proton/pass_items.rs`): the Vault Client's state after `poll` (initial sync the first time), items listed without secrets (at most 10,000), an item's fields by kind on demand, kept in `Zeroizing` strings in memory;
  logins and notes made (`create_item`); any item of a content format Picacho writes (not aliases) changed by field key (`Field::key`: `login.*`, `card.*`, `identity.*`, `ssh.*`, `wifi.*`, `extra.<i>`, `section.<s>.<i>`, an identity's extra groups), every other field kept (`update_item`), a TOTP secret checked before it's saved;
  any item trashed. Attached files listed (`files::list`, names opened with the item key of their rotation, at most 100) and downloaded whole into memory (at most 100 MB) to be saved.
  TOTP codes are RFC 6238 SHA-1 (6–8 digits, 1–300 s periods); other algorithms aren't computed.
- Events: `events_since` reads the core event's raw answer too, telling `Contacts`/`ContactEmails` and `Calendars`/`CalendarMembers`/`CalendarUserSettings` apart;
  `Session::calendar_changes` follows each calendar's own log (`/calendar/v1/{id}/modelevents/{cursor}`, at most 50 calendars, 10 pages each, the list read again every 10 minutes).
  Where the account keeps a calendar or contacts source, the watcher notes them (`jmap_push::note_pim`) and the window reads them again (`refresh_pushed_pim`).
- Push notices with a page (`open_url`): `ProtonPushed::Notice::url` (HTTPS only, `is_safe_url`) becomes the notification's `Target::link`, opened by `open_notified` after `safe_link` checks it again (HTTPS, a host, no credentials, at most 2,048 bytes).
- Not offered: Proton's Views (its saved list layouts) have no API beyond the web app's own presentation settings, which Picacho's list settings cover.

## Exchange Web Services

- Requests are SOAP with `RequestServerVersion` Exchange2010_SP2. NTLM and Negotiate authenticate a connection, so the client keeps one idle connection per host and each request carries its own handshake (NTLM: an empty-bodied NEGOTIATE, then AUTHENTICATE with the body), one request at a time per session so another thread can't take the connection between the legs. Only NTLMv2 answers are sent.
- Extended Protection for Authentication: each answer's server certificate is kept (`tls_info`), and NTLM answers carry MsvAvChannelBindings (the MD5 of RFC 2744's channel bindings with RFC 5929's `tls-server-end-point:` and the certificate's hash, SHA-256 unless it signs with SHA-384/512) and MsvAvTargetName (`HTTP/host`).
  Kerberos tickets carry the same bindings; where the certificate wasn't seen yet, an unauthenticated request (refused) shows it first.
- Organization sign-in (hybrid modern authentication): an account with `sso` gets a Microsoft Entra token for `https://<server>/EWS.AccessAsUser.All` (or the scope it names) and sends it as `Bearer`; renewals name that scope again, and the session is made anew before the token expires.
- Autodiscover (POX): the address's domain, then `autodiscover.` it, then an unauthenticated `GET http://autodiscover.<domain>/…` whose redirect is followed only to https within the domain, then the `_autodiscover._tcp` SRV targets within the domain.
  A server answering POX with nothing (or not at all, other than refusing the sign-in) is asked by SOAP (`GetUserSettings` at `autodiscover.svc`, InternalEwsUrl before ExternalEwsUrl).
  `redirectAddr`/`RedirectAddress` start over with the new address (ten times at most);
  `redirectUrl`/`RedirectUrl` ask that https server next.
- Changes (`UpdateItem`) are written for each item's own kind (`t:Message`, `t:MeetingRequest`, `t:CalendarItem`…), learned from listings or, for ids not seen yet, one `GetItem` IdOnly per batch; read/unread is left alone on items that aren't messages.
- Mail: the newest `limit` items of a folder are listed (`FindItem`, sorted by arrival, with PR_FLAG_STATUS, PR_LAST_VERB_EXECUTED and PR_RENEW_TIME, Exchange's pin), cached rows not listed asked about in batches of 100 (`GetItem`);
  bodies are `MimeContent`. A moved item's id changes: `MoveItem ReturnNewItemIds` gives the row its new id, and the old one is kept (500 at most) so undo and queued changes find it.
- Sending is `CreateItem` with MIME and SendAndSaveCopy (PR_DEFERRED_SEND_TIME for scheduled mail); imports and sent copies set PR_MESSAGE_FLAGS as they are made, so they aren't drafts.
- Errors: `ErrorServerBusy` (and HTTP 503/429) report `[THROTTLED]`; a 401 after the handshake is a sign-in needing attention; `ErrorItemNotFound` counts as gone.
- Calendars: items of the calendar folders ending after the range's start (and every series) are read as iCalendar;
  a series' changed occurrences are VEVENTs of their own in it. Saving makes the item anew from iCalendar (Exchange sending the guests the update) and then deletes the old one without telling guests, so a failure leaves the event as it was.
  Where Exchange won't make it beside the old one (an answer, not a lost connection or throttling), the old one goes first, and is made again from its own iCalendar if the new one still fails.
  Contacts likewise are made before the old one goes.
- Push: a streaming subscription to the inbox (`Subscribe` with StreamingSubscriptionRequest, then `GetStreamingEvents` held for five minutes and asked again, on a client of its own).
  Each SOAP envelope of the chunked answer is read as it comes; any event but a status one says the inbox changed.
  A subscription Exchange forgot (expired, not found, events missed) is made again and the inbox said to have changed;
  so it is after a broken stream. A request that ends at once is paused after, and five in a row fail the stream;
  three streams failing within ten seconds of starting fall back to asking every 30 seconds (the inbox's counts and newest item).
  Stopping the watcher takes effect at the next answer.
- Space used: the sum of the mail folders' PR_MESSAGE_SIZE_EXTENDED (`Long 0x0E08`) from `msgfolderroot` down; EWS gives a user no quota, so none is shown. Microsoft Graph accounts sum the same property over their mail folders (`$expand=singleValueExtendedProperties`, in batches); Gmail's API says neither.

## Exchange ActiveSync

Exchange accounts whose server has ActiveSync and no EWS (`Account::activesync`: the account's `ews_url` is the server's `/Microsoft-Server-ActiveSync`).
Setting up an Exchange account tries EWS first; where EWS fails other than by an unreachable server or a Basic-only refusal, and the account has no mail here yet, ActiveSync on the same server is tried, and the account keeps its address when it answers.
Typing the ActiveSync address as the server chooses it directly.

- Requests are WBXML (`sync/ews/activesync/wbxml.rs`, MS-ASWBXML's code pages, bounded by `MAX_DEPTH` and `MAX_ELEMENTS`) POSTed to `?Cmd=…&User=…&DeviceId=…&DeviceType=Picacho`, signed in as EWS's are (the same NTLMv2, Kerberos, Basic or token, bound to the TLS channel).
  The protocol version is the best of OPTIONS' `MS-ASProtocolVersions` among 14.1, 16.1, 16.0, 14.0 and 12.1, asked once a session.
  An organization's token is for `https://<server>/EAS.AccessAsUser.All`.
- The device: a random id made once per account and kept with the policy key and sync keys in the `activesync:<account>` preference (never backed up, forgotten with the account's mail).
  HTTP 449 or status 142–144 provisions (MS-ASPROV, `MS-EAS-Provisioning-WBXML`, with DeviceInformation from 14.1) and asks again once.
  The policy is acknowledged as applied (1) unless it asks for a device password or encryption, which Picacho doesn't enforce: then as partly applied (2), which the organization may refuse (said so).
  A remote wipe is never carried out: the account stops syncing and says why. 451 moves the session to the server `X-MS-Location` names (https only).
- Folders: FolderSync against the folder key; status 9 starts over (every folder's key forgotten). Types 2–5 are Inbox, Drafts, Deleted Items and Sent Items; Junk and Archive are the top-level mail folders with their usual names; other mail folders (1, 12) are the account's own, by path. FolderCreate, FolderUpdate and FolderDelete carry the folder key.
- Mail: Sync per folder, `WINDOW` (100) messages an answer, from the FilterType nearest the account's window (a day, three days, a week, two weeks, a month, else all), with the first 256 bytes of the text as the row's preview.
  A check reads up to 20 answers (until `limit` messages were added); the catalog reads on while `MoreAvailable`.
  A key the server no longer knows (status 3), or a folder listed for the first time, lists it again from key 0, and once that ends the rows not listed again go (`Delta::relisted`;
  a listing cut off by a restart starts over). Changes made here go as Sync commands with `GetChanges` 0, so the server's changes wait for the next listing.
  Read, flagged (`Flag`/`Status` 2) and categories (14.0 on) are the server's; pins, replied and forwarded marks set here and drafts stay on this device.
  Bodies are MIME through ItemOperations (`MIMESupport` 2, `BodyPreference` 4, 20 a request);
  larger than `WHOLE_MOST`, the HTML and the files' `FileReference`s, each file fetched alone.
  Moves are MoveItems; the new id takes over the row as EWS's do, sharing its moved-ids table for undo.
  Deleting for good is a Sync Delete with `DeletesAsMoves` 0; emptying tries ItemOperations EmptyFolderContents, else deletes what is listed here.
- Sending is SendMail with the MIME and `SaveInSentItems` (12.1: `message/rfc822` with `SaveInSent=T`). ActiveSync can't hold a message until later, file a copy of mail sent through another server, import mail or keep a shared mailbox's copy; Let the server send scheduled messages, server search, filters, calendars, contacts, tasks and shared mailboxes aren't offered for these accounts.
- Push: Ping on the inbox (heartbeat 480 seconds, or the one the server says) on a client of its own. Three Pings failing, or answering with nothing, within ten seconds of starting fall back to asking every 30 seconds with GetItemEstimate.

## Resource limits

Connecting has a 12-second budget, name resolution included, with at most three seconds per address.
Direct connections, a proxy's own included, race the server's addresses by Happy Eyeballs v2 (RFC 8305, `sync/proxy/eyeballs.rs`):
IPv6 and IPv4 take turns, an attempt starts 250 ms after the last one or as soon as one fails (at least 10 ms apart, at most 32), the first to connect wins and the rest are cancelled.
The order is the system resolver's; encrypted DNS answers are sorted by RFC 6724 here, without its rules 3, 4 and 7.
With encrypted DNS the AAAA and A queries are waited for separately: IPv4 addresses that come first wait 50 ms for the IPv6 ones, and late addresses join the race.
The system's resolver is asked for both families in one call, since asked for one it looks past a hosts file entry that has only the other; so there a slow AAAA answer still delays the A one (§3's SHOULD).
Past round-trip times and addresses used before (§4) aren't kept.
Where IPv4 has no route and IPv6 has one, and every attempt failed or 2 seconds passed since the last began, public IPv4 addresses are tried through the network's NAT64 (§7: the prefix from `ipv4only.arpa`, RFC 7050, asked of the system's resolver; addresses made by RFC 6052).
Web clients race the two families through hyper's own connector (IPv4 300 ms after IPv6, or the other way round, by the first address).
Verified TLS is mandatory, including STARTTLS; rejection never falls back to plaintext.
The socket has a 30-second inactivity timeout. A wire wrapper adds a 90-second response budget and a 32 MiB byte budget between outgoing writes, including TLS framing.
This bounds the IMAP library's otherwise unbounded response buffering, even when a peer lies about RFC822.SIZE.
TLS handshake writes can also restart this wire budget. The decoded-message limit remains 25 MiB.
POP3 status lines and multiline responses have separate length/completeness checks.

Name resolution (`sync/dns.rs`: the system's, or DNS over HTTPS, TLS or QUIC) has no limit of its own beyond that budget with the system's resolver;
an encrypted lookup has 10 seconds, 4 per try.
DNS over TLS (RFC 7858) goes to port 853 unless the custom service names another, with the certificate checked against the service's name (RFC 8310 §8.1's strict profile: a failed check fails the lookup, nothing is asked in the clear).

DNS over QUIC (RFC 9250) goes to UDP port 853 the same way, port 53 refused, for Quad9 and custom services; of the known ones only Quad9 documents it.
hickory sends each query with ID 0 on a stream of its own, with the length first and a FIN after, agrees on `doq`, and refuses an answer with another ID or cut short.
It sends no `edns-tcp-keepalive` and no 0-RTT data.
The rest is Picacho-Patches' `hickory-net`, so it goes for mail-auth's queries (DKIM, SPF, DMARC) too:

- Queries are padded to a multiple of 128 octets (§5.4, RFC 8467).
- A protocol error closes the connection with DOQ_PROTOCOL_ERROR (§4.3.3): an ID other than 0, an answer cut short or missing, bytes after it, or `edns-tcp-keepalive` in it (§5.5.2).
  An answer that can't be read ends only its own lookup, since its records are a zone's, whose owner could end everyone else's with one.
- A lookup given up on is cancelled with DOQ_REQUEST_CANCELLED (§4.3.1).
- Once this computer's address toward the service changed, the next query makes a new connection (§5.5.4), and nothing of the old one is sent from the new address. TLS sessions aren't resumed at all (§5.5.3).
- A connection that idled for three quarters of its timeout isn't used again (§4.4).
  quinn doesn't tell the server's timeout, so it's taken for the 30 seconds offered until a connection is found closed sooner.
- A server that timed out, refused or failed the handshake is left alone (§5.2): 30 seconds at first, doubled each time up to an hour.
  Not an hour at once, as one lost handshake would then end every lookup for as long: a chosen service has nothing to fall back to.
  One that answered within the last hour isn't left alone, and neither is any from another address of this computer's, or once the setting is saved again.

DNS over HTTPS, TLS and QUIC connections are hickory's, made straight to the service and not through the proxy (`sync/proxy`), over UDP for QUIC.
So the protocol changes nothing about which lookups are made: the same callers ask, and none does for an account on Tor (`proxy::local_dns_allowed`).

The network's own resolver encrypted (Discovery of Designated Resolvers, RFC 9462, `sync/dns_ddr.rs`) is a choice of its own, off by default:

- Each of the system's resolvers is asked for `_dns.resolver.arpa`'s SVCB records (RFC 9461) by plain DNS, once per network.
  They're read by priority, those with an unknown `mandatory` key, no `alpn`, or a TargetName of `.` or in `resolver.arpa` passed over; aliases are followed up to 8 times.
  `dot`, `doq` and `h2` (with `dohpath`) are used, not `h3`. Ports other than 443, 853 and those above 1023 that Fetch doesn't block are refused (RFC 9461 §4.2).
- Verified Discovery only (§4.2): a server is used once it has answered over a connection whose certificate chains to Mozilla's roots and has the asked resolver's IP address in its subjectAltName. Every later connection is checked the same way.
  That address is DNS over HTTPS's host too, an IPv6 one in brackets, with the port where it isn't 443; no SNI is sent (§6.3).
- A resolver's servers (at most 6) are tried at once, for 2.5 seconds together; one that proved itself is taken 500 ms later at most, unless one with a better priority did by then.
  The records are waited for 2 seconds before that, so the first lookup on a network waits 4.5 seconds at most.
  Discovery starts when the setting is loaded or saved, except with Tor, which looks names up itself.
- Opportunistic Discovery (§4.3) isn't done: a private address can't be verified, and Picacho would be calling encrypted what anyone on the network may have answered.
- All of the system's resolvers (at most 8) must have such a server, since a designation stands only for the one that made it (§4.1).
  A resolver on this computer counts as having none, except systemd-resolved's, whose own servers (`/run/systemd/resolve/resolv.conf`) are asked instead.
- What's found is kept for the records' TTL (1 minute to 24 hours), a refusal for at most an hour, nothing offered for 10 minutes and no answer for 1, then looked for again while the old result is used.
  Servers that didn't answer in time are tried again after 10 minutes at most, as that's no failed check.
  Another resolver, another address of this computer or, on Linux, another router (its hardware address, from `/proc/net/route` and `/proc/net/arp`) lets it go at once, as does a server that stops answering.
  They're looked at every 5 seconds at most, while names are looked up.
  Elsewhere, and where the router isn't known (IPv6 alone, a VPN), two networks that give the same resolver and the same address can't be told apart.
- Without one, and after one stops answering, lookups go to the system's resolver, and Settings says so. Services chosen by name never fall back.
- Names in `resolver.arpa` are never looked up as servers.

Web clients' lookups (`dns::Resolver`) also ask for the name's HTTPS record (RFC 9460, `sync/dns_svcb.rs`) for up to 3 seconds:
AliasMode is followed up to 8 times (a target with no records of its own is reached at its addresses), ServiceMode records are taken by priority (at most 4), and their targets' addresses, else their `ipv4hint`/`ipv6hint`, come before the name's own, which follow as the fallback (§3).
A record with a `port` other than the address's own, an `alpn` without `h2` or `http/1.1` under `no-default-alpn`, or a `mandatory` key other than `alpn`, `no-default-alpn`, `port`, the hints and an `ech` that can be used is passed over;
one whose `ech` can't be read rules out every record (§2.2). IP addresses, local names and Tor skip the record.

Encrypted ClientHello (ECH, RFC 9849, `sync/trust/ech.rs`) hides the server's name on web connections, with the configurations HTTPS records give (`ech`, RFC 9848), where the TLS library has it: OpenSSL 4.0 or later, so Linux, the BSDs and Android.
Elsewhere connections are made as they were.

- Each https connection is planned before it's made: the record for its own port (`_8443._https.<name>` for another than 443, RFC 9460 §9.1), then one endpoint after another, each with its own configuration and a connection of its own.
  With `ech` on every endpoint, the name's own addresses aren't fallen back to (RFC 9848 §5.1); with it on some, the others are tried only while no ClientHello went out.
- Without a configuration, or with none that can be used, the ClientHello carries a dummy one (GREASE, RFC 9849 §6.2).
- A server that refuses must first show a certificate for the configuration's public name that verifies by the system's authorities and those trusted in Settings; a server's exception never counts.
  With new configurations (`retry_configs`), one more connection uses them, and if that fails too it's an error.
  With none, the server has turned ECH off, and one more connection goes without it (§6.1.6), for that connection only: the next one tries ECH again.
  Anything else (a certificate that doesn't verify, new configurations that can't be read, a reset, a timeout) is an error, never a connection that shows the name.
- The cost of that one exception: whoever holds a certificate for the public name that this computer trusts, such as a company's or antivirus's inspection root, can turn ECH off and see the server's name.
  Without it, every site that publishes ECH would be out of reach behind such inspection.
- A connection offering ECH takes TLS 1.3 only, as the hidden ClientHello may offer nothing older (§6.1). A server that speaks only TLS 1.2 though its record offers ECH is an error.
- ECH is used whether or not DNS is encrypted. RFC 9849 §10.2 finds forged records no worse than forged addresses, and says hiding the name is worth less where lookups show it; the lookup and the connection may also cross different networks.
  With an encrypted DNS service chosen, a failed lookup of the record (SERVFAIL, a timeout, a lost connection) fails the connection (RFC 9460 §3.1), since someone in between could have caused it to have the name shown.
  With the network's own resolver it doesn't, as that one may give way to the system's anyway.
- Through a proxy, records and ECH aren't used: the proxy is told the name anyway, and RFC 9460 §3.2 has clients leave the records alone there.
- What comes after the first connection hides the name as well: the verifying handshake while exceptions exist, the one that reads a chain for DANE, a JMAP WebSocket's own connection, and Settings' look at a web server's certificate.
- Mail protocols don't use it: RFC 9460 §2.4.3 has each protocol define how it uses these records, and none does for IMAP, POP3, SMTP, ManageSieve or LDAP.
  Connections made by other libraries (Proton's and Tuta's, the encrypted DNS service's own) don't use it either.

Full SEARCH responses and headers are intentionally capped by the wire budget: an unusually large mailbox can report an error while keeping cached mail.
With ESEARCH, full searches come back as compact sets; without it, mailboxes over 500,000 messages are searched in UID windows, so no reply outgrows the wire budget.
QRESYNC (ENABLEd per connection) reports removals with SELECT's VANISHED (EARLIER);
without it (Gmail) removals still cost one full SEARCH. With `UTF8=ACCEPT` names travel in UTF-8 on the wire and are kept in modified UTF-7 in the cache.
Large messages download in resumable pieces (`partial-downloads/` in the data directory).
Changes that can't reach the server are queued (`offline_changes` table, a row each, see `src/manage/offline.rs`) and replayed first by the next sync or change: per account, message flags, labels, marks and moves, folders made, renamed, moved (JMAP), subscribed to (IMAP and JMAP) and deleted, messages deleted for good (an emptied Trash or Spam as the messages it showed), and server filters;
per calendar or contacts source (`pim:calendar:<id>`, `pim:contacts:<id>`), events, tasks and cards saved or deleted.
Nothing is dropped for its age; replay is what keeps a late change safe. STOREs are idempotent and a replayed MOVE or deletion of vanished UIDs changes nothing;
events and cards go with the ETag (or JMAP state) they had when changed, so an edit made elsewhere meanwhile is refused rather than overwritten;
a folder deleted offline is deleted over IMAP only if its UIDVALIDITY and UIDNEXT are as they were (no mail arrived since);
a queue whose source now has another server isn't sent to it. A folder made or renamed offline is shown under the name worked out from the server's last listing (its delimiter and personal namespace, `folder_layout:<account>`);
where the server names it otherwise, the cached mail and the rows queued since follow its name, and rows queued before a rename keep the old name the server still has until the rename reaches it.
A later save of an event, card or the filters replaces the same item's save still waiting;
deleting something saved offline that never reached the server just drops its save.
Refusals are let go and kept for Settings (`offline_problems:<queue>`, the newest 50);
an account's are also notified. Queues are bounded (10,000 rows, 250,000 counted changes;
at most 500 messages per row) and read 16 rows at a time; past the bound a change fails as it would without a queue.
A connection refused, no route or network, a name that doesn't resolve, an HTTP request that can't connect or times out, and a busy DAV server (429/503) all count as offline (`retry::later`).

SMTP is Picacho's own client (`sync/smtp.rs`); lettre only builds the MIME message. It runs over the same bounded wire as IMAP and POP3. The client says hello as `[127.0.0.1]`, so the computer's name isn't written into Received headers. STARTTLS is required unless the port is 465 (implicit TLS). Anything the server sends before the TLS handshake is refused. From the EHLO reply:

- `SIZE` limits the message, checked before `MAIL FROM` and declared on it.
- `DSN` lets delivery receipts ask for `NOTIFY=SUCCESS,FAILURE,DELAY` with `RET=HDRS`.
- `SMTPUTF8` and `8BITMIME` are declared where needed.
- `PIPELINING`: `MAIL FROM` and every `RCPT TO` are sent together and their replies read in order. The message waits for those replies, so a refused recipient stops the send before any data goes.
- `CHUNKING`: the message goes in `BDAT` chunks of 1 MiB, without dot-stuffing (pipelined where allowed); otherwise `DATA`.
- `REQUIRETLS`: added to `MAIL FROM` when the account requires encryption in transit. Without it, nothing is sent.
- `AUTH`: the best mechanism Picacho speaks (`sync/sasl.rs`). For passwords: SCRAM-SHA-256, SCRAM-SHA-1, PLAIN, LOGIN, then CRAM-MD5.
  For tokens: OAUTHBEARER, then XOAUTH2. For accounts set to Kerberos: GSSAPI only (see below).
  The first message goes with the command (RFC 4954). SCRAM checks the server's signature, so a server that can't prove it knows the password fails the sign-in.
  Once signed in, `MAIL FROM` carries `AUTH=` (RFC 4954 §5): who submits, as xtext (the identity acted as where it is an address, else the account's or sending address's own;
  `<>` where neither is an ASCII address of at most 160 octets). Without a sign-in it isn't sent.
- `FUTURERELEASE` (RFC 4865): a message the server sends later goes with `HOLDUNTIL=<UTC date-time>`, its moment by the server's clock, where it is more than five minutes away and at least five minutes inside both the server's longest interval and its last date-time;
  otherwise (due within five minutes, or at the edge of what the server holds) `HOLDFOR=<seconds>`, so a clock a few minutes off here can't take it past the server's limits.
  Past them, nothing is sent and the message stays scheduled here.

- `ENHANCEDSTATUSCODES`: refusals say what the code means (5.1.1: the mailbox doesn't exist) before the server's text.
- `LIMITS` (RFC 9422): at most `RCPTMAX` recipients per transaction, and `RCPTDOMAINMAX` domains.
  Recipients refused with 452 or 4.5.3 (too many) go in the next one, after `RSET`.
  Once a transaction has been accepted, a later refusal says the message reached only some recipients.
  `MAILMAX` caps the transactions per connection; the rest go over a new one. Drafts and messages sent as they are (`deliver_raw`: read receipts, redirects, invitation answers) go the same way (`send_to_all`).
- `NO-SOLICITING` (RFC 3865): a message with a `Solicitation` field names its keywords in `MAIL FROM`'s `SOLICIT=` (comma-separated; only keywords of letters, digits, `-._:` that start with a letter, at most 64 characters each, 16 keywords and 256 octets). Without the extension nothing is said.
- Sessions are kept for the next send (`sync/smtp/pool.rs`): after a send whose transactions all completed, the session stays open for 45 seconds, at most four in all and two per server and sign-in (keyed by host, port, TLS mode, user, sign-in kind, client certificate, account route, act-as identity and a per-process salted SHA-256 of the secret).
  Before it is used again it must answer `RSET` within five seconds and have sent nothing unasked;
  otherwise a new one is opened. A session isn't kept once it has carried `MAILMAX` transactions (100 without one), after ten minutes open, after a refusal or error, or once the trust settings (`trust::generation`), network settings (`proxy::turn`) or, for one that presented a client certificate, the certificates in use (`client_tls::turn`) change.
  A background thread sends `QUIT` to those let go. Endpoints without an account route, `check_server`, `ETRN` and ODMR always open their own session.
- With delivery receipts, each `RCPT TO` carries `ORCPT=rfc822;<address>` (ASCII addresses only).
- `MAIL FROM` is the address From names, except for a plus address (the mailbox's own address) and for a mailbox sent on behalf of (`Delegation::OnBehalf`: the account's address, which the message's `Sender` names too).
  The same message goes to Microsoft Graph's `sendMail`, EWS and the Gmail API as MIME;
  their servers check Send As and Send on Behalf against From. A shared mailbox set to keep its sent copies goes, through Graph, as `/users/{mailbox}/sendMail` (or a draft in `/users/{mailbox}/messages` for large and scheduled mail), and through EWS as `CreateItem` with `SavedItemFolderId` naming the mailbox's `sentitems`;
  where Exchange answers that the account can't reach it (Graph's `ErrorAccessDenied`, `ErrorNonExistentMailbox`, `MailboxNotEnabledForRESTAPI`, `ErrorInvalidUser`, `ResourceNotFound` or a 404;
  EWS's `ErrorAccessDenied`, `ErrorNonExistentMailbox`, `ErrorFolderNotFound`, `ErrorInvalidSmtpAddress`), nothing was sent, and it goes again from the account's own mailbox.
  EWS lists shared mailboxes with SOAP Autodiscover's `AlternateMailboxes` at the EWS server's own `/autodiscover/autodiscover.svc`, signed in as EWS is;
  delegate and team mailboxes with an address, at most 200.

Not used, on purpose:

- `VRFY` and `EXPN` (RFC 5321 §3.5): submission servers answer 252 or refuse them (§7.3 lets them, against address harvesting), a 250 says nothing about whether mail will be delivered, and asking would tell the server which addresses are being checked. Recipients are checked by sending (RRVS, DSN) instead.
- `CONNEG` (RFC 4141 §5): it tells a client what each recipient's software can show so the client converts the content first. Picacho sends a message as written and never converts it; `CONPERM` is used for the conversions a message permits.
- DKIM signing and ARC sealing (RFC 6376, RFC 8617): a signature counts only under a key published in the sending domain's DNS, which its mail service holds and signs with as it takes the message.
  Picacho always sends through that service, or hands mail it relays straight to the inbox (ODMR), so it never sends where a signature of its own would be checked first.
  Redirects keep the original's signature valid (`manage/redirect.rs`). Incoming signatures are verified (`sync/auth.rs`).
  In mail with internationalized headers (RFC 8616), domains in Unicode are looked up and compared as A-labels: the From, the envelope sender and HELO (SPF's macros too), a signature's `d=` and `s=`, BIMI, one-click unsubscribing and a server's `Authentication-Results`.
  SPF terms with `%{s}` or `%{l}` match nothing where the local part isn't ASCII.
  One gap, in mail-auth: a signature whose `i=` and `d=` write the same domain differently (one in Unicode, one in A-labels) fails.

A server that refuses EHLO with 500 or 502 gets HELO and no extensions; over STARTTLS that means it is refused, since STARTTLS is an extension.

The reply to the end of the message is waited for up to ten minutes (RFC 5321).

IMAP asks for `CAPABILITY` before signing in, or reads it from the greeting. A `* PREAUTH` greeting over implicit TLS (RFC 9051 §7.1.4) is a session signed in already: nothing is sent to sign in, and ID, LANGUAGE and COMPRESS follow as after any sign-in.
Before STARTTLS it closes the connection (§7.1.4: a client that requires STARTTLS must), sending nothing;
`* BYE` or any other greeting is a refusal. It does this directly on the stream, a line at a time, before the session starts.
SCRAM is used where offered, then `AUTHENTICATE PLAIN`, then the `LOGIN` command unless `LOGINDISABLED` is listed (RFC 9051 §6.2.3 advises against it), then `AUTHENTICATE` with LOGIN, NTLM or CRAM-MD5.
An IMAP or POP3 account set to act as another identity (`Account::act_as`, Settings → account → Act as) sends it as SASL's authorization identity (RFC 4422 §2) to the incoming, outgoing and ManageSieve servers: SCRAM's and GS2's `a=`, PLAIN's first field, EXTERNAL's message, GSSAPI's security-layer answer and OAUTHBEARER's GS2 header.
Only those mechanisms are used then (`Mechanism::carries_authzid`): never IMAP's `LOGIN`, POP3's `USER`/`PASS` or `APOP`, nor LOGIN, CRAM-MD5, NTLM, XOAUTH2 or ANONYMOUS, which would sign in to the user's own mailbox;
a server offering none of them is refused with nothing sent. The name is trimmed, at most 255 bytes and without control characters.
POP3 asks `CAPA` (servers without it get `USER`/`PASS`) and uses `AUTH` (RFC 5034) for SCRAM, or for another mechanism where `USER` isn't listed.

Plain TLS connections (IMAP, POP3, SMTP, ManageSieve, LDAP, MTQP; `trust::connect`) are held to the server's DANE records (RFC 6698, RFC 7671;
`sync/dane.rs`), looked up at `_<port>._tcp.<host>` and validated with DNSSEC up to the root (`auth::tlsa_records`).
Where DNSSEC vouches for them and one is usable, the certificates the server shows (its chain, through Picacho-Patches' native-tls 0002) must match one before anything is sent, or the connection is refused;
neither an exception nor a trusted authority overrides that. DANE-EE (3) authenticates the server's certificate or key alone, without names or dates, so a self-signed server publishing its key is reached without an exception;
DANE-TA (2) needs the named authority to have issued the chain (verified with it as the only trust anchor) and the certificate to be for the host;
an authority the record holds whole (matching type 0: its certificate, or its key, which must have signed a certificate of the chain) need not be shown by the server (RFC 7671 §5.2.2);
PKIX-EE (1) and PKIX-TA (0) also need the usual verification. With DANE-EE or DANE-TA records the handshake takes whatever the server shows and the records decide, except with a client certificate (verified within the handshake as before) or under an exception (whose certificate decides).
Bogus records refuse the connection before it starts. A bogus answer counts only where the name has records of that type when asked without DNSSEC: hickory also reports bogus when a query proving the zone unsigned fails (a timeout, or systemd-resolved answering an NS query with a cached reply to another type), and with no records that is treated as a failed lookup.
No records, unsigned ones, unusable ones (unknown usage, selector or matching type, wrong hash length), a failed lookup (no DNS, a timeout), addresses, one-label and local names (`.local`, `.home.arpa`, `.internal`, `localhost`), `.onion`, and Tor (no lookups of Picacho's own) leave the usual verification.
Where every CNAME of the host is signed (`auth::secure_cname_target`, at most 8), the records at the name they lead to come first and the certificate may be for either name;
with none usable there, the host's own (RFC 7671 §7); bogus ones at either refuse.
Answers are kept 30 minutes (lookups that found nothing secure, five), at most 256 servers;
a mismatch forgets the server's, so changed records are read on the next connection.
Web clients for the account's servers (JMAP, Exchange, CalDAV, CardDAV; `http_client`, not `http_client_public`) are held to the same records in their connector layer (`trust/http.rs`), the lookup on a blocking thread by the client's route: records nothing shown matches, and bogus ones, refuse the connection before the usual check's second handshake;
where the client checks connections itself (while exceptions exist, without a client certificate) DANE-EE and DANE-TA records let a server through on their own, with no second handshake.
reqwest gives only the server's own certificate, so where an authority's record needs the chain to it, the certificates the server shows a second connection (made by Picacho, nothing sent on it;
not through an HTTPS proxy) follow it, each signature checked from the first connection's certificate.

OpenSSL 3 reports a connection closed without TLS's goodbye as an error. IMAP and SMTP treat it as the end of the stream, as earlier versions reported it, so a dropped IMAP connection is seen as lost and a read-only sync may retry it.

A sent copy that couldn't be appended is queued as a file under `sent-copies/<account>/` in the data directory. It is filed by the next draft sync, after a `UID SEARCH HEADER Message-ID` in Sent finds no copy already there. Removing the account removes its queue.

MTA-STS checks (`sync/mta_sts.rs`) only run when encryption in transit is required.
The `_mta-sts` TXT record goes through the resolver used for sender checks. The policy is fetched from `https://mta-sts.<domain>/.well-known/mta-sts.txt` without redirects (at most 64 KB, `text/plain`) and kept until its max_age or a new record id, for at most a day.
A policy in `testing` counts, since REQUIRETLS treats it as enforce. DANE means a TLSA record at `_25._tcp.<mx>` for the most preferred MX;
the sending servers check its DNSSEC signatures. These checks only inform: delivery is the outgoing server's.

## Single sign-on (OpenID Connect)

IMAP and POP3 accounts can sign in with an organization's identity provider (`Account::sso`: its issuer and extra scopes;
with `oauth`). The mail protocols have no browser step, so SAML 2.0 isn't spoken to the mail servers: SASL `SAML20` (RFC 6595) is unsupported by Dovecot, Exchange, Microsoft 365, Gmail and Cyrus.
Organizations that use SAML put OpenID Connect or OAuth 2.0 in front of mail instead, and the identity provider follows its SAML redirect in the browser.
That is the flow Picacho takes:

- Metadata comes from the issuer: `<issuer>/.well-known/openid-configuration`, else RFC 8414's `/.well-known/oauth-authorization-server<path>` (and OpenID's in that form). A document must name exactly the issuer asked for, so a redirect or another host can't redirect the sign-in or the tokens. Redirects aren't followed, and only https endpoints are taken.
- Client: the id an administrator gave, else one the provider registers for this sign-in (RFC 7591, a public native client for the loopback redirect). The id is kept with the account for renewing tokens.
- The browser step is the same as for Gmail and JMAP: PKCE (S256), a random state, a loopback redirect on `127.0.0.1`, and a `login_hint`. Scopes: `openid email profile offline_access` where listed, plus those the account or the domain's configuration names, always.
- Mail servers get the access token with OAUTHBEARER, else XOAUTH2 (IMAP, POP3 AUTH, SMTP, ManageSieve), as the sign-in name if one is set, else the address. POP3 never sends the token as a password. Tokens renew at the issuer's token endpoint.
- Client keys (RFC 7523 §2.2): an administrator's registration with a key instead of a secret takes a PEM private key (RSA of 2048 bits or more, P-256, Ed25519 or Ed448), with its certificate where the provider wants it named.
  Each token, exchange, renewal, revocation, device and pushed request then carries `client_assertion` (`iss` and `sub` the client id, five minutes;
  `x5t` and `x5t#S256` from the certificate) in place of `client_secret`.
  As RFC 10070 has it, `aud` is the authorization server's issuer identifier alone, a string exactly as its metadata has it, whichever endpoint is asked, and `typ` is `client-authentication+jwt`; no assertion is made where the issuer isn't known.
  Two providers document the endpoint asked as `aud` instead, and get that with `typ` `JWT`: Microsoft Entra (issuer and endpoint both at `login.microsoftonline.com`, `login.microsoftonline.us`, `login.partner.microsoftonline.cn` or `sts.windows.net`) and Okta (issuer and endpoint at the same host under `okta.com`, `oktapreview.com`, `okta-emea.com`, `okta-gov.com` or `okta.mil`).
  Okta behind an organization's own domain can't be told apart and gets the issuer.
  A service account's grant isn't client authentication (RFC 10070 §4, case A): it keeps `aud` the key file's `token_uri` and `typ` `JWT`, the only values Google documents.
  Ed25519 and Ed448 keys sign as `Ed25519` and `Ed448` (RFC 9864), never as the deprecated `EdDSA`. Where the metadata's `token_endpoint_auth_signing_alg_values_supported` doesn't list that name, nothing is sent and the sign-in says so: a server listing only `EdDSA` doesn't say which curve it takes. RSA and P-256 keys are sent whatever is listed.
  A client's key lives where a client secret does (`Secret::client_secret`, in the keychain);
  `oauth::assertion::Credential` tells the two apart.
- Mutual TLS (RFC 8705, `oauth/mtls.rs`): a key file with its certificate can authenticate the client in the TLS handshake (`tls_client_auth`, `self_signed_tls_client_auth`) instead of with an assertion.
  That is used where the metadata lists one of those and not `private_key_jwt`, or lists both and answers the assertion with `invalid_client` or `unauthorized_client`; the request is then made once more with the certificate, and by it from then on while Picacho runs.
  Such a request goes to the endpoint's alias in `mtls_endpoint_aliases` where there is one (token, revocation, pushed request and device endpoints), with `client_id` and no `client_assertion` or `client_secret`, the certificate's chain sent with it. The server is verified before the certificate is shown, and a redirect to another origin isn't followed.
  A token issued so is bound to the certificate where its `cnf` has the certificate's `x5t#S256` (another certificate's is refused), or where it isn't a JWT and the metadata says `tls_client_certificate_bound_access_tokens`.
  A bound token goes to Exchange (EWS and ActiveSync, not Autodiscover's guesses), JMAP, and the CalDAV or CardDAV server it was exchanged for over connections showing that certificate, in place of the account's own client certificate if it has one.
  IMAP, POP3, SMTP and ManageSieve get such a token as any other: RFC 8705 has no binding for them, so a mail server that insists on one refuses it.
- Pushed authorization requests (RFC 9126): where the metadata names a `pushed_authorization_request_endpoint`, the request's parameters are POSTed there first, authenticated as a token request, and the browser opens the authorization endpoint with only `client_id` and the `request_uri` it answered.
  A refused push falls back to the parameters in the address unless the metadata says `require_pushed_authorization_requests`.
  The same goes for JMAP's browser sign-in, CalDAV and CardDAV servers' (`oauth/dav.rs`).
- Signed authorization requests (RFC 9101, `oauth/jar.rs`): where the client secret is a private key whose algorithm (ES256, RS256, Ed25519 or Ed448, each by that name) the metadata lists in `request_object_signing_alg_values_supported`, or the metadata says `require_signed_request_object` and lists none, the parameters go as one request object (`typ` `oauth-authz-req+jwt`, the parameters as claims with `iss` and `client_id` the client, `aud` the issuer, `jti`, ten minutes;
  `x5t` and `x5t#S256` from the certificate).
  It's pushed as `request` where pushing is used, else sent in the address with `client_id`, and `response_type` and `scope` repeated for OpenID Connect (Core §6.1).
  A server requiring signed requests gets no unsigned one: without a key it takes, the sign-in stops with an error.
- Step-up authentication (RFC 9470, `oauth/step_up.rs`): a refusal whose Bearer or DPoP challenge says `insufficient_user_authentication` (JMAP and its WebSocket's handshake, CalDAV and CardDAV, Exchange with a token, the Gmail API and Microsoft Graph, uploads to Google Drive and OneDrive, Pinal's zero-access API) is `AccessFailure::Authentication` with a message of its own, and the token isn't renewed for it.
  The next sign-in for that account, or that CalDAV or CardDAV server, asks for the challenge's `acr_values` and `max_age`, in the pushed or signed request where those are used (`max_age` a JSON number in a request object); on another device they go with the request for the code.
  From a challenge, at most 8 `acr_values` of at most 256 visible ASCII characters (no `"` or `\`) and a `max_age` of digits that fits 32 bits are taken; a value that isn't one, or a parameter given twice, is left out. A `scope` in the challenge isn't asked for.
  What's wanted is kept in memory, by a hash of the token refused, for at most 64 sign-ins; after a restart the server says it again.
  Picacho never opens the browser for it by itself. A sign-in that asked for the same and is refused again says so instead of asking for another; one whose `max_age` has passed since (at least a minute) asks again.
  An authorization server answering `unmet_authentication_requirements` is said to be unable to, and the next sign-in asks for nothing more until the server refuses again.
  A token exchanged for an account's (RFC 8693) stands for that account's sign-in, so a CalDAV or CardDAV server wanting more is signed in to in the browser.
- Signing in on another device (RFC 8628): where the metadata names a `device_authorization_endpoint` (and for Microsoft's own accounts, at `…/common/oauth2/v2.0/devicecode`), `oauth::device` asks it for a code with the same scopes, shows the code and `verification_uri` (`Backend::sign_in_device`), and polls the token endpoint at the interval given (5 s by default, `slow_down` adding 5 s, at most 60 s;
  at most 30 minutes in all) until `access_denied`, `expired_token` or tokens. Servers that register apps register Picacho once more for the device grant (no redirect), kept apart from the browser's registration.
  It's chosen on the sign-in screen, and taken by itself where the system browser can't be opened (`oauth::NoBrowser`).
  **Open here** opens the address on this device too, which RFC 10027 (§5, §6.2.1.5) advises against; `docs/architecture/oauth.md` has why, and the review against that RFC.
  Google's device grant doesn't allow mail scopes, so Gmail isn't offered it.
- Discovery: an autoconfig file whose incoming server lists only `OAuth2` authentication, with an `<oAuth2>` block, sets single sign-on up.
  Its `<issuer>` (a host, in Thunderbird's files) and `<authURL>` give the issuer, for example `https://login.example.edu/realms/staff` from Keycloak's `…/realms/staff/protocol/openid-connect/auth`.
  Its endpoint URLs are not used: the file may have come over a redirect, and the issuer's own metadata is authoritative.
  Gmail and Outlook keep their own sign-in.
- WebFinger (RFC 7033, OpenID Connect Discovery 1.0 §2; `sync/webfinger.rs`): for an IMAP or POP3 domain found without single sign-on, or not found at all, and not named by the organization's policy.
  Once the form shows, `https://<domain>/.well-known/webfinger` is asked for `resource=acct:<address>` and `rel=http://openid.net/specs/connect/1.0/issuer`, 5 seconds at most, 64 KiB, three requests with redirects (without `Referer`, which would hold the address), HTTPS and the internet only, never again over HTTP.
  The answer counts if its `subject` or one of its `aliases` is the address, as an `acct:` or `mailto:` URI; one without either is refused, though RFC 7033 only recommends `subject`.
  The first link of that relation whose `href` is sound is taken: https, written as its parser reads it, a public host name, no user name, query or fragment (Discovery §3), 512 bytes at most.
  The domains of public mailbox providers (`receipts::FREE_MAIL`) aren't asked.
  Exchange's form has no lookup before it: its domain is asked once the person turns the organization's sign-in on, with no issuer typed and none in the policy, and the answer goes in the issuer's field (`MailApp::find_exchange_issuer`).
  Elsewhere it is only offered, with its address shown and the password still asked for. Turned on, it signs in as any issuer does, its metadata checked as above. A late answer never replaces an issuer that's there, nor reaches a form for another address.

`sh scripts/keycloak-sso.sh` (with `KEYCLOAK_HOME` set to an unpacked Keycloak 26) sets up a local Keycloak with two realms.
`mail` is what Picacho signs in to, and it sends everyone to `corp`, a SAML 2.0 identity provider.
`cargo test -- --ignored sso` then signs in through both: `scripts/sso-browser.py` fills in the SAML side's form and posts its assertion back.
It checks the token at loopback IMAP, POP3 and SMTP servers against Keycloak's userinfo, renews it, and checks that a forged token is refused.

## Kerberos (GSSAPI)

IMAP and POP3 accounts can sign in with Kerberos instead of a password (`Account::kerberos`, Settings → account, or **Sign in with Kerberos** in manual setup;
off by default, not offered on Android and iOS). The incoming, outgoing and filter servers all use SASL GSSAPI (RFC 4752) with the ticket the computer already has (`kinit`, or a Windows domain sign-in).
There is no password, so none is kept in the keychain or sent. An account set to Kerberos never falls back to another mechanism: a server that doesn't offer GSSAPI is reported, not tried with a password.
A sending address with its own outgoing server keeps its own password.

`sync/gss.rs` speaks to the system's Kerberos. On Linux, the BSDs and macOS it loads the GSS-API library when first needed (MIT `libgssapi_krb5`, Heimdal `libgssapi`, Apple's GSS.framework), so builds need no Kerberos headers and computers without Kerberos run as before.
On Windows it uses SSPI's Kerberos package. The service name is `imap@host`, `pop@host`, `smtp@host` or `sieve@host` (SSPI: `imap/host`).
The context requires mutual authentication: a server that can't prove it holds the service's key fails the sign-in.
After the context comes the security-layer exchange: Picacho takes no layer (TLS protects the connection), refuses servers that require one, and names the sign-in name, if set, as the user to act as.
A server that accepts before that exchange is finished isn't trusted.

Switching an existing account to Kerberos signs in with the ticket first and changes nothing if that fails. Switching back needs the password still saved from before.

`cargo test -- --ignored kerberos` starts a throwaway realm with MIT's `krb5kdc`, `kdb5_util`, `kadmin.local` and `kinit`. It signs in through the real GSS-API to loopback IMAP, POP3 and SMTP servers that accept with the services' keytab.

## JMAP

JMAP accounts (RFC 8620 core, RFC 8621 mail) talk HTTPS and JSON to one
server for reading and sending (`sync/jmap.rs`, `manage/jmap.rs`). The
session comes from `https://<server>/.well-known/jmap`. Redirects are
followed only on the same host, so credentials never go to another one.
Sign-in is HTTP Basic with the sign-in name and password, then the same
password as a bearer token (Fastmail's API tokens). A 401 or 403 is a typed
`Authentication` access failure, and the session is dropped so that the
next try signs in again.

- Requests: method calls are POSTed to `apiUrl`, or, where the session
  offers JMAP over WebSocket (RFC 8887, a `wss://` `url`, whether or not it
  `supportsPush`), sent as `Request` messages over a WebSocket opened with
  the same credentials and answered by the `Response` with that
  `requestId`. Where the session resource came over HTTP/2 (or the
  WebSocket is on another server), the WebSocket opens as a stream of the
  session's HTTP/2 connection (Extended CONNECT, RFC 8441: `:protocol`
  websocket, the same `Sec-WebSocket-Protocol` and permessage-deflate
  offer, no key; reqwest patch 0002), so requests, pushes, uploads,
  downloads and the event source share one TCP connection, with the
  same certificate checks and proxy; where the server doesn't take it
  (no `SETTINGS_ENABLE_CONNECT_PROTOCOL`, or it refuses), the WebSocket
  opens over HTTP/1.1 with the Upgrade handshake on a connection of its
  own, and the session doesn't try a stream again. A session whose
  resource came over HTTP/1.1 from the WebSocket's server goes straight
  to the Upgrade. A session has one WebSocket (`sync/jmap/link.rs`), which
  carries its requests, up to `maxConcurrentRequests` in flight at once and
  answered in any order, and, where the server pushes there and has no
  event source, its pushed changes (`WebSocketPushEnable` on the same
  connection, `WebSocketPushDisable` when the watch stops). A thread owns
  the socket: it sends what was queued between reads, which wait 20 ms
  while requests are about (within 5 seconds of the last) and 200 ms
  otherwise, so a request after a quiet spell waits up to 200 ms to go
  out. It pings after 30 seconds of silence and gives up after two pings
  unanswered; with no request in flight and no push listener for a
  minute, it closes, and the next request opens another. At most 64
  pushed changes wait for a listener; more are dropped, as each one
  already has the listener ask what changed. The reply is bounded as an
  HTTP reply is (256 MB), and `maxSizeRequest` holds for each message. A
  `RequestError` reads as HTTP's problem details (RFC 9457; 429 and 503 pause the
  account, 401 and 403 sign in again); one naming no request can't be
  told to any of those in flight and ends the connection. A WebSocket
  that can't be opened, or fails before it ever answered, puts requests
  on HTTP for ten minutes (pushes keep using it); a request that changes
  nothing is sent again over HTTP, while one that changes something
  fails as a broken connection would, since the server may have acted on
  it. Uploads, downloads and the event source stay on HTTP: RFC 8887
  carries no blobs.
- HTTP/2: every web client for an account's servers (JMAP, Exchange,
  CalDAV, CardDAV, WebDAV) offers `h2` then `http/1.1` in ALPN
  (`trust::web_connector`, `Tls::with_web`); raw TLS (IMAP, POP3, SMTP,
  ManageSieve, the HTTP/1.1 WebSocket) offers none. Over HTTP/2 a
  session's requests go over one multiplexed connection per server.
  `PICACHO_HTTP1_ONLY=1` offers HTTP/1.1 alone. HTTP/3 isn't used: it runs
  over UDP, which Picacho's proxies (HTTP CONNECT, SOCKS4a, Tor, PAC)
  don't carry, and reqwest's HTTP/3 takes rustls rather than the
  native-tls verification exceptions, DANE and client certificates go
  through.
- Core/echo (RFC 8620 §4) checks a sign-in where there's no mail to read
  (below).
- Accounts without mail: a session whose sign-in has no primary mail
  account (a server with only calendars, contacts or task lists, or no
  mail for this user) still signs in; it reads the sign-in's calendars',
  contacts' or tasks' account (`Session::has_mail` false). Adding or
  reconnecting it asks Core/echo instead of reading folders; syncs list
  no folders or messages, identities are empty, the watch follows only
  calendars, tasks and contacts (where a source of them uses the
  account), and mail methods are refused before they're sent. The
  account then serves as a calendars and contacts source like any JMAP
  account.
- Paging: `/query` pages after the first start at the last page's final
  id (`anchor` with `anchorOffset` 1, RFC 8620 §5.5), so mail arriving or
  leaving between pages doesn't repeat or skip any; where the server no
  longer has that id (`anchorNotFound`), the page is asked by `position`.
  This holds for listings, the catalog, Drafts, moving a folder's mail,
  and calendars', contacts' and tasks' whole reads.

- Identity: a message keeps its JMAP id wherever it goes, so it is one row
  (`{account}:jmap:{id}`). Moving a message replaces its `mailboxIds` and
  updates the row instead of removing it and finding it again.
- Mailboxes: standard folders are found by role (RFC 8457). Servers without
  roles fall back to the usual names at the top level. Other mailboxes are
  the account's own folders, named by path. Collections (`all`, `flagged`…)
  are left out. A message in several mailboxes shows in the inbox, then
  Trash, Spam, Drafts, Sent, Archive, then its first own folder.
- Flags: `$seen`, `$flagged`, `$answered`, `$forwarded`, `$mdnsent` and
  `$pinned` (Pin to Top, `manage/pins.rs`; taken off in the same
  `Email/set` patch that moves a pinned message elsewhere, and kept past
  the sync window: its filter is `after` OR `hasKeyword: $pinned`, Starred's
  `after` alone). Other keywords are labels, except the system keywords
  IMAP hides too, and RFC 9979's, which are kept on the message as IMAP's
  are and set in the same `Email/set` patches, in lower case
  (`keywords/$muted`…); unstarring sets the three `$mailflagbit` keywords
  to null with `$flagged`. A mailbox whose role is `memos` is a collection,
  not a folder; a `$hasmemo` message's memo is found with `Email/query`
  (`inThread` its thread, `hasKeyword: $memo`, newest first) and its text
  body read with `Email/get` (`fetchTextBodyValues`, at most 64 KB).
  Editing it is one `Email/set`: the new memo created in the `memos`
  mailbox (`Mailbox/query` by role; none, and the note stays Picacho's)
  with `$memo` and `$seen`, `inReplyTo` and `references`, and the old ones
  destroyed.
  Starred is a `hasKeyword` query and All Mail an `inMailboxOtherThan`
  (Drafts) query, so neither is put together from the other mailboxes.
- Sync: each mailbox remembers the Email state it was last read in. If
  `Email/changes` reports nothing since then, a check costs that one
  request. Otherwise the newest messages are listed (`Email/query` and
  `Email/get` in one request, through a back-reference). Cached messages
  that weren't listed are asked about again: moved ones update their row,
  and ones that are gone are removed. The catalog pages on from the last
  message listed (`anchor`), starting at the cached count.
- Bodies download as blobs. Messages over the download limit read their
  text and HTML body values alone, and each attachment downloads by its
  blob id when it is saved.
- Changes are one `Email/set` per change. Offline changes queue and replay
  as they do for IMAP. Deleting for good is `Email/set destroy`.
- Conditional writes (RFC 8620 §5.3 `ifInState`, `sync/jmap/states.rs`):
  a message change or deletion is sent only while the Email state is the
  one its mailbox was last synced in (a queued change keeps the state its
  messages were seen in, `QueuedChange::email_state`). Refused with
  `stateMismatch`, `Email/changes` says what changed since (else the
  messages are read). A message write in a mailbox never synced (no
  state known) reads the state now first, checks each message it moves or
  deletes is still in the mailbox it was seen in (as after a refusal), and
  is conditional on that state. A change of single keywords or mailboxes
  goes again
  from the newer state; one replacing `mailboxIds` (a move) goes only while
  the message is still in the mailbox it was seen in, else it's a
  `StateConflict` ("It changed on the server meanwhile"), nothing written;
  a deletion leaves out a message moved elsewhere meanwhile (restored from
  Trash on another device) and one already gone. Emptying Trash or Spam
  reads the state before each page it lists. Folder writes are conditional
  on the Mailbox state the folder list was read in: a folder renamed,
  moved or subscribed to elsewhere since in what's being changed is a
  conflict, other changes go again after reading the folders; a new folder
  goes again unless one of its name was made meanwhile. Identity edits are
  conditional on the state the identities shown were read in (kept with
  them, `jmap_identities:<account>`, and moved on with each change made
  here): one edited or removed elsewhere since isn't overwritten. Filters
  (`SieveScript/set`) and the away reply (`VacationResponse/set`) are
  conditional on the state they were shown in (Settings reading them),
  else on the read just before saving, kept with the scripts or the reply
  as they were then. Where the state moved on, they're read again: filters
  go again unless another script is active now, or Picacho's own script
  was made or written elsewhere; the away reply goes again unless it
  differs from what was read (or from what's being saved). Each write goes again at most three times.
- Sending makes the message on the server from its parts (RFC 8621 §4.6,
  Email/set `create` with `bodyStructure` and `bodyValues`,
  `sync/jmap/structured.rs`): its header fields as `header:<name>:asRaw`
  (the message's own; Content-* ones on its parts), texts as values the
  server encodes (format=flowed text as its paragraphs), attachments and
  other non-text parts uploaded as blobs (Blob/upload for small ones),
  into Drafts (`$draft`) with an `EmailSubmission` for the identity that
  covers the From address in the same request. A message whose bytes must
  stay (signed or encrypted, a report), a part whose Content-Type has
  parameters no property says (an invitation's `method`,
  `multipart/related`'s `type`), headers that aren't UTF-8, or more than
  64 parts or 8 levels go up whole and are imported (`Email/import`), as
  is one a server refuses as described wrongly (`invalidProperties`,
  `blobNotFound`): then nothing was made or sent, and it goes again whole.
  Redirects, invitation answers and receipts always go whole. Once the
  server accepts it, `onSuccessUpdateEmail` moves it to Sent. If the
  submission is refused, the copy is destroyed. Mail sent as an address
  with its own SMTP server gets a copy imported into Sent, as for IMAP.
  Copies that couldn't be filed are queued the same way.
- Held messages: **Take Back** cancels the submission (`undoStatus`
  canceled), puts the message back in Drafts and has the server forget the
  submission's record (`EmailSubmission/set destroy`, RFC 8621 §7.5).
- Drafts sync with the Drafts mailbox, as Proton's do (`jmap:` remote ids),
  made from their parts as sent mail is.
- Server order: sorted by sender, recipient, subject or size, one folder is
  asked for in the server's order where its mail account lists the
  property in `emailQuerySortOptions` (`from`, `to`, `subject`, `size`;
  ties `receivedAt` newest first), its ids paged by anchor up to 200,000
  (`Backend::jmap_server_order`, `MailboxOrder::ids`). A server search for
  a list grouped by conversation asks `collapseThreads`, so each
  conversation's newest match comes alone.
- Folder sharing (`sync/jmap/mail_sharing.rs`, `manage/mailbox_acl.rs`):
  where the server has a directory of people (RFC 9670), a mailbox's
  `shareWith` and `myRights` are read with `Mailbox/get` (`properties`) and
  shown as RFC 4314 letters as RFC 8621 §2 maps them (`mayReadItems` lr,
  `maySetSeen` s, `maySetKeywords` w, `mayAddItems` ip, `mayRemoveItems`
  te, `mayCreateChild` k, `mayRename` and `mayDelete` x, `mayShare` a; the
  server's `mayAdmin` where it names it so), at most 1,000 people. One
  person's entry is patched (`shareWith/<id>`, the whole map where it was
  null), over the rights they had (`maySubmit` kept), conditional on the
  Mailbox state just read and read again where it moved on (three tries).
  People are found as for calendars; `anyone` and negative entries are
  refused. The principals capability is in `using` only for calls naming
  `shareWith`.
- Owners (RFC 9670 §1.5.2): where a shared account's capabilities have
  `urn:ietf:params:jmap:principals:owner`, its owner's principal is read
  once a session (`Principal/get`, `name` and `email`, at most 100
  accounts) and names what's shared: shared mail accounts ("Team (Bo,
  shared)") and others' calendars, task lists and address books; the owner
  isn't listed among those a collection is shared with.
- Mailboxes: once read, `Mailbox/changes` and a `Mailbox/get` of the changed ones bring the list up to date. A server that can't say (or doesn't have the method) has them all read again.
- Folder moves and subscriptions: **Move Folder To…** is a `Mailbox/set` patch of `parentId` (null for the top level);
  the folders inside it follow, and their cached rows (which keep their ids), cleanup rules, favorites and virtual folders are moved to the new paths in one store transaction (`Store::rename_remotes`).
  Moves into the folder itself or one inside it, into a folder without `mayCreateChild`, of a folder without `mayRename`, or of standard folders and collections are refused before anything is sent.
  **Subscribed** is a patch of `isSubscribed`; each folder's flag comes with `Mailbox/get` (`RemoteFolder::subscribed`).
  Settings → account → Folder subscriptions reads the subscribed list with `Mailbox/query` (`isSubscribed: true`, `sortAsTree`) and then only its changes (`Mailbox/queryChanges`, the ids and query state kept in `jmap_subscribed:<account>`, at most 10,000 ids, cleared when the account is removed).
  With **Only subscribed folders**, the sidebar and folder pickers leave out folders not subscribed to, unless none is.
- Limits: a 429 or 503 pauses the account's background work, as IMAP's `[THROTTLED]` does.
- Push: the event source (`types=Email,Mailbox`, a ping every 30 seconds)
  stands in for IDLE. When it reports a change, `Email/changes` says which
  mailboxes to check. Servers without an event source are asked for changes
  every minute. Where the account also keeps a calendar or contacts
  source, the same stream (or the session's WebSocket) follows `Calendar`,
  `CalendarEvent`, `TaskList`, `Task`, `AddressBook` and `ContactCard`
  (`Push::MAIL_AND_PIM`), in the sign-in's own accounts for them and in
  others' sharing them (`Session::heard`); what moved is noted
  (`jmap_push::note_pim`) and read again on the UI's next 20-second tick
  (`Backend::refresh_pushed_pim`: that source's calendar, tasks or
  contacts alone, by `/changes`; what couldn't be read is tried again
  next time).
- Push on Android (RFC 8620 §7.2, `manage/jmap_push.rs`,
  `UnifiedPush.java`): where a UnifiedPush distributor is installed, each
  JMAP account is registered with it under a random connection token
  (never the account's id; a new one after a failed registration), and
  its server is given a PushSubscription to the endpoint with this
  installation's Web Push keys (RFC 8291) and, where the server signs
  pushes, its VAPID key (RFC 9749). Registration runs at start and every
  six hours: subscriptions are extended when less than two days remain,
  and made again when expired or still unverified after an hour. New
  endpoints and messages are acknowledged (`MESSAGE_ACK`); broadcasts to
  the distributor carry the `pi` pending intent and, from Android 14,
  share the app's identity. Untested on a device so far.
- Push on iOS (`manage/apns_push.rs`, `sync/push_relay.rs`, `relay/`,
  `docs/PUSH.md`): the same subscriptions, to endpoints of Picacho's push
  relay, which passes each push on through APNs to the Notification
  Service Extension. The relay's endpoint for each account (asked for with
  the device's APNs token, the account's random token and the server's
  VAPID key) is kept until one of those changes. The extension decrypts
  the push and answers a verification, or checks the account's inbox
  (`background::check_pushed`) and extends the subscription when it
  expires within two days; a push too large for APNs arrives without its
  message and has the account checked. Registration runs at launch, every
  six hours while the app runs, after each background refresh and when the
  APNs token changes. Turning instant notifications off
  (`jmap_push_disable_all`) destroys every subscription.
- Push on Linux and the BSDs (`manage/unified_push.rs`,
  `display/push_activation.rs`, `docs/PUSH.md`): the same subscriptions,
  to endpoints of the desktop's UnifiedPush distributor over D-Bus (KDE
  Plasma's, or another), registered with version 1 or 2 of its interface
  (2 passes the VAPID key) under the account's random token. Only the
  distributor's own calls are taken. While a verified subscription lasts
  and the distributor is on the bus, the account's watcher holds no event
  source: it waits for pushes (`jmap_push::Listening`) and asks
  `Email/changes` every ten minutes regardless; changes found that way
  twice with no push between make the subscription again
  (`jmap_push_distrust`), and the event source is followed until it's
  verified. With background running on, the session bus starts the
  background process for a push (D-Bus activation), but not after Picacho
  was quit.
- Search sends Picacho's search terms as JMAP filter conditions, so the
  server searches message contents too. Quota comes from RFC 9425
  `Quota/get` (octets) where offered. `SearchSnippet/get` (RFC 8621 §5)
  gives each result's subject and preview with the matches marked
  (`<mark>`, read by `Marked::parse`, at most 4 KB and 64 marks each);
  they're kept with the search (`ServerResults::snippets`), never cached,
  and the result rows draw the marks: the subject's only where the
  snippet's text is the subject shown, neither where codes are hidden.
- Simpler servers: `downloadUrl` and `uploadUrl` may be empty (JMAP
  Essential, draft-ietf-jmap-essential §3.2.1.1); blobs then go through
  the Blob extension (Blob/get in 4 MiB pieces, Blob/upload). Calls with
  result references that don't fit in one request (`maxCallsInRequest`
  of 1) go one at a time, each reference followed here (RFC 8620 §3.7,
  `*` included, bounded); an anchor a server refuses as `invalidArguments`
  has pages asked by position from then on. A server refusing a /query's
  paging (`position`, `anchor`, `limit`, `calculateTotal`) or a /get's
  `properties` (not Blob/get's) with `invalidArguments` has a request that
  changes nothing sent again without them, and every request after
  (`Session::bare`, `request_bare`): each /query's page, `position` and
  `total` are cut here from the whole list (`page_here`; an anchor not in
  it is `anchorNotFound`), and calls naming results go one at a time. A session without `apiUrl`
  but with `urn:ietf:params:jmap:rest` sends each call to `apiUrlRest`
  (draft-ietf-jmap-rest): its `<name>` or `{name}` variables filled with
  the method, `using` and the call's scalar arguments, percent-encoded,
  the whole request in the body, and an answer without a call id taken
  as the call's.
- draft-ietf-jmap-portability-extensions: `urn:ietf:params:jmap:backendinfo`'s
  product, backend and environment are noted for Sync Diagnostics, and
  while it records, requests name `urn:ietf:params:jmap:debug` where
  offered, the response's `logs` noted with the session (the 20 most
  severe lines, each clipped to 300 characters).
- Files (draft-ietf-jmap-filenode, `sync/jmap/filenode.rs`): where the
  sign-in has an account with the FileNode capability (the primary one,
  else the mail account), **Keep on Server** uploads an attachment from
  Picacho's copy as it reads it into a "Mail Attachments" directory, made
  where missing (inside the `documents` directory, else at the top where
  allowed, else in `home` or `root`; an `alreadyExists` gives its id), its
  name in Normalization Form C without `/`, controls or the server's
  forbidden characters, within its length, `onExists: rename`. Its web
  address comes from `webUrlTemplate`, and is copied to share. The
  composer's **Attach from Server Files** lists the account's newest 200
  files (`FileNode/query` for `nodeType: File`, newest `modified` first
  where the server sorts so) and attaches one (at most 64 MB) as a copy
  among the draft's own files (`Backend::save_pasted`).
- Snooze (`urn:ietf:params:jmap:mail:snooze`, draft-ietf-extra-email-snooze
  §4): where the mail account has it, snoozing moves the messages to the
  mailbox with the `snoozed` role (the server's, else Picacho/Snoozed made
  or given that role) with `snoozed` details: the time, the inbox to wake
  into and `$seen` taken off. The server wakes them; the entry kept here
  (`by_server`) counts as woken once the message is back in the inbox,
  unread, and Unsnooze moves it as before. A server that won't give a
  mailbox the role has Picacho snooze as elsewhere. A snooze made over
  IMAP before an account moved to JMAP is found by its Message-ID.

- Away reply (RFC 8621 §8): `htmlBody` is read and kept while the text is
  the one it came with; a text changed here sends HTML made from it
  (escaped, paragraphs and line breaks), so the HTML a server sends never
  says something else; the HTML is shown beside the text to edit, and HTML
  edited is kept as written for that text (emptied, there's none). Both
  travel with filters saved offline, never into the Sieve script's JSON
  line. Where the server also has Sieve, an enabled
  `VacationResponse` (another app's, RFC 9661 §4) is shown beside
  Picacho's filters: turned off, or taken into Picacho's away reply and
  turned off when the filters are saved; one limited to dates the Sieve
  server can't tell (no `date` and `relational`) stays a VacationResponse,
  written as edited, and the script has no away reply.
- Filters: where the server offers JMAP for Sieve Scripts (RFC 9661),
  Settings → Filters & vacation writes the same `picacho` script that
  ManageSieve gets. It is uploaded as a blob, checked with
  `SieveScript/validate`, created or replaced, and turned on with
  `onSuccessActivateScript`. With no rules and no vacation reply, the
  script it included is turned back on (`onSuccessDeactivateScript` if
  there wasn't one). Reading the scripts and choosing what to include work
  the same as with ManageSieve (`sieve::loaded`).
- Browser sign-in (OAuth): the server's RFC 8414 metadata
  (`/.well-known/oauth-authorization-server`, else OpenID Connect's
  configuration) gives the endpoints. Fastmail uses Picacho's built-in
  registration (`PICACHO_FASTMAIL_CLIENT_ID`). Other servers register
  Picacho for each sign-in where their metadata has a registration
  endpoint (RFC 7591, a public native client). The flow is PKCE through a
  loopback redirect. The scopes are JMAP's (core, mail, submission, Sieve)
  plus `offline_access`, among those the server lists. The client id is kept
  with the account so tokens can be renewed. A session opened with a token
  is opened again shortly before the token expires, after renewing it. If
  neither the token nor the address entered names the account, the session's
  `username` does. Where the metadata lists ES256 in
  `dpop_signing_alg_values_supported`, the sign-in makes a P-256 key of its
  own (`oauth::dpop`, kept in `Secret::dpop_key`), binds the code to it
  (`dpop_jkt`, RFC 9449 §10) and signs every token request with it; a token
  issued as `DPoP` goes as `Authorization: DPoP` with a proof (`htm`, `htu`
  without query, `iat`, a random `jti`, `ath`) on every request. A server's
  `use_dpop_nonce` (400 at the token endpoint, 401 with a `DPoP` challenge
  elsewhere) is answered once more with its `DPoP-Nonce`, and each server's
  latest nonce goes in later proofs. Such a session has no WebSocket (its
  handshake has no place for a proof): requests go over HTTP and changes
  come over EventSource. A token type other than Bearer, or DPoP where no
  proof was sent, is refused. A server whose metadata offers it may also be
  signed in to on another device (RFC 8628, see single sign-on).
- Browser sign-in at another issuer (`oauth/jmap_sign_in.rs`): that metadata counts only where its `issuer` is the server's own origin (RFC 8414 §3.3).
  Where the server has none such, its session address is asked without a token, and the protected resource metadata (RFC 9728) read as for CalDAV below: what a 401's Bearer challenge names, then the well-known addresses, on the server's own origin only and with redirects followed only there.
  Its `resource` must name the server, and the authorization server it names is read from that issuer's own address and must name that issuer (`sso_metadata`).
  Asked for are the scopes the resource lists (of JMAP's own names those Picacho uses, at most 32) and `openid`, `email` and `offline_access` where the issuer lists them, with RFC 8707's `resource` in the authorization, device, token and renewal requests.
  The client is the id typed in the form, else the one the issuer registers; the ids built into Picacho aren't used there.
  A callback without `iss` is refused where the issuer's metadata says it always sends one (RFC 9207 §2.4).
  The issuer and resource are kept with the tokens (`Secret::oauth_issuer`, `Secret::oauth_resource`): renewals and revocation go to that issuer, and the mail server isn't asked again.
- Discovery, any protocol: `https://ua-auto-config.<domain>/.well-known/user-agent-configuration.json` (draft-ietf-mailmaint-pacc-05, `sync/pacc.rs`), over TLS 1.3 alone and at most five redirects, asked before autoconfig.
  Its SHA-256 has to be in one of the TXT records at `_ua-auto-config.<domain>`; only where DNS can't be asked is it used without.
  A document that breaks the draft's schema is ignored whole.
  JMAP is taken where the host it names answers at `/.well-known/jmap`; otherwise IMAP (993) or POP3 (995) with submission (465), where passwords are taken.
  Not implemented: the draft's OAuth (its username endpoint and the OAuth profile for open public clients), so a domain offering nothing else is left to the other sources; its calendar and contacts servers; TLS 1.3 alone for the mail connections made later.
- Discovery: Fastmail's domains and custom domains whose MX is at
  `messagingengine.com` go to Fastmail (`api.fastmail.com`). For other
  domains, an `_jmap._tcp` SRV record (looked up with the resolver used for
  sender checks) wins over autoconfig, since the domain names its JMAP server
  itself, but only a target in the domain: DNS isn't authenticated, and the
  first session request carries the password, so a target elsewhere is never
  used (it can be entered by hand). A domain that only answers at `/.well-known/jmap` (a 401 with a
  Basic or Bearer challenge, or a redirect to a JMAP path) is used when
  autoconfig, the ISPDB and MX records found nothing, before ports are
  probed.

Fastmail is offered over JMAP. Fastmail accounts added over IMAP before
this keep using IMAP.

## Contacts and calendars (CardDAV, CalDAV)

`sync/dav.rs` is the WebDAV client both use. Passwords go only over HTTPS and only to the host entered (same-host redirects).

- Discovery: an address that is just a domain uses its `_caldavs._tcp` or `_carddavs._tcp` SRV record and TXT `path=` (RFC 6764), but only if the target is in the domain. DNS isn't authenticated, so this keeps the password with a host that has the domain's certificate. Otherwise discovery uses `/.well-known/caldav` or `/.well-known/carddav`, the principal, and its home set.
- Each collection's `sync-token` and `getctag` are read with its name, privileges, `supported-calendar-component-set` and `calendar-color`. Calendars for neither events nor tasks are left out.
- Calendars are listed by Apple's `calendar-order` (`caldav::in_order`), lowest first;
  one without it (or with a value that isn't a number; a decimal is rounded) comes after those with it, in the server's order.
  Delegated calendars follow the account's own. **Move Up** and **Move Down** beside a calendar (Settings → Calendar, CalDAV sources;
  `calendar_order.rs`) renumber the source's own calendars from 0 and PROPPATCH only those whose number changed.
  A calendar made here, where the others have an order, gets one past the highest by a PROPPATCH after MKCALENDAR (which would fail whole on a property refused);
  a refusal is ignored.
- A calendar home the server keeps in an order (RFC 3648, `sync/dav/ordered.rs`) says where its calendars go when none of the source's own has a `calendar-order`:
  - Read: every Depth 1 listing asks for `DAV:ordering-type`. A home on the same origin that answers with anything but `DAV:unordered` is ordered, and its calendars are listed as they came. With some numbered by `calendar-order`, those come first and the rest follow in the home's order. Address books keep their ordered home's order wherever they're listed (`BookLimits::place`); others are listed as before.
  - Write: **Move Up** and **Move Down** ask the home's own OPTIONS for the `ordered-collections` class, then send one ORDERPATCH with one `order-member`, before or after the calendar it passes. This needs every calendar of the source's own to be directly in that one home, on its origin (percent-encoding aside); otherwise they're numbered as above.
  - A move changes only one of the two, and `calendar-order` wins when read, so they can't give two answers. `DAV:ordering-type` is never sent: an unordered home stays so, and its calendars are numbered.
  - No class, a 207 naming a failure, 403, 404, 405, 409, 412, another 4xx, 500, 501 or a redirect is a refusal: the calendars are numbered by `calendar-order` instead. If that fails too, or the home is locked (423), the order is kept here (`calendar_order_here`) through later syncs, until a move is accepted or the server lists them in another order than it did. The next move then sends the whole order. A server out of reach or busy (502, 503, 504, 408) fails the move and changes nothing.
  - Bounds: 1,000 members an ORDERPATCH, 1 KiB a segment or ordering type, 1 MiB of answer. A 207 is read for its statuses alone.
  - A server that doesn't say its home is ordered gets no request it didn't get before, but for the one property asked.
- Repeats a server can work out (RFC 4791 §9.6.5–§9.6.6, `sync/caldav/expansion.rs`): a series whose rule no expander here reads (`ical::expands_here`: an RSCALE calendar system not known here, a FREQ none of them takes) is asked for again by `calendar-multiget` with `<C:expand>` over the range read (at most 50 series a calendar a sync), and shown at the server's occurrences (`Event::served_starts`, at most 4,000, by RECURRENCE-ID);
  outside that range (`served_within`) it shows at its first time alone, as before.
  The series itself is kept and written as it came. A calendar the account can only read is asked with `<C:limit-recurrence-set>` from the range's start to its `max-date-time` (else 2200), so only the changed occurrences from then on come;
  before that start its series show at their rule's times (EXDATEs apply; changes made to single occurrences there aren't known).
  A calendar that may be written is always read whole (what is written back keeps every changed occurrence), and one read limited that may be written now is read whole again.
  A server refusing either (400, 403, 415, 422, 501), or answering `expand` with the rule still in it, isn't asked that again for the calendar (`Calendar::no_expand`, `no_limit_set`);
  the limited query is asked again at once without it.
- Address books are read as vCard text in a version their `supported-address-data` lists (RFC 6352 §10.4, `BookLimits::version`): `version="4.0"` where they list it (a server keeping 4.0 cards may otherwise send them as 3.0, without what 3.0 can't hold), else `3.0`;
  without one where they list neither. A server refusing the version (400, 403, 415, 422, 501) is asked again without it.
  New cards are still written as 3.0 unless the book takes only 4.0. A 4.0 card is PUT as `text/vcard; charset=utf-8; version=4.0` (RFC 6350 §10.1);
  a 400 or 415 sends it again without the version.
- Directories (draft-daboo-carddav-directory-gateway, `sync/carddav/directory.rs`): the principal's `CARDDAV:directory-gateway` (read in the same PROPFIND as its home set;
  same site only; where the address given is itself a book or home, by the principal's own lookup when the books are first read and on **Search the server**, kept from then on) and address books whose resource type has `CARDDAV:directory`, at most 8 (`Server::directories`, kept at each sync).
  They're never read whole and aren't where new contacts go. **Search the server** asks them after the books with an `addressbook-query` matching FN or EMAIL (`contains`, RFC 6352 §10.5.4) and `<C:limit>` for what's left of 50;
  recipients typed ask them by the start (`starts-with`, 8 at most, answers kept 5 minutes) unless **Look up as you type** is off (`Server::directory_quiet`).
  One failing doesn't hide another's people. Their people are marked `carddav-directory:` (`DIRECTORY_HREF`): kept until the next sync, an edit becomes a copy on this device, and nothing is written to or deleted from the directory.
- Tasks (VTODO) are read with a `calendar-query` for those without COMPLETED, apart from events: a resource's VTODO never shows as an event.
  A task's due date is its DUE, also where it has a DTSTART, else its DTSTART and DURATION together (RFC 10051 §5.1); tasks without one are kept, listed last, a DURATION alone included (§11.1).
  An edit that writes DUE drops a DURATION, as RFC 5545 §3.6.2 never has both.
  RFC 10051's ESTIMATED-DURATION is shown on the task and on an emailed one, set by the editor (`Event::set_estimated_duration`, in what's kept and the source; JMAP's `estimatedDuration` where it changed), and is how long focus time blocked out for it lasts (rounded up to 15 minutes, at most 8 hours);
  its VSTATUS components are kept, the newest for the task's status (by DTSTAMP) giving why beside a status shown, and a STATUS changed on a task that has them gets a VSTATUS saying the new one (§7.3);
  PARTSTAT=FAILED (§9.1) on a task's assignee is read and shown.
  A task assigned to you (its ORGANIZER not yours, one of your addresses among its ATTENDEEs) that turns failed here, from its card, the Board, the editor or the history, gets your PARTSTAT=FAILED and a REPLY to its organizer (`failed_assigned_task`, `tell_task_failed`), sent once the task is saved.
  A REPLY to a task you organize is noted on it (`apply_task_reply`: only from the assignee answering, vouched for), and its TASK-MODE (§10.4) then acts as the organizer's server would (`task_ext::task_mode_outcome`): AUTOMATIC-COMPLETION completes it once every assignee says COMPLETED, AUTOMATIC-FAILURE fails it once one says FAILED or it's past due undone, AUTOMATIC both, and SERVER as AUTOMATIC;
  CLIENT (the default) and unknown modes leave it.
  Past-due failures are swept when Tasks reads the lists (`fail_overdue_tasks`; repeating tasks aren't). A status TASK-MODE sets comes with a VSTATUS.
  A timeless VTODO in mail (a REPLY, or one with no due date) is read as a task.
  Picacho's own CalDAV server doesn't advertise `supported-task-mode-set` (§13): replies arrive as mail, and are noted from there.
  Edits rewrite only SUMMARY, DESCRIPTION, DUE, STATUS, COMPLETED, PERCENT-COMPLETE, PRIORITY, CATEGORIES, the parent RELATED-TO (RELTYPE=PARENT or none: a subtask's), SEQUENCE and the timestamps, and URL only where it changed (as it came otherwise, parameters and all), so other apps' properties (other relations, alarms, X- properties) stay.
  STATUS is written as the task stands: COMPLETED (with COMPLETED and PERCENT-COMPLETE:100) when done;
  CANCELLED kept; IN-PROCESS kept with its PERCENT-COMPLETE (1–99) while it's under way;
  RFC 10051's PENDING kept, and FAILED kept and shown as its own status (the Board's Failed column);
  a task waiting on others, which RFC 5545 has no STATUS for, as NEEDS-ACTION with `X-PICACHO-TASK-STATUS:WAITING`, read back as waiting only while STATUS is still NEEDS-ACTION (another app starting or finishing it wins);
  otherwise NEEDS-ACTION. New tasks go to the default calendar where it takes VTODO, else the first writable one that does.
  A task's VALARMs are reminders before it's due, shown with the calendar's (RFC 5545 §3.8.6.3): a TRIGGER related to the end is to DUE, to the start to DTSTART (to DUE where the task has none, as some apps write it), or at a time;
  display and sound alarms count, email ones don't; REPEAT/DURATION add repeats (at most 10);
  one ACKNOWLEDGED at or after it fires is left out (RFC 9074 §6); dismissed or snoozed from its notification, ACKNOWLEDGED and the snooze VALARM are written into the VTODO as it came.
  An edited due date moves the reminders with it; a task written from its fields writes its reminders `RELATED=END`.
- Sync: an unchanged token or ctag costs one PROPFIND. With a token, `sync-collection` lists changed and removed hrefs with ETags.
  Only resources whose ETag differs from the one kept are fetched, by `calendar-multiget` or `addressbook-multiget` (100 per request).
  A token the server no longer knows (403 `valid-sync-token`) reads the collection whole.
  Address books keep their states in the server's settings, and calendars keep theirs on each calendar.
- Repeating tasks (VTODO with RRULE or RDATE, RFC 5545 §3.8.5.3) are shown at their occurrence to do (`ical::task_occurrence`): of the occurrences after the last one done or cancelled in an override (RECURRENCE-ID), not left out by EXDATE or EXRULE, the latest already due, else the next;
  counted from the VTODO's DTSTART where it has one, each due as long after as the series' DUE is.
  The resource's overrides are kept beside it (`Stored::overrides`). A save (`ical::tasks_to_store`) writes the series' SUMMARY, DESCRIPTION, PRIORITY, CATEGORIES, parent and URL on the series (and on every override), and a due date or done state on that occurrence's override, made where there is none;
  everything else of the resource stays. What was written is read back (or the server's stored version, RFC 8144), so the next occurrence shows at once.
  Undoing "done" opens the latest done override again. Imports keep a series' overrides with it.
  The editor sets RRULE on tasks of lists kept as iCalendar (`task_list_repeats`: CalDAV, `za:`, `pdrive:`, and Exchange's), needing a due date: `update_task` writes RRULE from `recurrence`, adds DTSTART (the due date) where the VTODO has none, and a rule taken off takes RDATE, EXDATE and EXRULE with it;
  taken off an occurrence, the task is written alone, due when that occurrence was.
- EXRULE (RFC 2445 §4.8.5.2, deprecated by RFC 5545 but still sent) is read into `Event::exrules` (at most 8, each at most 1024 octets), its times left out of the expansion (the start only where the rule itself gives it), and written back after RRULE;
  JMAP's `excludedRecurrenceRules` are read the same way, Google's `EXRULE` lines are read and written, Android's calendar provider gets them in `EXRULE`, and iOS's EventKit, which has none, gets the times they leave out (`ical::exrule_starts`: the series' own times only, from its start to two years ahead, at most 1,000) as removed occurrences (`exruleDates`), the rules kept in Picacho's copy.
- TRANSP (RFC 5545 §3.8.2.7) stays among an event's kept lines and is read by `Event::transparency` (the event's own line only;
  Outlook's `X-MICROSOFT-CDO-BUSYSTATUS` where TRANSP is missing) and `Event::shows_busy` (TRANSP, else busy unless all day), which every busy-time calculation uses (`scheduling::makes_busy`, Find a Time, Tuta's busy time).
  The event editor's **Show me as** writes it (`Event::set_busy`, which drops Outlook's status).
  JMAP's `freeBusyStatus`, Google's `transparency` and Microsoft Graph's `showAs` (kept with Outlook's status, so `tentative`, `oof` and `workingElsewhere` go back unchanged) are read into it and written from it, each only where the event says TRANSP.
- Series (draft-ietf-calext-icalendar-series-03, `sync/ical/series.rs`): a master has SRULE or SDATE, a member a SERIES-ID and `RELATED-TO;RELTYPE=SERIES-MASTER`.
  After events or tasks are read from a CalDAV or Pinal source (`calendar_series.rs`), and before a notebook is written (`journal.rs`), the masters in calendars Picacho may write (jCal and xCal ones included: `jcal` types SDATE, SXDATE, SERIES-ID and LAST-SERIES-ID as date-times, SDATE and SXDATE as lists, SRULE as a recurrence), without guests, not split, get their next members (`series::next_members`: after LAST-SERIES-ID, else DTSTART;
  SXDATE left out; none passed by more than a day; as far as LOOKAHEAD-PERIOD, else 90 days, at most 400;
  as many ahead of now as LOOKAHEAD-COUNT, at most 26; 20 masters a read): each the master without its pattern and identity, its start moved on its wall clock, `SERIES-ID` written as its DTSTART is, UID `series::member_uid` (a hash of the master's UID and the start, so two processes or computers make it once), created with `If-None-Match: *`;
  then the master's LAST-SERIES-ID is set with `If-Match`. Where the server names new items itself (Pinal's), two copies of a member UID in one calendar are found at the next read and all but the first by address deleted (`drop_twin_members`).
  A master whose start is changed in the editor is split (§5.1): its SRULE gets `SPLIT=YES` and an UNTIL at its last member.
  Every series property is kept through edits.
- Calendars read whole cover a month back to a year ahead plus 30 days. Change-only syncs continue until that end is reached, then the window is read whole again.
- Writes use `If-Match`, and new resources use `If-None-Match: *`. 412 is "changed elsewhere", 429 and 503 are `Busy` with the Retry-After time, and 507 is out of storage.
- Events saved to the server mark every ORGANIZER and ATTENDEE `SCHEDULE-AGENT=CLIENT` (RFC 6638). Picacho sends invitations, answers and cancellations by email (iMIP), so a scheduling server must not send its own. An agent already named is kept.
- **Let the server send invitations** (Settings → Calendar, CalDAV only, off by default) hands events you organize to the server instead: they are saved without `SCHEDULE-AGENT=CLIENT`, and Picacho sends no invitation or cancellation mail for them.
  Turning it on first checks the calendar home's `DAV:` header for `calendar-auto-schedule` (RFC 6638 §2) and is refused without it, so invitations are never silently lost.
  Invitations from others are still answered by mail and saved with `SCHEDULE-AGENT=CLIENT`, so their organizers aren't answered twice.
- Cards: editing replaces only the lines whose value changed. The lines of unchanged addresses, numbers, names, organization and note keep their parameters and groups. An address removed takes its `itemN.X-AB*` label with it.
- Sharing by invitation (`sync/dav/sharing.rs`): the collection's `DAV:` header (OPTIONS) names how it's shared.
  `resource-sharing` (draft-pot-webdav-resource-sharing; SabreDAV, Baïkal) is preferred, then `oc-resource-sharing` (Nextcloud, ownCloud), then `calendarserver-sharing` (Apple's Calendar Server, calendars only);
  none means WebDAV ACLs as before. Sharees are read from the collection's `invite` property in that dialect (at most 500;
  the owner's own entry and `no-access` left out; names stripped of control and direction characters, at most 256 bytes) and changed with a POST of `DAV:share-resource` (`application/davsharing+xml`, `read`, `read-write` or `no-access`), `oc:share` (`set`, with `read-write` or without it for reading;
  `remove`; principals written as Nextcloud's `principal:principals/…` and read back as their path) or `CS:share` (`set` with `read` or `read-write`;
  `remove`). Free/busy alone is granted and listed through the ACL where the header also names `access-control`;
  choosing it for someone invited takes the invitation back first, and giving someone read or read & write takes a free/busy grant away.
  A collection whose resource type is CalendarServer's `shared`, or whose `DAV:share-access` is `read` or `read-write`, is someone else's: it's left rather than deleted and isn't shared on.
- Invitations received (`Client::share_invitations`): the principal's `CS:notification-URL` or `DAV:notification-URL` collection, at most 50 notifications of at most 64 KiB each, on the server's site only;
  those not answered are kept per source (at most 50) and read again every 15 minutes while the window runs (the time is noted before asking, so a server out of reach isn't asked more often).
  Answering reads them again and answers only one the server still lists: CalendarServer's `invite-reply` (the notification's own `href`, `hosturl` and `uid` as `in-reply-to`) is POSTed to the calendar home and the notification deleted;
  draft-pot's `invite-reply` is POSTed to the notification, with `create-in` naming the calendar or address book home on accepting.
- Delegation (`sync/dav/proxy.rs`, `sync/caldav/proxy.rs`; Apple's caldav-proxy): the principal's children whose resource type is `calendar-proxy-read` or `calendar-proxy-write` are its delegate groups;
  their `DAV:group-member-set` is read, and written back whole with PROPPATCH when someone is added, moved or taken out (one person is in one group at most;
  the account can't be its own delegate). Those the account is a delegate of are its principal's `calendar-proxy-read-for` and `calendar-proxy-write-for` (at most 50, write winning), named by their `displayname` and `calendar-user-address-set`.
  Both lists, and each group's members, are read with their names, addresses and homes by one `DAV:expand-property` report (RFC 3253 §3.8, `sync/dav/expand.rs`;
  at most 4 MiB, 100 people a property) where the server answers it; otherwise, and for hrefs it leaves unexpanded, by a PROPFIND for the property and one for each person.
  The calendars in the `calendar-home-set` of those chosen (`calendar_delegators`, at most 20 people, 100 calendars, homes on the server's site only) are read with the source's own, named "Calendar (Owner)", writable only for a write delegate and where the server's privileges allow;
  where they can't be read, those read before are kept. A new event with guests in one of them is organized by its owner with `SENT-BY` naming the account (RFC 5545 §3.2.18), its invitations mailed from the account (`organizer_for`, `calendar_delegation::sent_by`);
  the owner isn't sent one. Settings shows each CalDAV source's delegates (`dav_source_rows`).
- WebDAV Push (draft-bitfire-webdav-push, `sync/dav/push.rs`): a collection's `P:transports` and `P:topic` (namespace `https://bitfire.at/webdav-push`) say whether it pushes over Web Push, with the server's VAPID key.
  `push-register` subscribes the distributor's endpoint with this installation's P-256 key and auth secret (content encoding `aes128gcm`), for member changes (depth 1) and the collection's own properties, for a week;
  the answer's `Location` (on the collection's site only) is kept to DELETE it, and its `Expires` when given.
  Messages are decrypted (RFC 8291), parsed without DTDs and with at most 1000 nodes, and must name a registered topic;
  plaintext pushes aren't accepted.
- Default reminders for all-day events (`default-alarm-vevent-date`) are set the way timed ones are (`caldav::set_default_all_day_alarms`, PROPPATCH;
  at most 10), in seconds before the day starts, negative for a time on the day. Tasks' (`default-alarm-vtodo-datetime` and `-date`, the calendar's or else its home's) are read, set (`caldav::set_default_task_alarms`, written relative to DUE) and given to tasks made here in that list that are due (`Backend::with_task_defaults`), marked DEFAULT-ALARM;
  tasks made before keep theirs.

## LDAP directories

`sync/ldap.rs` and `sync/ldap/`. Read-only, but for the signed-in user's own password.
What the server offers is read from its root DSE after signing in (`features.rs`), since a server may offer more to someone it knows.

- Sorting (RFC 2891, `sort.rs`): the people kept, searched for and suggested are asked for in order, as a limit may cut each.
  The one key is `cn`: every person and group has it, and Active Directory takes a single key.
  The rule is named, `caseIgnoreOrderingMatch`, as `cn` has no ordering rule in the schema and OpenLDAP won't sort without one.
  Active Directory takes only rules of its own, so it's asked without one: when its root DSE says what it is, or once it answers `inappropriateMatching`.
  The control is never critical and goes with every page.
  A search that fails, ends at a limit before its first entry or loses its connection while sorting is made again without it, and that server isn't asked to sort until Picacho restarts.
  Cards are put in order of name here whatever the server did.
- "Who am I?" (RFC 4532, `whoami.rs`) is asked last when a directory is set up, and by a read where the answer isn't known or no user name decides it (Kerberos, a client certificate, anonymous).
  It's asked only of servers that list it, and its failure never fails the sign-in or the read.
  The answer is cleaned, cut to 300 characters and only shown.
- Changing the password (RFC 3062, `password.rs`): offered for a simple bind whose server lists the extension, over TLS or to this computer only, where the sign-in has already sent the password the same way (an SSH tunnel's end).
  Picacho signs in with the current password as typed, then sends it with the new one. `userIdentity` is never sent: the request is about the user signed in.
  A server whose root DSE can't be read then (an expired password can leave only this allowed) is asked anyway.
  If no answer comes, signing in with the new password tells whether it was changed.
  A password the server makes up is the one saved, and is shown once.
  The keychain gets the new password only after the server has it. If the keychain fails, the password stays in memory, is used, and is saved again at each sign-in; Settings says so.
  - Every other contacts source with the same sign-in gets it too, each its own keychain entry by the same rules, and Settings names the ones that couldn't be saved.
    The same sign-in (`url::same_sign_in`) is the same user, password-based, at the same server as typed: the same host name, port and protection, or its two standard ports (389 with StartTLS, 636 with TLS), or, without a host, the same domain to find it by.
    Users are compared as DNs are, ignoring case and spaces around separators. Names that merely lead to one address, and other ports of this computer (tunnels), are different servers.
- A directory only searched (nobody kept) is signed in to by a read just for "Who am I?" and whether passwords can be changed, while either isn't known or no user name decides it.
  Being out of reach or refused isn't an error then: what was known stays, and the next search says what's wrong.
- Content synchronization (RFC 4533, `sync.rs`), where the server lists the control: `refreshOnly` when contacts are read, and `refreshAndPersist` to hear of changes (below).
  - Entries are told apart by entryUUID, kept in the card's `etag`. A person keeps their contact UID when renamed.
    Someone new under a DN whose former holder is still there gets a UID from their entryUUID. All other UIDs come from the DN, as before.
  - Present and delete phases, UUID sets and cookies are applied as they come. Only a successful end with a Sync Done control makes the result count.
  - The people are saved before the cookie, so a read cut short is repeated, never skipped.
    Where they weren't built from those kept before, the old cookie is removed first.
  - The cookie is good only for the same server, address, user, way of signing in, base, scope, filter and attributes, and while everyone it describes is still kept here (someone deleted here comes back with the next read).
  - `e-syncRefreshRequired` with a cookie goes on from that cookie, once (§3.8 allows it in the refresh stage, so in `refreshOnly` too), keeping what came before it.
    Without one, or if that fails as well, everything is read again from no cookie. So it is where an entry said to be there never comes.
    `reloadHint` stays false: with it a server sends everyone again instead of naming a cookie.
  - An empty cookie counts as none, and the one sent still stands (OpenLDAP sends one when nothing changed).
  - Entries sent in answer to a cookie, ending in a delete phase and without a new cookie, aren't taken as changes: OpenLDAP answers a cookie it can't read that way, with everyone. Everything is read again from no cookie, so nobody who left stays.
  - More people than are kept, any other refusal, an answer that can't be read or a lost connection end in the paged read (RFC 2696).
    A directory with too many people is read by pages until it's seen to fit. A server that refuses from the start is asked again after 24 reads.
  - Servers without the control, Active Directory among them, are read by pages as before.
- Hearing of changes (`refreshAndPersist`, `persist.rs`, `manage/ldap_watch.rs`): on a desktop, one connection for each directory whose people are kept, for as long as inboxes are watched, by the window or the background process, with the app lock on too.
  Not on phones, where an open connection costs battery.
  - The refresh stage follows the rules above, under the lock a read holds. Its end is the Sync Info with `refreshDone`, which is TRUE when left out.
  - Then each change is applied by itself to the people as they're kept at that moment. Changes that come together (300 ms apart, for up to 2 s, 250 messages or 4 MB) are saved together, the people before the cookie.
    Anything that belongs to a phase (a present entry or set, the end of a phase) is refused there.
  - If what's kept isn't what the changes are to (someone else read the directory, or a person was deleted here), it connects again and goes on from what's kept.
  - News of the server's progress alone is saved at most once a minute.
  - After 4 minutes of silence the root DSE is asked for on the same connection, and an answer must come within 60 s. TCP keepalive isn't used: it ends at a proxy.
  - A lost connection is made again after 30 s, doubling to 15 minutes, each give or take a quarter; the wait starts afresh once a connection has lasted 5 minutes.
  - A refused sign-in isn't tried again, as that can lock an account: only after the password or settings change, a read works, or Picacho restarts.
  - Where the server refuses, gives no cookie, has more people than are kept, or breaks off 5 times in a row as it's asked, the directory is read now and then as before.
  - It stops at once, with Abandon and Unbind, when the directory is disconnected or set up differently, its password or client certificate changes, or the proxy or DNS settings do; the last ones start it again. On Windows the connection is closed without them.

Limits: 256 values of each root DSE attribute, 4096 octets of identity, 1024 of a password the server makes up, 16 KB of cookie, 100,000 entries named in one poll, 64 servers remembered for how they sort.

## Serving apps on this device (CalDAV, CardDAV)

`sync/dav_server` serves CalDAV (RFC 4791) and CardDAV (RFC 6352) over HTTP/1.1 on `127.0.0.1` and `::1` alone (hyper;
at most 32 connections, 30 s for a request's header, 4 MiB a body), off by default (`manage/dav_server.rs`).
Every request needs Basic credentials an app was given (only the password's SHA-256 is kept, in the keychain, compared in constant time;
a refusal waits 300 ms); a `Host` not naming loopback (DNS rebinding) and any request with `Origin` (a web page) are refused first;
no CORS headers are sent. `/.well-known/caldav` and `/carddav` move to `/dav/`;
`/dav/principal/` is the one principal (`current-user-principal`, `calendar-home-set` `/dav/calendars/`, `addressbook-home-set` `/dav/addressbooks/`).
PROPFIND answers depth 0 and 1 (infinity is read as 1) with `resourcetype`, `displayname`, `getetag`, `getcontenttype`, `sync-token`, CalendarServer's `getctag`, `current-user-privilege-set` (read alone for a read-only app or collection), `supported-report-set`, `supported-calendar-component-set`, Apple's `calendar-color` and `calendar-order` (where Picacho lists it), `calendar-description`/`addressbook-description` (the account's), `calendar-timezone` (a VCALENDAR with the zone's VTIMEZONE, from last year on) and RFC 7809's `calendar-timezone-id` (the calendar's zone, else this computer's), `schedule-calendar-transp`, RFC 4331's `quota-used-bytes` (the items' text and kept files;
a home's, its collections' together) and `quota-available-bytes` (free space where the store is;
0 for a read-only app), `supported-calendar-data`/`supported-address-data` (text, JSON and XML forms) and `max-resource-size`;
others are 404 in their propstat. `propname` names those a resource has (dead properties too, never `calendar-data`/`address-data`), `allprop` takes `include`.
A depth 1 PROPFIND asking `calendar-data` or `address-data` gives each item's. A PROPPATCH of `calendar-timezone` must be one VCALENDAR of one VTIMEZONE (else 403 `valid-calendar-data`), of `calendar-timezone-id` a zone the tz database knows (403 `valid-timezone`);
both are then kept as the app's. REPORT answers `calendar-multiget`/`addressbook-multiget` (at most 2,000 hrefs, absolute or not;
those not there 404), `calendar-query` (RFC 4791 §9.7: nested `comp-filter`, `prop-filter` and `param-filter`, `is-not-defined`, `text-match` by `i;ascii-casemap`, `i;unicode-casemap` or `i;octet`, `negate-condition`, CalendarServer's `test="anyof"`;
`time-range` by §9.9's tables for events, tasks, notes, free/busy and alarms' triggers, over each repeat, a repeat changed on its own matched as itself and those after a THISANDFUTURE change taking its times;
a rule no expander here reads isn't left out; floating times and dates, and repeats counted by them or by a zone the item defines, are read in the query's `timezone` (a VTIMEZONE, at most 64 KiB;
else 403 `valid-calendar-data`) or `timezone-id` (RFC 7809; one not known, or both given, 403 `valid-timezone`), else the calendar's `calendar-timezone`, else this device's, as `free-busy-query` reads them by the calendar's) and `addressbook-query` (RFC 6352 §10.5: `prop-filter`, `param-filter`, `text-match` with `match-type`, `test` anyof or allof, vCard groups ignored;
`limit` answered with the first that many and a 507 `number-of-matches-within-limits` response for the collection), each only in its own kind of collection;
a filter not read is 403 `valid-filter`/`supported-filter` (at most 256 elements, components 8 deep, 1 KiB a text), a collation not offered 403 `supported-collation`.
`sync-collection` (RFC 6578: removed items as 404 responses; a token not known, or older than what's kept, is 403 `valid-sync-token`, and the app reads the collection again) keeps to `limit`: the changes in name order, cut short with a 507 response and a token (`urn:picacho:part:`, at most 2 KiB) that goes on past the last name given;
the last part gives the token taken when the first began, so what changed in between is given again next time, never missed.
OPTIONS says `Allow` with MKCALENDAR, MKCOL, PROPPATCH, COPY, MOVE, LOCK, UNLOCK, BIND, UNBIND, REBIND, ACL and POST, and `DAV: 1, 2, 3, access-control, calendar-access, addressbook, extended-mkcol, bind, calendar-managed-attachments, resource-sharing, calendarserver-sharing, oc-resource-sharing`.
`free-busy-query` (RFC 4791 §7.10) answers a calendar's VFREEBUSY for its `time-range` (one with no end, or longer, for a year from its start): BUSY, BUSY-TENTATIVE (tentative events) and BUSY-UNAVAILABLE periods, each kind's merged, from each repeat of its events but transparent and cancelled ones, and its VFREEBUSY components' periods but FREE ones;
at most 10,000 times read. Items are given as jCal, xCal, jCard or xCard (`sync/jcal.rs`) where GET's `Accept` prefers them (q-values, the most specific range;
text otherwise, `Vary: Accept`) and where a REPORT's or PROPFIND's `calendar-data`/`address-data` names that `content-type` (another type or version: 403 `supported-calendar-data`/`supported-address-data`);
a PUT in those forms (`Content-Type`) is kept as text (unreadable: 400 `valid-calendar-data`/`valid-address-data`;
another kind's form: 415). A card asked for as vCard text in a version (`text/vcard; version=3.0` in `Accept`, `address-data`'s `version`) is given in it (`carddav::to_vcard3`, `to_vcard4`;
4.0's own properties as `X-` ones in 3.0, an empty N added); jCard and xCard are 4.0.
Every form has the item's ETag. `Prefer` (RFC 8144, every header sent; `Brief: t` as `return=minimal`): `return=minimal` leaves 404 propstats out of PROPFIND and REPORT answers and answers a PROPPATCH that changed everything 200 with no body;
`depth-noroot` leaves the collection out of a depth 1 PROPFIND; `return=representation` answers a PUT 200/201 with the item as kept, in `Accept`'s form, else the PUT's, with `Content-Location`;
each said in `Preference-Applied`, with `Vary: Brief, Prefer`. Discovery's PROPFIND at `/` and `/.well-known/…` is answered there (other methods move to `/dav/`).
GET/HEAD, PUT (`If-Match`, `If-None-Match: *`, 412 where the version differs; 415 for an item not of the collection's kind;
403 for a UID already under another name) and DELETE (`If-Match`). MKCALENDAR and extended MKCOL (RFC 5689, saying `calendar` or `addressbook`) make a collection at the segment the app asks (letters, digits, `._-@+~`, at most 128;
405 where one is there): an address book where new contacts go, a calendar taking VEVENT where new events go, one of VTODO alone as a task list in the first source keeping lists (else a calendar), one of VJOURNAL alone as a notebook beside the one new notes go to;
served at once at that segment (`aliases`), and seen by the app that made it. Read-only apps make nothing.
Deleting collections is 403: they're deleted in Picacho or at their accounts.

The server's writes beyond PUT and DELETE (`sync/dav_server/props.rs`, `moves.rs`, `locks.rs`, `acl.rs`, `post.rs`): PROPPATCH (RFC 4918 §9.2) renames a collection (`displayname`) and recolors a calendar, a task list or a notebook (Apple's `calendar-color`, `#RRGGBB`) at its account: a CalDAV calendar or notebook by PROPPATCH there, a notebook on this computer as Picacho keeps it;
where the account keeps no colour (Google's, Microsoft's and Exchange's task lists, Pinal's and Proton Drive's notebooks) it's kept on this device as the collection's `calendar-color` and served in place of the account's;
the live properties the server works out are 403 `cannot-modify-protected-property`;
any other property is kept as given (a dead property, XML rewritten with each element declaring its namespace, at most 16 KiB and 16 deep each, 64 a resource, 1 MiB a collection, `dav_server_props@<collection>`, by item UID), given back by PROPFIND and `allprop`, and wins over what's worked out where it may be set (`calendar-order`);
all or nothing, the rest 424. COPY and MOVE (§9.8, §9.9) take items within a collection or to another of their kind (collections are 403), `Overwrite: F` over an item there is 412, a `Destination` on another host 502;
dead properties and kept files go along (a copy's files are kept again under new ids);
a copy into the same account gets a UID of its own, as Move Calendars and Contacts' do;
a move within one account is the account's own where it has one, so the item stays whole (its properties, attachments, scheduling state): MOVE, or REBIND where the server binds, on a CalDAV server for events, open tasks and notes on its notebooks (a note changed or deleted here meanwhile keeps that change, written to its new place with the next sync), and on a CardDAV server for cards;
Proton Calendar's own move for its events; elsewhere (JMAP, Google, Microsoft, Exchange, done tasks, notebooks on this computer and in Proton Drive, an item with a change still waiting to go out) it's taken out, then written in the other collection, and put back where that fails;
between accounts it's written there first, then removed. BIND, UNBIND and REBIND (RFC 5842) put an item into another collection of its kind under a second name (`dav_server_bindings`, at most 5,000): reads and writes by either name are the item where its account keeps it;
its own name taken away hides it there while bound elsewhere, and it's removed with its last binding;
`resource-id` and `parent-set` say what and where it is. Picacho's own views show it where its account keeps it.
LOCK and UNLOCK (§9.10, §9.11) take exclusive and shared write locks, depth 0 or infinity, on items, collections and names not taken yet (held, not made), kept in the store (`dav_server_locks`, every change written, those past their time let go as it's read) so they hold across restarts and whichever process serves next (at most 1,000, 100 an app;
`Timeout` up to an hour, 10 minutes unsaid; `owner` up to 1 KiB); `lockdiscovery` and `supportedlock` say them.
Every change must satisfy the `If` header (§10.4: lists, resource tags, `Not`, ETags;
at most 8 KiB and 64 conditions; else 412, 400 unread) and submit, as the app holding it, the token of every lock on what it changes (a collection's own locks guard adding and removing its members), else 423 `lock-token-submitted`.
ACL (RFC 3744), draft-pot resource sharing, and Apple CalendarServer's and Nextcloud's sharing: each app is a principal at `/dav/principals/<user>/` (`principal-property-search`, `principal-search-property-set`, `principal-match`, `acl-principal-prop-set`), Picacho's user (`/dav/principals/picacho-owner/`) owns every collection;
a collection's `acl` has the owner and the app asking (protected) and the other apps that see it;
`invite`, `share-access`, `supported-privilege-set`, `current-user-privilege-set` (with `write-acl` and `share` when allowed).
Off until **Let apps share with each other** (`app_sharing`); then an app that may change a collection may set the other apps' access by ACL (the whole list: grant only, no invert, `read` or `read`+`write`, never write for a read-only app) or by POSTing a share (those named): draft-pot's `share-resource` (`no-access` takes it away), CalendarServer's `CS:share` or Nextcloud's `OC:share` (`set` with `read-write`, else reading;
`remove`), principals by their URL or as Nextcloud names them (`principal:principals/<user>`);
each dialect's `invite` lists them (`CS:invite`, `OC:invite`, with `CS:allowed-sharing-modes`), kept as each app's `collections`, `withheld` and `read_only_in`;
choosing an app's collections in Settings clears the last two. Without sharing no other app is named.
POST: `add-member` (RFC 5995) as a PUT the server names; the schedule outbox (`/dav/outbox/`, RFC 6638 §5) answers a VFREEBUSY REQUEST whose ORGANIZER is one of the accounts' addresses (`calendar-user-address-set`), for at most 64 attendees and a year, each with `schedule-response`: your own busy time from the calendars the app sees, with your working hours (RFC 7953, Picacho's `calendar_availability`, served as the inbox's `calendar-availability`) making the time outside them BUSY-UNAVAILABLE, others' as the calendar account says (`Backend::free_busy`), unknown ones 3.7;
refused to an app seeing no calendar. The inbox (`/dav/inbox/`) is always empty: invitations arrive in Picacho's mail.
What apps write is scheduled (RFC 6638, `sync/dav_server/schedule.rs`; `DAV: calendar-auto-schedule`) for apps that may write: a calendar item whose ORGANIZER is one of your addresses sends REQUESTs to its attendees when new, to those whose part changed (each one's part is the components naming them, repeats they're left out of as EXDATEs;
answers, stamps and alarms aren't a change) and to those with `SCHEDULE-FORCE-SEND=REQUEST`, and CANCELs to attendees taken off and, when it's deleted, to all, and to one taken off a repeat (an override not naming them, or the repeat left out) for that repeat alone, without a new REQUEST;
one where you're an attendee sends the organizer a REPLY when your PARTSTAT changes (or `SCHEDULE-FORCE-SEND=REPLY`), and a declining one when deleted unless `Schedule-Reply: F`.
`SCHEDULE-AGENT` other than SERVER leaves it to the app. An attendee's copy may change only as RFC 6638 §3.2.2.1 allows (else 403 `allowed-attendee-scheduling-object-change`): their own ATTENDEE, delegates they add, alarms, TRANSP, a task's PERCENT-COMPLETE and COMPLETED, stamps, SEQUENCE and `X-` properties, repeats left out (EXDATEs added, an override taken away only with its EXDATE) and overrides of their own at the master's time.
The phone's own apps (`android_bridge`, `ios_bridge`) are scheduled the same way (`schedule::write_scheduled`, `remove_scheduled`), without that check: their rows are merged onto the kept item.
A binding taken away tells no one while the item is bound elsewhere. The messages are the item's components (VALARMs and SCHEDULE-* parameters left out, DTSTAMP now, its VTIMEZONEs) and go by iMIP from the account with that address (`dav_deliver`: Picacho's `imip` message, recipient rules checked as invitations are, each recipient sent apart);
more than 100 recipients is 403 `max-attendees-per-instance`. The copy kept has `SCHEDULE-STATUS` (1.1 sent, 5.1 failed, 3.7 not an address) on the attendees told or the organizer answered (written as 1.1 first, again only where one failed);
what the app gives of it and of `SCHEDULE-FORCE-SEND` isn't kept. Items with an ORGANIZER have a `Schedule-Tag` (header and `schedule-tag`): a hash of the components with PARTSTAT, RSVP, SCHEDULE-* parameters, stamps and alarms left out;
`If-Schedule-Tag-Match` holds a PUT or DELETE (else 412). Managed attachments (RFC 8607) on calendar items, events, tasks and notes alike: `action=attachment-add`, `-update` and `-remove` with `managed-id` and `rid` (`M` the master;
a repeat not changed alone is made an override from the master; at most 64), `Cal-Managed-ID` answered;
files kept in the store (`dav_server_attachments`, each file `dav_server_attachment:<id>`;
at most 20 an item, `MAX_BODY` a file, 1,000 files and 256 MiB in all), served at `/dav/attachments/<id>/<file>` to apps seeing the collection (as `attachment`, `nosniff`), forgotten when no item of the collection names them (removed, rewritten without them).

What's served is every source's calendars (taking VEVENT, and VTODO where they do), task lists (VTODO), notebooks (VJOURNAL) and address books, each served only once chosen, as Picacho keeps them: events as `ical::to_store`/`to_store_all` write them, tasks as `task_to_store` (the open ones and those in the Completed history), notes as `journal_text` at their last change, cards as `write_vcard`, each item's DTSTAMP set to its LAST-MODIFIED (else a fixed time) so its text and ETag stay the same however often it's read.
A collection's id is a hash of what it is; an item's name is the one its app gave it (`dav_server_names`, by UID), else a hash of its UID;
its ETag is a hash of its text; a sync token counts the steps of a log kept in the store per collection (`dav_server_sync:<id>`: the names and ETags last seen, which names changed at each step, the oldest past 20,000 forgotten), so tokens hold across restarts and between the window and the background process.
Writes go as the window's do: events through `import_events` (with their changed occurrences), tasks through `import_tasks`, notes through `put_note_entry` (every property kept), cards through `save_contact_in`;
removals through `delete_event`, `delete_task`, `delete_user_note`, `delete_contact`.
A task in the Completed history is changed where it is (`import_tasks_reviving`: opened again where the change says it's to do) and removed with `delete_done_task` (from its account too).
An account's refusal is the app's 400 (or 412), a failure 500.

What an app writes that its item's account can't keep is kept aside on this device (`manage/dav_overlay.rs`): Google, Microsoft, JMAP and Proton Calendar keep their own formats, which drop an app's `X-` properties, extra alarms, categories, coordinates and the like.
Each item an app writes keeps the properties of its main component (the series, not one occurrence) but those saying what it is and when (UID, the times, the rule and its exceptions, ORGANIZER, ATTENDEE, STATUS, COMPLETED, stamps and SEQUENCE), each sub-component whole, at most 64 KiB an item, 5,000 items a collection, with the item's ETag as it read right after the write (`dav_server_overlay@<collection>`, a row an item).
What's served is the account's copy with the overlay's properties of names it lacks added at its main component's end;
once the item reads otherwise than right after the write (the account's copy is back), names it holds leave the overlay for good, so the account wins for what it keeps and a later change there isn't undone.
Writing the item again replaces its overlay; removing it removes it. The phone's own apps (`android_bridge`) read and write through the same layer.
Overlays aren't synced or backed up.

What real apps ask is recorded and replayed: `scripts/dav/record.py` sits between an app and the ignored test `serve_for_recording_an_app`, `scripts/dav/fixture.py` makes the recording a fixture (`tests/fixtures/dav/`), and `recorded_apps_get_the_answers_they_got` asks it all again of the protocol's repository in memory, each request getting the status the app got (ETags and sync tokens mapped as they're learned).
Recorded so far: DAVx⁵ 4.5.22 (discovery, a full sync, a contact changed, an event made and deleted).

## Proton Contacts

A Proton account signed in without Bridge reads and writes Proton Contacts with its own session and keys (`sync/proton/pim.rs`): each contact's parts are read and verified, put together as one vCard, and written as a signed card (in the clear: `FN`, `UID`, `EMAIL`, pinned keys `KEY`, and the sending preferences `X-PM-ENCRYPT`, `X-PM-ENCRYPT-UNTRUSTED`, `X-PM-SIGN`, `X-PM-SCHEME`, `X-PM-MIMETYPE`) and an encrypted and signed one (the rest), as Proton's apps split them.

- Sending preferences (the contact editor's **Encryption through Proton**, `sync/proton/contact_pgp.rs`, `manage/proton_contacts.rs`): set for each address, or all at once (**Settings for**, where the contact has several;
  all at once reaches addresses added in the editor too, while an address left alone keeps its lines), each address in a vCard group of its own (`itemN.EMAIL`, a new group where an address had none;
  groups matched without regard to case). **Encrypt mail to them** writes `X-PM-ENCRYPT` and `X-PM-ENCRYPT-UNTRUSTED` (Proton reads the first for keys pinned to the contact, the second for keys it finds itself), **Sign** `X-PM-SIGN`, **Format** `X-PM-SCHEME` (`pgp-mime` or `pgp-inline`), **Send as** `X-PM-MIMETYPE` (`text/plain` or `text/html`);
  **Proton's default** takes the line off. Turning encryption on pins, for each such address without a pinned key, the usable public key Picacho keeps for it (`KEY;PREF=1:data:application/pgp-keys;base64,…`, at most 64 KiB, one an address;
  never one of the account's own keys, nor a v6 key, which Proton pins only where the account says it takes them).
  Keys Proton finds itself (its own users', WKD's) aren't pinned: `X-PM-ENCRYPT-UNTRUSTED` encrypts to them.
  Proton reads these from the signed card alone, and so does mail Picacho sends through Proton (`smtp::prefs::resolve`).
  A card whose settings weren't touched in the editor is saved as it was.
- Contact groups (Proton's labels of `Type` 2, `GET /core/v4/labels?Type=2`, at most 1,000) are group cards (`proton-group:<label id>`), their members the contacts with an address in the group (every contact address read, `GET /contacts/v4/contacts/emails`, 1,000 a page, at most 100 pages).
  Saving a group renames (`PUT /core/v4/labels/{id}`, its colour kept) or makes the label (`POST /core/v4/labels`, a colour from Proton's palette, a name not already a group's, at most 100 characters) and puts every address of each member in it (`PUT /contacts/v4/contacts/emails/label`) and those of contacts no longer in it out (`…/unlabel`), 100 a request;
  a member must be one of the account's Proton contacts. Deleting a group deletes the label;
  its contacts stay. A person's card can't become a group.

## Proton Calendar

A Proton account signed in without Bridge reads and writes Proton Calendar with its own session and keys (`sync/proton/calendar.rs`, through `manage/calendar.rs`). Every calendar path goes to Proton Calendar's API host, `https://calendar.proton.me/api`, as Proton's Calendar web app calls it; contacts and mail stay on the account's API host.

- Calendars: listed as the account's member of each (`GET /calendar/v1`); one is writable where it's personal (`Type` 0) and the member may write (`Permissions` & 16).
  **New calendar** makes one for the primary address (`POST /calendar/v1`), then gives it a key (`POST /calendar/v1/{id}/keys`): a new key locked with a random passphrase, the passphrase encrypted to and signed with the address's key (`KeyPacket` and `DataPacket` apart, as Proton's `setupCalendarKey` sends them).
  A calendar whose key can't be set up is deleted again. **Rename** changes the member's own name and colour (`PUT …/members/{memberID}`);
  colours are Proton's palette, the nearest one taken. **Delete** deletes a calendar the account owns or subscribes to (`DELETE /calendar/v1/{id}`), and leaves holidays (`…/managed`) and calendars shared with it (`DELETE …/members/{memberID}`), as Proton's settings do;
  Proton may ask for the password to leave one, and says so.
- Events are kept as Proton's apps split them (`getVeventParts`): UID, times, rule, EXDATE, ORGANIZER and SEQUENCE signed in the clear;
  summary, description, location and every property no part names encrypted with the event's session key and signed;
  STATUS, TRANSP and EXDATE in the calendar's signed part; guests in their own encrypted part.
  Picacho's own lines (`X-PICACHO-…`) stay home. Reminders are the member's (`Notifications`, ten at most;
  none written means the calendar's defaults). New events get Proton's UIDs (21 random bytes, unpadded base64url, `@proton.me`) and every object written carries Proton's PRODID form with Picacho's client ID and version.
- Saving changes an event in place (`{"ID", "Event"}` in `PUT …/events/sync`, with the session key it already has), so its guests' copies stay linked;
  a new event gets a new session key wrapped to the calendar key. Moving an event to another of the account's Proton calendars makes it there linked to what it was (`SourceCalendarID`, `UID`, `SharedEventID`, its session key wrapped to the new calendar's key) and deletes the old one as moved (`DeletionReason` 1), as Proton's apps move events.
  Changed occurrences are events of their own; those no longer changed are deleted.
- Guests: each is listed with Proton's token (`X-PM-TOKEN`, the SHA-1 of the UID and their canonical address from `GET /core/v4/addresses/canonical`) and only the parameters Proton keeps (CN, ROLE, RSVP);
  their answers go apart in the clear (`Attendees`: token, status, and any note they left, echoed).
  An event with guests is organized by the calendar's address. Guests added who are Proton users (keys at `GET /core/v4/keys/all?InternalOnly=1`, as for mail to them;
  Key Transparency isn't checked, as it isn't for mail) get the event in their calendar at once: `AddedProtonAttendees`, the session key wrapped to their address key.
  Guests taken off are named in `RemovedAttendeeAddresses`. Proton's servers send no invitations: Picacho emails them (iMIP) from the calendar's address, as Proton's apps do.
  Read back, each guest's answer is their token's status at Proton.
- Answering an invitation in a Proton calendar records the answer at Proton, as Proton's apps do: the event's session key is moved to the calendar key if it's still wrapped to the address's (`…/upgrade`), the guest's status is set (`…/attendees/{id}`), and their reminders are kept, set to the calendar's defaults or taken off (Proton's alarm policy);
  a series' changed occurrences whose answer now disagrees are asked again. Between Proton users (`IsProtonProtonInvite`) the calendar is answered first and the reply mail carries `X-PM-PROTON-REPLY;VALUE=BOOLEAN:TRUE`;
  otherwise the mail goes first. A reply marked so, to an event in a Proton calendar, is already recorded at Proton: the calendar is read again rather than written over.
- An answer to one repeat that isn't an event of its own at Proton (the organizer changed nothing of it) splits it off in the guest's copy (`calendar/split.rs`): that repeat is made a single edit in their calendar (a create with `IsOrganizer` 0, `RECURRENCE-ID` the repeat's start, the series' details and guests with their tokens, the guest's answer in `Attendees`, no reminders when declined and the calendar's otherwise, a new session key wrapped to the calendar key), as Proton's apps make one when an invitation changes one repeat.
  The series keeps its answer. Proton doesn't pass this answer on, so the reply mail isn't marked as between Proton users and goes first.
  A single edit is told by the event's `RecurrenceID`, else its clear signed part's `RECURRENCE-ID`.
- Sharing (Settings → Calendar → **Share**, the account's own calendars: `Owner` the member's address and `Type` 0): who it's shared with are its members (`GET …/members/all`, the account's own left out) and its invitations not accepted (`GET …/invitations`), at most 200 of each read.
  Someone new is invited by address (`POST …/members`): they must be a Proton user (`GET /core/v4/keys/all?InternalOnly=1`, a key that encrypts and verifies), not one of the account's addresses (compared canonically), and the members and waiting invitations stay at 49 or fewer;
  the calendar's passphrase session key (opened with `calendar::keys::unlock_with`, its signature verified) is wrapped to their key and signed with the owner's address key under the critical context `calendar.sharing.invite`, as Proton's `setupInvitation` does.
  Access is Proton's presets alone: see everything (96) or also change events (112), changed with `PUT …/members/{id}/permission` or `PUT …/invitations/{id}`;
  free/busy alone isn't offered. Stopping deletes the member (Proton may ask for the password first) or the invitation;
  a declined invitation asked again is deleted and sent anew. Taking someone off doesn't change the calendar's key: what they read stays readable to them, as in Proton's apps.
- Calendars shared with the account (Settings → Calendar → **Calendars shared with you**, read when the page opens, for each calendar source that's a Proton account): its waiting invitations (`GET /calendar/v1/invitations`, status 0 and not expired, at most 200), each with the calendar's name, who shares it and the address it's shared with, one line each.
  **Decline** is `PUT …/invitations/{addressID}/reject`. **Accept** opens the passphrase with the invited address's keys and checks the sharer's signature (over the passphrase's session key in the critical context `calendar.sharing.invite`, else over the passphrase as older apps signed it) against the keys pinned in the sharer's Proton contact (`mobile::contacts::send_prefs`);
  where it doesn't verify the invitation isn't taken, and where no key is pinned the person is told it couldn't be checked.
  The passphrase is then signed with the address's key and sent (`PUT …/invitations/{addressID}/accept`, `sharing::accept_payload`), and the calendars are read again.
- Public links (Settings → Calendar → **Links**, the account's own calendars): listed (`GET …/urls`, at most 200) with their addresses rebuilt from the cache key encrypted to the member address's keys and, for every event, the key that opens the passphrase (`links::rebuild`), and their labels decrypted (at most 500 characters, a label that can't be read is shown as none);
  made (`POST …/urls`, `links::NewLink`: busy times alone, or every event with `PassphraseKey`, a label encrypted to the same keys, at most five a calendar), labelled again (`PUT …/urls/{id}` with the new `EncryptedPurpose`, or null) and deleted (`DELETE …/urls/{id}`, the address stops working).
  Addresses are secrets: shown and copied, never logged.
- Free/busy (the event editor's guests, Find a Time): each guest's busy times are asked of Proton Calendar (`GET /calendar/v1/{email}/busy-schedule`, the address percent-encoded, `Timezone` UTC, all four `Type`s, pages of 100 while `More`, at most 20 pages a type, a year a request, 100 people), clipped to the range and merged, at most 5,000 periods a person.
  Someone whose busy time Proton won't show (`IsDataAccessible` false, or not a Proton user) is left out, so their time reads as unknown rather than free;
  Proton out of reach, or the session over, fails the request.
- Proton Meet (the event editor's **Add a Proton Meet link**, for an event of a writable Proton calendar organized here, the whole series;
  `sync/proton/meet.rs` over the library's `meet::MeetClient`, on the account's session as Drive's client is): saving makes a scheduled meeting (`POST /meet/v1/meetings` on the account's API host: its name the event's title, at most 255 characters, encrypted with the meeting's key;
  a new 12-character password, never sent; its session key under a key derived from it;
  an SRP verifier; the password escrowed to the user key under `pw.link.meet.proton`;
  `AddressID` the calendar's address; the event's start, end and zone, no rule;
  `ProtonCalendar` 1), then the event carries it as Proton's apps write it: `X-PM-CONFERENCE-ID;X-PM-PROVIDER=2:<link name>` (signed in the clear), `X-PM-CONFERENCE-URL;X-PM-HOST="<calendar address>":<link>` (encrypted) and, at the end of its notes, Proton's block (`SEPARATOR_PROTON_EVENTS`, `Join Proton Meet: <link>`, the separator again), which the editor keeps out of the notes field and writes back.
  A meeting is read only from a link on `https://meet.proton.me/join/id-<link name>#pwd-<password>` whose link name is the conference ID.
  When a new event, or one whose title changed, has one, its write carries `VideoConferencingData.MeetEncryptedTitle` (the title under the meeting's metadata key, after the meeting is opened from its link: `attach_existing`), and Proton renames the meeting;
  where the meeting can't be opened, the event is saved without it. Taking the link off leaves the meeting, as Proton's apps do.
  The link is a secret (whoever has it joins): it's kept as the event's other details, never logged, and left out of `ProtonMeet`'s debug output.
  Join Meeting names it **Join Proton Meet**.
- A guest's copy (`IsOrganizer` 0) changes only their reminders; the rest is the organizer's, and is shown as Proton has it.
- Proton Calendar's public links (`https://calendar.proton.me/api/calendar/v1/url/…/calendar.ics`) are subscribed to as feeds, named for Proton Calendar; a booking page (`https://calendar.proton.me/bookings#…`) is refused with a word on what it is.
- Booking pages (Settings → Calendar → Booking links, `sync/proton/booking.rs`): listed (`GET /calendar/v1/booking`;
  the pages are read from whichever array of the answer holds objects with a `BookingUID`), made (`POST /calendar/v1/booking`) and deleted (`DELETE /calendar/v1/booking/{BookingUID}`, percent-encoded).
  A page's secret is opened with the calendar address's keys, its `bookings.secret.<calendarID>` signature required, and kept only where it derives the page's UID;
  otherwise the page is listed without a link. Its title is decrypted from `EncryptedContent` with the password derived from the secret and `BookingKeySalt`.
  A page made here is the library's `page_fields` (new secret and salt, content with `withProtonMeetLink` as chosen, each slot signed), in the calendar chosen of the account's own writable ones (the first where none is), with its description and place, the `MinimumNoticeMode` chosen (0 none, 1 two hours, 3 not the same day, 2 two days;
  two hours by default) and as `ConflictCalendarIDs` that calendar and those chosen of the account's (at most 25, each once);
  its slots are a week of the working hours from tomorrow, each the length chosen, `RRule` `FREQ=WEEKLY`, at most 200.
  A page is changed with `PUT /calendar/v1/booking/{BookingUID}` (percent-encoded): its secret opened and verified as above and its salt and calendar kept, `page_fields` is signed again with the new content (title, description, place, Meet flag), notice and busy calendars, and its slots (made again from the working hours where its length changed, else its own as listed, signed again).
  A page whose secret can't be opened isn't changed here. With `withProtonMeetLink` true, Proton makes a Proton Meet link for each booking as it's confirmed.
  Listed, a page's description, place, notice, busy calendars and Meet flag are read with its title.
  Links are written with the secret in base64url with padding, as `createBookingLink` writes them.

Reference values, taken from Proton's web client (`ProtonMail/WebClients`, checked against commit 27722b4 of 2026-11-26) and kept in `sync/proton/spec.rs`:

| Value | Picacho uses | Source |
|---|---|---|
| `PROP_INTERNAL_INVITE_FLAG` | `IsProtonProtonInvite`, the event's IntBool | `packages/shared/lib/interfaces/calendar/Event.ts` |
| `PROP_ADDED_INTERNAL_ATTENDEES` | `AddedProtonAttendees`: `[{Email, AddressKeyPacket}]` in create and update payloads | `interfaces/calendar/Api.ts`, `calendar/formatData.ts` |
| `ICAL_INTERNAL_REPLY_PROP` | `X-PM-PROTON-REPLY;VALUE=BOOLEAN:TRUE` | `applications/calendar/…/eventActions/inviteActions.ts` |
| `BOOKING_CONFERENCE_FLAG_KEY` | `withProtonMeetLink` (booking content JSON) | `packages/calendar/bookings/crypto/bookingEncryptionHelpers.ts` |
| `CALENDAR_UID_DOMAIN` | `proton.me`: `<28 characters>@proton.me` | `calendar/helper.ts` |
| `CALENDAR_PUBLIC_LINK_BASE_URL` | `https://calendar.proton.me/api` | `calendar/sharing/shareUrl/shareUrl.ts` |
| `BOOKING_PAGE_BASE_URL` | `https://calendar.proton.me`, links `…/bookings#<secret>` | `packages/calendar/bookings/store/bookingsOrigin.ts` |
| `ICAL_PRODID` | `-//Proton AG//<clientID> <version>//EN` | `calendar/vcalConfig.ts` |
| `API_BASE_URL` (calendar paths) | `https://calendar.proton.me/api` | `packages/pack/lib/config.ts` |
| `MEET_APP_BASE_URL` | `https://meet.proton.me`, links `…/join/id-<link name>#pwd-<password>` | `getAppHref(…, APPS.PROTONMEET)`, `packages/meet/utils/getMeetingLink.ts` |
| `MEET_INFO_METADATA_KEY` | `aeskey.link.meet.proton` | `packages/meet/utils/cryptoUtils.ts` |
| `MEET_AAD_METADATA`, `MEET_AAD_DISPLAY_NAME` | `metadata.meet.proton`, `displayname.meet.proton` | `packages/meet/utils/cryptoUtils.ts` |
| `MEET_CTX_PASSWORD` | `pw.link.meet.proton` | `packages/meet/utils/cryptoUtils.ts` |
| `PROP_HOSTED_CALENDAR_FLAG` | `ProtonCalendar` | `packages/meet/hooks/useSaveMeeting.ts` |
| Proton Meet's provider | `X-PM-PROVIDER=2` | `VIDEO_CONFERENCE_PROVIDER.PROTON_MEET`, `packages/shared/lib/interfaces/calendar/Api.ts` |
| `SEPARATOR_PROTON_EVENTS` | `~-~-~-~-~-~-~%~!~…~!~-~-~-~-~-~-~` (written whole in `spec.rs`) | `packages/calendar-video-conferencing/videoConferencing/constants.ts` |

Checked against `ProtonMail/WebClients` at da73b7a (2026-12-10) for the Meet values. No value differs from the source. What the source adds:

- The UID's 28 characters are 21 random bytes in unpadded base64url (`generateProtonCalendarUID`); Picacho makes them the same way.
- The booking origin isn't a constant in the source: it's the Calendar app's origin (`getAppHref('/bookings', APPS.PROTONCALENDAR)`), `https://calendar.proton.me` in production, and a signed-in user's links may be `/u/<n>/bookings`, which Picacho recognizes too. The secret after `#` is base64url *with* padding (`createBookingLink`).
- The public link base is written whole in the source, `https://calendar.proton.me/api/calendar/v1/url/<id>/calendar.ics?CacheKey=…[&PassphraseKey=…]`, whatever app makes the link.
- `API_URL` is `/api` relative to each app's origin unless the build sets another (`packages/pack/lib/config.ts`).
- The client ID in the PRODID is the app's (`getClientID`): `web-calendar` on the web, its desktop builds' own on Windows, macOS and Linux. Picacho's is the `<platform>-<product>` of its `x-pm-appversion`, with its version.
- Proton's web app makes a calendar event's meeting without a schedule; the library (and so Picacho) gives it the event's start, end and zone, which Proton keeps for the meeting. The web app sends `MeetEncryptedTitle` only after the title changes; Picacho also sends it for a new event, its name then the same.
- `withProtonMeetLink` is one of the four alphabetically sorted keys of a booking page's encrypted content (`description`, `location`, `summary`, `withProtonMeetLink`); `spec::BOOKING_CONFERENCE_FLAG_KEY` writes it as the page's **Add a Proton Meet link** says.

## Booking pages (Cal.com, Nextcloud Appointments)

`sync/booking.rs` asks each service with the person's own credentials, over `trust::http_client` (the proxy and certificate settings of their own servers), without following redirects (the credentials stay with the server they're for). HTTPS only, except on this computer; answers are read up to 8 MB and 200 pages; page ids in paths are letters, digits, `-` and `_` only.

- Cal.com (API v2, `cal-api-version: 2024-06-14`, `Authorization: Bearer <API key>`;
  `https://api.cal.com` unless a self-hosted API is given): `GET /v2/me` for the user name, `GET /v2/event-types` to list (`data` an array, or grouped under `data.eventTypeGroups[].eventTypes`), `POST /v2/event-types` (`title`, a `slug` made from it, `lengthInMinutes`, and `description` and an `address` location where given), `PATCH /v2/event-types/{id}` with `hidden` to hide or show, `DELETE /v2/event-types/{id}`.
  A page's address is `<site>/<user name>/<slug>`, the site `https://cal.com` unless given.
- Nextcloud Appointments (the Calendar app's `index.php/apps/calendar/v1/appointment_configs`, Basic sign-in with an app password, `OCS-APIRequest: true` so Nextcloud takes it without a browser's CSRF token): `GET` to list (`data[]`: `id`, `token`, `name`, `length` in seconds), `POST` to make one (`visibility` `PRIVATE`, the calendar chosen or `personal` as `targetCalendarUri` and its only free/busy calendar, `length` and `increment` the length chosen, and `availability`: `timezoneId` and each weekday's working hours as times on the week of 1 January 2024 in that zone), `DELETE …/{id}`.
  A page's address is `<server>/index.php/apps/calendar/appointment/<token>`.
- CalDAV servers and Pinal accounts have no booking pages: links made elsewhere are kept by hand (http or https, one line, at most 2048 characters).

## Meeting polls

`manage/meeting_polls.rs` sends a poll as an ordinary message from the account chosen (`Backend::send`, so recipient rules, signatures and the Sent copy apply), its subject ending in `(#id)` (six letters and digits without look-alikes).
Answers are read from mail already downloaded, never asked of a server: messages of that account dated from ten minutes before the poll whose subject has the token, from one of the people asked, not in Sent or Drafts, not from the account's own addresses, and not automatic (`follow_up::automatic`).
A reply's plain text, or its HTML's text without the quoted message, is read up to 20,000 characters;
lines starting `>` or `|` are skipped, and a time's first answer counts. Each person's newest reply wins.
A settled poll's invitation is an ordinary event saved to the calendar new events go to and invited as the event editor invites (`send_invitations`), or with no calendar here an iMIP REQUEST by mail alone.
Every change to the polls is one transaction under the database's write lock (`Store::update_preference`), and a settled poll is claimed there (`Scheduling`) before its invitation goes, so the window and the background monitor never both send it;
a claim older than ten minutes is left for the person to pick.

Polls also go out as a VPOLL (draft-ietf-calext-vpoll-07, `sync/ical/vpoll.rs`): `poll.ics` beside the text, METHOD:REQUEST, POLL-MODE BASIC, POLL-COMPLETION CLIENT, a VEVENT for each time with POLL-ITEM-ID its number (1 up), a PARTICIPANT (PARTICIPANT-TYPE VOTER, EXPECT-REPLY) for each person asked, the owner as ORGANIZER and a PARTICIPANT of type OWNER, UID `picacho-poll-<id>-<created>`.
A reply with no ballot in its text but a calendar part (as the reader judges it) is read for a REFRESH from one of the people asked (claimed under the write lock by its Message-ID, `Poll::refreshed`, at most 200, then answered with the poll's REQUEST to them alone), or a VPOLL REPLY of that UID (the ballot noted `by_calendar`;
once the poll is scheduled, those voters are sent a REQUEST with STATUS CONFIRMED, SEQUENCE 1 and POLL-WINNER, `Poll::vpoll_decided`, whose failure doesn't undo the scheduling): the votes of the PARTICIPANT whose CALENDAR-ADDRESS is the sender alone count, RESPONSE 0–39 no, 40–79 maybe, 80–100 yes (§5.4.7).

VPOLLs others send are read from any iCalendar object (`Calendar::polls`; at most 4 polls, 50 choices, 500 voters and 50 votes each;
PARTICIPANT, and earlier drafts' VVOTER with VOTER, both read; choices are never events of the calendar).
The reader's card votes with a REPLY (`Backend::vote_in_poll`): to the poll's ORGANIZER (else its OWNER participant), from the account's address the poll asks (else its own), through `imip` and `send_raw` like invitation answers, a VOTE for each choice, a RESPONSE sent before kept where its answer is the same;
refused once the poll is CANCELLED, COMPLETED, CONFIRMED or SUBMITTED, and for a POLL-MODE other than BASIC.
Where ACCEPT-RESPONSE lists VFREEBUSY (§4.6) and the voter chooses to, a VOTE without POLL-ITEM-ID holds a VFREEBUSY of their busy time over the choices' span (`busy_between`, at most 500 periods, cut to the span).
The votes sent are kept by poll UID (`meeting_poll_votes`, at most 200 polls).

## Google Calendar and Contacts

A Google account's calendars and contacts go through Google's Calendar and People APIs (`sync/google.rs`, `manage/google_pim.rs`).

- Contact photos: Google takes them only through their own calls, never with the rest of a contact (`updatePersonFields` leaves `photos` out).
  A photo set here (embedded, a `data:` address) is decoded within bounds (20 MB as it came, 16,384 pixels a side), turned as its orientation says, made at most 1024 pixels a side and sent as a JPEG without its metadata (`PATCH /v1/{person}:updateContactPhoto` with `photoBytes`), after the contact is saved;
  one taken off is removed (`DELETE /v1/{person}:deleteContactPhoto`). A photo by address (another service's) isn't downloaded to be sent on.
  A photo that isn't a picture is refused before anything is saved.
- A Google Workspace account's directory (its organization's profiles and shared contacts) is searched like any directory (**Search the server** in Contacts, and people to share with): `GET /v1/people:searchDirectoryPeople` with both directory sources, at most 50 people, those without an address left out.
  It needs `directory.readonly`, asked for in the browser the first time the directory is searched (sharing doesn't ask;
  it searches once that's given). People found are kept until contacts are next read (`google-directory:`), never written back.
  Where the organization doesn't share its directory (Google answers 403), that's remembered until contacts are connected again.
  Personal Google accounts (gmail.com, googlemail.com) have no directory.

## Newer extensions

IMAP:

- `SASL-IR` (RFC 4959): AUTHENTICATE carries the first message.
- SCRAM's and GS2-KRB5's `-PLUS` forms (RFC 5802, 5801) are preferred where offered, bound to the TLS connection (`sync/sasl_binding.rs`). The same goes for SMTP, POP3 and ManageSieve.
  Over TLS 1.3 the binding is `tls-exporter` (RFC 9266: 32 bytes exported under `EXPORTER-Channel-Binding`), else `tls-server-end-point` (RFC 5929: the certificate's hash).
  TLS 1.2 never has `tls-exporter`, since RFC 9266 §4.2 rules it out where renegotiation is enabled, which it is; nor do Windows, macOS and iOS, whose TLS can't export it here.
  Servers don't say which bindings they take, so where the first sign-in with `tls-exporter` fails, another connection signs in with `tls-server-end-point`, unless the server said the password or user was wrong (`e=invalid-proof`, `e=unknown-user`).
  What worked is remembered for a day, while Picacho runs; until then a wrong password counts as two failed sign-ins on servers that don't say why.
  A refused binding never leads to a sign-in without one.
  A second sign-in on one connection (after `UNAUTHENTICATE`) uses `tls-server-end-point`, as `tls-exporter` is for one only (§4.1).
  A server that doesn't offer `-PLUS` gets `n,,`, not `y,,`, since TLS-ending proxies would otherwise refuse the sign-in; one that took a `-PLUS` sign-in before gets `y,,`, which it must refuse if someone in between hid its `-PLUS` mechanisms.
  NTLM's and Kerberos' Extended Protection (Exchange, LDAP) stay with `tls-server-end-point`, which is what those servers expect.
- SCRAM hashes the password as OpaqueString (RFC 8265 §4.2: any space as a space, NFC, and only characters of RFC 8264's FreeformClass; `sync/precis.rs`), in IMAP, SMTP, POP3 and ManageSieve.
  Servers that kept it as SASLprep has it (RFC 4013, NFKC) get that form on another connection where they refuse the first, only for passwords the two prepare differently (`½`, `ﬁ`, `Ⅳ`, full-width letters) and only once a proof was sent.
  The form a server took is remembered for a day by server and user name, while Picacho runs; one that was taken before and is now refused isn't followed by the other.
  So a wrong password with one form costs no attempt more than it did, and one with two costs one more, three in all where the binding is unknown too.
  With both unknown and no reason given, the order is OpaqueString, then SASLprep, then SASLprep with the other binding; where the binding is refused before a proof, the other binding with OpaqueString, then with SASLprep.
  A password only one of them allows goes in that form (a soft hyphen: SASLprep's, without it); one neither allows (a control character) isn't sent.
  A second sign-in on one connection uses the form known, else SASLprep's.
  User names go as typed: RFC 5802 §5.1 has the server prepare them. So do passwords sent whole (`LOGIN`, `PLAIN`, `USER`/`PASS`, HTTP Basic and Digest, LDAP).
- Commands with literals of any bytes go through `stream::Literals`. The session sends the command up to its first synchronizing literal (`{n}`), and each later piece when the server answers `+` (imap-next). After a refusal nothing more is sent.
- `REPLACE` (RFC 8508): a draft's new version replaces its copy (`UID REPLACE`). The `APPENDUID` gives the new UID, and the old copy is not expunged separately.
- `MULTIAPPEND` (RFC 3502): imports go 50 messages or 4 MB per APPEND, and are listed at once from `APPENDUID`'s set. A refused batch is retried one message at a time.
- `CREATE-SPECIAL-USE` (RFC 6154): a Sent, Archive, Trash, Junk or Drafts folder the server lacks is made with `CREATE … (USE (\Sent))` in the personal namespace (`Connection::standard_folder`).
- `STATUS=SIZE` (RFC 8438): without QUOTA, Settings shows the space all mailboxes use, with no limit. The size is asked where the parser reads it (`reads_status_size`, imap-codec's `ext_status_size`).
- `UNSELECT` (RFC 3691) leaves a mailbox without expunging it.
  Without it, `EXAMINE` and then `CLOSE`, which removes nothing from a mailbox opened read-only.
- `SNOOZE` (draft-ietf-extra-email-snooze §3, `manage/snooze_imap.rs`): snoozing sends `UID SNOOZE <set> "<time, UTC>" -FLAGS (\Seen) "INBOX"` from the mailbox the mail is in, the `\Snoozed` one included, which gives it another time.
  A server with no `\Snoozed` mailbox has Picacho/Snoozed made as one (CREATE-SPECIAL-USE), or makes its own.
  The entry kept here (`Snoozed::by_server`) isn't moved at its time: it counts as woken once the message is in the inbox, unread, and is dropped if it's in neither place.
  Ten minutes past its time Picacho moves it itself (SNOOZE turned off at the server since).
  Unsnooze is a move, as elsewhere, and so is snoozing messages the server refuses.
- `SEARCHRES` (RFC 5182): waking a snoozed message searches with `RETURN (SAVE ALL)`, then STOREs and MOVEs `$`, exactly the messages found.
- `CATENATE` (RFC 4469), `URLAUTH` (RFC 4467) and SMTP's `BURL` (RFC 4468): sending through an IMAP account's own outgoing server with attachments of 1 MB or more works as follows.
  When both servers can, the message is first filed in Sent (APPEND, or CATENATE with the original's IMAP URL where a forward attaches it whole).
  Then `GENURLAUTH` authorizes a `submit+` URL, and the outgoing server is given `BURL <url> LAST`.
  If the send fails, the filed copy is removed again. GENURLAUTH's reply is read as text (`reads_urlauth`).

SMTP: `BINARYMIME` (RFC 3030) for messages with NULs, bare CR or LF, or lines over 998 octets (BDAT only), drafts and messages sent as they are alike. A server refusing EHLO with 500 or 502 gets HELO and no extensions.

JMAP:

- `Email/queryChanges`: each mailbox keeps its query's `queryState`. With it, a check reads the messages added to the listing and asks about those removed (moved: their row is updated; gone: removed). It then takes flags from `Email/changes`. A server that can't say (or with more than a page of changes) has the mailbox listed again.
- `Thread/get` brings an open conversation's messages from other mailboxes (as Gmail's API threads and Microsoft's and Exchange's conversations do for theirs, and a `thread:` search in All Mail). They are kept out of the list (`thread_extras`), and `Thread/changes` (with each mail check) marks changed conversations to be completed again.
- Submissions: `EmailSubmission/get` gives `undoStatus` and each recipient's `deliveryStatus` (Delivery, in a sent message, with who read it: `displayed`).
  The envelope carries what SMTP's would, where `submissionExtensions` lists it (values xtext-decoded, RFC 8621 §7): RET and ENVID, and NOTIFY and ORCPT (`rfc822;` or RFC 6533's `utf-8;`) per recipient, as the account asks;
  MTRK with its own `draft@domain` envelope id (each Bcc copy `draft-bccN`), its secret kept as SMTP's is;
  MT-PRIORITY in the server's profile's range; SUBMITTER (the purported responsible address);
  RRVS per recipient; CONPERM where a part has Content-Convert; and HOLDFOR instead of HOLDUNTIL for a message due within five minutes or as far ahead as the server holds.
  `EmailSubmission/query` lists those still `pending` (held with HOLDUNTIL), and `EmailSubmission/set` with `undoStatus: canceled` takes one back, its message returned to Drafts as `$draft`.
  Submission ids are kept by Message-ID (the last 500). `EmailSubmission/changes` marks delivery lines to be read again.
- `Identity/set` renames, adds and removes the server's sending addresses, and edits one's name, `replyTo`, `bcc`, `textSignature` and `htmlSignature` (at most 50 addresses each).
- `Email/copy` copies between accounts the same sign-in reaches. Without it, `Blob/copy` and `Email/import` do the same.
- `Email/parse` previews an attached message of one too large to download.
- The Blob extension (RFC 9404): small uploads (Sieve scripts) go inline with `Blob/upload`, and the header block of a message too large to keep is read with `Blob/get`'s offset and length, for Check sender.
- `MDN/send` (RFC 9007) sends read receipts where the account has it, marking `$mdnsent`.
- JMAP for Calendars and Contacts (`sync/jscal.rs`): JSCalendar events and JSContact cards become the same events and cards CalDAV and CardDAV give.
  New cards are JSContact 2.0 (RFC 9982), with a uid; a server refusing the version (`invalidProperties` naming `version`) gets the card again as 1.0, which a card with a uid also is.
  An edit keeps the version a card was written in, and a 2.0 card without a uid gets none on an edit (one is made up only to tell cards apart here).
  RFC 10050's JSContact profiles name subsets of JSContact for other protocols; no profile is registered, and JMAP for Contacts and CardDAV use whole cards, so none applies.
  JMAP Tasks' `failed` progress is RFC 10051's FAILED, and `estimatedDuration` its ESTIMATED-DURATION.
  Events are created with `sendSchedulingMessages: false`, and participants are given `scheduleAgent: client`.
  A card edit patches only what changed, keeping each unchanged address's and number's entry (and labels).
  A new photo is uploaded into the card's account and given as a `blobId` (RFC 9610 §2.2;
  up to 8 MB, an image's media type else `application/octet-stream`); a server that takes no uploads keeps the `data:` URI.
  The calendar or contacts "server" is then the account (`jmap_account`), and hrefs are `jmap:<id>`.
  Calendars, task lists and address books others share with the sign-in are in their accounts (RFC 8620 §2: listed in the session with `isPersonal` false and the Calendars, Tasks or Contacts capability;
  JMAP Sharing, RFC 9670), at most 50 of them (`MAX_SHARED_ACCOUNTS`), and read alongside the sign-in's own: their collections are named "Name (owner)", those unsubscribed from (`isSubscribed` false) left out, and ids from there are `<accountId>:<id>` (`:` is never in a JMAP id, RFC 8620 §1.2), so hrefs are `jmap:<accountId>:<id>` and the rest of Picacho keeps them as any other.
  Every call goes to the account an id is from (`jscal::route`); an id from an account that no longer shares is refused rather than sent.
  A state covering several accounts is `picacho-states:` and JSON by account (a plain state is the own account's, as before anything was shared);
  `/changes` follows each account from its own state, and an account newly shared, or no longer, means reading everything again.
  An event or task moved to a calendar or list in another account is created there from the whole of its JSON where it was (what Picacho doesn't model comes along;
  ids, membership and what the server sets don't), with Picacho's changes over it, and then removed where it was;
  its version is checked first, as for an edit. A shared calendar keeps its owner's name;
  renaming it changes only its colour, which is the sign-in's own.
- JMAP for Task Lists (`urn:ietf:params:jmap:tasks`, draft-ietf-jmap-tasks-07; also `sync/jscal.rs`): where the server has it, the tasks still to do are read with `Task/query` (`progress`: needs-action or in-process;
  every task, sorted here, where the server can't filter so) and `Task/get`, and kept apart from events with the lists (`calendar_task_lists`).
  Only lists subscribed to and visible (`isSubscribed`, `isVisible`) are shown, the default (`isDefault`) first, then by `sortOrder`;
  a task in several lists shows in the first of them shown. Edits patch only `title`, `description`, `priority`, `keywords` (tags), the `parent` relation in `relatedTo` (other relations stay), the task's link in `links` (Picacho's own under the key `picacho`, else the first by key), `due` (in the zone the task already has, so its `start` keeps its meaning;
  a floating task stays floating, in the reader's zone), `progress` with `percentComplete` (`in-process` for a task under way, `needs-action` otherwise;
  a task waiting on others is `needs-action` with the vendor property `pinal.tech:waiting: true`, RFC 8984 §3.3, taken off with `null`) and `sequence`, over the version read (`ifInState`);
  alerts, other lists and the rest stay. Removing the due date also removes what would leave the task invalid (§4.6, §5): its `timeZone` and `showWithoutTime` where it has no `start`, and alerts relative to a time it no longer has.
  New tasks go to the default list where it can be written (`myRights.mayWrite`), else the first that can;
  an account with no writable list gets one named Tasks where it may (`mayCreateTaskList`), but a hidden one isn't used or doubled.
  Once read, only changes are (`Task/changes`, the state kept in `calendar_task_state` with a fingerprint of the lists shown and their default alerts;
  when those change, or the server can't say, all is read again). A repeating task (`recurrenceRule`, or RFC 8984's `recurrenceRules`) is listed as one occurrence: of those after the last finished one and not excluded, the latest already due, else the next (occurrences missed before it aren't listed one by one).
  Marking it done, or changing its due date, writes that occurrence's `recurrenceOverrides` entry (the whole entry where the task has no overrides yet, §4.6.1);
  its title and notes are the series'. Deleting it deletes the series. Repeating tasks are read again at every sync, as the occurrence to do moves on with time.
  Display alerts become reminders before the due time, with the other reminders: relative to the due time (`relativeTo: end`), the start, or at a time;
  the lists' defaults where the task uses them (§5.1); not those acknowledged at or after they fire (§5.2), nor email alerts.
  `TaskNotification`s join the calendar notices and are destroyed once kept. A server without the capability has no tasks.
- Microsoft To Do (`sync/graph/todo.rs`) and Google Tasks (`sync/google/tasks.rs`, through `sync/tasks.rs`): a mail account's task service is a calendar source of tasks alone (`Server::tasks_only`, beside the others), asked for once on top of the sign-in (`Tasks.ReadWrite`, `auth/tasks`, kept with the account's other extra scopes).
  It isn't a place for new events. Each sync reads the lists (To Do's `/me/todo/lists`, the default list first, Outlook's flagged-email list read-only;
  Google's `users/@me/lists`, its first the default) and the tasks still to do (`$filter=status ne 'completed'` with `linkedResources`;
  `showCompleted=false&showHidden=false`), kept as `todo:`/`gtasks:` lists and tasks whose UID is the service's id.
  Both keep a due day, not a time: a timed due date is sent as its local day. To Do maps importance to priority (high 1, low 9, normal none), categories to tags, `inProgress` to IN-PROCESS, `waitingOnOthers` to waiting and `deferred` to DEFERRED (each written back as it was), its reminder to a reminder before the due day, and keeps the email a task was made from as a linked resource of Picacho's (`externalId`, the `mid:` link;
  added to an existing task with a POST to `linkedResources`); a task's steps (`checklistItems`, read with `$expand`) are its subtasks, with UID `task#step`: the unchecked ones of tasks to do are listed, a subtask made here is a step (`POST …/checklistItems`), and checking, renaming and deleting one patch or delete the step;
  steps have no steps. Google keeps a subtask's `parent` (set on creation, `?parent=`), and the email link on the notes' last line, read back off them;
  Gmail's own `links` are read as the link where there's none. What a service doesn't keep is kept per source (`calendar_task_extras`, by UID) when a task is saved there and put back when it's read: a Google task's priority, tags and whether it's under way or waiting (a step's too;
  dropped once the service has it done); a To Do priority finer than its importance, where its importance is still the same;
  a due time, where the service still has it due on that local day; a step's notes, link and due date.
  Entries for tasks gone (and not in the history) are dropped at the next sync.
- The Completed history (`calendar_tasks_done`, per source): what was marked done here, and what the servers say was done in the last 90 days, read when the history is shown (`sync_completed_tasks`): CalDAV's VTODOs with COMPLETED in a `time-range` (RFC 4791 §9.7.2;
  servers that refuse that are asked for every VTODO with COMPLETED, and the recent kept);
  JMAP's tasks with `progress` completed, the newest 300 by `updated` (unsorted where the server can't sort by it), `updated` taken as when it was done;
  To Do's completed tasks (`status eq 'completed'`, up to 2000 per list, its `completedDateTime`) and checked steps (`checkedDateTime`);
  Google's (`showCompleted`, `showHidden`, `completedMin`). Up to 300, newest first.
  Opening one again saves it as to do (STATUS NEEDS-ACTION, `progress` needs-action, `notStarted`/an unchecked step, `needsAction`), or, dropped on the Board's In progress or Waiting, as that status in the same save, and puts it back with the source's tasks.
  Repeating tasks aren't kept there.
- Moving a task to another list: within a JMAP account, its `taskListIds` change in place (with its subtasks'); anywhere else, it is saved anew in the list, everything it has kept (a CalDAV task's source lines, its alarms and other apps' properties, its link), its subtasks after it under its new UID, then taken out of the list it was in.

Later additions:

- STARTTLS for incoming mail (`Account::incoming_starttls`): IMAP's STARTTLS and POP3's STLS (RFC 2595) upgrade before any other command; a server not listing STLS, or refusing it, is left without signing in, and bytes sent before the handshake are refused.
- POP3: `TOP n 0` lists older mail by headers (sizes from `LIST`); `Backend::read` downloads one whole by its UIDL. RFC 2449/3206 response codes are read (`pop::Rejected`): `LOGIN-DELAY`, `IN-USE` and `SYS/TEMP` pause background work as `[THROTTLED]` does, and aren't access failures. `UTF8` is sent before signing in where listed.
- ManageSieve: `NOOP` after signing in (RFC 5804 servers), `HAVESPACE` before uploading, an inactive script replaced by `PUTSCRIPT` under another name then `RENAMESCRIPT`, and response codes (`QUOTA`, `TRYLATER`, `REFERRAL` within the same domain only, `WARNINGS`).
- Sieve `mailboxid` (RFC 9042): saving the filters keeps each folder they name with its id in the script's JSON line (`Filters::mailbox_ids`): IMAP's MAILBOXID (RFC 8474, from the mailbox states) or a JMAP mailbox's id.
  Where the server lists `mailboxid`, `fileinto` and the away reply's `:fcc` name the id too (`fileinto :mailboxid "F…" :create "Name"`), never beside `:specialuse`; only ids of 1 to 255 letters, digits, `_` and `-` are written.
  Loading the filters renames, in the rules and the away reply's copy, a folder no longer listed whose id now belongs to another name (`sieve::follow_renames`).
- Sieve `processcalendar` (RFC 9671): `Act::Calendar` writes `processcalendar [:allowpublic] :addresses [the account's addresses] [:updatesonly] [:deletecancelled];`, only where the server lists the extension.
  At most one in the script, and none where any rule refuses mail (§4.9); another app's is read as a rule only with those switches (`:calendarid`, `:organizers`, `:outcome`, `:reason` or `:addresses` leave it out of the rules).
- Sieve `extlists` (RFC 6134, `sync/sieve_lists.rs`): `Match::List` writes `:list` in `address`, `envelope` and `header` tests, only where the server lists the extension and the value is an absolute URI or starts with `:`.
  The filter editor offers the default address book (`:addrbook:default`, §2.5, in any spelling when read back); another list named in a script is kept and shown by its name.
  Proton gets its own name for the account's contacts, `:addrbook:personal`, in the `header` tests it documents (`proton_run`).
  `redirect :list` is never written, and another app's isn't read as a rule: it can send a message to everyone in the address book.
- Sieve `enotify` by mail (RFC 5435, RFC 5436, `sync/sieve_notify.rs`): `Act::Notify` writes `notify [:message "subject"] "mailto:address";`, one address, percent-encoded, its domain in A-labels.
  It is offered where the server lists `enotify` and `mailto` among its methods (ManageSieve's `NOTIFY`, JMAP's `notificationMethods`), or doesn't say which it has.
  The server writes the notification, marks it `Auto-Submitted: auto-notified` and guards against loops.
  Another app's is read as a rule only with one address and at most `:message`; other tags, methods and URI headers leave it out.
- Sieve scripts written by hand are refused, with the line, where they use an extension no `require` or `ihave` makes available (`sync/sieve_needs.rs`; what isn't known there is left to the server).
- Sieve `ihave` (RFC 5463, `sync/sieve_ihave.rs`): an extension an `ihave` test found needs no `require`, from there to the script's end.
  Tests are followed left to right through `allof`, `anyof` and `not`, and through `elsif` and `else`; `variables` and `encoded-character` can't be turned on this way (§4).
  Only sure mistakes are refused: a use that no way through the script reaches with the extension found, and one every message reaches on a server that doesn't list it.
  `error` takes one message. Nothing that depends on `ihave`, and nothing after a top-level `error`, is read as a rule.
- An `elsif` is read as a rule only where each branch before it is a rule that stops; otherwise it applies to less mail than the rule would.
- Sieve `environment` (RFC 5183, `sync/sieve_environment.rs`): its name, keys, match type and comparator are checked, any item's name is allowed (§4), and it is never read as a rule.
  The editor offers none: most items are the same for all of an account's mail, and `remote-host` and `remote-ip` usually name the provider's own relay.
- Sieve `snooze` (draft-ietf-extra-email-snooze §5, `sync/sieve_snooze.rs`): `Act::Snooze` writes `snooze [:weekdays […]] [:tzid "…"] "hh:mm:ss";`.
  A rule that also moves mail to a folder writes that folder as the snooze's `:mailbox` (with `:create`, `:mailboxid` or `:specialuse` as `fileinto` has them) and no `fileinto`.
  A rule can't both refuse and snooze.
  Several times, seconds, `:addflags` and `:removeflags` are left to scripts written by hand, whose arguments are checked.
- Sieve `redirect-dsn` (RFC 6009, `sync/sieve_delivery.rs`): `Rule::no_failure_notices` writes `redirect [:copy] :notify "NEVER" "address";`, only where the server lists the extension; Gmail, Microsoft 365 and Exchange refuse such a rule.
  Another app's `redirect` is read as a rule only with one address, `:copy` and `:notify "NEVER"`, the same for every `redirect` in the rule; `:ret`, other `:notify` values, `:bytimerelative`, `:bytimeabsolute`, `:bymode`, `:bytrace` and unknown tags leave it out, as do the envelope parts of `envelope-dsn` and `envelope-deliverby`.
  In a script written by hand their values and combinations are checked: no address part with the new envelope parts, `:zone` as `+hhmm`, one time limit, and `:bymode` or `:bytrace` only with one.
- Sieve `convert` (RFC 6558, `sync/sieve_convert.rs`): two media types and a list of `name=value` parameters (RFC 5259), checked as an action and as a test, inside `foreverypart` or not. Never written, and never read as a rule.
- SMTP: `MT-PRIORITY=-4|4` for low/high priority (`Draft::priority`, also as Importance and X-Priority headers), `BY=<seconds>;R` from `Account::deliver_within_hours` where `DELIVERBY` is listed, never below the server's minimum.
- Expires (RFC 10080): `Draft::expires_at` goes out as one `Expires` header in RFC 5322's date format, in the message and in a draft's copy (read back as the draft's expiry).
  It is read into `Mail::expires` from IMAP's listing headers (`EXPIRES` in `HEADER.FIELDS`), Gmail's metadata headers, JMAP's `header:Expires:asDate`, and the source once downloaded (Graph, Exchange, Proton);
  an unreadable date counts as none. Nothing is deleted, moved or refused for it (§5). `is:expired` asks IMAP for `HEADER Expires ""` and JMAP for `{"header": ["Expires"]}`, and compares the date here.
- Author, SIO-Label and Message-Context (`sync/mime/sender_fields.rs`) are asked for in every listing that can give headers:
  IMAP's `HEADER.FIELDS`, Gmail's metadata headers, JMAP's `header:<name>:asRaw:all` (with `header:List-Id:asRaw`), and Graph's and Exchange Web Services' named properties of internet headers, where Exchange keeps them.
  Such a property 255 characters long may have been cut and is left for the message itself. ActiveSync, Proton and Tuta give them once the message is downloaded.
  A listing without them never takes away what the message said.
- Author (RFC 9057): one field, a mailbox list of at most 10 without groups; repeated, malformed or longer ones are ignored whole.
  It is never used in place of From: not for DKIM, DMARC, BIMI, the junk filter, VIPs, the Screener, contacts, remote images, blocking, encryption keys or replies.
  The reader shows it under From's name and address where it names someone else.
  A row shows its name, beside From's address, only where List-Id is of From's domain or List-Post is From's address, and the look-alike check finds nothing against the name coming from From's address.
  Without such a list, that check's warning covers the name too.
- Author is sent only to a mailing list: a To or Cc address that is the List-Post of mail the account got among its latest 5,000 with List-Unsubscribe.
  It is identical to From (§3), never written in a draft's copy or on mail sent as an alias, and mail redirected keeps the one it has or goes without.
- SIO-Label (RFC 7444): RFC 2231 parameters in at most 32 KiB; marking at most 200 characters without control, direction or invisible ones, `#rrggbb` or the RFC's color names (`fuchsia` too), type and label (8 KiB) only together.
  Colors without a marking are ignored, unknown parameters too. Of several fields the topmost that can be read is shown, and the message says there are more.
  Text that can't be read on its background (contrast under 3) is drawn black or white. An ESS or X.411 label's classification is shown; no policy is applied, and nothing is allowed, refused or protected less by a label.
  SIO-Label-History is read when a message's details open, at most 20 changes, and only shown.
- A label goes out as one `SIO-Label`, folded, in ASCII (percent-encoded UTF-8 otherwise), in the message and in a draft's copy, which gives the draft its label back.
  With OpenPGP and S/MIME it is a protected header: copied inside, and with the subject hidden, only inside (no HP-Outer names it) and never in the cache.
  Proton's API and Tuta write the message themselves and have no place for it: sending a labelled message through them is refused, before anything is sent.
- Message-Context (RFC 3458): the registered values without regard to case; any other is none, and it changes nothing about how a message is shown (§6).
  A voice recording made in the composer goes as `voice-message` when it is the only file and nothing is written beside it; a forward keeps the original's value.
  `has:fax` asks IMAP for `HEADER Message-Context "fax-message"` and JMAP for `{"header": ["Message-Context", "fax-message"]}`; mail Gmail and Exchange find is checked here.
- Reactions (RFC 9078, and Gmail's): a message is a reaction when its In-Reply-To names exactly one Message-ID and it has RFC 9078's part (text/plain with `Content-Disposition: reaction`, the message's body or a part of its outermost multipart: one line of emoji, each checked on its own as a UTS #51 sequence) or Gmail's (`text/vnd.google.email-reaction+json`, not an attachment, within four multipart levels: `{"emoji": one emoji, "version": the integer 1}`).
  Both are read only from a downloaded source (`sync::mime::reaction`), never from listing headers, and kept as `Mail::reaction` (target and at most 20 emoji); decrypted mail's stays in memory.
  A reaction is sent as a reply to everyone the message went to, from the address it came to (`Backend::send_reaction`): a multipart/alternative of RFC 9078's text/plain part first, Gmail's JSON part, then an HTML part with the emoji, In-Reply-To and References set, no signature, receipts or quote, and the original isn't marked answered.
  It goes through every provider's usual send path (the bytes `smtp::build` makes); a provider that rebuilds the message (Proton, Tuta) may deliver it as a plain reply.
  Reactions are offered within Gmail's limits: not for mailing lists or automatic mail, mail to more than 20 addresses, mail not naming one of your addresses or aliases in To or Cc, nor after 20 of your own.
- IMAP: `ENABLE IMAP4rev2` where both revisions are listed (then `Extensions::as_rev2`);
  `WITHIN` (YOUNGER/OLDER) and `SEARCH=FUZZY` in server searches; `ESORT` with `PARTIAL` for one sorted page and a count;
  `MULTISEARCH` (`ESEARCH IN (mailboxes …)`) for All Mail and Starred, falling back to folder by folder;
  `INPROGRESS` lines renew the 90-second response budget; quota is the fullest of the inbox's and Archive's and Sent's roots;
  `GETJMAPACCESS` names a JMAP server for Settings, whose **Switch to JMAP** moves the account there (`Backend::switch_to_jmap`): only to an https session in the IMAP server's registrable domain (as sign-in redirects, since the password goes there), with no changes waiting offline;
  the session address is kept as the account's (`jmap_session_url:`), the account signs in again over JMAP (a browser sign-in with the JMAP server's registration), and its cached mail is forgotten and listed again.
  The IMAP folders are
then found by their JMAP paths (the delimiter read as `/`, `INBOX.` taken
off, case aside; `imap_to_jmap_paths`), and what named them (cached rows,
favorites, virtual folders, cleanup rules, offline choices, snoozed mail)
moves to those paths (`Store::rename_remotes`, `follow_renames`).
- JMAP calendars and contacts: `CalendarEvent/changes` and `ContactCard/changes` from the state last read (`calendar_jmap_state`;
  the contacts server's `states["jmap"]`), whole reads paged by `anchor` (the last page's final id;
  `position` where the server lost it) and `limit`, and gets split by `maxObjectsInGet`.
  Each event and card keeps its own version (`updated`, else a hash) and is read again before an update;
  a different one is a `jscal::Conflict`, not an overwrite (ifInState would refuse for any other object's change).
  `Principal/query` and `Principal/getAvailability` give free/busy; `ParticipantIdentity/get` adds your invitation addresses (`calendarAddress`, or earlier drafts' `sendTo`;
  at most 200), and `ParticipantIdentity/set` adds (in the form the server's own use, the other tried once on `invalidProperties`), renames and removes them, for each calendar source a JMAP account serves;
  the defaults are `CalendarPreferences/get`'s singleton (`defaultCalendarId`, `defaultParticipantIdentityId`), else the calendars' and identities' `isDefault`, and are set with `CalendarPreferences/set`, else each object's /set `onSuccessSetIsDefault`;
  the server's default calendar is where new events go until one is chosen here, and a choice is told to the server (not for a calendar another shares);
  `CalendarEventNotification` (the newest 100 by `/query` sorted on `created`, else `/get` of all, at most 100) and `ShareNotification` are shown once and destroyed.
  Share invitations (`sync/jmap/invitations.rs`), where the session's `primaryAccounts` and that account's capabilities name `https://pinal.tech/jmap/share-invitations` (Picacho Server's docs/JMAP-INVITATIONS.md), and nowhere else:
  `ShareInvitation` and `ShareInvitationAnswer` are read by `/query` (newest first) and `/get`, at most 100 of each, then by `/changes` from the state kept, whole again after `cannotCalculateChanges`, `hasMoreChanges`, over 100 changes, or where there were more than are kept.
  They're read every 15 minutes while the window runs and when a push names either type, which are added to the types asked for (event source, WebSocket, PushSubscription) only at such a server.
  Names (256 bytes) and comments (4 KiB) are kept as one line each without control and direction characters; one with an unusable id or an `objectType` unknown here is left out.
  Answering is `ShareInvitation/respond`, the comment refused here past `maxCommentLength` (1,000 where it isn't said); `notFound` takes the invitation off the list, any other refusal leaves it.
  A yes has the session read again, for the account it adds, and destroys the `ShareNotification` it made for that object, which would tell of it twice.
  An answer is destroyed when dismissed.
  A CalDAV or CardDAV invitation is left out where a JMAP one is of the same kind, name and owner, on the same site, for a source with the same sign-in, and dropped once the JMAP one goes.
  Recurrence rules carry `rscale`, `skip` and `firstDayOfWeek` both ways as RRULE's RSCALE, SKIP and WKST (`5L` leap months kept;
  a calendar name only of letters, digits and dashes). Sharing (Settings → Calendar and Contacts, and Tasks for a task list) reads a calendar's, address book's or task list's `shareWith` (`Calendar/get`, `AddressBook/get`, `TaskList/get` with `properties`;
  a task list's rights as a calendar's without free-busy: Read gives `mayReadItems` and `mayUpdatePrivate`, Read & write also `mayWriteAll`, `mayWriteOwn` and `mayRSVP`) and changes one person at a time with a `shareWith/<principal id>` patch (RFC 8620 §5.3, the id JSON-Pointer-escaped), or the whole map where it was null, merging over the rights they had (`jscal::share_one`, `share_rights`);
  the principals capability is in `using` for those calls. People are found by `Principal/query`'s `text` filter (RFC 9670 §2.3), at most 50, then `Principal/get` with only `id`, `type`, `name` and `email`;
  a server without it (`unknownMethod`, `unsupportedFilter`) has its directory read whole and searched here.
  The session's `currentUserPrincipalId` keeps the sign-in out of both. Search the server in Contacts adds directory people as `jmap-directory:` cards, dropped at the next read and never written back.
  PushSubscription (RFC 8620 §7.2) is used on Android where a UnifiedPush distributor is installed (`manage/jmap_push.rs`, `UnifiedPush.java`), and on iOS with Picacho's push relay as the distributor (`manage/apns_push.rs`): each JMAP account is an instance;
  its endpoint is subscribed with this installation's Web Push keys (P-256 and an auth secret in the keychain, `sync/webpush.rs`, RFC 8291 `aes128gcm`) for `Email`, `Mailbox` and `EmailDelivery` and the calendar, task and contact types (a subscription made for fewer has its `types` updated once), whose changes are noted as the event source's are, the server's VAPID key (RFC 9749 `applicationServerKey`) passed to the distributor, a changed key starting over (§5);
  the pushed PushVerification's code is set on the subscription, changes have the account checked (the background monitor's `check_once` when it isn't running), and subscriptions near expiry are extended.
  On Linux and the BSDs the desktop's UnifiedPush distributor, over D-Bus, is the distributor (`manage/unified_push.rs`): while a verified subscription's pushes come, the account's watcher holds no event source.
  macOS and Windows have no distributor an app can use, so there the event source and WebSocket stay.
- JMAP alerts (RFC 8984 §4.5.2): a plain reminder keeps its alert's key (as RFC 9074's UID) and `acknowledged`;
  other alerts (at a time, from the end, snoozes with `relatedTo` a parent) are read as the VALARMs they are, to show and go off.
  Dismissed from a notification, the alert's `acknowledged` is set with `CalendarEvent/set` (a task's with `Task/set`, a list's default dismissed as an alert of the task's own with its key, draft-ietf-jmap-tasks §5.1);
  snoozed, an `AbsoluteTrigger` alert is added related to it (`parent`; a task's also `snooze`), and an earlier snooze of it, or the snooze acted on, removed.
- CalDAV/CardDAV: `PROPPATCH` renames (and recolours), `DELETE` of a collection removes it;
  `max-resource-size` and `supported-address-data` are read; `Schedule-Tag` is kept and sent as `If-Schedule-Tag-Match`;
  with server scheduling, the `schedule-inbox-URL` is read after each sync, noted and emptied;
  RFC 4331 quota; RFC 8607 `?action=attachment-add` where the calendar lists `calendar-managed-attachments`, `attachment-update` and `attachment-remove` by `managed-id` (only one the event or that repeat has, checked first), each for one repeat by `rid` (its RECURRENCE-ID in UTC, a date for all-day events;
  only a repeat the event has) where only it is changed; the POST carries a lock held on the event (`If`), and a 423 is `dav::Locked`.
  `calendar-description` and `addressbook-description` (RFC 4791 §5.2.1, RFC 6352 §6.2.1) are read with each collection, at most 4 KiB, control characters but line breaks and tabs left out.
- iCalendar: every object written gets a VTIMEZONE for each TZID it uses (`ical::with_timezones`), built from the time zone database's offset changes over the years its times cover.
- vCalendar 1.0 (`VERSION:1.0`, `.vcs`, `text/x-vcalendar`; `sync/ical/vcal.rs`): read wherever iCalendar is (mail, imported files, feeds) and turned into iCalendar 2.0 first, so what is saved to a server is iCalendar.
  A file may mix VCALENDARs of both versions: each is read by the first VERSION it gives before a component, and iCalendar ones are kept as they are.
  Quoted-printable values (soft breaks joined) and 8-bit ones are read in their CHARSET, else the MIME part's, else UTF-8 or Windows-1252;
  UTF-16 files by their byte order mark. Times without a Z are in the calendar's TZ: with DAYLIGHT rules, the IANA zone that keeps them (the reader's own first) as TZID, else the rules as written in UTC;
  without TZ they float. DCREATED becomes CREATED; DTSTAMP is LAST-MODIFIED or DCREATED where given.
  AALARM, DALARM and MALARM become AUDIO, DISPLAY and EMAIL VALARMs triggered relative to the start (a task's due time without one), with REPEAT and DURATION from the snooze and count, and an AALARM's sound as ATTACH (a URL, a `cid:` part, or the sound itself in base64 up to `MAX_INLINE_SOUND`, its TYPE as FMTTYPE);
  PALARM (a program to run) is dropped. RRULE's grammar (`D`, `W`, `MP`, `MD`, `YM`, `YD`, `M`;
  `#n`, `#0`, an end date; with both a count and an end date, whichever comes first, walking at most `MAX_COUNT_WALK` times;
  `LD`; `1+`/`1-`) becomes RFC 5545's; with neither count nor end it happens twice, the grammar's default.
  A day's times (`D1 0815 1200`) become BYHOUR and BYMINUTE, with BYSETPOS picking them out of the hour-by-minute grid where it holds others.
  Whole days are a date, an all-day flag (Funambol, Microsoft) or midnight to 23:59, the last day inclusive.
  A component without UID gets `vcal-<SHA-256>@picacho` of its properties, the same each read.
  Bounds: `MAX_DAYLIGHT` rules, `MAX_RULE_TOKENS`, `MAX_LIST` times in an EXDATE or RDATE, `MAX_ALARMS` reminders a component, `MAX_ALARM_REPEAT`.
- vCard 2.1 (`VERSION:2.1`; `sync/carddav/vcard21.rs`): wherever cards are read (imported files, other apps' address books, servers) each 2.1 card is turned into vCard 3.0 first, so what is saved to a server is 3.0, and a card kept as 2.1 from before is turned as it is saved.
  Bare parameters take the name 2.1 implies (`QUOTED-PRINTABLE`, `BASE64`, `8BIT` an ENCODING;
  `URL`, `INLINE`, `CID` a VALUE; any other, `HOME`, `WORK`, `PREF`, `JPEG`, a TYPE);
  quoted-printable values (soft breaks joined) and 8-bit ones are read in their CHARSET, else as UTF-8, else Windows-1252, line by line, so a file mixing them reads right (a 3.0 or 4.0 card's CHARSET is honoured too, then left out);
  UTF-16 files by their byte order mark. Base64 data goes on over unindented lines of base64 until a blank line.
  Only `\;` is an escape in 2.1 (`\,`, `\\` and `\n` are taken); text is escaped again as 3.0 has it.
  GEO's comma becomes 3.0's `;`. AGENT's nested card (§2.6.4; after `AGENT:` or inline as `AGENT:BEGIN:VCARD`) is read as a card of its own, turned too, and kept as 3.0's AGENT value, escaped (RFC 2426 §3.5.4), not as a contact;
  agents nested more than `MAX_AGENT_DEPTH` (4) deep are left out; an AGENT by `VALUE=URL` stays an address.
  A card without END ends where the next begins. In every version the preferred EMAIL and TEL (`PREF=n`, `TYPE=pref`, bare `PREF`) come first, and a PHOTO's base64 is read from bare parameters too.
  **Export vCard 2.1…** writes cards as 2.1: types as bare parameters (unknown ones as `X-`), text that isn't short ASCII as quoted-printable (`CHARSET=UTF-8` where it isn't ASCII, line breaks `=0D=0A`, soft breaks within 76 octets), pictures as `PHOTO;ENCODING=BASE64;JPEG` folded and ended by a blank line (an address as `VALUE=URL`), 4.0's ADR `LABEL` as 2.1's LABEL line, IMPP as `X-JABBER`/`X-SKYPE`/… (others `X-IMPP`), AGENT's card nested again after `AGENT:` (only the first card its value holds, ended where it isn't), KIND and MEMBER as Apple's `X-ADDRESSBOOKSERVER-` ones, and the other 3.0 and 4.0 properties as `X-NAME`, read back as `NAME`;
  PHONETIC lines are left out.
- Contact photos by address (`PHOTO;VALUE=uri:`, 4.0's `PHOTO:https://…`, Google's photo links;
  `sync/carddav/photo.rs`): fetched only to be shown (the Contacts list, senders' pictures in the message list and reader, and the composer's recipient suggestions), never written into the card.
  The composer's suggestions show your own picture, a picture already found for the address as a sender (never a website icon) or the contact's photo, and ask nothing else over the network (`Backend::recipient_pictures`), so typing a name doesn't look people up at Gravatar.
  `https` only, without a user name or password in the address, at most 4096 bytes long;
  only servers on the internet (`public_net::PublicOnly`, `reaches_inside` for proxies), at most 5 redirects there;
  15 seconds; `MAX_PHOTO_BYTES` (5 MB); `Content-Type` an image, `application/octet-stream` or none, never SVG, and the bytes a format `image` knows.
  At most `MAX_PARALLEL` (4) at once, on threads of their own, `MAX_QUEUED` waiting.
  Kept in memory for the run (`MAX_KEPT` photos, `MAX_KEPT_BYTES` 32 MB, oldest first);
  a failure isn't tried again for 10 minutes.
- Senders' pictures (`manage/sender_pictures.rs`): Microsoft Graph's `GET /users/{address}/photos/96x96/$value` (404: none) with `User.ReadBasic.All`, asked for only when chosen, and `GET /me/contacts/{id}/photo/$value` for Outlook contacts;
  Exchange's `GetUserPhoto` (`HR96x96`) sent with `RequestServerVersion` `Exchange2013` (every other operation keeps `Exchange2010_SP2`), at most 1 MB, an error answer read as no picture, and a contact's file marked `IsContactPhoto` (`GetItem` for its attachments, then `GetAttachment`);
  Google's `searchDirectoryPeople` and `otherContacts:search` (`contacts.other.readonly`, with an empty warm-up search once a run, as Google asks) by the address, their non-default photo fetched as contact photos are;
  Gravatar's and Libravatar's `avatar/<sha256>?s=160&d=404` (Libravatar's at the host the address's domain names in `_avatars-sec._tcp` SRV, only within its organization, else `seccdn.libravatar.org`), no redirects, 2 MB.
  The receiving server's verdict on a sender comes from the topmost `Authentication-Results` (RFC 8601), asked for with the list headers (IMAP `HEADER.FIELDS`, JMAP `header:Authentication-Results:asText:all`, the Gmail API's `metadataHeaders`): `dmarc` for the From domain's organization, else `compauth`, else `dkim=pass` for it;
  comments are read past. Graph and EWS lists don't carry it. Website icons (`sync/site_icon.rs`): through an icon service by default (`fetch_through`: `https://icons.duckduckgo.com/ip3/<domain>.ico`, or the person's own https address with `{domain}`;
  no redirects; 404, or an empty answer, means none; the service may be on the local network, being the person's choice);
  straight from the website when chosen: `https://<registrable domain>/` read up to its `</head>` (512 KB at most) for `<link rel="icon">`/`apple-touch-icon` (SVG and `mask-icon` skipped, largest declared size first), `/apple-touch-icon.png` asked for meanwhile, and, where none is 64 pixels or larger, its web app manifest's `icons` (256 KB at most, SVG and `monochrome` skipped), then `/favicon.ico`;
  at most 4 icons tried, each up to 1 MB and 2048 pixels a side, stopping at one 64 pixels or larger;
  only servers on the internet (`PublicOnly`, `public_redirects`, 5 redirects), 6 seconds each.
  The services' clients are kept per network route (`proxy::kept_client`).

More recent additions:

- IMAP: `UTF8=ACCEPT` follows RFC 9755: a message with UTF-8 headers is appended plainly, and only a server still on RFC 6855 that refuses it gets the `UTF8 (~{n})` item (never in a rev2 session).
  `MESSAGELIMIT`/`SAVELIMIT` (RFC 9738) cap how many messages one command names, and a FETCH cut short (`[MESSAGELIMIT n uid]`) continues below the UID given (at most 10,000 times, and not when the server names the same UID again), for every listing of headers (`list_messages`, `list_uids`), flags (full and incremental checks) and the drafts folder (`Connection::fetch_rows`): the rows come whole from the session, the tagged reply's code from the tap's last line (`Tap::last_line`, 8 KB), which a reply past the tap's 64 KB copy would otherwise lose.
  MULTIAPPEND names at most SAVELIMIT messages per command, so a batch may take several;
  where a later one fails, those added are listed (APPENDUID) and said (`PartlyAppended`), and only the rest is added one at a time, never tried as a batch again.
  `LIST-MYRIGHTS` (RFC 8440) fills the rights cache from one listing. `LANGUAGE` (RFC 5255) asks for the server's replies in the interface's language, and `I18NLEVEL=2` the Unicode comparator.
  `[REFERRAL imap://…]` on signing in (RFC 2221) is followed once within the same registrable domain, else named;
  on SELECT (RFC 2193) the folder's server is named. With `MAILBOX-REFERRALS`, the listing has the mailboxes on other servers too: `LIST (REMOTE) "" "*" RETURN (…)` with LIST-EXTENDED (RFC 5258 §3.1;
  marked `\Remote`), else `RLIST "" "*"`, and subscriptions `LIST (SUBSCRIBED REMOTE)` or `RLSUB "" "*"`.
  `IMAPSIEVE=sieve://…` (RFC 6785) names the ManageSieve server for filters (within the account's domain).
  An account's Settings page shows what its server offers (`manage/extras.rs`, `display/server_extras.rs`): folders' notes (`/shared/comment` and `/private/comment`, from `LIST-METADATA`, RFC 9590, or folder by folder), the filter run on mail moved to Junk (`/shared/imapsieve/script` on the folder found by its special use) and the searches kept on the server (`FILTERS`, RFC 5466): saved searches copied there (`/private/filters/values/<name>` with the search as IMAP keys, its text as `/private/filters/descriptions/<name>`), listed with `GETMETADATA (MAXSIZE 65536 DEPTH 1) "" (/private/filters/values /private/filters/descriptions /shared/filters/values /shared/filters/descriptions)` (at most 500;
  names of at most 255 bytes Picacho could ask for again, without control characters;
  never criteria with a line break; a shared one named as one of the person's own is left out, the FILTER key finding the person's own), the person's own removed with `NIL`, and run with the `FILTER "<name>"` search key (`FILTER "<name>" FLAGGED` in Starred) on the open folder, or for All Mail and Starred on the account's folders as a server search (MULTISEARCH where offered), the newest 200 as any server search (`UID SORT … RETURN (COUNT PARTIAL …)` where offered).
  The criteria themselves are only shown, never sent back. A tab showing one keeps its name and runs it again.
  The reader shows and edits a message's note (`ANNOTATE-EXPERIMENT-1`, RFC 5257 `/comment` `value.priv`) where the server keeps them, asked once a message is opened (whether the server has ANNOTATE is remembered per account, so a server without it isn't asked again): a note of one 7-bit line goes quoted, others as a literal (LITERAL+ where offered, else synchronizing).
  Every `SETMETADATA` value (RFC 5464 §4.3: lists, settings, team notes, kept searches, folders' filters) goes the same way: quoted where it is one line of 7-bit text (any text once `UTF8=ACCEPT` is on), else a literal holding its bytes as given, line breaks included (LITERAL+, or LITERAL- up to 4096 bytes, else synchronizing, sent once the server says to go ahead);
  NULs are left out. Elsewhere, and on every other kind of account, notes are kept by `manage/message_notes.rs` (see below).
  imap-codec reads any `/shared/…` or `/private/…` METADATA entry, and the patched imap-codec FETCH's `ANNOTATION` item as `MessageDataItem::Annotation` (patch 0004).
  Sorted by sender or recipient, one IMAP folder is ordered by the server where it has `SORT=DISPLAY` (RFC 5957): `UID SORT (DISPLAYFROM REVERSE DATE) US-ASCII ALL` (`REVERSE DISPLAYFROM`, `DISPLAYTO` likewise), ties newest first as the list keeps them;
  by subject or size (`SUBJECT`, `SIZE`, RFC 5256), only while the list has placeholders, which only the server can place (and then until another order is chosen, so filling the last ones doesn't reorder the list).
  At most 200,000 UIDs are placed, looked up by the mailbox's generation (`account:mailbox:validity:`), placeholders included;
  listed mail without a name or subject goes last as anywhere (the server sorts it first), and mail the order lacks follows, ordered locally, until it's asked again (at most every 30 seconds;
  two minutes after a failure). Servers with SORT but not SORT=DISPLAY aren't asked for a name order: `FROM` sorts by the address's mailbox, not the name shown.
  With `CONTEXT=SORT` (RFC 5267 §4) that order is kept current while the list shows it (`manage/live_context.rs`, `sync/imap_context.rs`): a connection of its own EXAMINEs the folder, asks `UID SORT RETURN (ALL UPDATE) (…) charset ALL` (ESORT's ALL in sort order, ranges ascending, §3.2), and waits in IDLE (renewed every nine minutes);
  the `ADDTO`/`REMOVEFROM` of unsolicited ESEARCH replies carrying that command's tag are applied in order (an ADDTO's position 1-based;
  a sorted context's position 0, a position past the end, more than 200,000 results, an update that can't be read or an IDLE copy cut short at its limit has the order asked for again, the old context cancelled first with `CANCELUPDATE`;
  eight such in a row give up), and the whole order goes to the window after each change.
  `CONTEXT=SEARCH` does the same for a server search of one folder (`UID SEARCH RETURN (ALL UPDATE) …`, its text as literals where UTF8=ACCEPT is off), whose results the window asks for again when its matches change, keeping those shown meanwhile.
  `[NOUPDATE]`, a refusal, no IDLE, or a virtual mailbox say it can't (not asked again for that account and kind this session);
  a dropped connection is tried again after 30 seconds, doubling, five times. Updates can come during any command, which the commands reading typed replies would take for theirs, so a context never rides a pooled connection;
  showing another list closes the connection, ending its context. `URLFETCH … BINARY` (RFC 5524): an `imap://…;URLAUTH=…;UID=…` link opened from mail (at most 4096 bytes, no spaces, quotes or controls) is fetched through the account whose IMAP server is the URL's host (the one signing in as its user where several are;
  never another server), as `URLFETCH ("url" BINARY)`; the reply's URL is passed over whole (quoted or a literal) and its literal8 read, NIL being nothing.
  A server with `URLAUTH` but not `URLAUTH=BINARY` is asked `URLFETCH "url"` (RFC 4467 §7): a part comes in its transfer encoding and is decoded here only where it's unmistakably base64 (two lines or more, all but the last of one length from 60 to 76, a multiple of 4, only base64's alphabet), else saved as it came.
  Settings → account → Links to your mail sends `RESETKEY` (RFC 4467 §6.3), revoking every URL the server authorized.
  `CONVERT` (RFC 5259, with BINARY; its replies read as text, `reads_convert`): an attachment the preview can't show is converted by the server: `UID CONVERT uid (NIL) (AVAILABLECONVERSIONS[section])` lists what it can make, then `UID CONVERT uid ("application/pdf") BINARY[section]` (else `text/plain` with `charset utf-8` and `unknown-character-replacement ?`, else `text/html`), at most 64 MB;
  a part's section is its BODYSTRUCTURE leaf's (checked against the type or name listed) where the message was downloaded whole.
  An `ERROR` phrase or NO is no conversion. Whether a server converts is noted as connections learn its capabilities, in memory only.
  `UNAUTHENTICATE` (RFC 8437) is used when an account's password changes: the pooled connection asks `CAPABILITY` again once signed out and signs in as a new connection would (`imap::password_sign_in`: SCRAM, then PLAIN, then the `LOGIN` command unless `LOGINDISABLED`, then LOGIN, NTLM, CRAM-MD5, with SASL-IR and the connection's own server, a login referral's where one was followed (`ImapStream::server`), and channel binding;
  `ImapSession::authenticate`), then everything learned of the session is forgotten (capabilities, folders and their counters, namespaces, rights, APPENDLIMITs, ENABLE's state, the selected mailbox) and LANGUAGE, the comparator and ENABLE are sent again;
  COMPRESS stays. Without it, or if any of that fails, the connection is closed as before.
- IMAP, smaller pieces: a change queued offline keeps how far the cache had seen each mailbox (`QueuedChange::seen`, its HIGHESTMODSEQ) and is replayed as `UID STORE set (UNCHANGEDSINCE modseq) …` (CONDSTORE, RFC 7162 §3.1.3): messages the server says changed since (`[MODIFIED set]`, at most 100,000 UIDs read) keep the other app's change and have their flags read into the cache, but for those the replay changed itself, which get the change unconditionally.
  Those are kept (`offline_replayed:<account>`, at most 250,000) until the queue is empty, so a replay cut short and resumed still knows them.
  A resynchronizing SELECT sends its known UIDs only while their set is at most 4,096 bytes, and seq-match-data (up to 24 UIDs with their sequence numbers, closer together towards the newest, RFC 7162 §3.2.5.2) where the cache holds the whole mailbox as last seen, never under UIDONLY;
  a server refusing QRESYNC's parameters is selected plainly, and the check asks `UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE m VANISHED)` (§3.2.6), whose `VANISHED (EARLIER)` and unsolicited `VANISHED` lines (read from the reply's text) remove what went without a full search.
  Undo finds a moved message by `EMAILID` (OBJECTID, RFC 8474 §6, an objectid of 1 to 255 of `A-Za-z0-9_-`) rather than by Message-ID where the server has OBJECTID.
  Searches take `saved-after:`, `saved-before:` and `saved:`, sent as `SAVEDSINCE`/`SAVEDBEFORE` where the server has SAVEDATE (RFC 8514 §4), else checked here by the save date, or when it arrived.
  A message holding NULs is appended as literal8 (`APPEND … ~{n}`, RFC 3516 §4.4;
  MULTIAPPEND and REPLACE too) where the server has BINARY, and an attachment too large to fetch whole comes decoded in 8 MB pieces (`UID FETCH uid (UID BINARY.PEEK[section]<offset.8388608>)`), falling back to its transfer encoding decoded here where the server can't decode it (`[UNKNOWN-CTE]`).
  LIST-EXTENDED's selection options: `SPECIAL-USE` (RFC 6154 §3) finds a standard folder before the session listed every folder, `REMOTE` (above), and `SUBSCRIBED RECURSIVEMATCH` under Only subscribed folders, whose `CHILDINFO` keeps a folder that isn't subscribed but holds one that is (Picacho-Patches' imap-codec 0006 parses LIST's extended data).
  SASL `ANONYMOUS` (RFC 4505) signs in where offered for the user name `anonymous`, the password sent as the trace (trimmed, no control characters, at most 255 characters);
  `NTLM` (NTLMv2 with MsvAvChannelBindings and MsvAvTargetName `imap/host`, as for EWS) where the server disables LOGIN and offers neither SCRAM, PLAIN nor LOGIN.
- SMTP: `SUBMITTER=` (RFC 4405) with the message's purported responsible address;
  `MTRK=` (RFC 3885) with delivery receipts, the ENVID then `draft@domain` (each Bcc transaction its own, `draft-bccN@domain`;
  the domain's SHA-1 where it would pass 100 characters) and the secret kept by Message-ID (`mtrk:<account>`);
  the sent message and a delivery report about it then offer Track Delivery, an MTQP query (RFC 3887, `sync/smtp/mtqp.rs`): the submission server's `_mtqp._tcp` SRV target or itself on port 1038, STARTTLS where offered, `TRACK envid secret`, message/tracking-status parts (RFC 3886) read as delivery statuses, and a `transferred` recipient followed to its next server (public addresses only, six servers at most);
  `RRVS=` (RFC 7293) on each recipient with when mail was first heard from them (a `first_heard` table kept by triggers as mail is saved, and filled in the background from the mail an existing store already had), where the server lists RRVS;
  `CONPERM` (RFC 4141) where a part carries Content-Convert. `ETRN` (RFC 1985) and ODMR's `ATRN` (RFC 2645, port 366, `sync/smtp/odmr.rs`: the relay's mail taken as an SMTP server and appended to the IMAP inbox) are offered in the account's Settings, for the domains written there, once the outgoing server was seen listing them (`relay_offer:<account>`).
  Turned around, Picacho's end lists `8BITMIME`, `PIPELINING` (replies held until the relay's buffered commands are answered, RFC 2920 §3.2), `CHUNKING` (`BDAT` chunks taken as is;
  a chunk outside a transaction is read past and refused) and `SIZE 104857600`. A message larger than that is refused (552, by its declared `SIZE=` before it is sent);
  past 256 MB a turn (envelopes counted), 10,000 messages or 1,000 recipients a message, the relay is told to keep the rest for the next turn (452).
  Command lines are read to 4,096 octets, messages in 64 KB pieces for at most 30 minutes each, and a turn ends after two hours (421);
  a DATA line longer than a piece is unstuffed only at its start. Messages taken (answered 250) are kept even where the relay then breaks the session.
  The relay no longer has them, so one the IMAP inbox refuses, and those after it, are written to `relayed-mail/<account>/` in the data directory (whole, then renamed from `.partial`) and put in the inbox first at the next retrieval, before the relay is asked again;
  while that fails the relay keeps the rest. They are never dropped for their age;
  removing the account removes its queue.
- Reading: fields downgraded on the way (RFC 6857, RFC 6858: `addr :;` groups, `Downgraded-*`) are restored;
  `Delivered-To` (RFC 9228) is kept and counts when choosing the address a reply goes out from;
  SMTP TLS reports (RFC 8460, `application/tlsrpt+gzip`/`+json`, or a generic type named `….json.gz`) and DMARC aggregate reports (RFC 9990, in its `urn:ietf:params:xml:ns:dmarc-2.0` namespace or RFC 7489's none, with `np`, `testing`, `discovery_method`, the envelope's domains, reason comments and the `pass` disposition;
  `….xml.gz` or XML, and RFC 7489 reporters' `….zip`, matched by their reporters' `receiver!domain!begin!end` file names or "Report Domain:" subjects) and feedback reports (ARF, RFC 5965: `multipart/report; report-type=feedback-report` with a `message/feedback-report` part, its kinds including RFC 6430's `not-spam` and RFC 6591's `auth-failure`, whose DMARC failures say what wasn't aligned, RFC 9991's `Identity-Alignment`, with `DKIM-Domain`/`-Selector`/`-Identity`, `SPF-DNS` and `Delivery-Result`, and RFC 6692's `Source-Port` beside `Source-IP`, at most four parts deep in a forward;
  64 KiB of fields, 500 fields, 20 of each repeated one, 255 characters each, and the reported copy's From, To, Subject, Date and Message-ID) are shown above the message as tables, read once per message from its downloaded source (inflated to 16 MB at most, XML without DTDs and to 1,000,000 nodes, the 50 largest rows kept with totals over all), the DKIM selectors a DMARC report saw signing for one of your domains kept (`dkim_selectors:<domain>`) for its health check;
  Report Abuse (`manage/abuse_reports.rs`, written by `sync/arf/compose.rs`) sends such a report by hand, as RFC 6650 §5 asks of ones nobody arranged: to `abuse@` the registered domain of the account's own address (not at the big free providers, where Spam tells them), of a DKIM signature that verified, or of the envelope sender where SPF passed and the receiving server noted it, each only if the domain takes mail;
  never to an address the message gives, but for a signed CFBL-Address.
  CFBL-Address (RFC 9477, `sync/cfbl.rs`): offered where every line of the header is a field or the rest of one (`auth::plain_header`, else what was signed can't be told), and the message has one From address and DKIM signatures that verified, without `l=`, vouch for the field's address.
  A signature matches a domain if its `d=` is that domain or a parent below the public suffix. For an address in the From domain or under it, one matching the From domain must list `CFBL-Address`, and `CFBL-Feedback-ID` if there is one, in `h=`, as often as it takes to cover that field counted from the last (RFC 6376 §5.4.2).
  For any other domain (§3.1.3), its parent's included, one matching the address's domain must cover both, and a second one matching the From domain must cover both or list neither.
  At most 4 addresses are used, each sent its own report once the person confirms: `text/rfc822-headers` with `Message-ID` and `CFBL-Feedback-ID` as they came unless they pick more, `Reported-Domain` the From domain.
  `report=xarf` gets XARF 3 (`Feedback-Type: xarf`, the JSON as `application/json` in the third part, class Activity, type Spam) where the sending server's address and the arrival date are known, which its schema requires; else ARF, as for any other value.
  A quoted local part is taken in printable ASCII without `<` or `>`, and unquoted where it needs no quotes (RFC 5321 §4.1.2). The report's own DKIM signature (§3.5) is the account's provider's to make.
  It says `Feedback-Type: abuse` with `Original-Mail-From`, `Original-Rcpt-To`, `Arrival-Date`, `Source-IP`, `Authentication-Results` (Picacho's own checks) and `Reported-Domain` where known, the same in plain English, and the message whole or its header block alone (RFC 5965 §2 (d) allows either and recommends the first), or the headers where a line is too long to attach;
  it goes from the account's own address, so replies arrive, through its usual way of sending, once per confirmation and never by a rule, command or agent;
  A report of a failed DKIM signature says whether that signature asked for it (RFC 6651's `r=y`, found in the reported copy's `DKIM-Signature` with the report's domain and selector).
  Picacho sends no such reports itself: that is for the server that takes the mail in, and each would tell the signer when a message was read;
  a JMAP server's S/MIME verdict (RFC 9219 `smimeStatus`, `smimeErrors`, `smimeStatusAtDelivery`, `smimeVerifiedAt`) is kept and shown in the details (the verdict at delivery where it differs, and when it was last checked), and requests reading mail name the `smimeverify` capability;
  parts a server converted (RFC 4141 §8 `Content-Previous`, with `Content-Features`) are listed in the details.
  Search: `is:signed` (a Content-Type of multipart/signed or signed-data) and `is:verified` (JMAP's `hasVerifiedSmime`, RFC 9219 §4.2, where the server verifies;
  checked here on what other servers find, so only such servers' mail matches). The account's Settings checks its own domain's health, for accounts on other providers (Domain health;
  `manage::diagnostics::checks::check_domain`, also run by Diagnostics): SPF (RFC 7208: one `v=spf1` record, DNS-querying terms counted across `include`/`redirect` to the limit of 10, `ptr`, how it ends), DKIM keys (RFC 6376/8463: `k=`, key size, `p=` empty, `t=y`) under the selectors seen in the newest downloaded Sent mail's `DKIM-Signature` headers and in DMARC reports, then common ones (24 at most), where the domain asks for reports of failed signatures (RFC 6651's `_report._domainkey` TXT, optional; one with several records or bad tags is said to be unusable), DMARC (RFC 9989: the record found by its DNS tree walk, at most eight names from the domain up, `psd=` settling the organizational domain, several records at one name read as none;
  `t=y` is test mode and not enforcing, `np=` is shown, and RFC 7489's `pct=` is pointed out as dropped;
  `<domain>._report._dmarc.<rua host>` for report addresses whose organizational domain, found the same way, differs, RFC 9990 §4), MX (null MX, RFC 7505), MTA-STS, TLS-RPT (`_smtp._tls` TXT, RFC 8460 §3), DANE for the MX hosts (RFC 7672), BIMI (record, HTTPS SVG logo address, mark certificate verified) and WKD (the policy file and the address's key, checked for a usable key naming it).
  Lookups run several at once on the DNS runtime (`auth::txt_many`); the groups on threads of their own, going the account's network way.
- WebDAV: PROPFIND and PROPPATCH ask `Prefer: return=minimal` (RFC 8144); PUT asks `return=representation`, and the stored version sent back replaces what was written.
  A new resource refused its name (403/405/409) is POSTed to the collection's `add-member` (RFC 5995).
  Moving an event uses `REBIND` (RFC 5842) where the server lists `bind` (asked once per server, `dav::edit::classes`);
  there, the event editor's Also In adds the event to another calendar of the server with `BIND` (the same name, `Overwrite: F`;
  its listing's ETag read back) and takes it out of one with `UNBIND`, and deleting it deletes each binding: listings of one UID are bindings where their `resource-id` (RFC 5842 §3.1) is the same, else where they share a strong ETag (`caldav::bindings_of`);
  separate copies are left alone, and UNBIND is sent only for a binding with another.
  An event opened in the editor is locked where the server lists class 2 (`LOCK`, exclusive write, `Depth: 0`, `Timeout: Second-300`, owner "Picacho (user)";
  refreshed at half the timeout the server grants with an empty `LOCK` and `If: (<token>)`;
  `UNLOCK` when the editor closes, and for every lock held when Picacho quits, waiting at most three seconds).
  Held locks are also kept in `calendar_held_locks` (never backed up), and those a Picacho that ended without releasing them left are unlocked at the next launch.
  Tokens must be URIs safe in a header (`dav::locks::is_token`) and are kept by resource URL in `dav::locks` (at most 32): every request to a locked resource but LOCK and UNLOCK carries `If: <url> (<token>)`, and a 412 to such a request is sent once more without it (a 423 then means the request's own condition failed;
  success, that the lock was gone, which is forgotten). A 423 elsewhere is `dav::Locked`.
  Access control (RFC 3744: `acl`, `ACL`, `acl-principal-prop-set`, `principal-property-search`) shares calendars and address books (`caldav::share`, `carddav::share_book`;
  Settings → Calendar and Settings → Contacts, with people found by `principal-property-search` from the CalDAV or CardDAV principal).
  A calendar server's principals are searched and listed by `displayname` and CalDAV's `calendar-user-address-set`;
  a contacts server's never by CalDAV properties (`dav::PrincipalKind`): searched by `displayname` and SabreDAV's `email-address`, asked again by `displayname` alone where the server refuses that search (400, 403, 409, 422, 501), and listed with SabreDAV's `email-address` and CalendarServer's `email-address-set`.
  At most 500 principals are read from an answer, 32 addresses each, only those `plain_address` takes.
  Tasks (VTODO), notes (VJOURNAL) and contacts (CardDAV) are locked, bound and unbound as events are (`dav::edit`, `calendar_edits::EditItem`), in collections of the same server that take them (a calendar's `supported-calendar-component-set`, a writable address book);
  a task in several lists is listed once (`tasks::listed_once`, by UID, due date and rule, as the agenda lists events).
  Copy To sends `COPY` (RFC 4918 §9.8) to another collection of the same server, `Overwrite: F` and no `If-Match`, by the resource's own name, else (412) a new UUID name ending in `.ics` or `.vcf`, at most three names;
  `no-uid-conflict` (RFC 4791 §5.3.2.1, RFC 6352 §6.3.2.1) says the collection has it already.
  The copy's ETag is the answer's, else read back. A note not yet written to its server isn't locked, bound or copied.
- CalDAV and CardDAV with OAuth (`sync/oauth/dav.rs`): **Sign In with Browser** sends an unsigned `PROPFIND` (`Depth: 0`) to the server's start address (`dav::start_url`);
  a 401 whose Bearer challenge names `resource_metadata` (RFC 9728 §5.1) is read first, then `/.well-known/oauth-protected-resource` with the path after it, then without.
  The metadata (https only, at most 1 MB) must name a `resource` on the same origin whose path is the address answered at or above it (§3.3, §7.3), list `header` among its `bearer_methods_supported` where it lists any, and its first https `authorization_servers` whose metadata reads (`oauth::sso_metadata`, the issuer checked) is used, with its `scopes_supported` (at most 32, RFC 6749 §3.3 characters) and `offline_access` where the authorization server lists it.
  Without resource metadata, the server's origin is its own authorization server (`jmap_metadata`: RFC 8414 or OpenID Connect discovery, the issuer checked).
  Picacho registers as a native public client (RFC 7591, kept per registration endpoint), or uses the client id typed in the form (trimmed) where one is, which a sign-in service without a registration endpoint requires and signs in with PKCE S256, `state`, RFC 9207's `iss` and RFC 8707's `resource` (in the authorization and token requests and renewals) where the server named itself;
  the request is pushed first where the authorization server takes that (RFC 9126).
  Where it lists ES256 for DPoP, the tokens are bound to a key of the sign-in's own (RFC 9449, as for JMAP): `DavTokens::bind` makes the key known by the token (`dpop::remember`, at most 64 kept), so the calendar's and contacts' clients (`dav::Client::with_token`) send it as `DPoP` with a proof and answer `use_dpop_nonce` once.
  Otherwise only `Bearer` tokens are taken, at most 16 KiB each. The tokens, token endpoint, revocation endpoint, client id, resource and DPoP key are kept as JSON in the source's keychain entry (`DavTokens`), renewed with the refresh token from 120 seconds before they expire (one renewal at a time), and given up (RFC 7009) when the source is disconnected.
  A 401 to a Bearer request, or a renewal without a refresh token or refused (`invalid_grant`), is `AccessFailure::Authentication`: sign in again, asking for what the server wants where it says (RFC 9470, see single sign-on).
  Token exchange (RFC 8693, `oauth/token_exchange.rs`): before the browser opens, where the authorization server's metadata lists `urn:ietf:params:oauth:grant-type:token-exchange` in `grant_types_supported`, each organization account signed in with the same issuer (`Sso::issuer`, a trailing slash ignored, whose tokens aren't DPoP-bound) offers its access token as `subject_token` (`subject_token_type` and `requested_token_type` access tokens), with `resource` and the scopes, its own client authenticating.
  The first answer whose `issued_token_type` is an access token or JWT, and whose `token_type` is Bearer, is kept, naming the account (`exchanged_from`) and scope;
  without a refresh token it's exchanged again with the account's current token when it expires. If none is taken, the browser opens as before.
- CalDAV: calendars and address books taking only jCal/xCal or jCard/xCard (RFC 7265, RFC 6321, RFC 7095, RFC 6351, `sync/jcal.rs`) are read and written in that form, and so is the scheduling inbox (its `supported-calendar-data`, asked once per inbox).
  Calendar REPORTs send `CalDAV-Timezones: F` (RFC 7809); a TZID neither defined nor in the IANA database is fetched from the calendar home's `timezone-service-set` (TZDIST, RFC 7808, `sync/tzdist.rs`), or found by that name among the service's aliases (`find`) and renamed, and put in before reading;
  new calendars get `calendar-timezone-id` where the home lists `calendar-no-timezone`.
  `supported-rscale-set` (RFC 7529 §10.1) is read and checked. Working hours (RFC 7953 VAVAILABILITY) are kept on the scheduling inbox's `calendar-availability` and counted in one's own free/busy (Settings → Calendar: days, and from and until in this computer's zone, written as one weekly available period).
  One's own free/busy is each event calendar's free-busy-query REPORT (RFC 4791 §7.10), leaving out calendars whose `schedule-calendar-transp` (RFC 6638 §9.1, read with the calendar list) is `transparent`.
- iCalendar: `RSCALE` (RFC 7529) repeats in the Hebrew, Chinese, Islamic, Ethiopic… calendars with leap months and `SKIP`, by ICU4X's calendars (`sync/ical/rscale.rs`): every FREQ from SECONDLY to YEARLY, with WKST, BYWEEKNO (week 1 of the rule calendar's year is the WKST week holding four of its days), BYYEARDAY, BYHOUR, BYMINUTE, BYSECOND and BYSETPOS (picked by position, so a day of every second is never listed whole);
  one expansion goes through at most 500,000 candidate times and returns at most 5,000, and without COUNT the periods before the range are stepped over.
  `RDATE;VALUE=PERIOD` keeps each period's end (`Event::rdate_periods`; start/end or start/duration) and is written back as a period.
  Where RDATEs can only be times or dates (all-day events, Google Calendar's `recurrence`, the phone's calendar provider), a repeat whose length isn't the series' is written as a changed occurrence with that end instead (`ical::with_period_overrides`): a RECURRENCE-ID component, a Google instance, a provider exception.
  A leap second (`BYSECOND=60`) is no Unix time, so never happens (a rule of it alone repeats only at DTSTART);
  SKIP=BACKWARD moves a day counted from the end that falls before the 1st to the last day of the month before (RFC 7529 §4.1);
  at most 10,000 RDATEs are read per component. A calendar's own VTIMEZONE observances repeat YEARLY, MONTHLY, WEEKLY (with WKST) or DAILY (shorter FREQs as DAILY), by INTERVAL, COUNT (worked out once when read, as onsets, at most 20,000 years per calendar), BYMONTH, several BYDAY and BYMONTHDAY values (`BYDAY=SU;BYMONTHDAY=8,…,14`), BYSETPOS and UNTIL, at most twelve onsets a year each;
  an observance without a rule stays in force from its start, and a zone's onsets are worked out once per year read (at most 100,000 onsets kept).
  PARTICIPANT, VLOCATION, VRESOURCE, STYLED-DESCRIPTION and STRUCTURED-DATA (RFC 9073), LINK, CONCEPT, REFID and RELATED-TO's newer types and GAP (RFC 9253) are kept, shown in the invitation's details, and edited in the event editor's More Details where the calendar keeps iCalendar whole (CalDAV, Pinal): each item read keeps its lines, so one left as shown is written back exactly as it came, and new properties go before the kept sub-components;
  a STYLED-DESCRIPTION changed replaces the ones DERIVED from it, and the plain DESCRIPTION follows it unless that was changed too;
  a STYLED-DESCRIPTION given by address (VALUE=URI) is fetched only when asked (RFC 9073 §9.1, §10.1): `https` on its default port, from the internet alone, at most 512 KiB, HTML turned into text;
  VALARMs (RFC 9074): a reminder's UID, ACKNOWLEDGED and DEFAULT-ALARM (also Apple's X-WR-ALARMUID and X-APPLE-DEFAULT-ALARM) are kept with plain reminders and written back;
  one ACKNOWLEDGED at or after the time it goes off doesn't go off (a repeating event's next repeats still do);
  dismissing a reminder (its notification's Dismiss, or tapping it) sets ACKNOWLEDGED, and Snooze (10 minutes) acknowledges it and adds a VALARM at that time with RELATED-TO;RELTYPE=SNOOZE (§7: the original given a UID where it has none, an earlier snooze of it removed;
  a snooze acted on is removed); PROXIMITY reminders (ARRIVE, DEPART with their VLOCATIONs, CONNECT, DISCONNECT) are shown, never go off at their placeholder time, and are edited in More Details as RFC 9074 §8.2 writes them;
  a CalDAV calendar's `default-alarm-vevent-datetime` and `-date` (draft-daboo-valarm-extensions §11, the calendar's or else its home's;
  at most 16 KiB read) are its default reminders: an event's DEFAULT-ALARM reminders stand in for them as they are now, when it goes off and when it's written, new events get them marked so, one whose default reminder is taken off gets the ACTION:NONE default VALARM that says so, and Settings → Calendar → Default reminders sets them (PROPPATCH);
  VAVAILABILITY (RFC 7953) is read, written and turned into busy time.
- vCard: PRONOUNS, GRAMGENDER, LANGUAGE, SOCIALPROFILE (and X-SOCIALPROFILE), CREATED (RFC 9554), BIRTHPLACE, DEATHPLACE, DEATHDATE (RFC 6474) and CONTACT-URI (RFC 8605) are modelled, also in JSContact (`speakToAs`, `onlineServices`, anniversaries' `place`, `links` of kind contact);
  `DERIVED=TRUE` lines are never rewritten, `PHONETIC` ones aren't read as names, ADR's `LABEL` is the address shown and its RFC 9554 components stand in for an empty street.

Notes on messages (`manage/message_notes.rs`, `store_notes.rs`'s `message_notes` and `message_notes_gone`) are a `shared::ListKind` like follow-ups and snoozes, keyed by Message-ID (`<id>`;
a message without one is kept by its id here only): the METADATA entry `/private/vendor/tech.pinal.picacho/message-notes` on the inbox, or the note kind `message-notes` ("Picacho: notes on messages") in the Picacho folder.
Each note is at most 8 KB and an account's notes at most 2 MB together (so the list, written as ASCII JSON, stays inside the 8 MB a list is read up to);
a list from another computer with anything larger is refused before it merges. On an IMAP server with ANNOTATE, a note written while the server can't be reached goes in the list (empty text: a removal) and is written to the annotation when the message is next opened, then taken out of the list;
the annotation last read is kept (`message_note_cache`, at most 64 KB) for showing offline.

Team inboxes (`manage/team.rs`) keep a conversation's status and assignee as labels on each of its messages in the team folder, through `Change::Label` (IMAP and JMAP keywords, Gmail labels, Graph and EWS categories): `$TeamWaiting`, `$TeamResolved`, `$TeamAssignee=<address>`, the address lowercased with bytes outside `[a-z0-9.@_+-]` as `=XX` (at most 200 octets), read case-insensitively since JMAP lowercases keywords.
Old labels are taken off before new ones go on. The newest message with any of them says the state;
a newer message without them reopens a waiting or resolved conversation, written back as it's opened.
Internal notes on IMAP servers with METADATA are `/shared/vendor/tech.pinal.picacho/team-notes/<hash>` on the team folder (`<hash>`: 32 hex digits of the SHA-256 of the conversation's first Message-ID), a `Stamped` list of that conversation's notes and removals (note ids start with the hash), read and merged on open, written back merged when it differs.
On IMAP servers without METADATA (or once one refuses SETMETADATA there) the team folder keeps a note message itself: found by `UID SEARCH HEADER X-Picacho-Note team-notes` (else `KEYWORD $TeamNotes`), the newest 10 under 1 MB read and merged, and a new one APPENDed with `\Seen $TeamNotes` holding the folder's notes and every removal, then the ones read erased (left where that's refused, merged again next time);
read at most every two minutes unless notes changed here. A folder that doesn't keep `$TeamNotes` (PERMANENTFLAGS), or opened read-only, isn't written to;
the `team-notes` list in the account's Picacho folder is used instead, as on every other provider.
Every two minutes the window also writes back the state of conversations among each team folder's newest 500 cached messages (`carry_team_folder`).
Who is replying is `/shared/vendor/tech.pinal.picacho/replying/<hash>` on the folder, a JSON array of `{who, name, until}` renewed every minute and stale after three;
without METADATA a `$TeamReplying=<address>` label on the message answered, removed as the reply closes and at the next start.
Shared annotations need the folder's METADATA rights for every teammate; nothing is written under `/private` for teams.

The Notes view's notebooks (`manage/journal.rs`, `sync/caldav/journal.rs`) are kept on this computer (`local:…`) or are CalDAV calendars that take VJOURNAL (those listing it in `supported-calendar-component-set`, or listing none), in any calendar source whose server is CalDAV's own.
New notebooks there are made with MKCALENDAR for VJOURNAL alone. A notebook is read with a `calendar-query` for VJOURNAL (no time range), through `dav::read_collection`: nothing where its sync token or ctag is unchanged, else the changes by sync-collection and calendar-multiget, else whole;
at most 10,000 entries of at most 1 MB each, only hrefs in the calendar. Changes made here are kept at once (`journal_notes.state`: written, to write, to remove) and written before each read: PUT with `If-Match` (`If-None-Match: *` for a new entry, POSTed to `add-member` where the server won't take the name), DELETE with `If-Match`.
A 412 (`dav::Changed`) keeps the server's version (the notebook is read whole again) and writes the change made here as a new entry.
An entry is written back from what was read, replacing only SUMMARY, DESCRIPTION, CATEGORIES, URL, LAST-MODIFIED, DTSTAMP and SEQUENCE, so other apps' properties, components and time zones stay;
a new one also gets CREATED and DTSTART (a date). Notebooks no longer on the server are forgotten unless they hold changes still to write;
those of a source removed go with it. A repeating entry (RRULE or RDATE on the VJOURNAL) is read as a repeating event (`caldav::journal_occurrences`: the VJOURNALs read as VEVENTs, EXDATE and EXRULE left out, at most 400 entries from two years back to a year ahead), each entry with its override's SUMMARY and DESCRIPTION where it has one;
an entry given its own text (`journal_with_occurrence`, `Backend::edit_note_entry`) changes its override, or gets one after the last VJOURNAL (RECURRENCE-ID and DTSTART written as the series' DTSTART is), the rest of the resource as it was.

A zero-access Pinal account's sealed calendars keep notebooks the same way once **Notes** is turned on for its calendar source (`calendar_notes`, off by default;
`manage/journal_pinal.rs`): calendars whose `components` list VJOURNAL (or nothing) are notebooks, read through `/v1/dav/za/collections/{id}/objects?since=` from the sync token last read (nothing where the collection's token is unchanged;
a token the server no longer knows reads it whole), each entry opened here; writes are sealed here (`za_dav_put`: the collection's folder key where it has one, the UID only as `hash_uid`, `comp` VJOURNAL) and conditional (`ifMatch`, `ifNoneMatch: *` for a new random name;
DELETE with `If-Match`), a 412 handled as CalDAV's. New notebooks are collections made with `components: VJOURNAL`, renamed with PATCH and deleted with DELETE.
The account's calendar sync lists a notes-only collection without reading it, and never makes it where new events go.
Turning Notes off writes what waits first (and stays on where it can't), then forgets the source's notebooks on this device;
the account's stay.

A Proton account's tasks and notes are kept in its Proton Drive (Proton Calendar takes events alone), each turned on apart for its calendar source (`calendar_drive_tasks`, `calendar_notes`;
off by default; `manage/proton_pim.rs`, `sync/proton/drive_pim.rs`), through the bridge's Drive client, which encrypts names, contents and revisions on the device.
Task lists are folders in `Picacho/Tasks`, notebooks folders in `Picacho/Notes` (both made where missing);
each task or note is a file of its own there, one iCalendar object (`text/calendar`) named by a hash of its UID (the first 16 bytes of SHA-256, hex, `.ics`), so devices name it alike.
A sync lists the folders and their files and downloads only files whose active revision isn't the one read (at most 200 folders, 10,000 files a folder, 1 MiB a file).
A change is a new revision, written only where the file's active revision (asked again first) is still the one read;
a new item is a new file, refused where its name is taken (2500); a removal moves the file to Drive's trash, only at the revision read (gone already is done).
A refusal, or a revision no longer current (2000) or gone (2501), is `dav::Changed`: a task's save fails as a CalDAV 412 does, and a note's change is kept beside Drive's as one of its own.
A task moved to another list is a new file there and the old one trashed. Turning Tasks on makes a first list where Drive has none;
turning it off sends changes made offline first (and stays on where it can't), then forgets the source's lists and tasks on this device.
Proton's own apps don't show these files.

Notebooks on this computer travel with encrypted Settings Sync's Notebooks group (`manage/journal_share.rs`, `settings_sync_notebooks.rs`): a sealed `shared::ListKind` like the other encrypted groups, under the METADATA entry `/private/vendor/tech.pinal.picacho/notebooks-sealed`, or the note kind `encrypted-notebooks` ("Picacho: notebooks (encrypted)") in the Picacho folder of the Settings Sync account, so any account but POP3 carries it (Gmail's and Microsoft's APIs, Exchange, JMAP, iCloud's IMAP, Proton).
Entries are `nb:<id>` (a notebook's name, stamped when it was made or renamed here, `Notebook::changed`) and `note:<notebook>/<uid>` (the note's entry without its server's iCalendar source, stamped with its LAST-MODIFIED in milliseconds;
two entries with the same stamp, changed on two computers within a second, are settled by `Stampable::wins_tie`, the greater as JSON, the same way on each).
Notes and notebooks removed here leave removals (`notebooks_shared_gone`, kept 60 days, at most 5,000) stamped after their last change.
What merges is applied as changes, never the whole list: a note changed here since is newer and stays, one removed here since isn't brought back (its removal is looked at again under the same lock edits take).
A note arriving for a notebook not here makes the notebook again (stamped removal + 1), and a notebook removed elsewhere that still holds notes is kept (stamped removal + 2, so its name wins over one made again elsewhere);
where taking the merge leaves the list here other than what was written, it's shared again at once.
The newest notes go, as many as fit in 2 MB deflated (counted as they're deflated, newest first, with 96 KB of slack;
at most 12 MB as JSON): written out as base64 that stays inside Microsoft Graph's 4 MB request, the note's text going in a JSON body, and the 8 MB a list is read up to.
How many fit is kept for the notes' revision, so the list isn't deflated at every look;
the rest are counted for Settings (`shared_notebooks_left_out`); a list with an entry out of bounds (a title past 1 KB, text past 256 KB, more than 32 tags, a key not of a notebook on this computer, a stamp not the note's) is refused before it merges.

CalDAV and CardDAV also make calendars (MKCALENDAR) and address books (extended MKCOL) in the user's home set.
They read open tasks with a VTODO query (`COMPLETED` not defined), keep VALARM reminders (shown as notifications once, up to a day late), and ask free/busy of the scheduling outbox (a VFREEBUSY POST, RFC 6638 §5).
Cards keep ADR, BDAY, PHOTO and groups (vCard 4's KIND/MEMBER, written as Apple's X-ADDRESSBOOKSERVER-KIND/-MEMBER, which vCard 3 servers keep).
Labels (TYPE, PREF), KEY, LOGO, SOUND, GENDER, CATEGORIES, ROLE, GEO, TZ, LANG, FBURL, CALURI, CALADRURI, CLIENTPIDMAP, names in other languages (ALTID), RFC 6715's EXPERTISE, HOBBY, INTEREST and ORG-DIRECTORY, and JSPROP are read and edited too (`sync/carddav/fields.rs`);
a line is rewritten only where its value or labels changed, and one rewritten in place of another keeps that line's PID (RFC 6350 §7).
Another form of a value (a later line of the same property and ALTID) goes with its value: kept while it is, dropped when it changes.
Parameter values written are caret-escaped (RFC 6868). A line added to a card that has PIDs gets one of Picacho's (`fields::PidMaker`): its source is the CLIENTPIDMAP entry for `PICACHO_CLIENT` (added after the card's highest source id where missing), its local id past every one used with that source;
CLIENTPIDMAP lines are never removed. JMAP cards map these properties to JSContact by RFC 9555 (`sync/jscal/card_fields.rs`): labels as `contexts`/`features`/`pref`, ALTID names as `localizations`, `cryptoKeys`, `media` logo and sound, `keywords`, `titles` (TITLE and ROLE), `nicknames`, `links` (URL, and CONTACT-URI as kind contact), `onlineServices` (IMPP marked by its `vCardName`, the rest social profiles), a `wedding` anniversary, `relatedTo`, GEO and TZ as an address's `coordinates`/`timeZone` (an address of their own where none has them), `preferredLanguages`, `calendars`, `schedulingAddresses`, `personalInfo`, `directories`, GENDER in `vCardProps`, and JSPROP as top-level vendor properties (`domain:name`);
only what changed is patched, and in these maps an entry that stays keeps its id and what else it says (`put_list`). Google (People's `genders`, `calendarUrls`, `occupations`, `skills`, `interests`, `locales`, typed fields), Microsoft Graph (phone and address slots by label, `categories`, `profession`) and EWS (the same, `PhysicalAddresses`, `Profession`) keep what they have fields for natively and the rest as `fields::Extras` JSON, at most 16 KB: Google's `clientData` key `picacho.card` (other apps' entries kept as read, `Card::service_data`), and Exchange's named property `PicachoCard` in PS_PUBLIC_STRINGS (Graph's `singleValueExtendedProperties`, EWS's `ExtendedProperty`, read with the contact's MIME).

## S/MIME signature and encryption algorithms

Which algorithms go in signed and encrypted mail, beside the RSA and ECDH that S/MIME has had.
The code is described in `docs/architecture/smime-algorithms.md`.

- Ed25519 signatures (RFC 8419) and ML-DSA-44, 65 and 87 signatures (RFC 9882) use the pure modes, with no context string.
  Signed attributes are always sent, the digest is SHA-512 (RFC 8419 §3.1 requires it, RFC 9882 §3.3 has everyone support it), and neither algorithm identifier has parameters; `micalg` is `sha-512`.
  ML-DSA signatures also carry CMSAlgorithmProtection (RFC 6211), as RFC 9882 §4 recommends.
- Received ones are checked with signed attributes or without.
  Refused: a signature algorithm that isn't the key's or has parameters, Ed25519 with a digest other than SHA-512, a CMSAlgorithmProtection naming other algorithms, and a content type, digest or protection attribute given twice.
  ML-DSA is taken with any SHA-2, SHA-3 or SHAKE digest RFC 9882 Table 1 lists, even one shorter than its parameter set calls for (RFC 9882 §3.3 leaves that to the receiver); without signed attributes its digest algorithm is ignored, as that section requires.
  A NULL parameter on SHA-512 is taken (RFC 5754 §2).
- X25519 recipients (RFC 8418) get a KeyAgreeRecipientInfo each, with an ephemeral key of its own, HKDF with SHA-256 and AES-256 key wrap, and no ukm (§3.2 makes it optional; Bouncy Castle 1.86 leaves it out as HKDF's salt, against §2.2, and couldn't read a message with one).
  X448 ones get HKDF with SHA-512.
  Read: HKDF with SHA-256, SHA-384 or SHA-512 and the ANSI X9.63 KDF, AES-128, 192 and 256 key wrap, with a ukm or without. An all-zero shared secret is refused (§2).
- ML-KEM-512, 768 and 1024 recipients (RFC 9936) get a KEMRecipientInfo (RFC 9629) each, with HKDF with SHA-256 and AES-256 key wrap. The content is always AES-256.
- Key usage, where a certificate gives it: keyEncipherment for ML-KEM (RFC 9629 §3), keyAgreement for X25519 (RFC 8410 §5), digitalSignature or nonRepudiation for signing.
- A message that can't be opened says only that: a wrong key, a changed ML-KEM ciphertext (which gives another secret, not an error), a key that doesn't unwrap and bad padding aren't told apart.
- Someone's ML-KEM certificate is used before any other of theirs that is current; then the one valid longest.
  An unvouched-for certificate is never learned beside one already kept for encrypting to that address.
  A vouched-for signer's SMIMEEncryptionKeyPreference (RFC 8551 §2.5.3) for another kind removes a kept ML-KEM one only when the message was signed after that certificate began and after they last asked for it.
- Your own signatures name your ML-KEM certificate in SMIMEEncryptionKeyPreference where you have one, and carry your other encryption certificate as well, for those who can't use the first.
- SMIMECapabilities lists Ed25519 and, where the OpenSSL linked has it, ML-DSA; X25519 (RFC 8418 §8, with either key wrap) and ML-KEM (RFC 9936 §2.4) only when the message carries a certificate of yours of that kind.
- Content is encrypted with AES-256 GCM where every recipient is known to prefer it to AES-256 CBC, and with AES-256 CBC otherwise.
  Nothing weaker is sent, whatever a recipient lists.
  What someone prefers comes from the SMIMECapabilities of their signed mail (RFC 8551 §2.7.1), kept for each certificate, or from the certificate's own smimeCapabilities extension (RFC 4262).
- The list from signed mail is used over the certificate's (RFC 4262 §3: not where more reliable information is available), unless it was signed before the certificate's notBefore: the extension says what was so at issuance (§4), so it is then the newer of the two.
  A list learned under another certificate of the same person isn't compared: RFC 8551 §2.7.1 keeps lists by public key, and the other certificate may be one nobody vouches for.
- The extension is ignored, and the certificate still used, where it is given twice (RFC 5280 §4.2), marked critical (RFC 4262 §2 forbids it), longer than 4096 octets or malformed.
  Algorithms Picacho doesn't know are passed over.
  The key encryption (RSA, ECDH, X25519, ML-KEM) follows from the certificate's key, not from the list.
  Picacho issues no certificates and makes no certificate requests, so it never writes the extension.

## Signed documents and the EU's trusted lists

What **Check Online** asks for a signed attachment (`manage/esign.rs`; the code is described in `docs/architecture/document-signatures.md`).
Nothing here runs while mail is read or synchronized.

- Revocation: OCSP (RFC 6960), then the certificate's CRL distribution points (RFC 5280 §4.2.1.13), as for S/MIME signers, for the signer, a timestamping authority and the authorities above them.
  At most three addresses of each kind for a certificate, and nothing is begun after a minute; an address that failed isn't asked again.
- `https://ec.europa.eu/tools/lotl/eu-lotl.xml`, the EU's list of trusted lists (ETSI TS 119 612), any pivot LOTL it names since Official Journal C/2026/1944 or a later notice it led to, and the list of one country: the C of the signer's certificate's issuer, or of a timestamping authority (ETSI TS 119 615 PRO-4.4.4-01, PRO-4.6.4-02; GR is EL, and GB is UK, whose last list the EU still has).
  Once downloaded, the LOTL is asked for at the address it gives for itself.
- A list is at most 32 MB, over HTTP or HTTPS (Slovakia's is on HTTP), with three redirects and 60 seconds.
  Its signature, not the connection, vouches for it.
- One kept under a day ago isn't downloaded again.
  Out of reach, one still before its NextUpdate is used.
  A download with a lower sequence number, past its NextUpdate or not signed by who may is passed over.

## Reference implementation review

Reviewed these pinned upstream sources on October 26, 2026 (no upstream source was copied into Picacho):

- [Thunderbird nsImapMailFolder.cpp, 689401a](https://github.com/mozilla/releases-comm-central/blob/689401a6977ae564a80f26155531ddee73073758/mailnews/imap/src/nsImapMailFolder.cpp): `HandleUidInvalidation` discards old-generation linkage, and header completion controls persistent synchronization progress. Picacho similarly rejects stale identities and commits only validated snapshots.
- [Thunderbird Pop3Client.sys.mjs, 689401a](https://github.com/mozilla/releases-comm-central/blob/689401a6977ae564a80f26155531ddee73073758/mailnews/local/src/Pop3Client.sys.mjs): download incorporation completes before UIDL state advances; write failures abort incorporation. Picacho makes its body and UIDL identity one database transaction.
- [NeoMutt imap/message.c, 3a2e4b6](https://github.com/neomutt/neomutt/blob/3a2e4b6eb03c0439ffcac34c157a021a0d710dc1/imap/message.c): body cache keys include UIDVALIDITY, and header retrieval explicitly handles expunges and vanished messages.
  This informed Picacho's generation checks and SEARCH/FETCH race tests. NeoMutt's incremental synchronization is more extensive and remains a useful next reference.

## Live CalDAV and CardDAV checks

`live_caldav` and `live_carddav` (ignored unless named) run against a real server: they make calendars (one with a time zone), save, read, sync and move an event between them, save a contact with RFC 9554 and RFC 6474 fields and read it back, then remove what they made.
On November 28, 2026 both passed against Radicale 3.9.2 and Xandikos 0.4.11 (neither has WebDAV ACL, so sharing wasn't exercised).
Sharing by invitation, invitations received, delegates and WebDAV Push are tested against recorded answers in each dialect (`sync/dav/sharing_tests.rs`, `proxy_tests.rs`, `push_tests.rs`, `sync/caldav/proxy_tests.rs`), not yet against a live Nextcloud, SabreDAV or Apple server: `live_dav_sharing` (ignored unless named, `PICACHO_LIVE_SHARING=url,user,password,someone`) does so.

```sh
PICACHO_LIVE_CALDAV=http://127.0.0.1:5232/,user,password \
PICACHO_LIVE_CARDDAV=http://127.0.0.1:5232/,user,password \
  cargo test --locked live_ -- --ignored
```

## Reproduce the independent-server comparison

Install Dovecot **2.4**, its IMAP/POP3 workers, Python 3 and OpenSSL. No system daemon or credentials are needed. On Linux, an extracted installation can also be selected using `PICACHO_DOVECOT_PREFIX` (the prefix containing `bin/doveconf` and `lib/dovecot`). Then run:

```sh
cargo test --locked dovecot_matches -- --ignored --test-threads=1
```

`scripts/local-mail-server.py` creates a temporary Maildir, generates a certificate, binds ephemeral loopback TLS ports and launches unprivileged Dovecot workers.
The TLS gateway accepts synthetic fixture logins; Dovecot implements mailbox commands.
`PICACHO_FIXTURE_CAPABILITY` (`IMAP4rev1`, say) has it offer fewer extensions, which `dovecot_matches_without_its_extensions` uses to check what Picacho does without them.
This checks protocol interoperability, not Dovecot's authentication daemon. Production certificate verification stays enabled;
only test builds accept the fixture's certificate.

The Rust test compares Picacho with Python's independent `imaplib`/`poplib` clients: UID sets, raw-message SHA-256 hashes (including dot unstuffing), server flags, atomic moves, repeated POP3 downloads and local-folder preservation.
It closes the gateway and cleans up temporary workers/mail afterward. This is an operational server/client-library comparison, not a full Thunderbird or NeoMutt UI comparison.
No live provider, external recipient or real mailbox is involved.
