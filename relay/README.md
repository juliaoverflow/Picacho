# Picacho push relay

Push endpoints for Picacho on iPhone and iPad: JMAP servers push to them
(Web Push, RFC 8030), as do Microsoft Graph's change notifications, and the
relay passes each push on through Apple's push service (APNs) to Picacho's
Notification Service Extension, which decrypts it and checks the account. See `docs/PUSH.md` for the whole path and what each party learns.

The relay keeps no state: each endpoint carries its registration, sealed
with the relay's key. Run as many as you like behind a load balancer, with
the same key.

## Build

```sh
cd relay
cargo build --release --locked
```

The binary is `target/release/picacho-push-relay`.

## Configure

Everything comes from the environment:

| Variable | |
| --- | --- |
| `RELAY_PUBLIC_URL` | The relay's public origin, `https://push.example.com` (no path). Endpoints start with it; VAPID tokens must name it. |
| `RELAY_SEAL_KEY` or `RELAY_SEAL_KEY_FILE` | 32 random bytes in base64: `picacho-push-relay generate-seal-key`. Losing it invalidates every endpoint (apps register again at their next launch). |
| `RELAY_OLD_SEAL_KEYS` | Earlier keys, comma-separated, still accepted for endpoints made with them (rotation). |
| `APNS_KEY_FILE`, `APNS_KEY_ID`, `APNS_TEAM_ID` | The `.p8` APNs authentication key of the team that signs the app, its key ID and the team ID (Apple Developer → Keys). |
| `APNS_TOPICS` | The bundle IDs apps may register with, comma-separated (`tech.pinal.picacho`). |
| `APNS_CA_FILE` | Further roots to trust for APNs (PEM), besides the system's. |
| `RELAY_LISTEN` | Address and port (default `127.0.0.1:8080`). |
| `RELAY_TLS_CERT`, `RELAY_TLS_KEY` | Serve HTTPS itself (PEM chain and key); otherwise plain HTTP for a proxy that terminates TLS. |
| `RELAY_TRUST_PROXY` | `1`: take the client's address from the proxy's `X-Forwarded-For` (for rate limits). Only behind a proxy that sets it. |
| `RELAY_REGISTER_LIMIT` | Registrations per client address: `<burst>/<per minute>` (default `60/120`; carriers put many phones behind one address, and apps register only when their token or an account changes). |
| `RELAY_PUSH_LIMIT` | Pushes per endpoint: `<burst>/<per minute>` (default `30/120`). |
| `RELAY_MAX_CONNECTIONS` | Connections served at once (default 10000); more are closed. |
| `RELAY_ALLOW_HTTP` | `1` allows an `http://` public URL (development only: JMAP servers refuse it). |

Keep the APNs key and the seal key readable only by the relay's user.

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
DynamicUser=yes
NoNewPrivileges=yes
ProtectSystem=strict
```

Point Picacho at it with `PICACHO_PUSH_RELAY` (`.env.example`) or Settings →
Developer → Config.

## API

- `POST /v1/register`, JSON `{"device_token": "<hex>", "topic":
  "<bundle ID>", "sandbox": false, "instance": "<id>", "vapid":
  "<base64url P-256 key>" | null, "kind": "webpush" | "graph"}` →
  `200 {"endpoint": "<url>"}`.
- `POST /v1/push/<token>`: a Web Push message (RFC 8030 §5; `TTL`,
  `Urgency`, `Topic`; body `aes128gcm`, at most 4096 bytes; VAPID per RFC
  8292 where the registration has a key) → `201 Created` with `Location`,
  `404` (not this relay's endpoint), `410` (the device no longer takes
  pushes: drop the subscription), `401`/`403` (VAPID), `413`, `415`, `429`
  (with `Retry-After`), `503` (APNs unavailable, with `Retry-After`).
- `POST /v1/push/<token>` of a `graph` endpoint (a Microsoft Graph
  subscription's `notificationUrl`): with `?validationToken=`, the token
  echoed as `text/plain`; otherwise a change notification (at most 256
  KiB, read and dropped) → `202 Accepted` at once, then passed on with no
  message.
- `GET /healthz` → `ok`.

## Test

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```
