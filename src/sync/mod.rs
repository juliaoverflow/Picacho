//! Sync: provider discovery, authentication, and incoming/outgoing protocols.
//! Protocol helpers never depend on Display and never mutate the message database.
pub mod auth;
pub(crate) mod bimi;
pub mod caldav;
pub mod carddav;
/// CTAP2 over NFC, for security keys held to a phone.
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub(crate) mod ctap_nfc;
pub mod dav;
pub mod discover;
pub(crate) mod dsn;
pub(crate) mod ews;
pub(crate) mod feed;
pub(crate) mod fido;
pub mod forwarding;
pub(crate) mod gmail;
pub(crate) mod google;
pub(crate) mod graph;
pub(crate) mod gss;
pub mod ical;
mod imap;
mod imap_ext;
mod imap_extra;
pub mod jcal;
pub(crate) mod jmap;
pub(crate) mod jscal;
pub mod keys;
pub mod ldap;
pub(crate) mod masked_email;
pub mod mime;
pub mod models;
pub mod msg;
pub(crate) mod mta_sts;
pub mod oauth;
/// PC/SC, for OpenPGP cards.
pub(crate) mod pcsc;
mod pop;
pub(crate) mod proton;
pub(crate) mod proton_push;
/// The proxy connections go through (Settings → Network).
pub mod proxy;
pub(crate) mod public_net;
pub(crate) mod rest;
pub(crate) mod retry;
pub(crate) mod sasl;
pub(crate) mod sieve;
pub(crate) mod sieve_parse;
pub(crate) mod smtp;
pub(crate) mod stream;
pub(crate) mod tasks;
pub(crate) mod tls_rpt;
pub(crate) mod transport;
/// Certificate authorities and server exceptions trusted beyond the
/// system's (Settings → Network → Certificates).
pub mod trust;
pub(crate) mod tzdist;
pub(crate) mod webpush;
pub(crate) mod websocket;
pub(crate) mod wire;
