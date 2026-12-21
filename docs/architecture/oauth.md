# OAuth beyond the browser (`sync/oauth/`)

OAuth beyond the browser (`sync/oauth/`): `jose.rs` signs JWTs with OpenSSL (ES256, RS256);
`dpop.rs` is RFC 9449 (`DpopKey`, proofs, nonces by origin, `authorize`/`send` for JMAP's `Session` and `dav::Client`;
keys in `Secret::dpop_key` and `DavTokens::dpop_key`); `assertion.rs` is RFC 7523 (`Credential::of` tells a client secret from a PEM key or a service account's JSON in `client_secret`;
`ClientKey` signs `token_request`'s client assertion; `ServiceAccount` and `authorize` sign Gmail's grant, `refresh` signing again);
`device.rs` is RFC 8628 (`offered`, `authorize` with a callback for the code). Pushed authorization requests (RFC 9126) are `oauth::authorization_url`, used by JMAP, single sign-on and `oauth/dav.rs`.
`jar.rs` is RFC 9101: where the client secret is a PEM key whose algorithm the metadata lists in `request_object_signing_alg_values_supported` (or `require_signed_request_object` is set), `authorization_url` sends the parameters as one request object the `ClientKey` signs, pushed or in the address beside `client_id`, `response_type` and `scope`.
`token_exchange.rs` is RFC 8693: `dav::sign_in` asks `subjects` (`Backend::exchange_subjects`, organization accounts signed in with the same issuer) for tokens to exchange before opening the browser, where the metadata lists the grant;
the tokens name the account (`DavTokens::exchanged_from`), and `Backend::dav_access_token` exchanges again (`dav::renew_exchanged`) when there's no refresh token.
`manage/oauth_sign_in.rs` (a child of `backend`) picks the way (`Backend::oauth_grant`: a service account, another device, else the browser, or another device on `oauth::NoBrowser`), and has `connect_on_device`, `reconnect_on_device` and `sign_in_device`;
`display/sign_in_ways.rs` draws the code (`device_note`) and the key file row (`signing_key_row`, `apply_signing_key`).
Tests: `oauth/rfc_tests.rs`, `oauth/jar_exchange_tests.rs`, `oauth/device_tests.rs`, `jmap/dpop_tests.rs`, `dav/dpop_tests.rs`, `dns_tests.rs`, against `oauth/test_server.rs`.
