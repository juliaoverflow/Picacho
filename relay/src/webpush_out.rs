//! Delivering to a device's own Web Push subscription (RFC 8030): the
//! endpoint a UnifiedPush distributor gave the app on Android or Linux, with
//! its keys. What the relay passes on (`deliver::payload`) is encrypted to
//! those keys (RFC 8291, `aes128gcm`), so the device's push service reads
//! none of it, and signed with the relay's own VAPID key (RFC 8292), which
//! apps give their distributor.
//!
//! The endpoint is whatever an app registered, so the relay posts only to
//! hosts on the public internet: names are resolved here and addresses
//! that aren't public (loopback, private and link-local networks, the
//! cloud's metadata address…) are refused, as are such literal addresses.
//! Redirects aren't followed.
use crate::deliver::{Delivery, Outcome, payload};
use crate::seal::{AUTH_LEN, Target, VAPID_KEY_LEN};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::connect::dns::Name;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::pkcs8::DecodePrivateKey;
use sha2::Sha256;
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// RFC 8291's record size, and the most a push service must take
/// (RFC 8030 §7.2): the plaintext is what's left after the header (86
/// bytes), the tag (16) and the padding delimiter.
const RECORD_SIZE: u32 = 4096;
const MOST_PLAIN: usize = 4096 - 86 - 16 - 1;
/// How long posting may take.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
/// How long a VAPID token is good for (RFC 8292: at most a day).
const TOKEN_LIFETIME: u64 = 12 * 3600;

/// Whether `ip` is on the public internet (not loopback, private,
/// link-local, shared, reserved, documentation, multicast…).
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            !(v4.is_unspecified()
                || v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_multicast()
                || a == 0
                // Shared address space (carrier-grade NAT), RFC 6598.
                || (a == 100 && (64..128).contains(&b))
                // IETF protocol assignments, RFC 6890.
                || (a == 192 && b == 0 && c == 0)
                // Benchmarking, RFC 2544.
                || (a == 198 && (18..20).contains(&b))
                // Reserved.
                || a >= 240)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public(IpAddr::V4(v4));
            }
            let first = v6.segments()[0];
            !(v6.is_unspecified()
                || v6.is_loopback()
                || v6.is_multicast()
                // Unique local, fc00::/7.
                || (first & 0xfe00) == 0xfc00
                // Link-local, fe80::/10.
                || (first & 0xffc0) == 0xfe80
                // Documentation, 2001:db8::/32.
                || (first == 0x2001 && v6.segments()[1] == 0x0db8)
                // IPv4-compatible and NAT64's well-known prefix lead to
                // IPv4 addresses that may not be public.
                || v6.segments()[..6].iter().all(|s| *s == 0)
                || (first == 0x0064 && v6.segments()[1] == 0xff9b))
        }
    }
}

/// Resolves names to their public addresses only.
#[derive(Clone, Default)]
pub struct PublicResolver;

impl tower_service::Service<Name> for PublicResolver {
    type Response = std::vec::IntoIter<SocketAddr>;
    type Error = std::io::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: Name) -> Self::Future {
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|a| is_public(a.ip()))
                .collect();
            if addrs.is_empty() {
                return Err(std::io::Error::other(
                    "the endpoint's host isn't on the public internet",
                ));
            }
            Ok(addrs.into_iter())
        })
    }
}

/// The scheme, host and port of an https endpoint, and its host alone.
fn origin_of(endpoint: &str) -> Option<(String, String)> {
    let rest = endpoint.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next()?.to_owned()
    } else {
        authority.split(':').next()?.to_owned()
    };
    Some((format!("https://{}", authority.to_ascii_lowercase()), host))
}

