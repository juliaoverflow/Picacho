//! Exceptions for web clients (CalDAV, CardDAV, JMAP, Exchange, WebDAV
//! storage, feeds, time zones).
//!
//! reqwest verifies certificates in its TLS connector, which can't take
//! one server's certificate on its own terms. So while there are
//! exceptions, a client for the account's servers (`http_client`) is
//! built with a connector that doesn't verify, and a connector layer
//! checks every new connection before reqwest sends anything on it:
//!
//! - to a server with an exception, its certificate must be that one;
//! - to any other, its certificate must be one that verifies as usual:
//!   a connection made with the usual TLS settings (system roots and the
//!   authorities trusted) must show the same certificate. A server proves
//!   it holds a certificate's key in each handshake, and only a
//!   certificate that verifies can make the second one succeed. That is
//!   remembered for an hour, so only the first connection to a server
//!   costs a second handshake.
//!
//! A client presenting a client certificate is never lenient: the
//! certificate would go to whatever server answered, before any check.
//! Its connector verifies as usual with the exceptions' certificates as
//! further roots (`ClientCert::verified_with_exceptions`), in the one
//! handshake, and the layer then checks an exception's server showed
//! exactly its certificate.
//!
//! Without exceptions, clients keep the usual connector; the layer then
//! only notes certificate problems for Settings.
//!
//! The layer makes each connection through `ech::connect`, which hides the
//! server's name where its records say how; the second handshake is then
//! made the same way (`Attempt`), so it doesn't show what the first hid.
use super::ech::Attempt;
use super::{Active, Tls, TlsError, Upgrade, cert, current, normalize_host, note_rejection};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;
use web_time::Instant;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// How long a certificate shown to verify is taken as verifying.
const VERIFIED_FOR: Duration = Duration::from_secs(60 * 60);
/// The most servers remembered so.
const MAX_VERIFIED: usize = 1024;
/// How many second handshakes may show another certificate before the
/// first is refused: a service behind several servers (a CDN) may show
/// another of its certificates to each connection.
const VERIFY_TRIES: usize = 3;

/// A web client's builder for the account's own servers, through the
/// proxy, with `tls` and the exceptions Settings has; presenting `tls`'s
/// client certificate to servers that ask for one.
pub(crate) fn http_client(tls: impl Into<Tls>) -> reqwest::blocking::ClientBuilder {
    build(tls.into(), Source::Global, true, true)
}

/// A web client's builder for servers others name (key lookups, uploads
/// to where a service said): `tls` as it is, exceptions not applied, and
/// no client certificate (it names its holder, to whoever asks).
pub(crate) fn http_client_public(tls: impl Into<Tls>) -> reqwest::blocking::ClientBuilder {
    build(tls.into().public(), Source::Global, false, false)
}

/// `http_client_public`, for a provider's own mail API (Gmail's, Microsoft
/// Graph's): its connections noted for Settings → Developer → Sync Diagnostics, as an
/// account's own servers' are.
pub(crate) fn http_client_provider(tls: impl Into<Tls>) -> reqwest::blocking::ClientBuilder {
    build(tls.into().public(), Source::Global, false, true)
}

