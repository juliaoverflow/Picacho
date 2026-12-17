//! Picacho's push relay: push endpoints for devices that can't take a
//! mail server's pushes themselves. A push sender (a JMAP server, RFC 8620
//! §7.2, with Web Push, RFC 8030; Microsoft Graph's change notifications;
//! or Gmail, through a Cloud Pub/Sub topic) posts to the relay, which
//! passes it on to the device the way it registered: Apple's push service
//! (iPhone and iPad), the device's own Web Push subscription (a UnifiedPush
//! distributor on Android or Linux), or Firebase Cloud Messaging (Android,
//! and Picacho's own FCM connection on desktops). Picacho then checks the
//! account and announces the mail. For Proton, whose pushes go only to FCM
//! tokens of its own project, the relay holds an FCM connection for the
//! device and passes on what Proton sends it, still encrypted to the
//! device's key. For Tuta, which pushes to its own apps only, the relay
//! follows the account's notification stream (SSE) with the push
//! identifier the device registered, and tells the device to check the
//! account. Every one of these is off until the relay is configured for it.
//!
//! The relay is for self-hosting: Pinal doesn't run one. See
//! relay/README.md for running it and docs/PUSH.md for the whole path.
/// The system the relay was built for, as its user agent names it.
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
pub const OS_NAME: &str = os_name!();
/// Where to read about the relay, for those running the services it
/// sends to.
pub const PROJECT_URL: &str = "https://github.com/pinaltech/Picacho";
/// What the relay calls itself to every service it sends to (APNs, FCM,
/// Web Push endpoints, Tuta): `PicachoRelay/<version> (<system>; +<url>)`,
/// a product and a comment (RFC 9110 §10.1.5), the address saying where
/// to find out what it is.
pub const USER_AGENT: &str = concat!(
    "PicachoRelay/",
    env!("CARGO_PKG_VERSION"),
    " (",
    os_name!(),
    "; +https://github.com/pinaltech/Picacho)"
);

pub mod apns;
pub mod config;
pub mod deliver;
pub mod fcm;
pub mod gmail;
pub mod kept;
pub mod limit;
pub mod mcs;
pub mod proton;
pub mod seal;
pub mod server;
pub mod tuta;
pub mod vapid;
pub mod webpush;
pub mod webpush_out;

/// The TLS provider every connection uses: rustls's aws-lc-rs one, which
/// offers the post-quantum X25519MLKEM768 key exchange first.
pub fn tls_provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::aws_lc_rs::default_provider()
}

#[cfg(test)]
mod tests {
    /// `PicachoRelay/<version> (<system>; +<url>)`, the system as built
    /// for.
    #[test]
    fn the_user_agent_names_the_relay_its_system_and_version() {
        assert_eq!(
            super::USER_AGENT,
            format!(
                "PicachoRelay/{} ({}; +{})",
                env!("CARGO_PKG_VERSION"),
                super::OS_NAME,
                super::PROJECT_URL
            )
        );
        #[cfg(target_os = "linux")]
        assert_eq!(super::OS_NAME, "Linux");
    }
}
