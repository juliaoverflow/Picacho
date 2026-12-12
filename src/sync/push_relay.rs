//! Picacho's push relay (relay/ in this repository, for self-hosting
//! only: Pinal doesn't run one, so there is none until Settings →
//! Developer → Config or the build names one): gives a device an endpoint
//! for each account that mail servers can push to (Web Push, RFC 8030;
//! Microsoft Graph's change notifications; Gmail's, through a Cloud Pub/Sub
//! topic), and passes what they push on to the device the way it registered
//! (`Transport`): Apple's push service on iPhones and iPads, the device's
//! own Web Push subscription (a UnifiedPush distributor's endpoint) on
//! Android and Linux, or Firebase Cloud Messaging (Android, and Picacho's
//! own FCM connection on desktops without a distributor).
//!
//! What the relay learns: how the device is reached (its APNs or FCM token,
//! or its push service's endpoint), the app's random name for each
//! account's registration (never the account), the server's VAPID key where
//! it signs its pushes, when pushes arrive, and for Gmail the account's
//! address (Gmail's notifications name only that), and for Tuta the
//! account's push identifier and user id (with which it follows Tuta's
//! notification stream). JMAP's pushes are encrypted to this device's keys
//! (RFC 8291): the relay can't read them. It keeps nothing but Gmail's,
//! Proton's and Tuta's registrations; each other endpoint carries its own
//! registration, sealed with the relay's key.
use anyhow::{Context, Result, bail, ensure};
use std::io::Read;
use std::time::Duration;

/// How long a request to the relay may take.
const TIMEOUT: Duration = Duration::from_secs(20);
/// The most of the relay's answer read.
const MOST: u64 = 16 * 1024;
/// Endpoints longer than this aren't taken (the relay's are at most a
/// little over 2 KiB, carrying a device's own Web Push endpoint).
const LONGEST_ENDPOINT: usize = 2400;
/// The path the relay's endpoints have, before their token.
const PUSH_PATH: &str = "/v1/push/";

/// What pushes to an endpoint.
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
    /// Gmail's notifications, through the relay's Cloud Pub/Sub topic.
    #[serde(rename = "gmail")]
    Gmail,
    /// Proton's pushes, through an FCM connection the relay holds for this
    /// device (`Registration::credentials`).
    #[serde(rename = "proton")]
    Proton,
    /// Tuta's notification stream, which the relay follows for the account
    /// (`Registration::tuta`).
    #[serde(rename = "tuta")]
    Tuta,
}

/// How the relay reaches the device.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Transport<'a> {
    /// Apple's push service: the device's token (hexadecimal), the app's
    /// bundle ID, and whether the app was signed for development (APNs'
    /// sandbox).
    Apns {
        device_token: &'a str,
        topic: &'a str,
        sandbox: bool,
    },
    /// The device's own Web Push subscription (a UnifiedPush distributor's
    /// endpoint), with this installation's keys (RFC 8291, base64url).
    WebPush {
        endpoint: &'a str,
        p256dh: &'a str,
        auth: &'a str,
    },
    /// Firebase Cloud Messaging: the app's registration token.
    Fcm { token: &'a str },
}

/// One registration with the relay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registration<'a> {
    pub transport: Transport<'a>,
    /// The app's random name for the account's registration.
    pub instance: &'a str,
    /// The account server's VAPID key, where it signs its pushes (RFC 9749).
    pub vapid: Option<&'a str>,
    pub kind: Kind,
    /// Gmail: the account's address (what Gmail's notifications name).
    pub account: Option<&'a str>,
    /// Proton: this device's FCM check-in (Android ID, security token),
    /// with which the relay logs in to FCM for it.
    pub credentials: Option<(u64, u64)>,
    /// Tuta: the account's notification stream.
    pub tuta: Option<&'a crate::sync::tuta::Sse>,
}

/// What the relay gave for a registration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Registered {
    /// The endpoint the account's server is to push to (for Gmail, the
    /// registration's name, which `unregister` takes).
    pub endpoint: String,
    /// Gmail: the Pub/Sub topic to have Gmail push to.
    pub topic: Option<String>,
}

/// What a relay serves (`GET /v1/info`).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub struct Info {
    /// "apns", "webpush", "fcm".
    #[serde(default)]
    pub transports: Vec<String>,
    /// "webpush", "graph", "gmail".
    #[serde(default)]
    pub kinds: Vec<String>,
    /// The relay's VAPID key, for the device's distributor.
    #[serde(default)]
    pub vapid: Option<String>,
    #[serde(default)]
    pub gmail_topic: Option<String>,
    /// The Tuta deployment whose streams it follows.
    #[serde(default)]
    pub tuta_origin: Option<String>,
}

impl Info {
    pub fn delivers(&self, transport: &str) -> bool {
        self.transports.iter().any(|t| t == transport)
    }

