//! How a push reaches a device, whichever way it registered (`Target`):
//! Apple's push service (`apns`), the device's own Web Push subscription,
//! such as a UnifiedPush distributor's (`webpush_out`), or Firebase Cloud
//! Messaging (`fcm`). The relay is configured with any of them; an app may
//! register only for those it is (`Deliver::serves`).
//!
//! What reaches the device is the same everywhere: the app's name for the
//! registration (`i`) and the sender's message as it came (`b`, still
//! encrypted to the device: the relay can't read it), or a flag (`x`) where
//! the message was too large to carry, so the app checks the account
//! without it. Graph's and Gmail's pushes carry no message.
use crate::apns::{self, Apns, Notification, Sender as _};
use crate::fcm::Fcm;
use crate::seal::{Target, Transport};
use crate::webpush_out::WebPushOut;
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use std::future::Future;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What became of a push.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Accepted; the service's id for it (where it gave one).
    Delivered(String),
    /// The device no longer takes pushes from the app (it was uninstalled,
    /// its token or subscription ended, or the relay no longer delivers
    /// that way).
    Gone,
    /// Too many pushes to the device; try again after this long.
    Throttled(Duration),
    /// Refused or unreachable, for a reason that isn't the sender's (the
    /// relay's credentials, the service down).
    Unavailable(String),
}

/// One push on its way to a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub target: Target,
    /// For APNs, the app's bundle ID (the registration's topic, resolved).
    pub topic: Option<String>,
    /// The app's name for the registration.
    pub instance: String,
    /// The sender's message, encrypted to the device (empty for none).
    pub body: Vec<u8>,
    /// Delivered at once (rather than when the device sees fit).
    pub urgent: bool,
    /// How long it may wait for the device, in seconds (0: now or never).
    pub ttl: u32,
    /// A later push with the same name replaces this one while it waits.
    pub collapse: Option<String>,
}

/// Delivers pushes: the relay's outlets, or a fake in tests.
pub trait Deliver: Send + Sync + 'static {
    fn deliver(&self, delivery: Delivery) -> impl Future<Output = Outcome> + Send;
    /// Whether the relay delivers this way.
    fn serves(&self, transport: Transport) -> bool;
    /// The relay's own VAPID public key (base64url), with which it signs
    /// what it posts to devices' Web Push subscriptions: apps hand it to
    /// their distributor.
    fn vapid(&self) -> Option<String> {
        None
    }
}

/// The JSON a Web Push or FCM delivery carries, at most `most` bytes: the
/// message itself where it fits, else the flag that it didn't.
pub fn payload(instance: &str, body: &[u8], most: usize) -> Vec<u8> {
    let make = |body: Option<String>| {
        let mut picacho = serde_json::json!({ "v": 1, "i": instance });
        match body {
            Some(b) if !b.is_empty() => picacho["b"] = b.into(),
            Some(_) => {}
            None => picacho["x"] = 1.into(),
        }
        serde_json::to_vec(&picacho).expect("JSON of strings and numbers")
    };
    let whole = make(Some(B64.encode(body)));
    if whole.len() <= most {
        whole
    } else {
        make(None)
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The ways the relay is configured to deliver.
#[derive(Default)]
pub struct Outlets {
    pub apns: Option<Apns>,
    pub webpush: Option<WebPushOut>,
    pub fcm: Option<Fcm>,
}

impl Deliver for Outlets {
    async fn deliver(&self, d: Delivery) -> Outcome {
        match &d.target {
            Target::Apns {
                device_token,
                sandbox,
                ..
            } => {
                let (Some(apns), Some(topic)) = (&self.apns, &d.topic) else {
                    return Outcome::Gone;
                };
                let notification = Notification {
                    device_token: device_token.iter().map(|b| format!("{b:02x}")).collect(),
                    topic: topic.clone(),
                    sandbox: *sandbox,
                    priority: if d.urgent { 10 } else { 5 },
                    expiration: if d.ttl == 0 {
                        0
                    } else {
                        now_unix() + u64::from(d.ttl)
                    },
                    collapse_id: d.collapse.clone(),
                    payload: apns::payload(&d.instance, &d.body),
                };
                apns.send(notification).await
            }
            Target::WebPush { .. } => match &self.webpush {
                Some(out) => out.send(&d).await,
                None => Outcome::Gone,
            },
            Target::Fcm { .. } => match &self.fcm {
                Some(fcm) => fcm.send(&d).await,
                None => Outcome::Gone,
            },
        }
    }

    fn serves(&self, transport: Transport) -> bool {
        match transport {
            Transport::Apns => self.apns.is_some(),
            Transport::WebPush => self.webpush.is_some(),
            Transport::Fcm => self.fcm.is_some(),
        }
    }

    fn vapid(&self) -> Option<String> {
        self.webpush.as_ref().map(WebPushOut::public_key)
    }
}

type Https = hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>;

/// An HTTPS client (HTTP/1.1 or HTTP/2, as the server offers) trusting
/// `roots`: for FCM and Google's sign-in.
pub fn https_client(
    roots: rustls::RootCertStore,
) -> Result<hyper_util::client::legacy::Client<Https, http_body_util::Full<bytes::Bytes>>, String> {
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = hyper_rustls::HttpsConnectorBuilder::new()
        .with_tls_config(tls)
        .https_only()
        .enable_all_versions()
        .build();
    Ok(
        hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
            .timer(hyper_util::rt::TokioTimer::new())
            .pool_timer(hyper_util::rt::TokioTimer::new())
            .pool_idle_timeout(Duration::from_secs(5 * 60))
            .build(connector),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payloads_carry_what_fits() {
        let v: serde_json::Value = serde_json::from_slice(&payload("i", &[1, 2], 100)).unwrap();
        assert_eq!(v["i"], "i");
        assert_eq!(v["b"], B64.encode([1, 2]));
        let v: serde_json::Value = serde_json::from_slice(&payload("i", &[1; 200], 100)).unwrap();
        assert_eq!(v["x"], 1);
        assert!(v.get("b").is_none());
        let v: serde_json::Value = serde_json::from_slice(&payload("i", &[], 100)).unwrap();
        assert!(v.get("b").is_none() && v.get("x").is_none());
    }
}
