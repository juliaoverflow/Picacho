//! Push endpoints that carry their own registration, sealed: the relay
//! keeps no database. An endpoint's last path segment is the device's APNs
//! token, the app's name for the registration (`instance`), the APNs
//! environment, the app's topic, what pushes to it (`Kind`) and the push
//! sender's VAPID key where it signs its pushes (RFC 8292 §4), encrypted
//! and authenticated with the relay's key (AES-256-GCM). Nobody else can
//! make one, read one, or change where one leads.
//!
//! The nonce is derived from what is sealed (HMAC-SHA-256 under a key of
//! its own): registering the same thing again gives the same endpoint, so
//! the app's server isn't subscribed afresh each time the app registers.
//! The same plaintext under the same nonce only shows that it is the same
//! registration, which the endpoint being equal says anyway.
//!
//! Keys rotate: endpoints are sealed with the current key and opened with
//! it or any older key still configured, named by a key id in front.
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

/// The sealed format's version, first byte of every endpoint token.
const VERSION: u8 = 1;
/// Bound to every endpoint, so no other use of the key can be passed off
/// as one.
const AAD: &[u8] = b"picacho-push-relay/endpoint/v1";
/// APNs device tokens are 32 bytes today; Apple says they may grow, up to
/// 100 bytes.
pub const MAX_DEVICE_TOKEN: usize = 100;
pub const MIN_DEVICE_TOKEN: usize = 16;
/// The app's names for registrations are UUIDs; anything short and plain.
pub const MAX_INSTANCE: usize = 64;
/// An uncompressed P-256 point (RFC 8292 §3.2).
pub const VAPID_KEY_LEN: usize = 65;
/// The longest endpoint token that can be well formed, in characters:
/// anything longer is refused before it is decoded.
pub const MAX_TOKEN_CHARS: usize = 512;

/// What pushes to an endpoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// A Web Push sender (RFC 8030): a JMAP server.
    #[default]
    WebPush,
    /// Microsoft Graph's change notifications (a subscription's
    /// `notificationUrl`): validated by echoing a token, and passed on as
    /// a bare "check the account".
    Graph,
}

/// What an endpoint leads to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    /// The device's APNs token (raw bytes).
    pub device_token: Vec<u8>,
    /// The app's name for this registration (an account's, never its id).
    pub instance: String,
    /// APNs' development environment (an app signed for development).
    pub sandbox: bool,
    /// Which of the relay's allowed topics (bundle IDs) the app is.
    pub topic: u8,
    /// The push sender's VAPID public key, when it signs its pushes.
    pub vapid: Option<[u8; VAPID_KEY_LEN]>,
    pub kind: Kind,
}

impl Registration {
    /// Checks what an app may register.
    pub fn check(&self) -> Result<(), &'static str> {
        if !(MIN_DEVICE_TOKEN..=MAX_DEVICE_TOKEN).contains(&self.device_token.len()) {
            return Err("the device token has the wrong length");
        }
        if !valid_instance(&self.instance) {
            return Err("the instance must be 1 to 64 letters, digits, '-' or '_'");
        }
        if self.kind == Kind::Graph && self.vapid.is_some() {
            return Err("Microsoft Graph doesn't sign with VAPID");
        }
        Ok(())
    }

    fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + self.device_token.len() + self.instance.len() + 66);
        let flags = u8::from(self.sandbox)
            | (u8::from(self.vapid.is_some()) << 1)
            | (u8::from(self.kind == Kind::Graph) << 2);
        out.push(flags);
        out.push(self.topic);
        out.push(self.device_token.len() as u8);
        out.extend_from_slice(&self.device_token);
        out.push(self.instance.len() as u8);
        out.extend_from_slice(self.instance.as_bytes());
        if let Some(vapid) = &self.vapid {
            out.extend_from_slice(vapid);
        }
        out
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut rest = bytes;
        let mut take = |n: usize| -> Option<&[u8]> {
            if rest.len() < n {
                return None;
            }
            let (head, tail) = rest.split_at(n);
            rest = tail;
            Some(head)
        };
        let flags = *take(1)?.first()?;
        if flags & !0b111 != 0 {
            return None;
        }
        let topic = *take(1)?.first()?;
        let token_len = usize::from(*take(1)?.first()?);
        let device_token = take(token_len)?.to_vec();
        let instance_len = usize::from(*take(1)?.first()?);
        let instance = String::from_utf8(take(instance_len)?.to_vec()).ok()?;
        let vapid = if flags & 0b10 != 0 {
            Some(take(VAPID_KEY_LEN)?.try_into().ok()?)
        } else {
            None
        };
        if !rest.is_empty() {
            return None;
        }
        let registration = Self {
            device_token,
            instance,
            sandbox: flags & 1 != 0,
            topic,
            vapid,
            kind: if flags & 0b100 != 0 {
                Kind::Graph
            } else {
                Kind::WebPush
            },
        };
        registration.check().ok()?;
        Some(registration)
    }
}

