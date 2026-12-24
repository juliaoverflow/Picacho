//! Sync: provider discovery, authentication, and incoming/outgoing protocols.
//! Protocol helpers never depend on Display and never mutate the message database.
/// A message's text read apart from its attachments (Gmail's API, Graph, EWS).
/// The system Picacho was built for, as its user agent names it.
#[cfg(target_os = "linux")]
macro_rules! os_name {
    () => {
        "Linux"
    };
}
#[cfg(target_os = "macos")]
macro_rules! os_name {
    () => {
        "macOS"
    };
}
#[cfg(target_os = "windows")]
macro_rules! os_name {
    () => {
        "Windows"
    };
}
#[cfg(target_os = "android")]
macro_rules! os_name {
    () => {
        "Android"
    };
}
#[cfg(target_os = "ios")]
macro_rules! os_name {
    () => {
        "iOS"
    };
}
#[cfg(target_os = "freebsd")]
macro_rules! os_name {
    () => {
        "FreeBSD"
    };
}
#[cfg(target_os = "openbsd")]
macro_rules! os_name {
    () => {
        "OpenBSD"
    };
}
#[cfg(target_os = "netbsd")]
macro_rules! os_name {
    () => {
        "NetBSD"
    };
}
#[cfg(target_os = "dragonfly")]
macro_rules! os_name {
    () => {
        "DragonFly"
    };
}
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows",
    target_os = "android",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
)))]
macro_rules! os_name {
    () => {
        "Unknown"
    };
}
/// The system's name in `USER_AGENT`.
#[cfg(test)]
pub(crate) const OS_NAME: &str = os_name!();
/// What Picacho calls itself to the servers its accounts and services use:
/// `Picacho/<version> (<system>)`, a product and a comment (RFC 9110
/// §10.1.5), nothing of the person.
pub(crate) const USER_AGENT: &str =
    concat!("Picacho/", env!("CARGO_PKG_VERSION"), " (", os_name!(), ")");
/// What Picacho calls itself to hosts strangers chose (images and links in
/// mail, senders' domains, others' keys and certificates): the name alone,
/// so a sender's server learns neither the version nor the system of
/// whoever opened their mail.
pub(crate) const PUBLIC_USER_AGENT: &str = "Picacho";

pub(crate) mod apart;
/// Values builds take from `.env`, set in Settings → Developer → Config.
pub mod app_config;
/// Feedback reports (ARF, RFC 5965): spam, fraud and authentication
/// failure reports from mailbox providers' feedback loops.
pub(crate) mod arf;
#[cfg_attr(target_family = "wasm", path = "../web/stubs/auth.rs")]
pub mod auth;
pub(crate) mod avatars;

