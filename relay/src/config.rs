//! The relay's settings, from its environment (see relay/README.md).
use base64::Engine as _;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;

/// What the relay runs with.
pub struct Config {
    /// Where it listens.
    pub listen: SocketAddr,
    /// Its public origin (`https://push.example.com`): the endpoints it
    /// gives start with it, and VAPID tokens must name it as audience.
    pub origin: String,
    /// The key endpoints are sealed with, and older ones still opened.
    pub seal_key: [u8; 32],
    pub old_seal_keys: Vec<[u8; 32]>,
    /// The bundle IDs apps may register with APNs for (APNs topics).
    pub topics: Vec<String>,
    /// APNs, where the relay delivers through it.
    pub apns: Option<ApnsConfig>,
    /// Further roots to trust for APNs, FCM and devices' push services
    /// (PEM), besides the system's.
    pub ca: Option<PathBuf>,
    /// Devices' own Web Push subscriptions, where the relay delivers to
    /// them.
    pub webpush: Option<WebPushConfig>,
    /// FCM, where the relay delivers through it.
    pub fcm: Option<FcmConfig>,
    /// Gmail's pushes, where the relay takes them.
    pub gmail: Option<GmailConfig>,
    /// Proton's pushes, where the relay takes them: the most devices it
    /// holds FCM connections for.
    pub proton: Option<usize>,
    /// Tuta's pushes, where the relay takes them.
    pub tuta: Option<TutaConfig>,
    /// Where Gmail's, Proton's and Tuta's registrations are kept.
    pub state_dir: Option<PathBuf>,
    /// Serves HTTPS itself with this certificate chain and key (PEM);
    /// otherwise plain HTTP, behind a proxy that terminates TLS.
    pub tls: Option<(PathBuf, PathBuf)>,
    /// Takes the client's address from the proxy's X-Forwarded-For.
    pub trust_proxy: bool,
    /// The proxies whose X-Forwarded-For is believed (networks).
    pub trusted_proxies: Vec<(IpAddr, u8)>,
    /// Registrations for APNs' development environment are accepted.
    pub allow_sandbox: bool,
    /// Rate limits: registrations per client network, pushes per endpoint,
    /// per device and per sender network (each a burst and a number per
    /// minute).
    pub register_limit: (u32, u32),
    pub push_limit: (u32, u32),
    pub device_push_limit: (u32, u32),
    pub sender_limit: (u32, u32),
    /// How many connections are served at once.
    pub max_connections: usize,
}

/// Tuta's settings: the most accounts whose streams the relay follows,
/// and Tuta's origin.
pub struct TutaConfig {
    pub most: usize,
    pub origin: String,
}

/// APNs' settings: the key (`.p8`), its id and the team's.
pub struct ApnsConfig {
    pub key: PathBuf,
    pub key_id: String,
    pub team_id: String,
}

/// Delivering to devices' Web Push subscriptions.
pub struct WebPushConfig {
    /// The relay's VAPID key (PKCS #8 PEM); derived from the seal key
    /// without one.
    pub vapid_key: Option<PathBuf>,
    /// RFC 8292's `sub`: a `mailto:` or https URL for push services to
    /// reach the operator.
    pub subject: String,
}

/// FCM's settings: the Firebase project's service account key file, and
/// the project where it isn't the file's.
pub struct FcmConfig {
    pub service_account: PathBuf,
    pub project: Option<String>,
}

/// Gmail's settings.
pub struct GmailConfig {
    /// `projects/<project>/topics/<topic>`.
    pub topic: String,
    /// What the Pub/Sub push subscription's URL carries.
    pub secret: String,
}

/// Whether `topic` is a Pub/Sub topic's full name.
pub fn valid_pubsub_topic(topic: &str) -> bool {
    let parts: Vec<&str> = topic.split('/').collect();
    let plain = |s: &str| {
        !s.is_empty()
            && s.len() <= 255
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.~+%".contains(&b))
    };
    parts.len() == 4
        && parts[0] == "projects"
        && plain(parts[1])
        && parts[2] == "topics"
        && plain(parts[3])
}

/// Reads a 32-byte key in base64 (standard or URL-safe).
pub fn parse_key(text: &str) -> Result<[u8; 32], String> {
    let text = text.trim();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text)
        .or_else(|_| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(text.trim_end_matches('='))
        })
        .map_err(|_| "a seal key must be 32 bytes in base64".to_owned())?;
    bytes
        .try_into()
        .map_err(|_| "a seal key must be 32 bytes in base64".to_owned())
}

