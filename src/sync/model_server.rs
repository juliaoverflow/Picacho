//! A language model server the person runs themselves and speaks the
//! OpenAI chat completions API: Ollama, llama.cpp's `llama-server`, LM
//! Studio, vLLM and the like, on this computer or on their own network
//! (a LAN, a Tailscale tailnet), never on the internet.
//!
//! Where it may be is decided before any connection, by the addresses its
//! name has (`resolve`) and how far the person's and the organization's
//! settings let mail go (`Reach`): this computer only (loopback), or this
//! computer and private networks (RFC 1918, carrier-grade NAT as Tailscale
//! uses it, IPv6 unique local and link-local addresses). An address on
//! the internet is refused whatever the reach. The connection then goes to
//! the addresses checked, and nowhere else: no proxy (one would see the
//! mail, and can't reach a private network anyway), no redirects, and the
//! name pinned to what was looked up, so a name that changes its answer
//! between the check and the connection can't point it elsewhere.
//!
//! What the server sends is bounded (`MAX_*`) and read as plain text: a
//! model's answer, or the names of its models. Asking stops as soon as the
//! caller cancels: the request runs on a thread of its own, left to end
//! by itself.
use anyhow::{Context, Result, bail, ensure};
use std::io::{BufRead, BufReader, Read};
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

/// The longest wait for a connection.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// The longest a whole answer may take: a large model on a laptop reads a
/// long prompt for minutes before it writes.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// The longest wait for the list of models.
pub const LIST_TIMEOUT: Duration = Duration::from_secs(10);
/// The most of an answer kept, in bytes.
pub const MAX_ANSWER_BYTES: usize = 256 * 1024;
/// The most read of a response, in bytes (an answer streamed as events is
/// several times its text).
pub const MAX_RESPONSE_BYTES: u64 = 8 << 20;
/// The longest line of a streamed answer read.
pub const MAX_LINE_BYTES: usize = 256 * 1024;
/// Tokens asked for beyond the answer's: a reasoning model (Qwen3,
/// DeepSeek R1) spends some thinking first, which callers take out
/// (`summarize::output::without_thinking`), or the server sends apart.
pub const THINKING_TOKENS: usize = 1024;
/// The most models listed, and the longest name kept.
pub const MAX_MODELS: usize = 256;
pub const MAX_MODEL_NAME: usize = 256;
/// The most addresses a name may have.
pub const MAX_ADDRESSES: usize = 16;
/// The longest address taken, and the longest key.
pub const MAX_URL: usize = 2048;
pub const MAX_KEY: usize = 4096;

/// How far mail may go to a model server: an order, `Off` least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reach {
    /// Nowhere.
    Off,
    /// This computer only.
    Loopback,
    /// This computer and private networks.
    Network,
}

/// Where an address is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Loopback,
    Private,
}

/// Where `ip` is, or `None` for an address on the internet (or none a
/// server listens on: unspecified, multicast, broadcast, reserved).
pub fn place(ip: IpAddr) -> Option<Place> {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            if v4.is_loopback() {
                Some(Place::Loopback)
            } else if v4.is_private()
                || v4.is_link_local()
                // 100.64.0.0/10: carrier-grade NAT, Tailscale's addresses.
                || (a == 100 && (64..128).contains(&b))
            {
                Some(Place::Private)
            } else {
                None
            }
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return place(IpAddr::V4(v4));
            }
            let s = v6.segments();
            if v6.is_loopback() {
                Some(Place::Loopback)
            } else if (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80 {
                // fc00::/7, unique local (Tailscale's fd7a:115c:a1e0::/48);
                // fe80::/10, link-local.
                Some(Place::Private)
            } else {
                None
            }
        }
    }
}

/// Whether `reach` lets mail go to an address in `place`.
pub fn reaches(reach: Reach, place: Place) -> bool {
    match place {
        Place::Loopback => reach >= Reach::Loopback,
        Place::Private => reach >= Reach::Network,
    }
}

/// Why a server can't be asked, before anything is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not an `http://` or `https://` address of a server.
    BadAddress,
    /// Nothing may be sent to a model server.
    Off,
    /// The server is on the internet.
    Internet,
    /// The server is on another computer, and only this one is allowed.
    NotThisComputer,
    /// Its name has no address.
    Unresolved,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refused::BadAddress => t!("ask-server-bad-address"),
            Refused::Off => t!("ask-server-off"),
            Refused::Internet => t!("ask-server-internet"),
            Refused::NotThisComputer => t!("ask-server-not-this-computer"),
            Refused::Unresolved => t!("ask-server-unresolved"),
        })
    }
}

impl std::error::Error for Refused {}

/// The error asking ends with once the caller cancels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// `text` as a server's base address: `http://` or `https://`, a host, an
/// optional port and path; no user, query or fragment. The path ends with
/// "/" (relative requests go under it), and a bare host gets "/v1/", where
/// every server of this kind answers.
pub fn base_url(text: &str) -> Result<url::Url, Refused> {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_URL || text.chars().any(char::is_control) {
        return Err(Refused::BadAddress);
    }
    let mut url = url::Url::parse(text).map_err(|_| Refused::BadAddress)?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Refused::BadAddress);
    }
    let path = url.path().trim_end_matches('/').to_owned();
    if path.is_empty() {
        url.set_path("/v1/");
    } else {
        url.set_path(&format!("{path}/"));
    }
    Ok(url)
}