/// Letters, digits, '-' and '_', 1 to `MAX_INSTANCE` of them.
pub fn valid_instance(instance: &str) -> bool {
    (1..=MAX_INSTANCE).contains(&instance.len())
        && instance
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// One sealing key, with the keys derived from it.
struct Key {
    id: u8,
    cipher: Aes256Gcm,
    nonce_key: [u8; 32],
}

impl Key {
    fn new(secret: &[u8; 32]) -> Self {
        let derive = |label: &[u8]| -> [u8; 32] {
            let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(secret)
                .expect("HMAC takes keys of any length");
            mac.update(label);
            mac.finalize().into_bytes().into()
        };
        let encryption = derive(b"picacho-push-relay encryption key");
        Self {
            // Names the key, without saying anything of it.
            id: Sha256::digest(derive(b"picacho-push-relay key id"))[0],
            cipher: Aes256Gcm::new_from_slice(&encryption).expect("a 32-byte key"),
            nonce_key: derive(b"picacho-push-relay nonce key"),
        }
    }
}

/// The relay's sealing keys: the current one first.
pub struct Sealer {
    keys: Vec<Key>,
}

impl Sealer {
    /// Seals with `current`, and opens with it or any of `older`.
    pub fn new(current: &[u8; 32], older: &[[u8; 32]]) -> Self {
        let mut keys = vec![Key::new(current)];
        keys.extend(older.iter().map(Key::new));
        Self { keys }
    }

    /// The endpoint token for `registration` (base64url, unpadded).
    pub fn seal(&self, registration: &Registration) -> String {
        let key = &self.keys[0];
        let plain = registration.encode();
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(&key.nonce_key)
            .expect("HMAC takes keys of any length");
        mac.update(&plain);
        let tag = mac.finalize().into_bytes();
        let nonce: [u8; 12] = tag[..12].try_into().expect("a 32-byte tag");
        let nonce = Nonce::from(nonce);
        let sealed = key
            .cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: &plain,
                    aad: AAD,
                },
            )
            .expect("AES-GCM seals any message this short");
        let mut out = Vec::with_capacity(2 + 12 + sealed.len());
        out.push(VERSION);
        out.push(key.id);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&sealed);
        B64.encode(out)
    }

    /// What `token` leads to, if this relay sealed it.
    pub fn open(&self, token: &str) -> Option<Registration> {
        if token.is_empty() || token.len() > MAX_TOKEN_CHARS {
            return None;
        }
        let bytes = B64.decode(token).ok()?;
        if bytes.len() < 2 + 12 + 16 || bytes[0] != VERSION {
            return None;
        }
        let nonce: [u8; 12] = bytes[2..14].try_into().ok()?;
        let nonce = Nonce::from(nonce);
        // Two keys may share an id byte: each with it is tried.
        self.keys
            .iter()
            .filter(|k| k.id == bytes[1])
            .find_map(|k| {
                k.cipher
                    .decrypt(
                        &nonce,
                        Payload {
                            msg: &bytes[14..],
                            aad: AAD,
                        },
                    )
                    .ok()
            })
            .and_then(|plain| Registration::decode(&plain))
    }
}

/// A short, stable name for an endpoint token that says nothing of it: the
/// rate limiter's key, and what the log shows.
pub fn fingerprint(token: &str) -> [u8; 16] {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registration() -> Registration {
        Registration {
            device_token: (0..32).collect(),
            instance: "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11".into(),
            sandbox: true,
            topic: 0,
            vapid: Some([4; VAPID_KEY_LEN]),
            kind: Kind::WebPush,
        }
    }

    #[test]
    fn sealed_endpoints_open_and_nothing_else_does() {
        let sealer = Sealer::new(&[7; 32], &[]);
        let r = registration();
        let token = sealer.seal(&r);
        assert!(token.len() < MAX_TOKEN_CHARS);
        assert_eq!(sealer.open(&token), Some(r.clone()));
        // The same registration, the same endpoint.
        assert_eq!(sealer.seal(&r), token);
        // Another registration, another nonce.
        let mut other = r.clone();
        other.instance = "other".into();
        assert_ne!(sealer.seal(&other)[..30], token[..30]);
        // Any change is refused.
        let mut bytes = B64.decode(&token).unwrap();
        for i in 0..bytes.len() {
            bytes[i] ^= 1;
            assert_eq!(sealer.open(&B64.encode(&bytes)), None, "byte {i}");
            bytes[i] ^= 1;
        }
        // Another relay's key.
        assert_eq!(Sealer::new(&[8; 32], &[]).open(&token), None);
        assert_eq!(sealer.open(""), None);
        assert_eq!(sealer.open("!!!"), None);
        assert_eq!(sealer.open(&"A".repeat(MAX_TOKEN_CHARS + 1)), None);
    }

    #[test]
    fn older_keys_still_open() {
        let old = Sealer::new(&[1; 32], &[]);
        let token = old.seal(&registration());
        let rotated = Sealer::new(&[2; 32], &[[1; 32]]);
        assert_eq!(rotated.open(&token), Some(registration()));
        assert_ne!(rotated.seal(&registration()), token);
        let dropped = Sealer::new(&[2; 32], &[]);
        assert_eq!(dropped.open(&token), None);
    }

    #[test]
    fn registrations_are_checked() {
        let mut r = registration();
        r.vapid = None;
        r.sandbox = false;
        let sealer = Sealer::new(&[3; 32], &[]);
        assert_eq!(sealer.open(&sealer.seal(&r)), Some(r.clone()));
        let mut graph = r.clone();
        graph.kind = Kind::Graph;
        assert_eq!(sealer.open(&sealer.seal(&graph)), Some(graph.clone()));
        assert_ne!(sealer.seal(&graph), sealer.seal(&r));
        graph.vapid = Some([4; VAPID_KEY_LEN]);
        assert!(graph.check().is_err());
        r.instance = "has space".into();
        assert!(r.check().is_err());
        r.instance = "x".repeat(MAX_INSTANCE + 1);
        assert!(r.check().is_err());
        r.instance = "ok".into();
        r.device_token = vec![1; 8];
        assert!(r.check().is_err());
        r.device_token = vec![1; MAX_DEVICE_TOKEN + 1];
        assert!(r.check().is_err());
        assert!(valid_instance("A-z_09"));
        assert!(!valid_instance(""));
    }
}
