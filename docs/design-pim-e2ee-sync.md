# Design note: calendars, contacts, tasks and notes on every app and device

Status: proposal. Phase 1 is built: Pinal notes (`manage/journal_pinal.rs`) and Proton tasks and notes in Proton Drive (`manage/proton_pim.rs`, `sync/proton/drive_pim.rs`). Phase 2, the local CalDAV/CardDAV server, is built (`sync/dav_server`, `manage/dav_server.rs`, Settings → Connected Apps), with per-app collections, MKCALENDAR/MKCOL, time ranges and sync tokens kept across restarts; checked with Picacho's own DAV clients and, by `scripts/dav/real-clients.py`, python-caldav and vdirsyncer. Phase 3, the Android bridge, is built (`manage/android_bridge.rs`, `manage/android_rows.rs`, `Bridge*.java`; Settings → Connected Apps → This Phone's Apps) and was tried on an Android 14 emulator both ways with Contacts, Calendar, OpenTasks and jtx Board, against Radicale; Tasks.org takes the rows but shows only lists of account types it knows (`OpenTaskProvider.SUPPORTED_TYPES` in its source), so Picacho's don't appear there until it lists `tech.pinal.picacho`. What phases 1–3 left open is built too: apps' properties an account can't keep kept aside (`manage/dav_overlay.rs`), `DisableSystemBridges` and Android's managed configuration read as policy, neither the server nor the bridge offered while the database opens only with a security key, set-up in one go for macOS (a configuration profile) and DAVx⁵, **Move Calendars and Contacts** (Settings → Backup & Sync), and DAVx⁵'s requests recorded and replayed in tests. Phase 4, the iOS bridge, is built (`manage/ios_bridge.rs`, `manage/ios_rows.rs`, `packaging/ios/SystemBridge.swift`, `packaging/ios/ContactProvider/`; Settings → Connected Apps → This iPhone's Apps), with iOS's managed app configuration read as policy; it hasn't run on a device yet (this machine can't build for iOS), so its Swift is untried. Recordings of Thunderbird, Evolution and macOS are still to make (`scripts/dav/record.py`).

Goal: replace what EteSync and SilentSuite give people. Calendars,
address books, task lists and notes stay in step across devices, and with
the other apps on each device, end-to-end encrypted where the provider is.

## The principle: the account's own services sync

Picacho adds no sync layer or encryption scheme of its own. Each mail
account's own calendar, contacts, tasks and notes services do the
syncing, through the sources Picacho already has (`pim_sources`):

| Provider | Calendars | Contacts | Tasks | Notes | End-to-end encrypted |
| --- | --- | --- | --- | --- | --- |
| Pinal Mail, zero-access (`sync::za`) | yes | yes | yes (VTODO, sealed) | **gap** (client side only) | yes |
| Proton (`sync::proton`) | yes | yes | **gap** (Proton Drive fallback) | **gap** (Proton Drive fallback) | yes |
| CalDAV/CardDAV (Nextcloud, iCloud, Fastmail…) | yes | yes | VTODO | VJOURNAL | no |
| JMAP | yes | yes | Task Lists | **gap** | no |
| Google, Microsoft (Graph, EWS) | yes | yes | Google Tasks, To Do, EWS | **gap** | no |

End-to-end encryption comes from the provider: zero-access Pinal Mail
("Picacho Server") and Proton seal everything to the account's own keys,
and Picacho opens it on the device. With any other provider the server can
read the data, as it can today.

This replaces the earlier draft of this note (an "On my devices" source
with its own sealed change log, device keys, pairing and recovery). That
draft's questions about passphrases, the transport account and sharing
fall away: the provider handles keys, devices and sharing
(`pim_sharing.rs` already shares on servers that support it).

The work left falls in three parts:

1. Fill the **gaps** in the table, above all on the end-to-end encrypted
   providers.
2. A **local CalDAV/CardDAV server** (off by default) that serves *every*
   source to the apps on the computer or phone.
3. Two-way **bridges to the system's own stores** on Android and iOS.

## Everything is off by default

Nothing syncs, and nothing is exposed, until the person turns it on, one
thing at a time:

- **The account's services**: already opt-in. Calendars and contacts are
  set up per account in Settings → Calendar and Settings → Contacts
  (`dav_accounts.rs`), and adding a mail account connects neither. The
  new pieces follow suit: Pinal notes, Proton tasks and notes (in Proton
  Calendar or Proton Drive) are each turned on separately for the account,
  never carried along when calendars are.