    pub fn takes(&self, kind: Kind) -> bool {
        let name = match kind {
            Kind::WebPush => "webpush",
            Kind::Graph => "graph",
            Kind::Gmail => "gmail",
            Kind::Proton => "proton",
            Kind::Tuta => "tuta",
        };
        // Tuta's only for the deployment Picacho talks to.
        let deployment = kind != Kind::Tuta
            || self.tuta_origin.as_deref().map(|o| o.trim_end_matches('/'))
                == Some(crate::sync::tuta::api_origin().as_str());
        deployment && self.kinds.iter().any(|k| k == name)
    }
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

/// The relay configured (Settings → Developer → Config, else the build's),
/// or `None` where there is none (the default: the relay is self-hosted
/// only), it was turned off (saved empty) or isn't a relay's address.
pub fn configured() -> Option<String> {
    let relay = crate::sync::app_config::get("PICACHO_PUSH_RELAY")?;
    relay_origin(&relay).is_ok().then_some(relay)
}

/// Whether `token` is an APNs device token in hexadecimal.
pub fn valid_device_token(token: &str) -> bool {
    (32..=200).contains(&token.len())
        && token.len().is_multiple_of(2)
        && token.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Checks the endpoint the relay gave: on the relay's own origin, under
/// its push path, and plainly made.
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

/// Whether `topic` is a Pub/Sub topic's full name.
fn valid_topic(topic: &str) -> bool {
    let parts: Vec<&str> = topic.split('/').collect();
    parts.len() == 4
        && parts[0] == "projects"
        && parts[2] == "topics"
        && [parts[1], parts[3]].iter().all(|p| {
            !p.is_empty()
                && p.len() <= 255
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.~+%".contains(&b))
        })
}

/// An HTTP client for the relay at `origin`: what it's sent goes to its own
/// host only.
fn client(origin: &url::Url) -> Result<reqwest::blocking::Client> {
    let tls = crate::sync::trust::connector()?;
    Ok(crate::sync::trust::http_client_public(tls)
        .timeout(TIMEOUT)
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .https_only(origin.scheme() == "https")
        .build()?)
}

/// The answer's body, or why the relay refused.
fn answer(response: reqwest::blocking::Response, what: &str) -> Result<Vec<u8>> {
    let status = response.status();
    let mut body = Vec::new();
    response.take(MOST).read_to_end(&mut body)?;
    if !status.is_success() {
        let reason = String::from_utf8_lossy(&body);
        let reason: String = reason.trim().chars().take(200).collect();
        bail!("the push relay refused the {what} ({status}): {reason}");
    }
    Ok(body)
}

/// What the relay at `relay` serves.
pub fn info(relay: &str) -> Result<Info> {
    let origin = relay_origin(relay)?;
    let response = client(&origin)?
        .get(origin.join("v1/info")?)
        .send()
        .context("couldn't reach the push relay")?;
    let body = answer(response, "request")?;
    let info: Info =
        serde_json::from_slice(&body).context("the push relay's answer is malformed")?;
    if let Some(vapid) = &info.vapid {
        ensure!(
            crate::sync::webpush::application_server_key(vapid).is_some(),
            "the push relay's VAPID key is malformed"
        );
    }
    Ok(info)
}

/// Registers with the relay at `relay`, returning the account's endpoint.
pub fn register(relay: &str, registration: &Registration<'_>) -> Result<Registered> {
    let origin = relay_origin(relay)?;
    let mut body = serde_json::json!({
        "instance": registration.instance,
        "vapid": registration.vapid,
        "kind": registration.kind,
    });
    match &registration.transport {
        Transport::Apns {
            device_token,
            topic,
            sandbox,
        } => {
            ensure!(
                valid_device_token(device_token),
                "the device's push token is malformed"
            );
            body["transport"] = "apns".into();
            body["device_token"] = (*device_token).into();
            body["topic"] = (*topic).into();
            body["sandbox"] = (*sandbox).into();
        }
        Transport::WebPush {
            endpoint,
            p256dh,
            auth,
        } => {
            ensure!(
                endpoint.starts_with("https://") && endpoint.len() <= 1024,
                "the device's push endpoint isn't one the relay takes"
            );
            body["transport"] = "webpush".into();
            body["endpoint"] = (*endpoint).into();
            body["p256dh"] = (*p256dh).into();
            body["auth"] = (*auth).into();
        }
        Transport::Fcm { token } => {
            ensure!(
                (16..=512).contains(&token.len()),
                "the FCM token is malformed"
            );
            body["transport"] = "fcm".into();
            body["token"] = (*token).into();
        }
    }
    if registration.kind == Kind::Gmail {
        body["account"] = registration
            .account
            .context("a Gmail registration names its account")?
            .into();
    }
    if registration.kind == Kind::Proton {
        let (android_id, security_token) = registration
            .credentials
            .context("a Proton registration gives the device's FCM credentials")?;
        body["android_id"] = android_id.to_string().into();
        body["security_token"] = security_token.to_string().into();
    }
    if registration.kind == Kind::Tuta {
        body["tuta"] = serde_json::to_value(
            registration
                .tuta
                .context("a Tuta registration gives the account's stream")?,
        )?;
    }
    let response = client(&origin)?
        .post(origin.join("v1/register")?)
        .json(&body)
        .send()
        .context("couldn't reach the push relay")?;
    let body = answer(response, "registration")?;
    let answer: serde_json::Value =
        serde_json::from_slice(&body).context("the push relay's answer is malformed")?;
    let endpoint = answer["endpoint"]
        .as_str()
        .context("the push relay gave no endpoint")?;
    let topic = match registration.kind {
        Kind::Gmail => {
            let topic = answer["topic"]
                .as_str()
                .context("the push relay gave no topic for Gmail")?;
            ensure!(
                valid_topic(topic),
                "the push relay's Gmail topic is malformed"
            );
            Some(topic.to_owned())
        }
        _ => None,
    };
    Ok(Registered {
        endpoint: checked_endpoint(&origin, endpoint)?,
        topic,
    })
}

/// Drops a Gmail registration (`endpoint`, for `account`) from the relay:
/// the others keep nothing there.
pub fn unregister(relay: &str, endpoint: &str, account: &str) -> Result<()> {
    let origin = relay_origin(relay)?;
    let endpoint = checked_endpoint(&origin, endpoint)?;
    let response = client(&origin)?
        .post(origin.join("v1/unregister")?)
        .json(&serde_json::json!({ "endpoint": endpoint, "account": account }))
        .send()
        .context("couldn't reach the push relay")?;
    answer(response, "request").map(drop)
}

/// Drops a Tuta registration (`endpoint`, for the push identifier
/// `identifier`) from the relay: its stream there closes.
pub fn unregister_tuta(relay: &str, endpoint: &str, identifier: &str) -> Result<()> {
    let origin = relay_origin(relay)?;
    let endpoint = checked_endpoint(&origin, endpoint)?;
    let response = client(&origin)?
        .post(origin.join("v1/unregister")?)
        .json(&serde_json::json!({ "endpoint": endpoint, "tuta_identifier": identifier }))
        .send()
        .context("couldn't reach the push relay")?;
    // Already gone is as good.
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(());
    }
    answer(response, "request").map(drop)
}

/// Drops this device's Proton registration from the relay (its FCM
/// connection there closes).
pub fn unregister_proton(relay: &str, android_id: u64, security_token: u64) -> Result<()> {
    let origin = relay_origin(relay)?;
    let response = client(&origin)?
        .post(origin.join("v1/unregister")?)
        .json(&serde_json::json!({
            "android_id": android_id.to_string(),
            "security_token": security_token.to_string(),
        }))
        .send()
        .context("couldn't reach the push relay")?;
    // Already gone is as good.
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(());
    }
    answer(response, "request").map(drop)
}

