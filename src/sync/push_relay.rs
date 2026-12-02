//! Picacho's push relay (relay/ in this repository; Pinal runs one at
//! `https://push.pinal.tech`, Settings → Developer → Config names
//! another): gives an iPhone or iPad a Web Push endpoint (RFC 8030) for
//! each account, and passes the account server's pushes on to it through
//! APNs. iOS has no push service an app can choose, as Android has
//! UnifiedPush's distributors.
//!
//! What the relay learns: the device's APNs token, the app's random name
//! for each account's registration (never the account), the server's VAPID
//! key where it signs its pushes, and when pushes arrive. The pushes
//! themselves are encrypted to this device's keys (RFC 8291): the relay
//! can't read them. It keeps nothing; each endpoint carries its own
//! registration, sealed with the relay's key.
use anyhow::{Context, Result, bail, ensure};
use std::io::Read;
use std::time::Duration;

/// How long registering may take.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
const TIMEOUT: Duration = Duration::from_secs(20);
/// The most of the relay's answer read.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
const MOST: u64 = 16 * 1024;
/// Endpoints longer than this aren't taken (the relay's are ~300 bytes).
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
const LONGEST_ENDPOINT: usize = 1024;
/// The path the relay's endpoints have, before their token.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
const PUSH_PATH: &str = "/v1/push/";

/// What pushes to an endpoint.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// A Web Push sender (RFC 8030): a JMAP server.
    #[default]
    #[serde(rename = "webpush")]
    WebPush,
    /// Microsoft Graph's change notifications (a subscription's
    /// `notificationUrl`).
    #[serde(rename = "graph")]
    Graph,
}

/// One registration with the relay.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration<'a> {
    /// The device's APNs token, in hexadecimal.
    pub device_token: &'a str,
    /// The app's bundle ID (APNs' topic).
    pub topic: &'a str,
    /// The app was signed for development: APNs' sandbox.
    pub sandbox: bool,
    /// The app's random name for the account's registration.
    pub instance: &'a str,
    /// The account server's VAPID key, where it signs its pushes (RFC 9749).
    pub vapid: Option<&'a str>,
    pub kind: Kind,
}

/// The relay's origin from its address: https (http only for a relay on
/// this device, in development), and nothing after the host and port.
pub fn relay_origin(relay: &str) -> Result<url::Url> {
    let url = url::Url::parse(relay.trim()).context("not an address")?;
    let local = matches!(url.host(), Some(url::Host::Ipv4(ip)) if ip.is_loopback())
        || matches!(url.host(), Some(url::Host::Ipv6(ip)) if ip.is_loopback())
        || url.host_str() == Some("localhost");
    ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && local),
        "the push relay must be https"
    );
    ensure!(
        url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
            && matches!(url.path(), "" | "/"),
        "the push relay's address must be only its host"
    );
    Ok(url)
}

/// Pinal's relay, used where nothing else is configured.
pub const PINAL_RELAY: &str = "https://push.pinal.tech";

/// The relay configured (Settings → Developer → Config, else the build's,
/// else Pinal's), or `None` where it was turned off (saved empty) or isn't
/// a relay's address.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn configured() -> Option<String> {
    use crate::sync::app_config::{Source, resolve};
    let relay = match resolve("PICACHO_PUSH_RELAY") {
        (Some(relay), _) => relay,
        (None, Source::Settings) => return None,
        (None, Source::Default) => PINAL_RELAY.to_owned(),
    };
    relay_origin(&relay).is_ok().then_some(relay)
}

/// Whether `token` is an APNs device token in hexadecimal.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn valid_device_token(token: &str) -> bool {
    (32..=200).contains(&token.len())
        && token.len().is_multiple_of(2)
        && token.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Checks the endpoint the relay gave: on the relay's own origin, under
/// its push path, and plainly made.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
fn checked_endpoint(relay: &url::Url, endpoint: &str) -> Result<String> {
    ensure!(
        endpoint.len() <= LONGEST_ENDPOINT,
        "the relay's endpoint is too long"
    );
    let url = url::Url::parse(endpoint).context("the relay's endpoint isn't an address")?;
    ensure!(
        url.origin() == relay.origin(),
        "the relay gave an endpoint elsewhere"
    );
    let token = url
        .path()
        .strip_prefix(PUSH_PATH)
        .context("the relay's endpoint isn't a push endpoint")?;
    ensure!(
        !token.is_empty()
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            && url.query().is_none()
            && url.fragment().is_none(),
        "the relay's endpoint is malformed"
    );
    Ok(url.to_string())
}