/// RFC 8291: `plain` encrypted to the subscription's keys, with the
/// sender's ephemeral key `ephemeral` (a P-256 scalar) and `salt`.
pub fn encrypt(
    p256dh: &[u8; VAPID_KEY_LEN],
    auth: &[u8; AUTH_LEN],
    plain: &[u8],
    ephemeral: &[u8; 32],
    salt: &[u8; 16],
) -> Result<Vec<u8>, String> {
    if plain.len() > MOST_PLAIN {
        return Err("the message is too large for Web Push".into());
    }
    let ua_public =
        p256::PublicKey::from_sec1_bytes(p256dh).map_err(|_| "p256dh isn't a P-256 key")?;
    let secret = p256::SecretKey::from_slice(ephemeral).map_err(|_| "a bad ephemeral key")?;
    let as_public = secret.public_key().to_encoded_point(false);
    let shared = p256::ecdh::diffie_hellman(secret.to_nonzero_scalar(), ua_public.as_affine());
    let mut key_info = b"WebPush: info\0".to_vec();
    key_info.extend_from_slice(p256dh);
    key_info.extend_from_slice(as_public.as_bytes());
    let mut ikm = [0u8; 32];
    hkdf::Hkdf::<Sha256>::new(Some(auth), shared.raw_secret_bytes())
        .expand(&key_info, &mut ikm)
        .map_err(|_| "HKDF")?;
    let prk = hkdf::Hkdf::<Sha256>::new(Some(salt), &ikm);
    let mut cek = [0u8; 16];
    prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
        .map_err(|_| "HKDF")?;
    let mut nonce = [0u8; 12];
    prk.expand(b"Content-Encoding: nonce\0", &mut nonce)
        .map_err(|_| "HKDF")?;
    let mut record = plain.to_vec();
    // The last record's padding delimiter (RFC 8188 §2).
    record.push(2);
    let sealed = Aes128Gcm::new_from_slice(&cek)
        .map_err(|_| "AES")?
        .encrypt(&Nonce::from(nonce), record.as_slice())
        .map_err(|_| "AES")?;
    let mut out = Vec::with_capacity(86 + sealed.len());
    out.extend_from_slice(salt);
    out.extend_from_slice(&RECORD_SIZE.to_be_bytes());
    out.push(as_public.as_bytes().len() as u8);
    out.extend_from_slice(as_public.as_bytes());
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// What a push service's answer means for the sender.
pub fn outcome(status: u16, retry_after: Option<u64>) -> Outcome {
    match status {
        200..=202 => Outcome::Delivered(String::new()),
        // RFC 8030 §6.2 and §7.3: the subscription is gone.
        404 | 410 => Outcome::Gone,
        429 => Outcome::Throttled(Duration::from_secs(
            retry_after.unwrap_or(60).clamp(1, 3600),
        )),
        _ => Outcome::Unavailable(format!("the device's push service refused it ({status})")),
    }
}

/// A Web Push topic (RFC 8030 §5.4: at most 32 base64url characters) for
/// a collapse name.
fn topic_of(collapse: &str) -> String {
    use sha2::Digest as _;
    B64.encode(&Sha256::digest(collapse.as_bytes())[..18])
}

type Client = hyper_util::client::legacy::Client<
    hyper_rustls::HttpsConnector<HttpConnector<PublicResolver>>,
    Full<Bytes>,
>;

/// Posts to devices' Web Push subscriptions.
pub struct WebPushOut {
    key: SigningKey,
    /// RFC 8292's `sub`: how push services may reach the relay's operator.
    subject: String,
    client: Client,
}

/// Random bytes from the system.
fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut out = [0u8; N];
    ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut out)
        .map_err(|_| "no random bytes".to_owned())?;
    Ok(out)
}

impl WebPushOut {
    /// With the VAPID key `key`, `subject` (a `mailto:` or https URL), and
    /// `roots` to check push services' certificates with.
    pub fn new(
        key: SigningKey,
        subject: String,
        roots: rustls::RootCertStore,
    ) -> Result<Self, String> {
        let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let mut http = HttpConnector::new_with_resolver(PublicResolver);
        http.enforce_http(false);
        http.set_connect_timeout(Some(Duration::from_secs(10)));
        let connector = hyper_rustls::HttpsConnectorBuilder::new()
            .with_tls_config(tls)
            .https_only()
            .enable_all_versions()
            .wrap_connector(http);
        let client =
            hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
                .timer(hyper_util::rt::TokioTimer::new())
                .pool_timer(hyper_util::rt::TokioTimer::new())
                .pool_idle_timeout(Duration::from_secs(90))
                .pool_max_idle_per_host(4)
                .build(connector);
        Ok(Self {
            key,
            subject,
            client,
        })
    }

