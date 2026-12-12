//! The relay's HTTP API.
//!
//! - `POST /v1/register` (the app): where the device is reached (`"transport":
//!   "apns"` with `device_token`, `topic` and `sandbox`; `"webpush"` with the
//!   device's own `endpoint`, `p256dh` and `auth`; `"fcm"` with its `token`),
//!   `instance`, `vapid` and `kind` → `{"endpoint"}`, a push endpoint for that
//!   registration (sealed, see `seal`): Web Push's, a Microsoft Graph
//!   subscription's `notificationUrl` (`"kind": "graph"`), or for Gmail
//!   (`"kind": "gmail"`, with the mailbox's `account`) a registration that
//!   Gmail's Pub/Sub pushes reach, with the `topic` the app has Gmail
//!   push to.
//!   With `"kind": "proton"` and the device's FCM `android_id` and
//!   `security_token`, the relay holds an FCM connection for the device and
//!   passes Proton's pushes to it on (`proton`).
//!   With `"kind": "tuta"` and the account's notification stream (`tuta`:
//!   its `identifier`, `body`, `version`, `client` and `platform`), the
//!   relay follows Tuta's stream and passes each notification on as a bare
//!   "check the account" (`tuta`).
//! - `POST /v1/unregister` (the app): `{"endpoint", "account"}` drops a
//!   Gmail registration, `{"android_id", "security_token"}` a Proton one,
//!   `{"endpoint", "tuta_identifier"}` a Tuta one (others keep nothing to
//!   drop).
//! - `GET /v1/info`: the transports and kinds the relay serves, its VAPID
//!   key for devices' push services, Gmail's topic, and the Tuta origin
//!   whose streams it follows.
//! - `POST /v1/push/<token>` (the push sender, RFC 8030 §5): the encrypted
//!   message, passed on to the device. `201 Created` once the device's push
//!   service took it; `404` for an endpoint this relay didn't make, `410`
//!   once the device no longer takes pushes (RFC 8030 §6.2: the sender then
//!   drops the subscription), `401`/`403` for pushes not signed with the
//!   subscription's VAPID key, `413` for bodies over 4096 bytes, `429`
//!   when the endpoint sends too many. For Graph: its validation request
//!   (`?validationToken=`) has the token echoed as plain text; a change
//!   notification is answered `202 Accepted` at once (Graph wants an answer
//!   within three seconds) and passed on as a bare "check the account".
//! - `POST /v1/gmail?secret=<secret>` (a Cloud Pub/Sub push subscription):
//!   Gmail's notification, passed on as a bare "check the account" to every
//!   registration for the address it names; `204` once read.
//! - `GET /healthz`: `ok`.
//!
//! Nothing is kept but Gmail's, Proton's and Tuta's registrations
//! (`gmail`, `proton`, `tuta`): neither the other
//! registrations (they're in the endpoints) nor the messages (the device's
//! push service holds what waits for it). The log names endpoints by a
//! fingerprint, never by their token.
use crate::config::in_network;
use crate::deliver::{Deliver, Delivery, Outcome};
use crate::gmail::{self, Gmail};
use crate::limit::{Limiter, network_of};
use crate::mcs::Credentials;
use crate::proton::Proton;
use crate::seal::{self, AUTH_LEN, Kind, Registration, Sealer, Target, Topic, Transport};
use crate::tuta::{self, Tuta};
use crate::{vapid, webpush};
use base64::Engine as _;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Body;
use hyper::{Method, Request, Response, StatusCode};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The largest registration request read.
const MAX_REGISTER: usize = 4096;
/// How long reading a request's body may take.
const BODY_TIMEOUT: Duration = Duration::from_secs(10);
/// The path pushes are sent to, before the endpoint's token.
pub const PUSH_PATH: &str = "/v1/push/";
/// The largest Graph notification read (and dropped: nothing in it is
/// passed on).
const MAX_GRAPH_BODY: usize = 256 * 1024;
/// The longest Graph validation token echoed.
const MAX_VALIDATION_TOKEN: usize = 1024;
/// How many Graph notifications may be on their way to APNs at once.
const GRAPH_DELIVERIES: usize = 1024;
/// How many Web Push messages may be on their way to APNs at once.
const PUSH_DELIVERIES: usize = 2048;
/// Pushes refused for their VAPID signature, per sender network: a burst
/// and a number per minute. Counted apart from the endpoint's pushes, so
/// that unsigned pushes can't use up a subscription's allowance.
const REFUSED_LIMIT: (u32, u32) = (30, 60);

/// The relay's state, shared by every connection.
pub struct Relay<D> {
    origin: String,
    topics: Vec<String>,
    sealer: Sealer,
    deliver: Arc<D>,
    gmail: Option<Arc<Gmail>>,
    proton: Option<Arc<Proton<D>>>,
    tuta: Option<Arc<Tuta<D>>>,
    /// Graph's notifications are passed on after they're answered.
    deliveries: Arc<tokio::sync::Semaphore>,
    /// Web Push messages on their way to APNs.
    push_deliveries: tokio::sync::Semaphore,
    trust_proxy: bool,
    trusted_proxies: Vec<(IpAddr, u8)>,
    allow_sandbox: bool,
    /// Per client network.
    registrations: Limiter<IpAddr>,
    /// Per endpoint.
    pushes: Limiter<[u8; 16]>,
    /// Per device (whatever its endpoints).
    device_pushes: Limiter<[u8; 16]>,
    /// Per sender network.
    senders: Limiter<IpAddr>,
    /// Per sender network, pushes refused for their VAPID signature.
    refused: Limiter<IpAddr>,
}

/// What a relay is made with, apart from its sender.
pub struct Settings {
    pub origin: String,
    /// The bundle IDs apps may register with APNs for (none without APNs).
    pub topics: Vec<String>,
    pub seal_key: [u8; 32],
    pub old_seal_keys: Vec<[u8; 32]>,
    pub trust_proxy: bool,
    pub trusted_proxies: Vec<(IpAddr, u8)>,
    pub allow_sandbox: bool,
    pub register_limit: (u32, u32),
    pub push_limit: (u32, u32),
    pub device_push_limit: (u32, u32),
    pub sender_limit: (u32, u32),
    /// Gmail's pushes, where the relay takes them.
    pub gmail: Option<Gmail>,
    /// Proton's pushes, where the relay takes them.
    pub proton: Option<ProtonSettings>,
    /// Tuta's, where the relay takes them.
    pub tuta: Option<TutaSettings>,
}

/// How the relay follows Tuta's notification streams.
pub struct TutaSettings {
    /// Where the registrations are kept.
    pub state_dir: std::path::PathBuf,
    /// Accounts it follows streams for, at most.
    pub most: usize,
    pub client: tuta::Client,
    /// Tuta's origin.
    pub origin: String,
}

/// How the relay holds FCM connections for Proton's pushes.
pub struct ProtonSettings {
    /// Where the registrations are kept.
    pub state_dir: std::path::PathBuf,
    /// Devices it holds connections for, at most.
    pub most: usize,
    pub tls: tokio_rustls::TlsConnector,
    /// Where FCM is reached.
    pub address: (String, u16),
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterRequest {
    /// "apns" (the default), "webpush" or "fcm".
    #[serde(default)]
    transport: Option<String>,
    /// APNs: the device token (hexadecimal), the app's bundle ID, and its
    /// environment.
    #[serde(default)]
    device_token: Option<String>,
    #[serde(default)]
    topic: Option<String>,
    #[serde(default)]
    sandbox: bool,
    /// Web Push: the device's subscription (RFC 8030, its keys RFC 8291).
    #[serde(default)]
    endpoint: Option<String>,
    #[serde(default)]
    p256dh: Option<String>,
    #[serde(default)]
    auth: Option<String>,
    /// FCM: the registration token.
    #[serde(default)]
    token: Option<String>,
    instance: String,
    #[serde(default)]
    vapid: Option<String>,
    /// "webpush" (the default), "graph" or "gmail".
    #[serde(default)]
    kind: Option<String>,
    /// Gmail: the mailbox's address.
    #[serde(default)]
    account: Option<String>,
    /// Proton: the device's FCM check-in (decimal numbers, as strings).
    #[serde(default)]
    android_id: Option<String>,
    #[serde(default)]
    security_token: Option<String>,
    /// Tuta: the account's notification stream.
    #[serde(default)]
    tuta: Option<tuta::Stream>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct UnregisterRequest {
    #[serde(default)]
    endpoint: Option<String>,
    #[serde(default)]
    account: Option<String>,
    #[serde(default)]
    android_id: Option<String>,
    #[serde(default)]
    security_token: Option<String>,
    #[serde(default)]
    tuta_identifier: Option<String>,
}

/// A device's FCM credentials, as the app sends them.
fn credentials(android_id: Option<&str>, security_token: Option<&str>) -> Option<Credentials> {
    let number = |s: Option<&str>| s?.trim().parse::<u64>().ok().filter(|n| *n != 0);
    Some(Credentials {
        android_id: number(android_id)?,
        security_token: number(security_token)?,
    })
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn text(status: StatusCode, body: &str) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::new(Bytes::from(format!("{body}\n"))));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        "content-type",
        "text/plain; charset=utf-8".parse().expect("valid"),
    );
    headers.insert("cache-control", "no-store".parse().expect("valid"));
    response
}

