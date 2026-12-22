//! Encrypted ClientHello for web connections (RFC 9849), with the
//! configurations HTTPS records give (RFC 9848, `dns::svcb`): the network in
//! between sees the public name of whoever fronts the server, not the
//! server's.
//!
//! A web client's connector is wrapped (`client`, or `http`'s own layer for
//! the accounts' servers), and `connect` plans each https connection before
//! reqwest makes it: the ways its records give, tried in turn, each with a
//! transport connection of its own. The plan reaches the client's resolver
//! (`planned`) and its TLS connector (`hello`, set on every connector this
//! module's parent builds) through a task-local, since reqwest gives the one
//! only a name and the other only a name and a stream.
//!
//! What a refusal leads to is RFC 9849 §6.1.6's:
//!
//! - The server must first authenticate itself for the public name, by the
//!   system's authorities and those trusted here. A server's exception
//!   doesn't count, nor does a connector that doesn't verify: where the
//!   client's is either, `authority` makes the connection again to ask.
//! - With new configurations, one more connection offers those.
//! - With none, ECH is off, and one more connection goes without it. That
//!   shows the name, and nothing is remembered for the next connection.
//! - Anything else (a certificate that doesn't verify, a reset, a timeout,
//!   the new configurations refused) is an error. Another endpoint may still be tried, never one that would
//!   show the name (§8.1.1).
//!
//! Connections through a proxy aren't planned: the proxy is told the name,
//! and RFC 9460 §3.2 has clients leave the records alone there. TLS
//! libraries without ECH (Windows', Apple's, OpenSSL before 4.0) connect as
//! they would have.
use super::{TlsError, http::destination};
use crate::sync::{dns::svcb::Way, proxy};
use native_tls::{EchRejection, EncryptedHello};
use std::collections::VecDeque;
use std::future::poll_fn;
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// How long one way may take while there is another to try.
const WAY_TIMEOUT: Duration = Duration::from_secs(10);
/// How long `authority`'s connection may take.
const PATIENCE: proxy::Patience = proxy::Patience {
    total: Duration::from_secs(12),
    each: Duration::from_secs(5),
};
const IO_TIMEOUT: Duration = Duration::from_secs(10);

/// One connection as planned.
#[derive(Debug)]
pub(crate) struct Attempt {
    /// The server's name, as connectors and resolvers are given it.
    host: String,
    /// Where it goes (port 0: the address's own); empty for wherever the
    /// client's resolver says.
    addresses: Vec<SocketAddr>,
    hello: EncryptedHello,
    /// Made with a refusal's configurations: another refusal's aren't taken.
    retry: bool,
    /// The TLS handshake began.
    began: AtomicBool,
}

tokio::task_local! {
    static ATTEMPT: Arc<Attempt>;
}

