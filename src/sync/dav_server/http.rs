//! The DAV server over HTTP/1.1, on loopback alone (`127.0.0.1` and `::1`):
//! apps on this device reach it, nothing else does. Plain HTTP, as the
//! traffic never leaves the device.
//!
//! Loopback is reachable by every other user of a computer, every other
//! app on a phone, and web pages (DNS rebinding), so every request is
//! authenticated (Basic, each app its own generated password, `Gate`), its
//! `Host` must name loopback, and one a browser sends (with `Origin`) is
//! refused; no CORS headers are ever sent. Bodies, connections and how
//! long a request may take to arrive are bounded.
use super::{MAX_BODY, Repository, Request, Response, handle};
use anyhow::{Context, Result};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::{Bytes, Incoming};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

/// The most connections served at once; more wait to be accepted.
pub const MAX_CONNECTIONS: usize = 32;
/// How long a request's header may take to arrive.
const HEADER_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a refused sign-in waits before it's answered.
const REFUSED_WAIT: Duration = Duration::from_millis(300);

/// Who may ask, and what each app sees.
pub trait Gate: Send + Sync + 'static {
    /// The repository of the app whose credentials these are; None where
    /// they're no app's.
    fn open(&self, user: &str, password: &str) -> Option<Box<dyn Repository>>;
    /// Why requests are refused just now (the app lock), if they are.
    fn refusal(&self) -> Option<String>;
}

/// A running server: stops when dropped.
pub struct Server {
    port: u16,
    stop: Option<futures::channel::oneshot::Sender<()>>,
    thread: Option<crate::sys::thread::JoinHandle<()>>,
}

impl Server {
    /// The port it listens on.
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Whether `host` (a `Host` header) names loopback: `127.0.0.1`,
/// `localhost` or `[::1]`, with this port or none.
pub fn loopback_host(host: &str, port: u16) -> bool {
    let (name, given) = match host.rsplit_once(':') {
        Some((n, p)) if !n.ends_with(':') && (n.starts_with('[') || !n.contains(':')) => {
            (n, Some(p))
        }
        _ => (host, None),
    };
    let name_ok = matches!(
        name.to_ascii_lowercase().as_str(),
        "127.0.0.1" | "localhost" | "[::1]"
    );
    name_ok && given.is_none_or(|p| p.parse::<u16>().ok() == Some(port))
}

/// The user and password of a Basic `Authorization` header.
pub fn basic(header: &str) -> Option<(String, String)> {
    let (scheme, value) = header.trim().split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") {
        return None;
    }
    let decoded =
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, value.trim()).ok()?;
    let text = String::from_utf8(decoded).ok()?;
    let (user, password) = text.split_once(':')?;
    Some((user.to_owned(), password.to_owned()))
}

/// Starts serving on `port` of loopback (0: any free one), IPv4 and, where
/// the system has it, IPv6.
pub fn serve(port: u16, gate: Arc<dyn Gate>) -> Result<Server> {
    let v4 = std::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
        .with_context(|| format!("127.0.0.1:{port}"))?;
    let port = v4.local_addr()?.port();
    let v6 = std::net::TcpListener::bind(SocketAddr::from((Ipv6Addr::LOCALHOST, port))).ok();
    v4.set_nonblocking(true)?;
    if let Some(l) = &v6 {
        l.set_nonblocking(true)?;
    }
    let (stop, stopped) = futures::channel::oneshot::channel::<()>();
    let thread = crate::sys::thread::Builder::new()
        .name("dav-server".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .max_blocking_threads(8)
                .enable_io()
                .enable_time()
                .thread_name("dav-server-io")
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Picacho: the CalDAV/CardDAV server couldn't start: {e}");
                    return;
                }
            };
            runtime.block_on(async move {
                let slots = Arc::new(tokio::sync::Semaphore::new(MAX_CONNECTIONS));
                let mut listeners = Vec::new();
                for l in std::iter::once(v4).chain(v6) {
                    match tokio::net::TcpListener::from_std(l) {
                        Ok(l) => listeners.push(l),
                        Err(e) => eprintln!("Picacho: the CalDAV/CardDAV server: {e}"),
                    }
                }
                let accepting = futures::future::join_all(
                    listeners
                        .into_iter()
                        .map(|l| Box::pin(accept(l, gate.clone(), slots.clone(), port))),
                );
                futures::future::select(Box::pin(accepting), stopped).await;
            });
            // Connections still open end with the runtime.
            runtime.shutdown_timeout(Duration::from_secs(2));
        })?;
    Ok(Server {
        port,
        stop: Some(stop),
        thread: Some(thread),
    })
}