fn json(status: StatusCode, body: &serde_json::Value) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::new(Bytes::from(body.to_string())));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert("content-type", "application/json".parse().expect("valid"));
    headers.insert("cache-control", "no-store".parse().expect("valid"));
    response
}

fn retry_after(mut response: Response<Full<Bytes>>, wait: Duration) -> Response<Full<Bytes>> {
    let seconds = wait.as_secs().max(1).to_string();
    if let Ok(value) = seconds.parse() {
        response.headers_mut().insert("retry-after", value);
    }
    response
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The `validationToken` in a query string, decoded (`+` and `%XX`), if
/// it is there and plain text of a sensible length.
fn validation_token(query: Option<&str>) -> Option<String> {
    let value = query?
        .split('&')
        .find_map(|pair| pair.strip_prefix("validationToken="))?;
    if value.len() > MAX_VALIDATION_TOKEN * 3 {
        return None;
    }
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' => {
                let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 2;
            }
            b => out.push(b),
        }
        i += 1;
    }
    let token = String::from_utf8(out).ok()?;
    (!token.is_empty()
        && token.len() <= MAX_VALIDATION_TOKEN
        && !token.chars().any(char::is_control))
    .then_some(token)
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// Reads and drops a body of at most `max` bytes, frame by frame, without
/// keeping it.
async fn drain_body<B>(body: B, max: usize) -> Result<(), StatusCode>
where
    B: Body<Data = Bytes>,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    if body.size_hint().lower() > max as u64 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let drain = async {
        let mut body = std::pin::pin!(body);
        let mut seen = 0usize;
        while let Some(frame) = body.frame().await {
            let frame = frame.map_err(|_| StatusCode::BAD_REQUEST)?;
            if let Some(data) = frame.data_ref() {
                seen = seen.saturating_add(data.len());
                if seen > max {
                    return Err(StatusCode::PAYLOAD_TOO_LARGE);
                }
            }
        }
        Ok(())
    };
    tokio::time::timeout(BODY_TIMEOUT, drain)
        .await
        .unwrap_or(Err(StatusCode::REQUEST_TIMEOUT))
}

/// The registration's APNs topic (bundle ID), where it goes through APNs,
/// or why it no longer leads anywhere.
fn resolve_topic<D: Deliver>(
    deliver: &D,
    topics: &[String],
    allow_sandbox: bool,
    registration: &Registration,
) -> Result<Option<String>, &'static str> {
    if !deliver.serves(registration.target.transport()) {
        return Err("this relay no longer delivers that way");
    }
    match &registration.target {
        Target::Apns { topic, sandbox, .. } => {
            let Some(topic) = topic.resolve(topics) else {
                // The topic was taken off APNS_TOPICS since.
                return Err("this relay no longer serves that app");
            };
            if *sandbox && !allow_sandbox {
                return Err("this relay no longer serves APNs' development environment");
            }
            Ok(Some(topic.clone()))
        }
        _ => Ok(None),
    }
}

/// Decodes base64url (padded or not) of exactly `N` bytes.
fn unbase64<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.trim().trim_end_matches('=');
    if text.len() > N * 2 {
        return None;
    }
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .ok()?
        .try_into()
        .ok()
}

/// Whether a request says it carries JSON.
fn is_json<B>(request: &Request<B>) -> bool {
    request
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.trim()
                .to_ascii_lowercase()
                .starts_with("application/json")
        })
}

/// The value of `name` in a query string, as given (not decoded).
fn query_value<'a>(query: Option<&'a str>, name: &str) -> Option<&'a str> {
    query?
        .split('&')
        .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
}

/// Reads a body of at most `max` bytes: `None` past it (or when it took
/// too long or broke off).
async fn read_body<B>(body: B, max: usize) -> Result<Bytes, StatusCode>
where
    B: Body<Data = Bytes>,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    if body.size_hint().lower() > max as u64 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    match tokio::time::timeout(BODY_TIMEOUT, Limited::new(body, max).collect()).await {
        Err(_) => Err(StatusCode::REQUEST_TIMEOUT),
        Ok(Err(e))
            if e.downcast_ref::<http_body_util::LengthLimitError>()
                .is_some() =>
        {
            Err(StatusCode::PAYLOAD_TOO_LARGE)
        }
        Ok(Err(_)) => Err(StatusCode::BAD_REQUEST),
        Ok(Ok(collected)) => Ok(collected.to_bytes()),
    }
}

impl<D: Deliver> Relay<D> {
    pub fn new(settings: Settings, deliver: D) -> Self {
        Self::try_new(settings, deliver).unwrap_or_else(|e| panic!("{e}"))
    }

    /// The relay, or why it can't be made (Proton's kept registrations
    /// unreadable).
    pub fn try_new(settings: Settings, deliver: D) -> Result<Self, String> {
        let deliver = Arc::new(deliver);
        let sealer = Sealer::new(&settings.seal_key, &settings.old_seal_keys);
        let proton = match settings.proton {
            Some(p) => {
                let (topics, allow_sandbox, serves) = (
                    settings.topics.clone(),
                    settings.allow_sandbox,
                    deliver.clone(),
                );
                Some(Proton::new(
                    deliver.clone(),
                    &sealer,
                    &settings.seal_key,
                    &settings.old_seal_keys,
                    p.state_dir,
                    p.most,
                    p.tls,
                    p.address,
                    move |r| resolve_topic(&*serves, &topics, allow_sandbox, r),
                )?)
            }
            None => None,
        };
        let tuta = match settings.tuta {
            Some(t) => {
                let (topics, allow_sandbox, serves) = (
                    settings.topics.clone(),
                    settings.allow_sandbox,
                    deliver.clone(),
                );
                Some(Tuta::new(
                    deliver.clone(),
                    &sealer,
                    &settings.seal_key,
                    &settings.old_seal_keys,
                    t.state_dir,
                    t.most,
                    t.client,
                    t.origin,
                    move |r| resolve_topic(&*serves, &topics, allow_sandbox, r),
                )?)
            }
            None => None,
        };
        Ok(Self {
            origin: settings.origin,
            topics: settings.topics,
            sealer,
            deliver,
            gmail: settings.gmail.map(Arc::new),
            proton,
            tuta,
            deliveries: Arc::new(tokio::sync::Semaphore::new(GRAPH_DELIVERIES)),
            push_deliveries: tokio::sync::Semaphore::new(PUSH_DELIVERIES),
            trust_proxy: settings.trust_proxy,
            trusted_proxies: settings.trusted_proxies,
            allow_sandbox: settings.allow_sandbox,
            registrations: Limiter::new(settings.register_limit.0, settings.register_limit.1),
            pushes: Limiter::new(settings.push_limit.0, settings.push_limit.1),
            device_pushes: Limiter::new(settings.device_push_limit.0, settings.device_push_limit.1),
            senders: Limiter::new(settings.sender_limit.0, settings.sender_limit.1),
            refused: Limiter::new(REFUSED_LIMIT.0, REFUSED_LIMIT.1),
        })
    }

    /// Proton's connections, where the relay holds them (for writing them
    /// out now and then).
    pub fn proton(&self) -> Option<Arc<Proton<D>>> {
        self.proton.clone()
    }

    /// Tuta's streams, where the relay follows them (for writing them out
    /// now and then).
    pub fn tuta(&self) -> Option<Arc<Tuta<D>>> {
        self.tuta.clone()
    }

    /// Gmail's registrations, where the relay takes Gmail's pushes (for
    /// writing them out now and then).
    pub fn gmail(&self) -> Option<Arc<Gmail>> {
        self.gmail.clone()
    }

    /// The client's address: the connection's, or, when the relay is told
    /// to trust its proxy and the connection comes from one, the last
    /// entry of the last X-Forwarded-For header (the one the proxy added:
    /// anything before it is the client's to say).
    fn client<B>(&self, request: &Request<B>, peer: IpAddr) -> IpAddr {
        if !self.trust_proxy || !self.trusted_proxies.iter().any(|n| in_network(peer, *n)) {
            return peer;
        }
        request
            .headers()
            .get_all("x-forwarded-for")
            .iter()
            .next_back()
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(peer)
    }

    /// Answers one request.
    pub async fn handle<B>(&self, request: Request<B>, peer: IpAddr) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let path = request.uri().path().to_owned();
        match (request.method(), path.as_str()) {
            (&Method::GET, "/healthz") => text(StatusCode::OK, "ok"),
            (&Method::GET, "/v1/info") => self.info(),
            (&Method::POST, "/v1/register") => {
                let client = self.client(&request, peer);
                self.register(request, client).await
            }
            (&Method::POST, "/v1/unregister") => {
                let client = self.client(&request, peer);
                self.unregister(request, client).await
            }
            (&Method::POST, "/v1/gmail") => self.gmail_push(request).await,
            (&Method::POST, p) if p.starts_with(PUSH_PATH) => {
                let token = p[PUSH_PATH.len()..].to_owned();
                let client = self.client(&request, peer);
                self.push(request, &token, client).await
            }
            (_, "/healthz" | "/v1/info" | "/v1/register" | "/v1/unregister" | "/v1/gmail") => {
                text(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
            }
            (_, p) if p.starts_with(PUSH_PATH) => {
                text(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
            }
            _ => text(StatusCode::NOT_FOUND, "not found"),
        }
    }

    /// The kinds of senders the relay takes.
    fn info_kinds(&self) -> Vec<&'static str> {
        let mut kinds = vec!["webpush", "graph"];
        if self.gmail.is_some() {
            kinds.push("gmail");
        }
        if self.proton.is_some() {
            kinds.push("proton");
        }
        if self.tuta.is_some() {
            kinds.push("tuta");
        }
        kinds
    }