/// A client's builder. `noted`: its connections' handshakes are noted for
/// Settings → Developer → Sync Diagnostics (`health`): those to the accounts' servers only,
/// not to every server anyone names (a sender's logo host, a feed), which
/// would crowd them out and list who mailed whom.
fn build(
    tls: Tls,
    source: Source,
    exceptions: bool,
    noted: bool,
) -> reqwest::blocking::ClientBuilder {
    let route = tls.route();
    let client_certificate = tls.presents();
    let base = crate::sync::proxy::bare_http_client_for(route.clone())
        // Each connection's certificate, version and cipher suite, for the
        // layer's checks and notes.
        .tls_info(true);
    let active = source.get();
    // With a client certificate, the connector verifying servers as usual
    // is the certificate's own (the same roots, and its identity).
    let (usual, usual_generation) = match tls.client() {
        Some(client) => match client.verified_web(&active) {
            Ok(connector) => (connector, active.generation),
            // Never quietly without it: every connection fails instead.
            Err(e) => return refusing(base, e.to_string()),
        },
        None => (tls.web().clone(), tls.generation()),
    };
    if exceptions && active.has_exceptions() {
        // With a client certificate: verified within the handshake, the
        // exceptions' certificates as roots, before it is presented.
        if let Some(client) = tls.client() {
            return match client.verified_with_exceptions(&active) {
                Ok(connector) => {
                    base.use_preconfigured_tls(connector)
                        .connector_layer(TrustLayer {
                            verifier: Some(Arc::new(Verifier {
                                usual,
                                generation: usual_generation,
                                source,
                                in_handshake: true,
                                route: route.clone(),
                            })),
                            refusal: None,
                            notes: noted.then_some(Notes { client_certificate }),
                            dane: exceptions,
                            route,
                        })
                }
                // Never quietly without it: every connection fails instead.
                Err(e) => refusing(base, e.to_string()),
            };
        }
        // Without one, nothing is sent before the layer's check.
        if let Ok(lenient) = super::unverified_web() {
            return base
                .use_preconfigured_tls(lenient)
                .connector_layer(TrustLayer {
                    verifier: Some(Arc::new(Verifier {
                        usual,
                        generation: usual_generation,
                        source,
                        in_handshake: false,
                        route: route.clone(),
                    })),
                    refusal: None,
                    notes: noted.then_some(Notes { client_certificate }),
                    dane: exceptions,
                    route,
                });
        }
    }
    base.use_preconfigured_tls(usual)
        .connector_layer(TrustLayer {
            verifier: None,
            refusal: None,
            notes: noted.then_some(Notes { client_certificate }),
            dane: exceptions,
            route,
        })
}

/// A client whose every connection fails with `error`.
fn refusing(
    base: reqwest::blocking::ClientBuilder,
    error: String,
) -> reqwest::blocking::ClientBuilder {
    base.connector_layer(TrustLayer {
        verifier: None,
        refusal: Some(Arc::from(error)),
        notes: None,
        dane: false,
        route: crate::sync::proxy::Route::default(),
    })
}