- **The local DAV server**: off. Once on, it serves nothing yet: each
  source, and within it each calendar, task list, address book and
  notebook, is chosen on its own (off until chosen). A collection added
  later on the provider isn't served until it's chosen.
- **The Android bridge**: off. Once on, each collection is chosen on its
  own for the system's Calendar, Contacts, OpenTasks/Tasks.org and jtx
  Board (off until chosen), and new collections wait to be chosen.
- **App passwords**: none exist until made, one per app.
- Turning anything off stops it at once. A collection turned off for the
  Android bridge has its rows removed from the system's stores; one turned
  off for the DAV server disappears from it (clients see it gone). Turning
  the DAV server itself off revokes every app password. Nothing on the
  provider is touched.

## 1. Filling the gaps

- **Pinal notes**: Picacho-Server's zero-access DAV routes already take
  VJOURNAL (`src/jmap/za_dav.rs`: a collection's `components` may list
  VJOURNAL, and objects of that component are accepted, sealed like the
  rest). The work is Picacho's: `journal.rs` lists only CalDAV sources
  (`note_server_sources`, `Server::dav`), so it needs a Pinal path that
  reads and writes sealed VJOURNAL objects through `sync::za` (with
  `caldav::Journal`'s parsing and writing, which keeps others'
  properties), makes a collection with `components: VJOURNAL`, and keeps
  the existing `JournalState` queue and conflict copy.
