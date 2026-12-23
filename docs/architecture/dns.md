# Name lookups (Settings → Network → Encrypted DNS)

Name lookups (Settings → Network → Encrypted DNS): `sync/dns.rs` keeps the `dns_over_https` preference (`Choice`: a service, `Doh`, off, Cloudflare, Google, Quad9 or custom, and `Over`, HTTPS or TLS;
a custom service is an `https://` address over HTTPS, `Doh::endpoint`, and a name and port over TLS, `Doh::tls_endpoint`;
a choice saved before TLS reads back as over HTTPS;
loaded by `proxy::load`, saved by `dns::save` from `display/network.rs`'s `doh_group`) and does every lookup Picacho makes itself: `dns::lookup_each` for `proxy::connect`'s direct connections (AAAA and A apart when encrypted), `dns::lookup` for SOCKS5's local lookups, `dns::Resolver` for every web client (`proxy::http_client_for`), `public_net::PublicOnly` and mail images' resolver, and `dns::config` for `auth.rs`'s resolvers (mail-auth's checker, `validating`, `unvalidated`), which are built again when `dns::generation` changes.
Over HTTPS it's hickory's DoH (`https-ring`, Mozilla's roots through `webpki-roots`) on `shared_runtime`;
over TLS it's hickory's DoT on port 853 by default (RFC 7858), the certificate checked against the service's name (RFC 8310's strict profile).
Local names (`stays_local`) still go to the system, and nothing falls back to it.
`dns::Resolver` also reads a name's HTTPS records (RFC 9460, `sync/dns_svcb.rs`, through `record_resolver`, the system's configuration when encrypted DNS is off): AliasMode followed up to 8 times, ServiceMode endpoints by priority, their addresses (else their hints) before the name's own.
Records that move the port, offer neither HTTP/2 nor HTTP/1.1, or make an unknown key mandatory are passed over.
Where the TLS library has Encrypted ClientHello, `trust/ech.rs` asks first (`svcb::ways`, by the address's port), and the resolvers of web clients (`dns::Resolver`, `public_net::PublicOnly`, mail images') give the addresses it planned (`trust::ech::planned`); see [certificate trust](certificate-trust.md).
