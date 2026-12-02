//! The relay's HTTP API.
//!
//! - `POST /v1/register` (the app): `{"device_token", "topic", "sandbox",
//!   "instance", "vapid", "kind"}` → `{"endpoint"}`, a push endpoint for
//!   that registration (sealed, see `seal`): Web Push's, or (`"kind":
//!   "graph"`) a Microsoft Graph subscription's `notificationUrl`.
//! - `POST /v1/push/<token>` (the push sender, RFC 8030 §5): the encrypted
//!   message, passed on to the device through APNs. `201 Created` once
//!   APNs took it; `404` for an endpoint this relay didn't make, `410` once
//!   the device token is no longer valid (RFC 8030 §6.2: the sender then
//!   drops the subscription), `401`/`403` for pushes not signed with the
//!   subscription's VAPID key, `413` for bodies over 4096 bytes, `429`
//!   when the endpoint sends too many. For Graph: its validation request
//!   (`?validationToken=`) has the token echoed as plain text; a change
//!   notification is answered `202 Accepted` at once (Graph wants an answer
//!   within three seconds) and passed on as a bare "check the account".
//! - `GET /healthz`: `ok`.
//!
//! Nothing is kept: neither the registrations (they're in the endpoints)
//! nor the messages (APNs holds what waits for a device). The log names
//! endpoints by a fingerprint, never by their token.
use crate::apns::{self, Notification, Outcome, Sender};
use crate::limit::Limiter;
use crate::seal::{self, Kind, Registration, Sealer};
use crate::{vapid, webpush};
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

/// The relay's state, shared by every connection.
pub struct Relay<S> {
    origin: String,
    topics: Vec<String>,
    sealer: Sealer,
    sender: Arc<S>,
    /// Graph's notifications are passed on after they're answered.
    deliveries: Arc<tokio::sync::Semaphore>,
    trust_proxy: bool,
    registrations: Limiter<IpAddr>,
    pushes: Limiter<[u8; 16]>,
}

