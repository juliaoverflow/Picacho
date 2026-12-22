# Name lookups (Settings → Network → Encrypted DNS)

Name lookups (Settings → Network → Encrypted DNS): `sync/dns.rs` keeps the `dns_over_https` preference (`Choice`: a service, `Doh`, off, the network's own, Cloudflare, Google, Quad9 or custom, and `Over`, HTTPS, TLS or QUIC;
a custom service is an `https://` address over HTTPS, `Doh::endpoint`, and a name and port over TLS or QUIC, `Doh::tls_endpoint` and `Doh::quic_endpoint`;
`Doh::offers` says which known services have QUIC, only Quad9;
a choice saved before TLS reads back as over HTTPS;
loaded by `proxy::load`, saved by `dns::save` from `display/network.rs`'s `doh_group`) and does every lookup Picacho makes itself: `dns::lookup_each` for `proxy::connect`'s direct connections (AAAA and A apart when encrypted), `dns::lookup` for SOCKS5's local lookups, `dns::Resolver` for every web client (`proxy::http_client_for`), `public_net::PublicOnly` and mail images' resolver, and `dns::config` for `auth.rs`'s resolvers (mail-auth's checker, `validating`, `unvalidated`), which are built again when `dns::generation` changes.
Over HTTPS it's hickory's DoH (`https-ring`, Mozilla's roots through `webpki-roots`) on `shared_runtime`;
over TLS it's hickory's DoT on port 853 by default (RFC 7858), the certificate checked against the service's name (RFC 8310's strict profile);
over QUIC it's hickory's DoQ (`quic-ring`, RFC 9250) on UDP port 853 by default, checked the same way.
Every resolver but mail-auth's comes from `dns::build`.
Picacho-Patches' `hickory-net` pads queries over QUIC, mail-auth's as well, and gives DNS over HTTPS requests to an IPv6 address or another port their right URI.
Local names (`stays_local`) still go to the system, and nothing falls back to it but `Doh::Network`.

`Doh::Network` is the network's own resolver, encrypted where it can be (RFC 9462, `sync/dns_ddr.rs`).
`Keeper` holds what discovery found (`Standing`: the verified servers, or `Now`'s reason there are none) and does it again when the network, the records' time or a failure asks for it.
`Network::look` reads the system's resolvers, `designated` asks one and has its servers prove themselves all at once (`preferred` picks one).
A network is told from another by its resolvers, this computer's address and, on Linux, the router's hardware address (`sync/dns_gateway.rs`).
The certificate check is hickory's usual one, with the resolver's IP address given as the server's name.
The first lookup on a network waits for discovery, which `dns::load` and `dns::save` start ahead of it (`get_ready`); `dns::generation` moves when the outcome changes, so `auth.rs` builds its resolvers again.
Settings reads the outcome with `dns::network_now` and starts a look with `dns::check_network`.
Tests' servers (plain, TLS, HTTPS, QUIC) are in `sync/dns_testing.rs`, whose certificate authority `dns::build` trusts only in tests.

`dns::Resolver` also reads a name's HTTPS records (RFC 9460, `sync/dns_svcb.rs`, through `record_resolver`, the system's configuration when encrypted DNS is off): AliasMode followed up to 8 times, ServiceMode endpoints by priority, their addresses (else their hints) before the name's own.
Records that move the port, offer neither HTTP/2 nor HTTP/1.1, or make an unknown key mandatory are passed over.
`dns_ede.rs` (`dns::ede`) reads Extended DNS Errors (RFC 8914) for Sync Diagnostics: hickory drops a refused response's OPT record, so `reasons` asks once more through a resolver whose `ConnectionProvider` wraps hickory's own and notes option 15 of every response.
The text is a stranger's: one line, at most 200 characters, without control, direction or invisible characters. Nothing but diagnostics calls it, and no result depends on it (§6). Local names, addresses and routes that mustn't look names up here (Tor) aren't asked about.
Where the TLS library has Encrypted ClientHello, `trust/ech.rs` asks first (`svcb::ways`, by the address's port), and the resolvers of web clients (`dns::Resolver`, `public_net::PublicOnly`, mail images') give the addresses it planned (`trust::ech::planned`); see [certificate trust](certificate-trust.md).
