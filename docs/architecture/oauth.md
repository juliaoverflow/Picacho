# OAuth beyond the browser (`sync/oauth/`)

OAuth beyond the browser (`sync/oauth/`): `jose.rs` signs JWTs with OpenSSL (ES256, RS256);
`dpop.rs` is RFC 9449 (`DpopKey`, proofs, nonces by origin, `authorize`/`send` for JMAP's `Session` and `dav::Client`;
keys in `Secret::dpop_key` and `DavTokens::dpop_key`); `assertion.rs` is RFC 7523 with RFC 10070's audience and type (`Credential::of` tells a client secret from a PEM key or a service account's JSON in `client_secret`;
`ClientKey` signs `token_request`'s client assertion for `TokenClient::issuer`, with `endpoint_audience` the exception for Entra and Okta; `ServiceAccount` and `authorize` sign Gmail's grant, `refresh` signing again);
`device.rs` is RFC 8628 (`offered`, `authorize` with a callback for the code). Pushed authorization requests (RFC 9126) are `oauth::authorization_url`, used by JMAP, single sign-on and `oauth/dav.rs`.
`jar.rs` is RFC 9101: where the client secret is a PEM key whose algorithm the metadata lists in `request_object_signing_alg_values_supported` (or `require_signed_request_object` is set), `authorization_url` sends the parameters as one request object the `ClientKey` signs, pushed or in the address beside `client_id`, `response_type` and `scope`.
`token_exchange.rs` is RFC 8693: `dav::sign_in` asks `subjects` (`Backend::exchange_subjects`, organization accounts signed in with the same issuer) for tokens to exchange before opening the browser, where the metadata lists the grant;
the tokens name the account (`DavTokens::exchanged_from`), and `Backend::dav_access_token` exchanges again (`dav::renew_exchanged`) when there's no refresh token.
`step_up.rs` is RFC 9470: `refused` (or `refusal`) turns a resource server's challenge into the error to show and notes what it wants for the token's `Holder` (an account, or a DAV server's token endpoint), and `wanted` gives it to that holder's next authorization request;
`Backend::credentials` and `DavTokens::bind` say whose a token is (`used`), `signed_in` what its sign-in asked for, so a second refusal of the same kind ends there.
A new client that sends an account's token over HTTP calls `step_up::refused` on a 401.
`manage/oauth_sign_in.rs` (a child of `backend`) picks the way (`Backend::oauth_grant`: a service account, another device, else the browser, or another device on `oauth::NoBrowser`), and has `connect_on_device`, `reconnect_on_device` and `sign_in_device`;
`display/sign_in_ways.rs` draws the code (`device_note`) and the key file row (`signing_key_row`, `apply_signing_key`).
Tests: `oauth/rfc_tests.rs`, `oauth/step_up_tests.rs`, `oauth/jar_exchange_tests.rs`, `oauth/device_tests.rs`, `jmap/dpop_tests.rs`, `dav/dpop_tests.rs`, `dns_tests.rs`, against `oauth/test_server.rs`.

## Cross-device sign-in and RFC 10027

RFC 10027 §2 asks for a risk assessment before a cross-device flow is offered.

- Picacho's only one of its own is the device grant (`device.rs`). In the RFC's terms Picacho is the consumption device: it shows the code, and the person approves on another.
- The attack is someone else showing a person a code from a client the attacker runs. Picacho can't stop that with anything it does as an honest client; the authorization server can (§6.1.2 to §6.1.11).
- What's at stake is a mailbox, which §6.2.1.5 counts as something to avoid this grant for. It's kept for computers without a browser: CIBA isn't built, and a provider's FIDO cross-device sign-in needs its page in a browser.
- So the browser comes first; the code is taken only where the person chose it or no browser opens (`Backend::oauth_grant`).
- §5 and §6.2.1.5 advise against this grant on one device. **Open here** (`device_note`) is kept all the same, for whoever finds a browser on this computer after all: the code is Picacho's own, shown to the person who asked for it.
- Codes are dropped when they expire, at most after 30 minutes. Tokens are bound with DPoP where the server takes it for JMAP; IMAP and SMTP can't.
- Proximity (§6.1.1) isn't something RFC 8628 gives a client a way to prove.
- Passkeys on a phone for Proton and Tuta (`sync/fido.rs`) are FIDO's cross-device authentication, which §6.2.3 recommends. Tuta's **Approve on another device** is Tuta's own; Picacho starts it only when asked.

Mail that carries someone else's device code (§6.1.5, content filtering) gets a warning above it.
`manage/device_codes.rs` looks for both a sign-in page's address (`PAGES`, `HOSTED_PAGES`, or any with a `user_code` in it; also inside a mail filter's link) and something shaped like a code, in the subject, text and HTML;
`display/device_codes.rs` (a child of `impersonation`) does so once per message, in the background, and draws the banner. Nothing is stored. Codes in pictures, such as QR codes, aren't read.