/// Registers with the relay at `relay`, returning the account's endpoint.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn register(relay: &str, registration: &Registration<'_>) -> Result<String> {
    let origin = relay_origin(relay)?;
    ensure!(
        valid_device_token(registration.device_token),
        "the device's push token is malformed"
    );
    let tls = crate::sync::trust::connector()?;
    let http = crate::sync::trust::http_client_public(tls)
        .timeout(TIMEOUT)
        .connect_timeout(Duration::from_secs(10))
        // The device token goes to the relay's own host only.
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .https_only(origin.scheme() == "https")
        .build()?;
    let url = origin.join("v1/register")?;
    let response = http
        .post(url)
        .json(&serde_json::json!({
            "device_token": registration.device_token,
            "topic": registration.topic,
            "sandbox": registration.sandbox,
            "instance": registration.instance,
            "vapid": registration.vapid,
            "kind": registration.kind,
        }))
        .send()
        .context("couldn't reach the push relay")?;
    let status = response.status();
    let mut body = Vec::new();
    response.take(MOST).read_to_end(&mut body)?;
    if !status.is_success() {
        let reason = String::from_utf8_lossy(&body);
        let reason: String = reason.trim().chars().take(200).collect();
        bail!("the push relay refused the registration ({status}): {reason}");
    }
    let answer: serde_json::Value =
        serde_json::from_slice(&body).context("the push relay's answer is malformed")?;
    let endpoint = answer["endpoint"]
        .as_str()
        .context("the push relay gave no endpoint")?;
    checked_endpoint(&origin, endpoint)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn relays_and_endpoints_are_checked() {
        assert!(relay_origin("https://push.example").is_ok());
        assert!(relay_origin("https://push.example/").is_ok());
        assert!(relay_origin("http://push.example").is_err());
        assert!(relay_origin("http://127.0.0.1:8080").is_ok());
        assert!(relay_origin("http://[::1]:8080").is_ok());
        assert!(relay_origin("https://push.example/x").is_err());
        assert!(relay_origin("https://u:p@push.example").is_err());
        assert!(relay_origin("https://push.example/?q").is_err());
        assert!(relay_origin("push.example").is_err());
        let relay = relay_origin("https://push.example").unwrap();
        assert!(checked_endpoint(&relay, "https://push.example/v1/push/AbC-_1").is_ok());
        assert!(checked_endpoint(&relay, "https://evil.example/v1/push/AbC").is_err());
        assert!(checked_endpoint(&relay, "http://push.example/v1/push/AbC").is_err());
        assert!(checked_endpoint(&relay, "https://push.example/v1/other/AbC").is_err());
        assert!(checked_endpoint(&relay, "https://push.example/v1/push/").is_err());
        assert!(checked_endpoint(&relay, "https://push.example/v1/push/a%20b").is_err());
        assert!(checked_endpoint(&relay, "https://push.example/v1/push/a?x=1").is_err());
        let long = format!(
            "https://push.example/v1/push/{}",
            "a".repeat(LONGEST_ENDPOINT)
        );
        assert!(checked_endpoint(&relay, &long).is_err());
        assert!(relay_origin(PINAL_RELAY).is_ok());
        assert!(valid_device_token(&"ab".repeat(32)));
        assert!(!valid_device_token("abc"));
        assert!(!valid_device_token(&"zz".repeat(32)));
    }

    /// A relay on this computer that answers one request with `status`
    /// and what `answer` makes of its address, and hands back what it was
    /// sent.
    pub(crate) fn relay(
        status: &'static str,
        answer: impl FnOnce(&str) -> String,
    ) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let answer = answer(&address);
        let served = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                head.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let mut stream = stream;
            write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}",
                answer.len()
            )
            .unwrap();
            format!("{head}{}", String::from_utf8(body).unwrap())
        });
        (address, served)
    }

    fn registration(token: &str) -> Registration<'_> {
        Registration {
            device_token: token,
            topic: "tech.pinal.picacho",
            sandbox: true,
            instance: "inst-1",
            vapid: Some("BKey"),
            kind: Kind::WebPush,
        }
    }

    #[test]
    fn registers_and_takes_only_the_relays_endpoints() {
        let token = "ab".repeat(32);
        let (address, served) = relay("200 OK", |address| {
            serde_json::json!({ "endpoint": format!("{address}/v1/push/sealed-Token_1") })
                .to_string()
        });
        let endpoint = register(&address, &registration(&token)).unwrap();
        assert_eq!(endpoint, format!("{address}/v1/push/sealed-Token_1"));
        let sent = served.join().unwrap();
        assert!(sent.starts_with("POST /v1/register "));
        let body: serde_json::Value =
            serde_json::from_str(&sent[sent.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!(body["device_token"], token.as_str());
        assert_eq!(body["topic"], "tech.pinal.picacho");
        assert_eq!(body["instance"], "inst-1");
        assert_eq!(body["sandbox"], true);
        assert_eq!(body["vapid"], "BKey");
        assert_eq!(body["kind"], "webpush");

        // An endpoint elsewhere is refused.
        let (address, served) = relay("200 OK", |_| {
            serde_json::json!({ "endpoint": "https://elsewhere.example/v1/push/x" }).to_string()
        });
        assert!(register(&address, &registration(&token)).is_err());
        served.join().unwrap();
        // A refusal says why.
        let (address, served) = relay("403 Forbidden", |_| {
            "this relay doesn't serve that app".into()
        });
        let e = register(&address, &registration(&token)).unwrap_err();
        assert!(format!("{e:#}").contains("403"));
        served.join().unwrap();
        // A malformed token never leaves the device.
        assert!(register("http://127.0.0.1:9", &registration("xyz")).is_err());
    }
}
