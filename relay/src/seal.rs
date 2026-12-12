//! Push endpoints that carry their own registration, sealed: the relay
//! keeps no database of them. An endpoint's last path segment is where the
//! device is reached (`Target`: its APNs token and the app's topic, its own
//! Web Push subscription, or its FCM token), the app's name for the
//! registration (`instance`), what pushes to it (`Kind`) and the push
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
//!
//! Format 3 adds the transports besides APNs and Gmail's kind; its flags'
//! seventh bit is the kind's third (Tuta's), which relays before it refuse. Format 2
//! (APNs only) and format 1 (which named the topic by its place in
//! APNS_TOPICS: they still open, as long as the list keeps its order)
//! still open; they are never sealed again.
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

/// The sealed format's version, first byte of every endpoint token: what
/// is sealed now, and the earlier ones still opened.
const VERSION: u8 = 3;
const VERSION_2: u8 = 2;
const VERSION_1: u8 = 1;
/// Bound to every endpoint, so no other use of the key can be passed off
/// as one.
const AAD: &[u8] = b"picacho-push-relay/endpoint/v3";
const AAD_2: &[u8] = b"picacho-push-relay/endpoint/v2";
const AAD_1: &[u8] = b"picacho-push-relay/endpoint/v1";
/// How many bytes of a topic's hash name it.
pub const TOPIC_ID_LEN: usize = 8;
/// APNs device tokens are 32 bytes today; Apple says they may grow, up to
/// 100 bytes.
pub const MAX_DEVICE_TOKEN: usize = 100;
pub const MIN_DEVICE_TOKEN: usize = 16;
/// The app's names for registrations are UUIDs; anything short and plain.
pub const MAX_INSTANCE: usize = 64;
/// An uncompressed P-256 point (RFC 8292 §3.2, RFC 8291's `p256dh`).
pub const VAPID_KEY_LEN: usize = 65;
/// RFC 8291's authentication secret.
pub const AUTH_LEN: usize = 16;
/// The longest device Web Push endpoint taken (UnifiedPush distributors'
/// are well under 300 characters).
pub const MAX_WEBPUSH_ENDPOINT: usize = 1024;
/// The longest FCM registration token taken (they're about 160 today).
pub const MAX_FCM_TOKEN: usize = 512;
/// The longest endpoint token that can be well formed, in characters:
/// anything longer is refused before it is decoded.
pub const MAX_TOKEN_CHARS: usize = 2048;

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
    /// Gmail's notifications through Cloud Pub/Sub (`gmail`): passed on as
    /// a bare "check the account".
    Gmail,
    /// Proton's pushes, through an FCM connection the relay holds for the
    /// device (`proton`): passed on still encrypted to the device's key.
    Proton,
    /// Tuta's notification stream (SSE), which the relay follows for the
    /// account (`tuta`): passed on as a bare "check the account".
    Tuta,
}

impl Kind {
    fn bits(self) -> u8 {
        match self {
            Self::WebPush => 0,
            Self::Graph => 1,
            Self::Gmail => 2,
            Self::Proton => 3,
            Self::Tuta => 4,
        }
    }

    fn from_bits(bits: u8) -> Option<Self> {
        match bits {
            0 => Some(Self::WebPush),
            1 => Some(Self::Graph),
            2 => Some(Self::Gmail),
            3 => Some(Self::Proton),
            4 => Some(Self::Tuta),
            _ => None,
        }
    }

    /// Whether its senders sign with VAPID (only Web Push's).
    pub fn signs(self) -> bool {
        self == Self::WebPush
    }
}

/// Which app an endpoint is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    /// Its bundle ID's `topic_id`.
    Named([u8; TOPIC_ID_LEN]),
    /// Its place in APNS_TOPICS (endpoints of format 1).
    Legacy(u8),
}

impl Topic {
    /// The topic `name`.
    pub fn named(name: &str) -> Self {
        Self::Named(topic_id(name))
    }