    /// The VAPID key from a PKCS #8 PEM file's text, or derived from the
    /// relay's seal key where none is given.
    pub fn key_from(pem: Option<&str>, seal_key: &[u8; 32]) -> Result<SigningKey, String> {
        if let Some(pem) = pem {
            return SigningKey::from_pkcs8_pem(pem.trim())
                .map_err(|e| format!("the VAPID key isn't a P-256 PKCS #8 key: {e}"));
        }
        for counter in 0u8..=255 {
            let mut label = b"picacho-push-relay vapid key ".to_vec();
            label.push(counter);
            if let Ok(key) = SigningKey::from_slice(&crate::seal::derive(seal_key, &label)) {
                return Ok(key);
            }
        }
        Err("couldn't derive a VAPID key".into())
    }

    /// The public key (base64url, uncompressed point), as apps give it to
    /// their distributor.
    pub fn public_key(&self) -> String {
        B64.encode(self.key.verifying_key().to_encoded_point(false).as_bytes())
    }

    /// The Authorization header for a push to `audience` (an origin).
    fn authorization(&self, audience: &str) -> String {
        let exp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
            + TOKEN_LIFETIME;
        let header = B64.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = B64.encode(
            serde_json::json!({ "aud": audience, "exp": exp, "sub": self.subject }).to_string(),
        );
        let signed = format!("{header}.{claims}");
        let signature: Signature = self.key.sign(signed.as_bytes());
        format!(
            "vapid t={signed}.{}, k={}",
            B64.encode(signature.to_bytes()),
            self.public_key()
        )
    }

    pub async fn send(&self, d: &Delivery) -> Outcome {
        let Target::WebPush {
            endpoint,
            p256dh,
            auth,
        } = &d.target
        else {
            return Outcome::Gone;
        };
        let Some((origin, host)) = origin_of(endpoint) else {
            return Outcome::Gone;
        };
        // Literal addresses aren't resolved: checked here.
        if let Ok(ip) = host.parse::<IpAddr>()
            && !is_public(ip)
        {
            return Outcome::Gone;
        }
        let plain = payload(&d.instance, &d.body, MOST_PLAIN);
        let body = match random::<32>()
            .and_then(|ephemeral| Ok((ephemeral, random::<16>()?)))
            .and_then(|(ephemeral, salt)| encrypt(p256dh, auth, &plain, &ephemeral, &salt))
        {
            Ok(b) => b,
            Err(e) => return Outcome::Unavailable(e),
        };
        let mut request = hyper::Request::post(endpoint.as_str())
            .header("authorization", self.authorization(&origin))
            .header("ttl", d.ttl.to_string())
            .header("urgency", if d.urgent { "high" } else { "normal" })
            .header("content-encoding", "aes128gcm")
            .header("content-type", "application/octet-stream");
        if let Some(collapse) = &d.collapse {
            request = request.header("topic", topic_of(collapse));
        }
        let Ok(request) = request.body(Full::new(Bytes::from(body))) else {
            return Outcome::Gone;
        };
        let response =
            match tokio::time::timeout(REQUEST_TIMEOUT, self.client.request(request)).await {
                Err(_) => {
                    return Outcome::Unavailable(
                        "the device's push service didn't answer in time".into(),
                    );
                }
                Ok(Err(e)) => {
                    return Outcome::Unavailable(format!(
                        "couldn't reach the device's push service: {e}"
                    ));
                }
                Ok(Ok(r)) => r,
            };
        let status = response.status().as_u16();
        let retry_after = response
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok());
        // Read (and dropped) so the connection can be used again.
        let _ = tokio::time::timeout(
            REQUEST_TIMEOUT,
            Limited::new(response.into_body(), 4096).collect(),
        )
        .await;
        outcome(status, retry_after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 8291's decryption, as a device does it.
    fn decrypt(secret: &p256::SecretKey, auth: &[u8; 16], body: &[u8]) -> Vec<u8> {
        let salt = &body[..16];
        let id_len = body[20] as usize;
        let as_public = p256::PublicKey::from_sec1_bytes(&body[21..21 + id_len]).unwrap();
        let ua_public = secret.public_key().to_encoded_point(false);
        let shared = p256::ecdh::diffie_hellman(secret.to_nonzero_scalar(), as_public.as_affine());
        let mut key_info = b"WebPush: info\0".to_vec();
        key_info.extend_from_slice(ua_public.as_bytes());
        key_info.extend_from_slice(&body[21..21 + id_len]);
        let mut ikm = [0u8; 32];
        hkdf::Hkdf::<Sha256>::new(Some(auth), shared.raw_secret_bytes())
            .expand(&key_info, &mut ikm)
            .unwrap();
        let prk = hkdf::Hkdf::<Sha256>::new(Some(salt), &ikm);
        let mut cek = [0u8; 16];
        prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
            .unwrap();
        let mut nonce = [0u8; 12];
        prk.expand(b"Content-Encoding: nonce\0", &mut nonce)
            .unwrap();
        let mut plain = Aes128Gcm::new_from_slice(&cek)
            .unwrap()
            .decrypt(&Nonce::from(nonce), &body[21 + id_len..])
            .unwrap();
        assert_eq!(plain.pop(), Some(2));
        plain
    }

    #[test]
    fn messages_are_encrypted_to_the_device() {
        let device = p256::SecretKey::from_slice(&[0x21; 32]).unwrap();
        let p256dh: [u8; 65] = device
            .public_key()
            .to_encoded_point(false)
            .as_bytes()
            .try_into()
            .unwrap();
        let auth = [9u8; 16];
        let plain = br#"{"v":1,"i":"abc"}"#;
        let body = encrypt(&p256dh, &auth, plain, &[0x33; 32], &[5; 16]).unwrap();
        assert_eq!(&body[16..20], &RECORD_SIZE.to_be_bytes());
        assert_eq!(decrypt(&device, &auth, &body), plain);
        assert!(encrypt(&p256dh, &auth, &[0; MOST_PLAIN + 1], &[0x33; 32], &[5; 16]).is_err());
        // The largest payload fits a push service's 4096 bytes.
        let most = payload(
            "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11",
            &[7; 4096],
            MOST_PLAIN,
        );
        let body = encrypt(&p256dh, &auth, &most, &[0x33; 32], &[5; 16]).unwrap();
        assert!(body.len() <= 4096);
    }

    #[test]
    fn only_public_hosts_are_reached() {
        for private in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
            "::a00:1",
            "64:ff9b::a00:1",
        ] {
            assert!(!is_public(private.parse().unwrap()), "{private}");
        }
        for public in ["8.8.8.8", "1.1.1.1", "2606:4700:4700::1111"] {
            assert!(is_public(public.parse().unwrap()), "{public}");
        }
        assert_eq!(
            origin_of("https://Up.Example:8443/push/abc"),
            Some(("https://up.example:8443".into(), "Up.Example".into()))
        );
        assert_eq!(
            origin_of("https://[::1]/x").map(|o| o.1),
            Some("::1".to_owned())
        );
        assert_eq!(origin_of("http://up.example/x"), None);
        assert_eq!(origin_of("https://u@up.example/x"), None);
    }