    /// What the relay serves.
    fn info(&self) -> Response<Full<Bytes>> {
        let transports: Vec<&str> = [Transport::Apns, Transport::WebPush, Transport::Fcm]
            .into_iter()
            .filter(|t| self.deliver.serves(*t))
            .map(Transport::name)
            .collect();
        let kinds = self.info_kinds();
        json(
            StatusCode::OK,
            &serde_json::json!({
                "transports": transports,
                "kinds": kinds,
                "vapid": self.deliver.vapid(),
                "gmail_topic": self.gmail.as_ref().map(|g| g.topic.clone()),
                "tuta_origin": self.tuta.as_ref().map(|t| t.origin().to_owned()),
            }),
        )
    }

    /// Where the registration asks pushes to go, or why it can't be.
    fn target(&self, asked: &RegisterRequest) -> Result<Target, Response<Full<Bytes>>> {
        let refuse = |status, why: &str| Err(text(status, why));
        let transport = match asked.transport.as_deref() {
            None | Some("apns") => Transport::Apns,
            Some("webpush") => Transport::WebPush,
            Some("fcm") => Transport::Fcm,
            Some(_) => {
                return refuse(
                    StatusCode::BAD_REQUEST,
                    "the transport must be apns, webpush or fcm",
                );
            }
        };
        let topic = asked.topic.as_deref().unwrap_or_default();
        if transport == Transport::Apns && !self.topics.iter().any(|t| t == topic) {
            return refuse(StatusCode::FORBIDDEN, "this relay doesn't serve that app");
        }
        if !self.deliver.serves(transport) {
            return Err(text(
                StatusCode::FORBIDDEN,
                &format!("this relay doesn't deliver through {}", transport.name()),
            ));
        }
        if asked.sandbox && transport != Transport::Apns {
            return refuse(StatusCode::BAD_REQUEST, "only APNs has a sandbox");
        }
        if asked.sandbox && !self.allow_sandbox {
            return refuse(
                StatusCode::FORBIDDEN,
                "this relay doesn't serve APNs' development environment",
            );
        }
        match transport {
            Transport::Apns => {
                let Some(device_token) =
                    asked.device_token.as_deref().and_then(|t| unhex(t.trim()))
                else {
                    return refuse(
                        StatusCode::BAD_REQUEST,
                        "the device token must be hexadecimal",
                    );
                };
                Ok(Target::Apns {
                    device_token,
                    sandbox: asked.sandbox,
                    topic: Topic::named(topic),
                })
            }
            Transport::WebPush => {
                let endpoint = asked.endpoint.as_deref().unwrap_or_default().trim();
                let p256dh = asked
                    .p256dh
                    .as_deref()
                    .and_then(unbase64::<{ seal::VAPID_KEY_LEN }>);
                let auth = asked.auth.as_deref().and_then(unbase64::<AUTH_LEN>);
                let (Some(p256dh), Some(auth)) = (p256dh, auth) else {
                    return refuse(
                        StatusCode::BAD_REQUEST,
                        "p256dh and auth must be the subscription's keys in base64url",
                    );
                };
                Ok(Target::WebPush {
                    endpoint: endpoint.to_owned(),
                    p256dh,
                    auth,
                })
            }
            Transport::Fcm => Ok(Target::Fcm {
                token: asked.token.as_deref().unwrap_or_default().trim().to_owned(),
            }),
        }
    }