/// What the relay passed on, as a Web Push or FCM delivery carries it
/// (`{"v": 1, "i": <instance>, "b": <message>}`, or `"x"` where the
/// message didn't fit): the instance, and the message where there was one.
pub fn read_delivery(json: &[u8]) -> Result<(String, Option<Vec<u8>>)> {
    use base64::Engine as _;
    ensure!(json.len() <= 8 * 1024, "the push is too large");
    let v: serde_json::Value = serde_json::from_slice(json).context("the push is malformed")?;
    ensure!(
        v.get("v").is_none_or(|v| v == 1),
        "the push is of a version this Picacho doesn't read"
    );
    let instance = v["i"].as_str().context("the push names no account")?;
    ensure!(
        (1..=64).contains(&instance.len())
            && instance
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "the push's account is malformed"
    );
    let body = match v["b"].as_str() {
        Some(b) if !b.is_empty() && v.get("x").is_none() => Some(
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(b.trim_end_matches('='))
                .context("the push's message is malformed")?,
        ),
        _ => None,
    };
    Ok((instance.to_owned(), body))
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
            transport: Transport::Apns {
                device_token: token,
                topic: "tech.pinal.picacho",
                sandbox: true,
            },
            instance: "inst-1",
            vapid: Some("BKey"),
            kind: Kind::WebPush,
            account: None,
            credentials: None,
            tuta: None,
        }
    }

    #[test]
    fn registers_and_takes_only_the_relays_endpoints() {
        let token = "ab".repeat(32);
        let (address, served) = relay("200 OK", |address| {
            serde_json::json!({ "endpoint": format!("{address}/v1/push/sealed-Token_1") })
                .to_string()
        });
        let registered = register(&address, &registration(&token)).unwrap();
        assert_eq!(
            registered.endpoint,
            format!("{address}/v1/push/sealed-Token_1")
        );
        assert_eq!(registered.topic, None);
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
        assert_eq!(body["transport"], "apns");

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

    #[test]
    fn gmail_and_other_transports_register() {
        let (address, served) = relay("200 OK", |address| {
            serde_json::json!({
                "endpoint": format!("{address}/v1/push/sealed"),
                "topic": "projects/picacho/topics/gmail",
            })
            .to_string()
        });
        let registered = register(
            &address,
            &Registration {
                transport: Transport::WebPush {
                    endpoint: "https://up.example/abc",
                    p256dh: "BP256",
                    auth: "AUTH",
                },
                instance: "inst-2",
                vapid: None,
                kind: Kind::Gmail,
                account: Some("someone@gmail.com"),
                credentials: None,
                tuta: None,
            },
        )
        .unwrap();
        assert_eq!(
            registered.topic.as_deref(),
            Some("projects/picacho/topics/gmail")
        );
        let sent = served.join().unwrap();
        let body: serde_json::Value =
            serde_json::from_str(&sent[sent.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!(body["transport"], "webpush");
        assert_eq!(body["endpoint"], "https://up.example/abc");
        assert_eq!(body["kind"], "gmail");
        assert_eq!(body["account"], "someone@gmail.com");
        assert!(body.get("device_token").is_none());
        // A topic that isn't one is refused.
        let (address, served) = relay("200 OK", |address| {
            serde_json::json!({ "endpoint": format!("{address}/v1/push/s"), "topic": "evil" })
                .to_string()
        });
        let fcm = Registration {
            transport: Transport::Fcm {
                token: "fcm-token-1234567890",
            },
            instance: "i",
            vapid: None,
            kind: Kind::Gmail,
            account: Some("a@b.c"),
            credentials: None,
            tuta: None,
        };
        assert!(register(&address, &fcm).is_err());
        served.join().unwrap();
        // Gmail's registrations name their account.
        assert!(
            register(
                "http://127.0.0.1:9",
                &Registration {
                    account: None,
                    ..fcm.clone()
                }
            )
            .is_err()
        );
    }

    #[test]
    fn tuta_registrations_carry_the_stream() {
        let (address, served) = relay("200 OK", |address| {
            serde_json::json!({ "endpoint": format!("{address}/v1/push/sealed") }).to_string()
        });
        let sse = crate::sync::tuta::Sse {
            identifier: "abc".into(),
            body: r#"{"1354":"abc"}"#.into(),
            version: 160,
            client: "300.1.0".into(),
            platform: 1,
        };
        let tuta = Registration {
            transport: Transport::Fcm {
                token: "fcm-token-1234567890",
            },
            instance: "i",
            vapid: None,
            kind: Kind::Tuta,
            account: None,
            credentials: None,
            tuta: Some(&sse),
        };
        register(&address, &tuta).unwrap();
        let sent = served.join().unwrap();
        let body: serde_json::Value =
            serde_json::from_str(&sent[sent.find("\r\n\r\n").unwrap() + 4..]).unwrap();
        assert_eq!(body["kind"], "tuta");
        assert_eq!(body["tuta"]["identifier"], "abc");
        assert_eq!(body["tuta"]["body"], r#"{"1354":"abc"}"#);
        assert_eq!(body["tuta"]["version"], 160);
        // Without it, nothing is sent.
        assert!(register("http://127.0.0.1:9", &Registration { tuta: None, ..tuta }).is_err());
        // Taken only from a relay that follows Tuta's own deployment.
        let mut info = Info {
            kinds: vec!["tuta".into()],
            tuta_origin: Some(format!("{}/", crate::sync::tuta::api_origin())),
            ..Default::default()
        };
        assert!(info.takes(Kind::Tuta));
        info.tuta_origin = Some("https://tuta.test".into());
        assert!(!info.takes(Kind::Tuta));
    }

    #[test]
    fn deliveries_are_read() {
        use base64::Engine as _;
        let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode([1, 2, 3]);
        assert_eq!(
            read_delivery(format!(r#"{{"v":1,"i":"abc","b":"{b}"}}"#).as_bytes()).unwrap(),
            ("abc".into(), Some(vec![1, 2, 3]))
        );
        assert_eq!(
            read_delivery(br#"{"v":1,"i":"abc","x":1}"#).unwrap(),
            ("abc".into(), None)
        );
        assert!(read_delivery(br#"{"v":2,"i":"abc"}"#).is_err());
        assert!(read_delivery(br#"{"v":1,"i":"a b"}"#).is_err());
        assert!(read_delivery(b"nope").is_err());
        assert!(valid_topic("projects/p/topics/t"));
        assert!(!valid_topic("projects/p/topics/"));
    }
}