async fn accept(
    listener: tokio::net::TcpListener,
    gate: Arc<dyn Gate>,
    slots: Arc<tokio::sync::Semaphore>,
    port: u16,
) {
    loop {
        let Ok(slot) = slots.clone().acquire_owned().await else {
            return;
        };
        let stream = match listener.accept().await {
            Ok((s, _)) => s,
            Err(_) => {
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let gate = gate.clone();
        tokio::spawn(async move {
            let service = hyper::service::service_fn(move |req| respond(gate.clone(), port, req));
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(hyper_util::rt::TokioTimer::new())
                .header_read_timeout(HEADER_TIMEOUT)
                .serve_connection(hyper_util::rt::TokioIo::new(stream), service)
                .await;
            drop(slot);
        });
    }
}

fn reply(r: Response) -> hyper::Response<Full<Bytes>> {
    let mut out = hyper::Response::new(Full::new(Bytes::from(r.body)));
    *out.status_mut() =
        hyper::StatusCode::from_u16(r.status).unwrap_or(hyper::StatusCode::INTERNAL_SERVER_ERROR);
    for (name, value) in r.headers {
        if let Ok(v) = hyper::header::HeaderValue::from_str(&value) {
            out.headers_mut().append(name, v);
        }
    }
    out
}

fn plain(status: u16, text: &str) -> hyper::Response<Full<Bytes>> {
    reply(Response {
        status,
        headers: vec![("Content-Type", "text/plain; charset=utf-8".into())],
        body: text.as_bytes().to_vec(),
    })
}

async fn respond(
    gate: Arc<dyn Gate>,
    port: u16,
    req: hyper::Request<Incoming>,
) -> Result<hyper::Response<Full<Bytes>>, std::convert::Infallible> {
    let header = |name: &str| {
        req.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };
    if !header("host").is_some_and(|h| loopback_host(&h, port)) {
        return Ok(plain(403, t!("sync-dav-server-this-device-only")));
    }
    if header("origin").is_some() {
        return Ok(plain(403, t!("sync-dav-server-no-web-pages")));
    }
    let Some((user, password)) = header("authorization").as_deref().and_then(basic) else {
        let mut r = plain(401, t!("sync-dav-server-sign-in"));
        r.headers_mut().insert(
            "WWW-Authenticate",
            hyper::header::HeaderValue::from_static("Basic realm=\"Picacho\", charset=\"UTF-8\""),
        );
        return Ok(r);
    };
    if let Some(why) = gate.refusal() {
        return Ok(plain(503, &why));
    }
    let method = req.method().as_str().to_owned();
    let path = percent_encoding::percent_decode_str(req.uri().path())
        .decode_utf8_lossy()
        .into_owned();
    let depth = header("depth").map(|d| match d.trim() {
        "0" => 0,
        "1" => 1,
        _ => u8::MAX,
    });
    let if_match = header("if-match");
    let if_none_match = header("if-none-match");
    let query = req.uri().query().unwrap_or_default().to_owned();
    let host = header("host");
    let content_type = header("content-type");
    let content_disposition = header("content-disposition");
    let destination = header("destination");
    let overwrite = header("overwrite");
    let if_header = header("if");
    let lock_token = header("lock-token");
    let timeout = header("timeout");
    // Every one sent, as one list (RFC 9110 §5.3).
    let all = |name: &str| {
        let values: Vec<&str> = req
            .headers()
            .get_all(name)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .collect();
        (!values.is_empty()).then(|| values.join(", "))
    };
    let accept = all("accept");
    let prefer = all("prefer");
    let brief = header("brief");
    let schedule_reply = header("schedule-reply");
    let if_schedule_tag_match = header("if-schedule-tag-match");
    let body = match Limited::new(req.into_body(), MAX_BODY).collect().await {
        Ok(b) => b.to_bytes().to_vec(),
        Err(_) => return Ok(plain(413, t!("sync-dav-server-too-large"))),
    };
    let request = Request {
        method,
        path,
        depth,
        if_match,
        if_none_match,
        body,
        query,
        host,
        content_type,
        content_disposition,
        destination,
        overwrite,
        if_header,
        lock_token,
        timeout,
        accept,
        prefer,
        brief,
        schedule_reply,
        if_schedule_tag_match,
    };
    let answered = tokio::task::spawn_blocking(move || {
        let repo = gate.open(&user, &password)?;
        Some(handle(&*repo, &request))
    })
    .await;
    Ok(match answered {
        Ok(Some(r)) => reply(r),
        Ok(None) => {
            tokio::time::sleep(REFUSED_WAIT).await;
            let mut r = plain(401, t!("sync-dav-server-wrong-password"));
            r.headers_mut().insert(
                "WWW-Authenticate",
                hyper::header::HeaderValue::from_static(
                    "Basic realm=\"Picacho\", charset=\"UTF-8\"",
                ),
            );
            r
        }
        Err(_) => plain(500, t!("sync-dav-server-not-answered")),
    })
}
