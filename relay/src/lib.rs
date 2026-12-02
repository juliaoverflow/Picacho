//! Picacho's push relay: push endpoints for iPhones and iPads, which can't
//! keep a connection to a push service of their own choosing as Android's
//! UnifiedPush distributors do. A push sender (a JMAP server, RFC 8620
//! §7.2, with Web Push, RFC 8030; or Microsoft Graph's change
//! notifications) posts to the endpoint; the relay passes it on to the
//! device through APNs, where Picacho's Notification Service Extension
//! decrypts it, checks the account and announces the mail.
//!
//! See relay/README.md for running it and docs/PUSH.md for the whole path.
pub mod apns;
pub mod config;
pub mod limit;
pub mod seal;
pub mod server;
pub mod vapid;
pub mod webpush;
