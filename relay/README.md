# Picacho push relay

> **For self-hosting only.** Pinal Technologies doesn't run a public relay
> and won't. Picacho names none by default: instant notifications through a
> relay are off until you run your own and point your build at it (see
> [Point Picacho at it](#point-picacho-at-it)). You hold the credentials it
> needs (Apple's, Google's) and you're responsible for what it does with
> your users' devices and accounts.

Mail servers push to the relay, and the relay passes each push on to the
device the way it registered. Picacho then checks the account and announces
the new mail. See `docs/PUSH.md` for the whole path and what each party
learns.

| What pushes (kind) | How |
| --- | --- |
| JMAP servers (`webpush`: Fastmail, Stalwart, Cyrus…) | Web Push (RFC 8030), encrypted to the device (RFC 8291), signed with VAPID (RFC 8292) |
| Microsoft 365 and Outlook (`graph`) | Microsoft Graph's change notifications |
| Gmail (`gmail`) | Gmail's `users.watch` → your Cloud Pub/Sub topic → a push subscription to the relay |
| Proton Mail (`proton`) | Proton → FCM → a connection the relay holds for the device, logged in with the device's own FCM registration |
| Tuta Mail (`tuta`) | Tuta's notification stream (SSE), which the relay follows for the account with the push identifier the device registered |

| How the device is reached (transport) | For |
| --- | --- |
| `apns`: Apple's push service | iPhone and iPad (Picacho's Notification Service Extension) |
| `webpush`: the device's own Web Push subscription | Android and Linux with a UnifiedPush distributor (ntfy, NextPush, KDE Plasma's…) |
| `fcm`: Firebase Cloud Messaging | Picacho's own FCM connection: Windows, macOS, Linux and Android without a distributor |

**Everything is off until you turn it on**: each transport and each of
Gmail, Proton and Tuta. Turn on what your users need; the relay refuses to start
with no transport, and refuses registrations for what it doesn't serve
(`GET /v1/info` says what it does, and Picacho uses only that).

The relay keeps nothing about JMAP and Graph registrations: each endpoint
carries its registration, sealed with the relay's key. Run as many as you
like behind a load balancer, with the same key. Gmail and Proton are the
exceptions, kept in `RELAY_STATE_DIR` (encrypted, or as HMACs): Gmail's
notifications name only the mailbox's address, so the relay keeps which
endpoints are registered for each address; for Proton it holds an FCM
connection per device, and for Tuta a stream per account, which it must
open again after a restart. One instance takes Gmail's, Proton's and
Tuta's pushes.

## Build

```sh
cd relay
cargo build --release --locked
```

The binary is `target/release/picacho-push-relay`. Its TLS and signatures
use aws-lc-rs, whose AWS-LC is compiled with the build, so a C compiler is
needed. Connections offer the post-quantum X25519MLKEM768 key exchange
first.

A pure-Rust TLS provider was considered (December 2026) and isn't used
yet. The relay needs RSA (APNs serves an RSA certificate, and so may the
operator's own) and TLS 1.2 (Web Push servers are whatever the device
chose), which rules out rustls-pure. rustls-rustcrypto is a pre-release
without post-quantum key exchange. rustls-provider-rustcrypto-pq covers
all of it, but at 0.1.1 it pins a release candidate of `rsa`
(`=0.10.0-rc.19`). Look again once it depends on a stable `rsa`. Then
FCM's RS256 tokens (`fcm.rs`) can move to `rsa` with `sha2`, and random
bytes (`proton.rs`, `webpush_out.rs`) to `getrandom`, so that no C is
built. The rest of the relay's crypto is already RustCrypto.

## Configure

Everything comes from the environment.

### General