- **Proton tasks and notes**: Proton Calendar is events only. Picacho's
  client writes every object as a VEVENT split into Proton's parts
  (`sync/proton/calendar.rs`, `split_event`), the bridge's importer refuses
  VTODO and VJOURNAL as unsupported (`ProtectedEmailBridge/src/calendar/
  ics.rs`, `components`), and the clear, signed part Proton's servers read
  has a VEVENT's shape. Disguising tasks as events would show them as
  events in Proton's apps. So tasks and notes go to **Proton Drive**, end-
  to-end encrypted to the account's keys, turned on per account (off by
  default):
  - Each task list is a folder under `Picacho/Tasks/` and each notebook
    one under `Picacho/Notes/` in the account's Drive. The names are fixed,
    so every device finds them; the list's or notebook's name is the
    folder's (encrypted by Drive like every name).
  - Through the bridge's Drive client, which large attachments and
    backups already use (`sync/proton/drive.rs` has `put`, `list` and
    `delete`; the bridge's `download` and `revisions` are there to wrap).
  - One small file per task (`.ics`, one VTODO) or note (`.ics`, one
    VJOURNAL), named by a hash of its UID. One file per item, not a single
    list file as settings sync uses, so two devices changing different
    items never collide, and the file's revision serves as its ETag.
  - A changed item is uploaded as a new revision. Before uploading, the
    revision read last is compared with Drive's current one; if another
    device changed it meanwhile, the change made here is kept beside it as
    an item of its own, the way `journal.rs` handles a CalDAV ETag
    mismatch. Deletions trash the file.
  - Reading lists the folder, and downloads only files whose revision
    changed. Sizes and counts are bounded (`MAX_*`).
  - To Picacho this is a calendar source of tasks and notebooks alone
    (like `tasks_only` To Do and Google Tasks sources), so the Tasks and
    Notes views, the local DAV server and the system bridges treat it
    like any other source.
  - Proton's own apps won't show these. Settings says so.
- **Notes elsewhere** (JMAP, Google, Microsoft): unchanged. Notebooks on
  this computer, shared through settings sync, remain the fallback.

## 2. The local CalDAV/CardDAV server (off by default)

What `etesync-dav` and Proton Bridge do, built in. It serves every source
Picacho has (Pinal, Proton, Google, Exchange, JMAP, CalDAV…) as plain
CalDAV/CardDAV, so Thunderbird, Evolution and GNOME, KDE's Akonadi, macOS
Calendar and Contacts, eM Client and DAVx⁵ on Android all see one server.

- Turned on in Settings → Calendar/Contacts → **Let apps on this device
  connect**. It runs in the background process (in `MailService` on
  Android) so it keeps serving while the window is closed. It is off by
  default, and each source can be left out.
- Listens on `127.0.0.1` and `::1` only, on a port the person can change.
  That is all apps on the same device need, desktop and Android alike
  (DAVx⁵, jtx Board, Thunderbird, Evolution, Akonadi all take a
  `http://127.0.0.1:<port>/` address). It never listens on the network:
  other devices sync with the account's provider directly.
- Plain HTTP on loopback: traffic never leaves the device, and a
  self-signed certificate would only make each app's set-up harder.
- **Always authenticated**, even on loopback, because other users of the
  computer, every other app on an Android phone, and web pages through
  DNS rebinding can all reach loopback ports.
  Each app gets its own generated password, listed, revocable and kept in
  the keychain (`store::secret_entry`). The server checks `Host` against
  loopback names, sends no CORS headers, and is refused while the app
  lock is on (`applock`). For end-to-end encrypted sources, Settings says
  plainly that apps given a password read the data decrypted.
- **Reads** come from the store, as the views read it, which is
  already decrypted in memory for Pinal and Proton. The bridge keeps
  nothing extra on disk.
- **Writes** go through the same path as the window's
  (`save_event`/`delete_event`, `route_event`, `route_card`, the tasks and
  journal functions), so a change is written to its provider (sealed again
  for Pinal and Proton) before the client gets its answer. If the provider
  can't be reached or refuses the write, the client gets `503` or `412` and
  retries, as DAV clients do. There is no second offline queue and no
  second conflict layer: the provider's ETag check is the only one. Notes
  are the exception: they already wait locally (`JournalState`).
- **Layout**: one principal; one calendar home and one address book home,
  holding every source's collections. Collection paths come from a stable
  hash of (source id, collection href). Names are the collection's name and
  the source's label.
- **ETags and sync tokens**: an ETag is a hash of the item as served,
  because Graph, EWS, Proton and Pinal don't all give DAV ETags. A per-
  collection change counter (a small new table bumped by triggers on
  the PIM rows) answers `sync-collection` (RFC 6578) and `getctag`.
- **Implements**: `/.well-known/caldav` and `/.well-known/carddav`;
  PROPFIND depth 0/1; REPORT `calendar-query`, `calendar-multiget`,
  `addressbook-query`, `addressbook-multiget`, `sync-collection`,
  `free-busy-query`; GET, PUT and DELETE with `If-Match`/`If-None-Match`;
  MKCALENDAR (VEVENT, VTODO or VJOURNAL) and extended MKCOL where the
  source can make collections. No scheduling outbox (RFC 6638): invitations
  still go out through Picacho's iMIP.
- **Fidelity**: writes are always accepted, then merged. Properties a
  provider can't keep (Graph's, Google's and Proton's mapped formats) are
  kept on this device beside the item, as an overlay of the properties
  the provider dropped (a new table, keyed by source and UID, dropped with
  the item). Whatever the provider returns is merged with the overlay
  before it's served or written to a system store: the provider's values
  win for what it keeps, the overlay fills in the rest, and an overlay
  property the provider now holds is dropped from it. Other apps on the
  device then see their own properties survive; other devices see what
  the provider keeps. Phase 2 starts by checking that `ical::Event` and the
  card model keep unknown properties and VALARMs through a round trip,
  and fixes that first where they don't.
- **Code**: protocol handling (request parsing, PROPFIND/REPORT XML,
  bounded with `MAX_*` constants) in `src/sync/dav_server/`; serving,
  passwords and the change counters in `src/manage/dav_server.rs`;
  Settings in `src/display/dav_server.rs`. Needs `hyper`'s server side (a
  new dependency line; no `[patch]` change). Tests: Picacho's own
  `sync/dav.rs` client against it on loopback, plus recorded request
  sequences (`scripts/dav/record.py`, `tests/fixtures/dav/`): DAVx⁵'s so
  far; Thunderbird's, Evolution's and macOS's to record.

## 3. The system's stores, both ways

The system's stores aren't end-to-end encrypted: whatever enters them, the
OS and any app with permission can read, and on iOS it may reach iCloud.
Each bridge is off until it is turned on for a source or collection, with
a plain warning for Pinal and Proton sources.

### Android

- An account type `tech.pinal.picacho`, one Android account per Picacho
  source (an authenticator with no password), and `SyncAdapter`s for
  `ContactsContract` and `CalendarContract`, as DAVx⁵ and EteSync do.
  Calendars and address books then appear in the system's Calendar and
  Contacts and in every app that reads them.