/// Redirects followed on the same server (host and port) only, at most
/// `most` of them, and never from https to plain http: for a client
/// presenting a client certificate (or sending a password), which another
/// server must not get, nor anyone on the way.
pub(crate) fn same_server_redirects(most: usize) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        let same = attempt.previous().first().is_some_and(|first| {
            first.host_str() == attempt.url().host_str()
                && first.port_or_known_default() == attempt.url().port_or_known_default()
                && (first.scheme() == attempt.url().scheme() || attempt.url().scheme() == "https")
        });
        if same && attempt.previous().len() <= most {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Redirects to any server, at most `most` of them, but never from https
/// to plain http: what was asked for privately isn't then sent in the
/// clear.
pub(crate) fn secure_redirects(most: usize) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        let downgrade = attempt.url().scheme() != "https"
            && attempt
                .previous()
                .iter()
                .any(|previous| previous.scheme() == "https");
        if !downgrade && attempt.previous().len() <= most {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Where the settings come from: the process's, or (tests) fixed ones.
#[derive(Clone)]
enum Source {
    Global,
    #[cfg(test)]
    Fixed(Arc<Active>),
}
impl Source {
    fn get(&self) -> Arc<Active> {
        match self {
            Self::Global => current(),
            #[cfg(test)]
            Self::Fixed(active) => active.clone(),
        }
    }
}

struct Verifier {
    /// The usual TLS settings, for verifying servers without exceptions.
    usual: native_tls::TlsConnector,
    /// The settings' generation `usual` was made in (the authorities it
    /// trusts): what it verified is remembered, and looked for, under it,
    /// never a later one's, whose authorities may be fewer.
    generation: u64,
    source: Source,
    /// The connection was verified in its handshake (the client
    /// certificate's connector): only exceptions' fingerprints are left
    /// to check, with no second handshake.
    in_handshake: bool,
    /// The client's route: the second handshake goes the same way.
    route: crate::sync::proxy::Route,
}

/// Servers whose certificate was lately shown to verify: by settings'
/// generation (the authorities trusted then) and server, the fingerprint
/// and when.
type Verified = HashMap<(u64, String, u16), ([u8; 32], Instant)>;
static VERIFIED: Mutex<Option<Verified>> = Mutex::new(None);

fn verified_lately(generation: u64, host: &str, port: u16, found: &[u8; 32]) -> bool {
    let kept = VERIFIED.lock().unwrap_or_else(|e| e.into_inner());
    kept.as_ref()
        .and_then(|map| map.get(&(generation, host.to_owned(), port)))
        .is_some_and(|(fp, at)| fp == found && at.elapsed() < VERIFIED_FOR)
}

fn remember_verified(generation: u64, host: &str, port: u16, found: [u8; 32]) {
    let mut kept = VERIFIED.lock().unwrap_or_else(|e| e.into_inner());
    let map = kept.get_or_insert_with(HashMap::new);
    if map.len() >= MAX_VERIFIED {
        map.retain(|(g, ..), (_, at)| *g == generation && at.elapsed() < VERIFIED_FOR);
        // Still full: the oldest goes, not every other server's.
        if map.len() >= MAX_VERIFIED
            && let Some(oldest) = map
                .iter()
                .min_by_key(|(_, (_, at))| *at)
                .map(|(k, _)| k.clone())
        {
            map.remove(&oldest);
        }
    }
    map.insert((generation, host.to_owned(), port), (found, Instant::now()));
}

impl Verifier {
    /// Whether a connection to `host`:`port` that showed `found` may be used.
    async fn check(
        self: Arc<Self>,
        host: String,
        port: u16,
        found: [u8; 32],
        hidden: Option<Arc<Attempt>>,
    ) -> Result<(), BoxError> {
        let active = self.source.get();
        let normalized = normalize_host(&host);
        if let Some(pin) = active.pin(&normalized, port) {
            if pin == found {
                return Ok(());
            }
            let error = TlsError::Mismatch {
                host: normalized.clone(),
                port,
                found: cert::colon_hex(&found),
            };
            note_rejection(&normalized, port, Upgrade::None, &error.to_string());
            return Err(error.into());
        }
        if self.in_handshake {
            // Verified as usual in the handshake, unless only by an
            // exception's certificate standing as a root for a server it
            // wasn't accepted for.
            if active.excepted_elsewhere(&found, &normalized, port) {
                return Err(BoxError::from(TlsError::Handshake {
                    error: t!("trust-certificate-changed", host = normalized.as_str()).to_owned(),
                    certificate: true,
                }));
            }
            return Ok(());
        }
        if verified_lately(self.generation, &normalized, port, &found) {
            return Ok(());
        }
        for _ in 0..VERIFY_TRIES {
            let verifier = self.clone();
            let blocking_host = host.clone();
            let hidden = hidden.clone();
            let shown = tokio::task::spawn_blocking(move || {
                verifier.usual_certificate(&blocking_host, port, hidden)
            })
            .await
            .map_err(|e| BoxError::from(e.to_string()))??;
            if shown == found {
                remember_verified(self.generation, &normalized, port, found);
                return Ok(());
            }
        }
        // The server showed another certificate each time: one of the
        // connections wasn't to the real server (or it has so many
        // certificates that none came round again).
        Err(BoxError::from(t!(
            "trust-certificate-changed",
            host = normalized.as_str()
        )))
    }

    /// The certificate `host`:`port` shows to a connection that verifies
    /// it as usual; made as the one checked where that hid the server's name
    /// (`hidden`). Blocks.
    #[allow(clippy::disallowed_methods, reason = "trust::connect's own handshake")]
    fn usual_certificate(
        &self,
        host: &str,
        port: u16,
        hidden: Option<Arc<Attempt>>,
    ) -> Result<[u8; 32], BoxError> {
        let name = host.trim_matches(['[', ']']);
        if let Some(hidden) = hidden {
            let stream = hidden.open(port).map_err(|e| e.to_string())?;
            return self.shown(
                name,
                port,
                hidden.scope(|| self.usual.connect(name, stream)),
            );
        }
        match crate::sync::imap::tcp_for(&self.route, crate::sync::proxy::Service::Web, host, port)
        {
            Ok(wire) => self.shown(name, port, self.usual.connect(name, wire)),
            // No tunnel of Picacho's own (an HTTPS proxy): through the web
            // client's, which takes every kind.
            Err(e) => self
                .usual_certificate_over_web(host, port)
                .map_err(|_| BoxError::from(format!("{e:#}"))),
        }
    }

    /// The certificate a verifying handshake with `name` showed.
    fn shown<T>(
        &self,
        name: &str,
        port: u16,
        secured: Result<native_tls::TlsStream<T>, native_tls::HandshakeError<T>>,
    ) -> Result<[u8; 32], BoxError>
    where
        T: std::io::Read + std::io::Write + std::fmt::Debug + 'static,
    {
        let secured = secured.map_err(|e| {
            let error = e.to_string();
            let certificate = super::about_certificate(&error);
            if certificate {
                note_rejection(&normalize_host(name), port, Upgrade::None, &error);
            }
            BoxError::from(TlsError::Handshake { error, certificate })
        })?;
        let der = secured
            .peer_certificate()
            .ok()
            .flatten()
            .and_then(|c| c.to_der().ok())
            .ok_or_else(|| BoxError::from(TlsError::NoCertificate))?;
        Ok(cert::sha256(&der))
    }
}

impl Verifier {
    /// `usual_certificate`, over a web client with the usual settings and
    /// the proxy settings web clients follow: a `HEAD /` whose answer
    /// doesn't matter, only the certificate of the connection it took.
    fn usual_certificate_over_web(&self, host: &str, port: u16) -> Result<[u8; 32], BoxError> {
        let client = crate::sync::proxy::bare_http_client_for(self.route.clone())
            .use_preconfigured_tls(self.usual.clone())
            .tls_info(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(20))
            .build()?;
        let name = host.trim_matches(['[', ']']);
        let url = if name.contains(':') {
            format!("https://[{name}]:{port}/")
        } else {
            format!("https://{name}:{port}/")
        };
        let response = client.head(url).send()?;
        let der = response
            .extensions()
            .get::<reqwest::tls::TlsInfo>()
            .and_then(|info| info.peer_certificate())
            .ok_or_else(|| BoxError::from(TlsError::NoCertificate))?;
        Ok(cert::sha256(der))
    }
}

/// Where a connection request goes: scheme, host and port. reqwest's
/// request type is sealed; its debug form is the destination's URI.
pub(super) fn destination<R: std::fmt::Debug>(request: &R) -> Option<(String, String, u16)> {
    let text = format!("{request:?}");
    let start = text.find('(')? + 1;
    let end = text.rfind(')')?;
    let uri: http::Uri = text.get(start..end)?.parse().ok()?;
    let scheme = uri.scheme_str()?.to_ascii_lowercase();
    let host = uri.host()?.trim_matches(['[', ']']).to_owned();
    let port = uri
        .port_u16()
        .unwrap_or(if scheme == "https" { 443 } else { 80 });
    Some((scheme, host, port))
}

/// The text of `error` and what caused it.
pub(super) fn chain_text(error: &(dyn std::error::Error + 'static)) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    let mut depth = 0;
    while let Some(e) = source {
        text.push_str(": ");
        text.push_str(&e.to_string());
        source = e.source();
        depth += 1;
        if depth > 8 {
            break;
        }
    }
    text
}

/// How a client's connections are noted for Settings → Developer → Sync Diagnostics.
#[derive(Clone, Copy)]
struct Notes {
    /// The client presents a client certificate.
    client_certificate: bool,
}

#[derive(Clone)]
struct TrustLayer {
    verifier: Option<Arc<Verifier>>,
    /// Why no connection may be made at all (a client certificate whose
    /// connector couldn't be built): each fails with it.
    refusal: Option<Arc<str>>,
    /// Its connections' handshakes are noted (`health`); `None`: they
    /// aren't.
    notes: Option<Notes>,
    /// Its connections are held to their servers' DANE records (the
    /// account's own servers, not those others name).
    dane: bool,
    /// The client's route, for what is looked up for its connections.
    route: crate::sync::proxy::Route,
}

impl<S> tower_layer::Layer<S> for TrustLayer {
    type Service = TrustService<S>;
    fn layer(&self, inner: S) -> Self::Service {
        TrustService {
            inner,
            verifier: self.verifier.clone(),
            refusal: self.refusal.clone(),
            notes: self.notes,
            dane: self.dane,
            route: self.route.clone(),
        }
    }
}

#[derive(Clone)]
struct TrustService<S> {
    inner: S,
    verifier: Option<Arc<Verifier>>,
    refusal: Option<Arc<str>>,
    notes: Option<Notes>,
    dane: bool,
    route: crate::sync::proxy::Route,
}

/// What `host`:`port`'s DANE records ask of a web connection, looked up
/// off the client's runtime (the lookup blocks), by `route`.
async fn dane_policy(
    route: crate::sync::proxy::Route,
    host: &str,
    port: u16,
) -> crate::sync::dane::Policy {
    let host = normalize_host(host);
    tokio::task::spawn_blocking(move || {
        let _route = route.enter();
        crate::sync::dane::policy(&host, port)
    })
    .await
    .unwrap_or(crate::sync::dane::Policy::Usual)
}

/// The certificates `host`:`port` shows a connection made for them (its
/// own first), for the authorities a web connection's DANE records name;
/// empty where none can be made (an HTTPS proxy, which only reqwest
/// tunnels through). Nothing is sent on it. `hidden` as in
/// `Verifier::usual_certificate`. Blocks.
#[allow(clippy::disallowed_methods, reason = "trust::connect's own handshake")]
fn shown_chain(
    route: &crate::sync::proxy::Route,
    host: &str,
    port: u16,
    hidden: Option<Arc<Attempt>>,
) -> Vec<Vec<u8>> {
    let Ok(lenient) = super::unverified() else {
        return Vec::new();
    };
    let name = host.trim_matches(['[', ']']);
    if let Some(hidden) = hidden {
        return hidden
            .open(port)
            .ok()
            .and_then(|stream| hidden.scope(|| lenient.connect(name, stream)).ok())
            .map(|secured| super::peer_chain(&secured))
            .unwrap_or_default();
    }
    let Ok(wire) = crate::sync::imap::tcp_for(route, crate::sync::proxy::Service::Web, host, port)
    else {
        return Vec::new();
    };
    match lenient.connect(name, wire) {
        Ok(secured) => super::peer_chain(&secured),
        Err(_) => Vec::new(),
    }
}

/// Whether `chain` matches the DANE records `policy` names (`Usual`:
/// none to match), `pkix` saying whether it verified as usual.
fn dane_matches(policy: &crate::sync::dane::Policy, chain: &[Vec<u8>], pkix: bool) -> bool {
    match policy {
        crate::sync::dane::Policy::Usual => true,
        crate::sync::dane::Policy::Bogus => false,
        crate::sync::dane::Policy::Match { answer, names } => {
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            matches!(
                crate::sync::dane::verdict(answer, chain, pkix, &names),
                crate::sync::dane::Verdict::Matched { .. }
            )
        }
    }
}

/// A TLS version as `health` names it.
fn version_name(version: reqwest::tls::Version) -> Option<&'static str> {
    use reqwest::tls::Version;
    if version == Version::TLS_1_3 {
        Some("TLS 1.3")
    } else if version == Version::TLS_1_2 {
        Some("TLS 1.2")
    } else if version == Version::TLS_1_1 {
        Some("TLS 1.1")
    } else if version == Version::TLS_1_0 {
        Some("TLS 1.0")
    } else {
        None
    }
}

impl<S, R> tower_service::Service<R> for TrustService<S>
where
    S: tower_service::Service<R, Error = BoxError> + Clone + Send + 'static,
    S::Future: Send + 'static,
    S::Response: hyper_util::client::legacy::connect::Connection + Send + 'static,
    R: Clone + std::fmt::Debug + Send + Sync + 'static,
{
    type Response = S::Response;
    type Error = BoxError;
    type Future = Pin<Box<dyn Future<Output = Result<S::Response, BoxError>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), BoxError>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: R) -> Self::Future {
        if let Some(refusal) = &self.refusal {
            let error = BoxError::from(TlsError::Handshake {
                error: refusal.to_string(),
                certificate: false,
            });
            return Box::pin(async move { Err(error) });
        }
        let target = destination(&request);
        // The one polled ready makes the connection; a clone waits its turn.
        let ready = self.inner.clone();
        let inner = std::mem::replace(&mut self.inner, ready);
        let verifier = self.verifier.clone();
        let notes = self.notes;
        let (dane, route) = (self.dane, self.route.clone());
        let started = Instant::now();
        Box::pin(async move {
            // With exceptions the connector verifies nothing, or takes their
            // certificates too: only the usual one's word counts for ECH.
            let authority = verifier.as_ref().map(|v| &v.usual);
            let connecting = super::ech::connect(inner, request, &route, authority);
            let (conn, hidden) = match connecting.await {
                Ok(made) => made,
                Err(e) => {
                    if let Some((_, host, port)) = &target {
                        let text = chain_text(&*e);
                        if super::about_certificate(&text) {
                            note_rejection(&normalize_host(host), *port, Upgrade::None, &text);
                            if notes.is_some() {
                                crate::sync::health::note_handshake_failed(
                                    host,
                                    *port,
                                    Upgrade::None,
                                    &text,
                                    started,
                                );
                            }
                        }
                    }
                    return Err(e);
                }
            };
            let https = target
                .as_ref()
                .is_some_and(|(scheme, ..)| scheme == "https");
            let info = if https {
                let mut extras = http::Extensions::new();
                hyper_util::client::legacy::connect::Connection::connected(&conn)
                    .get_extras(&mut extras);
                extras.remove::<reqwest::tls::TlsInfo>()
            } else {
                None
            };
            // The server's DANE records, where they count: its chain must
            // match one before anything is sent (RFC 6698 §4.1).
            let policy = match &target {
                Some((_, host, port)) if https && dane => {
                    dane_policy(route.clone(), host, *port).await
                }
                _ => crate::sync::dane::Policy::Usual,
            };
            let mut chain: Vec<Vec<u8>> = info
                .as_ref()
                .and_then(|info| info.peer_certificate())
                .map(<[u8]>::to_vec)
                .into_iter()
                .collect();
            // reqwest gives the server's own certificate alone; where an
            // authority's record needs the chain to it, the certificates
            // the server shows another connection go after it. Their
            // signatures are checked up to the record's authority from
            // this connection's certificate, so wherever they came from,
            // only a chain that really leads there matches.
            if let (crate::sync::dane::Policy::Match { answer, .. }, Some((_, host, port))) =
                (&policy, &target)
                && answer.names_authority()
                && !chain.is_empty()
                && !dane_matches(&policy, &chain, true)
            {
                let (route, host, port) = (route.clone(), host.clone(), *port);
                let hidden = hidden.clone();
                let shown =
                    tokio::task::spawn_blocking(move || shown_chain(&route, &host, port, hidden))
                        .await
                        .unwrap_or_default();
                chain.extend(shown.into_iter().skip(1));
            }
            // DANE-EE and DANE-TA authenticate the server on their own
            // (RFC 7671 §5), on a connection whose handshake took whatever
            // it showed and that no exception decides: no second handshake.
            let dane_alone = match (&verifier, &target, &policy) {
                (
                    Some(v),
                    Some((_, host, port)),
                    crate::sync::dane::Policy::Match { answer, .. },
                ) => {
                    !v.in_handshake
                        && answer.authenticates()
                        && v.source.get().pin(&normalize_host(host), *port).is_none()
                        && dane_matches(&policy, &chain, false)
                }
                _ => false,
            };
            // Records nothing shown matches, however it verifies (or
            // bogus ones): refused without the usual check's second
            // handshake.
            let dane_refused = !matches!(policy, crate::sync::dane::Policy::Usual)
                && !dane_alone
                && !dane_matches(&policy, &chain, true);
            let checked = match (&verifier, &target) {
                _ if dane_alone => Ok(false),
                _ if dane_refused => Ok(false),
                (None, _) => Ok(false),
                // Unchecked connections are never handed on.
                (Some(_), None) => Err(BoxError::from(t!("trust-unknown-destination"))),
                (Some(_), Some(_)) if !https => Ok(false),
                (Some(verifier), Some((_, host, port))) => {
                    match info
                        .as_ref()
                        .and_then(|info| info.peer_certificate())
                        .map(cert::sha256)
                    {
                        None => Err(BoxError::from(TlsError::NoCertificate)),
                        Some(found) => {
                            let settings = verifier.source.get();
                            verifier
                                .clone()
                                .check(host.clone(), *port, found, hidden.clone())
                                .await
                                .map(|()| {
                                    // An exception let it through where the
                                    // server has one (it showed exactly its
                                    // certificate, or the check failed).
                                    settings.pin(&normalize_host(host), *port).is_some()
                                })
                        }
                    }
                }
            };
            // Verified as usual (or by an exception, `true`): then the
            // records must match too; bogus ones refuse every connection.
            let checked = match (checked, &target) {
                (Ok(exception), Some((_, host, port)))
                    if dane_refused
                        || (!dane_alone && !dane_matches(&policy, &chain, !exception)) =>
                {
                    let bogus = matches!(policy, crate::sync::dane::Policy::Bogus);
                    let normalized = normalize_host(host);
                    crate::sync::dane::forget(&normalized, *port);
                    Err(BoxError::from(TlsError::Dane {
                        host: normalized,
                        port: *port,
                        bogus,
                    }))
                }
                (checked, _) => checked,
            };
            if let (Some(notes), true, Some((_, host, port))) = (notes, https, &target) {
                match &checked {
                    Ok(exception) => {
                        crate::sync::health::note_handshake_parts(crate::sync::health::Seen {
                            host,
                            port: *port,
                            upgrade: Upgrade::None,
                            der: info
                                .as_ref()
                                .and_then(|i| i.peer_certificate())
                                .map(<[u8]>::to_vec),
                            version: info
                                .as_ref()
                                .and_then(|i| i.version())
                                .and_then(version_name)
                                .map(str::to_owned),
                            cipher: info.as_ref().and_then(|i| i.cipher()).map(str::to_owned),
                            exception: *exception,
                            client_certificate: notes.client_certificate,
                            pinned: false,
                            millis: Some(crate::sync::health::elapsed_millis(started)),
                        })
                    }
                    Err(e) => crate::sync::health::note_handshake_failed(
                        host,
                        *port,
                        Upgrade::None,
                        &e.to_string(),
                        started,
                    ),
                }
            }
            checked.map(|_| conn)
        })
    }
}