| Variable | |
| --- | --- |
| `RELAY_PUBLIC_URL` | The relay's public origin, `https://push.example.com` (no path). Endpoints start with it; VAPID tokens must name it. |
| `RELAY_SEAL_KEY` or `RELAY_SEAL_KEY_FILE` | 32 random bytes in base64: `picacho-push-relay generate-seal-key`. Losing it invalidates every endpoint (apps register again within hours). |
| `RELAY_OLD_SEAL_KEYS` | Earlier keys, comma-separated, still accepted for endpoints made with them (rotation). |
| `RELAY_CA_FILE` | Further roots to trust (PEM) for APNs, Google and devices' push services, besides the system's (`APNS_CA_FILE` is read where it isn't set). |
| `RELAY_LISTEN` | Address and port (default `127.0.0.1:8080`). |
| `RELAY_TLS_CERT`, `RELAY_TLS_KEY` | Serve HTTPS itself (PEM chain and key); otherwise plain HTTP for a proxy that terminates TLS. |
| `RELAY_TRUST_PROXY` | `1`: take the client's address from the proxy's `X-Forwarded-For` (for rate limits): the last entry of the last header, the one the proxy appended. Only behind a proxy that sets it. |
| `RELAY_TRUSTED_PROXIES` | The addresses or networks (`10.0.0.0/8`) the proxy connects from, comma-separated; `X-Forwarded-For` from anywhere else is ignored (default: loopback and private networks). |
| `RELAY_REGISTER_LIMIT` | Registrations per client network (IPv4 address or IPv6 /64): `<burst>/<per minute>` (default `60/120`; carriers put many phones behind one address). |
| `RELAY_PUSH_LIMIT` | Pushes per endpoint: `<burst>/<per minute>` (default `30/120`). Pushes refused for their VAPID signature don't count (they're limited per sender network instead). |
| `RELAY_DEVICE_PUSH_LIMIT` | Pushes per device, whatever its endpoints: `<burst>/<per minute>` (default `60/240`). |
| `RELAY_SENDER_LIMIT` | Pushes per sender network (IPv4 address or IPv6 /64): `<burst>/<per minute>` (default `1000/6000`; raise it for a large JMAP server pushing to many users). |
| `RELAY_MAX_CONNECTIONS` | Connections served at once (default 10000); more are closed. |
| `RELAY_ALLOW_HTTP` | `1` allows an `http://` public URL (development only: JMAP servers refuse it). |

### APNs (iPhone and iPad)

| Variable | |
| --- | --- |
| `APNS_KEY_FILE`, `APNS_KEY_ID`, `APNS_TEAM_ID` | The `.p8` APNs authentication key of the team that signs your build of the app, its key ID and the team ID (Apple Developer → Keys). Without `APNS_KEY_FILE`, the relay doesn't deliver through APNs. |
| `APNS_TOPICS` | The bundle IDs apps may register with, comma-separated (`tech.pinal.picacho`). |
| `RELAY_ALLOW_SANDBOX` | `1` accepts registrations for APNs' development environment (apps signed for development); refused otherwise. |

### Web Push to devices (Android and Linux with a UnifiedPush distributor)

| Variable | |
| --- | --- |
| `RELAY_WEBPUSH` | `1` turns it on (it needs no credentials). |
| `RELAY_VAPID_KEY_FILE` | The relay's VAPID key (a P-256 PKCS #8 PEM: `openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256`). Without one it's derived from the seal key, so rotating the seal key changes it (apps register again with their distributor). |
| `RELAY_VAPID_SUBJECT` | RFC 8292's `sub`, a `mailto:` or `https:` URL push services can reach you at (default: `RELAY_PUBLIC_URL`). |

The relay posts to whatever endpoint an app registered, so it resolves the
endpoint's host itself and refuses addresses that aren't on the public
internet (loopback, private and link-local networks, the cloud's metadata
address…). It follows no redirects.

### FCM (Windows, macOS, and Android and Linux without a distributor)

| Variable | |
| --- | --- |
| `FCM_SERVICE_ACCOUNT_FILE` | A Firebase project's service account key (Google's JSON key file, with the Firebase Cloud Messaging API enabled). Without it, the relay doesn't deliver through FCM. |
| `FCM_PROJECT_ID` | The project, where it isn't the key file's. |

