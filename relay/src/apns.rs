//! Apple Push Notification service: the relay's way to the device.
//!
//! Each push becomes an alert notification with `mutable-content`, so the
//! app's Notification Service Extension runs for it: the extension
//! decrypts the Web Push message carried in the payload (the relay can't),
//! checks the account and replaces the notification's text with what
//! arrived (or drops it, where nothing did). What the payload says on its
//! own (`loc-key`s the app's strings name) shows only if the extension
//! couldn't run.
//!
//! The relay signs in to APNs with a provider token: a JWT signed with the
//! team's APNs key (ES256), made again every 40 minutes (Apple wants it no
//! older than an hour, and refreshed no more often than every 20 minutes).
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// APNs takes payloads of up to 4 KiB.
pub const MAX_PAYLOAD: usize = 4096;
/// How long a provider token is used before a new one is made.
const TOKEN_LIFETIME: Duration = Duration::from_secs(40 * 60);
/// APNs refuses provider tokens updated more often than this
/// (TooManyProviderTokenUpdates).
const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(20 * 60);
/// How long a request to APNs may take.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
/// The most of an APNs answer read (its error is a small JSON object).
const MAX_ANSWER: usize = 4096;
/// What the app's strings name, for the text shown if its extension
/// couldn't run (packaging/ios/Localizable.xcstrings).
const TITLE_KEY: &str = "PICACHO_PUSH_TITLE";
const BODY_KEY: &str = "PICACHO_PUSH_BODY";

/// One notification for APNs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// The device token, in hexadecimal as APNs' path takes it.
    pub device_token: String,
    /// The app's bundle ID.
    pub topic: String,
    pub sandbox: bool,
    /// 10 delivers at once; 5 when the device sees fit.
    pub priority: u8,
    /// When APNs gives up on it (Unix seconds); 0 tries once.
    pub expiration: u64,
    /// A later notification with this id replaces this one.
    pub collapse_id: Option<String>,
    pub payload: Vec<u8>,
}

/// What APNs did with a notification (the relay's outcome for any
/// transport).
pub use crate::deliver::Outcome;

/// Sends notifications to APNs.
pub trait Sender: Send + Sync + 'static {
    fn send(&self, notification: Notification) -> impl Future<Output = Outcome> + Send;
}

/// The payload for a push to `instance` carrying the encrypted message
/// `body`. Bodies that would make the payload larger than APNs takes go
/// without it, flagged (`x`): the extension then checks the account
/// without reading the message.
pub fn payload(instance: &str, body: &[u8]) -> Vec<u8> {
    let make = |body: Option<String>| {
        let mut picacho = serde_json::json!({ "v": 1, "i": instance });
        match body {
            Some(b) if !b.is_empty() => picacho["b"] = b.into(),
            Some(_) => {}
            None => picacho["x"] = 1.into(),
        }
        serde_json::to_vec(&serde_json::json!({
            "aps": {
                "alert": { "title-loc-key": TITLE_KEY, "loc-key": BODY_KEY },
                "mutable-content": 1,
                "sound": "default",
            },
            "picacho": picacho,
        }))
        .expect("JSON of strings and numbers")
    };
    let whole = make(Some(B64.encode(body)));
    if whole.len() <= MAX_PAYLOAD {
        whole
    } else {
        make(None)
    }
}

/// The team's APNs signing key and its ids.
pub struct Credentials {
    pub key: SigningKey,
    pub key_id: String,
    pub team_id: String,
}

impl Credentials {
    /// From the `.p8` file Apple gives (PKCS #8, PEM).
    pub fn from_pem(pem: &str, key_id: &str, team_id: &str) -> Result<Self, String> {
        let key = SigningKey::from_pkcs8_pem(pem.trim())
            .map_err(|e| format!("the APNs key isn't a P-256 PKCS #8 key: {e}"))?;
        let plain = |s: &str| {
            !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_alphanumeric())
        };
        if !plain(key_id) || !plain(team_id) {
            return Err("APNS_KEY_ID and APNS_TEAM_ID must be Apple's ten-character ids".into());
        }
        Ok(Self {
            key,
            key_id: key_id.to_owned(),
            team_id: team_id.to_owned(),
        })
    }

    /// A provider token issued at `iat` (Unix seconds).
    fn token(&self, iat: u64) -> String {
        let header =
            B64.encode(serde_json::json!({ "alg": "ES256", "kid": self.key_id }).to_string());
        let claims = B64.encode(serde_json::json!({ "iss": self.team_id, "iat": iat }).to_string());
        let signed = format!("{header}.{claims}");
        let signature: Signature = self.key.sign(signed.as_bytes());
        format!("{signed}.{}", B64.encode(signature.to_bytes()))
    }
}

type Https = hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>;

/// APNs over HTTP/2, one pooled connection per environment.
pub struct Apns {
    credentials: Credentials,
    token: Mutex<Option<(Arc<str>, Instant)>>,
    client: hyper_util::client::legacy::Client<Https, Full<Bytes>>,
    /// APNs' hosts, replaceable for tests.
    production: String,
    sandbox: String,
}