    /// Which of `topics` it is, if any.
    pub fn resolve<'a>(&self, topics: &'a [String]) -> Option<&'a String> {
        match self {
            Self::Named(id) => topics.iter().find(|t| topic_id(t) == *id),
            Self::Legacy(index) => topics.get(usize::from(*index)),
        }
    }
}

/// A short, stable name for a topic (bundle ID).
pub fn topic_id(name: &str) -> [u8; TOPIC_ID_LEN] {
    let mut hash = Sha256::new();
    hash.update(b"picacho-push-relay topic\0");
    hash.update(name.as_bytes());
    let digest = hash.finalize();
    let mut out = [0u8; TOPIC_ID_LEN];
    out.copy_from_slice(&digest[..TOPIC_ID_LEN]);
    out
}

/// How pushes reach the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    /// Apple's push service (iPhone, iPad).
    Apns,
    /// The device's own Web Push subscription (RFC 8030, encrypted to it
    /// with RFC 8291): a UnifiedPush distributor on Android or Linux.
    WebPush,
    /// Firebase Cloud Messaging (Android, and Picacho's own FCM connection
    /// on desktops).
    Fcm,
}

impl Transport {
    pub fn name(self) -> &'static str {
        match self {
            Self::Apns => "apns",
            Self::WebPush => "webpush",
            Self::Fcm => "fcm",
        }
    }

    fn bits(self) -> u8 {
        match self {
            Self::Apns => 0,
            Self::WebPush => 1,
            Self::Fcm => 2,
        }
    }
}

/// Where a device is reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Apns {
        /// The device's APNs token (raw bytes).
        device_token: Vec<u8>,
        /// APNs' development environment (an app signed for development).
        sandbox: bool,
        /// Which of the relay's allowed topics (bundle IDs) the app is.
        topic: Topic,
    },
    WebPush {
        /// The device's push service endpoint (https).
        endpoint: String,
        /// Its keys (RFC 8291): an uncompressed P-256 point, and the
        /// authentication secret.
        p256dh: [u8; VAPID_KEY_LEN],
        auth: [u8; AUTH_LEN],
    },
    Fcm {
        /// The app's FCM registration token.
        token: String,
    },
}

impl Target {
    pub fn transport(&self) -> Transport {
        match self {
            Self::Apns { .. } => Transport::Apns,
            Self::WebPush { .. } => Transport::WebPush,
            Self::Fcm { .. } => Transport::Fcm,
        }
    }

    /// A short name for the device, whatever its endpoints: the
    /// per-device limiter's key. Says nothing of the device.
    pub fn device_key(&self) -> [u8; 16] {
        let mut hash = Sha256::new();
        hash.update([self.transport().bits()]);
        match self {
            Self::Apns { device_token, .. } => hash.update(device_token),
            Self::WebPush { endpoint, .. } => hash.update(endpoint.as_bytes()),
            Self::Fcm { token } => hash.update(token.as_bytes()),
        }
        let digest = hash.finalize();
        let mut out = [0u8; 16];
        out.copy_from_slice(&digest[..16]);
        out
    }
}

/// Whether `endpoint` is a device's Web Push endpoint the relay may post
/// to: https, a host, no credentials, plain characters, not too long.
/// (Where its host leads is checked when it's posted to.)
pub fn valid_webpush_endpoint(endpoint: &str) -> bool {
    let Some(rest) = endpoint.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    endpoint.len() <= MAX_WEBPUSH_ENDPOINT
        && !host.is_empty()
        && !host.contains('@')
        && endpoint.bytes().all(|b| b.is_ascii_graphic())
}

/// Whether `token` looks like an FCM registration token.
pub fn valid_fcm_token(token: &str) -> bool {
    (16..=MAX_FCM_TOKEN).contains(&token.len())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_:.".contains(&b))
}