To set it up: create a Firebase project; add an Android app to it (any
package name; for a key restricted to Android apps, Picacho's package and
its signing certificate's SHA-1); then in Project settings → Service
accounts, generate a private key. Picacho needs the project's web API key,
the Android app's ID and the project ID (`PICACHO_RELAY_FCM_*` below).

### Gmail

| Variable | |
| --- | --- |
| `GMAIL_PUBSUB_TOPIC` | `projects/<project>/topics/<topic>`: the Cloud Pub/Sub topic apps have Gmail push to. Without it, the relay doesn't take Gmail's pushes. |
| `GMAIL_PUSH_SECRET` or `GMAIL_PUSH_SECRET_FILE` | What the push subscription's URL carries, at least 24 letters, digits, `-` or `_`: `picacho-push-relay generate-secret`. |
| `RELAY_STATE_DIR` | Where Gmail's registrations are written (`gmail.json`, readable by the relay's user only; Proton's and Tuta's go beside them, `proton.json` and `tuta.json`); otherwise they last until the relay stops, and Gmail's pushes stop reaching devices until their apps register again. |

To set it up, in the Google Cloud project of **the OAuth client your build
of Picacho signs in to Gmail with** (`PICACHO_GOOGLE_CLIENT_ID`: Gmail only
pushes to a topic of that project):

1. Enable the Cloud Pub/Sub API, and create the topic.
2. Grant `gmail-api-push@system.gserviceaccount.com` the **Pub/Sub
   Publisher** role on the topic.
3. Create a **push** subscription on the topic, its endpoint
   `https://push.example.com/v1/gmail?secret=<GMAIL_PUSH_SECRET>`.

The relay learns each Gmail account's address when it registers (it's what
Gmail's notifications name) and keeps only an HMAC of it.

### Proton Mail

| Variable | |
| --- | --- |
| `RELAY_PROTON` | `1` takes Proton's pushes. Needs `RELAY_STATE_DIR`, and a transport for the devices (APNs for iPhones and iPads, Web Push for Android and Linux with a distributor). |
| `RELAY_PROTON_MAX` | Devices the relay holds connections for, at most (default 10000): one TCP connection each, to `mtalk.google.com:5228`. |

How it works: Proton pushes only to FCM tokens of its own Firebase
project, each push encrypted (OpenPGP) to a key the device registered with
Proton. Picacho makes a registration with that project itself (the same
`PICACHO_PROTON_FCM_*` settings its own connection uses), gives the relay
the registration's Android ID and security token with how the device is
reached, and registers its Proton sessions with Proton, from the device,
with the registration's token and its own key. The relay logs in to FCM
as that device and passes each push on as it came: its session (`UID`)
and `encryptedMessage`, which only the device can open. **The relay never
talks to Proton**, and Proton's account credentials never reach it.

