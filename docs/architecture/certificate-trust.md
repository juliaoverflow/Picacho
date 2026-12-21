# Certificate trust (Settings → Network → Certificates)

Certificate trust (Settings → Network → Certificates): `sync/trust/` keeps the authorities and server exceptions trusted beyond the system's in the `network_trust` preference (in the database, loaded with the store and before each background check;
certificates kept as DER, everything shown read from them). `trust::connector()` (which `Backend::tls_connector` returns) adds the authorities trusted for connections as roots, rebuilt when `trust::generation()` moves;
`proxy::http_client()` adds them to reqwest's own TLS, and `manage/smime.rs`'s store takes those trusted for S/MIME.
Plain TLS connections secure with `trust::connect(tls, host, port, upgrade, stream)` instead of `TlsConnector::connect`: for a server with an exception it handshakes without verification and compares the leaf's SHA-256 with the exception's before returning, and it notes certificate failures (`trust::recent`) for Settings.
A connection verified as usual is checked again for the server's name before anything is sent (`for_this_server`, RFC 9525): `CertInfo::matches_host` takes a name only from the certificate's DNS names (a whole leftmost `*` label standing for one label) and an address only from its IP addresses, never the common name, which some platforms' verifiers still accept.
Web clients for the account's own servers come from `trust::http_client(tls)` (others' servers: `http_client_public`;
their connectors are the web ones, offering HTTP/2 in ALPN: `Tls::with_web`, `web_connector`, `ClientCert::verified_web`, `unverified_web`, `web_alpn`, while raw TLS offers none): while exceptions exist, their connector doesn't verify and a tower connector layer (`trust/http.rs`) checks each new connection before reqwest uses it, requiring the exception's fingerprint, or, for other servers, the same certificate from a second, normally verified handshake (remembered for an hour).
`trust/probe.rs` examines a server (STARTTLS for IMAP, POP3, SMTP, ManageSieve, LDAP) with OpenSSL directly, unverified, to show its chain and problems.
The UI is `display/certificates.rs`, on the Network page.
