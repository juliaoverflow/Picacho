# src/sync

Protocols and providers. No database or UI access. Domain types come from `manage::model`.

- Never call `TcpStream::connect`, `TlsConnector::connect` or `reqwest::blocking::Client::builder()`. Use `proxy::connect`/`connect_for` for TCP, `trust::connect` for TLS, `trust::http_client(tls)` for an account's servers, and `http_client_public` for others.
- Requests to addresses strangers chose (images, unsubscribe, key lookups) must refuse the local network (`public_net.rs`).
- Bound everything a server sends (sizes, counts, depth, time) with named, documented `MAX_*` constants.
- Test trust roots exist only under `#[cfg(test)]`. Never add a verification bypass.
- Tests run production code against loopback fakes (`gmail/tests.rs`, `graph/tests.rs`, `ews/tests.rs`, `ldap/tests.rs`).
- Behaviour contracts are in `docs/SYNCHRONIZATION.md`. Update it when protocol behaviour changes.