/// The addresses `url`'s host has, each checked against `reach`: an IP
/// address as written, a name looked up (`lookup`), refused where any of
/// its addresses is outside the reach (an answer mixing a private and a
/// public address goes nowhere).
pub fn resolve_with(
    url: &url::Url,
    reach: Reach,
    lookup: impl FnOnce(&str, u16) -> std::io::Result<Vec<SocketAddr>>,
) -> Result<Vec<SocketAddr>, Refused> {
    if reach == Reach::Off {
        return Err(Refused::Off);
    }
    let port = url.port_or_known_default().ok_or(Refused::BadAddress)?;
    let addresses: Vec<SocketAddr> = match url.host() {
        Some(url::Host::Ipv4(ip)) => vec![SocketAddr::new(ip.into(), port)],
        Some(url::Host::Ipv6(ip)) => vec![SocketAddr::new(ip.into(), port)],
        Some(url::Host::Domain(name)) => {
            let mut found = lookup(name, port).map_err(|_| Refused::Unresolved)?;
            found.truncate(MAX_ADDRESSES);
            found
        }
        None => return Err(Refused::BadAddress),
    };
    if addresses.is_empty() {
        return Err(Refused::Unresolved);
    }
    for a in &addresses {
        match place(a.ip()) {
            None => return Err(Refused::Internet),
            Some(p) if !reaches(reach, p) => return Err(Refused::NotThisComputer),
            Some(_) => {}
        }
    }
    Ok(addresses)
}

/// `resolve_with`, names looked up by the system.
pub fn resolve(url: &url::Url, reach: Reach) -> Result<Vec<SocketAddr>, Refused> {
    resolve_with(url, reach, |name, port| {
        Ok((name, port).to_socket_addrs()?.collect())
    })
}

/// A server, as the person set it up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    /// Its base address (`base_url`).
    pub base: url::Url,
    /// The model asked.
    pub model: String,
    /// Its key, sent as a bearer token, where it asks for one.
    pub key: Option<String>,
}

/// A client for `endpoint`, connecting to `addresses` alone.
fn client(
    endpoint: &Endpoint,
    addresses: &[SocketAddr],
    timeout: Duration,
) -> Result<reqwest::blocking::Client> {
    let mut builder = crate::sync::proxy::http_client()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(timeout)
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")));
    if let Some(url::Host::Domain(name)) = endpoint.base.host() {
        builder = builder.resolve_to_addrs(name, addresses);
    }
    Ok(builder.build()?)
}

/// `request` with the key, where there is one.
fn authorized(
    request: reqwest::blocking::RequestBuilder,
    endpoint: &Endpoint,
) -> reqwest::blocking::RequestBuilder {
    match endpoint
        .key
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
    {
        Some(key) => request.bearer_auth(key),
        None => request,
    }
}

/// The names of the models `endpoint` serves (`GET models`), within
/// `reach`.
pub fn models(endpoint: &Endpoint, reach: Reach) -> Result<Vec<String>> {
    let addresses = resolve(&endpoint.base, reach)?;
    let client = client(endpoint, &addresses, LIST_TIMEOUT)?;
    let url = endpoint.base.join("models").context(Refused::BadAddress)?;
    let response = authorized(client.get(url), endpoint)
        .send()
        .with_context(|| t!("ask-server-unreachable"))?;
    let status = response.status();
    ensure!(
        status.is_success(),
        t!("ask-server-answered", status = status.as_u16())
    );
    let mut body = Vec::new();
    response
        .take(MAX_RESPONSE_BYTES)
        .read_to_end(&mut body)
        .with_context(|| t!("ask-server-unreachable"))?;
    Ok(model_names(&body))
}

/// The model names in a `models` answer (`{"data": [{"id": …}]}`; Ollama's
/// own `{"models": [{"name": …}]}` too), each once, bounded.
pub fn model_names(body: &[u8]) -> Vec<String> {
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(body) else {
        return Vec::new();
    };
    let listed = json
        .get("data")
        .or_else(|| json.get("models"))
        .and_then(|v| v.as_array());
    let mut out: Vec<String> = Vec::new();
    for item in listed.into_iter().flatten() {
        let name = item
            .get("id")
            .or_else(|| item.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let name = plain_line(name, MAX_MODEL_NAME);
        if !name.is_empty() && !out.contains(&name) {
            out.push(name);
        }
        if out.len() >= MAX_MODELS {
            break;
        }
    }
    out
}

/// `text` as one line of at most `max` characters, without control
/// characters.
fn plain_line(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// One request: Picacho's instructions, and the turn they're about.
#[derive(Clone, Debug)]
pub struct Chat<'a> {
    pub system: &'a str,
    pub user: &'a str,
    pub max_tokens: usize,
    pub temperature: f32,
}

/// The request's body: streamed, the instructions as the system's message,
/// room for thinking besides the answer.
pub fn request_body(model: &str, chat: &Chat) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "messages": [
            { "role": "system", "content": chat.system },
            { "role": "user", "content": chat.user },
        ],
        "max_tokens": chat.max_tokens + THINKING_TOKENS,
        "temperature": chat.temperature,
        "stream": true,
    })
}