/// The origin of `url`: scheme, host and port, without a path. Only https
/// unless `allow_http`.
pub fn parse_origin(url: &str, allow_http: bool) -> Result<String, String> {
    let url = url.trim().trim_end_matches('/');
    let (scheme, rest) = url
        .split_once("://")
        .ok_or("RELAY_PUBLIC_URL must be an absolute URL")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && !(allow_http && scheme == "http") {
        return Err("RELAY_PUBLIC_URL must be https (push senders refuse anything else)".into());
    }
    if rest.is_empty()
        || rest.contains(['/', '?', '#', '@', ' '])
        || !rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-.:[]".contains(&b))
    {
        return Err("RELAY_PUBLIC_URL must be only a scheme and a host (and port)".into());
    }
    Ok(format!("{scheme}://{}", rest.to_ascii_lowercase()))
}

/// The networks proxies are trusted in when RELAY_TRUSTED_PROXIES isn't
/// set: the host itself and private networks.
pub const DEFAULT_TRUSTED_PROXIES: &str =
    "127.0.0.0/8,::1/128,10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,fc00::/7";

/// Reads a comma-separated list of addresses and networks (`a.b.c.d/n`).
pub fn parse_networks(text: &str) -> Result<Vec<(IpAddr, u8)>, String> {
    text.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| {
            let bad = || format!("{t:?} isn't an address or network");
            let (ip, bits) = match t.split_once('/') {
                Some((ip, bits)) => (ip, Some(bits)),
                None => (t, None),
            };
            let ip: IpAddr = ip.parse().map_err(|_| bad())?;
            let max = if ip.is_ipv4() { 32 } else { 128 };
            let bits = match bits {
                Some(b) => b.parse::<u8>().ok().filter(|b| *b <= max).ok_or_else(bad)?,
                None => max,
            };
            Ok((ip, bits))
        })
        .collect()
}

/// Whether `ip` is in the network `(net, bits)`.
pub fn in_network(ip: IpAddr, (net, bits): (IpAddr, u8)) -> bool {
    let ip = match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        v4 => v4,
    };
    let (a, b, len): (u128, u128, u32) = match (ip, net) {
        (IpAddr::V4(a), IpAddr::V4(b)) => (u32::from(a).into(), u32::from(b).into(), 32),
        (IpAddr::V6(a), IpAddr::V6(b)) => (a.into(), b.into(), 128),
        _ => return false,
    };
    let bits = u32::from(bits).min(len);
    if bits == 0 {
        return true;
    }
    let shift = len - bits;
    (a >> shift) == (b >> shift)
}

