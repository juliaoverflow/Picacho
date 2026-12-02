# Instant notifications

A JMAP server pushes changes to a URL it's given (RFC 8620 §7.2), as Web
Push (RFC 8030), encrypted to keys the device gives it (RFC 8291) and signed
with the server's VAPID key (RFC 8292, RFC 9749). Picacho subscribes each
JMAP account through the platform's **push distributor**
(`src/manage/jmap_push.rs`, `jmap_push::Distributor`), which gives each
account an endpoint and hands back what arrives there:

| Platform | Distributor | Module |
| --- | --- | --- |
| iPhone and iPad | Picacho's push relay, through APNs | `apns_push`, `relay/` |
| Android | a UnifiedPush distributor app (ntfy, NextPush…) | `android.rs`, `UnifiedPush.java` |
| Linux and the BSDs | the desktop's UnifiedPush distributor, over D-Bus | `unified_push` |
| macOS and Windows | none (see below) | |

The pushes only say that something changed; the account is then checked
as every check does it (rules, junk filter, Screener, VIPs, quiet hours).

## On iPhone and iPad

iOS doesn't let an app keep a connection open once it leaves the screen,
and wakes it to check for mail only when it sees fit: background app
refresh (`BackgroundRefresh.swift`) is 15 minutes at the soonest, often
hours, and never while Background App Refresh is off. The only way a server
reaches an iPhone or iPad at once is Apple's push service (APNs), through a
provider that holds the app's APNs key. Picacho's is the **push relay**
(`relay/`): it gives each account a Web Push endpoint (RFC 8030), and passes
what the account's server pushes there on to the device as an APNs
notification that Picacho's **Notification Service Extension** handles.

This covers accounts whose server pushes to a URL it is given: JMAP
(RFC 8620 §7.2, Fastmail, Stalwart, Cyrus…), and Microsoft 365 and Outlook
accounts read through Microsoft Graph (its change notifications,
`src/manage/graph_push.rs`). IMAP has no such way (IDLE needs the
connection iOS ends), and a relay that watched IMAP for you would need your
password; Gmail's API pushes only to a Cloud Pub/Sub topic of the app's
own project, one for every user, which a relay keeping nothing about you
can't route. Those accounts keep background app refresh.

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
`relay/README.md` to run one). It keeps nothing: each endpoint's last path
segment is its registration (APNs token, instance, environment, topic,
VAPID key) sealed with AES-256-GCM under the relay's key, with a nonce
derived from what is sealed, so registering again gives the same endpoint
and nothing about the device can be read or changed in it. Keys rotate
(older ones still open endpoints).

What the relay learns: the device's APNs token, a random name per account,
the account server's VAPID key, and when pushes arrive (and from where).
It can't read what they say: each is encrypted to the device's keys
(RFC 8291), which never leave it. What APNs learns: that Picacho has a
notification for the device, with the encrypted message.

Hardening: registrations are limited per client address and pushes per
endpoint (token buckets in a bounded map); bodies over 4096 bytes are
refused before they're read; headers, bodies, TLS handshakes and requests
have timeouts; connections are capped; only the bundle IDs it's configured
for may register (`APNS_TOPICS`); VAPID tokens must name the relay's origin,
be ES256 and expire within a day; nothing about a device is logged.

Pinal runs one at `https://push.pinal.tech`. Settings → Developer → Config
(`PICACHO_PUSH_RELAY`, `.env.example`) names another; saved empty, instant
notifications are off. A relay must hold the APNs key of the team that
signs the app: one built and signed by you needs your own relay.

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

## Where it isn't offered

- **macOS.** No system service hands Web Push to apps. Apple's push
  service would, through the relay as on iOS, but only to an app signed
  with the push entitlement and a provisioning profile, and while Picacho
  runs (its window or its background process) it already follows each
  account's event source; when it doesn't, macOS would show the push's
  placeholder text rather than the mail, without a Notification Service
  Extension built and signed around Picacho's library. Picacho keeps
  running in the background instead (Settings → General).
- **Windows.** Windows' push service (WNS) reaches only packaged (MSIX)
  apps, through credentials held by a cloud service of the app's; Picacho
  installs as an MSI. As on macOS, its background process follows each
  account's event source.
- **IMAP and Gmail, everywhere.** IMAP has no push to a URL (IDLE needs a
  connection); Gmail's API pushes only to a Cloud Pub/Sub topic of the
  app's own project. Microsoft Graph's change notifications go through the
  relay on iOS only.