/// What a streamed line adds to the answer: a `data:` event's first
/// choice's `delta.content` (or a whole `message.content`, which some
/// servers send in one event); `None` once `data: [DONE]` ends it.
pub fn streamed(line: &str) -> Option<String> {
    let Some(data) = line.trim().strip_prefix("data:") else {
        return Some(String::new());
    };
    let data = data.trim();
    if data == "[DONE]" {
        return None;
    }
    let Ok(json) = serde_json::from_str::<serde_json::Value>(data) else {
        return Some(String::new());
    };
    Some(content(&json))
}

/// The first choice's text in a chat completion, whole or a piece of one.
pub fn content(json: &serde_json::Value) -> String {
    let choice = json.get("choices").and_then(|c| c.get(0));
    choice
        .and_then(|c| c.get("delta").or_else(|| c.get("message")))
        .and_then(|m| m.get("content"))
        .and_then(|t| t.as_str())
        .unwrap_or_default()
        .to_owned()
}

/// Reads an answer from `body`: streamed events (`streamed`) where
/// `stream`, else one JSON completion; at most `MAX_ANSWER_BYTES`.
pub fn read_answer(body: impl Read, stream: bool, sink: &mpsc::Sender<String>) -> Result<String> {
    let body = body.take(MAX_RESPONSE_BYTES);
    if !stream {
        let mut bytes = Vec::new();
        BufReader::new(body).read_to_end(&mut bytes)?;
        let json: serde_json::Value =
            serde_json::from_slice(&bytes).with_context(|| t!("ask-server-unreadable"))?;
        let mut text = content(&json);
        truncate(&mut text, MAX_ANSWER_BYTES);
        return Ok(text);
    }
    let mut reader = BufReader::new(body);
    let mut answer = String::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        let n = (&mut reader)
            .take(MAX_LINE_BYTES as u64 + 1)
            .read_until(b'\n', &mut line)?;
        if n == 0 {
            break;
        }
        ensure!(line.len() <= MAX_LINE_BYTES, t!("ask-server-unreadable"));
        let text = String::from_utf8_lossy(&line);
        match streamed(&text) {
            None => break,
            Some(piece) if !piece.is_empty() => {
                answer.push_str(&piece);
                // The caller may have gone (cancelled): reading on is
                // only waste.
                if sink.send(piece).is_err() {
                    bail!(Cancelled);
                }
                if answer.len() >= MAX_ANSWER_BYTES {
                    truncate(&mut answer, MAX_ANSWER_BYTES);
                    break;
                }
            }
            Some(_) => {}
        }
    }
    Ok(answer)
}

fn truncate(text: &mut String, max: usize) {
    if text.len() > max {
        let mut end = max;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
}

/// `endpoint`'s answer to `chat`, within `reach`. Ends with `Cancelled`
/// as soon as `cancel` is raised; the request is left to end on its own
/// thread. Blocks; run off the window's thread.
pub fn chat(endpoint: &Endpoint, reach: Reach, chat: &Chat, cancel: &AtomicBool) -> Result<String> {
    let addresses = resolve(&endpoint.base, reach)?;
    let client = client(endpoint, &addresses, ANSWER_TIMEOUT)?;
    let url = endpoint
        .base
        .join("chat/completions")
        .context(Refused::BadAddress)?;
    let body = request_body(&endpoint.model, chat);
    let request = authorized(client.post(url), endpoint).json(&body);
    let (pieces, received) = mpsc::channel::<String>();
    let (done, finished) = mpsc::channel::<Result<String>>();
    std::thread::Builder::new()
        .name("picacho-model-server".into())
        .spawn(move || {
            let answer = (|| {
                let response = request
                    .send()
                    .with_context(|| t!("ask-server-unreachable"))?;
                let status = response.status();
                ensure!(
                    status.is_success(),
                    t!("ask-server-answered", status = status.as_u16())
                );
                let stream = response
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|t| t.to_ascii_lowercase().starts_with("text/event-stream"));
                read_answer(response, stream, &pieces)
            })();
            let _ = done.send(answer);
        })?;
    loop {
        if cancel.load(Ordering::Relaxed) {
            bail!(Cancelled);
        }
        match finished.recv_timeout(Duration::from_millis(100)) {
            Ok(answer) => return answer,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Pieces are only a sign of life here; the answer comes
                // whole at the end.
                while received.try_recv().is_ok() {}
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => bail!(t!("ask-server-unreachable")),
        }
    }
}

#[cfg(test)]
#[path = "model_server_tests.rs"]
mod tests;