fn bare(host: &str) -> String {
    host.trim_matches(['[', ']'])
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

/// What a connection to `domain` says of ECH: for the TLS connectors.
pub(super) fn hello(domain: &str) -> EncryptedHello {
    ATTEMPT
        .try_with(|attempt| {
            if attempt.host != bare(domain) {
                return EncryptedHello::Off;
            }
            attempt.began.store(true, Ordering::Release);
            attempt.hello.clone()
        })
        .unwrap_or_default()
}

/// Where the connection being made is to go, if `name` is its server's; for
/// web clients' resolvers, asked before they leave the connection's task.
pub(crate) fn planned(name: &str) -> Option<Vec<SocketAddr>> {
    ATTEMPT
        .try_with(|attempt| {
            (attempt.host == bare(name) && !attempt.addresses.is_empty())
                .then(|| attempt.addresses.clone())
        })
        .ok()
        .flatten()
}

impl Attempt {
    fn new(host: &str, addresses: Vec<SocketAddr>, hello: EncryptedHello) -> Self {
        Self {
            host: bare(host),
            addresses,
            hello,
            retry: false,
            began: AtomicBool::new(false),
        }
    }
    fn encrypted(&self) -> bool {
        matches!(self.hello, EncryptedHello::Configs(_))
    }
    /// The same connection, to be made again.
    fn again(&self) -> Self {
        Self {
            retry: self.retry,
            ..Self::new(&self.host, self.addresses.clone(), self.hello.clone())
        }
    }
    /// Runs `connect` as this connection's.
    pub(super) fn scope<T>(self: &Arc<Self>, connect: impl FnOnce() -> T) -> T {
        ATTEMPT.sync_scope(self.clone(), connect)
    }
    /// A transport connection to where this one goes. Blocks.
    pub(super) fn open(&self, port: u16) -> Result<TcpStream, proxy::ConnectError> {
        let mut addresses = self.addresses.clone();
        for address in &mut addresses {
            address.set_port(port);
        }
        let stream = proxy::connect_to(&self.host, addresses, PATIENCE)?;
        let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
        Ok(stream)
    }
    /// The refusal behind this connection's failure, asked of the server
    /// again with `authority` where the client's own connector can't vouch
    /// for it. Blocks.
    #[allow(clippy::disallowed_methods, reason = "trust::connect's own handshake")]
    fn confirm(&self, port: u16, authority: &native_tls::TlsConnector) -> Option<EchRejection> {
        let again = Arc::new(self.again());
        let stream = again.open(port).ok()?;
        let refused = again
            .scope(|| authority.connect(&self.host, stream))
            .err()?;
        match refused {
            native_tls::HandshakeError::Failure(e) => e.ech_rejection(),
            native_tls::HandshakeError::WouldBlock(_) => None,
        }
    }
}

/// What an authenticated server said when it refused ECH.
#[derive(Debug, PartialEq, Eq)]
enum Said {
    /// To use these configurations.
    Retry(Vec<u8>),
    /// Nothing usable: ECH is off there.
    Off,
}

impl Said {
    /// `None` for `retry_configs` that can't be read: that's a broken
    /// handshake (RFC 9849 §6.1.6), not a server that turned ECH off, so the
    /// name stays hidden.
    fn of(retry_configs: Option<&[u8]>) -> Option<Self> {
        match retry_configs {
            None => Some(Self::Off),
            Some(list) if !native_tls::ech_well_formed(list) => None,
            Some(list) if native_tls::ech_usable(list) => Some(Self::Retry(list.to_vec())),
            Some(_) => Some(Self::Off),
        }
    }
}

/// A step still to take.
#[derive(Debug)]
enum Step {
    /// Its addresses aren't looked up yet.
    Way(Way),
    Connect(Attempt),
}

/// The connections to try for one server, in turn.
struct Plan {
    host: String,
    steps: VecDeque<Step>,
}

impl Plan {
    fn new(host: &str, ways: Vec<Way>) -> Self {
        Self {
            host: host.to_owned(),
            steps: ways.into_iter().map(Step::Way).collect(),
        }
    }
    /// The next connection to make; `None` when nothing is left. Blocks.
    fn next(&mut self) -> Option<Result<Attempt, std::io::Error>> {
        Some(match self.steps.pop_front()? {
            Step::Connect(attempt) => Ok(attempt),
            Step::Way(way) => {
                let addresses = match way.addresses() {
                    Ok(addresses) => addresses,
                    // The client's resolver looks for itself, and says why.
                    Err(_) if way.ech.is_none() => Vec::new(),
                    Err(e) => return Some(Err(e)),
                };
                let hello = match way.ech {
                    Some(list) if native_tls::ech_usable(&list) => EncryptedHello::Configs(list),
                    _ => EncryptedHello::Grease,
                };
                Ok(Attempt::new(&self.host, addresses, hello))
            }
        })
    }
    /// Takes `attempt`'s failure into account, `said` being what an
    /// authenticated refusal said.
    fn failed(&mut self, attempt: &Attempt, said: Option<Said>) {
        if !attempt.encrypted() || !attempt.began.load(Ordering::Acquire) {
            return;
        }
        // A server that refuses the configurations it just gave is
        // misconfigured (§6.1.6), whatever it says this time.
        match said.filter(|_| !attempt.retry) {
            Some(Said::Off) => {
                self.steps.clear();
                let hello = EncryptedHello::Off;
                self.steps.push_back(Step::Connect(Attempt::new(
                    &attempt.host,
                    attempt.addresses.clone(),
                    hello,
                )));
            }
            said => {
                // From here on, only endpoints that hide the name.
                self.steps.retain(|step| match step {
                    Step::Way(way) => way.ech.as_deref().is_some_and(native_tls::ech_usable),
                    Step::Connect(attempt) => attempt.encrypted(),
                });
                if let Some(Said::Retry(list)) = said {
                    self.steps.push_front(Step::Connect(Attempt {
                        retry: true,
                        ..Attempt::new(
                            &attempt.host,
                            attempt.addresses.clone(),
                            EncryptedHello::Configs(list),
                        )
                    }));
                }
            }
        }
    }
}

/// Whether a connection to `host`:`port` by `route` is planned here.
fn plans(route: &proxy::Route, host: &str, port: u16) -> bool {
    let host = host.trim_matches(['[', ']']);
    native_tls::ech_supported()
        && host.parse::<IpAddr>().is_err()
        && url::Url::parse(&format!("https://{host}:{port}/"))
            .is_ok_and(|url| !proxy::intercepts_for(route, &url))
}

async fn blocking<T: Send + 'static>(
    route: &proxy::Route,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, BoxError> {
    let route = route.clone();
    tokio::task::spawn_blocking(move || {
        let _route = route.enter();
        work()
    })
    .await
    .map_err(|e| BoxError::from(e.to_string()))
}

/// The error that ends a connection whose server refused ECH, or failed
/// while it was offered: `error` itself, unless it only says ECH is needed.
fn ended(host: &str, error: BoxError) -> BoxError {
    // OpenSSL's reason text for SSL_R_ECH_REQUIRED.
    if super::http::chain_text(&*error).contains("ech required") {
        BoxError::from(TlsError::EncryptedHello {
            host: host.to_owned(),
        })
    } else {
        error
    }
}

/// Makes `request`'s connection with `inner`, planned as the module says.
/// Returns it, and how it was made where its ClientHello was encrypted, for
/// further connections to the same server not to show its name. `authority`
/// verifies servers as usual where `inner` doesn't, or not only.
pub(super) async fn connect<S, R>(
    mut inner: S,
    request: R,
    route: &proxy::Route,
    authority: Option<&native_tls::TlsConnector>,
) -> Result<(S::Response, Option<Arc<Attempt>>), BoxError>
where
    S: tower_service::Service<R, Error = BoxError>,
    R: Clone + std::fmt::Debug,
{
    let target = destination(&request)
        .filter(|(scheme, host, port)| scheme == "https" && plans(route, host, *port));
    let Some((_, host, port)) = target else {
        return Ok((inner.call(request).await?, None));
    };
    let asked = host.clone();
    let ways = blocking(route, move || crate::sync::dns::svcb::ways(&asked, port)).await??;
    let mut plan = Plan::new(&host, ways);
    let mut error: Option<BoxError> = None;
    loop {
        let (planned, next) = blocking(route, move || {
            let next = plan.next();
            (plan, next)
        })
        .await?;
        plan = planned;
        let attempt = match next {
            None => break,
            Some(Ok(attempt)) => Arc::new(attempt),
            Some(Err(e)) => {
                error.get_or_insert(e.into());
                continue;
            }
        };
        poll_fn(|cx| inner.poll_ready(cx)).await?;
        let connecting = inner.call(request.clone());
        let made = ATTEMPT.scope(attempt.clone(), async {
            if plan.steps.is_empty() {
                connecting.await
            } else {
                tokio::time::timeout(WAY_TIMEOUT, connecting)
                    .await
                    .unwrap_or_else(|_| {
                        Err(std::io::Error::from(std::io::ErrorKind::TimedOut).into())
                    })
            }
        });
        let e = match made.await {
            Ok(connection) => {
                let taken = attempt.encrypted().then_some(attempt);
                return Ok((connection, taken));
            }
            Err(e) => e,
        };
        let failure = tls_failure(&*e);
        let rejection = match (failure, authority) {
            (None, _) => None,
            (Some(e), None) => e.ech_rejection(),
            (Some(_), Some(authority)) if attempt.encrypted() => {
                let (attempt, authority) = (attempt.clone(), authority.clone());
                blocking(route, move || attempt.confirm(port, &authority)).await?
            }
            (Some(_), Some(_)) => None,
        };
        plan.failed(
            &attempt,
            rejection.as_ref().and_then(|r| Said::of(r.retry_configs())),
        );
        // What went wrong with ECH says more than an address that didn't
        // answer before.
        if error.is_none() || attempt.encrypted() && attempt.began.load(Ordering::Acquire) {
            error = Some(e);
        }
    }
    Err(ended(
        &host,
        error.unwrap_or_else(|| t!("sync-dns-not-found").into()),
    ))
}

/// The TLS library's error in `error`'s chain.
fn tls_failure<'a>(error: &'a (dyn std::error::Error + 'static)) -> Option<&'a native_tls::Error> {
    let mut next = Some(error);
    for _ in 0..8 {
        let e = next?;
        if let Some(found) = e.downcast_ref() {
            return Some(found);
        }
        next = e.source();
    }
    None
}

/// `connect` for a connection made without reqwest (a WebSocket's, a look at
/// a server's certificate): `secure` makes its TLS connection with this
/// module's parent's connectors, over the stream given it. `None` where the
/// connection isn't planned: it is then made as any other. `authority` as
/// in `connect`, asked whenever the server refuses. Blocks.
pub(crate) fn connect_blocking<T>(
    host: &str,
    port: u16,
    authority: &native_tls::TlsConnector,
    mut secure: impl FnMut(TcpStream) -> Result<T, TlsError>,
) -> Option<anyhow::Result<T>> {
    let route = proxy::Route::ambient();
    if !plans(&route, host, port) {
        return None;
    }
    let ways = match crate::sync::dns::svcb::ways(host, port) {
        Ok(ways) => ways,
        Err(e) => return Some(Err(e.into())),
    };
    // Nothing to hide: as any other, but for looking like those that do.
    if ways.iter().all(|way| way.ech.is_none()) {
        return None;
    }
    let mut plan = Plan::new(host, ways);
    let mut error: Option<anyhow::Error> = None;
    while let Some(next) = plan.next() {
        let attempt = match next {
            Ok(attempt) => Arc::new(attempt),
            Err(e) => {
                error.get_or_insert(e.into());
                continue;
            }
        };
        let e = match attempt.open(port) {
            Err(e) => e.into_anyhow(),
            Ok(stream) => match attempt.scope(|| secure(stream)) {
                Ok(made) => return Some(Ok(made)),
                Err(e) => e.into(),
            },
        };
        let began = attempt.encrypted() && attempt.began.load(Ordering::Acquire);
        let rejection = began.then(|| attempt.confirm(port, authority)).flatten();
        plan.failed(
            &attempt,
            rejection.as_ref().and_then(|r| Said::of(r.retry_configs())),
        );
        if error.is_none() || began {
            error = Some(e);
        }
    }
    let error = error.unwrap_or_else(|| anyhow::anyhow!(t!("sync-dns-not-found")));
    Some(Err(if format!("{error:#}").contains("ech required") {
        TlsError::EncryptedHello { host: bare(host) }.into()
    } else {
        error
    }))
}

/// `base` with the usual TLS settings and its connections planned, for the
/// web clients `http` doesn't build. Where the TLS library has no ECH, as it
/// would have been.
pub(crate) fn client(
    base: reqwest::blocking::ClientBuilder,
    route: proxy::Route,
) -> reqwest::blocking::ClientBuilder {
    match super::web_connector() {
        Ok(connector) if native_tls::ech_supported() => base
            .use_preconfigured_tls(connector)
            .connector_layer(PlanLayer(route)),
        _ => super::add_web_roots(base),
    }
}

#[derive(Clone)]
struct PlanLayer(proxy::Route);

impl<S> tower_layer::Layer<S> for PlanLayer {
    type Service = PlanService<S>;
    fn layer(&self, inner: S) -> Self::Service {
        PlanService {
            inner,
            route: self.0.clone(),
        }
    }
}

#[derive(Clone)]
struct PlanService<S> {
    inner: S,
    route: proxy::Route,
}

impl<S, R> tower_service::Service<R> for PlanService<S>
where
    S: tower_service::Service<R, Error = BoxError> + Clone + Send + 'static,
    S::Future: Send + 'static,
    S::Response: Send + 'static,
    R: Clone + std::fmt::Debug + Send + Sync + 'static,
{
    type Response = S::Response;
    type Error = BoxError;
    type Future = Pin<Box<dyn Future<Output = Result<S::Response, BoxError>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), BoxError>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: R) -> Self::Future {
        // The one polled ready makes the connection; a clone waits its turn.
        let ready = self.inner.clone();
        let inner = std::mem::replace(&mut self.inner, ready);
        let route = self.route.clone();
        Box::pin(async move {
            connect(inner, request, &route, None)
                .await
                .map(|(connection, _)| connection)
        })
    }
}

#[cfg(test)]
#[path = "ech_tests.rs"]
mod tests;