    async fn register<B>(&self, request: Request<B>, client: IpAddr) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        if let Err(wait) = self.registrations.take(&network_of(client), Instant::now()) {
            return retry_after(
                text(StatusCode::TOO_MANY_REQUESTS, "too many registrations"),
                wait,
            );
        }
        if !is_json(&request) {
            return text(StatusCode::UNSUPPORTED_MEDIA_TYPE, "send JSON");
        }
        let body = match read_body(request.into_body(), MAX_REGISTER).await {
            Ok(b) => b,
            Err(status) => return text(status, "the request couldn't be read"),
        };
        let Ok(asked) = serde_json::from_slice::<RegisterRequest>(&body) else {
            return text(StatusCode::BAD_REQUEST, "the registration is malformed");
        };
        let target = match self.target(&asked) {
            Ok(t) => t,
            Err(response) => return response,
        };
        let kind = match asked.kind.as_deref() {
            None | Some("webpush") => Kind::WebPush,
            Some("graph") => Kind::Graph,
            Some("gmail") => Kind::Gmail,
            Some("proton") => Kind::Proton,
            Some("tuta") => Kind::Tuta,
            Some(_) => {
                return text(
                    StatusCode::BAD_REQUEST,
                    "the kind must be webpush, graph, gmail, proton or tuta",
                );
            }
        };
        let tuta = match (kind, &self.tuta, asked.tuta.clone()) {
            (Kind::Tuta, None, _) => {
                return text(
                    StatusCode::FORBIDDEN,
                    "this relay doesn't take Tuta's pushes",
                );
            }
            (Kind::Tuta, Some(t), Some(stream)) => match stream.check() {
                Ok(()) => Some((t.clone(), stream)),
                Err(why) => return text(StatusCode::BAD_REQUEST, why),
            },
            (Kind::Tuta, Some(_), None) => {
                return text(
                    StatusCode::BAD_REQUEST,
                    "a Tuta registration gives the account's stream",
                );
            }
            (_, _, Some(_)) => {
                return text(
                    StatusCode::BAD_REQUEST,
                    "only Tuta's registrations give a stream",
                );
            }
            _ => None,
        };
        let proton_credentials =
            credentials(asked.android_id.as_deref(), asked.security_token.as_deref());
        let proton = match (kind, &self.proton) {
            (Kind::Proton, None) => {
                return text(
                    StatusCode::FORBIDDEN,
                    "this relay doesn't take Proton's pushes",
                );
            }
            (Kind::Proton, Some(p)) => match proton_credentials {
                Some(c) => Some((p.clone(), c)),
                None => {
                    return text(
                        StatusCode::BAD_REQUEST,
                        "a Proton registration gives the device's android_id and security_token",
                    );
                }
            },
            _ if asked.android_id.is_some() || asked.security_token.is_some() => {
                return text(
                    StatusCode::BAD_REQUEST,
                    "only Proton's registrations give FCM credentials",
                );
            }
            _ => None,
        };
        let vapid = match asked.vapid.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(k) => match vapid::parse_key(k) {
                Some(key) => Some(key),
                None => {
                    return text(
                        StatusCode::BAD_REQUEST,
                        "the VAPID key isn't a P-256 public key",
                    );
                }
            },
        };
        let registration = Registration {
            target,
            instance: asked.instance,
            vapid,
            kind,
        };
        if let Err(why) = registration.check() {
            return text(StatusCode::BAD_REQUEST, why);
        }
        let account = asked.account.as_deref().map(str::trim);
        let gmail = match (kind, &self.gmail, account) {
            (Kind::Gmail, None, _) => {
                return text(
                    StatusCode::FORBIDDEN,
                    "this relay doesn't take Gmail's pushes",
                );
            }
            (Kind::Gmail, Some(g), Some(a)) if gmail::valid_address(a) => Some((g, a)),
            (Kind::Gmail, Some(_), _) => {
                return text(
                    StatusCode::BAD_REQUEST,
                    "a Gmail registration names its account's address",
                );
            }
            (_, _, Some(_)) => {
                return text(
                    StatusCode::BAD_REQUEST,
                    "only Gmail's registrations name an account",
                );
            }
            _ => None,
        };
        let Some(token) = self.sealer.seal(&registration) else {
            return text(
                StatusCode::BAD_REQUEST,
                "the registration is too large for an endpoint",
            );
        };
        if let Some((p, c)) = proton {
            let topic = match self.resolve(&registration) {
                Ok(t) => t,
                Err(why) => return text(StatusCode::FORBIDDEN, why),
            };
            match p.add(c, token.clone(), registration.clone(), topic) {
                crate::proton::Added::Kept => {}
                crate::proton::Added::Full => {
                    return retry_after(
                        text(
                            StatusCode::SERVICE_UNAVAILABLE,
                            "no room for more Proton devices",
                        ),
                        Duration::from_secs(3600),
                    );
                }
                crate::proton::Added::Taken => {
                    return text(
                        StatusCode::CONFLICT,
                        "the device is registered with other credentials",
                    );
                }
            }
        }
        if let Some((t, stream)) = tuta {
            let topic = match self.resolve(&registration) {
                Ok(t) => t,
                Err(why) => return text(StatusCode::FORBIDDEN, why),
            };
            if t.add(stream, token.clone(), registration, topic) == tuta::Added::Full {
                return retry_after(
                    text(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "no room for more Tuta accounts",
                    ),
                    Duration::from_secs(3600),
                );
            }
        }
        let mut answer =
            serde_json::json!({ "endpoint": format!("{}{PUSH_PATH}{token}", self.origin) });
        if let Some((g, address)) = gmail {
            if !g.add(address, &token, now_unix()) {
                return retry_after(
                    text(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "no room for more Gmail accounts",
                    ),
                    Duration::from_secs(3600),
                );
            }
            answer["topic"] = g.topic.clone().into();
        }
        json(StatusCode::OK, &answer)
    }

    async fn unregister<B>(&self, request: Request<B>, client: IpAddr) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        if let Err(wait) = self.registrations.take(&network_of(client), Instant::now()) {
            return retry_after(
                text(StatusCode::TOO_MANY_REQUESTS, "too many registrations"),
                wait,
            );
        }
        if !is_json(&request) {
            return text(StatusCode::UNSUPPORTED_MEDIA_TYPE, "send JSON");
        }
        let body = match read_body(request.into_body(), MAX_REGISTER).await {
            Ok(b) => b,
            Err(status) => return text(status, "the request couldn't be read"),
        };
        let Ok(asked) = serde_json::from_slice::<UnregisterRequest>(&body) else {
            return text(StatusCode::BAD_REQUEST, "the request is malformed");
        };
        if let (Some(p), Some(c)) = (
            &self.proton,
            credentials(asked.android_id.as_deref(), asked.security_token.as_deref()),
        ) {
            return if p.remove(c) {
                text(StatusCode::OK, "")
            } else {
                text(StatusCode::NOT_FOUND, "no such registration")
            };
        }
        let Some(endpoint) = asked.endpoint.as_deref() else {
            return text(StatusCode::BAD_REQUEST, "name the registration");
        };
        let prefix = format!("{}{PUSH_PATH}", self.origin);
        let token = endpoint.strip_prefix(&prefix).unwrap_or(endpoint);
        if let Some(identifier) = asked.tuta_identifier.as_deref() {
            return match &self.tuta {
                Some(t) if t.remove(identifier, token) => text(StatusCode::OK, ""),
                _ => text(StatusCode::NOT_FOUND, "no such registration"),
            };
        }
        let Some(registration) = self.sealer.open(token) else {
            return text(StatusCode::NOT_FOUND, "no such registration");
        };
        if let (Kind::Gmail, Some(g), Some(address)) =
            (registration.kind, &self.gmail, asked.account.as_deref())
        {
            g.remove(address, token);
        }
        text(StatusCode::OK, "")
    }

    /// A Cloud Pub/Sub push of Gmail's notification: every registration
    /// for the address it names is told to check the account.
    async fn gmail_push<B>(&self, request: Request<B>) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let Some(gmail) = self.gmail.clone() else {
            return text(StatusCode::NOT_FOUND, "not found");
        };
        let secret = query_value(request.uri().query(), "secret").unwrap_or_default();
        if !gmail.secret_matches(secret) {
            return text(StatusCode::FORBIDDEN, "not the push subscription's secret");
        }
        let body = match read_body(request.into_body(), gmail::MAX_PUSH).await {
            Ok(b) => b,
            Err(status) => return text(status, "the push couldn't be read"),
        };
        let Some(address) = gmail::address_of(&body) else {
            // Answered all the same: Pub/Sub would send it again for ever.
            eprintln!("relay: a Gmail push that names no address, dropped");
            return text(StatusCode::NO_CONTENT, "");
        };
        let now = Instant::now();
        let mut deliveries = Vec::new();
        for token in gmail.endpoints(&address, now_unix()) {
            let Some(registration) = self.sealer.open(&token) else {
                // Sealed with a key no longer configured.
                gmail.remove(&address, &token);
                continue;
            };
            let Ok(topic) = self.resolve(&registration) else {
                gmail.remove(&address, &token);
                continue;
            };
            let fingerprint = seal::fingerprint(&token);
            if self.debit(&fingerprint, &registration, now).is_err() {
                continue;
            }
            deliveries.push((
                token,
                fingerprint,
                self.bare(&registration, topic, &fingerprint, "gmail"),
            ));
        }
        for (token, fingerprint, delivery) in deliveries {
            // No room: Pub/Sub sends it again later.
            let Ok(permit) = self.deliveries.clone().try_acquire_owned() else {
                return retry_after(
                    text(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "too many notifications on their way",
                    ),
                    Duration::from_secs(10),
                );
            };
            let deliver = self.deliver.clone();
            let gmail = gmail.clone();
            let address = address.clone();
            tokio::spawn(async move {
                let _permit = permit;
                let name = hex(&fingerprint[..6]);
                match deliver.deliver(delivery).await {
                    Outcome::Delivered(_) => {}
                    Outcome::Gone => {
                        eprintln!("relay: endpoint {name} no longer reaches its device");
                        gmail.remove(&address, &token);
                    }
                    Outcome::Throttled(_) => eprintln!("relay: a push for {name} was throttled"),
                    Outcome::Unavailable(why) => {
                        eprintln!("relay: push for {name} not delivered: {why}")
                    }
                }
            });
        }
        text(StatusCode::NO_CONTENT, "")
    }

    /// The registration's APNs topic (bundle ID), where it goes through
    /// APNs, or why it no longer leads anywhere.
    fn resolve(&self, registration: &Registration) -> Result<Option<String>, &'static str> {
        resolve_topic(
            &*self.deliver,
            &self.topics,
            self.allow_sandbox,
            registration,
        )
    }

    /// A bare "check the account" for `registration`: Graph's and Gmail's
    /// pushes, which carry nothing for the device.
    fn bare(
        &self,
        registration: &Registration,
        topic: Option<String>,
        fingerprint: &[u8; 16],
        what: &str,
    ) -> Delivery {
        Delivery {
            target: registration.target.clone(),
            topic,
            instance: registration.instance.clone(),
            body: Vec::new(),
            urgent: true,
            ttl: 3600,
            // A burst of changes makes one check.
            collapse: Some(format!("{}.{what}", hex(&fingerprint[..4]))),
        }
    }

    async fn push<B>(
        &self,
        request: Request<B>,
        token: &str,
        client: IpAddr,
    ) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let Some(registration) = self.sealer.open(token) else {
            return text(StatusCode::NOT_FOUND, "no such subscription");
        };
        if matches!(registration.kind, Kind::Gmail | Kind::Proton | Kind::Tuta) {
            // Gmail's pushes come through Pub/Sub (`/v1/gmail`), Proton's
            // through the relay's FCM connections, Tuta's through its
            // streams.
            return text(StatusCode::NOT_FOUND, "no such subscription");
        }
        let topic = match self.resolve(&registration) {
            Ok(topic) => topic,
            Err(why) => return text(StatusCode::GONE, why),
        };
        let now = Instant::now();
        let sender = network_of(client);
        if let Err(wait) = self.senders.take(&sender, now) {
            return retry_after(
                text(
                    StatusCode::TOO_MANY_REQUESTS,
                    "too many pushes from your network",
                ),
                wait,
            );
        }
        let fingerprint = seal::fingerprint(token);
        if registration.kind == Kind::Graph {
            if let Err(response) = self.debit(&fingerprint, &registration, now) {
                return response;
            }
            return self
                .graph(request, &registration, topic, &fingerprint)
                .await;
        }
        let header = |name: &str| {
            request
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        if let Some(key) = &registration.vapid
            && let Err(refusal) = vapid::verify(
                header("authorization").as_deref(),
                header("crypto-key").as_deref(),
                key,
                &self.origin,
                now_unix(),
            )
        {
            // Refusals are counted against the sender's network, not the
            // endpoint: whoever only knows its URL can't use up its pushes.
            if let Err(wait) = self.refused.take(&sender, now) {
                return retry_after(
                    text(StatusCode::TOO_MANY_REQUESTS, "too many unsigned pushes"),
                    wait,
                );
            }
            return match refusal {
                vapid::Refusal::Missing => {
                    let mut response = text(
                        StatusCode::UNAUTHORIZED,
                        "sign the push with VAPID (RFC 8292)",
                    );
                    response
                        .headers_mut()
                        .insert("www-authenticate", "vapid".parse().expect("valid"));
                    response
                }
                vapid::Refusal::Forbidden(why) => text(StatusCode::FORBIDDEN, why),
            };
        }
        if let Err(response) = self.debit(&fingerprint, &registration, now) {
            return response;
        }
        let (ttl, urgency, topic_header, encoding) = (
            header("ttl"),
            header("urgency"),
            header("topic"),
            header("content-encoding"),
        );
        let body = match read_body(request.into_body(), webpush::MAX_BODY).await {
            Ok(b) => b,
            Err(status) => return text(status, "the push couldn't be read"),
        };
        let message = match webpush::read(
            ttl.as_deref(),
            urgency.as_deref(),
            topic_header.as_deref(),
            encoding.as_deref(),
            body.len(),
        ) {
            Ok(m) => m,
            Err((status, why)) => {
                return text(
                    StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
                    why,
                );
            }
        };
        let delivery = Delivery {
            target: registration.target.clone(),
            topic,
            instance: registration.instance.clone(),
            body: body.to_vec(),
            urgent: matches!(
                message.urgency,
                webpush::Urgency::Normal | webpush::Urgency::High
            ),
            ttl: message.ttl,
            // One account's messages replace each other while waiting.
            collapse: message
                .topic
                .as_ref()
                .map(|t| format!("{}.{t}", hex(&fingerprint[..4]))),
        };
        let Ok(_permit) = self.push_deliveries.try_acquire() else {
            return retry_after(
                text(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "too many pushes on their way",
                ),
                Duration::from_secs(10),
            );
        };
        match self.deliver.deliver(delivery).await {
            Outcome::Delivered(id) => {
                let id = if id.is_empty()
                    || id.len() > 64
                    || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
                {
                    hex(&fingerprint[..8])
                } else {
                    id
                };
                let mut response = text(StatusCode::CREATED, "");
                let headers = response.headers_mut();
                if let Ok(location) = format!("{}/v1/message/{id}", self.origin).parse() {
                    headers.insert("location", location);
                }
                if let Ok(ttl) = message.ttl.to_string().parse() {
                    headers.insert("ttl", ttl);
                }
                response
            }
            Outcome::Gone => {
                eprintln!(
                    "relay: endpoint {} no longer reaches its device",
                    hex(&fingerprint[..6])
                );
                text(StatusCode::GONE, "the device no longer takes pushes")
            }
            Outcome::Throttled(wait) => retry_after(
                text(
                    StatusCode::TOO_MANY_REQUESTS,
                    "too many pushes to the device",
                ),
                wait,
            ),
            Outcome::Unavailable(why) => {
                eprintln!(
                    "relay: push for {} not delivered: {why}",
                    hex(&fingerprint[..6])
                );
                retry_after(
                    text(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "the push couldn't be passed on",
                    ),
                    Duration::from_secs(30),
                )
            }
        }
    }
}