    #[test]
    fn answers_are_read_and_tokens_signed() {
        assert_eq!(outcome(201, None), Outcome::Delivered(String::new()));
        assert_eq!(outcome(410, None), Outcome::Gone);
        assert_eq!(outcome(404, None), Outcome::Gone);
        assert_eq!(
            outcome(429, Some(5)),
            Outcome::Throttled(Duration::from_secs(5))
        );
        assert!(matches!(outcome(403, None), Outcome::Unavailable(_)));
        assert!(topic_of("ab12.graph").len() <= 32);
        let key = WebPushOut::key_from(None, &[1; 32]).unwrap();
        assert_eq!(
            key.to_bytes(),
            WebPushOut::key_from(None, &[1; 32]).unwrap().to_bytes()
        );
        let out = WebPushOut::new(
            key,
            "mailto:ops@example.com".into(),
            rustls::RootCertStore::empty(),
        )
        .unwrap();
        let header = out.authorization("https://up.example");
        let (t, k) = header
            .strip_prefix("vapid t=")
            .unwrap()
            .split_once(", k=")
            .unwrap();
        assert_eq!(k, out.public_key());
        let key = crate::vapid::parse_key(k).unwrap();
        // The relay's own VAPID check takes it.
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert_eq!(
            crate::vapid::verify(
                Some(&format!("vapid t={t}, k={k}")),
                None,
                &key,
                "https://up.example",
                now
            ),
            Ok(())
        );
    }
}