fn limit(name: &str, default: (u32, u32)) -> Result<(u32, u32), String> {
    match std::env::var(name) {
        Err(_) => Ok(default),
        Ok(v) => {
            let (burst, per_minute) = v
                .split_once('/')
                .ok_or_else(|| format!("{name} must be <burst>/<per minute>"))?;
            let parse = |s: &str| {
                s.trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or_else(|| format!("{name} must be <burst>/<per minute>"))
            };
            Ok((parse(burst)?, parse(per_minute)?))
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        let required = |name: &str| var(name).ok_or_else(|| format!("{name} is required"));
        let listen = var("RELAY_LISTEN")
            .unwrap_or_else(|| "127.0.0.1:8080".into())
            .parse()
            .map_err(|_| "RELAY_LISTEN must be an address and port".to_owned())?;
        let allow_http = var("RELAY_ALLOW_HTTP").as_deref() == Some("1");
        let origin = parse_origin(&required("RELAY_PUBLIC_URL")?, allow_http)?;
        let seal_key = match (var("RELAY_SEAL_KEY"), var("RELAY_SEAL_KEY_FILE")) {
            (Some(key), None) => parse_key(&key)?,
            (None, Some(file)) => {
                parse_key(&std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?)?
            }
            _ => return Err("set one of RELAY_SEAL_KEY or RELAY_SEAL_KEY_FILE".into()),
        };
        let old_seal_keys = var("RELAY_OLD_SEAL_KEYS")
            .map(|v| v.split(',').map(parse_key).collect::<Result<Vec<_>, _>>())
            .transpose()?
            .unwrap_or_default();
        let apns = match var("APNS_KEY_FILE") {
            Some(key) => Some(ApnsConfig {
                key: key.into(),
                key_id: required("APNS_KEY_ID")?,
                team_id: required("APNS_TEAM_ID")?,
            }),
            None => None,
        };
        let topics: Vec<String> = match &apns {
            Some(_) => required("APNS_TOPICS")?,
            None => var("APNS_TOPICS").unwrap_or_default(),
        }
        .split(',')
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect();
        if (apns.is_some() && topics.is_empty())
            || topics.len() > 255
            || topics.iter().any(|t| {
                t.len() > 155
                    || !t
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            })
        {
            return Err("APNS_TOPICS must list bundle IDs, comma-separated".into());
        }
        // Off unless asked for, like every way the relay delivers.
        let webpush = match var("RELAY_WEBPUSH").as_deref() {
            None | Some("0") => None,
            Some("1") => Some(WebPushConfig {
                vapid_key: var("RELAY_VAPID_KEY_FILE").map(Into::into),
                subject: var("RELAY_VAPID_SUBJECT").unwrap_or_else(|| origin.clone()),
            }),
            Some(_) => return Err("RELAY_WEBPUSH must be 0 or 1".into()),
        };
        // The origin stands in where none is set (http only in development).
        if let Some(subject) = var("RELAY_VAPID_SUBJECT")
            && !(subject.starts_with("mailto:") || subject.starts_with("https://"))
        {
            return Err("RELAY_VAPID_SUBJECT must be a mailto: or https URL".into());
        }
        let fcm = var("FCM_SERVICE_ACCOUNT_FILE").map(|file| FcmConfig {
            service_account: file.into(),
            project: var("FCM_PROJECT_ID"),
        });
        let gmail = match var("GMAIL_PUBSUB_TOPIC") {
            None => None,
            Some(topic) => {
                if !valid_pubsub_topic(&topic) {
                    return Err(
                        "GMAIL_PUBSUB_TOPIC must be projects/<project>/topics/<topic>".into(),
                    );
                }
                let secret = match (var("GMAIL_PUSH_SECRET"), var("GMAIL_PUSH_SECRET_FILE")) {
                    (Some(s), None) => s,
                    (None, Some(file)) => {
                        std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?
                    }
                    _ => {
                        return Err(
                            "with GMAIL_PUBSUB_TOPIC, set one of GMAIL_PUSH_SECRET or GMAIL_PUSH_SECRET_FILE"
                                .into(),
                        );
                    }
                };
                let secret = secret.trim().to_owned();
                if secret.len() < 24
                    || !secret
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                {
                    return Err("GMAIL_PUSH_SECRET must be at least 24 letters, digits, '-' or '_' (generate-seal-key | tr -d '+/=')".into());
                }
                Some(GmailConfig { topic, secret })
            }
        };
        let state_dir: Option<PathBuf> = var("RELAY_STATE_DIR").map(Into::into);
        let proton = match var("RELAY_PROTON").as_deref() {
            None | Some("0") => None,
            Some("1") => {
                if state_dir.is_none() {
                    return Err(
                        "RELAY_PROTON needs RELAY_STATE_DIR: the relay keeps the devices it holds connections for"
                            .into(),
                    );
                }
                Some(
                    var("RELAY_PROTON_MAX")
                        .map(|v| {
                            v.parse::<usize>()
                                .map_err(|_| "RELAY_PROTON_MAX must be a number")
                        })
                        .transpose()?
                        .unwrap_or(10_000)
                        .max(1),
                )
            }
            Some(_) => return Err("RELAY_PROTON must be 0 or 1".into()),
        };
        let tuta = match var("RELAY_TUTA").as_deref() {
            None | Some("0") => None,
            Some("1") => {
                if state_dir.is_none() {
                    return Err(
                        "RELAY_TUTA needs RELAY_STATE_DIR: the relay keeps the accounts whose streams it follows"
                            .into(),
                    );
                }
                let most = var("RELAY_TUTA_MAX")
                    .map(|v| {
                        v.parse::<usize>()
                            .map_err(|_| "RELAY_TUTA_MAX must be a number")
                    })
                    .transpose()?
                    .unwrap_or(10_000)
                    .max(1);
                let origin = parse_origin(
                    var("RELAY_TUTA_ORIGIN")
                        .as_deref()
                        .unwrap_or("https://app.tuta.com"),
                    false,
                )
                .map_err(|e| format!("RELAY_TUTA_ORIGIN: {e}"))?;
                Some(TutaConfig { most, origin })
            }
            Some(_) => return Err("RELAY_TUTA must be 0 or 1".into()),
        };
        if apns.is_none() && webpush.is_none() && fcm.is_none() {
            return Err(
                "the relay delivers no way: configure APNs (APNS_KEY_FILE), FCM (FCM_SERVICE_ACCOUNT_FILE) or Web Push (RELAY_WEBPUSH=1)"
                    .into(),
            );
        }
        let tls = match (var("RELAY_TLS_CERT"), var("RELAY_TLS_KEY")) {
            (Some(cert), Some(key)) => Some((cert.into(), key.into())),
            (None, None) => None,
            _ => return Err("set both RELAY_TLS_CERT and RELAY_TLS_KEY, or neither".into()),
        };
        Ok(Self {
            listen,
            origin,
            seal_key,
            old_seal_keys,
            topics,
            apns,
            ca: var("RELAY_CA_FILE")
                .or_else(|| var("APNS_CA_FILE"))
                .map(Into::into),
            webpush,
            fcm,
            gmail,
            proton,
            tuta,
            state_dir,
            tls,
            trust_proxy: var("RELAY_TRUST_PROXY").as_deref() == Some("1"),
            trusted_proxies: parse_networks(
                var("RELAY_TRUSTED_PROXIES")
                    .as_deref()
                    .unwrap_or(DEFAULT_TRUSTED_PROXIES),
            )
            .map_err(|e| format!("RELAY_TRUSTED_PROXIES: {e}"))?,
            allow_sandbox: var("RELAY_ALLOW_SANDBOX").as_deref() == Some("1"),
            register_limit: limit("RELAY_REGISTER_LIMIT", (60, 120))?,
            push_limit: limit("RELAY_PUSH_LIMIT", (30, 120))?,
            device_push_limit: limit("RELAY_DEVICE_PUSH_LIMIT", (60, 240))?,
            sender_limit: limit("RELAY_SENDER_LIMIT", (1000, 6000))?,
            max_connections: var("RELAY_MAX_CONNECTIONS")
                .map(|v| {
                    v.parse::<usize>()
                        .map_err(|_| "RELAY_MAX_CONNECTIONS must be a number")
                })
                .transpose()?
                .unwrap_or(10_000)
                .max(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins_and_keys_are_checked() {
        assert_eq!(
            parse_origin("https://Push.Example.com/", false).unwrap(),
            "https://push.example.com"
        );
        assert_eq!(
            parse_origin("https://push.example.com:8443", false).unwrap(),
            "https://push.example.com:8443"
        );
        assert!(parse_origin("http://push.example.com", false).is_err());
        assert_eq!(
            parse_origin("http://127.0.0.1:8080", true).unwrap(),
            "http://127.0.0.1:8080"
        );
        assert!(parse_origin("https://push.example.com/path", false).is_err());
        assert!(parse_origin("https://user@push.example.com", false).is_err());
        assert!(parse_origin("push.example.com", false).is_err());
        let key = base64::engine::general_purpose::STANDARD.encode([9u8; 32]);
        assert_eq!(parse_key(&key).unwrap(), [9; 32]);
        assert!(parse_key("c2hvcnQ=").is_err());
        assert!(valid_pubsub_topic("projects/my-project/topics/gmail"));
        assert!(!valid_pubsub_topic("projects/p/subscriptions/s"));
        assert!(!valid_pubsub_topic("gmail"));
        assert!(!valid_pubsub_topic("projects//topics/t"));
    }

    #[test]
    fn networks_are_read_and_matched() {
        let nets = parse_networks(DEFAULT_TRUSTED_PROXIES).unwrap();
        let trusted = |ip: &str| nets.iter().any(|n| in_network(ip.parse().unwrap(), *n));
        assert!(trusted("127.0.0.1"));
        assert!(trusted("::1"));
        assert!(trusted("10.1.2.3"));
        assert!(trusted("172.31.255.1"));
        assert!(!trusted("172.32.0.1"));
        assert!(trusted("fd00::5"));
        assert!(trusted("::ffff:192.168.1.1"));
        assert!(!trusted("203.0.113.9"));
        assert!(!trusted("2001:db8::1"));
        assert!(parse_networks("10.0.0.0/33").is_err());
        assert!(parse_networks("nope").is_err());
        assert_eq!(
            parse_networks("192.0.2.1").unwrap(),
            vec![("192.0.2.1".parse().unwrap(), 32)]
        );
    }
}