impl<D: Deliver> Relay<D> {
    /// Takes one push from the endpoint's allowance and its device's.
    fn debit(
        &self,
        fingerprint: &[u8; 16],
        registration: &Registration,
        now: Instant,
    ) -> Result<(), Response<Full<Bytes>>> {
        self.pushes.take(fingerprint, now).map_err(|wait| {
            retry_after(text(StatusCode::TOO_MANY_REQUESTS, "too many pushes"), wait)
        })?;
        self.device_pushes
            .take(&registration.target.device_key(), now)
            .map_err(|wait| {
                retry_after(
                    text(
                        StatusCode::TOO_MANY_REQUESTS,
                        "too many pushes to the device",
                    ),
                    wait,
                )
            })
    }

    /// A request to a Graph subscription's endpoint: its validation, or a
    /// change notification.
    async fn graph<B>(
        &self,
        request: Request<B>,
        registration: &Registration,
        topic: Option<String>,
        fingerprint: &[u8; 16],
    ) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        // Graph checks the URL as the subscription is made: the token it
        // sends comes back as plain text (within 10 seconds).
        if let Some(token) = validation_token(request.uri().query()) {
            let mut response = Response::new(Full::new(Bytes::from(token)));
            let headers = response.headers_mut();
            headers.insert(
                "content-type",
                "text/plain; charset=utf-8".parse().expect("valid"),
            );
            headers.insert("x-content-type-options", "nosniff".parse().expect("valid"));
            headers.insert("cache-control", "no-store".parse().expect("valid"));
            return response;
        }
        // The permit first: a notification that can't be passed on isn't
        // read at all. Its body says nothing the relay passes on: it is
        // counted, not kept.
        let Ok(permit) = self.deliveries.clone().try_acquire_owned() else {
            return retry_after(
                text(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "too many notifications on their way",
                ),
                Duration::from_secs(10),
            );
        };
        if let Err(status) = drain_body(request.into_body(), MAX_GRAPH_BODY).await {
            return text(status, "the notification couldn't be read");
        }
        let delivery = self.bare(registration, topic, fingerprint, "graph");
        let deliver = self.deliver.clone();
        let name = hex(&fingerprint[..6]);
        tokio::spawn(async move {
            let _permit = permit;
            match deliver.deliver(delivery).await {
                Outcome::Delivered(_) => {}
                Outcome::Gone => eprintln!("relay: endpoint {name} no longer reaches its device"),
                Outcome::Throttled(_) => eprintln!("relay: a push for {name} was throttled"),
                Outcome::Unavailable(why) => {
                    eprintln!("relay: push for {name} not delivered: {why}")
                }
            }
        });
        text(StatusCode::ACCEPTED, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use std::sync::Mutex;

    /// Records what it was asked to deliver and answers as told; delivers
    /// every way but those taken off `serves`.
    struct Fake {
        sent: Mutex<Vec<Delivery>>,
        answer: Mutex<Outcome>,
        refused: Mutex<Vec<Transport>>,
    }

    impl Deliver for std::sync::Arc<Fake> {
        async fn deliver(&self, delivery: Delivery) -> Outcome {
            self.sent.lock().unwrap().push(delivery);
            self.answer.lock().unwrap().clone()
        }

        fn serves(&self, transport: Transport) -> bool {
            !self.refused.lock().unwrap().contains(&transport)
        }

        fn vapid(&self) -> Option<String> {
            Some("relay-vapid-key".into())
        }
    }

    /// The device token a delivery went to, for APNs.
    fn apns_token(d: &Delivery) -> String {
        match &d.target {
            Target::Apns { device_token, .. } => hex(device_token),
            other => panic!("not APNs: {other:?}"),
        }
    }

    const ORIGIN: &str = "https://push.example";
    const GMAIL_SECRET: &str = "gmail-push-secret-0123456789";
    const TOKEN: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";

    fn relay() -> (Relay<std::sync::Arc<Fake>>, std::sync::Arc<Fake>) {
        let fake = std::sync::Arc::new(Fake {
            sent: Mutex::new(Vec::new()),
            answer: Mutex::new(Outcome::Delivered(
                "5b1c3a2e-1111-2222-3333-444455556666".into(),
            )),
            refused: Mutex::new(Vec::new()),
        });
        let relay = Relay::new(
            Settings {
                origin: ORIGIN.into(),
                topics: vec!["tech.pinal.picacho".into()],
                seal_key: [5; 32],
                old_seal_keys: Vec::new(),
                trust_proxy: false,
                trusted_proxies: crate::config::parse_networks(
                    crate::config::DEFAULT_TRUSTED_PROXIES,
                )
                .unwrap(),
                allow_sandbox: true,
                register_limit: (100, 600),
                push_limit: (3, 60),
                device_push_limit: (100, 600),
                sender_limit: (100, 600),
                proton: None,
                tuta: None,
                gmail: Some(
                    Gmail::new(
                        "projects/p/topics/gmail".into(),
                        GMAIL_SECRET.into(),
                        &[5; 32],
                        &[],
                        None,
                    )
                    .unwrap(),
                ),
            },
            fake.clone(),
        );
        (relay, fake)
    }

    fn request(
        method: Method,
        path: &str,
        headers: &[(&str, &str)],
        body: Vec<u8>,
    ) -> Request<Full<Bytes>> {
        let mut builder = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            builder = builder.header(*k, *v);
        }
        builder.body(Full::new(Bytes::from(body))).unwrap()
    }

    async fn body(response: Response<Full<Bytes>>) -> String {
        String::from_utf8(
            response
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        )
        .unwrap()
    }

