# Instant notifications

A JMAP server pushes changes to a URL it's given (RFC 8620 §7.2), as Web
Push (RFC 8030), encrypted to keys the device gives it (RFC 8291) and signed
with the server's VAPID key (RFC 8292, RFC 9749). Picacho subscribes each
JMAP account through the platform's **push distributor**
(`src/manage/jmap_push.rs`, `jmap_push::Distributor`), which gives each
account an endpoint and hands back what arrives there:

| Platform | Distributor | Module |
| --- | --- | --- |
| iPhone and iPad | a self-hosted Picacho push relay, through APNs | `apns_push`, `relay/` |
| Android | a UnifiedPush distributor app (ntfy, NextPush…) | `android.rs`, `UnifiedPush.java` |
| Linux and the BSDs | the desktop's UnifiedPush distributor, over D-Bus | `unified_push` |
| macOS and Windows | a self-hosted push relay, through Picacho's own FCM connection | `relay_push`, `relay_fcm`, `relay/` |

Microsoft 365 and Outlook accounts read through Microsoft Graph, and Gmail
accounts read through its API, push only through a **self-hosted push
relay** (`relay/`, see [The relay](#the-relay)), on every platform: their
servers can't push to a device's distributor themselves
([below](#through-a-self-hosted-relay-elsewhere)).

| Kind of account | iPhone, iPad | Android, Linux with a distributor | Windows, macOS; Android, Linux without one |
| --- | --- | --- | --- |
| JMAP (Fastmail, Stalwart…) | relay → APNs | the distributor | relay → FCM (Windows, macOS); its own connection (Android, Linux) |
| Microsoft 365, Outlook (Graph) | relay → APNs | relay → the distributor | relay → FCM |
| Gmail (its API) | relay → APNs | relay → the distributor | relay → FCM |
| Proton Mail (Direct) | relay (its FCM connection for the device) → APNs | relay (the same) → the distributor | Picacho's own FCM connection to Proton's project |
| Tuta Mail | relay (Tuta's stream it follows) → APNs | relay (the same) → the distributor; Tuta's event channel while Picacho runs | Tuta's event channel while Picacho runs; relay → FCM |
| CalDAV, CardDAV with WebDAV Push (draft-bitfire-webdav-push) | relay → APNs | the distributor | relay → FCM (Windows, macOS); read at start and when asked (Android, Linux) |
| IMAP, POP3, Exchange | — | IMAP IDLE, Exchange's streaming, polling | the same |

The pushes only say that something changed; the account is then checked
as every check does it (rules, junk filter, Screener, VIPs, quiet hours).

CalDAV and CardDAV sources whose server offers WebDAV Push
(`src/manage/dav_push.rs`, `src/sync/dav/push.rs`) are an instance each
with the same distributor, keys and relay as JMAP accounts: each calendar
and address book that lists Web Push among its `transports` is registered
(`push-register`, its `Location` kept to remove it, a week at a time,
renewed when two days are left) with the instance's endpoint and the
server's VAPID key. A push names a collection's `topic`; its source is
noted (`dav_push_pushed`, in the store, so a push handled by another
process counts) and read again with the window's next 20-second tick
(`Backend::refresh_pushed_pim`). Pushes are only accepted encrypted to
this installation's keys. On iPhone and iPad the extension reads a source that
keeps at most 2,000 events or cards itself (`read_small_pushed`), every
request finished within 15 seconds (`dav::by_deadline`: each request has
the time left, none is sent after it, and a sync reads everything before
it writes, so one cut short writes nothing); a larger one, or one that
couldn't be read in time, is noted for the background refresh
(`picacho_ios_background_refresh`, `Backend::refresh_pushed_pim`) or the
app.

## On iPhone and iPad

iOS doesn't let an app keep a connection open once it leaves the screen,
and wakes it to check for mail only when it sees fit: background app
refresh (`BackgroundRefresh.swift`) is 15 minutes at the soonest, often
hours, and never while Background App Refresh is off. The only way a server
reaches an iPhone or iPad at once is Apple's push service (APNs), through a
provider that holds the app's APNs key. Picacho's is the **push relay**
(`relay/`, self-hosted only: see [The relay](#the-relay)): it gives each account a Web Push endpoint (RFC 8030), and passes
what the account's server pushes there on to the device as an APNs
notification that Picacho's **Notification Service Extension** handles.

This covers accounts whose server pushes to a URL it is given: JMAP
(RFC 8620 §7.2, Fastmail, Stalwart, Cyrus…), Microsoft 365 and Outlook
accounts read through Microsoft Graph (its change notifications,
`src/manage/graph_push.rs`), and Gmail accounts read through its API
(`users.watch` on the relay's Cloud Pub/Sub topic, whose push subscription
posts to the relay, `src/manage/gmail_push.rs`). IMAP has no such way (IDLE
needs the connection iOS ends), and a relay that watched IMAP for you would
need your password. Those accounts keep background app refresh.

### The path of a push

```
JMAP server ──Web Push (RFC 8030, encrypted RFC 8291, VAPID RFC 8292)──▶
   push relay ──APNs (HTTP/2, provider token)──▶ iPhone ──▶
   PicachoNotificationService.appex ──▶ libpicacho (Rust):
       decrypt → verification answered | account's inbox checked →
       new mail announced, in the push's place
```

1. **Registering** (`src/manage/apns_push.rs`, the app). At every launch the
   app asks iOS for the device's APNs token (`Push.swift`, the app
   delegate in `main.m`) and hands it to Rust (`src/ios/push.rs`). JMAP
   push's distributor on iOS is the relay (`jmap_push::Distributor`):
   registering an account `POST`s `{device_token, topic, sandbox,
   instance, vapid}` to `<relay>/v1/register` (`src/sync/push_relay.rs`),
   where `instance` is the account's random connection token (never its
   id) and `vapid` the server's key (RFC 9749), and gets back an endpoint
   on the relay's own origin, which is checked as such. The endpoint is
   kept (`apns_endpoints`), so the relay is asked again only when the
   device token, the relay or the VAPID key changes; the account's server
   is then subscribed to it with this installation's Web Push keys, as on
   Android (`jmap_push_endpoint`), and verifies the subscription with a
   push of its own. A Graph account is registered the same way with
   `"kind": "graph"`, and its inbox subscribed to the endpoint (Graph's
   `/subscriptions`, `created` messages, the subscription's `clientState` a
   random secret, at most 4230 minutes); Graph checks the endpoint, which
   the relay answers by echoing its validation token. Every account is
   registered again at launch, every six
   hours while the app runs, after each background refresh, and when the
   token changes; a push that arrives extends its subscription when it
   expires within two days (a Graph one within a day), so it lasts while
   the app doesn't run.
2. **Relaying** (`relay/src/server.rs`). The server `POST`s the encrypted
   message to the endpoint. The relay opens the endpoint's sealed
   registration, checks the push's VAPID signature against the key it was
   registered with (where there was one), and sends APNs an alert with
   `mutable-content: 1` carrying the message as it came (`picacho.b`,
   base64url) and the instance (`picacho.i`). A message too large for APNs'
   4 KiB goes without its body (`picacho.x`): the account is checked
   anyway. `201 Created` once APNs took it; `410 Gone` once APNs says the
   token is no longer valid, so the server drops the subscription. A
   Graph notification is answered `202 Accepted` at once (Graph wants an
   answer within three seconds) and passed on with no message: it isn't
   encrypted, so nothing of it is, and the account is checked.
3. **Handling** (`packaging/ios/NotificationService`, `src/ios/push.rs`,
   `apns_push::receive`). iOS runs the extension before showing anything.
   It hands the notification's payload to Rust, which opens the store the
   app keeps in the App Group container (see below) and decrypts the
   message with the device's keys: a verification has its code set on the
   subscription and shows nothing; a change to mail has the account's
   inbox checked (`background::check_pushed`: one inbox, blocked senders,
   muted conversations, rules, the junk filter, the Screener, VIPs and
   quiet hours as every check applies them, no model loaded) and its new
   mail announced as the app would (`display::notify::announce`: sender
   and subject, or only how many with Settings → Privacy → Hide mail
   outside Picacho; Mark as Read, Archive, Delete and Reply). What's
   announced is captured rather than shown, and the extension shows it in
   the push's place (`NotificationService.swift`); several become
   notifications of their own. Nothing new: nothing is shown (Apple's
   filtering entitlement), or, for builds without it, a quiet note in
   Notification Center. The push's own text ("You may have new mail",
   `Localizable.xcstrings`'s loc-keys) shows only if the extension
   couldn't finish in time (it stops after 24 of iOS's 30 seconds). The
   home-screen widgets wait for the app's next check: their snapshot looks
   through every account's mail, more than the extension's memory allows.

The app in front shows no instant notification (`Notifications.swift`):
its window shows the mail. Coming to the front, it reads its lists again
when another process wrote to the store (`Store::refresh_after_outside_writes`,
SQLite's `data_version`).

### The store in the App Group container

The extension needs the account's credentials, its sync state and every
setting that decides what's announced: the store. So the store lives in the
App Group container the app shares with its extensions
(`src/manage/app_group.rs`), moved there from the app's own container (one
rename) the first time this version launches, before anything opens it;
the folder stays out of backups (`PicachoShared.prepare`).

- **Two processes.** The extension opens it with `Store::open_secondary`,
  which leaves an interrupted encryption switch to the app, in a small
  memory footprint (`store::set_constrained`: one reader, 512 KiB page
  caches, a 5-second busy timeout). SQLite's WAL handles both writing;
  each flushes before it may be suspended.
- **Suspended with a lock.** iOS ends an app it suspends while it holds a
  lock on a file in a shared container. It recognises an SQLite database in
  WAL mode and lets its readers be, but not a write under way, so the app
  asks for background time while it writes (`store::WriteActivity`:
  `beginBackgroundTask` around bursts of writes, ended 1.5 seconds after
  the last). An **encrypted** store's header can't be recognised, so it
  stays in (or moves back to) the app's own container, and instant
  notifications aren't offered with it (Settings says so).
- **Credentials.** Keychain items were accessible only while the device is
  unlocked, in the app's access group. They're now made in the group the
  app and the extension share (the app's identifier, in both targets'
  `keychain-access-groups`), accessible after the first unlock and never
  leaving the device (`AfterFirstUnlockThisDeviceOnly`), under the service
  `tech.pinal.picacho.shared` (`src/manage/keychain_share.rs`). Older items
  move over as they're read: the new item is written first, then the old
  one removed. This is what Mail and other apps that fetch in the
  background use: a phone that hasn't been unlocked since it started has
  nothing readable.

### The relay

`relay/` is a server of its own (a crate with its own lockfile; see
`relay/README.md` to run one). It takes pushes from JMAP servers (Web
Push), Microsoft Graph and Gmail (through a Cloud Pub/Sub push
subscription), and passes them on through APNs, the device's own Web Push
subscription (a UnifiedPush distributor's endpoint, the relay's message
encrypted to it with RFC 8291 and signed with the relay's VAPID key) or FCM
(HTTP v1, a data message), whichever the device registered with. It keeps
nothing about JMAP's and Graph's registrations: each endpoint's last path
segment is its registration (how the device is reached, instance, kind,
VAPID key) sealed with AES-256-GCM under the relay's key, with a nonce
derived from what is sealed, so registering again gives the same endpoint
and nothing about the device can be read or changed in it. Keys rotate
(older ones still open endpoints). Gmail's notifications name only the
mailbox's address, so for Gmail the relay keeps, per address (as an HMAC
under a key derived from the seal key), the sealed endpoints registered for
it, until eight days after their last registration (`relay/src/gmail.rs`,
written to `RELAY_STATE_DIR`).

What the relay learns: how the device is reached (its APNs or FCM token,
or its push service's endpoint), a random name per account, the account
server's VAPID key, when pushes arrive (and from where), for Gmail the
account's address, and for Proton the FCM credentials of the registration
it listens with and the session id each push names (see
[Proton Mail through the relay](#proton-mail-through-the-relay)). Every
part of the relay (each transport, Gmail, Proton) is off until its
operator turns it on. It can't read what JMAP's pushes say: each is
encrypted to the device's keys (RFC 8291), which never leave it; Graph's
and Gmail's notifications aren't passed on at all, only that the account
has news. What APNs, the distributor's push service or FCM learns: that
Picacho has a push for the device, with the encrypted message.

Hardening: registrations are limited per client network (an IPv4 address
or an IPv6 /64), and pushes per endpoint, per device and per sender
network (token buckets in bounded maps that let the least recently used go,
never all at once); pushes refused for their VAPID signature are counted
against the sender's network, not the endpoint's allowance; `X-Forwarded-For`
is believed only from the proxies configured (`RELAY_TRUSTED_PROXIES`), its
last entry; bodies over 4096 bytes are refused before they're read, and
Graph's notifications are counted, not kept, once a delivery slot is free;
headers, bodies, TLS handshakes, requests and the first bytes of a
connection (before its protocol is known) have timeouts; connections are
capped; only the bundle IDs it's configured for may register
(`APNS_TOPICS`; endpoints name their app by a hash of its bundle ID, so the
list can change), and APNs' development environment only where the relay
allows it (`RELAY_ALLOW_SANDBOX`, for apps signed for development); VAPID
tokens must name the relay's origin, be ES256 and expire within a day;
the APNs provider token is replaced once for many refusals, and never
sooner than Apple allows; the relay posts to devices' Web Push endpoints
only on the public internet (names resolved and private, loopback,
link-local and similar addresses refused, no redirects followed); Gmail's
pushes need the subscription's secret; nothing about a device is logged.

**The relay is for self-hosting only. Pinal doesn't run one and won't.**
Picacho names no relay by itself: until a build sets `PICACHO_PUSH_RELAY`
(`.env.example`) or Settings → Developer → Config names one, nothing goes
through a relay (instant notifications aren't offered on iPhone, iPad,
Windows and macOS), and nothing about the device is sent anywhere. Saved
empty, it's off. For iOS, a relay must hold the APNs key of the team that
signs the app; for Gmail, its topic must be in the Google Cloud project of
the build's OAuth client; for FCM, the build names the relay's Firebase
project (`PICACHO_RELAY_FCM_*`). So whoever builds Picacho runs the relay
for it.

### Building

`project.yml` adds the `PicachoNotificationService` extension, which links
the app's own `libpicacho.a` (dead code stripping leaves what handling a
push reaches); `HostStubs.c` stands in for the functions the app's Swift
implements (`the_extension_has_every_host_function` keeps it complete). The
app is signed with `aps-environment` and `keychain-access-groups`, the
extension with the App Group, the keychain group and Apple's notification
filtering entitlement (`com.apple.developer.usernotifications.filtering`,
granted on request). `scripts/bundle-ios.sh` takes `PICACHO_IOS_PUSH=0`
(no push: a free account) and `PICACHO_IOS_PUSH_FILTERING=0` (no filtering
entitlement).

## On Linux and the BSDs

The desktop may run a **UnifiedPush distributor** on its session bus (UnifiedPush's
D-Bus specification): KDE Plasma does (`kunifiedpush-distributor`,
configured in System Settings → Push Notifications, with ntfy, Gotify,
NextPush or Mozilla's autopush behind it), and others can be installed. It
keeps one connection to its push service for every app on the computer,
and starts an app that doesn't run to hand it a push.

```
JMAP server ──Web Push (RFC 8030, encrypted RFC 8291)──▶ push service ──▶
   distributor (session bus) ──org.unifiedpush.Connector1/2──▶ Picacho:
       decrypt → verification answered | the account's watcher looks →
       new mail announced
```

1. **Registering** (`src/manage/unified_push.rs`). The window's process
   and the background one (`display::resident`) serve the connector
   interfaces (`org.unifiedpush.Connector1` and `Connector2`) at
   `/org/unifiedpush/Connector` on a name of Picacho's per data directory:
   `tech.pinal.picacho.UnifiedPush` for the default one,
   `tech.pinal.picacho.UnifiedPush.P<digest>` for other profiles (the
   process starting takes it over from the one handing over). The
   distributor is the one `UNIFIEDPUSH_DISTRIBUTOR` names, else the one
   used before, else one running, else one the bus can start
   (`org.unifiedpush.Distributor.*`). Each JMAP account is registered with
   it by its random token: `Register(service, token, description)` with
   version 1 of its interface, or with version 2 (told by introspecting
   it) a dictionary that also carries the server's VAPID key. The endpoint
   comes back as `NewEndpoint` (only `https`, with no credentials, is
   taken), and the account's server is subscribed to it as on Android. A
   refusal has the next registration use a new token. Everything is
   registered again at start, every six hours, and when Settings change;
   a new distributor has the old one's registrations given up.
2. **Hearing pushes**. `Message` carries the server's push, encrypted: a
   verification is answered; a change rings the account's watcher
   (`jmap_push::ring`). An account whose server verified its subscription,
   through a distributor that's on the bus, keeps **no event source
   open**: its watcher waits for pushes (`jmap_push::Listening`,
   `watch.rs`'s `jmap_await_pushes`) and looks for changes itself every
   ten minutes. Changes found that way twice running, with no push in
   between, mean pushes stopped coming (servers drop subscriptions whose
   pushes fail): the subscription is made again (`jmap_push_distrust`),
   and the event source is followed until the server verifies it.
3. **Starting Picacho** (`src/display/push_activation.rs`). While instant
   notifications and Keep running in the background are both on, a
   service file in `$XDG_DATA_HOME/dbus-1/services` has the session bus
   start `picacho --pushed <data directory>` for a push when nothing of
   Picacho's runs: the background process, which checks every inbox and
   announces new mail as it does after sign-in. Quitting Picacho (rather
   than closing its window to the background) removes it and notes it
   (`unified_push::quitting`): mail arriving doesn't start Picacho again
   until it runs. The Flatpak exports one for its default data directory
   (`packaging/linux/tech.pinal.picacho.UnifiedPush.service`), which it
   can't take back, so the process it starts checks the same before
   running (`unified_push::starts_for_push`).

Hardening: only the distributor Picacho registered with is listened to (a
call's sender is checked against the distributor's unique name; anyone
else on the bus is ignored, and only four of their calls may wait at a
time); tokens must be Picacho's own form and name an account it gave one
to; messages over 16 KiB are refused before decrypting; the D-Bus calls
are answered at once and their work waits in a bounded queue for a thread
of its own, so the bus's thread never waits on the network; calls to the
bus time out after ten seconds.

Settings → General → **Instant notifications** turns it off (every
subscription and registration goes); it says which distributor is used,
or that none runs. The Flatpak has `--talk-name=org.unifiedpush.Distributor.*`.

To test against a bus of its own:
`dbus-run-session -- cargo test -- --ignored over_the_session_bus`.

## Through a self-hosted relay elsewhere

Away from iOS, the relay carries what a distributor can't take straight
from the account's server (`src/manage/relay_push.rs`): Graph's change
notifications (Graph checks its `notificationUrl` by having it echo a
token, which a push service doesn't do) and Gmail's (which go only to a
Pub/Sub topic); and on Windows and macOS, which have no distributor, JMAP's
too.

```
JMAP server / Microsoft Graph / Gmail → Pub/Sub ──▶ push relay ──▶
   the distributor's push service (Web Push, encrypted RFC 8291) ──▶ distributor ──▶ Picacho
   or FCM (a data message) ──▶ Picacho's own FCM connection
       → the account named: its watcher looks (or, Android, the accounts are checked)
```

1. **The route** (`Route`). Picacho asks the relay what it serves
   (`GET /v1/info`, at most hourly). With a distributor on the platform
   that's there (`Distributor::available`: an app installed on Android, one
   on Linux's session bus) and a relay that delivers Web Push, each Graph
   and Gmail account is registered with the distributor by its random
   token, with the relay's VAPID key; the endpoint that comes back is
   registered with the relay (`"transport": "webpush"`, with this
   installation's Web Push keys, the same JMAP's subscriptions use). The
   distributor's callbacks (`push_endpoint`, `push_message`,
   `push_unregistered`…) tell JMAP's tokens from these. Without a
   distributor, and with the relay's Firebase project set
   (`PICACHO_RELAY_FCM_*`), Picacho keeps one FCM connection of its own to
   that project (`src/sync/relay_fcm.rs`, the client Proton's push uses;
   its registration kept in the keychain) and registers each account with
   its token (`"transport": "fcm"`). On Windows and macOS this connection
   is JMAP push's distributor too (`FcmDistributor`).
2. **Subscribing.** The relay's endpoint is kept (`relay_endpoints`), and
   the account's server subscribed to it as on iOS: Graph's subscription,
   Gmail's watch, JMAP's push subscription. Everything is registered again
   at start and every six hours (on Linux, as `unified_push` reconciles), and
   a push that arrives renews its subscription when it's close to expiring.
3. **Hearing pushes.** What arrives names the account (`{"i": …}`). Its
   watcher, which otherwise asks Graph or Gmail whether the inbox changed
   every half minute, waits for pushes while they reach this process
   (`relay_push_live`: a subscription that lasts, and a distributor on the
   bus or the FCM connection up), asking only every ten minutes; a push
   rings it (`jmap_push::ring`). On Android, a push with no watcher to hear
   it has the accounts checked, as for JMAP's.

Settings → General → **Instant notifications** turns it off on desktops
(every subscription, watch and registration goes, and the FCM connection
stops). On Linux it says whether pushes come through the desktop's
distributor or the relay's FCM; on Windows and macOS, it's offered once
the relay and its Firebase project are set.

## Zero-access Pinal Mail

A zero-access account is subscribed at `/v1/mail/za/push` instead of JMAP
(which refuses it), with the same distributor, keys and relay as JMAP
accounts (`src/manage/za_push.rs`). Each account has a token of its own
(`za_push:<account>`), and `web_push_*` in `dav_push.rs` tell it from JMAP's
and the calendars' and address books'.
Every push is encrypted and padded by the server, and names only ids. While
pushes reach the process, the watcher waits for them rather than following
the event stream, as JMAP's does.
The server signs its pushes with a VAPID key it tells only JMAP clients, so
the endpoint is registered without one: a distributor that insists on one
won't give an endpoint, and the event stream is followed instead.

## Proton Mail through the relay

Proton pushes only to FCM tokens of its own Firebase project, each push an
OpenPGP message encrypted to a key the device registered with Proton
(`POST /core/v4/devices` takes the token and the key apart). So where a
relay takes Proton's pushes (`RELAY_PROTON=1`; it says so in `/v1/info`),
the token can be one the relay listens for while the key stays on the
device (`src/manage/proton_relay.rs`, `relay/src/proton.rs`):

```
Proton ──FCM (encrypted to the device key)──▶ the relay's FCM connection for the device ──▶
   APNs ──▶ the Notification Service Extension: the account its session is, checked
   or the distributor (Web Push, encrypted again to the installation) ──▶ Picacho:
       opened with the device key, shown as Picacho's own connection shows it
```

1. **A registration of its own.** Picacho checks in with Proton's Firebase
   project and registers (`proton_push::relay_credentials`, the same
   project settings as its own connection, `PICACHO_PROTON_FCM_*`), once;
   the Android ID, security token and FCM token are kept in the keychain,
   apart from those of its own connection, so the two never log in as the
   same device.
2. **The route** (`proton_relay_route`): on iOS, APNs, where instant
   notifications can be had and the relay delivers through APNs; on Android
   and Linux, the distributor, where there is one and the relay delivers Web
   Push (registered with it by a name of its own, the relay's VAPID key with
   it). Elsewhere, or while the distributor's endpoint is awaited or the
   relay can't be reached, Picacho's own connection, as without a relay.
3. **Registering.** The relay is given the Android ID and security token
   and how the device is reached (`"kind": "proton"`), and holds an FCM
   connection logged in as the device. Picacho's sessions are registered
   with Proton from the device, as always, with the registration's token
   and the device key (`proton_push::start_relayed`): the relay never talks
   to Proton. It's registered again every six hours (the relay keeps it 30
   days after the last), and dropped from the relay when no account wants
   Proton's pushes any more, or instant notifications are turned off.
4. **Hearing pushes.** The relay passes each push on as it came, its
   session (`UID`) and `encryptedMessage`. Through the distributor, it goes
   to the running push client (`proton_push::relayed`), which opens it with
   the device key, drops one it handled before and shows it, as it would
   one from its own connection; with no client running (a push that started
   the app), the account the session is gets checked. On iOS the extension
   checks the account its session is (`proton_push_sessions` keeps which
   account each session is, as the extension doesn't open Proton's
   sessions), applying every filter, as for any pushed account.

What the relay learns: the FCM credentials of that registration (which
receive what's sent to it, and nothing else), the Proton session id each
push names, and when pushes arrive; never what they say, nor anything that
signs in to Proton. What Google sees: the registration connecting from the
relay rather than the device.

## Tuta Mail through the relay

Tuta pushes to its own apps through FCM and APNs with keys only Tuta
holds, and otherwise to a **notification stream** (server-sent events,
§17.3 of `SPECIFICATION_SAFE.md`): `GET <Tuta>/sse?_body=…` held open for a
push identifier the user registered says `data: notification` whenever
Tuta would push. While Picacho runs (the window, the background process,
Android's mail service), each Tuta account's watcher follows its event
channel instead, which says more. The stream is for when Picacho doesn't
run, so the relay follows it (`src/manage/tuta_push.rs`,
`relay/src/tuta.rs`):

```
Tuta ──SSE (data: notification)──▶ the relay, following the account's stream ──▶
   APNs ──▶ the Notification Service Extension: the account checked
   or the distributor (Web Push, encrypted to the installation) ──▶ Picacho:
       the account checked (Android), or Picacho started to check (Linux)
   or FCM ──▶ Picacho's own FCM connection (while it runs)
```

1. **A push identifier.** Picacho registers a random identifier (32 bytes,
   in hexadecimal) with Tuta as one of the user's push identifiers, of type
   SSE, named after Picacho (`Session::register_sse`). It's kept with the
   relay's token for the account (`tuta_push:<account>`, never backed up),
   asked about once a day, and registered again where Tuta no longer has
   it.
2. **Registering.** The relay is given, with how the device is reached
   (as for Graph's and Gmail's accounts: APNs, the distributor, the relay's
   FCM), the stream's request: the identifier, its `_body` naming the
   identifier and the user, and the `v`, `cv` and `cp` headers
   (`Session::sse`). Only a relay that says it follows the deployment
   Picacho talks to is used (`/v1/info`'s `tuta_origin`). The relay keeps
   it 30 days, so it's registered again each time everything is (at start
   and every six hours).
3. **Hearing pushes.** The relay opens the stream and passes each
   notification on as a bare "check the account" (several within 10
   seconds make one). On iOS the extension checks the account, applying
   every filter; on Android, the distributor's push has the accounts
   checked where no monitor runs; on Linux, the session bus starts
   Picacho's background process for it where it may run in the background.
4. **Going.** Removing the account, or turning instant notifications off,
   drops the registration from the relay and the push identifier from Tuta.

What the relay learns: the push identifier and user id (with them it could
also ask Tuta what each notification was, which it doesn't), Picacho's
client version, and when mail arrives. It never signs in to Tuta. What
Tuta sees: the account's stream opened from the relay's address.

## Where it isn't offered

- **Without a relay.** Graph's and Gmail's accounts are watched by asking
  every half minute while Picacho runs (and on iOS, by background app
  refresh); on Windows and macOS, JMAP's accounts follow their event
  source while Picacho (or its background process) runs.
- **macOS and Windows' own push services.** Apple's push service would
  reach a Mac only through an app signed with the push entitlement, and
  show the push's placeholder text without a Notification Service
  Extension built around Picacho's library; Windows' (WNS) reaches only
  packaged apps through a cloud service's credentials, and Picacho installs
  as an MSI. Both would only stand in for a connection that Picacho's
  background process keeps anyway, which the relay's FCM does with one
  connection for every account.
- **IMAP, everywhere.** IMAP has no push to a URL (IDLE needs a
  connection), and a relay watching IMAP would need the password.
- **Proton through the relay, on Windows and macOS** (and Android and
  Linux without a distributor): the relay could only hand Proton's pushes
  to another FCM connection there, in place of the one Picacho keeps to
  Proton's project; it keeps its own.
