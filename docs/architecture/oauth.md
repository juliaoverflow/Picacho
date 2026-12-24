# OAuth beyond the browser (`sync/oauth/`)

OAuth beyond the browser (`sync/oauth/`): `jose.rs` signs JWTs with OpenSSL (ES256, RS256, and Ed25519 and Ed448 by their RFC 9864 names, never `EdDSA`; `takes` matches a server's list exactly);
`dpop.rs` is RFC 9449 (`DpopKey`, proofs, nonces by origin, `authorize`/`send` for JMAP's `Session` and `dav::Client`;
keys in `Secret::dpop_key` and `DavTokens::dpop_key`); `assertion.rs` is RFC 7523 with RFC 10070's audience and type (`Credential::of` tells a client secret from a PEM key or a service account's JSON in `client_secret`;
`ClientKey` signs `token_request`'s client assertion for `TokenClient::issuer`, with `endpoint_audience` the exception for Entra and Okta; `ServiceAccount` and `authorize` sign Gmail's grant, `refresh` signing again);
`device.rs` is RFC 8628 (`offered`, `authorize` with a callback for the code). Pushed authorization requests (RFC 9126) are `oauth::authorization_url`, used by JMAP, single sign-on and `oauth/dav.rs`.
`sync/webfinger.rs` asks an address's domain for its organization's issuer (RFC 7033) while account setup's form is already up; `MailApp::offer_issuer` puts it there as a choice, and `sso_metadata` checks it like any other when signing in.
`jar.rs` is RFC 9101: where the client secret is a PEM key whose algorithm the metadata lists in `request_object_signing_alg_values_supported` (or `require_signed_request_object` is set), `authorization_url` sends the parameters as one request object the `ClientKey` signs, pushed or in the address beside `client_id`, `response_type` and `scope`.
`jmap_sign_in.rs` finds where a JMAP server signs in (`find`): the server itself (`jmap_metadata`), else the issuer its protected resource metadata names (RFC 9728, read with `dav::named_sign_in`), which `Secret::oauth_issuer` keeps for renewals and revocation (`kept`).
`token_exchange.rs` is RFC 8693: `dav::sign_in` asks `subjects` (`Backend::exchange_subjects`, organization accounts signed in with the same issuer) for tokens to exchange before opening the browser, where the metadata lists the grant;
the tokens name the account (`DavTokens::exchanged_from`), and `Backend::dav_access_token` exchanges again (`dav::renew_exchanged`) when there's no refresh token.
`mtls.rs` is RFC 8705: `authenticated` runs every request a client authenticates (`ask_token`, `revoke`) by assertion or by certificate, as `KeyMethods` (`Metadata::keys`) has the server take a PEM key; see below.
`step_up.rs` is RFC 9470: `refused` (or `refusal`) turns a resource server's challenge into the error to show and notes what it wants for the token's `Holder` (an account, or a DAV server's token endpoint), and `wanted` gives it to that holder's next authorization request;
`Backend::credentials` and `DavTokens::bind` say whose a token is (`used`), `signed_in` what its sign-in asked for, so a second refusal of the same kind ends there.
A new client that sends an account's token over HTTP calls `step_up::refused` on a 401.
`manage/oauth_sign_in.rs` (a child of `backend`) picks the way (`Backend::oauth_grant`: a service account, another device, else the browser, or another device on `oauth::NoBrowser`), and has `connect_on_device`, `reconnect_on_device` and `sign_in_device`;
`display/sign_in_ways.rs` draws the code (`device_note`) and the key file row (`signing_key_row`, `apply_signing_key`).
Tests: `oauth/rfc_tests.rs`, `oauth/jose_tests.rs`, `oauth/mtls_tests.rs`, `oauth/step_up_tests.rs`, `oauth/jar_exchange_tests.rs`, `oauth/device_tests.rs`, `oauth/jmap_sign_in_tests.rs`, `jmap/dpop_tests.rs`, `dav/dpop_tests.rs`, `dns_tests.rs`, against `oauth/test_server.rs` (`TlsServer` asks for a client certificate and notes what it was shown).

## Assertion, certificate or DPoP

An organization's key file may hold a certificate beside its key, and a server's metadata lists every method it has, not the one Picacho was registered with.

- `private_key_jwt` comes first where it's listed, or where the metadata says nothing. Every key file worked that way before, Entra lists both, and tokens got so can be used over IMAP, POP3 and SMTP.
- The certificate (`tls_client_auth`, `self_signed_tls_client_auth`) is used where it's the only one of the two listed, where the server doesn't list an Ed25519 or Ed448 key's algorithm, or once the server answers an assertion with `invalid_client` (`unauthorized_client` from Keycloak). A server refuses the client before it spends a code, so the same request can be made again.
- What worked is remembered in memory, by issuer, client and certificate; it goes first until the server refuses it, and after a restart the first request finds out again. Where neither works, the assertion's refusal is the one shown.
- A certificate isn't shown just to have tokens bound while an assertion authenticates (RFC 8705 §4 allows it): Entra's aliases would then get an assertion with an audience it doesn't document.
- DPoP isn't chosen against the certificate. A proof is sent wherever it was before, and the answer says what the token is bound to: `token_type` for DPoP, the token's own `cnf` (`x5t#S256`) for the certificate, or, for a token that can't be read, `tls_client_certificate_bound_access_tokens`. A token bound to both goes with both.
- A token bound to another certificate than the one shown is refused: someone is ending the TLS connection in between.

`Secret::certificate_bound` and `DavTokens::certificate_bound` keep that. `Backend::token_tls` shows the certificate to an account's Exchange (EWS, ActiveSync) or JMAP server, and `dav::Client::with_token` to a CalDAV or CardDAV server whose token was exchanged (`mtls::remember`, `certificate_for`).
It takes the place of the account's own client certificate (`client_tls`) there, as a connection shows one.
Autodiscover asks servers it only guesses at, so it isn't shown the certificate.

Left out: IMAP, POP3, SMTP and ManageSieve, since RFC 8705 binds tokens for HTTP alone; a certificate made for a public client (§4), for which there is DPoP; and registering one (§2.1.2, §3.4).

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
`display/device_codes.rs` (a child of `impersonation`) does so once per message, in the background, and draws the banner. Nothing is stored.
A QR code leading to such a page is enough without a written code, which is often drawn in the picture; one holding only a code counts where the message names a page.
`manage/qr.rs` reads them from the pictures the message shows (`cid:` and `data:`) and, where its source is here unencrypted, the attached ones (`Backend::attached_pictures`), at most `MAX_PICTURES` of each and within `PICTURE_LIMITS`.
Nothing is fetched or decrypted for it: codes in remote pictures, SVG, PDFs or drawn with text aren't seen.