impl Apns {
    pub fn new(credentials: Credentials, roots: rustls::RootCertStore) -> Result<Self, String> {
        let provider = Arc::new(crate::tls_provider());
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let connector = hyper_rustls::HttpsConnectorBuilder::new()
            .with_tls_config(tls)
            .https_only()
            .enable_http2()
            .build();
        let client =
            hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
                // HTTP/2's keepalive pings and the pool's idle timeout need
                // a timer: without one hyper panics at the first handshake.
                .timer(hyper_util::rt::TokioTimer::new())
                .pool_timer(hyper_util::rt::TokioTimer::new())
                .http2_only(true)
                .pool_idle_timeout(Duration::from_secs(30 * 60))
                // A connection that stopped answering is noticed and replaced,
                // idle ones too (APNs keeps connections open for long).
                .http2_keep_alive_interval(Duration::from_secs(60))
                .http2_keep_alive_timeout(Duration::from_secs(20))
                .http2_keep_alive_while_idle(true)
                .build(connector);
        Ok(Self {
            credentials,
            token: Mutex::new(None),
            client,
            production: "https://api.push.apple.com".into(),
            sandbox: "https://api.sandbox.push.apple.com".into(),
        })
    }

    /// The provider token, made again once it is old, or when APNs refused
    /// `failed` as expired and it is still the one kept and old enough to
    /// be replaced (Apple refuses updates more often than every 20
    /// minutes). Many pushes refused at once with the same token make one
    /// new token, not one each. `None`: `failed` can't be replaced yet.
    fn provider_token(&self, failed: Option<&Arc<str>>) -> Option<Arc<str>> {
        let mut kept = self.token.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((token, made)) = &*kept {
            match failed {
                None if made.elapsed() < TOKEN_LIFETIME => return Some(token.clone()),
                // Another push replaced it already.
                Some(failed) if !Arc::ptr_eq(failed, token) => return Some(token.clone()),
                Some(_) if made.elapsed() < MIN_REFRESH_INTERVAL => return None,
                _ => {}
            }
        }
        let iat = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let token: Arc<str> = self.credentials.token(iat).into();
        *kept = Some((token.clone(), Instant::now()));
        Some(token)
    }

    async fn send_once(
        &self,
        n: &Notification,
        token: &str,
    ) -> Result<(u16, String, String), String> {
        let host = if n.sandbox {
            &self.sandbox
        } else {
            &self.production
        };
        let mut request = hyper::Request::post(format!("{host}/3/device/{}", n.device_token))
            .header("user-agent", crate::USER_AGENT)
            .header("authorization", format!("bearer {token}"))
            .header("apns-topic", &n.topic)
            .header("apns-push-type", "alert")
            .header("apns-priority", n.priority.to_string())
            .header("apns-expiration", n.expiration.to_string())
            .header("content-type", "application/json");
        if let Some(id) = &n.collapse_id {
            request = request.header("apns-collapse-id", id);
        }
        let request = request
            .body(Full::new(Bytes::from(n.payload.clone())))
            .map_err(|e| e.to_string())?;
        let response = tokio::time::timeout(REQUEST_TIMEOUT, self.client.request(request))
            .await
            .map_err(|_| "APNs didn't answer in time".to_owned())?
            .map_err(|e| format!("couldn't reach APNs: {e}"))?;
        let status = response.status().as_u16();
        let id = response
            .headers()
            .get("apns-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let body = tokio::time::timeout(
            REQUEST_TIMEOUT,
            Limited::new(response.into_body(), MAX_ANSWER).collect(),
        )
        .await
        .ok()
        .and_then(Result::ok)
        .map(|b| b.to_bytes())
        .unwrap_or_default();
        let reason = serde_json::from_slice::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v["reason"].as_str().map(str::to_owned))
            .unwrap_or_default();
        Ok((status, id, reason))
    }
}

/// What APNs' status and reason mean for the push sender.
pub fn outcome(status: u16, id: String, reason: &str) -> Outcome {
    match (status, reason) {
        (200, _) => Outcome::Delivered(id),
        (410, _)
        | (400, "BadDeviceToken")
        | (400, "DeviceTokenNotForTopic")
        | (400, "TopicDisallowed") => Outcome::Gone,
        // About the relay's provider token, not the device.
        (429, "TooManyProviderTokenUpdates") => {
            Outcome::Unavailable("APNs refused a provider token update (too many)".into())
        }
        (429, _) => Outcome::Throttled(Duration::from_secs(60)),
        _ => Outcome::Unavailable(format!("APNs refused it ({status} {reason})")),
    }
}

