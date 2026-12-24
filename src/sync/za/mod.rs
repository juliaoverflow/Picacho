//! Pinal Mail's zero-access storage (Pinal's Zero-Access Storage and
//! Access Spec; `docs/ZERO-ACCESS.md`): mail, calendars and contacts that
//! Picacho Server keeps sealed to the account's mail service key, whose
//! private half only Pinal Accounts (wrapped by the person's root key) and
//! the devices it was granted to hold.
//!
//! - `crypto`: the formats (HPKE, `wrap`, encrypted files, sealed messages
//!   and calendar objects), byte for byte as the server's.
//! - `grant`: the key grant made while signing in (`zk_pub`), checked
//!   against Pinal's identity key.
//! - `index`: the sealed index of each message, opened into a row here, or
//!   made for a message sealed here.
//! - `api`: Pinal Mail's ciphertext REST routes (`/v1/mail/za`,
//!   `/v1/dav/za`), which Private mode reads and writes instead of IMAP,
//!   SMTP, CalDAV and CardDAV.
//! - `events`: what changed, as the server announces it (an event stream,
//!   and Web Push subscriptions).
//! - `share`: calendars and address books shared between zero-access
//!   accounts, published busy times, and sealed names.
pub mod api;
pub mod crypto;
pub mod events;
pub mod grant;
pub mod index;
pub mod share;
pub(crate) mod summary;
