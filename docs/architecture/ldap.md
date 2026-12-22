# LDAP directories (contacts only)

LDAP directories (contacts only): `sync/ldap.rs` speaks LDAPv3 itself over `imap::tcp`'s bounded, proxied connection (`proxy::Service::Ldap`).
It handles simple bind and SASL GSSAPI (Kerberos through `sync/sasl.rs` and `sync/gss.rs`, its context bound to the TLS channel as `tls-server-end-point:`), StartTLS or implicit TLS (plain only to loopback), paged searches (RFC 2696), and `discover`, which finds a host-less address's servers from `_ldap._tcp` SRV records within the domain.
`manage/ldap_contacts.rs` also answers the composer's lookups as recipients are typed (`directory_suggestions`: cached briefly, one at a time, a lookup overtaken by newer typing skipped).
`sync/ldap/ber.rs` is a bounded BER reader and writer, `filter.rs` RFC 4515 filters with escaping of typed text, and `url.rs` RFC 4516 URLs.
A directory is a contacts source whose `carddav::Server::ldap` is set; `manage/ldap_contacts.rs` reads and searches it, and `manage/contacts.rs` keeps it read-only.
A fake directory in `sync/ldap/tests.rs` serves `manage/ldap_tests.rs`, over StartTLS and LDAPS too.
