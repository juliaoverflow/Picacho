//! The relay's settings, from its environment (see relay/README.md).
use base64::Engine as _;
use std::net::SocketAddr;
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
    /// The bundle IDs apps may register with (APNs topics).
    pub topics: Vec<String>,
    /// The APNs key (`.p8`), its id and the team's.
    pub apns_key: PathBuf,
    pub apns_key_id: String,
    pub apns_team_id: String,
    /// Further roots to trust for APNs (PEM), besides the system's.
    pub apns_ca: Option<PathBuf>,
    /// Serves HTTPS itself with this certificate chain and key (PEM);
    /// otherwise plain HTTP, behind a proxy that terminates TLS.
    pub tls: Option<(PathBuf, PathBuf)>,
    /// Takes the client's address from the proxy's X-Forwarded-For.
    pub trust_proxy: bool,
    /// Rate limits: registrations per client address, pushes per endpoint
    /// (each a burst and a number per minute).
    pub register_limit: (u32, u32),
    pub push_limit: (u32, u32),
    /// How many connections are served at once.
    pub max_connections: usize,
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
        let topics: Vec<String> = required("APNS_TOPICS")?
            .split(',')
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .collect();
        if topics.is_empty()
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
            apns_key: required("APNS_KEY_FILE")?.into(),
            apns_key_id: required("APNS_KEY_ID")?,
            apns_team_id: required("APNS_TEAM_ID")?,
            apns_ca: var("APNS_CA_FILE").map(Into::into),
            tls,
            trust_proxy: var("RELAY_TRUST_PROXY").as_deref() == Some("1"),
            register_limit: limit("RELAY_REGISTER_LIMIT", (60, 120))?,
            push_limit: limit("RELAY_PUSH_LIMIT", (30, 120))?,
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
    }
}
