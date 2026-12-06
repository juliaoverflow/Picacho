# src/manage

`Backend` (per-account operations, provider dispatch in `backend.rs`), `Store` (SQLite/SQLCipher), domain types (`model.rs`).

- Provider operations live in `jmap.rs`, `gmail.rs`, `graph.rs`, `ews.rs` and `proton.rs`. `Backend::with_imap` refuses API accounts.
- Schema changes go in `store.rs`/`store_*.rs`. Existing profiles must open without manual migration. Metadata is JSON in `messages.data`, bodies in `message_bodies`, sources in `message_sources`. List preferences are stored a row per item in `records`.
- Credentials never go in SQLite: use `store::secret_entry`.
- Decrypted plaintext (Pinal, OpenPGP, S/MIME) and zero-access summaries and digests stay in memory, never in the cache.
- Every send path goes through `Backend::enforce_rules`. Raw sends (redirects, invitation answers, receipts) call `refuse_cleartext`.
- Changes in `calendar.rs`/`contacts.rs` route to the owning source first (`route_event`, `route_card`, `pim_sources::within`).
- Tests: `Store::open_with_keys` with `vault::MemoryKeys`, never the real keychain. Security keys: `fido_secret::testing::SoftKey`. Large suites go in sibling `*_tests.rs` files via `#[path]`.
