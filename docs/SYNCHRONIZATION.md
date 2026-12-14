# Synchronization contracts

Sync implements the wire protocols; Manage owns cache policy and per-account serialization. The cache is useful offline and is not evidence that a remote command succeeded. New protocol work should preserve these rules.

## Identities and snapshots

An IMAP identity is `(account, remote mailbox, UIDVALIDITY, UID)`. Never use message sequence numbers as persistent identities. A missing or zero UIDVALIDITY is an error. Opening, downloading, or modifying cached mail selects its mailbox and checks the generation before using its UID. A completed snapshot invalidates previous generations across standard, custom and virtual Starred views, including their raw bodies.

SEARCH describes the entire retention window. Only the newest requested headers need to be fetched (and only those not already cached; cached ones get a flags-only FETCH); older cached messages within that window remain. FETCH may contain unsolicited flag updates. Only requested UIDs with actual headers become summaries. If requested headers are missing, repeat SEARCH: confirmed expunges can be reconciled, while omitted but still-present messages fail the snapshot and preserve the cache. A new message arriving after SEARCH is picked up on the next refresh.

One mailbox's header updates, old-generation removal, flag clearing and reconciliation commit in one SQLite transaction. Failure rolls the transaction back. Starred synchronization clears stale stars in that source mailbox, rather than deleting unrelated non-starred messages. Database failure tests deliberately abort writes after reconciliation has started.

POP3 uses `(account, UIDL)`, never the session's message number. Validate the entire UIDL response before retrieving mail: numbers must be positive and unique; identities must be unique, printable ASCII and 1–70 bytes. Sort by message number, since response row order is not guaranteed. Save the summary and raw bytes atomically. A cached identity without raw bytes is repaired by downloading again while preserving local folders/read/star flags. Interrupted downloads never create a completed identity. Originals remain on the server unless the account removes them (`SyncSettings::pop_delete_after_days`, `pop_delete_with_local`; both off by default). Then `DELE` is sent only for messages whose summary and raw source are committed, after the check's downloads are saved, and the deletion counts only once `QUIT` is confirmed (RFC 1939's UPDATE state); a failure before that leaves every message on the server, and the next check decides again. DELE is never replayed within a session. Ages count from when a message was first seen downloaded here (`pop_downloaded:<account>`), not from its date, so turning the setting on never removes older mail at once.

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
- Removals: without QRESYNC there is no list of expunged UIDs, but the count
  shows them. If EXISTS is not the old count plus the new messages, the check
  falls back to the full SEARCH snapshot above, which reconciles them.

The full snapshot also runs on the first check, after UIDVALIDITY or the sync
window changes, without UIDNEXT, or when more new mail arrived than a check
lists (the catalog lists the rest). A confirmed MOVE lowers the source's saved
count, so moving mail does not force the next check into a search. An
unchanged mailbox costs one SELECT.

## Connections

Each account keeps one signed-in IMAP connection (`connection.rs`), taken by
an operation under the account lock and put back when it succeeds. A failed
operation drops it. A connection idle for 20 seconds is checked with NOOP
before use, so STORE/MOVE (never replayed) are not sent on a closed one; after
ten idle minutes it is replaced. The mailbox list (LIST) is read once per
connection except by sync, which refreshes the folder list, and a mailbox stays
selected between operations. Replacing an account's sign-in or removing it
signs the connection out.

## Server extensions

After signing in, a session sends `ID` where offered and turns on
`COMPRESS=DEFLATE` (raw deflate in both directions above TLS,
`sync/stream.rs`); neither is required. `CAPABILITY` decides the rest:

- `SPECIAL-USE`: LIST asks servers to mark standard folders by role
  (`RETURN (SPECIAL-USE)`), rather than guessing from names.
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
  the folder list's own shape decides.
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
- `QUOTA`: `GETQUOTAROOT INBOX` reports storage for Settings. Settings → account → Storage limits (servers listing `QUOTASET`) lists the inbox's roots, asking `GETQUOTA "root"` for one the GETQUOTAROOT reply names without its limits (at most 16 roots), and sets a root's storage with `SETQUOTA "root" (STORAGE n MESSAGE m)`, its MESSAGE limit kept (SETQUOTA replaces every limit), then reads it back. Folder sizes (`STATUS=SIZE`) ask `DELETED` too where the server lists `QUOTA=RES-MESSAGE` (or speaks IMAP4rev2) and `DELETED-STORAGE` (in KiB) where it lists `QUOTA=RES-STORAGE` (RFC 9208 §4.2; Picacho-Patches' imap-proto 0015, `reads_status_deleted`); a server answering BAD to them is asked `SIZE` alone for the rest.
- `APPENDLIMIT`: drafts and sent copies larger than the server keeps are not
  uploaded.
- Labels: Gmail's `X-GM-LABELS` (fetched with headers and flags, set with
  `UID STORE ±X-GM-LABELS`), else keywords among `FLAGS` (set with
  `±FLAGS.SILENT`, refused where `PERMANENTFLAGS` lacks `\*`). System
  keywords (`$Forwarded`, `$MDNSent`, junk markers…) aren't shown. Labels
  travel in the server's form; Gmail's are modified UTF-7 like folder names.
- Pins (`manage/pins.rs`): Pin to Top is the `$Pinned` keyword
  (`sync::imap::PINNED_KEYWORD`; no registered keyword says so), read with
  the flags and set with `UID STORE ±FLAGS.SILENT ($Pinned)` in the message's
  own mailbox, so a pin belongs to its folder. It isn't a label and can't
  be made one. Where the mailbox won't keep it (`PERMANENTFLAGS` without
  `\*`, `[READ-ONLY]`, or MYRIGHTS without `w`), the pin is kept on this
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

- `THREAD` gives recent mail conversation ids (`t:` ids, within a mailbox), by the best algorithm the server lists: `THREAD=REFS` (References and In-Reply-To alone), else `THREAD=REFERENCES`, else `THREAD=ORDEREDSUBJECT` (base subjects alone, RFC 5256 §2.1: unrelated mail of the same subject joins); Gmail's `X-GM-THRID` and OBJECTID's `THREADID` come with headers and are permanent. Those two are searched for (`THREADID`, `X-GM-THRID` search keys; the `thread:` term): the reader completes an open conversation with its messages in Inbox, Sent, Archive and the folders it's listed in here (`Store::thread_folders`, by the covering index `server_thread_folders`; every folder with `MULTISEARCH`; Gmail's All Mail), and Show Whole Conversation searches All Mail's folders for it (`manage/server_thread.rs`). `PREVIEW (LAZY)` (RFC 8970 §3.1) fills snippets before bodies download where the server has them made, NIL leaving it to the body; `SAVEDATE` is kept. `METADATA` provides the server's `/shared/comment` and `/shared/admin` notes and stores snooze times.
- `NOTIFY`: the inbox watcher asks for every personal mailbox's changes.
- Subscriptions: folders made, renamed and deleted are subscribed to and unsubscribed from with them. A folder's **Subscribed** check sends `SUBSCRIBE` or `UNSUBSCRIBE` (a refusal is said, not ignored), then lists the folders again; Settings → account → Folder subscriptions reads `LSUB` (a rev2-only server's `LIST (SUBSCRIBED) "" "*"`). Each listing with LIST-EXTENDED asks `RETURN (SUBSCRIBED …)`, so every folder says whether it's subscribed to (`RemoteFolder::subscribed`); without it, `LSUB` is asked with the listing only for **Only subscribed folders**, and otherwise when Settings shows the list or after a change. Folders not subscribed to are kept in the folder list (`custom_folders`) for the window to leave out under Only subscribed folders, as JMAP's are; All Mail's checks and searches leave them out then (`shown_folders`). Offline, a change is queued (`SubscribeFolder`) and sent with the next connection.

`imap-proto` doesn't model NAMESPACE, QUOTA, MYRIGHTS, ID or ENABLED replies,
and `imap` 2.4 mistakes any untagged line it can't parse for the server
leaving; the patched `imap-proto` keeps them as text (`Response::Other`). Its patch 0004 in [Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/vendor-split-dev/imap-proto) adds ESEARCH, SORT, THREAD, VANISHED and the extension FETCH attributes. Patch 0008 keeps such a reply's literals (RFC 9051 §4.3) whole, with the lines they span, so a NAMESPACE prefix or an ID value sent as a literal is read, not taken for the next response; a literal that isn't UTF-8 comes as `Response::OtherBytes`, read with its bad bytes replaced (`other_lines`). Patch 0009 reads STATUS's `APPENDLIMIT` (RFC 7889); patch 0015 STATUS's `DELETED` and `DELETED-STORAGE` (RFC 9208); patch 0016 passes over LIST's extended data (RFC 5258 §6). The patched `imap` crate's patch 0004 signs a `Session` in again (`Session::authenticate`, `Session::login`) and gives its stream (`get_ref`), for UNAUTHENTICATE. The patched `imap` crate (its patch 0001) reads each response whole, by its literals' sizes, and parses it once; upstream parsed it again after every line, which a reply with many literals made take hours.

## Push (IDLE)

Each IMAP account whose server offers `IDLE` has one more connection
(`manage/watch.rs`), outside the connection pool and the account lock. It
opens the inbox read-only (`EXAMINE`) and waits in IDLE, renewed every nine
minutes. Any change it hears makes Display run the regular inbox check, so
the cache only changes under the usual rules. While waiting, the wire allows
reads to wait for the IDLE period instead of its usual limits; sending
anything restores them. Stopping a watch closes its socket from another
thread. Failures back off from 30 seconds to 15 minutes (the longest for
rejected sign-ins and server limits) and trigger a check, since mail may
have arrived meanwhile. Polling continues as the fallback.

## Drafts

`Backend::sync_drafts` pairs local drafts with the server's Drafts folder
(`\Drafts`, or by name). Each uploaded copy carries an `X-Picacho-Draft`
header with the draft's id, and the draft records its copy's mailbox,
UIDVALIDITY and UID plus a fingerprint of what was uploaded. In order:

1. Copies of drafts sent or discarded here (queued by `discard_draft`, which
   reads the stored draft since a composer's copy may predate an upload) are
   removed with the safe expunge above.
2. A local draft whose copy is gone is deleted if unchanged since upload (it
   was sent or deleted elsewhere); a changed one uploads again.
3. Server messages no local draft claims (by UID or header id) become drafts,
   with recipients, Bcc, Reply-To, threading headers, text and attachments
   (saved under `draft-files/` in the data directory).
4. Drafts not uploaded in their current form are appended (`\Draft \Seen`);
   the new copy is found as the UID that appeared, and earlier copies of the
   same draft (by UID or header id) are removed. If a composer saved a newer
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
- JMAP and Proton read the text alone (`read_jmap_parts`,
  `read_proton_parts`) of mail listed with attachments.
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
  `multipart/mixed` as if it did), is encrypted, has a part the service
  gives no id for, has text past 16 MB or a truncated body, or more than
  500 files. Links to files kept elsewhere (OneDrive) aren't files of the
  message. A message larger than one answer may carry whole (about 48 MB
  through Gmail, 64 MB through Graph, 120 MB through EWS) is read this way
  when opened, and its attachments download when saved.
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
it needs the patched `imap-proto`
([Picacho-Patches](https://github.com/pinaltech/Picacho-Patches/tree/HEAD/imap-proto)).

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
- Read-only mailbox synchronization retries once on a fresh connection after a transient I/O failure, with a 250 ms delay. Protocol rejection, malformed responses, authentication rejection and certificate failures are not automatically replayed. The normal polling schedule or an explicit refresh can try again later.
- UID STORE/MOVE are never automatically replayed. Bulk changes use at most 200 UIDs per command; each acknowledged chunk commits immediately. If a later command fails, earlier confirmed changes remain. Display reloads confirmed cache state after a failed bulk operation.
- A disconnect after an acknowledged operation during LOGOUT/QUIT does not turn success into failure. POP3 cleanup has no pending deletions.
- SMTP acceptance is the send boundary. Filing a sent copy or cleaning up a draft cannot make an accepted message appear unsent. No automatic SMTP resend is attempted. If the server accepts DATA but its final reply is lost, delivery is ambiguous; exactly-once delivery cannot be guaranteed by SMTP.

## Gmail API and Microsoft Graph

An account with `api` set reaches Gmail or Microsoft 365 through their APIs alone. Rows are keyed by the provider's message id (`{account}:gmail:{id}`, `{account}:graph:{id}`), which survives moves (Graph is asked for immutable ids with `Prefer: IdType="ImmutableId"`), so a move changes a row instead of removing and re-listing it.

- Gmail: a sync first applies the mailbox's history since the saved `historyId` (only rows cached here are read again; deleted messages are removed); where Gmail no longer keeps that history (404), the cached rows of the mailbox being synced are read again. Then the newest `limit` ids of the mailbox are listed (a label, or a search for Archive: `-in:inbox -in:trash -in:spam -in:drafts -in:sent -has:userlabels`) and only those not cached are read, in batches of 50 through Gmail's batch endpoint, from their headers (`format=metadata`). Cached rows in the listed range that weren't listed are asked about: moved (their row changes) or gone.
- Pins (Graph and EWS): Pin to Top is Exchange's own, as Outlook pins: PR_RENEW_TIME (`SystemTime 0x0F02`, PidTagRenewTime) at 4500-09-01, which Outlook sorts by (PR_RECEIVED_OR_RENEW_TIME), so pins made in Outlook show here and the other way. A renew time from the year 4000 on is a pin (`sync::graph::pinned_time`). Graph can't remove an extended property, so unpinning sets it back to the message's arrival; EWS removes it (`DeleteItemField`). The property moves with an item, so a pinned message moved elsewhere is unpinned first.
- Graph: a listing carries everything a row shows (read, flagged, categories, last verb, size from PR_MESSAGE_SIZE, Exchange's pin), so a sync lists the newest `limit` messages of the folder and asks only about cached rows that weren't listed, in JSON batches of 20.
- Requests turned away for going too fast inside a batch are retried twice; a 429 or 503 reports `[THROTTLED]`, pausing background work as for IMAP. A refused token (401) drops the session and marks the account's sign-in as needing attention.
- Sending: Gmail's `messages/send` and Graph's `sendMail` take MIME with a Bcc header the provider removes; both file the message in Sent. Encrypted mail with Bcc is refused, as for Proton.
- Push: neither API's push (Gmail's Pub/Sub, Graph's webhooks) reaches a desktop app (Exchange Server's streaming does: see below). A watcher asks every 30 seconds for something that changes with the mailbox (Gmail's `historyId`; the inbox's counts and newest change at Microsoft) and says the inbox changed when it does; the regular sync then reads what changed.
- Push on iOS (Graph, `manage/graph_push.rs`, `docs/PUSH.md`): the inbox is subscribed to change notifications (`/subscriptions`: `created` messages of `me/mailFolders('inbox')/messages`, a random `clientState`, 4200 minutes) with an endpoint of Picacho's push relay as `notificationUrl` (`Kind::Graph`, under the account's random token); the relay echoes Graph's validation token and passes each notification on through APNs without its contents, and the Notification Service Extension checks the account. A subscription within a day of expiring is extended (`PATCH`), one Graph no longer has (404) made again, one to another endpoint deleted first; turning instant notifications off deletes them.
- Exchange calendars: the range is read with `calendarView`; occurrences of a series are grouped by `seriesMasterId` and their series read in one batch, its `recurrence` becoming an RRULE in its own zone (`originalStartTimeZone`, Windows names translated). Exceptions become overrides keyed by `originalStart`, and occurrences the rule expects but Exchange no longer lists become EXDATEs (within two hours, for daylight saving). Saving a series sends its rule only where it changed (sending it again would drop Exchange's exceptions); a changed or cancelled occurrence is found by `instances` around its original start and patched or deleted.
- Scheduled sending (Graph): a draft with PR_DEFERRED_SEND_TIME (`SystemTime 0x3FEF`), sent at once; Exchange holds it until then.
- Import and sent copies (Graph): made as items from their parts with PR_MESSAGE_FLAGS set (no MSGFLAG_UNSENT) and the dates in PR_CLIENT_SUBMIT_TIME and PR_MESSAGE_DELIVERY_TIME, so they aren't drafts; signed or encrypted ones go as MIME.

## Tuta

- Identity: a mail's `IdTuple` (`{account}:tuta:{list}/{element}`), unchanged by moves; folder from its mail sets (system kind or custom folder), labels from label sets; thread `tuta:{conversation list}`.
- Listing: a folder's mail-set entries, newest first, 100 a request (`folder_mails`); cached rows within the listed range that weren't listed are loaded by id, and removed when Tuta no longer has them.
- Changes: read state, moves (system folders by kind, custom folders by id), labels, answered/forwarded (reply type), permanent delete. Stars, receipts and pins are local. Changes made offline queue and replay first.
- Sending: the raw message goes through the library's submission pipeline (draft, then send; confidential when every recipient has Tuta keys). Copies sent through another server are imported into Sent; the import is asynchronous, so the copy appears with a later sync.
- Push: the account's watcher holds Tuta's event channel (§9) open, through the account's proxy (`ProxyConnector`). Each batch says which folders gained or lost entries and which mails changed; those mailboxes are announced, and calendar events or contacts changing mark the account's PIM sources to be read again (`jmap_push::note_pim`, `refresh_pushed_pim`). The last batch per group is kept across reconnections, so batches missed meanwhile arrive first. A channel that fails three times within a minute gives way to asking for the inbox's newest entry every 30 seconds (`mailbox_signature`). While Picacho doesn't run, a push relay that follows Tuta's notification stream (SSE) for a push identifier of this device tells it to check the account (`tuta_push`, `docs/PUSH.md`).
- Drafts: as Proton's (`tuta:{list}/{element}` remote ids); a draft changed here is uploaded as a new draft and its old copy deleted.
- Snoozes and notes: Picacho/Snoozed and Picacho at Tuta. A note is replaced only once Tuta filed the new one (imports are asynchronous).
- Calendars: each calendar group the user is a member of (`tuta:{group}`), named by its group info, coloured by the user's settings root ({M}#972 group settings, written back when a colour is chosen here); events in the shown range (repeating and long ones always), grouped by UID into the series and its changed occurrences, exchanged as iCalendar (`calendar::ics`), versioned by the export's digest without `DTSTAMP`. Saving updates the series in place (Tuta recreates it when the start moves) and writes its changed occurrences again; a move deletes it from the old calendar. Invitations go by mail (iMIP). Sharing: the user's own calendars are shared with other Tuta users by group invitation (read, or read and write); the members listed are the group's members with a capability (their addresses read unencrypted from their group infos); changing someone's access removes and invites them again. Invitations sent and not answered (sys#195 from the group's sys#228) are listed as `tuta-invitation:{list}/{element}`; taking one back declines its received invitation (`groupinvitationservice` DELETE), only for one of that calendar's (its sys#203); changing its access takes it back and invites again.
- Calendar settings of the user's own ({M}#968 in the settings root, `sync/tuta/calendars.rs`): the colour ({M}#971), a name for a calendar shared with the user ({M}#1020; Rename on such a calendar writes it, on an owned one the group info), default reminders ({M}#1449 of {M}#1446 triggers `(\d+)(M|H|D|W)`, at most 10; new events in the editor start with them), and a subscription's source address ({M}#1468). A subscribed calendar (made with `create_calendar` and its source address) is read-only here; while syncing, and from the background monitor (`copy_due_tuta_subscriptions`, which asks Tuta nothing until one is due), each owned one is read with `feed::fetch` (ETag and Last-Modified kept) every 30 minutes, and its events copied (`sync_external`): parsed by the library, grouped by UID (at most 5,000), each UID's digest compared with the one last copied (`tuta_subscription:<account>:<group>`, this device only), changed or new ones saved, ones gone deleted.
- Contacts: the contact list, exchanged as vCard (`contacts::export_vcards`/`parse_vcards`), versioned by digest.
- Quota: the customer's included and promotional storage (decimal GB) and the user's storage counter; not shown where the user can't read the customer (a member of another's).
- Shared mailboxes: every mail group the user is a member of besides their own (`AccountContext::load_mailboxes`, at most `MAX_SHARED`) is kept beside the account's mailbox. Its folders are listed inside a folder named after it (`shared_name`: its sender name, else its first address, `/` and control characters replaced, at most 64 characters; `… (shared)` where the account has a top-level folder of that name); its own Inbox, Sent, Drafts, Trash, Spam and Archive are listed by name inside it as folders (`Folder::system`) that can't be renamed, deleted or hold folders; its All Mail and Scheduled aren't listed. Mail sent from one of its addresses is sent, drafted and imported through that mailbox. Its addresses are offered as sending addresses in the account's Settings. Inbox rules, the out-of-office reply and Move Mail stay with the account's own mailbox.
- Inbox rules and the out-of-office reply (Settings → the account → Filters, `manage/tuta_filters.rs`): Tuta's expanded inbox rules ({M}#2003, in the mailbox properties' order) read as Picacho's rules where every condition and action has words here (From, To, To or Cc as `AnyRecipientEquals`, Subject, a header, List-Id as a header pattern, attachments; values plain, a domain, or `/pattern/flags`; move to a folder, label, mark read), the rest left as they are after Picacho's and counted. Every rule is "all of", and only the first that matches runs (`stop`). Saving changes the rules Picacho shows in place, makes or deletes the rest, makes labels a rule names, and orders them. The away reply is the out-of-office notification ({M}#1131): the same subject and HTML for mail from outside and from the organisation, between the first day's start and the day after the last, in the time zone chosen; Tuta answers each sender as it decides.
- Inbox processing: Tuta's server files nothing; new mail waits in the inbox marked "process needed" until the client Tuta's event channel names the leader (`LeaderStatus`) runs the spam decision and the first matching rule and hands it to `processinboxservice`. Picacho does this when its inbox check lists such mail and it leads, or no leader was named (the channel isn't followed, polling instead), for the account's mailbox and each shared one (`Session::process_inbox`, `sync/tuta/inbox.rs`), then lists the inbox again. Named the leader, the watcher has the inbox checked. The spam classifier is the library's network, trained here from the mailbox's training data (at most 1,000 records a class, at least 10 of each, 20 passes, trained again after a day); with too little, the server's decision stands. Once a week a thread of its own fills in training records for the last 90 days of filed mail (`populate_training_data`).
- Not offered by Tuta's protocol: free/busy, tasks, sharing address books, server-side search of encrypted mail.

## Proton Mail

A Proton account signed in without Bridge (`sync/proton.rs`, `sync/proton/mail_extras.rs`, `manage/proton_extras.rs`):

- Filters: Picacho's rules are one Sieve filter at Proton named "Picacho" (`/mail/v4/filters`), checked by Proton first (`PUT /mail/v4/filters/check`, its first issue shown with line and column), turned on when saved and deleted when no rule is left; a script written by hand is saved the same way. `fileinto` names Proton's labels and folders by name and its standard folders as `archive`, `spam`, `trash`, `inbox` (`proton_run`); the script's first line carries the rules as shown, so labels read back as labels. Proton's other filters keep running and are counted. The away reply is Proton's auto-responder (`PUT /mail/v4/settings/autoresponder`): between two days in the time zone it had (else this computer's), or permanent; a weekly or monthly schedule set in Proton's apps shows as on and stays until changed here. Plans without an auto-responder still have filters.
- Sending with options (`Session::send_with`): the draft is made and its attachments uploaded as Bridge does, each recipient's preferences resolved, and the packages built by the library's package builder, so `DeliveryTime` (Send Later with **Let the server send scheduled messages**: Proton holds it, at most 100 at a time), `DelaySeconds` (Picacho's undo delay, held by Proton; Undo is `cancel_send`, then Proton's draft is deleted and the composer comes back), `ExpirationTime` (at least 15 minutes ahead, from the composer's **Password and expiration**) and a message password (Encrypt-Outside, scheme 2: recipients Proton can't encrypt for get a token, the SRP verifier made with Proton's signed modulus and the password's hint; at least 8 characters) go with it. The password is never in the draft's JSON (`MessagePassword`, zeroized, not printed); for a message sent later it waits in the keychain (`proton-message-password:<draft>`) and is removed once sent. A plain send still goes through `pipeline::submit`.
- Snooze: mail in the inbox is snoozed by Proton itself, conversation by conversation (`PUT /mail/v4/conversations/snooze`), so Proton brings it back even with Picacho closed (`Snoozed::by_server`); Unsnooze calls `…/unsnooze`. Mail elsewhere, or that Proton refuses, uses Picacho/Snoozed as before. Proton's Snoozed (label 16) and Scheduled (12) are listed as folders that can't be renamed, deleted or hold folders (`PROTON_PLACES`); a message in Scheduled can be taken back to Drafts.
- Expiration: the reader asks once per message when it deletes itself (`ExpirationTime` from the message listing) and offers to keep it (`PUT /mail/v4/messages/expire` with null).
- Conversations: follow-ups read a conversation by Proton's conversation API (`GET /mail/v4/conversations/{id}`, at most 500 messages) rather than paging All Mail.
- Settings → the account → Proton: addresses in Proton's order (`PUT /core/v4/addresses/order`; the first sends by default), each address's display name and HTML signature (`PUT /core/v4/addresses/{id}`, at most 64 KiB), new addresses at Proton's domains, its premium short domain (pm.me) or the account's verified custom domains, each made with a new address key and signed key list (`KeyManager::create_address_key`); custom domains added, checked again (`Refresh=1`) and removed, with their TXT, MX, SPF, DKIM (and DKIM's CNAME records) and DMARC states, and each domain's catch-all address (`PUT /core/v4/domains/{id}/catchall`); mail settings (signing, the public key, PGP/MIME, formatted drafts, saving recipients, remote images, conversations, categories, emptying Spam and Trash after 30 days); folder and label colours (`PUT /core/v4/labels/{id}`, also kept in Picacho's label colours); labels renamed or deleted, their messages read again here (`Store::ids_labelled`, at most 20,000); Proton's newsletter subscriptions (`/mail/v4/newsletter-subscriptions`, at most 2,000: unsubscribe by Proton, archive their mail past and to come, forget); and Easy Switch imports over IMAP (`/importer/v1`: the server Proton suggests for the address, or the one typed; each folder into its counterpart, labelled with the address; running imports cancelled; reports listed). A part a plan lacks is named, the rest shown.
- One-click unsubscribing from Proton mail is asked of Proton (`POST /mail/v4/messages/{id}/unsubscribe`), so the sender doesn't see this device; where Proton can't, Picacho asks as for other accounts.
- Scribe: **Proton Scribe** turns Proton's server-side writing assistant on (`AIAssistantFlags` 2) and has writing help in this account's drafts ask it first (`compose_assist::write_with_scribe`, `/ai/v1/chat/completions`, streamed, answers cut at 64 KiB). It is never given an encrypted draft or a reply to mail kept only in memory, which Proton mail is.
- Password-protected messages from Proton users: a message linking to `https://…proton.me/eo/<id>` (Proton's own hosts, https only) shows a password field; the message is opened anonymously (`/mail/v4/eo/token`, `/mail/v4/eo/message`, its attachments), decrypted with the password, made MIME and shown in a window of its own, never kept. At most 50 MB with attachments.
- Transport (`sync/proton/routing.rs`): every bridge client (`api_client_for`, `session_client`), Proton Drive's storage hosts under `proton.me` (`DriveConfig::storage_tls_pins`/`storage_pinned_domains`, storage URLs HTTPS only; they follow the proxy but not alternative routing, which Proton's clients don't use for storage) and Picacho's own PIM client (`Session::pim`, `pim_client`) require one of Proton's SPKI pins for `*.proton.me` (`API_TLS_PINS`, Proton's SDK's current, hot and cold keys) on top of the platform verifier; a mismatch refuses the connection, is named in the error for five minutes (`mismatch_said`) and is reported (RFC 7469 form, `pinning::tls_report`) to `https://reports.proton.me/reports/tls` through the account's route at most once an hour a host (the bridge's own reporter ignores the proxy, so `tls_report_url` stays unset). After a request finds no way through, `Rerouting` races the API host against its relay (`d<base32 host>.protonpro.xyz`, its TXT and A/AAAA records over DNS-over-HTTPS from Cloudflare, Google and Quad9, the relays' own pins `ALT_TLS_PINS`), at most one race per five seconds, and moves the client to the winner; the PIM client follows to the same host's relay with `x-pm-doh-host`. Only where the account allows it (`SyncSettings::proton_alt_routing`, on by default), no proxy or Tor intercepts the API host and local lookups are allowed (`may_reroute`). Human verification asked mid-session (422/9001) is shown as at sign-in (`Verifier`, `ClientOptions::human_verifier`) by a process that has put Picacho's window up (`shows_checks`; the background process, the command line and iOS's extensions fail the request at once instead), one at a time, and the request repeated with its token; closed, it isn't shown again for ten minutes and the request fails with a plain error (no longer `AccessFailure::Authentication`).
- Security (`sync/proton/security.rs`, `manage/proton_security.rs`): Sentinel is `HighSecurity` (shown where `Eligible`), sessions `GET /auth/v4/sessions` (at most 200; revoking this one refused, others `DELETE /auth/v4/sessions/{uid}` or all but this one), the sign-in log the newest page of `GET /core/v4/logs/auth` (100) and `LogAuth` 0–2, address keys through the library's `KeyManager` (new v4 key, primary, compromised/obsolete flags, delete, import of an armored private key at most 256 KiB, each with a new signed key list). Changes that need a scope are re-authenticated with the password and TOTP code typed (`Reauth`, a `ReauthPrompt` that answers once; a second ask is a wrong password), zeroized after use. The per-address encryption switch is `PUT /core/v4/addresses/{id}/encryption` (`set_address_encryption`), offered only as Proton's `getAddressFlagsData` allows; it is Forwarding's PGP switch for the account's own addresses.
- Key Transparency (`sync/proton/kt.rs`): the log's constants are Proton's web client's (`kt_data.json`: VRF key, `keytransparency.ch`, Let's Encrypt and ZeroSSL roots, the CT log list with its timestamp, exempt domains), used in `Enforced` mode until 70 days after the CT list was taken, `Disabled` after. The setting is asked at most every five minutes (`kt_on`). With it on, Proton guests added to an event aren't given its key where the log contradicts theirs (`verified_keys` with the KT client), sharing a calendar refuses such a person (`refuse_unverified`), and `Session::send` and `send_with` first verify each recipient's served keys (`outbound::verify_recipient`, at most 100 a message; own addresses and recipients without keys skipped) and refuse to send on a contradiction. The self-audit (`SelfAudit::run`, verified epochs uploaded) runs with **Check now**, when the setting is turned on, and once a day from the events watcher (`proton_audit_if_due`); its summary is kept (`proton_kt_audit:<account>`), a new failure notified. Lists published lately are kept encrypted to the user key in `proton_kt_commitments:<account>` (at most 512 groups of 64 KiB), recorded on every key change made here (`KtRecorder`).
- Proton Drive (`sync/proton/drive_browse.rs`): every item named by its `Place` (volume and link id); My files, and what's shared with the account (`shared_with_me`, each item opened by `node` at its owner's volume, those that won't open counted), listed a folder at a time; moves within a volume (`move_node`, at most 500 at once, never into themselves); (`list_children`, at most 5,000 entries, names that don't decrypt counted), downloads streamed to `<file>.picacho-part` and renamed once whole (a SHA-1 mismatch refuses it; the manifest signature's verdict is reported), uploads streamed from the file (`find_available_name`), folders made, renamed, trashed (`trash_multiple`). Link ids are checked before they go in a path.
- Proton Pass items (`sync/proton/pass_items.rs`): the Vault Client's state after `poll` (initial sync the first time), items listed without secrets (at most 10,000), an item's fields by kind on demand, kept in `Zeroizing` strings in memory; logins and notes made (`create_item`); any item of a content format Picacho writes (not aliases) changed by field key (`Field::key`: `login.*`, `card.*`, `identity.*`, `ssh.*`, `wifi.*`, `extra.<i>`, `section.<s>.<i>`, an identity's extra groups), every other field kept (`update_item`), a TOTP secret checked before it's saved; any item trashed. Attached files listed (`files::list`, names opened with the item key of their rotation, at most 100) and downloaded whole into memory (at most 100 MB) to be saved. TOTP codes are RFC 6238 SHA-1 (6–8 digits, 1–300 s periods); other algorithms aren't computed.
- Events: `events_since` reads the core event's raw answer too, telling `Contacts`/`ContactEmails` and `Calendars`/`CalendarMembers`/`CalendarUserSettings` apart; `Session::calendar_changes` follows each calendar's own log (`/calendar/v1/{id}/modelevents/{cursor}`, at most 50 calendars, 10 pages each, the list read again every 10 minutes). Where the account keeps a calendar or contacts source, the watcher notes them (`jmap_push::note_pim`) and the window reads them again (`refresh_pushed_pim`).
- Push notices with a page (`open_url`): `ProtonPushed::Notice::url` (HTTPS only, `is_safe_url`) becomes the notification's `Target::link`, opened by `open_notified` after `safe_link` checks it again (HTTPS, a host, no credentials, at most 2,048 bytes).
- Not offered: Proton's Views (its saved list layouts) have no API beyond the web app's own presentation settings, which Picacho's list settings cover; replying to a password-protected message through Proton's page (`/mail/v4/eo/reply`) is left to Proton's site, as it needs the reply encrypted to Proton's served key without Key Transparency.

## Exchange Web Services

- Requests are SOAP with `RequestServerVersion` Exchange2010_SP2. NTLM and Negotiate authenticate a connection, so the client keeps one idle connection per host and each request carries its own handshake (NTLM: an empty-bodied NEGOTIATE, then AUTHENTICATE with the body), one request at a time per session so another thread can't take the connection between the legs. Only NTLMv2 answers are sent.
- Extended Protection for Authentication: each answer's server certificate is kept (`tls_info`), and NTLM answers carry MsvAvChannelBindings (the MD5 of RFC 2744's channel bindings with RFC 5929's `tls-server-end-point:` and the certificate's hash, SHA-256 unless it signs with SHA-384/512) and MsvAvTargetName (`HTTP/host`). Kerberos tickets carry the same bindings; where the certificate wasn't seen yet, an unauthenticated request (refused) shows it first.
- Organization sign-in (hybrid modern authentication): an account with `sso` gets a Microsoft Entra token for `https://<server>/EWS.AccessAsUser.All` (or the scope it names) and sends it as `Bearer`; renewals name that scope again, and the session is made anew before the token expires.
- Autodiscover (POX): the address's domain, then `autodiscover.` it, then an unauthenticated `GET http://autodiscover.<domain>/…` whose redirect is followed only to https within the domain, then the `_autodiscover._tcp` SRV targets within the domain. A server answering POX with nothing (or not at all, other than refusing the sign-in) is asked by SOAP (`GetUserSettings` at `autodiscover.svc`, InternalEwsUrl before ExternalEwsUrl). `redirectAddr`/`RedirectAddress` start over with the new address (ten times at most); `redirectUrl`/`RedirectUrl` ask that https server next.
- Changes (`UpdateItem`) are written for each item's own kind (`t:Message`, `t:MeetingRequest`, `t:CalendarItem`…), learned from listings or, for ids not seen yet, one `GetItem` IdOnly per batch; read/unread is left alone on items that aren't messages.
- Mail: the newest `limit` items of a folder are listed (`FindItem`, sorted by arrival, with PR_FLAG_STATUS, PR_LAST_VERB_EXECUTED and PR_RENEW_TIME, Exchange's pin), cached rows not listed asked about in batches of 100 (`GetItem`); bodies are `MimeContent`. A moved item's id changes: `MoveItem ReturnNewItemIds` gives the row its new id, and the old one is kept (500 at most) so undo and queued changes find it.
- Sending is `CreateItem` with MIME and SendAndSaveCopy (PR_DEFERRED_SEND_TIME for scheduled mail); imports and sent copies set PR_MESSAGE_FLAGS as they are made, so they aren't drafts.
- Errors: `ErrorServerBusy` (and HTTP 503/429) report `[THROTTLED]`; a 401 after the handshake is a sign-in needing attention; `ErrorItemNotFound` counts as gone.
- Calendars: items of the calendar folders ending after the range's start (and every series) are read as iCalendar; a series' changed occurrences are VEVENTs of their own in it. Saving makes the item anew from iCalendar (Exchange sending the guests the update) and then deletes the old one without telling guests, so a failure leaves the event as it was. Where Exchange won't make it beside the old one (an answer, not a lost connection or throttling), the old one goes first, and is made again from its own iCalendar if the new one still fails. Contacts likewise are made before the old one goes.
- Push: a streaming subscription to the inbox (`Subscribe` with StreamingSubscriptionRequest, then `GetStreamingEvents` held for five minutes and asked again, on a client of its own). Each SOAP envelope of the chunked answer is read as it comes; any event but a status one says the inbox changed. A subscription Exchange forgot (expired, not found, events missed) is made again and the inbox said to have changed; so it is after a broken stream. A request that ends at once is paused after, and five in a row fail the stream; three streams failing within ten seconds of starting fall back to asking every 30 seconds (the inbox's counts and newest item). Stopping the watcher takes effect at the next answer.
- Space used: the sum of the mail folders' PR_MESSAGE_SIZE_EXTENDED (`Long 0x0E08`) from `msgfolderroot` down; EWS gives a user no quota, so none is shown. Microsoft Graph accounts sum the same property over their mail folders (`$expand=singleValueExtendedProperties`, in batches); Gmail's API says neither.

## Resource limits

TCP attempts have a shared 12-second budget after name resolution, with at most three seconds per address. Verified TLS is mandatory, including STARTTLS; rejection never falls back to plaintext. The socket has a 30-second inactivity timeout. A wire wrapper adds a 90-second response budget and a 32 MiB byte budget between outgoing writes, including TLS framing. This bounds the IMAP library's otherwise unbounded response buffering, even when a peer lies about RFC822.SIZE. TLS handshake writes can also restart this wire budget. The decoded-message limit remains 25 MiB. POP3 status lines and multiline responses have separate length/completeness checks.

System DNS resolution is synchronous and not covered by the TCP budget. Full SEARCH responses and headers are intentionally capped by the wire budget: an unusually large mailbox can report an error while keeping cached mail. With ESEARCH, full searches come back as compact sets; without it, mailboxes over 500,000 messages are searched in UID windows, so no reply outgrows the wire budget. QRESYNC (ENABLEd per connection) reports removals with SELECT's VANISHED (EARLIER); without it (Gmail) removals still cost one full SEARCH. With `UTF8=ACCEPT` names travel in UTF-8 on the wire and are kept in modified UTF-7 in the cache. Large messages download in resumable pieces (`partial-downloads/` in the data directory). Changes that can't reach the server are queued (`offline_changes` table, a row each, see `src/manage/offline.rs`) and replayed first by the next sync or change: per account, message flags, labels, marks and moves, folders made, renamed, moved (JMAP), subscribed to (IMAP and JMAP) and deleted, messages deleted for good (an emptied Trash or Spam as the messages it showed), and server filters; per calendar or contacts source (`pim:calendar:<id>`, `pim:contacts:<id>`), events, tasks and cards saved or deleted. Nothing is dropped for its age; replay is what keeps a late change safe. STOREs are idempotent and a replayed MOVE or deletion of vanished UIDs changes nothing; events and cards go with the ETag (or JMAP state) they had when changed, so an edit made elsewhere meanwhile is refused rather than overwritten; a folder deleted offline is deleted over IMAP only if its UIDVALIDITY and UIDNEXT are as they were (no mail arrived since); a queue whose source now has another server isn't sent to it. A folder made or renamed offline is shown under the name worked out from the server's last listing (its delimiter and personal namespace, `folder_layout:<account>`); where the server names it otherwise, the cached mail and the rows queued since follow its name, and rows queued before a rename keep the old name the server still has until the rename reaches it. A later save of an event, card or the filters replaces the same item's save still waiting; deleting something saved offline that never reached the server just drops its save. Refusals are let go and kept for Settings (`offline_problems:<queue>`, the newest 50); an account's are also notified. Queues are bounded (10,000 rows, 250,000 counted changes; at most 500 messages per row) and read 16 rows at a time; past the bound a change fails as it would without a queue. A connection refused, no route or network, a name that doesn't resolve, an HTTP request that can't connect or times out, and a busy DAV server (429/503) all count as offline (`retry::later`).

SMTP is Picacho's own client (`sync/smtp.rs`); lettre only builds the MIME message. It runs over the same bounded wire as IMAP and POP3. The client says hello as `[127.0.0.1]`, so the computer's name isn't written into Received headers. STARTTLS is required unless the port is 465 (implicit TLS). Anything the server sends before the TLS handshake is refused. From the EHLO reply:

- `SIZE` limits the message, checked before `MAIL FROM` and declared on it.
- `DSN` lets delivery receipts ask for `NOTIFY=SUCCESS,FAILURE,DELAY` with `RET=HDRS`.
- `SMTPUTF8` and `8BITMIME` are declared where needed.
- `PIPELINING`: `MAIL FROM` and every `RCPT TO` are sent together and their replies read in order. The message waits for those replies, so a refused recipient stops the send before any data goes.
- `CHUNKING`: the message goes in `BDAT` chunks of 1 MiB, without dot-stuffing (pipelined where allowed); otherwise `DATA`.
- `REQUIRETLS`: added to `MAIL FROM` when the account requires encryption in transit. Without it, nothing is sent.
- `AUTH`: the best mechanism Picacho speaks (`sync/sasl.rs`). For passwords: SCRAM-SHA-256, SCRAM-SHA-1, PLAIN, LOGIN, then CRAM-MD5. For tokens: OAUTHBEARER, then XOAUTH2. For accounts set to Kerberos: GSSAPI only (see below). The first message goes with the command (RFC 4954). SCRAM checks the server's signature, so a server that can't prove it knows the password fails the sign-in. Once signed in, `MAIL FROM` carries `AUTH=` (RFC 4954 §5): who submits, as xtext (the identity acted as where it is an address, else the account's or sending address's own; `<>` where neither is an ASCII address of at most 160 octets). Without a sign-in it isn't sent.
- `FUTURERELEASE` (RFC 4865): a message the server sends later goes with `HOLDUNTIL=<UTC date-time>`, its moment by the server's clock, where it is more than five minutes away and at least five minutes inside both the server's longest interval and its last date-time; otherwise (due within five minutes, or at the edge of what the server holds) `HOLDFOR=<seconds>`, so a clock a few minutes off here can't take it past the server's limits. Past them, nothing is sent and the message stays scheduled here.

- `ENHANCEDSTATUSCODES`: refusals say what the code means (5.1.1: the mailbox doesn't exist) before the server's text.
- `LIMITS` (RFC 9422): at most `RCPTMAX` recipients per transaction, and `RCPTDOMAINMAX` domains. Recipients refused with 452 or 4.5.3 (too many) go in the next one, after `RSET`. Once a transaction has been accepted, a later refusal says the message reached only some recipients. `MAILMAX` caps the transactions per connection; the rest go over a new one. Drafts and messages sent as they are (`deliver_raw`: read receipts, redirects, invitation answers) go the same way (`send_to_all`).
- `NO-SOLICITING` (RFC 3865): a message with a `Solicitation` field names its keywords in `MAIL FROM`'s `SOLICIT=` (comma-separated; only keywords of letters, digits, `-._:` that start with a letter, at most 64 characters each, 16 keywords and 256 octets). Without the extension nothing is said.
- Sessions are kept for the next send (`sync/smtp/pool.rs`): after a send whose transactions all completed, the session stays open for 45 seconds, at most four in all and two per server and sign-in (keyed by host, port, TLS mode, user, sign-in kind, client certificate, account route, act-as identity and a per-process salted SHA-256 of the secret). Before it is used again it must answer `RSET` within five seconds and have sent nothing unasked; otherwise a new one is opened. A session isn't kept once it has carried `MAILMAX` transactions (100 without one), after ten minutes open, after a refusal or error, or once the trust settings (`trust::generation`) or network settings (`proxy::turn`) change. A background thread sends `QUIT` to those let go. Endpoints without an account route, `check_server`, `ETRN` and ODMR always open their own session.
- With delivery receipts, each `RCPT TO` carries `ORCPT=rfc822;<address>` (ASCII addresses only).
- `MAIL FROM` is the address From names, except for a plus address (the mailbox's own address) and for a mailbox sent on behalf of (`Delegation::OnBehalf`: the account's address, which the message's `Sender` names too). The same message goes to Microsoft Graph's `sendMail`, EWS and the Gmail API as MIME; their servers check Send As and Send on Behalf against From. A shared mailbox set to keep its sent copies goes, through Graph, as `/users/{mailbox}/sendMail` (or a draft in `/users/{mailbox}/messages` for large and scheduled mail), and through EWS as `CreateItem` with `SavedItemFolderId` naming the mailbox's `sentitems`; where Exchange answers that the account can't reach it (Graph's `ErrorAccessDenied`, `ErrorNonExistentMailbox`, `MailboxNotEnabledForRESTAPI`, `ErrorInvalidUser`, `ResourceNotFound` or a 404; EWS's `ErrorAccessDenied`, `ErrorNonExistentMailbox`, `ErrorFolderNotFound`, `ErrorInvalidSmtpAddress`), nothing was sent, and it goes again from the account's own mailbox. EWS lists shared mailboxes with SOAP Autodiscover's `AlternateMailboxes` at the EWS server's own `/autodiscover/autodiscover.svc`, signed in as EWS is; delegate and team mailboxes with an address, at most 200.

Not used, on purpose:

- `VRFY` and `EXPN` (RFC 5321 §3.5): submission servers answer 252 or refuse them (§7.3 lets them, against address harvesting), a 250 says nothing about whether mail will be delivered, and asking would tell the server which addresses are being checked. Recipients are checked by sending (RRVS, DSN) instead.
- `CONNEG` (RFC 4141 §5): it tells a client what each recipient's software can show so the client converts the content first. Picacho sends a message as written and never converts it; `CONPERM` is used for the conversions a message permits.
- DKIM signing and ARC sealing (RFC 6376, RFC 8617): a signature counts only under a key published in the sending domain's DNS, which its mail service holds and signs with as it takes the message. Picacho always sends through that service, or hands mail it relays straight to the inbox (ODMR), so it never sends where a signature of its own would be checked first. Redirects keep the original's signature valid (`manage/redirect.rs`). Incoming signatures are verified (`sync/auth.rs`).

A server that refuses EHLO with 500 or 502 gets HELO and no extensions; over STARTTLS that means it is refused, since STARTTLS is an extension.

The reply to the end of the message is waited for up to ten minutes (RFC 5321).

IMAP asks for `CAPABILITY` before signing in, or reads it from the greeting. A `* PREAUTH` greeting over implicit TLS (RFC 9051 §7.1.4) is a session signed in already: nothing is sent to sign in (the patched imap crate's `Client::preauthenticated`, its patch 0003), and ID, LANGUAGE and COMPRESS follow as after any sign-in. Before STARTTLS it closes the connection (§7.1.4: a client that requires STARTTLS must), sending nothing; `* BYE` or any other greeting is a refusal. It does this directly on the stream, since the imap crate can't before login. SCRAM is used where offered, otherwise `LOGIN` unless `LOGINDISABLED` is listed, then `AUTHENTICATE` with PLAIN, LOGIN or CRAM-MD5. An IMAP account set to act as another identity (`Account::act_as`, Settings → account → Act as) sends it as SASL's authorization identity (RFC 4422 §2) to the incoming, outgoing and ManageSieve servers: SCRAM's and GS2's `a=`, PLAIN's first field, EXTERNAL's message, GSSAPI's security-layer answer and OAUTHBEARER's GS2 header. Only those mechanisms are used then (`Mechanism::carries_authzid`): never IMAP's `LOGIN`, nor LOGIN, CRAM-MD5, NTLM, XOAUTH2 or ANONYMOUS, which would sign in to the user's own mailbox; a server offering none of them is refused with nothing sent. The name is trimmed, at most 255 bytes and without control characters. POP3 asks `CAPA` (servers without it get `USER`/`PASS`) and uses `AUTH` (RFC 5034) for SCRAM, or for another mechanism where `USER` isn't listed.

Plain TLS connections (IMAP, POP3, SMTP, ManageSieve, LDAP, MTQP; `trust::connect`) are held to the server's DANE records (RFC 6698, RFC 7671; `sync/dane.rs`), looked up at `_<port>._tcp.<host>` and validated with DNSSEC up to the root (`auth::tlsa_records`). Where DNSSEC vouches for them and one is usable, the certificates the server shows (its chain, through Picacho-Patches' native-tls 0002) must match one before anything is sent, or the connection is refused; neither an exception nor a trusted authority overrides that. DANE-EE (3) authenticates the server's certificate or key alone, without names or dates, so a self-signed server publishing its key is reached without an exception; DANE-TA (2) needs the named authority to have issued the chain (verified with it as the only trust anchor) and the certificate to be for the host; PKIX-EE (1) and PKIX-TA (0) also need the usual verification. With DANE-EE or DANE-TA records the handshake takes whatever the server shows and the records decide, except with a client certificate (verified within the handshake as before) or under an exception (whose certificate decides). Bogus records refuse the connection before it starts. No records, unsigned ones, unusable ones (unknown usage, selector or matching type, wrong hash length), a failed lookup (no DNS, a timeout), addresses, one-label and local names (`.local`, `.home.arpa`, `.internal`, `localhost`), `.onion`, and Tor (no lookups of Picacho's own) leave the usual verification. Answers are kept 30 minutes (lookups that found nothing secure, five), at most 256 servers; a mismatch forgets the server's, so changed records are read on the next connection. Web clients (JMAP, Exchange, CalDAV, CardDAV) aren't held to DANE.

OpenSSL 3 reports a connection closed without TLS's goodbye as an error. IMAP and SMTP treat it as the end of the stream, as earlier versions reported it, so a dropped IMAP connection is seen as lost and a read-only sync may retry it.

A sent copy that couldn't be appended is queued as a file under `sent-copies/<account>/` in the data directory. It is filed by the next draft sync, after a `UID SEARCH HEADER Message-ID` in Sent finds no copy already there. Removing the account removes its queue.

MTA-STS checks (`sync/mta_sts.rs`) only run when encryption in transit is required. The `_mta-sts` TXT record goes through the resolver used for sender checks. The policy is fetched from `https://mta-sts.<domain>/.well-known/mta-sts.txt` without redirects (at most 64 KB, `text/plain`) and kept until its max_age or a new record id, for at most a day. A policy in `testing` counts, since REQUIRETLS treats it as enforce. DANE means a TLSA record at `_25._tcp.<mx>` for the most preferred MX; the sending servers check its DNSSEC signatures. These checks only inform: delivery is the outgoing server's.

## Single sign-on (OpenID Connect)

IMAP and POP3 accounts can sign in with an organization's identity provider (`Account::sso`: its issuer and extra scopes; with `oauth`). The mail protocols have no browser step, so SAML 2.0 isn't spoken to the mail servers: SASL `SAML20` (RFC 6595) is unsupported by Dovecot, Exchange, Microsoft 365, Gmail and Cyrus. Organizations that use SAML put OpenID Connect or OAuth 2.0 in front of mail instead, and the identity provider follows its SAML redirect in the browser. That is the flow Picacho takes:

- Metadata comes from the issuer: `<issuer>/.well-known/openid-configuration`, else RFC 8414's `/.well-known/oauth-authorization-server<path>` (and OpenID's in that form). A document must name exactly the issuer asked for, so a redirect or another host can't redirect the sign-in or the tokens. Redirects aren't followed, and only https endpoints are taken.
- Client: the id an administrator gave, else one the provider registers for this sign-in (RFC 7591, a public native client for the loopback redirect). The id is kept with the account for renewing tokens.
- The browser step is the same as for Gmail and JMAP: PKCE (S256), a random state, a loopback redirect on `127.0.0.1`, and a `login_hint`. Scopes: `openid email profile offline_access` where listed, plus those the account or the domain's configuration names, always.
- Mail servers get the access token with OAUTHBEARER, else XOAUTH2 (IMAP, POP3 AUTH, SMTP, ManageSieve), as the sign-in name if one is set, else the address. POP3 never sends the token as a password. Tokens renew at the issuer's token endpoint.
- Discovery: an autoconfig file whose incoming server lists only `OAuth2` authentication, with an `<oAuth2>` block, sets single sign-on up. Its `<issuer>` (a host, in Thunderbird's files) and `<authURL>` give the issuer, for example `https://login.example.edu/realms/staff` from Keycloak's `…/realms/staff/protocol/openid-connect/auth`. Its endpoint URLs are not used: the file may have come over a redirect, and the issuer's own metadata is authoritative. Gmail and Outlook keep their own sign-in.

`sh scripts/keycloak-sso.sh` (with `KEYCLOAK_HOME` set to an unpacked Keycloak 26) sets up a local Keycloak with two realms. `mail` is what Picacho signs in to, and it sends everyone to `corp`, a SAML 2.0 identity provider. `cargo test -- --ignored sso` then signs in through both: `scripts/sso-browser.py` fills in the SAML side's form and posts its assertion back. It checks the token at loopback IMAP, POP3 and SMTP servers against Keycloak's userinfo, renews it, and checks that a forged token is refused.

## Kerberos (GSSAPI)

IMAP and POP3 accounts can sign in with Kerberos instead of a password (`Account::kerberos`, Settings → account, or **Sign in with Kerberos** in manual setup; off by default, not offered on Android and iOS). The incoming, outgoing and filter servers all use SASL GSSAPI (RFC 4752) with the ticket the computer already has (`kinit`, or a Windows domain sign-in). There is no password, so none is kept in the keychain or sent. An account set to Kerberos never falls back to another mechanism: a server that doesn't offer GSSAPI is reported, not tried with a password. A sending address with its own outgoing server keeps its own password.

`sync/gss.rs` speaks to the system's Kerberos. On Linux, the BSDs and macOS it loads the GSS-API library when first needed (MIT `libgssapi_krb5`, Heimdal `libgssapi`, Apple's GSS.framework), so builds need no Kerberos headers and computers without Kerberos run as before. On Windows it uses SSPI's Kerberos package. The service name is `imap@host`, `pop@host`, `smtp@host` or `sieve@host` (SSPI: `imap/host`). The context requires mutual authentication: a server that can't prove it holds the service's key fails the sign-in. After the context comes the security-layer exchange: Picacho takes no layer (TLS protects the connection), refuses servers that require one, and names the sign-in name, if set, as the user to act as. A server that accepts before that exchange is finished isn't trusted.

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
  `requestId`. A few sockets are kept open (at most
  `maxConcurrentRequests`), each reused within 45 seconds after its last
  request and checked first for a close from the server; the reply is
  bounded as an HTTP reply is (256 MB), and `maxSizeRequest` holds for each
  message. A `RequestError` reads as HTTP's problem details (429 and 503
  pause the account, 401 and 403 sign in again). A socket that can't be
  opened, or breaks during a request, puts requests on HTTP for ten
  minutes; a request that changes nothing is sent again over HTTP, while
  one that changes something fails as a broken connection would, since
  the server may have acted on it. Uploads, downloads and the event
  source stay on HTTP.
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
  IMAP hides too.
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
  messages are read): a change of single keywords or mailboxes goes again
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
  else on the read just before saving; any change of them elsewhere since
  is a conflict. Each write goes again at most three times.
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
- Folder moves and subscriptions: **Move Folder To…** is a `Mailbox/set` patch of `parentId` (null for the top level); the folders inside it follow, and their cached rows (which keep their ids), cleanup rules, favorites and virtual folders are moved to the new paths in one store transaction (`Store::rename_remotes`). Moves into the folder itself or one inside it, into a folder without `mayCreateChild`, of a folder without `mayRename`, or of standard folders and collections are refused before anything is sent. **Subscribed** is a patch of `isSubscribed`; each folder's flag comes with `Mailbox/get` (`RemoteFolder::subscribed`). Settings → account → Folder subscriptions reads the subscribed list with `Mailbox/query` (`isSubscribed: true`, `sortAsTree`) and then only its changes (`Mailbox/queryChanges`, the ids and query state kept in `jmap_subscribed:<account>`, at most 10,000 ids, cleared when the account is removed). With **Only subscribed folders**, the sidebar and folder pickers leave out folders not subscribed to, unless none is.
- Limits: a 429 or 503 pauses the account's background work, as IMAP's `[THROTTLED]` does.
- Push: the event source (`types=Email,Mailbox`, a ping every 30 seconds)
  stands in for IDLE. When it reports a change, `Email/changes` says which
  mailboxes to check. Servers without an event source are asked for changes
  every minute. Where the account also keeps a calendar or contacts
  source, the same stream (or WebSocket) follows `Calendar`,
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
  has pages asked by position from then on. A session without `apiUrl`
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
  address comes from `webUrlTemplate`.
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
  says something else. Where the server also has Sieve, an enabled
  `VacationResponse` (another app's, RFC 9661 §4) is shown beside
  Picacho's filters: turned off, or taken into Picacho's away reply and
  turned off when the filters are saved.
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
  `username` does.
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
- Tasks (VTODO) are read with a `calendar-query` for those without COMPLETED, apart from events: a resource's VTODO never shows as an event. A task's due date is its DUE, also where it has a DTSTART; tasks without one are kept, listed last. Edits rewrite only SUMMARY, DESCRIPTION, DUE, STATUS, COMPLETED, PERCENT-COMPLETE, PRIORITY, CATEGORIES, the parent RELATED-TO (RELTYPE=PARENT or none: a subtask's), SEQUENCE and the timestamps, and URL only where it changed (as it came otherwise, parameters and all), so other apps' properties (other relations, alarms, X- properties) stay. STATUS is written as the task stands: COMPLETED (with COMPLETED and PERCENT-COMPLETE:100) when done; CANCELLED kept; IN-PROCESS kept with its PERCENT-COMPLETE (1–99) while it's under way; a task waiting on others, which RFC 5545 has no STATUS for, as NEEDS-ACTION with `X-PICACHO-TASK-STATUS:WAITING`, read back as waiting only while STATUS is still NEEDS-ACTION (another app starting or finishing it wins); otherwise NEEDS-ACTION. New tasks go to the default calendar where it takes VTODO, else the first writable one that does. A task's VALARMs are reminders before it's due, shown with the calendar's (RFC 5545 §3.8.6.3): a TRIGGER related to the end is to DUE, to the start to DTSTART (to DUE where the task has none, as some apps write it), or at a time; display and sound alarms count, email ones don't; REPEAT/DURATION add repeats (at most 10); one ACKNOWLEDGED at or after it fires is left out (RFC 9074 §6). An edited due date moves the reminders with it; a task written from its fields writes its reminders `RELATED=END`.
- Sync: an unchanged token or ctag costs one PROPFIND. With a token, `sync-collection` lists changed and removed hrefs with ETags. Only resources whose ETag differs from the one kept are fetched, by `calendar-multiget` or `addressbook-multiget` (100 per request). A token the server no longer knows (403 `valid-sync-token`) reads the collection whole. Address books keep their states in the server's settings, and calendars keep theirs on each calendar.
- Calendars read whole cover a month back to a year ahead plus 30 days. Change-only syncs continue until that end is reached, then the window is read whole again.
- Writes use `If-Match`, and new resources use `If-None-Match: *`. 412 is "changed elsewhere", 429 and 503 are `Busy` with the Retry-After time, and 507 is out of storage.
- Events saved to the server mark every ORGANIZER and ATTENDEE `SCHEDULE-AGENT=CLIENT` (RFC 6638). Picacho sends invitations, answers and cancellations by email (iMIP), so a scheduling server must not send its own. An agent already named is kept.
- **Let the server send invitations** (Settings → Calendar, CalDAV only, off by default) hands events you organize to the server instead: they are saved without `SCHEDULE-AGENT=CLIENT`, and Picacho sends no invitation or cancellation mail for them. Turning it on first checks the calendar home's `DAV:` header for `calendar-auto-schedule` (RFC 6638 §2) and is refused without it, so invitations are never silently lost. Invitations from others are still answered by mail and saved with `SCHEDULE-AGENT=CLIENT`, so their organizers aren't answered twice.
- Cards: editing replaces only the lines whose value changed. The lines of unchanged addresses, numbers, names, organization and note keep their parameters and groups. An address removed takes its `itemN.X-AB*` label with it.

## Serving apps on this device (CalDAV, CardDAV)

`sync/dav_server` serves CalDAV (RFC 4791) and CardDAV (RFC 6352) over HTTP/1.1 on `127.0.0.1` and `::1` alone (hyper; at most 32 connections, 30 s for a request's header, 4 MiB a body), off by default (`manage/dav_server.rs`). Every request needs Basic credentials an app was given (only the password's SHA-256 is kept, in the keychain, compared in constant time; a refusal waits 300 ms); a `Host` not naming loopback (DNS rebinding) and any request with `Origin` (a web page) are refused first; no CORS headers are sent. `/.well-known/caldav` and `/carddav` move to `/dav/`; `/dav/principal/` is the one principal (`current-user-principal`, `calendar-home-set` `/dav/calendars/`, `addressbook-home-set` `/dav/addressbooks/`). PROPFIND answers depth 0 and 1 (infinity is read as 1) with `resourcetype`, `displayname`, `getetag`, `getcontenttype`, `sync-token`, CalendarServer's `getctag`, `current-user-privilege-set` (read alone for a read-only app or collection), `supported-report-set`, `supported-calendar-component-set`, Apple's `calendar-color`, `supported-calendar-data`/`supported-address-data` and `max-resource-size`; others are 404 in their propstat. REPORT answers `calendar-multiget`/`addressbook-multiget` (at most 2,000 hrefs, absolute or not; those not there 404), `calendar-query`/`addressbook-query` (by the component inside VCALENDAR's filter, and its `time-range`: an event is left out only where it doesn't repeat and ends before the range or starts after it; tasks and notes aren't left out by their dates, so an app may get more, never less) and `sync-collection` (RFC 6578: removed items as 404 responses; a token not known, or older than what's kept, is 403 `valid-sync-token`, and the app reads the collection again). Discovery's PROPFIND at `/` and `/.well-known/…` is answered there (other methods move to `/dav/`). GET/HEAD, PUT (`If-Match`, `If-None-Match: *`, 412 where the version differs; 415 for an item not of the collection's kind; 403 for a UID already under another name) and DELETE (`If-Match`). MKCALENDAR and extended MKCOL (RFC 5689, saying `calendar` or `addressbook`) make a collection at the segment the app asks (letters, digits, `._-@+~`, at most 128; 405 where one is there): an address book where new contacts go, a calendar taking VEVENT where new events go, one of VTODO alone as a task list in the first source keeping lists (else a calendar), one of VJOURNAL alone as a notebook beside the one new notes go to; served at once at that segment (`aliases`), and seen by the app that made it. Read-only apps make nothing. Deleting collections is 403: they're deleted in Picacho or at their accounts. No scheduling (RFC 6638).

What's served is every source's calendars (taking VEVENT, and VTODO where they do), task lists (VTODO), notebooks (VJOURNAL) and address books, each served only once chosen, as Picacho keeps them: events as `ical::to_store`/`to_store_all` write them, tasks as `task_to_store` (the open ones and those in the Completed history), notes as `journal_text` at their last change, cards as `write_vcard`, each item's DTSTAMP set to its LAST-MODIFIED (else a fixed time) so its text and ETag stay the same however often it's read. A collection's id is a hash of what it is; an item's name is the one its app gave it (`dav_server_names`, by UID), else a hash of its UID; its ETag is a hash of its text; a sync token counts the steps of a log kept in the store per collection (`dav_server_sync:<id>`: the names and ETags last seen, which names changed at each step, the oldest past 20,000 forgotten), so tokens hold across restarts and between the window and the background process. Writes go as the window's do: events through `import_events` (with their changed occurrences), tasks through `import_tasks`, notes through `put_note_entry` (every property kept), cards through `save_contact_in`; removals through `delete_event`, `delete_task`, `delete_user_note`, `delete_contact`. A task in the Completed history is changed where it is (`import_tasks_reviving`: opened again where the change says it's to do) and removed with `delete_done_task` (from its account too). An account's refusal is the app's 400 (or 412), a failure 500.

What an app writes that its item's account can't keep is kept aside on this device (`manage/dav_overlay.rs`): Google, Microsoft, JMAP and Proton Calendar keep their own formats, which drop an app's `X-` properties, extra alarms, categories, coordinates and the like. Each item an app writes keeps the properties of its main component (the series, not one occurrence) but those saying what it is and when (UID, the times, the rule and its exceptions, ORGANIZER, ATTENDEE, STATUS, COMPLETED, stamps and SEQUENCE), each sub-component whole, at most 64 KiB an item, 5,000 items a collection, with the item's ETag as it read right after the write (`dav_server_overlay@<collection>`, a row an item). What's served is the account's copy with the overlay's properties of names it lacks added at its main component's end; once the item reads otherwise than right after the write (the account's copy is back), names it holds leave the overlay for good, so the account wins for what it keeps and a later change there isn't undone. Writing the item again replaces its overlay; removing it removes it. The phone's own apps (`android_bridge`) read and write through the same layer. Overlays aren't synced or backed up.

What real apps ask is recorded and replayed: `scripts/dav/record.py` sits between an app and the ignored test `serve_for_recording_an_app`, `scripts/dav/fixture.py` makes the recording a fixture (`tests/fixtures/dav/`), and `recorded_apps_get_the_answers_they_got` asks it all again of the protocol's repository in memory, each request getting the status the app got (ETags and sync tokens mapped as they're learned). Recorded so far: DAVx⁵ 4.5.22 (discovery, a full sync, a contact changed, an event made and deleted).

## Proton Contacts

A Proton account signed in without Bridge reads and writes Proton Contacts with its own session and keys (`sync/proton/pim.rs`): each contact's parts are read and verified, put together as one vCard, and written as a signed card (in the clear: `FN`, `UID`, `EMAIL`, pinned keys `KEY`, and the sending preferences `X-PM-ENCRYPT`, `X-PM-ENCRYPT-UNTRUSTED`, `X-PM-SIGN`, `X-PM-SCHEME`, `X-PM-MIMETYPE`) and an encrypted and signed one (the rest), as Proton's apps split them.

- Sending preferences (the contact editor's **Encryption through Proton**, `sync/proton/contact_pgp.rs`): set for the whole contact, each address in a vCard group of its own (`itemN.EMAIL`, a new group where an address had none). **Encrypt mail to them** writes `X-PM-ENCRYPT` and `X-PM-ENCRYPT-UNTRUSTED` (Proton reads the first for keys pinned to the contact, the second for keys it finds itself), **Sign** `X-PM-SIGN`, **Format** `X-PM-SCHEME` (`pgp-mime` or `pgp-inline`); **Proton's default** takes the line off. Turning encryption on pins, for each address without a pinned key, the usable public key Picacho keeps for it (`KEY;PREF=1:data:application/pgp-keys;base64,…`, at most 64 KiB, one an address; never one of the account's own keys). Proton reads these from the signed card alone, and so does mail Picacho sends through Proton (`smtp::prefs::resolve`). A card left at Proton's defaults is saved as it was.
- Contact groups (Proton's labels of `Type` 2, `GET /core/v4/labels?Type=2`, at most 1,000) are group cards (`proton-group:<label id>`), their members the contacts with an address in the group (every contact address read, `GET /contacts/v4/contacts/emails`, 1,000 a page, at most 100 pages). Saving a group renames (`PUT /core/v4/labels/{id}`, its colour kept) or makes the label (`POST /core/v4/labels`, a colour from Proton's palette, a name not already a group's, at most 100 characters) and puts every address of each member in it (`PUT /contacts/v4/contacts/emails/label`) and those of contacts no longer in it out (`…/unlabel`), 100 a request; a member must be one of the account's Proton contacts. Deleting a group deletes the label; its contacts stay. A person's card can't become a group.

## Proton Calendar

A Proton account signed in without Bridge reads and writes Proton Calendar with its own session and keys (`sync/proton/calendar.rs`, through `manage/calendar.rs`). Every calendar path goes to Proton Calendar's API host, `https://calendar.proton.me/api`, as Proton's Calendar web app calls it; contacts and mail stay on the account's API host.

- Calendars: listed as the account's member of each (`GET /calendar/v1`); one is writable where it's personal (`Type` 0) and the member may write (`Permissions` & 16). **New calendar** makes one for the primary address (`POST /calendar/v1`), then gives it a key (`POST /calendar/v1/{id}/keys`): a new key locked with a random passphrase, the passphrase encrypted to and signed with the address's key (`KeyPacket` and `DataPacket` apart, as Proton's `setupCalendarKey` sends them). A calendar whose key can't be set up is deleted again. **Rename** changes the member's own name and colour (`PUT …/members/{memberID}`); colours are Proton's palette, the nearest one taken. **Delete** deletes a calendar the account owns or subscribes to (`DELETE /calendar/v1/{id}`), and leaves holidays (`…/managed`) and calendars shared with it (`DELETE …/members/{memberID}`), as Proton's settings do; Proton may ask for the password to leave one, and says so.
- Events are kept as Proton's apps split them (`getVeventParts`): UID, times, rule, EXDATE, ORGANIZER and SEQUENCE signed in the clear; summary, description, location and every property no part names encrypted with the event's session key and signed; STATUS, TRANSP and EXDATE in the calendar's signed part; guests in their own encrypted part. Picacho's own lines (`X-PICACHO-…`) stay home. Reminders are the member's (`Notifications`, ten at most; none written means the calendar's defaults). New events get Proton's UIDs (21 random bytes, unpadded base64url, `@proton.me`) and every object written carries Proton's PRODID form with Picacho's client ID and version.
- Saving changes an event in place (`{"ID", "Event"}` in `PUT …/events/sync`, with the session key it already has), so its guests' copies stay linked; a new event gets a new session key wrapped to the calendar key. Moving an event to another of the account's Proton calendars makes it there linked to what it was (`SourceCalendarID`, `UID`, `SharedEventID`, its session key wrapped to the new calendar's key) and deletes the old one as moved (`DeletionReason` 1), as Proton's apps move events. Changed occurrences are events of their own; those no longer changed are deleted.
- Guests: each is listed with Proton's token (`X-PM-TOKEN`, the SHA-1 of the UID and their canonical address from `GET /core/v4/addresses/canonical`) and only the parameters Proton keeps (CN, ROLE, RSVP); their answers go apart in the clear (`Attendees`: token, status, and any note they left, echoed). An event with guests is organized by the calendar's address. Guests added who are Proton users (keys at `GET /core/v4/keys/all?InternalOnly=1`, as for mail to them; Key Transparency isn't checked, as it isn't for mail) get the event in their calendar at once: `AddedProtonAttendees`, the session key wrapped to their address key. Guests taken off are named in `RemovedAttendeeAddresses`. Proton's servers send no invitations: Picacho emails them (iMIP) from the calendar's address, as Proton's apps do. Read back, each guest's answer is their token's status at Proton.
- Answering an invitation in a Proton calendar records the answer at Proton, as Proton's apps do: the event's session key is moved to the calendar key if it's still wrapped to the address's (`…/upgrade`), the guest's status is set (`…/attendees/{id}`), and their reminders are kept, set to the calendar's defaults or taken off (Proton's alarm policy); a series' changed occurrences whose answer now disagrees are asked again. Between Proton users (`IsProtonProtonInvite`) the calendar is answered first and the reply mail carries `X-PM-PROTON-REPLY;VALUE=BOOLEAN:TRUE`; otherwise the mail goes first. A reply marked so, to an event in a Proton calendar, is already recorded at Proton: the calendar is read again rather than written over.
- An answer to one repeat that isn't an event of its own at Proton (the organizer changed nothing of it) splits it off in the guest's copy (`calendar/split.rs`): that repeat is made a single edit in their calendar (a create with `IsOrganizer` 0, `RECURRENCE-ID` the repeat's start, the series' details and guests with their tokens, the guest's answer in `Attendees`, no reminders when declined and the calendar's otherwise, a new session key wrapped to the calendar key), as Proton's apps make one when an invitation changes one repeat. The series keeps its answer. Proton doesn't pass this answer on, so the reply mail isn't marked as between Proton users and goes first. A single edit is told by the event's `RecurrenceID`, else its clear signed part's `RECURRENCE-ID`.
- Sharing (Settings → Calendar → **Share**, the account's own calendars: `Owner` the member's address and `Type` 0): who it's shared with are its members (`GET …/members/all`, the account's own left out) and its invitations not accepted (`GET …/invitations`), at most 200 of each read. Someone new is invited by address (`POST …/members`): they must be a Proton user (`GET /core/v4/keys/all?InternalOnly=1`, a key that encrypts and verifies), not one of the account's addresses (compared canonically), and the members and waiting invitations stay at 49 or fewer; the calendar's passphrase session key (opened with `calendar::keys::unlock_with`, its signature verified) is wrapped to their key and signed with the owner's address key under the critical context `calendar.sharing.invite`, as Proton's `setupInvitation` does. Access is Proton's presets alone: see everything (96) or also change events (112), changed with `PUT …/members/{id}/permission` or `PUT …/invitations/{id}`; free/busy alone isn't offered. Stopping deletes the member (Proton may ask for the password first) or the invitation; a declined invitation asked again is deleted and sent anew. Taking someone off doesn't change the calendar's key: what they read stays readable to them, as in Proton's apps.
- Public links (Settings → Calendar → **Links**, the account's own calendars): listed (`GET …/urls`, at most 200) with their addresses rebuilt from the cache key encrypted to the member address's keys and, for every event, the key that opens the passphrase (`links::rebuild`), and their labels decrypted (at most 500 characters, a label that can't be read is shown as none); made (`POST …/urls`, `links::NewLink`: busy times alone, or every event with `PassphraseKey`, a label encrypted to the same keys, at most five a calendar) and deleted (`DELETE …/urls/{id}`, the address stops working). Addresses are secrets: shown and copied, never logged.
- Free/busy (the event editor's guests, Find a Time): each guest's busy times are asked of Proton Calendar (`GET /calendar/v1/{email}/busy-schedule`, the address percent-encoded, `Timezone` UTC, all four `Type`s, pages of 100 while `More`, at most 20 pages a type, a year a request, 100 people), clipped to the range and merged, at most 5,000 periods a person. Someone whose busy time Proton won't show (`IsDataAccessible` false, or not a Proton user) is left out, so their time reads as unknown rather than free; Proton out of reach, or the session over, fails the request.
- A guest's copy (`IsOrganizer` 0) changes only their reminders; the rest is the organizer's, and is shown as Proton has it.
- Proton Calendar's public links (`https://calendar.proton.me/api/calendar/v1/url/…/calendar.ics`) are subscribed to as feeds, named for Proton Calendar; a booking page (`https://calendar.proton.me/bookings#…`) is refused with a word on what it is.
- Booking pages (Settings → Calendar → Booking links, `sync/proton/booking.rs`): listed (`GET /calendar/v1/booking`; the pages are read from whichever array of the answer holds objects with a `BookingUID`), made (`POST /calendar/v1/booking`) and deleted (`DELETE /calendar/v1/booking/{BookingUID}`, percent-encoded). A page's secret is opened with the calendar address's keys, its `bookings.secret.<calendarID>` signature required, and kept only where it derives the page's UID; otherwise the page is listed without a link. Its title is decrypted from `EncryptedContent` with the password derived from the secret and `BookingKeySalt`. A page made here is the library's `page_fields` (new secret and salt, content with `withProtonMeetLink` as chosen, each slot signed), in the account's first own writable calendar, with the `MinimumNoticeMode` chosen (0 none, 1 two hours, 3 not the same day, 2 two days; two hours by default) and as `ConflictCalendarIDs` that calendar and those chosen of the account's (at most 25, each once); its slots are a week of the working hours from tomorrow, each the length chosen, `RRule` `FREQ=WEEKLY`, at most 200. A page is changed with `PUT /calendar/v1/booking/{BookingUID}` (percent-encoded): its secret opened and verified as above and its salt and calendar kept, `page_fields` is signed again with the new content, notice and busy calendars, and its slots (made again from the working hours where its length changed, else its own as listed, signed again). A page whose secret can't be opened isn't changed here. With `withProtonMeetLink` true, Proton makes a Proton Meet link for each booking as it's confirmed. Listed, a page's description, place, notice, busy calendars and Meet flag are read with its title. Links are written with the secret in base64url with padding, as `createBookingLink` writes them.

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

No value differs from the source. What the source adds:

- The UID's 28 characters are 21 random bytes in unpadded base64url (`generateProtonCalendarUID`); Picacho makes them the same way.
- The booking origin isn't a constant in the source: it's the Calendar app's origin (`getAppHref('/bookings', APPS.PROTONCALENDAR)`), `https://calendar.proton.me` in production, and a signed-in user's links may be `/u/<n>/bookings`, which Picacho recognizes too. The secret after `#` is base64url *with* padding (`createBookingLink`).
- The public link base is written whole in the source, `https://calendar.proton.me/api/calendar/v1/url/<id>/calendar.ics?CacheKey=…[&PassphraseKey=…]`, whatever app makes the link.
- `API_URL` is `/api` relative to each app's origin unless the build sets another (`packages/pack/lib/config.ts`).
- The client ID in the PRODID is the app's (`getClientID`): `web-calendar` on the web, its desktop builds' own on Windows, macOS and Linux. Picacho's is the `<platform>-<product>` of its `x-pm-appversion`, with its version.
- `withProtonMeetLink` is one of the four alphabetically sorted keys of a booking page's encrypted content (`description`, `location`, `summary`, `withProtonMeetLink`); `spec::BOOKING_CONFERENCE_FLAG_KEY` writes it as the page's **Add a Proton Meet link** says.

## Booking pages (Cal.com, Nextcloud Appointments)

`sync/booking.rs` asks each service with the person's own credentials, over `trust::http_client` (the proxy and certificate settings of their own servers), without following redirects (the credentials stay with the server they're for). HTTPS only, except on this computer; answers are read up to 8 MB and 200 pages; page ids in paths are letters, digits, `-` and `_` only.

- Cal.com (API v2, `cal-api-version: 2024-06-14`, `Authorization: Bearer <API key>`; `https://api.cal.com` unless a self-hosted API is given): `GET /v2/me` for the user name, `GET /v2/event-types` to list (`data` an array, or grouped under `data.eventTypeGroups[].eventTypes`), `POST /v2/event-types` (`title`, a `slug` made from it, `lengthInMinutes`, and `description` and an `address` location where given), `PATCH /v2/event-types/{id}` with `hidden` to hide or show, `DELETE /v2/event-types/{id}`. A page's address is `<site>/<user name>/<slug>`, the site `https://cal.com` unless given.
- Nextcloud Appointments (the Calendar app's `index.php/apps/calendar/v1/appointment_configs`, Basic sign-in with an app password, `OCS-APIRequest: true` so Nextcloud takes it without a browser's CSRF token): `GET` to list (`data[]`: `id`, `token`, `name`, `length` in seconds), `POST` to make one (`visibility` `PRIVATE`, the calendar chosen or `personal` as `targetCalendarUri` and its only free/busy calendar, `length` and `increment` the length chosen, and `availability`: `timezoneId` and each weekday's working hours as times on the week of 1 January 2024 in that zone), `DELETE …/{id}`. A page's address is `<server>/index.php/apps/calendar/appointment/<token>`.
- CalDAV servers and Pinal accounts have no booking pages: links made elsewhere are kept by hand (http or https, one line, at most 2048 characters).

## Meeting polls

`manage/meeting_polls.rs` sends a poll as an ordinary message from the account chosen (`Backend::send`, so recipient rules, signatures and the Sent copy apply), its subject ending in `(#id)` (six letters and digits without look-alikes). Answers are read from mail already downloaded, never asked of a server: messages of that account dated from ten minutes before the poll whose subject has the token, from one of the people asked, not in Sent or Drafts, not from the account's own addresses, and not automatic (`follow_up::automatic`). A reply's plain text, or its HTML's text without the quoted message, is read up to 20,000 characters; lines starting `>` or `|` are skipped, and a time's first answer counts. Each person's newest reply wins. A settled poll's invitation is an ordinary event saved to the calendar new events go to and invited as the event editor invites (`send_invitations`), or with no calendar here an iMIP REQUEST by mail alone. Every change to the polls is one transaction under the database's write lock (`Store::update_preference`), and a settled poll is claimed there (`Scheduling`) before its invitation goes, so the window and the background monitor never both send it; a claim older than ten minutes is left for the person to pick.

## Google Calendar and Contacts

A Google account's calendars and contacts go through Google's Calendar and People APIs (`sync/google.rs`, `manage/google_pim.rs`).

- Contact photos: Google takes them only through their own calls, never with the rest of a contact (`updatePersonFields` leaves `photos` out). A photo set here (embedded, a `data:` address) is decoded within bounds (20 MB as it came, 16,384 pixels a side), turned as its orientation says, made at most 1024 pixels a side and sent as a JPEG without its metadata (`PATCH /v1/{person}:updateContactPhoto` with `photoBytes`), after the contact is saved; one taken off is removed (`DELETE /v1/{person}:deleteContactPhoto`). A photo by address (another service's) isn't downloaded to be sent on. A photo that isn't a picture is refused before anything is saved.
- A Google Workspace account's directory (its organization's profiles and shared contacts) is searched like any directory (**Search the server** in Contacts, and people to share with): `GET /v1/people:searchDirectoryPeople` with both directory sources, at most 50 people, those without an address left out. It needs `directory.readonly`, asked for in the browser the first time the directory is searched (sharing doesn't ask; it searches once that's given). People found are kept until contacts are next read (`google-directory:`), never written back. Where the organization doesn't share its directory (Google answers 403), that's remembered until contacts are connected again. Personal Google accounts (gmail.com, googlemail.com) have no directory.

## Newer extensions

IMAP:

- `SASL-IR` (RFC 4959): AUTHENTICATE carries the first message.
- SCRAM's `-PLUS` forms (RFC 5802, 5929) are preferred where offered, with the tls-server-end-point binding (the certificate's hash). The same goes for SMTP, POP3 and ManageSieve. A server that doesn't offer `-PLUS` gets `n,,`, not `y,,`, since TLS-ending proxies would otherwise refuse the sign-in.
- Commands with literals of any bytes go through `stream::Literals`. The command's line ends at its first `{n}`, and each later piece is sent when the server answers `+`. A refusal is left for the imap crate to read.
- `REPLACE` (RFC 8508): a draft's new version replaces its copy (`UID REPLACE`). The `APPENDUID` gives the new UID, and the old copy is not expunged separately.
- `MULTIAPPEND` (RFC 3502): imports go 50 messages or 4 MB per APPEND, and are listed at once from `APPENDUID`'s set. A refused batch is retried one message at a time.
- `CREATE-SPECIAL-USE` (RFC 6154): a Sent, Archive, Trash, Junk or Drafts folder the server lacks is made with `CREATE … (USE (\Sent))` in the personal namespace (`Connection::standard_folder`).
- `STATUS=SIZE` (RFC 8438): without QUOTA, Settings shows the space all mailboxes use, with no limit. This needs Picacho-Patches' imap-proto 0007. Without it, the size isn't asked (`reads_status_size`), since the unpatched parser can't read the reply and the session would fail.
- `UNSELECT` (RFC 3691) leaves a mailbox without expunging it.
- `SEARCHRES` (RFC 5182): waking a snoozed message searches with `RETURN (SAVE ALL)`, then STOREs and MOVEs `$`, exactly the messages found.
- `CATENATE` (RFC 4469), `URLAUTH` (RFC 4467) and SMTP's `BURL` (RFC 4468): sending through an IMAP account's own outgoing server with attachments of 1 MB or more works as follows. When both servers can, the message is first filed in Sent (APPEND, or CATENATE with the original's IMAP URL where a forward attaches it whole). Then `GENURLAUTH` authorizes a `submit+` URL, and the outgoing server is given `BURL <url> LAST`. If the send fails, the filed copy is removed again. This also needs imap-proto 0007 (`reads_urlauth`).

SMTP: `BINARYMIME` (RFC 3030) for messages with NULs, bare CR or LF, or lines over 998 octets (BDAT only), drafts and messages sent as they are alike. A server refusing EHLO with 500 or 502 gets HELO and no extensions.

JMAP:

- `Email/queryChanges`: each mailbox keeps its query's `queryState`. With it, a check reads the messages added to the listing and asks about those removed (moved: their row is updated; gone: removed). It then takes flags from `Email/changes`. A server that can't say (or with more than a page of changes) has the mailbox listed again.
- `Thread/get` brings an open conversation's messages from other mailboxes (as Gmail's API threads and Microsoft's and Exchange's conversations do for theirs, and a `thread:` search in All Mail). They are kept out of the list (`thread_extras`), and `Thread/changes` (with each mail check) marks changed conversations to be completed again.
- Submissions: `EmailSubmission/get` gives `undoStatus` and each recipient's `deliveryStatus` (Delivery, in a sent message, with who read it: `displayed`). The envelope carries what SMTP's would, where `submissionExtensions` lists it (values xtext-decoded, RFC 8621 §7): RET and ENVID, and NOTIFY and ORCPT (`rfc822;` or RFC 6533's `utf-8;`) per recipient, as the account asks; MTRK with its own `draft@domain` envelope id (each Bcc copy `draft-bccN`), its secret kept as SMTP's is; MT-PRIORITY in the server's profile's range; SUBMITTER (the purported responsible address); RRVS per recipient; CONPERM where a part has Content-Convert; and HOLDFOR instead of HOLDUNTIL for a message due within five minutes or as far ahead as the server holds. `EmailSubmission/query` lists those still `pending` (held with HOLDUNTIL), and `EmailSubmission/set` with `undoStatus: canceled` takes one back, its message returned to Drafts as `$draft`. Submission ids are kept by Message-ID (the last 500). `EmailSubmission/changes` marks delivery lines to be read again.
- `Identity/set` renames, adds and removes the server's sending addresses, and edits one's name, `replyTo`, `bcc`, `textSignature` and `htmlSignature` (at most 50 addresses each).
- `Email/copy` copies between accounts the same sign-in reaches. Without it, `Blob/copy` and `Email/import` do the same.
- `Email/parse` previews an attached message of one too large to download.
- The Blob extension (RFC 9404): small uploads (Sieve scripts) go inline with `Blob/upload`, and the header block of a message too large to keep is read with `Blob/get`'s offset and length, for Check sender.
- `MDN/send` (RFC 9007) sends read receipts where the account has it, marking `$mdnsent`.
- JMAP for Calendars and Contacts (`sync/jscal.rs`): JSCalendar events and JSContact cards become the same events and cards CalDAV and CardDAV give. Events are created with `sendSchedulingMessages: false`, and participants are given `scheduleAgent: client`. A card edit patches only what changed, keeping each unchanged address's and number's entry (and labels). A new photo is uploaded into the card's account and given as a `blobId` (RFC 9610 §2.2; up to 8 MB, an image's media type else `application/octet-stream`); a server that takes no uploads keeps the `data:` URI. The calendar or contacts "server" is then the account (`jmap_account`), and hrefs are `jmap:<id>`. Calendars, task lists and address books others share with the sign-in are in their accounts (RFC 8620 §2: listed in the session with `isPersonal` false and the Calendars, Tasks or Contacts capability; JMAP Sharing, RFC 9670), at most 50 of them (`MAX_SHARED_ACCOUNTS`), and read alongside the sign-in's own: their collections are named "Name (owner)", those unsubscribed from (`isSubscribed` false) left out, and ids from there are `<accountId>:<id>` (`:` is never in a JMAP id, RFC 8620 §1.2), so hrefs are `jmap:<accountId>:<id>` and the rest of Picacho keeps them as any other. Every call goes to the account an id is from (`jscal::route`); an id from an account that no longer shares is refused rather than sent. A state covering several accounts is `picacho-states:` and JSON by account (a plain state is the own account's, as before anything was shared); `/changes` follows each account from its own state, and an account newly shared, or no longer, means reading everything again. An event or task moved to a calendar or list in another account is created there from the whole of its JSON where it was (what Picacho doesn't model comes along; ids, membership and what the server sets don't), with Picacho's changes over it, and then removed where it was; its version is checked first, as for an edit. A shared calendar keeps its owner's name; renaming it changes only its colour, which is the sign-in's own.
- JMAP for Task Lists (`urn:ietf:params:jmap:tasks`, draft-ietf-jmap-tasks-07; also `sync/jscal.rs`): where the server has it, the tasks still to do are read with `Task/query` (`progress`: needs-action or in-process; every task, sorted here, where the server can't filter so) and `Task/get`, and kept apart from events with the lists (`calendar_task_lists`). Only lists subscribed to and visible (`isSubscribed`, `isVisible`) are shown, the default (`isDefault`) first, then by `sortOrder`; a task in several lists shows in the first of them shown. Edits patch only `title`, `description`, `priority`, `keywords` (tags), the `parent` relation in `relatedTo` (other relations stay), the task's link in `links` (Picacho's own under the key `picacho`, else the first by key), `due` (in the zone the task already has, so its `start` keeps its meaning; a floating task stays floating, in the reader's zone), `progress` with `percentComplete` (`in-process` for a task under way, `needs-action` otherwise; a task waiting on others is `needs-action` with the vendor property `pinal.tech:waiting: true`, RFC 8984 §3.3, taken off with `null`) and `sequence`, over the version read (`ifInState`); alerts, other lists and the rest stay. Removing the due date also removes what would leave the task invalid (§4.6, §5): its `timeZone` and `showWithoutTime` where it has no `start`, and alerts relative to a time it no longer has. New tasks go to the default list where it can be written (`myRights.mayWrite`), else the first that can; an account with no writable list gets one named Tasks where it may (`mayCreateTaskList`), but a hidden one isn't used or doubled. Once read, only changes are (`Task/changes`, the state kept in `calendar_task_state` with a fingerprint of the lists shown and their default alerts; when those change, or the server can't say, all is read again). A repeating task (`recurrenceRule`, or RFC 8984's `recurrenceRules`) is listed as one occurrence: of those after the last finished one and not excluded, the latest already due, else the next (occurrences missed before it aren't listed one by one). Marking it done, or changing its due date, writes that occurrence's `recurrenceOverrides` entry (the whole entry where the task has no overrides yet, §4.6.1); its title and notes are the series'. Deleting it deletes the series. Repeating tasks are read again at every sync, as the occurrence to do moves on with time. Display alerts become reminders before the due time, with the other reminders: relative to the due time (`relativeTo: end`), the start, or at a time; the lists' defaults where the task uses them (§5.1); not those acknowledged at or after they fire (§5.2), nor email alerts. `TaskNotification`s join the calendar notices and are destroyed once kept. A server without the capability has no tasks.
- Microsoft To Do (`sync/graph/todo.rs`) and Google Tasks (`sync/google/tasks.rs`, through `sync/tasks.rs`): a mail account's task service is a calendar source of tasks alone (`Server::tasks_only`, beside the others), asked for once on top of the sign-in (`Tasks.ReadWrite`, `auth/tasks`, kept with the account's other extra scopes). It isn't a place for new events. Each sync reads the lists (To Do's `/me/todo/lists`, the default list first, Outlook's flagged-email list read-only; Google's `users/@me/lists`, its first the default) and the tasks still to do (`$filter=status ne 'completed'` with `linkedResources`; `showCompleted=false&showHidden=false`), kept as `todo:`/`gtasks:` lists and tasks whose UID is the service's id. Both keep a due day, not a time: a timed due date is sent as its local day. To Do maps importance to priority (high 1, low 9, normal none), categories to tags, `inProgress` to IN-PROCESS, `waitingOnOthers` to waiting and `deferred` to DEFERRED (each written back as it was), its reminder to a reminder before the due day, and keeps the email a task was made from as a linked resource of Picacho's (`externalId`, the `mid:` link; added to an existing task with a POST to `linkedResources`); a task's steps (`checklistItems`, read with `$expand`) are its subtasks, with UID `task#step`: the unchecked ones of tasks to do are listed, a subtask made here is a step (`POST …/checklistItems`), and checking, renaming and deleting one patch or delete the step; steps have no steps. Google keeps a subtask's `parent` (set on creation, `?parent=`), and the email link on the notes' last line, read back off them; Gmail's own `links` are read as the link where there's none. What a service doesn't keep is kept per source (`calendar_task_extras`, by UID) when a task is saved there and put back when it's read: a Google task's priority, tags and whether it's under way or waiting (a step's too; dropped once the service has it done); a To Do priority finer than its importance, where its importance is still the same; a due time, where the service still has it due on that local day; a step's notes, link and due date. Entries for tasks gone (and not in the history) are dropped at the next sync.
- The Completed history (`calendar_tasks_done`, per source): what was marked done here, and what the servers say was done in the last 90 days, read when the history is shown (`sync_completed_tasks`): CalDAV's VTODOs with COMPLETED in a `time-range` (RFC 4791 §9.7.2; servers that refuse that are asked for every VTODO with COMPLETED, and the recent kept); JMAP's tasks with `progress` completed, the newest 300 by `updated` (unsorted where the server can't sort by it), `updated` taken as when it was done; To Do's completed tasks (`status eq 'completed'`, up to 2000 per list, its `completedDateTime`) and checked steps (`checkedDateTime`); Google's (`showCompleted`, `showHidden`, `completedMin`). Up to 300, newest first. Opening one again saves it as to do (STATUS NEEDS-ACTION, `progress` needs-action, `notStarted`/an unchecked step, `needsAction`), or, dropped on the Board's In progress or Waiting, as that status in the same save, and puts it back with the source's tasks. Repeating tasks aren't kept there.
- Moving a task to another list: within a JMAP account, its `taskListIds` change in place (with its subtasks'); anywhere else, it is saved anew in the list, everything it has kept (a CalDAV task's source lines, its alarms and other apps' properties, its link), its subtasks after it under its new UID, then taken out of the list it was in.

Later additions:

- STARTTLS for incoming mail (`Account::incoming_starttls`): IMAP's STARTTLS and POP3's STLS (RFC 2595) upgrade before any other command; a server not listing STLS, or refusing it, is left without signing in, and bytes sent before the handshake are refused.
- POP3: `TOP n 0` lists older mail by headers (sizes from `LIST`); `Backend::read` downloads one whole by its UIDL. RFC 2449/3206 response codes are read (`pop::Rejected`): `LOGIN-DELAY`, `IN-USE` and `SYS/TEMP` pause background work as `[THROTTLED]` does, and aren't access failures. `UTF8` is sent before signing in where listed.
- ManageSieve: `NOOP` after signing in (RFC 5804 servers), `HAVESPACE` before uploading, an inactive script replaced by `PUTSCRIPT` under another name then `RENAMESCRIPT`, and response codes (`QUOTA`, `TRYLATER`, `REFERRAL` within the same domain only, `WARNINGS`).
- SMTP: `MT-PRIORITY=-4|4` for low/high priority (`Draft::priority`, also as Importance and X-Priority headers), `BY=<seconds>;R` from `Account::deliver_within_hours` where `DELIVERBY` is listed, never below the server's minimum.
- IMAP: `ENABLE IMAP4rev2` where both revisions are listed (then `Extensions::as_rev2`); `WITHIN` (YOUNGER/OLDER) and `SEARCH=FUZZY` in server searches; `ESORT` with `PARTIAL` for one sorted page and a count; `MULTISEARCH` (`ESEARCH IN (mailboxes …)`) for All Mail and Starred, falling back to folder by folder; `INPROGRESS` lines renew the 90-second response budget; quota is the fullest of the inbox's and Archive's and Sent's roots; `GETJMAPACCESS` names a JMAP server for Settings, whose **Switch to JMAP** moves the account there (`Backend::switch_to_jmap`): only to an https session in the IMAP server's registrable domain (as sign-in redirects, since the password goes there), with no changes waiting offline; the session address is kept as the account's (`jmap_session_url:`), the account signs in again over JMAP (a browser sign-in with the JMAP server's registration), and its cached mail is forgotten and listed again.
- JMAP calendars and contacts: `CalendarEvent/changes` and `ContactCard/changes` from the state last read (`calendar_jmap_state`; the contacts server's `states["jmap"]`), whole reads paged by `anchor` (the last page's final id; `position` where the server lost it) and `limit`, and gets split by `maxObjectsInGet`. Each event and card keeps its own version (`updated`, else a hash) and is read again before an update; a different one is a `jscal::Conflict`, not an overwrite (ifInState would refuse for any other object's change). `Principal/query` and `Principal/getAvailability` give free/busy; `ParticipantIdentity/get` adds your invitation addresses (`calendarAddress`, or earlier drafts' `sendTo`; at most 200), and `ParticipantIdentity/set` adds (in the form the server's own use, the other tried once on `invalidProperties`), renames and removes them; the defaults are `CalendarPreferences/get`'s singleton (`defaultCalendarId`, `defaultParticipantIdentityId`), else the calendars' and identities' `isDefault`, and are set with `CalendarPreferences/set`, else each object's /set `onSuccessSetIsDefault`; the server's default calendar is where new events go until one is chosen here, and a choice is told to the server (not for a calendar another shares); `CalendarEventNotification` (the newest 100 by `/query` sorted on `created`, else `/get` of all, at most 100) and `ShareNotification` are shown once and destroyed. Recurrence rules carry `rscale`, `skip` and `firstDayOfWeek` both ways as RRULE's RSCALE, SKIP and WKST (`5L` leap months kept; a calendar name only of letters, digits and dashes). Sharing (Settings → Calendar and Contacts, and Tasks for a task list) reads a calendar's, address book's or task list's `shareWith` (`Calendar/get`, `AddressBook/get`, `TaskList/get` with `properties`; a task list's rights as a calendar's without free-busy: Read gives `mayReadItems` and `mayUpdatePrivate`, Read & write also `mayWriteAll`, `mayWriteOwn` and `mayRSVP`) and changes one person at a time with a `shareWith/<principal id>` patch (RFC 8620 §5.3, the id JSON-Pointer-escaped), or the whole map where it was null, merging over the rights they had (`jscal::share_one`, `share_rights`); the principals capability is in `using` for those calls. People are found by `Principal/query`'s `text` filter (RFC 9670 §2.3), at most 50, then `Principal/get` with only `id`, `type`, `name` and `email`; a server without it (`unknownMethod`, `unsupportedFilter`) has its directory read whole and searched here. The session's `currentUserPrincipalId` keeps the sign-in out of both. Search the server in Contacts adds directory people as `jmap-directory:` cards, dropped at the next read and never written back. PushSubscription (RFC 8620 §7.2) is used on Android where a UnifiedPush distributor is installed (`manage/jmap_push.rs`, `UnifiedPush.java`), and on iOS with Picacho's push relay as the distributor (`manage/apns_push.rs`): each JMAP account is an instance; its endpoint is subscribed with this installation's Web Push keys (P-256 and an auth secret in the keychain, `sync/webpush.rs`, RFC 8291 `aes128gcm`) for `Email`, `Mailbox` and `EmailDelivery` and the calendar, task and contact types (a subscription made for fewer has its `types` updated once), whose changes are noted as the event source's are, the server's VAPID key (RFC 9749 `applicationServerKey`) passed to the distributor, a changed key starting over (§5); the pushed PushVerification's code is set on the subscription, changes have the account checked (the background monitor's `check_once` when it isn't running), and subscriptions near expiry are extended. On Linux and the BSDs the desktop's UnifiedPush distributor, over D-Bus, is the distributor (`manage/unified_push.rs`): while a verified subscription's pushes come, the account's watcher holds no event source. macOS and Windows have no distributor an app can use, so there the event source and WebSocket stay.
- CalDAV/CardDAV: `PROPPATCH` renames (and recolours), `DELETE` of a collection removes it; `max-resource-size` and `supported-address-data` are read; `Schedule-Tag` is kept and sent as `If-Schedule-Tag-Match`; with server scheduling, the `schedule-inbox-URL` is read after each sync, noted and emptied; RFC 4331 quota; RFC 8607 `?action=attachment-add` where the calendar lists `calendar-managed-attachments`.
- iCalendar: every object written gets a VTIMEZONE for each TZID it uses (`ical::with_timezones`), built from the time zone database's offset changes over the years its times cover.

More recent additions:

- IMAP: `UTF8=ACCEPT` follows RFC 9755: a message with UTF-8 headers is appended plainly, and only a server still on RFC 6855 that refuses it gets the `UTF8 (~{n})` item (never in a rev2 session). `MESSAGELIMIT`/`SAVELIMIT` (RFC 9738) cap how many messages one command names, and a FETCH cut short (`[MESSAGELIMIT n uid]`) continues below the UID given (at most 10,000 times, and not when the server names the same UID again), for every listing of headers (`list_messages`, `list_uids`), flags (full and incremental checks) and the drafts folder (`Connection::fetch_rows`): the rows come whole from the session, the tagged reply's code from the tap's last line (`Tap::last_line`, 8 KB), which a reply past the tap's 64 KB copy would otherwise lose. MULTIAPPEND names at most SAVELIMIT messages per command, so a batch may take several; where a later one fails, those added are listed (APPENDUID) and said (`PartlyAppended`), and only the rest is added one at a time, never tried as a batch again. `LIST-MYRIGHTS` (RFC 8440) fills the rights cache from one listing. `LANGUAGE` (RFC 5255) asks for the server's replies in the interface's language, and `I18NLEVEL=2` the Unicode comparator. `[REFERRAL imap://…]` on signing in (RFC 2221) is followed once within the same registrable domain, else named; on SELECT (RFC 2193) the folder's server is named. With `MAILBOX-REFERRALS`, the listing has the mailboxes on other servers too: `LIST (REMOTE) "" "*" RETURN (…)` with LIST-EXTENDED (RFC 5258 §3.1; marked `\Remote`), else `RLIST "" "*"`, and subscriptions `LIST (SUBSCRIBED REMOTE)` or `RLSUB "" "*"`. `IMAPSIEVE=sieve://…` (RFC 6785) names the ManageSieve server for filters (within the account's domain). An account's Settings page shows what its server offers (`manage/extras.rs`, `display/server_extras.rs`): folders' notes (`/shared/comment` and `/private/comment`, from `LIST-METADATA`, RFC 9590, or folder by folder), the filter run on mail moved to Junk (`/shared/imapsieve/script` on the folder found by its special use) and the searches kept on the server (`FILTERS`, RFC 5466): saved searches copied there (`/private/filters/values/<name>` with the search as IMAP keys, its text as `/private/filters/descriptions/<name>`), listed with `GETMETADATA (MAXSIZE 65536 DEPTH 1) "" (/private/filters/values /private/filters/descriptions /shared/filters/values /shared/filters/descriptions)` (at most 500; names of at most 255 bytes Picacho could ask for again, without control characters; never criteria with a line break; a shared one named as one of the person's own is left out, the FILTER key finding the person's own), the person's own removed with `NIL`, and run with the `FILTER "<name>"` search key (`FILTER "<name>" FLAGGED` in Starred) on the open folder, or for All Mail and Starred on the account's folders as a server search (MULTISEARCH where offered), the newest 200 as any server search (`UID SORT … RETURN (COUNT PARTIAL …)` where offered). The criteria themselves are only shown, never sent back. A tab showing one keeps its name and runs it again. The reader shows and edits a message's note (`ANNOTATE-EXPERIMENT-1`, RFC 5257 `/comment` `value.priv`) where the server keeps them, asked once a message is opened (whether the server has ANNOTATE is remembered per account, so a server without it isn't asked again): a note of one 7-bit line goes quoted, others as a literal (LITERAL+ where offered, else synchronizing). Every `SETMETADATA` value (RFC 5464 §4.3: lists, settings, team notes, kept searches, folders' filters) goes the same way: quoted where it is one line of 7-bit text (any text once `UTF8=ACCEPT` is on), else a literal holding its bytes as given, line breaks included (LITERAL+, or LITERAL- up to 4096 bytes, else synchronizing, sent once the server says to go ahead); NULs are left out. Elsewhere, and on every other kind of account, notes are kept by `manage/message_notes.rs` (see below). The patched imap-proto reads any well-formed `/shared/…` or `/private/…` METADATA entry (patch 0010) and FETCH's `ANNOTATION` item as `AttributeValue::Annotation` (patch 0011). Sorted by sender or recipient, one IMAP folder is ordered by the server where it has `SORT=DISPLAY` (RFC 5957): `UID SORT (DISPLAYFROM REVERSE DATE) US-ASCII ALL` (`REVERSE DISPLAYFROM`, `DISPLAYTO` likewise), ties newest first as the list keeps them; by subject or size (`SUBJECT`, `SIZE`, RFC 5256), only while the list has placeholders, which only the server can place (and then until another order is chosen, so filling the last ones doesn't reorder the list). At most 200,000 UIDs are placed, looked up by the mailbox's generation (`account:mailbox:validity:`), placeholders included; listed mail without a name or subject goes last as anywhere (the server sorts it first), and mail the order lacks follows, ordered locally, until it's asked again (at most every 30 seconds; two minutes after a failure). Servers with SORT but not SORT=DISPLAY aren't asked for a name order: `FROM` sorts by the address's mailbox, not the name shown. With `CONTEXT=SORT` (RFC 5267 §4) that order is kept current while the list shows it (`manage/live_context.rs`, `sync/imap_context.rs`): a connection of its own EXAMINEs the folder, asks `UID SORT RETURN (ALL UPDATE) (…) charset ALL` (ESORT's ALL in sort order, ranges ascending, §3.2), and waits in IDLE (renewed every nine minutes); the `ADDTO`/`REMOVEFROM` of unsolicited ESEARCH replies carrying that command's tag are applied in order (an ADDTO's position 1-based; a sorted context's position 0, a position past the end, more than 200,000 results, an update that can't be read or an IDLE copy cut short at its limit has the order asked for again, the old context cancelled first with `CANCELUPDATE`; eight such in a row give up), and the whole order goes to the window after each change. `CONTEXT=SEARCH` does the same for a server search of one folder (`UID SEARCH RETURN (ALL UPDATE) …`, its text as literals where UTF8=ACCEPT is off), whose results the window asks for again when its matches change, keeping those shown meanwhile. `[NOUPDATE]`, a refusal, no IDLE, or a virtual mailbox say it can't (not asked again for that account and kind this session); a dropped connection is tried again after 30 seconds, doubling, five times. Updates can come during any command, which the imap crate's typed replies refuse, so a context never rides a pooled connection; showing another list closes the connection, ending its context. `URLFETCH … BINARY` (RFC 5524): an `imap://…;URLAUTH=…;UID=…` link opened from mail (at most 4096 bytes, no spaces, quotes or controls) is fetched through the account whose IMAP server is the URL's host (the one signing in as its user where several are; never another server), as `URLFETCH ("url" BINARY)`; the reply's URL is passed over whole (quoted or a literal) and its literal8 read, NIL being nothing. A server with `URLAUTH` but not `URLAUTH=BINARY` is asked `URLFETCH "url"` (RFC 4467 §7): a part comes in its transfer encoding and is decoded here only where it's unmistakably base64 (two lines or more, all but the last of one length from 60 to 76, a multiple of 4, only base64's alphabet), else saved as it came. Settings → account → Links to your mail sends `RESETKEY` (RFC 4467 §6.3), revoking every URL the server authorized. `CONVERT` (RFC 5259, with BINARY; Picacho-Patches' imap-proto 0014, `reads_convert`): an attachment the preview can't show is converted by the server: `UID CONVERT uid (NIL) (AVAILABLECONVERSIONS[section])` lists what it can make, then `UID CONVERT uid ("application/pdf") BINARY[section]` (else `text/plain` with `charset utf-8` and `unknown-character-replacement ?`, else `text/html`), at most 64 MB; a part's section is its BODYSTRUCTURE leaf's (checked against the type or name listed) where the message was downloaded whole. An `ERROR` phrase or NO is no conversion. Whether a server converts is noted as connections learn its capabilities, in memory only. `UNAUTHENTICATE` (RFC 8437) is used when an account's password changes: the pooled connection asks `CAPABILITY` again once signed out and signs in as a new connection would (`imap::password_sign_in`: SCRAM, then `LOGIN` unless `LOGINDISABLED`, then PLAIN, LOGIN, NTLM, CRAM-MD5, with SASL-IR and the connection's own channel binding; Picacho-Patches' imap 0004 `Session::authenticate`), then everything learned of the session is forgotten (capabilities, folders and their counters, namespaces, rights, APPENDLIMITs, ENABLE's state, the selected mailbox) and LANGUAGE, the comparator and ENABLE are sent again; COMPRESS stays. Without it, or if any of that fails, the connection is closed as before.
- IMAP, smaller pieces: a change queued offline keeps how far the cache had seen each mailbox (`QueuedChange::seen`, its HIGHESTMODSEQ) and is replayed as `UID STORE set (UNCHANGEDSINCE modseq) …` (CONDSTORE, RFC 7162 §3.1.3): messages the server says changed since (`[MODIFIED set]`, at most 100,000 UIDs read) keep the other app's change and have their flags read into the cache, but for those this replay changed itself, which get the change unconditionally. A resynchronizing SELECT sends its known UIDs only while their set is at most 4,096 bytes, and seq-match-data (up to 24 UIDs with their sequence numbers, closer together towards the newest, RFC 7162 §3.2.5.2) where the cache holds the whole mailbox as last seen, never under UIDONLY; a server refusing QRESYNC's parameters is selected plainly, and the check asks `UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE m VANISHED)` (§3.2.6), whose `VANISHED (EARLIER)` and unsolicited `VANISHED` lines (read from the reply's text) remove what went without a full search. Undo finds a moved message by `EMAILID` (OBJECTID, RFC 8474 §6, an objectid of 1 to 255 of `A-Za-z0-9_-`) rather than by Message-ID where the server has OBJECTID. Searches take `saved-after:`, `saved-before:` and `saved:`, sent as `SAVEDSINCE`/`SAVEDBEFORE` where the server has SAVEDATE (RFC 8514 §4), else checked here by the save date, or when it arrived. A message holding NULs is appended as literal8 (`APPEND … ~{n}`, RFC 3516 §4.4; MULTIAPPEND and REPLACE too) where the server has BINARY, and an attachment too large to fetch whole comes decoded in 8 MB pieces (`UID FETCH uid (UID BINARY.PEEK[section]<offset.8388608>)`), falling back to its transfer encoding decoded here where the server can't decode it (`[UNKNOWN-CTE]`). LIST-EXTENDED's selection options: `SPECIAL-USE` (RFC 6154 §3) finds a standard folder before the session listed every folder, `REMOTE` (above), and `SUBSCRIBED RECURSIVEMATCH` under Only subscribed folders, whose `CHILDINFO` keeps a folder that isn't subscribed but holds one that is (Picacho-Patches' imap-proto 0016 parses LIST's extended data). SASL `ANONYMOUS` (RFC 4505) signs in where offered for the user name `anonymous`, the password sent as the trace (trimmed, no control characters, at most 255 characters); `NTLM` (NTLMv2 with MsvAvChannelBindings and MsvAvTargetName `imap/host`, as for EWS) where the server disables LOGIN and offers neither SCRAM, PLAIN nor LOGIN.
- SMTP: `SUBMITTER=` (RFC 4405) with the message's purported responsible address; `MTRK=` (RFC 3885) with delivery receipts, the ENVID then `draft@domain` (each Bcc transaction its own, `draft-bccN@domain`; the domain's SHA-1 where it would pass 100 characters) and the secret kept by Message-ID (`mtrk:<account>`); the sent message and a delivery report about it then offer Track Delivery, an MTQP query (RFC 3887, `sync/smtp/mtqp.rs`): the submission server's `_mtqp._tcp` SRV target or itself on port 1038, STARTTLS where offered, `TRACK envid secret`, message/tracking-status parts (RFC 3886) read as delivery statuses, and a `transferred` recipient followed to its next server (public addresses only, six servers at most); `RRVS=` (RFC 7293) on each recipient with when mail was first heard from them (a `first_heard` table kept by triggers as mail is saved, and filled in the background from the mail an existing store already had), where the server lists RRVS; `CONPERM` (RFC 4141) where a part carries Content-Convert. `ETRN` (RFC 1985) and ODMR's `ATRN` (RFC 2645, port 366, `sync/smtp/odmr.rs`: the relay's mail taken as an SMTP server and appended to the IMAP inbox) are offered in the account's Settings, for the domains written there, once the outgoing server was seen listing them (`relay_offer:<account>`). Turned around, Picacho's end lists `8BITMIME`, `PIPELINING` (replies held until the relay's buffered commands are answered, RFC 2920 §3.2), `CHUNKING` (`BDAT` chunks taken as is; a chunk outside a transaction is read past and refused) and `SIZE 104857600`. A message larger than that is refused (552, by its declared `SIZE=` before it is sent); past 256 MB a turn (envelopes counted), 10,000 messages or 1,000 recipients a message, the relay is told to keep the rest for the next turn (452). Command lines are read to 4,096 octets, messages in 64 KB pieces for at most 30 minutes each, and a turn ends after two hours (421); a DATA line longer than a piece is unstuffed only at its start. Messages taken (answered 250) are kept even where the relay then breaks the session.
- Reading: fields downgraded on the way (RFC 6857, RFC 6858: `addr :;` groups, `Downgraded-*`) are restored; `Delivered-To` (RFC 9228) is kept and counts when choosing the address a reply goes out from; SMTP TLS reports (RFC 8460, `application/tlsrpt+gzip`/`+json`, or a generic type named `….json.gz`) and DMARC aggregate reports (RFC 7489 §7.2, `….xml.gz`, `….zip` or XML, matched by their reporters' `receiver!domain!begin!end` file names or "Report Domain:" subjects) are shown above the message as tables, read once per message from its downloaded source (inflated to 16 MB at most, XML without DTDs and to 1,000,000 nodes, the 50 largest rows kept with totals over all), the DKIM selectors a DMARC report saw signing for one of your domains kept (`dkim_selectors:<domain>`) for its health check; a JMAP server's S/MIME verdict (RFC 9219 `smimeStatus`, `smimeErrors`, `smimeStatusAtDelivery`, `smimeVerifiedAt`) is kept and shown in the details (the verdict at delivery where it differs, and when it was last checked), and requests reading mail name the `smimeverify` capability; parts a server converted (RFC 4141 §8 `Content-Previous`, with `Content-Features`) are listed in the details. Search: `is:signed` (a Content-Type of multipart/signed or signed-data) and `is:verified` (JMAP's `hasVerifiedSmime`, RFC 9219 §4.2, where the server verifies; checked here on what other servers find, so only such servers' mail matches). The account's Settings checks its own domain's health, for accounts on other providers (Domain health; `manage::diagnostics::checks::check_domain`, also run by Diagnostics): SPF (RFC 7208: one `v=spf1` record, DNS-querying terms counted across `include`/`redirect` to the limit of 10, `ptr`, how it ends), DKIM keys (RFC 6376/8463: `k=`, key size, `p=` empty, `t=y`) under the selectors seen in the newest downloaded Sent mail's `DKIM-Signature` headers and in DMARC reports, then common ones (24 at most), DMARC (RFC 7489: the domain's or its organizational domain's record, and `<domain>._report._dmarc.<rua domain>` for report addresses at other organizations, §7.1), MX (null MX, RFC 7505), MTA-STS, TLS-RPT (`_smtp._tls` TXT, RFC 8460 §3), DANE for the MX hosts (RFC 7672), BIMI (record, HTTPS SVG logo address, mark certificate verified) and WKD (the policy file and the address's key, checked for a usable key naming it). Lookups run several at once on the DNS runtime (`auth::txt_many`); the groups on threads of their own, going the account's network way.
- WebDAV: PROPFIND and PROPPATCH ask `Prefer: return=minimal` (RFC 8144); PUT asks `return=representation`, and the stored version sent back replaces what was written. A new resource refused its name (403/405/409) is POSTed to the collection's `add-member` (RFC 5995). Moving an event uses `REBIND` (RFC 5842) where the server lists `bind` (asked once per server, `caldav::classes`); there, the event editor's Also In adds the event to another calendar of the server with `BIND` (the same name, `Overwrite: F`; its listing's ETag read back) and takes it out of one with `UNBIND`, and deleting it deletes each binding: listings of one UID are bindings where their `resource-id` (RFC 5842 §3.1) is the same, else where they share a strong ETag (`caldav::bindings_of`); separate copies are left alone, and UNBIND is sent only for a binding with another. An event opened in the editor is locked where the server lists class 2 (`LOCK`, exclusive write, `Depth: 0`, `Timeout: Second-300`, owner "Picacho (user)"; refreshed at half the timeout the server grants with an empty `LOCK` and `If: (<token>)`; `UNLOCK` when the editor closes, and for every lock held when Picacho quits, waiting at most three seconds). Held locks are also kept in `calendar_held_locks` (never backed up), and those a Picacho that ended without releasing them left are unlocked at the next launch. Tokens must be URIs safe in a header (`dav::locks::is_token`) and are kept by resource URL in `dav::locks` (at most 32): every request to a locked resource but LOCK and UNLOCK carries `If: <url> (<token>)`, and a 412 to such a request is sent once more without it (a 423 then means the request's own condition failed; success, that the lock was gone, which is forgotten). A 423 elsewhere is `dav::Locked`. Access control (RFC 3744: `acl`, `ACL`, `acl-principal-prop-set`, `principal-property-search`) shares calendars and address books (`caldav::share`, `carddav::share_book`; Settings → Calendar and Settings → Contacts, with people found by `principal-property-search` from the CalDAV or CardDAV principal).
- CalDAV: calendars and address books taking only jCal/xCal or jCard/xCard (RFC 7265, RFC 6321, RFC 7095, RFC 6351, `sync/jcal.rs`) are read and written in that form, and so is the scheduling inbox (its `supported-calendar-data`, asked once per inbox). Calendar REPORTs send `CalDAV-Timezones: F` (RFC 7809); a TZID neither defined nor in the IANA database is fetched from the calendar home's `timezone-service-set` (TZDIST, RFC 7808, `sync/tzdist.rs`), or found by that name among the service's aliases (`find`) and renamed, and put in before reading; new calendars get `calendar-timezone-id` where the home lists `calendar-no-timezone`. `supported-rscale-set` (RFC 7529 §10.1) is read and checked. Working hours (RFC 7953 VAVAILABILITY) are kept on the scheduling inbox's `calendar-availability` and counted in one's own free/busy (Settings → Calendar: days, and from and until in this computer's zone, written as one weekly available period). One's own free/busy is each event calendar's free-busy-query REPORT (RFC 4791 §7.10), leaving out calendars whose `schedule-calendar-transp` (RFC 6638 §9.1, read with the calendar list) is `transparent`.
- iCalendar: `RSCALE` (RFC 7529) repeats in the Hebrew, Chinese, Islamic, Ethiopic… calendars with leap months and `SKIP`, by ICU4X's calendars (`sync/ical/rscale.rs`); PARTICIPANT, VLOCATION, VRESOURCE, STYLED-DESCRIPTION and STRUCTURED-DATA (RFC 9073), LINK, CONCEPT, REFID and RELATED-TO's newer types and GAP (RFC 9253) are kept and shown in the invitation's details; VAVAILABILITY (RFC 7953) is read, written and turned into busy time.
- vCard: PRONOUNS, GRAMGENDER, LANGUAGE, SOCIALPROFILE (and X-SOCIALPROFILE), CREATED (RFC 9554), BIRTHPLACE, DEATHPLACE, DEATHDATE (RFC 6474) and CONTACT-URI (RFC 8605) are modelled, also in JSContact (`speakToAs`, `onlineServices`, anniversaries' `place`, `links` of kind contact); `DERIVED=TRUE` lines are never rewritten, `PHONETIC` ones aren't read as names, ADR's `LABEL` is the address shown and its RFC 9554 components stand in for an empty street.

Notes on messages (`manage/message_notes.rs`, `store_notes.rs`'s `message_notes` and `message_notes_gone`) are a `shared::ListKind` like follow-ups and snoozes, keyed by Message-ID (`<id>`; a message without one is kept by its id here only): the METADATA entry `/private/vendor/tech.pinal.picacho/message-notes` on the inbox, or the note kind `message-notes` ("Picacho: notes on messages") in the Picacho folder. Each note is at most 8 KB and an account's notes at most 2 MB together (so the list, written as ASCII JSON, stays inside the 8 MB a list is read up to); a list from another computer with anything larger is refused before it merges. On an IMAP server with ANNOTATE, a note written while the server can't be reached goes in the list (empty text: a removal) and is written to the annotation when the message is next opened, then taken out of the list; the annotation last read is kept (`message_note_cache`, at most 64 KB) for showing offline.

Team inboxes (`manage/team.rs`) keep a conversation's status and assignee as labels on each of its messages in the team folder, through `Change::Label` (IMAP and JMAP keywords, Gmail labels, Graph and EWS categories): `$TeamWaiting`, `$TeamResolved`, `$TeamAssignee=<address>`, the address lowercased with bytes outside `[a-z0-9.@_+-]` as `=XX` (at most 200 octets), read case-insensitively since JMAP lowercases keywords. Old labels are taken off before new ones go on. The newest message with any of them says the state; a newer message without them reopens a waiting or resolved conversation, written back as it's opened. Internal notes on IMAP servers with METADATA are `/shared/vendor/tech.pinal.picacho/team-notes/<hash>` on the team folder (`<hash>`: 32 hex digits of the SHA-256 of the conversation's first Message-ID), a `Stamped` list of that conversation's notes and removals (note ids start with the hash), read and merged on open, written back merged when it differs. On IMAP servers without METADATA (or once one refuses SETMETADATA there) the team folder keeps a note message itself: found by `UID SEARCH HEADER X-Picacho-Note team-notes` (else `KEYWORD $TeamNotes`), the newest 10 under 1 MB read and merged, and a new one APPENDed with `\Seen $TeamNotes` holding the folder's notes and every removal, then the ones read erased (left where that's refused, merged again next time); read at most every two minutes unless notes changed here. A folder whose PERMANENTFLAGS take no new keywords, or opened read-only, isn't written to; the `team-notes` list in the account's Picacho folder is used instead, as on every other provider. Every two minutes the window also writes back the state of conversations among each team folder's newest 500 cached messages (`carry_team_folder`). Who is replying is `/shared/vendor/tech.pinal.picacho/replying/<hash>` on the folder, a JSON array of `{who, name, until}` renewed every minute and stale after three; without METADATA a `$TeamReplying=<address>` label on the message answered, removed as the reply closes and at the next start. Shared annotations need the folder's METADATA rights for every teammate; nothing is written under `/private` for teams.

The Notes view's notebooks (`manage/journal.rs`, `sync/caldav/journal.rs`) are kept on this computer (`local:…`) or are CalDAV calendars that take VJOURNAL (those listing it in `supported-calendar-component-set`, or listing none), in any calendar source whose server is CalDAV's own. New notebooks there are made with MKCALENDAR for VJOURNAL alone. A notebook is read with a `calendar-query` for VJOURNAL (no time range), through `dav::read_collection`: nothing where its sync token or ctag is unchanged, else the changes by sync-collection and calendar-multiget, else whole; at most 10,000 entries of at most 1 MB each, only hrefs in the calendar. Changes made here are kept at once (`journal_notes.state`: written, to write, to remove) and written before each read: PUT with `If-Match` (`If-None-Match: *` for a new entry, POSTed to `add-member` where the server won't take the name), DELETE with `If-Match`. A 412 (`dav::Changed`) keeps the server's version (the notebook is read whole again) and writes the change made here as a new entry. An entry is written back from what was read, replacing only SUMMARY, DESCRIPTION, CATEGORIES, URL, LAST-MODIFIED, DTSTAMP and SEQUENCE, so other apps' properties, components and time zones stay; a new one also gets CREATED and DTSTART (a date). Notebooks no longer on the server are forgotten unless they hold changes still to write; those of a source removed go with it.

A zero-access Pinal account's sealed calendars keep notebooks the same way once **Notes** is turned on for its calendar source (`calendar_notes`, off by default; `manage/journal_pinal.rs`): calendars whose `components` list VJOURNAL (or nothing) are notebooks, read through `/v1/dav/za/collections/{id}/objects?since=` from the sync token last read (nothing where the collection's token is unchanged; a token the server no longer knows reads it whole), each entry opened here; writes are sealed here (`za_dav_put`: the collection's folder key where it has one, the UID only as `hash_uid`, `comp` VJOURNAL) and conditional (`ifMatch`, `ifNoneMatch: *` for a new random name; DELETE with `If-Match`), a 412 handled as CalDAV's. New notebooks are collections made with `components: VJOURNAL`, renamed with PATCH and deleted with DELETE. The account's calendar sync lists a notes-only collection without reading it, and never makes it where new events go. Turning Notes off writes what waits first (and stays on where it can't), then forgets the source's notebooks on this device; the account's stay.

A Proton account's tasks and notes are kept in its Proton Drive (Proton Calendar takes events alone), each turned on apart for its calendar source (`calendar_drive_tasks`, `calendar_notes`; off by default; `manage/proton_pim.rs`, `sync/proton/drive_pim.rs`), through the bridge's Drive client, which encrypts names, contents and revisions on the device. Task lists are folders in `Picacho/Tasks`, notebooks folders in `Picacho/Notes` (both made where missing); each task or note is a file of its own there, one iCalendar object (`text/calendar`) named by a hash of its UID (the first 16 bytes of SHA-256, hex, `.ics`), so devices name it alike. A sync lists the folders and their files and downloads only files whose active revision isn't the one read (at most 200 folders, 10,000 files a folder, 1 MiB a file). A change is a new revision, written only where the file's active revision (asked again first) is still the one read; a new item is a new file, refused where its name is taken (2500); a removal moves the file to Drive's trash, only at the revision read (gone already is done). A refusal, or a revision no longer current (2000) or gone (2501), is `dav::Changed`: a task's save fails as a CalDAV 412 does, and a note's change is kept beside Drive's as one of its own. A task moved to another list is a new file there and the old one trashed. Turning Tasks on makes a first list where Drive has none; turning it off sends changes made offline first (and stays on where it can't), then forgets the source's lists and tasks on this device. Proton's own apps don't show these files.

Notebooks on this computer travel with encrypted Settings Sync's Notebooks group (`manage/journal_share.rs`, `settings_sync_notebooks.rs`): a sealed `shared::ListKind` like the other encrypted groups, under the METADATA entry `/private/vendor/tech.pinal.picacho/notebooks-sealed`, or the note kind `encrypted-notebooks` ("Picacho: notebooks (encrypted)") in the Picacho folder of the Settings Sync account, so any account but POP3 carries it (Gmail's and Microsoft's APIs, Exchange, JMAP, iCloud's IMAP, Proton). Entries are `nb:<id>` (a notebook's name, stamped when it was made or renamed here, `Notebook::changed`) and `note:<notebook>/<uid>` (the note's entry without its server's iCalendar source, stamped with its LAST-MODIFIED in milliseconds; two entries with the same stamp, changed on two computers within a second, are settled by `Stampable::wins_tie`, the greater as JSON, the same way on each). Notes and notebooks removed here leave removals (`notebooks_shared_gone`, kept 60 days, at most 5,000) stamped after their last change. What merges is applied as changes, never the whole list: a note changed here since is newer and stays, one removed here since isn't brought back (its removal is looked at again under the same lock edits take). A note arriving for a notebook not here makes the notebook again (stamped removal + 1), and a notebook removed elsewhere that still holds notes is kept (stamped removal + 2, so its name wins over one made again elsewhere); where taking the merge leaves the list here other than what was written, it's shared again at once. The newest notes go, as many as fit in 2 MB deflated (counted as they're deflated, newest first, with 96 KB of slack; at most 12 MB as JSON): written out as base64 that stays inside Microsoft Graph's 4 MB request, the note's text going in a JSON body, and the 8 MB a list is read up to. How many fit is kept for the notes' revision, so the list isn't deflated at every look; the rest are counted for Settings (`shared_notebooks_left_out`); a list with an entry out of bounds (a title past 1 KB, text past 256 KB, more than 32 tags, a key not of a notebook on this computer, a stamp not the note's) is refused before it merges.

CalDAV and CardDAV also make calendars (MKCALENDAR) and address books (extended MKCOL) in the user's home set. They read open tasks with a VTODO query (`COMPLETED` not defined), keep VALARM reminders (shown as notifications once, up to a day late), and ask free/busy of the scheduling outbox (a VFREEBUSY POST, RFC 6638 §5). Cards keep ADR, BDAY, PHOTO and groups (vCard 4's KIND/MEMBER, written as Apple's X-ADDRESSBOOKSERVER-KIND/-MEMBER, which vCard 3 servers keep).

## Reference implementation review

Reviewed these pinned upstream sources on October 26, 2026 (no upstream source was copied into Picacho):

- [Thunderbird nsImapMailFolder.cpp, 689401a](https://github.com/mozilla/releases-comm-central/blob/689401a6977ae564a80f26155531ddee73073758/mailnews/imap/src/nsImapMailFolder.cpp): `HandleUidInvalidation` discards old-generation linkage, and header completion controls persistent synchronization progress. Picacho similarly rejects stale identities and commits only validated snapshots.
- [Thunderbird Pop3Client.sys.mjs, 689401a](https://github.com/mozilla/releases-comm-central/blob/689401a6977ae564a80f26155531ddee73073758/mailnews/local/src/Pop3Client.sys.mjs): download incorporation completes before UIDL state advances; write failures abort incorporation. Picacho makes its body and UIDL identity one database transaction.
- [NeoMutt imap/message.c, 3a2e4b6](https://github.com/neomutt/neomutt/blob/3a2e4b6eb03c0439ffcac34c157a021a0d710dc1/imap/message.c): body cache keys include UIDVALIDITY, and header retrieval explicitly handles expunges and vanished messages. This informed Picacho's generation checks and SEARCH/FETCH race tests. NeoMutt's incremental synchronization is more extensive and remains a useful next reference.

## Live CalDAV and CardDAV checks

`live_caldav` and `live_carddav` (ignored unless named) run against a real server: they make calendars (one with a time zone), save, read, sync and move an event between them, save a contact with RFC 9554 and RFC 6474 fields and read it back, then remove what they made. On November 28, 2026 both passed against Radicale 3.9.2 and Xandikos 0.4.11 (neither has WebDAV ACL, so sharing wasn't exercised).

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

`scripts/local-mail-server.py` creates a temporary Maildir, generates a certificate, binds ephemeral loopback TLS ports and launches unprivileged Dovecot workers. The TLS gateway accepts synthetic fixture logins; Dovecot implements mailbox commands. This checks protocol interoperability, not Dovecot's authentication daemon. Production certificate verification stays enabled; only test builds accept the fixture's certificate.

The Rust test compares Picacho with Python's independent `imaplib`/`poplib` clients: UID sets, raw-message SHA-256 hashes (including dot unstuffing), server flags, atomic moves, repeated POP3 downloads and local-folder preservation. It closes the gateway and cleans up temporary workers/mail afterward. This is an operational server/client-library comparison, not a full Thunderbird or NeoMutt UI comparison. No live provider, external recipient or real mailbox is involved.