What the relay learns: the device's FCM credentials for that registration
(they let it receive what's sent to it, and nothing else), the Proton
session id each push names, and when pushes arrive. It keeps the
registrations encrypted under a key derived from the seal key
(`proton.json`), 30 days after the device last made them (Picacho makes
them again every few hours); one FCM refuses three logins in a row for,
or whose device's push service says it's gone, goes.

What Google sees: many devices of Proton's Firebase project connecting
from your relay's address. Proton may notice its pushes going to one
place for many of your users. Weigh that before turning it on.

Picacho uses it on iPhones and iPads (through APNs: the Notification
Service Extension checks the account the push is for) and on Android and
Linux with a UnifiedPush distributor (through it, shown as Picacho's own
connection would show it, without that connection). Elsewhere, and
without a distributor, Picacho keeps its own connection to Proton's
project, as without a relay.

### Tuta Mail

| Variable | |
| --- | --- |
| `RELAY_TUTA` | `1` takes Tuta's pushes. Needs `RELAY_STATE_DIR`, and a transport for the devices (APNs for iPhones and iPads, Web Push for Android and Linux with a distributor). |
| `RELAY_TUTA_MAX` | Accounts the relay follows streams for, at most (default 10000): one HTTPS connection each, to Tuta. |
| `RELAY_TUTA_ORIGIN` | The Tuta deployment (default `https://app.tuta.com`). Picacho registers only with a relay that follows the one it talks to. |

How it works: Tuta pushes to its own apps through Google's and Apple's
services, with keys only Tuta holds. Its other way is a notification
stream (server-sent events): anyone who holds `GET <Tuta>/sse` open for a
push identifier the account registered hears `data: notification` when
Tuta would push. Picacho registers a random identifier with Tuta as one of
the account's push identifiers, from the device, and gives the relay the
stream's request (the identifier, the request's `_body` naming it and the
user, and the `v`, `cv` and `cp` headers). The relay follows the stream and
passes each notification on as a bare "check the account"; several within
10 seconds make one. **The relay never signs in to Tuta**, and doesn't ask
what a notification was (Tuta's missed notification would name the address
and the mail): Picacho checks the account itself.

What the relay learns: the account's push identifier and Tuta user id, the
client version Picacho tells Tuta, and when mail arrives. It keeps the
registrations encrypted under a key derived from the seal key
(`tuta.json`), 30 days after the device last made them (Picacho makes them
again every few hours); one Tuta refuses (401 or 403: the identifier or the
user is gone), or whose device's push service says it's gone, goes.
Reconnecting waits a minute, doubling up to 40 minutes, as Tuta's own
clients do.

What Tuta sees: many accounts' streams opened from your relay's address,
under Picacho's client version.

Picacho registers Tuta accounts the way it registers Graph's and Gmail's
(APNs on iOS, the distributor on Android and Linux, the relay's FCM
elsewhere). It's what reaches the device while Picacho isn't running:
while it runs, it follows each account's event channel itself.

### Keys and service

Keep the APNs key, the FCM service account, the VAPID key, the Gmail secret
and the seal key readable only by the relay's user.

Example (systemd):

```ini
[Service]
ExecStart=/usr/local/bin/picacho-push-relay
Environment=RELAY_PUBLIC_URL=https://push.example.com
Environment=RELAY_LISTEN=127.0.0.1:8080
Environment=RELAY_TRUST_PROXY=1
Environment=RELAY_SEAL_KEY_FILE=/etc/picacho-relay/seal.key
Environment=APNS_KEY_FILE=/etc/picacho-relay/AuthKey_ABC123DEFG.p8
Environment=APNS_KEY_ID=ABC123DEFG
Environment=APNS_TEAM_ID=TEAM123456
Environment=APNS_TOPICS=tech.pinal.picacho
Environment=FCM_SERVICE_ACCOUNT_FILE=/etc/picacho-relay/fcm.json
Environment=GMAIL_PUBSUB_TOPIC=projects/my-project/topics/gmail
Environment=GMAIL_PUSH_SECRET_FILE=/etc/picacho-relay/gmail.secret
Environment=RELAY_WEBPUSH=1
Environment=RELAY_PROTON=1
Environment=RELAY_TUTA=1
Environment=RELAY_STATE_DIR=/var/lib/picacho-relay
StateDirectory=picacho-relay
DynamicUser=yes
NoNewPrivileges=yes
ProtectSystem=strict
```

## Point Picacho at it

In your build's `.env` (compiled in; see `.env.example`), or in Settings →
Developer → Config → Push relay:

- `PICACHO_PUSH_RELAY`: the relay's address.
- `PICACHO_RELAY_FCM_API_KEY`, `PICACHO_RELAY_FCM_APP_ID`,
  `PICACHO_RELAY_FCM_PROJECT_ID` (and for a key restricted to Android apps,
  `PICACHO_RELAY_FCM_PACKAGE` and `PICACHO_RELAY_FCM_CERT_SHA1`): the
  relay's Firebase project, for Picacho's own FCM connection where there's
  no distributor.

