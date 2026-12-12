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