/// What a relay is made with, apart from its sender.
pub struct Settings {
    pub origin: String,
    pub topics: Vec<String>,
    pub seal_key: [u8; 32],
    pub old_seal_keys: Vec<[u8; 32]>,
    pub trust_proxy: bool,
    pub register_limit: (u32, u32),
    pub push_limit: (u32, u32),
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterRequest {
    device_token: String,
    topic: String,
    #[serde(default)]
    sandbox: bool,
    instance: String,
    #[serde(default)]
    vapid: Option<String>,
    /// "webpush" (the default) or "graph".
    #[serde(default)]
    kind: Option<String>,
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

impl<S: Sender> Relay<S> {
    pub fn new(settings: Settings, sender: S) -> Self {
        Self {
            origin: settings.origin,
            topics: settings.topics,
            sealer: Sealer::new(&settings.seal_key, &settings.old_seal_keys),
            sender: Arc::new(sender),
            deliveries: Arc::new(tokio::sync::Semaphore::new(GRAPH_DELIVERIES)),
            trust_proxy: settings.trust_proxy,
            registrations: Limiter::new(settings.register_limit.0, settings.register_limit.1),
            pushes: Limiter::new(settings.push_limit.0, settings.push_limit.1),
        }
    }

    /// The client's address: the connection's, or the proxy's last
    /// X-Forwarded-For entry when the relay is told to trust it.
    fn client<B>(&self, request: &Request<B>, peer: IpAddr) -> IpAddr {
        if !self.trust_proxy {
            return peer;
        }
        request
            .headers()
            .get("x-forwarded-for")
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
            (&Method::POST, "/v1/register") => {
                let client = self.client(&request, peer);
                self.register(request, client).await
            }
            (&Method::POST, p) if p.starts_with(PUSH_PATH) => {
                let token = p[PUSH_PATH.len()..].to_owned();
                self.push(request, &token).await
            }
            (_, "/healthz" | "/v1/register") => {
                text(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
            }
            (_, p) if p.starts_with(PUSH_PATH) => {
                text(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
            }
            _ => text(StatusCode::NOT_FOUND, "not found"),
        }
    }

    async fn register<B>(&self, request: Request<B>, client: IpAddr) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        if let Err(wait) = self.registrations.take(&client, Instant::now()) {
            return retry_after(
                text(StatusCode::TOO_MANY_REQUESTS, "too many registrations"),
                wait,
            );
        }
        let json_type = request
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| {
                v.trim()
                    .to_ascii_lowercase()
                    .starts_with("application/json")
            });
        if !json_type {
            return text(StatusCode::UNSUPPORTED_MEDIA_TYPE, "send JSON");
        }
        let body = match read_body(request.into_body(), MAX_REGISTER).await {
            Ok(b) => b,
            Err(status) => return text(status, "the request couldn't be read"),
        };
        let Ok(asked) = serde_json::from_slice::<RegisterRequest>(&body) else {
            return text(StatusCode::BAD_REQUEST, "the registration is malformed");
        };
        let Some(topic) = self.topics.iter().position(|t| *t == asked.topic) else {
            return text(StatusCode::FORBIDDEN, "this relay doesn't serve that app");
        };
        let Some(device_token) = unhex(asked.device_token.trim()) else {
            return text(
                StatusCode::BAD_REQUEST,
                "the device token must be hexadecimal",
            );
        };
        let kind = match asked.kind.as_deref() {
            None | Some("webpush") => Kind::WebPush,
            Some("graph") => Kind::Graph,
            Some(_) => return text(StatusCode::BAD_REQUEST, "the kind must be webpush or graph"),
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
            device_token,
            instance: asked.instance,
            sandbox: asked.sandbox,
            topic: topic as u8,
            vapid,
            kind,
        };
        if let Err(why) = registration.check() {
            return text(StatusCode::BAD_REQUEST, why);
        }
        let token = self.sealer.seal(&registration);
        json(
            StatusCode::OK,
            &serde_json::json!({ "endpoint": format!("{}{PUSH_PATH}{token}", self.origin) }),
        )
    }

    async fn push<B>(&self, request: Request<B>, token: &str) -> Response<Full<Bytes>>
    where
        B: Body<Data = Bytes>,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let Some(registration) = self.sealer.open(token) else {
            return text(StatusCode::NOT_FOUND, "no such subscription");
        };
        let Some(topic) = self.topics.get(usize::from(registration.topic)) else {
            // The topic was taken off APNS_TOPICS since.
            return text(StatusCode::GONE, "this relay no longer serves that app");
        };
        let fingerprint = seal::fingerprint(token);
        if let Err(wait) = self.pushes.take(&fingerprint, Instant::now()) {
            return retry_after(text(StatusCode::TOO_MANY_REQUESTS, "too many pushes"), wait);
        }
        if registration.kind == Kind::Graph {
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
        let notification = Notification {
            device_token: hex(&registration.device_token),
            topic: topic.clone(),
            sandbox: registration.sandbox,
            priority: match message.urgency {
                webpush::Urgency::VeryLow | webpush::Urgency::Low => 5,
                webpush::Urgency::Normal | webpush::Urgency::High => 10,
            },
            expiration: if message.ttl == 0 {
                0
            } else {
                now_unix() + u64::from(message.ttl)
            },
            // One account's messages replace each other while waiting.
            collapse_id: message
                .topic
                .as_ref()
                .map(|t| format!("{}.{t}", hex(&fingerprint[..4]))),
            payload: apns::payload(&registration.instance, &body),
        };
        match self.sender.send(notification).await {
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

impl<S: Sender> Relay<S> {
    /// A request to a Graph subscription's endpoint: its validation, or a
    /// change notification.
    async fn graph<B>(
        &self,
        request: Request<B>,
        registration: &Registration,
        topic: &str,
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
        if let Err(status) = read_body(request.into_body(), MAX_GRAPH_BODY).await {
            return text(status, "the notification couldn't be read");
        }
        let Ok(permit) = self.deliveries.clone().try_acquire_owned() else {
            return retry_after(
                text(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "too many notifications on their way",
                ),
                Duration::from_secs(10),
            );
        };
        let notification = Notification {
            device_token: hex(&registration.device_token),
            topic: topic.to_owned(),
            sandbox: registration.sandbox,
            priority: 10,
            expiration: now_unix() + 3600,
            // A burst of changes makes one check.
            collapse_id: Some(format!("{}.graph", hex(&fingerprint[..4]))),
            payload: apns::payload(&registration.instance, &[]),
        };
        let sender = self.sender.clone();
        let name = hex(&fingerprint[..6]);
        tokio::spawn(async move {
            let _permit = permit;
            match sender.send(notification).await {
                Outcome::Delivered(_) => {}
                Outcome::Gone => eprintln!("relay: endpoint {name} no longer reaches its device"),
                Outcome::Throttled(_) => eprintln!("relay: APNs throttled a push for {name}"),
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
    use base64::Engine as _;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
    use std::sync::Mutex;

    /// Records what it was asked to send and answers as told.
    struct Fake {
        sent: Mutex<Vec<Notification>>,
        answer: Mutex<Outcome>,
    }

    impl Sender for std::sync::Arc<Fake> {
        async fn send(&self, notification: Notification) -> Outcome {
            self.sent.lock().unwrap().push(notification);
            self.answer.lock().unwrap().clone()
        }
    }

    const ORIGIN: &str = "https://push.example";
    const TOKEN: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";

    fn relay() -> (Relay<std::sync::Arc<Fake>>, std::sync::Arc<Fake>) {
        let fake = std::sync::Arc::new(Fake {
            sent: Mutex::new(Vec::new()),
            answer: Mutex::new(Outcome::Delivered(
                "5b1c3a2e-1111-2222-3333-444455556666".into(),
            )),
        });
        let relay = Relay::new(
            Settings {
                origin: ORIGIN.into(),
                topics: vec!["tech.pinal.picacho".into()],
                seal_key: [5; 32],
                old_seal_keys: Vec::new(),
                trust_proxy: false,
                register_limit: (100, 600),
                push_limit: (3, 60),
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
        assert_eq!(sent.device_token, TOKEN);
        assert_eq!(sent.topic, "tech.pinal.picacho");
        assert!(sent.sandbox);
        assert_eq!(sent.priority, 5);
        assert!(sent.expiration > now_unix());
        assert!(sent.collapse_id.unwrap().ends_with(".mail"));
        let payload: serde_json::Value = serde_json::from_slice(&sent.payload).unwrap();
        assert_eq!(
            payload["picacho"]["i"],
            "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11"
        );
        assert_eq!(payload["picacho"]["b"], B64.encode(&message));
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
        let payload: serde_json::Value = serde_json::from_slice(&sent.payload).unwrap();
        assert_eq!(
            payload["picacho"]["i"],
            "0b7f6a2e-4c1d-4f7e-9a51-3f0f4a6c2d11"
        );
        assert!(payload["picacho"].get("b").is_none());
        assert_eq!(sent.priority, 10);
        assert!(sent.collapse_id.unwrap().ends_with(".graph"));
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
}
