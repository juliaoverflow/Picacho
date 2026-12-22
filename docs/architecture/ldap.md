# LDAP directories (contacts only)

LDAP directories (contacts only): `sync/ldap.rs` speaks LDAPv3 itself over `imap::tcp`'s bounded, proxied connection (`proxy::Service::Ldap`).
It handles simple bind and SASL GSSAPI (Kerberos through `sync/sasl.rs` and `sync/gss.rs`, its context bound to the TLS channel as `tls-server-end-point:`), StartTLS or implicit TLS (plain only to loopback), paged searches (RFC 2696), and `discover`, which finds a host-less address's servers from `_ldap._tcp` SRV records within the domain.
`manage/ldap_contacts.rs` also answers the composer's lookups as recipients are typed (`directory_suggestions`: cached briefly, one at a time, a lookup overtaken by newer typing skipped).
`sync/ldap/ber.rs` is a bounded BER reader and writer, `filter.rs` RFC 4515 filters with escaping of typed text, and `url.rs` RFC 4516 URLs.
`sync/ldap/features.rs` reads what the server offers from its root DSE after signing in.
`sync/ldap/sort.rs` (RFC 2891) asks for people by name where a limit cuts the results, and remembers in memory which servers can't sort, so they're asked without it.
`sync/ldap/whoami.rs` (RFC 4532) asks who the server takes the sign-in for, kept as `Directory::identity`.
`sync/ldap/password.rs` (RFC 3062) changes the signed-in user's password; `manage/ldap_password.rs` saves the new one, for every contacts source with the same sign-in (`url::same_sign_in`), and `display/ldap_password.rs` is its form in Settings.
`sync/ldap/sync.rs` (`refresh`) reads the people kept: what changed since a cookie (RFC 4533) where the server offers it, else all of them a page at a time.
`sync/ldap/persist.rs` (`listen`) does the same and then hears each change as it's made; `manage/ldap_watch.rs` keeps such a connection for each directory on a desktop, started and stopped with the inbox watchers (`Backend::watch_directories`, `stop_all_watching`), and applies the changes.
Whatever reads and writes back a source's cards, server or password holds `Backend::kept_lock`, never over the network; `directory_lock` is held for a whole read.
The contracts are in `docs/SYNCHRONIZATION.md` ("LDAP directories").
A directory is a contacts source whose `carddav::Server::ldap` is set; `manage/ldap_contacts.rs` reads and searches it, and `manage/contacts.rs` keeps it read-only.
Where the last read left off is kept under `contacts_synced_ldap` (`ldap_contacts::STATE`), and an entry's UUID in its card's `etag`.
A fake directory in `sync/ldap/tests.rs` serves `manage/ldap_tests.rs`, over StartTLS and LDAPS too.
Its `Traits` say how it sorts, synchronizes, changes passwords and answers "Who am I?", failures included (`extension_tests.rs`, `sync_tests.rs`, `persist_tests.rs`, `manage/ldap_watch_tests.rs`).
`sync/ldap/live_tests.rs` runs the same code against a real server named by `PICACHO_LDAP_…` variables, listed at its top: `cargo test -q a_real_directory -- --ignored`.