- Tasks go to OpenTasks (`org.dmfs.tasks`), Tasks.org (through
  OpenTasks' contract; it shows only lists of the account types it
  allows, which Picacho's isn't yet) and jtx Board
  (`at.techbee.jtx.provider`) where installed. Notes go to jtx Board
  (VJOURNAL).
- Both ways: rows are written with `CALLER_IS_SYNCADAPTER`, keeping the
  item's source, href and served ETag in `SYNC1`…. Rows the user changed
  are `DIRTY` or `DELETED`. The adapter turns them into iCalendar or
  vCard, starting from the stored item so fields Android can't hold are
  kept, and saves them through the same write path as the DAV server.
- Runs from `onPerformSync`, after each PIM sync pass, and when content
  observers see local changes. The same in the `play` and `fdroid` builds.
- DAVx⁵ against the local server works too. The native bridge is for
  people who don't want a second app.

### iOS / iPadOS

iOS lets an app read and write the system's stores, but not
register as an account the way Android's sync adapters do, so each kind
is handled differently.

**Contacts, by default: ContactProvider (iOS 18 and later), one way.**

- A `ContactProviderExtension` target enumerates each chosen address
  book's contacts, which then appear in Contacts, Phone (caller ID),
  Messages and Spotlight, kept in a domain of their own, apart from the
  person's iCloud or local contacts. The person can switch the provider
  off in iOS's Settings as well.
- Apple's apps show these contacts **read-only**. Edits are made in
  Picacho, which writes them to the provider and then asks
  `ContactProviderManager` to have iOS enumerate again (after each
  contacts sync too).
- The extension runs in a process of its own. It reads the store from
  the App Group container with `Store::open_secondary` under
  `store::set_constrained`, as the Notification Service Extension does,
  and keeps nothing of its own.
- For Pinal and Proton address books, iOS then holds the decrypted
  contacts, so the same warning as Android's applies.
- Before iOS 18, contacts aren't offered to the system.

**Contacts, optional: two-way copy with `CNContactStore`.**

- Per address book, off, for people who want to edit in Apple's apps.
  The contacts are written into a group in the device's **local**
  container, mixed with the person's own contacts there (no domain of
  their own). Changes are found as for EventKit below, by a fingerprint
  of each contact's fields kept in the map: the change history's
  enumerator isn't callable from Swift, and a group is small enough to
  read whole.
- If the only container is iCloud, it's refused for every source and says
  why: copying there would put the contacts in iCloud.
- An address book uses one or the other, never both, so contacts aren't
  shown twice.

**Calendars and Reminders: two-way copy with EventKit.**

- Events go into calendars, tasks into Reminders lists, in the device's
  local source ("On My iPhone"). iOS hides that source while iCloud
  Calendars is on; then the bridge isn't offered and says why, rather
  than falling back to iCloud.
