# Zero-access mail for Picacho

How to bring Pinal's zero-access storage (the Zero-Access Storage and Access Spec (draft),
"the spec") to Pinal Mail: Picacho Server (`Pinal Technologies/Picacho Mail/`,
crate `picacho-server`) and this app (the GPUI mail client).

**Status (2026-12-06):** Picacho **Server** has it (`Picacho Mail/src/za.rs`,
pinaltech/Picacho-Server): sealing on arrival, migration of existing mail,
Private-mode refusals, Open mode with app passwords (§4.1–4.5, §4.7), the
ciphertext REST routes (§4.3, `src/jmap/za_rest.rs`), `/za/send` (§4.6), and
ciphertext routes for calendars and contacts (`/v1/dav/za`, `src/jmap/za_dav.rs`,
phase 6). **This app** has §5: the key grant at sign-in, keys in the
keychain, Private-mode sync, writes and sending over the REST routes,
rotation with resealing, the mode in Settings, Open mode with an app
password, and sealed calendars and contacts (`src/sync/za/`,
`src/manage/zero_access.rs`; see "Picacho, as built" below). Mail is opt-in
(`ZA_AUTO_SERVICES` leaves it out), so nobody is switched over without
choosing.

Differences from the plan below, as built: content keys are sealed to the
mailbox's **folder key** (`m<mailbox id>`; `c<collection id>` for a calendar
or address book) once one is registered, else to the mail **service** key,
bound to the blob key; the sealed key is in both the blob header (`PZM1`, or
`PZM2` naming the folder) and the row (`za1:<account>:<key>:<ek>:<index>` in
`envelope`, `<key>` being `<version>` or `<folder>.<version>`). Copies share
one blob; a move asks for the content key to be sealed again to the new
mailbox's key. There is no `za_message`/`za_folder` table split as planned in
4.1: the row keeps the sealed key, and `za_folders` keeps the records (with
whether each was proven, and under which service key version).

---

## 1. What changes for mail

| | Today | With zero access |
|---|---|---|
| Message bodies | AES-GCM with one server key (`storage.key`, `src/blob.rs`) | Per-message content key, sealed to the account's folder key (spec §4) |
| Index (envelope, subject, from, body text, bodystructure) | Plain columns in SQLite (`src/db.rs`, from `mime::summarize`) | Sealed with the message's content key; search runs on the client or in an Open-mode session |
| Calendars / contacts | Plain iCalendar / vCard | Same scheme, `calendar` and `contacts` folders (a later phase) |
| IMAP / SMTP submission / JMAP / DAV | Always on | Only in **Open mode**, with an app password (spec §6.2) |
| Pinal JWT (XOAUTH2) for IMAP | Reads everything | Account layer only: in Private mode it fetches ciphertext over the REST API |
| Incoming SMTP | Stored readable | Filtered (spam, Sieve) at arrival, then sealed and the plaintext dropped (spec §6.1) |

Pinal Mail's mode is per service: mail can be Open (for Thunderbird, Apple
Mail, phones) while Photos stays Private. **Private stays the default**, as
for every service; the Privacy tab explains that standard mail apps need
Open mode.

## 2. What's already there

Pinal Accounts (`PTech Login/`) runs the data layer for every service:

- `server/keys.js`: root-key wrappings, per-service keypairs (public halves
  in the clear, private halves wrapped by the root key, records signed by the
  account's identity key), service mode and version, signed device lists,
  key grants, app passwords, recovery, key transparency.
- `/api/internal/za/app-password` (service binding + `ZA_INTERNAL_SECRET`):
  takes an address, a service and the *auth half* of an app password, and
  returns that service's private keys wrapped by the other half. Picacho uses
  it exactly as `Pinal Photos/worker/src/dav.js` does for WebDAV.
- Key grants (spec §7.5): an app adds `zk_pub=<X25519 public key>` to its
  authorize request; the consent screen seals the keys for the services its
  scopes cover (`mail.*` → `mail`) to that key. The app fetches the grant
  from `GET /api/keys/grants/<id>`, `id = b64url(SHA-256("pinal-za/v1 grant-id:" ‖ pub))`.
  Grants and every service key in them are signed by the identity key.
- `ZA_SERVICES` lists services with zero-access storage. Adding `mail` makes
  sign-up create mail keys and lets the Privacy tab switch it.

The formats are fixed by `Pinal Technologies/zero-access/za.js`; Mitten's
`src/sources/pinal_za.rs` is a Rust port with interop tests against it
(`tests/fixtures/za-vectors.json`, made by `zero-access/test/make-vectors.js`).
**Start Picacho's Rust code from that file**: HPKE base mode
(DHKEM(X25519, HKDF-SHA256), HKDF-SHA256, AES-256-GCM), `wrap`, chunked file
encryption (`PZA1`), canonical JSON, Ed25519 record checks.

## 3. Key hierarchy for mail

```
mail service key (X25519, per version)      ← Pinal Accounts
  └─ folder key per mailbox (X25519, per version)
       record: { v, service: "mail", folder: <mailbox id>, version, pub,
                 sealed: HPKE(service pub, folder priv,
                          info "pinal-za/v1 folder",
                          aad  "folder:mail:<mailbox id>:<version>"),
                 created, mac: HMAC(HKDF(service priv, "pinal-za/v1 folder-mac"), canonical(record − mac)) }
       └─ content key per message (32 random bytes)
            ek   = HPKE(folder pub, content key, "pinal-za/v1 content-key", "item:<message id>")
            blob = za file format, part "original"
            idx  = wrap(HKDF(content key, "pinal-za/v1 meta"), JSON index, "meta:<message id>")
```

- `<message id>` is a server-assigned random ID (not the IMAP UID, which can
  change with UIDVALIDITY). Store it beside the UID.
- Moving a message between mailboxes reseals only `ek` (open with the old
  folder key, seal to the new). In Private mode the client does that; in
  Open mode the server does it inside the session.
- Per-mailbox folder keys allow narrow grants later (`mail:folder:<id>`,
  spec §15 q2). A first version can use one folder key, `inbox`, for all
  mailboxes; keep the field so nothing has to migrate.

## 4. Picacho Server changes

### 4.1 Storage (`src/blob.rs`, `src/db.rs`, `src/server.rs`)

1. New table `za_message (message_id TEXT PK, mailbox_id, uid, fv INTEGER, ek BLOB, idx BLOB)`
   and `za_folder (account_id, folder, version, record TEXT)`. Keep the
   existing columns for accounts not migrated yet; once an account is
   zero-access, write empty strings into `envelope`, `bodystructure`, `body`,
   `subject`, `from_addr`, `meta`, `msgid`, `refs`.
2. `store_message` (`src/server.rs:31`) gets one more branch: if the account
   has a mail public key (fetched from Pinal Accounts and cached; see 4.4),
   run `mime::summarize` as today (arrival-time processing is allowed),
   serialize the summary to JSON, generate the content key, encrypt the blob
   and the index, seal the content key to the mailbox's folder key, store,
   and **zeroize** the raw message, summary and content key (`zeroize`
   crate). The server keeps the account's *public* keys only.
3. `storage.key` stays for accounts not yet migrated and for server-owned
   data (queue, reports). Zero-access blobs are already ciphertext; don't
   double-encrypt them.
4. Quotas use ciphertext sizes (a few bytes per 64 KiB more).

### 4.2 Incoming mail (`src/smtp/mod.rs`)

`deliver_local*` and `deliver_target` already end in `store_message`;
filtering (`src/filter`), Sieve (`src/sieve/deliver.rs`) and DMARC reporting
run before it, on the plaintext, at arrival. Two things change:

- Sieve scripts and Bayes data are the person's; in Private mode they would
  have to be client-side. A first version keeps them server-side (they're
  configuration, not mail) and says so in the Privacy tab.
- The Bayes filter must not keep tokens of messages (it learns from them).
  Store only counts keyed by HMAC(token) with a per-account key, or turn
  learning off for zero-access accounts.

### 4.3 Protocols in Private mode

IMAP, POP, SMTP submission, JMAP mail and CalDAV/CardDAV refuse to *read*
for zero-access accounts in Private mode (they can't: nothing to decrypt
with). Answer with the standard errors and a clear text, e.g. IMAP
`NO [AUTHORIZATIONFAILED] Pinal Mail is in Private mode. Use Picacho, or turn on Open mode at accounts.pinal.tech/account#privacy`.

The Pinal Mail REST API (`src/jmap/rest.rs`, `/v1/mail`) gets ciphertext
routes the client uses instead:

| Route | Returns |
|---|---|
| `GET /v1/mail/za/folders` | the folder records |
| `PUT /v1/mail/za/folders/:folder/:version` | a new folder record (create-only) |
| `GET /v1/mail/za/mailboxes/:id/messages?since=<modseq>` | `{ id, uid, fv, ek, idx, size, flags, modseq }` pages |
| `GET /v1/mail/za/messages/:id/blob` | the encrypted message (ranges) |
| `POST /v1/mail/za/messages` | append: encrypted blob + `ek` + `idx` (drafts, Sent) |
| `POST /v1/mail/za/messages/:id/key` | reseal `ek` (move, rotation) |
| `POST /v1/mail/za/send` | submit a message for delivery (see 4.6) |

Flags, mailbox membership and MODSEQ stay server-side and readable (they
are metadata, spec §2).

### 4.4 Open mode (`src/auth.rs`, `src/imap/mod.rs`, `src/smtp/mod.rs`, `src/jmap`, `src/dav`)

App passwords (spec §6.2) replace the Pinal JWT for standard clients:

1. On `LOGIN` / `AUTHENTICATE PLAIN` (IMAP), `AUTH PLAIN/LOGIN` (submission),
   HTTP Basic (JMAP, DAV): split the password exactly as `za.splitSecret`:
   `auth = HKDF(P, "pinal-za/v1 app-pw-auth")`, `wrap = HKDF(P, "pinal-za/v1 app-pw-wrap")`.
2. POST `{ service: "mail", username, auth: b64url(auth) }` to Pinal
   Accounts' `/api/internal/za/app-password` (header `X-ZA-Internal`). It
   answers `{ userId, wrapped: { version: wrap }, publicKeys }` or 401. It
   checks the mode itself: a 401 is also what Private mode looks like.
3. Unwrap each version: `unwrap(wrap, wrapped[v], "pinal-za/v1 app-pw:mail:<v>")`.
   Open the folder records (check the MAC first) into a **session key
   ring** that lives in the connection's task, in `zeroize`-on-drop types.
4. Decrypt the index of the selected mailbox on `SELECT` into the session's
   in-memory index; IMAP SEARCH, SORT, THREAD, FETCH ENVELOPE /
   BODYSTRUCTURE work on that. JMAP and DAV do the same per request (cache
   per app password for a few minutes, like `dav.js`, and **re-check the app
   password with Pinal Accounts on every new connection and at least every
   minute**, so deleting it or leaving Open mode cuts the client off).
5. On logout, connection close or idle timeout, drop the key ring and index.
6. `IDLE` keeps keys in memory for as long as it lasts: this is the
   accepted cost of Open mode (spec §12.2) and the Privacy tab says so.

Rate-limit app-password failures with the existing login limiter
(5 / 15 min per IP); Pinal Accounts limits per account too.

### 4.5 Mode switches (spec §9)

Pinal Accounts owns the mode. Picacho learns it from the app-password
answer (Open) and from a new internal route it can poll or be told about:

- **Private → Open:** nothing to do server-side; app passwords start working.
- **Open → Private:** Pinal Accounts deletes the app passwords and makes a
  new mail key version. Picacho must end live sessions for that account at
  once: add `POST /api/v1/za/sessions/:account/revoke` (admin token, called
  by Pinal Accounts' `POST /api/keys/services/mail`) that closes IMAP/JMAP
  connections and drops cached keys. New mail is then sealed to the new
  folder keys (created by the client on its next sync); the client reseals
  old `ek`s in the background and retires old versions, as Pinal Photos'
  `web/vault.js` does.

### 4.6 Sending

SMTP to other servers needs the plaintext, so:

- **Private mode:** the client builds the MIME message, encrypts a copy for
  Sent (`POST /v1/mail/za/messages`), and submits the plaintext over TLS to
  `POST /v1/mail/za/send`. The server queues it (`src/queue.rs`) for
  delivery and deletes it once delivered. That plaintext is in transit, as
  for incoming mail (spec §2). DKIM signing stays server-side.
- **Open mode:** SMTP submission works as today; the Sent copy is sealed on
  arrival like any other message.
- End-to-end (PGP / S/MIME) is out of scope here.

### 4.7 Migration of existing mailboxes

A mailbox already on the server is readable by it, so migration is the one
time the server encrypts old mail: for each message, decrypt with
`storage.key`, seal as in 4.1, delete the old blob and clear the index
columns. Run it as a background job per account when the account's mail key
appears (first sign-in after `mail` is added to `ZA_SERVICES`). Then tell
the person, in the Privacy tab, that the copies Pinal held before that date
were readable while they existed.

### 4.8 Tests

- Keep the baselines in `Picacho Mail/scripts/` (imaptest 0/460 + 0/266,
  litmus 104/104, CalDAVTester core subset) **in Open mode** with an app
  password: protocol behaviour must not change.
- New tests: a zero-access account in Private mode refuses IMAP reads; its
  SQLite rows and blob files contain no plaintext (grep for a marker phrase
  sent in a test message, as `zero-access/verify/` does for Photos); Open
  mode reads, then fails right after the app password is deleted.

## 5. Picacho app changes (this repository)

The app signs in to Pinal as a native developer app (`Service::Pinal`).

1. **Key grant.** Add `zk_pub` to the authorize request in the Pinal sign-in
   (generate an X25519 key per sign-in, as Mitten's `SignIn::start` does) and
   fetch the grant after the token exchange. Copy
   `GPUI Photos/src/sources/pinal_za.rs` into a shared crate (or vendor it)
   rather than reimplementing. Show the confirmation code during sign-in.
2. **Keys at rest.** Keep the mail service keys in the system keyring next
   to the refresh token. Never write them to the cache database.
3. **Private-mode sync.** When the grant's mail mode is `private`, use the
   `/v1/mail/za` routes instead of IMAP: fetch pages of `{ ek, idx }`, open
   them into the local store (decrypted index in the app's encrypted local
   database), fetch and decrypt blobs on demand. Search runs locally.
4. **Writes.** Flags and moves use the REST API (moves reseal `ek`); drafts
   and Sent copies are encrypted before upload; sending uses `/za/send`.
5. **Open mode.** Keep today's IMAP/SMTP path, but sign in with an app
   password the user pastes (or offer "Use Private mode" instead).
6. **Rotation.** On "unknown folder version" or a newer service version in
   the grant answer, get a fresh grant (re-run the consent flow with
   `zk_pub`), then reseal old `ek`s in the background and call
   `POST https://accounts.pinal.tech/api/keys/services/mail/retire`.
7. **Settings.** Show the mail mode with a link to the Privacy tab; don't
   switch modes in the app (the root key lives in the browser).

### Picacho, as built

- **Formats** (`src/sync/za/crypto.rs`): HPKE (the `hpke` crate, the
  version Picacho Server uses), `wrap`, `PZA1`, `PZM1`/`PZM2` and
  `PZD1`/`PZD2` (the `2`s name a folder key: "PZM2" | version u32 | folder
  length u8 | folder | ek length u16 | ek | file; "PZD2" the same with the
  object's 16-byte id before the ek length), folder key records (`make_record`,
  `check_record`, `folder_mac`: HMAC-SHA256 keyed by HKDF(service private key,
  `"pinal-za/v1 folder-mac"`) over za.js's canonical JSON of the record
  without `mac`), with known-answer tests that open what the server's own
  functions sealed (`tests/fixtures/za-vectors.json`, and
  `za-folder-vectors.json` printed by the server's
  `za::za_tests::write_folder_vectors`); the server opens what Picacho makes
  the same way (its `tests/fixtures/za-app-folder-vectors.json`, printed by
  `sync::za::crypto::tests::write_app_folder_vectors`). The index sealed with app-stored
  messages is made by the server's `mime::summarize`, vendored as
  `src/sync/za/summary.rs`, so the server serves them in Open mode as mail it
  sealed (pinned by a test against the same vectors).
- **Grant** (`src/sync/za/grant.rs`): `zk_pub` in the authorize request; the
  confirmation code is za.js's `confirmationCode(pub)`, shown as "482 913"
  while the browser is open. `GET /api/keys/grants/<id>` answers
  `{ "payload", "clientId" }`: `payload` is HPKE to `zk_pub` with info
  `"pinal-za/v1 grant"` and AAD `"grant:<client id>"`, over the JSON the
  consent screen signed (Pinal Accounts' `src/lib/za/vault.svelte.js`,
  `grant`), whose services' keys each carry their own signed `record`.
  Picacho checks both signatures (Ed25519 over the canonical JSON without
  `sig`), the client, the user (the ID token's `sub`), that each record is
  for its key, service and version, and that each private key has the
  published public half. The identity key is pinned at the first grant
  (trust on first use) and a grant signed by another is refused.
  No `mail` entry (or 404): the account isn't zero-access.
  `tests/fixtures/za-js-vectors.json` was made by za.js itself.
- **Keys at rest**: `Secret::za_keys` (version → private key) and
  `Secret::za_identity`, in the keychain with the tokens. The account keeps
  only the mode, current version, the server's account number (the AAD's
  `<account>`, from `accountId` in the REST answers) and retired versions.
- **Sync** (`src/manage/zero_access.rs`): each mailbox is listed newest
  first the first time (`?before=<uid>`), then by mod-sequence with the
  UIDs gone; rows are `{account}:za:{id}`, with UID, flags, key version and
  sealed key in the store's `za_messages`, with the folder key it's sealed
  to. Flags are sent whole (`PATCH` replaces them). A move whose answer says
  `rekey: true` reseals the content key to the `sealTo` it names
  (`POST …/messages/{id}/key` with `{fv, folder, ek}`); a reseal that fails
  leaves the message sealed to the key it had, which still opens here.
  Searching the server lists the mailbox and matches opened indexes here.
- **Hearing of changes** (`src/sync/za/events.rs`, `src/manage/za_watch.rs`):
  `GET /v1/mail/za/events` is followed while Picacho runs, resumed with
  `Last-Event-ID`, for mail and for the calendars and contacts used here.
  An event names ids alone: the mailboxes are listed and those past what was
  read here are checked (`za_news`), and collections are read with the next
  tick (`za_note_pim`).
  Without the route (404), or where three streams in a row bring nothing (a
  proxy holding them back), the mailboxes are asked about every half minute
  instead, and the stream is tried again later. In the browser, always.
- **Web Push** (`src/manage/za_push.rs`): `/v1/mail/za/push`, through the
  platform's distributor as for JMAP (`docs/PUSH.md`).
- **Sharing** (`src/sync/za/share.rs`, `src/manage/za_share.rs`): the folder
  key's every version is sealed to the other account's service key
  (`GET /v1/dav/za/keys/{address}`), after what was sealed to the owner's
  service key (objects and sealed names) is sealed again to the folder key.
  - The key comes from the server, which could name its own: its fingerprint
    (SHA-256, 16 bytes) is shown before sharing, and the key shared with is
    pinned. Nothing more is sealed to another key the server names later
    until the owner chooses that person's access again. A person already
    shared with from another device is pinned as first seen here.
  - Taking someone off deletes the share, then makes a new folder key, seals
    it to those left and seals everything to it again. What's left to do is
    kept (`za_share_due`) and carried on with the next sync. A folder key made
    after a rotation is shared the same way.
  - Collections shared with the account are listed beside its own (`joined`,
    `shared_by`), opened with the shared folder keys alone and written sealed
    to them, the UID hashed with the owner's number. One the account has a
    folder key record of its own for is never taken as shared.
- **Names** (`sealedProps`): opened wherever they're sealed. With **Hide
  calendar and address book names** on (`PATCH /v1/dav/za/settings`), names
  and colours are sealed here before they're sent.
- **Free/busy** (`src/manage/calendar_pinal.rs`): off by default. On, the
  account's own calendars' busy times for 180 days are published after each
  sync that changed them (`PUT /v1/dav/za/freebusy`), and withdrawn when it's
  turned off or the calendars are disconnected. No route looks up other
  people's for a zero-access account, so Find a Time knows only the
  account's own and those of people sharing a calendar with it.
- **Folder keys** (`src/manage/zero_access.rs`): where the server says each
  mailbox's and collection's `sealTo` (one with folder keys) and it's the
  service key, each check makes up to four folder keys: a fresh X25519 key,
  its private half sealed to the current service key in its record (with
  its MAC), registered at `PUT /v1/{mail,dav}/za/folders/{folder}/{version}`
  with `ZA-Proof`, the answer to `POST …/challenge` (opened with the AAD
  computed here, never the server's). Records are listed only when content
  names a folder key not opened yet, and opened keys are kept in memory for
  the account (`ZaFolders`), never in the cache or the keychain. A record is
  read with once its sealed key opens and matches `pub`; content is sealed
  to it (appends, Sent copies, drafts, notes, new events and cards) only
  when its MAC is right and it was made under the current service key, else
  to the service key. A record that isn't Picacho's (its `pub` not its
  sealed key's) is never used, and the mailbox gets a new version. Content
  sealed to a folder key whose record only a newer service key opens (as
  the server says) asks to sign in again, as an unknown version does.
- **Rotation**: a message sealed to a version the device lacks makes the
  account ask to sign in again (a fresh grant). With a newer version
  granted, each check reseals a few pages of messages sealed to an older
  version or to a folder key made under one (whose record only the old key
  opens) to their mailbox's key now (`POST …/messages/{id}/key`), and such
  calendar objects and cards (opened and sealed again to their collection's
  key); new folder keys are made under the new version meanwhile. Once all
  are, and a whole pass after that finds nothing left, Picacho calls
  `POST /api/keys/services/mail/retire` with `{below}` (the version to keep)
  and its access token, and forgets the older keys. Pinal Accounts takes it
  from an app listed as holding the mail keys whose token has the mail,
  calendar and contacts scopes (its `server/key-app.js`).
  Nothing is resealed until the server says it seals to the new version.
  Without calendar and contacts access, nothing is retired.
- **Mode and rotation, at each check**: `GET /v1/mail/za/mailboxes` also
  answers Mail's `mode` and current key `version` (Pinal Accounts', cached a
  minute): Settings shows the mode, and a newer version than the device was
  granted asks for a fresh grant at once.
- **Reading ahead without attachments**: each message's BODYSTRUCTURE (from
  its sealed index) is kept beside its row; the background downloads only
  the `PZA1` chunks up to its text's estimated end (a byte range, at most
  2 MiB), opens them alone, and keeps the text only where a MIME delimiter
  after it lies inside the authenticated bytes. The message downloads whole
  when opened.
- **Tasks**: VTODOs in the sealed calendars are read with the events (open
  ones in the Tasks view, done ones in its history) and saved sealed.
- **Notes**: once turned on for the calendar source (off by default),
  sealed calendars taking VJOURNAL are the Notes view's notebooks; each
  entry is opened and sealed here like an event, and new notebooks are
  collections made with `components: VJOURNAL`.
- **Calendars and contacts**: the REST routes need `calendar.write` /
  `contacts.write`, asked for (in the browser, with a new grant) when they
  are set up for the account. Objects get random names (names are readable
  metadata); UIDs go to the server only as `hash_uid`.
- **Open mode**: Settings → Accounts offers an app password, which turns the
  account into IMAP/SMTP with that password (tokens and keys stay for
  calendars and contacts); signing in again goes back to opening mail here.
  The REST routes work in both modes, so Open mode needs no app password in
  Picacho.
- **Server additions this needed**: `accountId`, mailbox counts, and Mail's
  mode and key version in the REST answers, newest-first paging (`before`), paging in SQL with a
  `(mailbox_id, modseq, uid)` index, mailbox create/rename/delete routes,
  and `/v1/dav/za`; for folder keys, `sealTo` on mailboxes and collections,
  `folder` beside `fv` in listings and reseals, `rekey`/`sealTo` in a move's
  answer, `PZM2`/`PZD2`, and the folder routes with their challenge.

## 6. Order of work

1. Port `pinal_za.rs` into a crate both Picacho Server and the app use.
2. Server: `za_*` tables, sealing in `store_message`, ciphertext REST routes,
   Private-mode refusals. Ship behind `ZA_SERVICES` not containing `mail`.
3. App: grant + Private-mode sync. Test against a staging account.
4. Server: Open mode (app passwords in IMAP/SMTP/JMAP/DAV, session key rings,
   revocation route). Rerun the three conformance suites.
5. Migration job; add `mail` to `ZA_SERVICES` on Pinal Accounts; deploy the
   server on the VPS (`ubuntu@40.160.151.245`, `~/picacho-src`, systemd unit
   `picacho`); update the Privacy tab copy.
6. Calendars and contacts the same way (`calendar`, `contacts` folders).