#[cfg(test)]
pub(super) fn chain_text_for_tests(error: &reqwest::Error) -> String {
    chain_text(error)
}

#[cfg(test)]
pub(super) fn client_with(
    tls: impl Into<Tls>,
    active: Arc<Active>,
) -> reqwest::blocking::ClientBuilder {
    build(tls.into(), Source::Fixed(active), true, true)
}

#[cfg(test)]
mod http_tests {
    use super::*;

    #[test]
    fn destinations_are_read_from_requests() {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct Unnameable(http::Uri);
        let uri: http::Uri = "https://dav.example.com:8443/x".parse().unwrap();
        assert_eq!(
            destination(&Unnameable(uri)),
            Some(("https".into(), "dav.example.com".into(), 8443))
        );
        let uri: http::Uri = "https://[::1]/".parse().unwrap();
        assert_eq!(
            destination(&Unnameable(uri)),
            Some(("https".into(), "::1".into(), 443))
        );
        assert_eq!(destination(&"no uri here"), None);
    }

    #[test]
    fn verified_servers_are_remembered_per_generation() {
        let fp = [7u8; 32];
        assert!(!verified_lately(u64::MAX - 1, "a.test", 443, &fp));
        remember_verified(u64::MAX - 1, "a.test", 443, fp);
        assert!(verified_lately(u64::MAX - 1, "a.test", 443, &fp));
        assert!(!verified_lately(u64::MAX - 1, "a.test", 443, &[8; 32]));
        assert!(!verified_lately(u64::MAX - 2, "a.test", 443, &fp));
    }
}