Picacho has no relay until one of them names yours. It asks the relay what
it serves (`/v1/info`) and registers each account the best way it can:
APNs on iOS; the distributor on Android and Linux where there is one; FCM
otherwise.

## API

- `GET /v1/info` → `{"transports": ["apns", "webpush", "fcm"], "kinds":
  ["webpush", "graph", "gmail", "proton", "tuta"], "vapid": "<base64url
  key>" | null, "gmail_topic": "<topic>" | null, "tuta_origin": "<origin>"
  | null}`: what the relay serves.
- `POST /v1/register`, JSON with where the device is reached:
  `"transport": "apns"` (the default) with `"device_token": "<hex>"`,
  `"topic": "<bundle ID>"`, `"sandbox": false`; `"transport": "webpush"`
  with `"endpoint": "<https URL>"`, `"p256dh"` and `"auth"` (base64url);
  `"transport": "fcm"` with `"token"`. Then `"instance": "<id>"`,
  `"vapid": "<base64url P-256 key>" | null`, `"kind": "webpush" | "graph"
  | "gmail" | "proton" | "tuta"`, for Gmail `"account": "<address>"`, for
  Proton the device's FCM `"android_id"` and `"security_token"` (decimal
  strings), and for Tuta `"tuta": {"identifier", "body", "version",
  "client", "platform"}` (the push identifier, letters, digits, `-` and
  `_`; the stream's `_body`, a JSON object naming the identifier; the `v`,
  `cv` and `cp` headers) → `200 {"endpoint": "<url>"}`, with `"topic"` for
  Gmail; `403` for a transport, app or kind the relay doesn't serve; `503`
  when it holds as many Proton devices or Tuta accounts as it may.
- `POST /v1/unregister`, JSON `{"endpoint", "account"}`: drops a Gmail
  registration; `{"android_id", "security_token"}` a Proton one (its
  connection closes); `{"endpoint", "tuta_identifier"}` a Tuta one (its
  stream closes).
- `POST /v1/push/<token>`: a Web Push message (RFC 8030 §5; `TTL`,
  `Urgency`, `Topic`; body `aes128gcm`, at most 4096 bytes; VAPID per RFC
  8292 where the registration has a key) → `201 Created` with `Location`,
  `404` (not this relay's endpoint), `410` (the device no longer takes
  pushes: drop the subscription), `401`/`403` (VAPID), `413`, `415`, `429`
  (with `Retry-After`), `503` (the device's push service unavailable, with
  `Retry-After`).
- `POST /v1/push/<token>` of a `graph` endpoint (a Microsoft Graph
  subscription's `notificationUrl`): with `?validationToken=`, the token
  echoed as `text/plain`; otherwise a change notification (at most 256
  KiB, read and dropped) → `202 Accepted` at once, then passed on with no
  message.
- `POST /v1/gmail?secret=<secret>`: a Cloud Pub/Sub push of Gmail's
  notification → `204`, then passed on with no message to each registration
  for the address it names; `403` without the secret.
- `GET /healthz` → `ok`.

What reaches the device: through APNs, an alert with `mutable-content` and
`{"picacho": {"v": 1, "i": "<instance>", "b": "<message>"}}`; through Web
Push and FCM, the same object (encrypted to the device's subscription for
Web Push; FCM's data field `picacho`). `b` is the sender's message,
base64url, still encrypted to the device (for Proton, the JSON
`{"UID", "encryptedMessage"}`); `x: 1` in its place says it was too large
to carry; neither, for Graph, Gmail and Tuta.

Endpoints name their app by a hash of its bundle ID, so `APNS_TOPICS` can be
edited freely. Endpoints made before that (format 1) named it by its place
in the list: until their apps have registered again, add new topics at the
end and don't remove or reorder earlier ones.

## Test

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```