/// What an endpoint leads to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration {
    pub target: Target,
    /// The app's name for this registration (an account's, never its id).
    pub instance: String,
    /// The push sender's VAPID public key, when it signs its pushes.
    pub vapid: Option<[u8; VAPID_KEY_LEN]>,
    pub kind: Kind,
}

impl Registration {
    /// Checks what an app may register.
    pub fn check(&self) -> Result<(), &'static str> {
        match &self.target {
            Target::Apns { device_token, .. } => {
                if !(MIN_DEVICE_TOKEN..=MAX_DEVICE_TOKEN).contains(&device_token.len()) {
                    return Err("the device token has the wrong length");
                }
            }
            Target::WebPush {
                endpoint, p256dh, ..
            } => {
                if !valid_webpush_endpoint(endpoint) {
                    return Err(
                        "the device's endpoint must be an https address of at most 1024 characters",
                    );
                }
                if p256::PublicKey::from_sec1_bytes(p256dh).is_err() || p256dh[0] != 4 {
                    return Err("p256dh isn't an uncompressed P-256 public key");
                }
            }
            Target::Fcm { token } => {
                if !valid_fcm_token(token) {
                    return Err("the FCM token is malformed");
                }
            }
        }
        if !valid_instance(&self.instance) {
            return Err("the instance must be 1 to 64 letters, digits, '-' or '_'");
        }
        if !self.kind.signs() && self.vapid.is_some() {
            return Err("only Web Push senders sign with VAPID");
        }
        Ok(())
    }

    /// The registration in format 3 (`None` for a format 1 topic, which
    /// is never sealed again).
    fn encode(&self) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(256);
        let sandbox = matches!(self.target, Target::Apns { sandbox: true, .. });
        let flags = u8::from(sandbox)
            | (u8::from(self.vapid.is_some()) << 1)
            | ((self.kind.bits() & 0b11) << 2)
            | (self.target.transport().bits() << 4)
            | ((self.kind.bits() >> 2) << 6);
        out.push(flags);
        match &self.target {
            Target::Apns {
                device_token,
                topic,
                ..
            } => {
                let Topic::Named(topic) = topic else {
                    return None;
                };
                out.extend_from_slice(topic);
                out.push(u8::try_from(device_token.len()).ok()?);
                out.extend_from_slice(device_token);
            }
            Target::WebPush {
                endpoint,
                p256dh,
                auth,
            } => {
                out.extend_from_slice(&u16::try_from(endpoint.len()).ok()?.to_be_bytes());
                out.extend_from_slice(endpoint.as_bytes());
                out.extend_from_slice(p256dh);
                out.extend_from_slice(auth);
            }
            Target::Fcm { token } => {
                out.extend_from_slice(&u16::try_from(token.len()).ok()?.to_be_bytes());
                out.extend_from_slice(token.as_bytes());
            }
        }
        out.push(u8::try_from(self.instance.len()).ok()?);
        out.extend_from_slice(self.instance.as_bytes());
        if let Some(vapid) = &self.vapid {
            out.extend_from_slice(vapid);
        }
        Some(out)
    }

    fn decode(bytes: &[u8], version: u8) -> Option<Self> {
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
        let (kind, transport) = if version == VERSION {
            if flags & 0b1000_0000 != 0 {
                return None;
            }
            let kind = ((flags >> 2) & 0b11) | (((flags >> 6) & 1) << 2);
            (Kind::from_bits(kind)?, (flags >> 4) & 0b11)
        } else {
            // Formats 1 and 2: APNs, and a flag for Graph.
            if flags & !0b111 != 0 {
                return None;
            }
            let kind = if flags & 0b100 != 0 {
                Kind::Graph
            } else {
                Kind::WebPush
            };
            (kind, 0)
        };
        let sandbox = flags & 1 != 0;
        let target = match transport {
            0 => {
                let topic = if version == VERSION_1 {
                    Topic::Legacy(*take(1)?.first()?)
                } else {
                    Topic::Named(take(TOPIC_ID_LEN)?.try_into().ok()?)
                };
                let token_len = usize::from(*take(1)?.first()?);
                Target::Apns {
                    device_token: take(token_len)?.to_vec(),
                    sandbox,
                    topic,
                }
            }
            1 | 2 if !sandbox => {
                let len = u16::from_be_bytes(take(2)?.try_into().ok()?);
                let text = String::from_utf8(take(usize::from(len))?.to_vec()).ok()?;
                if transport == 1 {
                    Target::WebPush {
                        endpoint: text,
                        p256dh: take(VAPID_KEY_LEN)?.try_into().ok()?,
                        auth: take(AUTH_LEN)?.try_into().ok()?,
                    }
                } else {
                    Target::Fcm { token: text }
                }
            }
            _ => return None,
        };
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
            target,
            instance,
            vapid,
            kind,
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

/// A key derived from a seal key for `label`.
pub fn derive(secret: &[u8; 32], label: &[u8]) -> [u8; 32] {
    let mut mac =
        <Hmac<Sha256> as KeyInit>::new_from_slice(secret).expect("HMAC takes keys of any length");
    mac.update(label);
    mac.finalize().into_bytes().into()
}

impl Key {
    fn new(secret: &[u8; 32]) -> Self {
        let encryption = derive(secret, b"picacho-push-relay encryption key");
        Self {
            // Names the key, without saying anything of it.
            id: Sha256::digest(derive(secret, b"picacho-push-relay key id"))[0],
            cipher: Aes256Gcm::new_from_slice(&encryption).expect("a 32-byte key"),
            nonce_key: derive(secret, b"picacho-push-relay nonce key"),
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

    /// The endpoint token for `registration` (base64url, unpadded);
    /// `None` for a format 1 topic (`Topic::Legacy`), never sealed again.
    pub fn seal(&self, registration: &Registration) -> Option<String> {
        let key = &self.keys[0];
        let plain = registration.encode()?;
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(&key.nonce_key)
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
        let token = B64.encode(out);
        (token.len() <= MAX_TOKEN_CHARS).then_some(token)
    }

    /// What `token` leads to, if this relay sealed it.
    pub fn open(&self, token: &str) -> Option<Registration> {
        if token.is_empty() || token.len() > MAX_TOKEN_CHARS {
            return None;
        }
        let bytes = B64.decode(token).ok()?;
        if bytes.len() < 2 + 12 + 16 {
            return None;
        }
        let version = bytes[0];
        let aad = match version {
            VERSION => AAD,
            VERSION_2 => AAD_2,
            VERSION_1 => AAD_1,
            _ => return None,
        };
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
                            aad,
                        },
                    )
                    .ok()
            })
            .and_then(|plain| Registration::decode(&plain, version))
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
            target: Target::Apns {
                device_token: (0..32).collect(),
                sandbox: true,
                topic: Topic::named("tech.pinal.picacho"),
            },
            instance: "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11".into(),
            vapid: Some([4; VAPID_KEY_LEN]),
            kind: Kind::WebPush,
        }
    }

    #[test]
    fn sealed_endpoints_open_and_nothing_else_does() {
        let sealer = Sealer::new(&[7; 32], &[]);
        let r = registration();
        let token = sealer.seal(&r).unwrap();
        assert!(token.len() < MAX_TOKEN_CHARS);
        assert_eq!(sealer.open(&token), Some(r.clone()));
        // The same registration, the same endpoint.
        assert_eq!(sealer.seal(&r).unwrap(), token);
        // Another registration, another nonce.
        let mut other = r.clone();
        other.instance = "other".into();
        assert_ne!(sealer.seal(&other).unwrap()[..30], token[..30]);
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
        let token = old.seal(&registration()).unwrap();
        let rotated = Sealer::new(&[2; 32], &[[1; 32]]);
        assert_eq!(rotated.open(&token), Some(registration()));
        assert_ne!(rotated.seal(&registration()).unwrap(), token);
        let dropped = Sealer::new(&[2; 32], &[]);
        assert_eq!(dropped.open(&token), None);
    }

    /// An endpoint of format 1 or 2 (APNs only, sealed as the relay did
    /// before; for format 1, the topic's index).
    fn seal_old(secret: &[u8; 32], r: &Registration, version: u8, topic: u8) -> String {
        let key = Key::new(secret);
        // Formats 1 and 2 are format 3's APNs layout, Graph's flag where
        // format 3 has its kind's lowest bit.
        let mut plain = r.encode().unwrap();
        if version == VERSION_1 {
            plain.splice(1..1 + TOPIC_ID_LEN, [topic]);
        }
        let nonce = Nonce::from([9u8; 12]);
        let sealed = key
            .cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: &plain,
                    aad: if version == VERSION_1 { AAD_1 } else { AAD_2 },
                },
            )
            .unwrap();
        let mut out = vec![version, key.id];
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&sealed);
        B64.encode(out)
    }

    #[test]
    fn topics_are_named_not_numbered() {
        let sealer = Sealer::new(&[4; 32], &[]);
        let r = registration();
        let token = sealer.seal(&r).unwrap();
        let opened = sealer.open(&token).unwrap();
        let Target::Apns { topic, .. } = opened.target else {
            panic!("an APNs registration");
        };
        let topics = |list: &[&str]| list.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        // Reordering or removing others doesn't move it.
        for list in [
            topics(&["tech.pinal.picacho"]),
            topics(&["other.app", "tech.pinal.picacho"]),
        ] {
            assert_eq!(
                topic.resolve(&list).map(String::as_str),
                Some("tech.pinal.picacho")
            );
        }
        assert_eq!(topic.resolve(&topics(&["other.app"])), None);
        // Format 1 endpoints still open, by index.
        let old = sealer.open(&seal_old(&[4; 32], &r, VERSION_1, 1)).unwrap();
        let Target::Apns { topic, .. } = &old.target else {
            panic!("an APNs registration");
        };
        assert_eq!(*topic, Topic::Legacy(1));
        assert_eq!(
            topic
                .resolve(&topics(&["a.b", "tech.pinal.picacho"]))
                .map(String::as_str),
            Some("tech.pinal.picacho")
        );
        assert_eq!(sealer.seal(&old), None);
        // Format 2 endpoints open as they were, Graph's too.
        let mut graph = r.clone();
        graph.kind = Kind::Graph;
        graph.vapid = None;
        assert_eq!(
            sealer.open(&seal_old(&[4; 32], &graph, VERSION_2, 0)),
            Some(graph)
        );
    }

    #[test]
    fn registrations_are_checked() {
        let mut r = registration();
        r.vapid = None;
        r.target = Target::Apns {
            device_token: (0..32).collect(),
            sandbox: false,
            topic: Topic::named("tech.pinal.picacho"),
        };
        let sealer = Sealer::new(&[3; 32], &[]);
        assert_eq!(sealer.open(&sealer.seal(&r).unwrap()), Some(r.clone()));
        let mut graph = r.clone();
        graph.kind = Kind::Graph;
        assert_eq!(
            sealer.open(&sealer.seal(&graph).unwrap()),
            Some(graph.clone())
        );
        assert_ne!(sealer.seal(&graph).unwrap(), sealer.seal(&r).unwrap());
        graph.vapid = Some([4; VAPID_KEY_LEN]);
        assert!(graph.check().is_err());
        r.instance = "has space".into();
        assert!(r.check().is_err());
        r.instance = "x".repeat(MAX_INSTANCE + 1);
        assert!(r.check().is_err());
        r.instance = "ok".into();
        let apns = |device_token: Vec<u8>| Target::Apns {
            device_token,
            sandbox: false,
            topic: Topic::named("a"),
        };
        r.target = apns(vec![1; 8]);
        assert!(r.check().is_err());
        r.target = apns(vec![1; MAX_DEVICE_TOKEN + 1]);
        assert!(r.check().is_err());
        assert!(valid_instance("A-z_09"));
        assert!(!valid_instance(""));
    }

    /// A real P-256 point, for `p256dh`.
    fn point() -> [u8; VAPID_KEY_LEN] {
        use p256::elliptic_curve::sec1::ToSec1Point;
        let secret = p256::SecretKey::from_slice(&[0x11; 32]).unwrap();
        secret
            .public_key()
            .to_sec1_point(false)
            .as_bytes()
            .try_into()
            .unwrap()
    }

    #[test]
    fn every_transport_seals_and_opens() {
        let sealer = Sealer::new(&[6; 32], &[]);
        let webpush = Registration {
            target: Target::WebPush {
                endpoint: format!("https://up.example/{}", "x".repeat(900)),
                p256dh: point(),
                auth: [3; AUTH_LEN],
            },
            instance: "acct".into(),
            vapid: None,
            kind: Kind::Graph,
        };
        let token = sealer.seal(&webpush).unwrap();
        assert!(token.len() <= MAX_TOKEN_CHARS);
        assert_eq!(sealer.open(&token), Some(webpush.clone()));
        let fcm = Registration {
            target: Target::Fcm {
                token: "dQw4w9WgXcQ:APA91bH-abc_def".into(),
            },
            instance: "acct".into(),
            vapid: Some([4; VAPID_KEY_LEN]),
            kind: Kind::WebPush,
        };
        assert_eq!(sealer.open(&sealer.seal(&fcm).unwrap()), Some(fcm.clone()));
        let gmail = Registration {
            kind: Kind::Gmail,
            vapid: None,
            ..fcm.clone()
        };
        assert_eq!(
            sealer.open(&sealer.seal(&gmail).unwrap()),
            Some(gmail.clone())
        );
        // Tuta's kind takes the flags' seventh bit; every kind with every
        // transport comes back as it went.
        for kind in [
            Kind::WebPush,
            Kind::Graph,
            Kind::Gmail,
            Kind::Proton,
            Kind::Tuta,
        ] {
            for target in [webpush.target.clone(), fcm.target.clone()] {
                let r = Registration {
                    target,
                    kind,
                    vapid: None,
                    instance: "acct".into(),
                };
                assert_eq!(sealer.open(&sealer.seal(&r).unwrap()), Some(r));
            }
        }
        // Each a device of its own.
        assert_ne!(webpush.target.device_key(), fcm.target.device_key());
        assert_eq!(gmail.target.device_key(), fcm.target.device_key());
        // What isn't a device's Web Push subscription is refused.
        let with = |endpoint: &str, p256dh: [u8; VAPID_KEY_LEN]| Registration {
            target: Target::WebPush {
                endpoint: endpoint.into(),
                p256dh,
                auth: [3; AUTH_LEN],
            },
            ..webpush.clone()
        };
        assert!(with("https://up.example/x", point()).check().is_ok());
        assert!(with("http://up.example/x", point()).check().is_err());
        assert!(with("https://user@up.example/x", point()).check().is_err());
        assert!(with("https:///x", point()).check().is_err());
        assert!(with("https://up.example/a b", point()).check().is_err());
        assert!(
            with(
                &format!("https://up.example/{}", "x".repeat(MAX_WEBPUSH_ENDPOINT)),
                point()
            )
            .check()
            .is_err()
        );
        assert!(
            with("https://up.example/x", [4; VAPID_KEY_LEN])
                .check()
                .is_err()
        );
        assert!(!valid_fcm_token("short"));
        assert!(!valid_fcm_token(&"a b".repeat(10)));
        // Bare kinds don't sign.
        let mut signed = gmail;
        signed.vapid = Some([4; VAPID_KEY_LEN]);
        assert!(signed.check().is_err());
    }
}