impl Sender for Apns {
    async fn send(&self, notification: Notification) -> Outcome {
        let mut failed: Option<Arc<str>> = None;
        loop {
            let Some(token) = self.provider_token(failed.as_ref()) else {
                return Outcome::Unavailable(
                    "APNs refused the provider token, too recently made to replace".into(),
                );
            };
            match self.send_once(&notification, &token).await {
                Ok((403, _, reason))
                    if failed.is_none()
                        && matches!(
                            reason.as_str(),
                            "ExpiredProviderToken" | "InvalidProviderToken"
                        ) =>
                {
                    failed = Some(token);
                }
                Ok((status, id, reason)) => return outcome(status, id, &reason),
                Err(e) => return Outcome::Unavailable(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Verifier;

    #[test]
    fn payloads_fit_apns() {
        let small = payload("inst", &[1, 2, 3]);
        let v: serde_json::Value = serde_json::from_slice(&small).unwrap();
        assert_eq!(v["aps"]["mutable-content"], 1);
        assert_eq!(v["picacho"]["i"], "inst");
        assert_eq!(v["picacho"]["b"], B64.encode([1, 2, 3]));
        assert!(v["picacho"].get("x").is_none());
        let large = payload("inst", &[7; 4096]);
        assert!(large.len() <= MAX_PAYLOAD);
        let v: serde_json::Value = serde_json::from_slice(&large).unwrap();
        assert_eq!(v["picacho"]["x"], 1);
        assert!(v["picacho"].get("b").is_none());
        // The largest body that still fits is carried.
        let fits = payload("0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11", &[7; 2900]);
        assert!(fits.len() <= MAX_PAYLOAD);
        let v: serde_json::Value = serde_json::from_slice(&fits).unwrap();
        assert!(v["picacho"].get("b").is_some());
        // No body: nothing to carry, nothing missing.
        let empty: serde_json::Value = serde_json::from_slice(&payload("i", &[])).unwrap();
        assert!(empty["picacho"].get("b").is_none() && empty["picacho"].get("x").is_none());
    }

    #[test]
    fn provider_tokens_are_signed() {
        use p256::pkcs8::{EncodePrivateKey, LineEnding};
        let pem = SigningKey::from_slice(&[0x42; 32])
            .unwrap()
            .to_pkcs8_pem(LineEnding::LF)
            .unwrap();
        let pem: &str = &pem;
        let credentials = Credentials::from_pem(pem, "ABC123DEFG", "TEAM123456").unwrap();
        let token = credentials.token(1_800_000_000);
        let (signed, signature) = token.rsplit_once('.').unwrap();
        let signature = Signature::from_slice(&B64.decode(signature).unwrap()).unwrap();
        credentials
            .key
            .verifying_key()
            .verify(signed.as_bytes(), &signature)
            .unwrap();
        let (header, claims) = signed.split_once('.').unwrap();
        let header: serde_json::Value =
            serde_json::from_slice(&B64.decode(header).unwrap()).unwrap();
        let claims: serde_json::Value =
            serde_json::from_slice(&B64.decode(claims).unwrap()).unwrap();
        assert_eq!(header["kid"], "ABC123DEFG");
        assert_eq!(claims["iss"], "TEAM123456");
        assert_eq!(claims["iat"], 1_800_000_000u64);
        assert!(Credentials::from_pem(pem, "bad id!", "TEAM").is_err());
        assert!(Credentials::from_pem("not a key", "ABC", "TEAM").is_err());
    }

    #[tokio::test]
    async fn provider_tokens_are_refreshed_once() {
        use p256::pkcs8::{EncodePrivateKey, LineEnding};
        let pem = SigningKey::from_slice(&[0x42; 32])
            .unwrap()
            .to_pkcs8_pem(LineEnding::LF)
            .unwrap();
        let credentials = Credentials::from_pem(&pem, "ABC123DEFG", "TEAM123456").unwrap();
        let apns = Apns::new(credentials, rustls::RootCertStore::empty()).unwrap();
        let first = apns.provider_token(None).unwrap();
        assert!(Arc::ptr_eq(&first, &apns.provider_token(None).unwrap()));
        // Refused at once: too new to replace.
        assert!(apns.provider_token(Some(&first)).is_none());
        // Old enough: replaced once; others refused with the old one get
        // the new one rather than making their own.
        {
            let mut kept = apns.token.lock().unwrap();
            let made = &mut kept.as_mut().unwrap().1;
            let Some(older) = made.checked_sub(MIN_REFRESH_INTERVAL) else {
                return; // The clock started too recently to go back.
            };
            *made = older;
        }
        let second = apns.provider_token(Some(&first)).unwrap();
        assert!(!Arc::ptr_eq(&first, &second));
        let third = apns.provider_token(Some(&first)).unwrap();
        assert!(Arc::ptr_eq(&second, &third));
    }

    #[test]
    fn answers_are_read() {
        assert_eq!(
            outcome(200, "id".into(), ""),
            Outcome::Delivered("id".into())
        );
        assert_eq!(outcome(410, String::new(), "Unregistered"), Outcome::Gone);
        assert_eq!(outcome(400, String::new(), "BadDeviceToken"), Outcome::Gone);
        assert!(matches!(
            outcome(429, String::new(), "TooManyRequests"),
            Outcome::Throttled(_)
        ));
        assert!(matches!(
            outcome(429, String::new(), "TooManyProviderTokenUpdates"),
            Outcome::Unavailable(_)
        ));
        assert!(matches!(
            outcome(500, String::new(), "InternalServerError"),
            Outcome::Unavailable(_)
        ));
        assert!(matches!(
            outcome(403, String::new(), "InvalidProviderToken"),
            Outcome::Unavailable(_)
        ));
    }
}