/// The Tokio runtime Picacho's own asynchronous protocol code shares (DNS
/// checks, Proton): one pair of workers, not a pair per protocol, each
/// with its thread, stack and allocator arena. `None` only if it couldn't
/// be started. Its futures are driven by callers' `block_on`, or spawned.
pub(crate) fn shared_runtime() -> Option<&'static tokio::runtime::Runtime> {
    static RUNTIME: std::sync::OnceLock<Option<tokio::runtime::Runtime>> =
        std::sync::OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .thread_name("picacho-net")
                .enable_all()
                .build()
                .ok()
        })
        .as_ref()
}
#[cfg_attr(target_family = "wasm", path = "../web/stubs/bimi.rs")]
pub(crate) mod bimi;
pub(crate) mod booking;
pub(crate) mod caa;
pub mod caldav;
pub mod carddav;
/// USB smart card readers (CCID), for security keys plugged into a phone.
pub(crate) mod ccid;
pub mod cfbl;
pub(crate) mod client_tls;
/// CTAP2 over NFC, for security keys held to a phone.
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub(crate) mod ctap_nfc;
/// DANE (RFC 6698, 7671, 7672): a server's TLSA records, validated with
/// DNSSEC, matched against the certificates it shows.
pub(crate) mod dane;
pub mod dav;
pub mod dav_server;
pub mod discover;
pub(crate) mod dkim_reports;
pub(crate) mod dmarc_report;
/// Name lookups: the system's, or DNS over HTTPS (RFC 8484) or TLS (RFC 7858).
pub mod dns;
/// DNS blocklists (RFC 5782), asked by Sync Diagnostics' checks.
pub(crate) mod dnsbl;
pub(crate) mod domain_audit;
pub(crate) mod dsn;
pub(crate) mod event_stream;
pub(crate) mod ews;
pub(crate) mod feed;
#[cfg_attr(target_family = "wasm", path = "../web/stubs/fido.rs")]
pub(crate) mod fido;
/// Security keys' hmac-secret, for unlocking the app lock and the database.
pub(crate) mod fido_secret;
pub mod forwarding;
pub(crate) mod gmail;
pub(crate) mod google;
pub(crate) mod graph;
pub(crate) mod gss;
/// What connections learn of servers (TLS handshakes, capabilities), for
/// Settings → Developer → Sync Diagnostics.
pub mod health;
pub mod ical;
mod imap;
pub(crate) mod imap_alerts;
pub(crate) mod imap_context;
mod imap_ext;
mod imap_extra;
mod imap_objectid;
pub(crate) mod imap_session;
pub mod jcal;
pub(crate) mod jmap;
pub(crate) mod jscal;
pub mod keys;
pub mod ldap;
pub(crate) mod masked_email;
pub mod mime;
/// A language model server of the person's own (Ollama, llama.cpp, LM
/// Studio), on this computer or their network.
pub mod model_server;
pub mod models;
pub mod msg;
pub(crate) mod mta_sts;
pub mod oauth;
mod pacc;
/// PC/SC, for OpenPGP cards.
pub(crate) mod pcsc;
/// Security keys plugged into or held to a phone or tablet.
pub(crate) mod phone_cards;
mod pop;
pub(crate) mod precis;
/// Problem details for HTTP APIs (RFC 9457): how servers explain refusals.
pub(crate) mod problem;
#[cfg_attr(target_family = "wasm", path = "../web/stubs/proton.rs")]
pub(crate) mod proton;
#[cfg_attr(target_family = "wasm", path = "../web/stubs/proton_push.rs")]
pub(crate) mod proton_push;
/// The proxy connections go through (Settings → Network).
pub mod proxy;
pub(crate) mod public_net;
/// A self-hosted push relay: endpoints mail servers push to, passed on to
/// the device through APNs, its UnifiedPush distributor or FCM.
pub(crate) mod push_relay;
/// Picacho's own FCM connection to a self-hosted push relay's Firebase
/// project, where no other push service reaches the device.
#[cfg(not(target_os = "ios"))]
pub(crate) mod relay_fcm;
pub(crate) mod rest;
pub(crate) mod retry;
pub(crate) mod sasl;
pub(crate) mod sieve;
mod sieve_args;
mod sieve_convert;
mod sieve_delivery;
mod sieve_environment;
mod sieve_ihave;
pub(crate) mod sieve_lists;
mod sieve_needs;
pub(crate) mod sieve_notify;
pub(crate) mod sieve_parse;
pub(crate) mod sieve_snooze;
pub(crate) mod site_icon;
pub(crate) mod smtp;
pub(crate) mod stream;
pub(crate) mod tasks;
pub(crate) mod tls_rpt;
pub(crate) mod transport;
/// Certificate authorities and server exceptions trusted beyond the
/// system's (Settings → Network → Certificates).
pub mod trust;
/// Tuta Mail through Tuta's own API.
pub(crate) mod tuta;
pub(crate) mod tzdist;
/// An organization's OpenID Connect issuer, asked of an address's domain.
pub(crate) mod webfinger;
pub(crate) mod webpush;
pub(crate) mod websocket;
pub(crate) mod wire;
/// Pinal Mail's zero-access storage: sealed mail, calendars and contacts.
pub(crate) mod za;