- EventKit has no change history, so changes are found from a stored
  map of item to `calendarItemIdentifier`, with a fingerprint of the
  fields as iOS last held them, at each pass and on
  `EKEventStoreChanged`. Events are read from five years back to ten
  ahead, in spans of under four years (EventKit lists events only by
  dates), plus those copied before. EventKit doesn't say which
  occurrences were removed, so a repeating event's occurrences from a
  year back are listed with it, and those Picacho's own expansion of the
  rule expects that iOS no longer has are removed in Picacho (at most five
  at once, and only where iOS has none Picacho doesn't expect). A
  repeating event changed in Picacho is changed in place where its times
  and rule are the same, else made again, so its changed and removed
  occurrences are Picacho's.
- A copy's calendar, list or group deleted in Apple's apps turns the
  collection off for the bridge rather than deleting its items from the
  account; every one of more than five copied items gone at once is
  taken for iOS's store reset and copied back.
- Runs while Picacho is open, on `EKEventStoreChanged`, and in background
  refresh. iOS gives no guarantee about background time, so edits made in
  Apple's apps may wait until Picacho next runs. Settings says so.

**Notes**: iOS has no notes API, so notes stay in Picacho.

Each of these is off by default and chosen per collection, as on Android.
- The local DAV server is possible on iOS too, but only while Picacho is
  running, so it is not offered there.

### Desktops

The local DAV server is the bridge. Settings shows the address and each
app's password. On a Mac, an app's password panel offers a configuration
profile (`apple_profile`) setting up Calendar and Contacts in one go. GNOME
Online Accounts and KDE's PIM take no set-up link, so there the address,
user name and password are entered by hand. On Android, DAVx⁵ is opened
with its login filled in (`DavSetup.java`).

## Migrating from EteSync

EteSync's own DAV bridge, or its `.ics`/`.vcf` export, into a Pinal or
Proton source, through what Picacho already imports. **Move Calendars and
Contacts** (Settings → Backup & Sync, `move_collection`) copies a
calendar, task list, address book or notebook to another source, and
optionally removes it from the original (only once every item is copied,
then deleting the collection where its account allows). One page for all
four kinds rather than a menu on each.

## Threat model

- Pinal and Proton servers see only ciphertext and the metadata their
  schemes leave readable (random object names, `hash_uid`, sizes, times).
- The local DAV server hands decrypted data to whoever holds an app
  password, and the system bridges hand it to the OS. Both are off by
  default, chosen per source, and warned about.
- Data at rest in Picacho stays as today: SQLCipher, the app lock,
  plaintext of sealed mail in memory only.

## Phases

1. **Gaps**: Pinal notes (client side, the server is ready); Proton tasks
   and notes in Proton Drive.
2. **Local DAV server**, off by default, on desktops and Android.
3. **Android bridge**: contacts and calendars, then tasks and notes
   through OpenTasks and jtx Board.
4. **iOS bridge**: ContactProvider for contacts (iOS 18+, read-only
   in Apple's apps), optional two-way `CNContactStore` copy into the local
   container, EventKit copy of calendars and Reminders into "On My
   iPhone" where it exists.

Each phase ships on its own, with a `CHANGELOG.md` entry, a
`docs/usage/pim.md` section, and `docs/SYNCHRONIZATION.md` where protocol
behaviour changes.

## Decisions

- **Proton**: Calendar is events only (see "Filling the gaps"); tasks and
  notes go to Proton Drive under `Picacho/Tasks/` and `Picacho/Notes/`.
- **Pinal**: Picacho-Server's zero-access DAV takes VJOURNAL; the work is
  Picacho's.
- **Other apps** connect over loopback only; nothing listens on the
  network.
- **Conflicts in the system bridges**: the provider's version wins; the
  edit made in the system's app is kept beside it as an item of its own.
  The DAV server answers `412` and leaves it to the app.
- **What a provider can't keep**: writes are accepted and merged with a
  local overlay (see "Fidelity").
- **Offline edits in the system's apps**: Android's `DIRTY` rows and iOS's
  stored map are the queue; nothing new.
- **App lock**: the system bridges keep working while Picacho is locked.
  The DAV server keeps answering too, unless **Refuse while locked** (off
  by default) is on.
- **Store key only on security keys** (`vault_keys`): the bridges and the
  DAV server aren't offered, and Settings says why. Nothing decrypted is
  cached to work around it.
- **App passwords**: each covers the collections chosen for it, and may be
  read-only.
- **Managed policy**: `DisableDavServer` and `DisableSystemBridges`
  (`policy.rs`, `docs/usage/managed.md`); on Android read from the app's
  managed configuration (`ManagedConfig.java`), the same document.
- **Profiles** (desktops; Android has none): each profile is a store of
  its own, so its own DAV server settings and port; two that pick the same
  port get the server's "port taken" notice.
- **Settings sync and backups**: bridge choices, app passwords, overlays
  and system-store mappings are this device's; neither shares nor backs
  them up (`NOT_BACKED_UP`).
- **Turning off an account's notes or Proton tasks**: the copies on the
  device are deleted; the provider's data is left alone.
- **Android tasks**: the app (OpenTasks, Tasks.org, jtx Board) is chosen
  per task list, the first installed by default; notes go to jtx Board.
- **Android accounts**: one per source, named after it; removing the
  source removes its account.
- **iOS 17** (Picacho's oldest): contacts only through the two-way
  `CNContactStore` copy; ContactProvider from iOS 18.
- **ContactProvider and an encrypted database**: the extension opens the
  store in the App Group container, where an encrypted one isn't kept
  (`app_group`), so Contacts isn't offered then and Settings says why;
  the two-way copy still is.
- **Settings**: a new page, Settings → Connected Apps, for the DAV
  server, app passwords and the system bridges. An account's notes and
  tasks switches stay with the account under Calendar and Contacts.
- **Notes to other apps**: DESCRIPTION as plain text, Markdown kept as
  written.

## Open questions

None at the moment.