    const PEER: IpAddr = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);

    async fn register(
        relay: &Relay<std::sync::Arc<Fake>>,
        registration: serde_json::Value,
    ) -> Response<Full<Bytes>> {
        relay
            .handle(
                request(
                    Method::POST,
                    "/v1/register",
                    &[("content-type", "application/json")],
                    registration.to_string().into_bytes(),
                ),
                PEER,
            )
            .await
    }

    async fn endpoint(relay: &Relay<std::sync::Arc<Fake>>, vapid: Option<&str>) -> String {
        endpoint_of(relay, vapid, "webpush").await
    }

    async fn endpoint_of(
        relay: &Relay<std::sync::Arc<Fake>>,
        vapid: Option<&str>,
        kind: &str,
    ) -> String {
        let response = register(
            relay,
            serde_json::json!({
                "device_token": TOKEN,
                "topic": "tech.pinal.picacho",
                "sandbox": true,
                "instance": "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11",
                "vapid": vapid,
                "kind": kind,
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&body(response).await).unwrap();
        let endpoint = v["endpoint"].as_str().unwrap().to_owned();
        assert!(endpoint.starts_with(&format!("{ORIGIN}{PUSH_PATH}")));
        endpoint[ORIGIN.len()..].to_owned()
    }

    #[tokio::test]
    async fn pushes_reach_apns() {
        let (relay, fake) = relay();
        let path = endpoint(&relay, None).await;
        // Registering again gives the same endpoint.
        assert_eq!(endpoint(&relay, None).await, path);
        let message = vec![9u8; 120];
        let response = relay
            .handle(
                request(
                    Method::POST,
                    &path,
                    &[
                        ("ttl", "60"),
                        ("urgency", "low"),
                        ("topic", "mail"),
                        ("content-encoding", "aes128gcm"),
                    ],
                    message.clone(),
                ),
                PEER,
            )
            .await;
        assert_eq!(response.status(), StatusCode::CREATED);
        assert!(
            response.headers()["location"]
                .to_str()
                .unwrap()
                .starts_with(ORIGIN)
        );
        assert_eq!(response.headers()["ttl"], "60");
        let sent = fake.sent.lock().unwrap().pop().unwrap();
        assert_eq!(apns_token(&sent), TOKEN);
        assert!(matches!(sent.target, Target::Apns { sandbox: true, .. }));
        assert_eq!(sent.topic.as_deref(), Some("tech.pinal.picacho"));
        assert!(!sent.urgent);
        assert_eq!(sent.ttl, 60);
        assert!(sent.collapse.unwrap().ends_with(".mail"));
        assert_eq!(sent.instance, "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11");
        assert_eq!(sent.body, message);
    }

    #[tokio::test]
    async fn bad_pushes_are_refused() {
        let (relay, fake) = relay();
        let path = endpoint(&relay, None).await;
        let push = |path: String, headers: Vec<(&'static str, &'static str)>, body: Vec<u8>| {
            let relay = &relay;
            async move {
                relay
                    .handle(request(Method::POST, &path, &headers, body), PEER)
                    .await
                    .status()
            }
        };
        assert_eq!(
            push(format!("{PUSH_PATH}nope"), vec![], vec![]).await,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            push(path.clone(), vec![], vec![1; 100]).await,
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert_eq!(
            push(
                path.clone(),
                vec![("content-encoding", "aes128gcm")],
                vec![1; 5000]
            )
            .await,
            StatusCode::PAYLOAD_TOO_LARGE
        );
        assert_eq!(
            push(path.clone(), vec![("ttl", "soon")], vec![]).await,
            StatusCode::BAD_REQUEST
        );
        assert!(fake.sent.lock().unwrap().is_empty());
        // The limit: three allowed at once (each refusal above that read
        // the endpoint took one too).
        assert_eq!(
            push(path.clone(), vec![], vec![]).await,
            StatusCode::TOO_MANY_REQUESTS
        );
        let get = relay
            .handle(request(Method::GET, &path, &[], vec![]), PEER)
            .await;
        assert_eq!(get.status(), StatusCode::METHOD_NOT_ALLOWED);
        let health = relay
            .handle(request(Method::GET, "/healthz", &[], vec![]), PEER)
            .await;
        assert_eq!(health.status(), StatusCode::OK);
        let other = relay
            .handle(request(Method::GET, "/", &[], vec![]), PEER)
            .await;
        assert_eq!(other.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn apns_answers_reach_the_sender() {
        let (relay, fake) = relay();
        let path = endpoint(&relay, None).await;
        *fake.answer.lock().unwrap() = Outcome::Gone;
        let status = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::GONE);
        *fake.answer.lock().unwrap() = Outcome::Unavailable("down".into());
        let response = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(response.headers().contains_key("retry-after"));
    }

    #[tokio::test]
    async fn vapid_is_required_where_registered() {
        let (relay, fake) = relay();
        let (signing, key) = vapid::tests::sender();
        let k = B64.encode(key);
        let path = endpoint(&relay, Some(&k)).await;
        let unsigned = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await;
        assert_eq!(unsigned.status(), StatusCode::UNAUTHORIZED);
        let jwt = vapid::tests::token(
            &signing,
            serde_json::json!({ "aud": ORIGIN, "exp": now_unix() + 600, "sub": "https://jmap.example" }),
        );
        let authorization = format!("vapid t={jwt}, k={k}");
        let signed = relay
            .handle(
                request(
                    Method::POST,
                    &path,
                    &[("authorization", &authorization)],
                    vec![],
                ),
                PEER,
            )
            .await;
        assert_eq!(signed.status(), StatusCode::CREATED);
        let wrong_audience = vapid::tests::token(
            &signing,
            serde_json::json!({ "aud": "https://elsewhere.example", "exp": now_unix() + 600 }),
        );
        let authorization = format!("vapid t={wrong_audience}, k={k}");
        let refused = relay
            .handle(
                request(
                    Method::POST,
                    &path,
                    &[("authorization", &authorization)],
                    vec![],
                ),
                PEER,
            )
            .await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
        assert_eq!(fake.sent.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn graph_subscriptions_are_validated_and_heard() {
        let (relay, fake) = relay();
        let path = endpoint_of(&relay, None, "graph").await;
        assert_ne!(path, endpoint(&relay, None).await);
        // Graph's check as the subscription is made: the token echoed.
        let validation =
            format!("{path}?validationToken=Validation%3A+Testing+client%20reachability");
        let response = relay
            .handle(
                request(
                    Method::POST,
                    &validation,
                    &[("content-type", "text/plain")],
                    vec![],
                ),
                PEER,
            )
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()["content-type"],
            "text/plain; charset=utf-8"
        );
        assert_eq!(
            body(response).await,
            "Validation: Testing client reachability"
        );
        assert!(fake.sent.lock().unwrap().is_empty());
        // A change notification: accepted at once, then passed on with
        // no message (the account is checked).
        let notification = serde_json::json!({ "value": [{
            "subscriptionId": "s1", "clientState": "secret", "changeType": "created",
            "resource": "Users/u/Messages/m1",
        }]});
        let response = relay
            .handle(
                request(
                    Method::POST,
                    &path,
                    &[("content-type", "application/json")],
                    notification.to_string().into_bytes(),
                ),
                PEER,
            )
            .await;
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let sent = loop {
            if let Some(n) = fake.sent.lock().unwrap().pop() {
                break n;
            }
            tokio::task::yield_now().await;
        };
        assert_eq!(sent.instance, "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11");
        assert!(sent.body.is_empty());
        assert!(sent.urgent);
        assert!(sent.collapse.unwrap().ends_with(".graph"));
        // A malformed token isn't echoed (nor a control character).
        let bad = relay
            .handle(
                request(
                    Method::POST,
                    &format!("{path}?validationToken=%0A"),
                    &[],
                    vec![],
                ),
                PEER,
            )
            .await;
        assert_eq!(bad.status(), StatusCode::ACCEPTED);
        // Graph doesn't sign with VAPID.
        let (_, key) = vapid::tests::sender();
        let refused = register(
            &relay,
            serde_json::json!({
                "device_token": TOKEN, "topic": "tech.pinal.picacho", "instance": "abc",
                "kind": "graph", "vapid": B64.encode(key),
            }),
        )
        .await;
        assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
        let unknown = register(
            &relay,
            serde_json::json!({ "device_token": TOKEN, "topic": "tech.pinal.picacho", "instance": "abc", "kind": "fcm" }),
        )
        .await;
        assert_eq!(unknown.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unsigned_pushes_dont_use_up_the_endpoint() {
        let (relay, fake) = relay();
        let (signing, key) = vapid::tests::sender();
        let k = B64.encode(key);
        let path = endpoint(&relay, Some(&k)).await;
        // Many more unsigned pushes than the endpoint's allowance (3).
        for _ in 0..10 {
            let status = relay
                .handle(request(Method::POST, &path, &[], vec![]), PEER)
                .await
                .status();
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
        let jwt = vapid::tests::token(
            &signing,
            serde_json::json!({ "aud": ORIGIN, "exp": now_unix() + 600 }),
        );
        let authorization = format!("vapid t={jwt}, k={k}");
        let signed = relay
            .handle(
                request(
                    Method::POST,
                    &path,
                    &[("authorization", &authorization)],
                    vec![],
                ),
                PEER,
            )
            .await;
        assert_eq!(signed.status(), StatusCode::CREATED);
        assert_eq!(fake.sent.lock().unwrap().len(), 1);
        // The sender's refusals run out on their own.
        let other: IpAddr = "203.0.113.5".parse().unwrap();
        let mut limited = false;
        for _ in 0..100 {
            let status = relay
                .handle(request(Method::POST, &path, &[], vec![]), other)
                .await
                .status();
            if status == StatusCode::TOO_MANY_REQUESTS {
                limited = true;
                break;
            }
        }
        assert!(limited);
    }

    #[test]
    fn forwarded_addresses_are_believed_only_from_proxies() {
        let (mut relay, _) = relay();
        let spoofed = Request::builder()
            .header("x-forwarded-for", "198.51.100.1")
            .header("x-forwarded-for", "203.0.113.7, 192.0.2.9")
            .body(())
            .unwrap();
        let outside: IpAddr = "203.0.113.200".parse().unwrap();
        assert_eq!(relay.client(&spoofed, PEER), PEER);
        relay.trust_proxy = true;
        // The last entry of the last header: what the proxy appended.
        assert_eq!(
            relay.client(&spoofed, PEER),
            "192.0.2.9".parse::<IpAddr>().unwrap()
        );
        // Not from a proxy: the header is the client's own.
        assert_eq!(relay.client(&spoofed, outside), outside);
    }

    #[tokio::test]
    async fn sandbox_takes_opting_in() {
        let (mut relay, _) = relay();
        let path = endpoint(&relay, None).await;
        relay.allow_sandbox = false;
        let refused = register(
            &relay,
            serde_json::json!({
                "device_token": TOKEN, "topic": "tech.pinal.picacho", "sandbox": true,
                "instance": "abc",
            }),
        )
        .await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
        let status = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::GONE);
    }

    #[tokio::test]
    async fn devices_have_a_limit_of_their_own() {
        let (mut relay, fake) = relay();
        relay.pushes = Limiter::new(100, 600);
        relay.device_pushes = Limiter::new(2, 1);
        let mut statuses = Vec::new();
        for i in 0..4 {
            // Another endpoint each time, the same device.
            let response = register(
                &relay,
                serde_json::json!({
                    "device_token": TOKEN, "topic": "tech.pinal.picacho",
                    "instance": format!("account{i}"), "kind": "graph",
                }),
            )
            .await;
            let v: serde_json::Value = serde_json::from_str(&body(response).await).unwrap();
            let path = v["endpoint"].as_str().unwrap()[ORIGIN.len()..].to_owned();
            statuses.push(
                relay
                    .handle(request(Method::POST, &path, &[], vec![]), PEER)
                    .await
                    .status(),
            );
        }
        assert_eq!(
            statuses,
            [
                StatusCode::ACCEPTED,
                StatusCode::ACCEPTED,
                StatusCode::TOO_MANY_REQUESTS,
                StatusCode::TOO_MANY_REQUESTS
            ]
        );
        drop(fake);
    }

    #[tokio::test]
    async fn graph_bodies_are_counted_not_kept() {
        assert_eq!(
            drain_body(Full::new(Bytes::from(vec![0u8; 100])), 100).await,
            Ok(())
        );
        assert_eq!(
            drain_body(Full::new(Bytes::from(vec![0u8; 101])), 100).await,
            Err(StatusCode::PAYLOAD_TOO_LARGE)
        );
    }

    #[test]
    fn validation_tokens_are_decoded() {
        assert_eq!(
            validation_token(Some("validationToken=a%20b+c")).as_deref(),
            Some("a b c")
        );
        assert_eq!(
            validation_token(Some("x=1&validationToken=t")).as_deref(),
            Some("t")
        );
        assert_eq!(validation_token(Some("validationToken=%zz")), None);
        assert_eq!(validation_token(Some("validationToken=%E2")), None);
        assert_eq!(validation_token(Some("validationToken=")), None);
        assert_eq!(
            validation_token(Some(&format!("validationToken={}", "a".repeat(2000)))),
            None
        );
        assert_eq!(validation_token(None), None);
    }

    #[tokio::test]
    async fn registrations_are_checked() {
        let (relay, _) = relay();
        let base = serde_json::json!({
            "device_token": TOKEN,
            "topic": "tech.pinal.picacho",
            "instance": "abc",
        });
        let with = |key: &str, value: serde_json::Value| {
            let mut v = base.clone();
            v[key] = value;
            v
        };
        assert_eq!(
            register(&relay, with("topic", "com.other.app".into()))
                .await
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            register(&relay, with("device_token", "zz".into()))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            register(&relay, with("device_token", "abcd".into()))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            register(&relay, with("instance", "a b".into()))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            register(&relay, with("vapid", "AAAA".into()))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            register(&relay, with("extra", 1.into())).await.status(),
            StatusCode::BAD_REQUEST
        );
        let not_json = relay
            .handle(
                request(
                    Method::POST,
                    "/v1/register",
                    &[],
                    base.to_string().into_bytes(),
                ),
                PEER,
            )
            .await;
        assert_eq!(not_json.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
        let huge = relay
            .handle(
                request(
                    Method::POST,
                    "/v1/register",
                    &[("content-type", "application/json")],
                    vec![b' '; 5000],
                ),
                PEER,
            )
            .await;
        assert_eq!(huge.status(), StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(register(&relay, base).await.status(), StatusCode::OK);
    }

    /// A real P-256 point, for `p256dh`.
    fn point() -> String {
        use p256::elliptic_curve::sec1::ToSec1Point;
        let secret = p256::SecretKey::from_slice(&[0x11; 32]).unwrap();
        B64.encode(secret.public_key().to_sec1_point(false).as_bytes())
    }

    async fn endpoint_from(
        relay: &Relay<std::sync::Arc<Fake>>,
        registration: serde_json::Value,
    ) -> (String, serde_json::Value) {
        let response = register(relay, registration).await;
        assert_eq!(response.status(), StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&body(response).await).unwrap();
        let path = v["endpoint"].as_str().unwrap()[ORIGIN.len()..].to_owned();
        (path, v)
    }

    #[tokio::test]
    async fn devices_without_apns_are_reached_too() {
        let (relay, fake) = relay();
        let (webpush, _) = endpoint_from(
            &relay,
            serde_json::json!({
                "transport": "webpush", "endpoint": "https://up.example/push/abc",
                "p256dh": point(), "auth": B64.encode([7u8; 16]),
                "instance": "acct-1", "kind": "graph",
            }),
        )
        .await;
        let response = relay
            .handle(request(Method::POST, &webpush, &[], vec![]), PEER)
            .await;
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let sent = loop {
            if let Some(n) = fake.sent.lock().unwrap().pop() {
                break n;
            }
            tokio::task::yield_now().await;
        };
        assert!(
            matches!(&sent.target, Target::WebPush { endpoint, auth, .. } if endpoint == "https://up.example/push/abc" && auth == &[7; 16])
        );
        assert_eq!(sent.topic, None);
        assert_eq!(sent.instance, "acct-1");
        // A JMAP server pushing to a device on FCM.
        let (fcm, _) = endpoint_from(
            &relay,
            serde_json::json!({
                "transport": "fcm", "token": "fcm-token:APA91b_123",
                "instance": "acct-2",
            }),
        )
        .await;
        let response = relay
            .handle(
                request(
                    Method::POST,
                    &fcm,
                    &[("content-encoding", "aes128gcm")],
                    vec![1; 100],
                ),
                PEER,
            )
            .await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let sent = fake.sent.lock().unwrap().pop().unwrap();
        assert!(matches!(&sent.target, Target::Fcm { token } if token == "fcm-token:APA91b_123"));
        assert_eq!(sent.body, vec![1; 100]);
        // A way the relay stopped delivering: gone.
        fake.refused.lock().unwrap().push(Transport::Fcm);
        let status = relay
            .handle(request(Method::POST, &fcm, &[], vec![]), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::GONE);
        let refused = register(
            &relay,
            serde_json::json!({ "transport": "fcm", "token": "fcm-token:APA91b_123", "instance": "a" }),
        )
        .await;
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
        // What isn't a device's subscription is refused.
        for bad in [
            serde_json::json!({ "transport": "webpush", "endpoint": "http://up.example/x", "p256dh": point(), "auth": B64.encode([7u8; 16]), "instance": "a" }),
            serde_json::json!({ "transport": "webpush", "endpoint": "https://up.example/x", "p256dh": "AAAA", "auth": B64.encode([7u8; 16]), "instance": "a" }),
            serde_json::json!({ "transport": "webpush", "endpoint": "https://up.example/x", "p256dh": point(), "instance": "a" }),
            serde_json::json!({ "transport": "webpush", "endpoint": "https://up.example/x", "p256dh": point(), "auth": B64.encode([7u8; 16]), "instance": "a", "sandbox": true }),
            serde_json::json!({ "transport": "carrier-pigeon", "instance": "a" }),
        ] {
            assert_eq!(
                register(&relay, bad.clone()).await.status(),
                StatusCode::BAD_REQUEST,
                "{bad}"
            );
        }
        let info = relay
            .handle(request(Method::GET, "/v1/info", &[], vec![]), PEER)
            .await;
        let info: serde_json::Value = serde_json::from_str(&body(info).await).unwrap();
        assert_eq!(info["transports"], serde_json::json!(["apns", "webpush"]));
        assert_eq!(
            info["kinds"],
            serde_json::json!(["webpush", "graph", "gmail"])
        );
        assert_eq!(info["vapid"], "relay-vapid-key");
        assert_eq!(info["gmail_topic"], "projects/p/topics/gmail");
    }

    fn pubsub(address: &str) -> Vec<u8> {
        let data = base64::engine::general_purpose::STANDARD
            .encode(format!(r#"{{"emailAddress":"{address}","historyId":42}}"#));
        serde_json::json!({ "message": { "data": data, "messageId": "1" }, "subscription": "s" })
            .to_string()
            .into_bytes()
    }

    #[tokio::test]
    async fn gmail_pushes_reach_every_registration_for_the_address() {
        let (relay, fake) = relay();
        let (path, answer) = endpoint_from(
            &relay,
            serde_json::json!({
                "device_token": TOKEN, "topic": "tech.pinal.picacho", "instance": "gmail-1",
                "kind": "gmail", "account": "Someone@Gmail.com",
            }),
        )
        .await;
        assert_eq!(answer["topic"], "projects/p/topics/gmail");
        endpoint_from(
            &relay,
            serde_json::json!({
                "transport": "fcm", "token": "fcm-token:APA91b_123", "instance": "gmail-2",
                "kind": "gmail", "account": "someone@gmail.com",
            }),
        )
        .await;
        // Nobody pushes to the endpoint itself.
        let status = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::NOT_FOUND);
        // Pub/Sub's push, with the secret.
        let gmail = format!("/v1/gmail?secret={GMAIL_SECRET}");
        let response = relay
            .handle(
                request(
                    Method::POST,
                    &gmail,
                    &[("content-type", "application/json")],
                    pubsub("someone@gmail.com"),
                ),
                PEER,
            )
            .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let mut sent = Vec::new();
        while sent.len() < 2 {
            if let Some(n) = fake.sent.lock().unwrap().pop() {
                sent.push(n);
            }
            tokio::task::yield_now().await;
        }
        let mut instances: Vec<&str> = sent.iter().map(|d| d.instance.as_str()).collect();
        instances.sort();
        assert_eq!(instances, ["gmail-1", "gmail-2"]);
        assert!(sent.iter().all(|d| d.body.is_empty() && d.urgent));
        // Without the secret, or for nobody's address: nothing.
        let wrong = relay
            .handle(
                request(
                    Method::POST,
                    "/v1/gmail?secret=nope",
                    &[],
                    pubsub("someone@gmail.com"),
                ),
                PEER,
            )
            .await;
        assert_eq!(wrong.status(), StatusCode::FORBIDDEN);
        let nobody = relay
            .handle(
                request(Method::POST, &gmail, &[], pubsub("nobody@gmail.com")),
                PEER,
            )
            .await;
        assert_eq!(nobody.status(), StatusCode::NO_CONTENT);
        let malformed = relay
            .handle(request(Method::POST, &gmail, &[], b"{}".to_vec()), PEER)
            .await;
        assert_eq!(malformed.status(), StatusCode::NO_CONTENT);
        tokio::task::yield_now().await;
        assert!(fake.sent.lock().unwrap().is_empty());
        // Unregistered: no longer told.
        let response = relay
            .handle(
                request(
                    Method::POST,
                    "/v1/unregister",
                    &[("content-type", "application/json")],
                    serde_json::json!({ "endpoint": format!("{ORIGIN}{path}"), "account": "someone@gmail.com" })
                        .to_string()
                        .into_bytes(),
                ),
                PEER,
            )
            .await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            relay
                .gmail()
                .unwrap()
                .endpoints("someone@gmail.com", now_unix())
                .len(),
            1
        );
        // Gmail's registrations name their account, and only theirs do.
        for bad in [
            serde_json::json!({ "device_token": TOKEN, "topic": "tech.pinal.picacho", "instance": "a", "kind": "gmail" }),
            serde_json::json!({ "device_token": TOKEN, "topic": "tech.pinal.picacho", "instance": "a", "kind": "gmail", "account": "nope" }),
            serde_json::json!({ "device_token": TOKEN, "topic": "tech.pinal.picacho", "instance": "a", "account": "a@b.c" }),
        ] {
            assert_eq!(
                register(&relay, bad.clone()).await.status(),
                StatusCode::BAD_REQUEST,
                "{bad}"
            );
        }
    }

    #[tokio::test]
    async fn proton_registrations_hold_a_connection_for_the_device() {
        let (relay, _) = relay();
        let base = serde_json::json!({
            "transport": "fcm", "token": "device-fcm-token-123", "instance": "proton-1",
            "kind": "proton", "android_id": "4660", "security_token": "77",
        });
        // Off unless configured.
        assert_eq!(
            register(&relay, base.clone()).await.status(),
            StatusCode::FORBIDDEN
        );
        let dir = std::env::temp_dir().join(format!("relay-proton-server-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = std::sync::Arc::new(Fake {
            sent: Mutex::new(Vec::new()),
            answer: Mutex::new(Outcome::Delivered(String::new())),
            refused: Mutex::new(Vec::new()),
        });
        let relay = Relay::new(
            Settings {
                origin: ORIGIN.into(),
                topics: vec!["tech.pinal.picacho".into()],
                seal_key: [5; 32],
                old_seal_keys: Vec::new(),
                trust_proxy: false,
                trusted_proxies: Vec::new(),
                allow_sandbox: true,
                register_limit: (100, 600),
                push_limit: (3, 60),
                device_push_limit: (100, 600),
                sender_limit: (100, 600),
                gmail: None,
                proton: Some(ProtonSettings {
                    state_dir: dir.clone(),
                    most: 1,
                    tls: Proton::<std::sync::Arc<Fake>>::connector(rustls::RootCertStore::empty())
                        .unwrap(),
                    // Nowhere: the connection fails and is tried again.
                    address: ("127.0.0.1".into(), 1),
                }),

                tuta: None,
            },
            fake,
        );
        let response = register(&relay, base.clone()).await;
        assert_eq!(response.status(), StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&body(response).await).unwrap();
        let path = v["endpoint"].as_str().unwrap()[ORIGIN.len()..].to_owned();
        assert_eq!(relay.proton().unwrap().len(), 1);
        // Registering again renews it; another device has no room (most 1).
        assert_eq!(
            register(&relay, base.clone()).await.status(),
            StatusCode::OK
        );
        let mut other = base.clone();
        other["android_id"] = "999".into();
        assert_eq!(
            register(&relay, other).await.status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        // Nobody pushes to the endpoint itself.
        let status = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::NOT_FOUND);
        // Credentials are needed, and only Proton gives them.
        let mut bare = base.clone();
        bare.as_object_mut().unwrap().remove("security_token");
        assert_eq!(
            register(&relay, bare).await.status(),
            StatusCode::BAD_REQUEST
        );
        let mut graph = base.clone();
        graph["kind"] = "graph".into();
        assert_eq!(
            register(&relay, graph).await.status(),
            StatusCode::BAD_REQUEST
        );
        assert!(relay.info_kinds().contains(&"proton"));
        // Dropped by its owner only.
        let unregister = |android_id: &str, token: &str| {
            request(
                Method::POST,
                "/v1/unregister",
                &[("content-type", "application/json")],
                serde_json::json!({ "android_id": android_id, "security_token": token })
                    .to_string()
                    .into_bytes(),
            )
        };
        let status = relay.handle(unregister("4660", "1"), PEER).await.status();
        assert_eq!(status, StatusCode::NOT_FOUND);
        let status = relay.handle(unregister("4660", "77"), PEER).await.status();
        assert_eq!(status, StatusCode::OK);
        assert!(relay.proton().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn tuta_registrations_follow_the_accounts_stream() {
        let (relay, _) = relay();
        let stream = crate::tuta::tests::stream("abc123");
        let base = serde_json::json!({
            "transport": "fcm", "token": "device-fcm-token-123", "instance": "tuta-1",
            "kind": "tuta", "tuta": stream,
        });
        // Off unless configured.
        assert_eq!(
            register(&relay, base.clone()).await.status(),
            StatusCode::FORBIDDEN
        );
        let dir = std::env::temp_dir().join(format!("relay-tuta-server-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = std::sync::Arc::new(Fake {
            sent: Mutex::new(Vec::new()),
            answer: Mutex::new(Outcome::Delivered(String::new())),
            refused: Mutex::new(Vec::new()),
        });
        let (client, _) = crate::tuta::tests::tls();
        let relay = Relay::new(
            Settings {
                origin: ORIGIN.into(),
                topics: vec!["tech.pinal.picacho".into()],
                seal_key: [5; 32],
                old_seal_keys: Vec::new(),
                trust_proxy: false,
                trusted_proxies: Vec::new(),
                allow_sandbox: true,
                register_limit: (100, 600),
                push_limit: (3, 60),
                device_push_limit: (100, 600),
                sender_limit: (100, 600),
                gmail: None,
                proton: None,
                tuta: Some(TutaSettings {
                    state_dir: dir.clone(),
                    most: 1,
                    client,
                    // Nowhere: the stream fails and is tried again.
                    origin: "https://127.0.0.1:1".into(),
                }),
            },
            fake,
        );
        let response = register(&relay, base.clone()).await;
        assert_eq!(response.status(), StatusCode::OK);
        let v: serde_json::Value = serde_json::from_str(&body(response).await).unwrap();
        let endpoint = v["endpoint"].as_str().unwrap().to_owned();
        let path = endpoint[ORIGIN.len()..].to_owned();
        assert_eq!(relay.tuta().unwrap().len(), 1);
        assert!(relay.info_kinds().contains(&"tuta"));
        // Another account has no room (most 1).
        let mut other = base.clone();
        other["tuta"] = serde_json::to_value(crate::tuta::tests::stream("other")).unwrap();
        assert_eq!(
            register(&relay, other).await.status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        // Nobody pushes to the endpoint itself.
        let status = relay
            .handle(request(Method::POST, &path, &[], vec![]), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::NOT_FOUND);
        // The stream is needed, checked, and only Tuta gives one.
        let mut bare = base.clone();
        bare.as_object_mut().unwrap().remove("tuta");
        assert_eq!(
            register(&relay, bare).await.status(),
            StatusCode::BAD_REQUEST
        );
        let mut bad = base.clone();
        bad["tuta"]["client"] = "1; evil".into();
        assert_eq!(
            register(&relay, bad).await.status(),
            StatusCode::BAD_REQUEST
        );
        let mut graph = base.clone();
        graph["kind"] = "graph".into();
        assert_eq!(
            register(&relay, graph).await.status(),
            StatusCode::BAD_REQUEST
        );
        // Dropped with its endpoint only.
        let unregister = |endpoint: &str| {
            request(
                Method::POST,
                "/v1/unregister",
                &[("content-type", "application/json")],
                serde_json::json!({ "endpoint": endpoint, "tuta_identifier": "abc123" })
                    .to_string()
                    .into_bytes(),
            )
        };
        let status = relay
            .handle(unregister(&format!("{ORIGIN}/v1/push/other")), PEER)
            .await
            .status();
        assert_eq!(status, StatusCode::NOT_FOUND);
        let status = relay.handle(unregister(&endpoint), PEER).await.status();
        assert_eq!(status, StatusCode::OK);
        assert!(relay.tuta().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
