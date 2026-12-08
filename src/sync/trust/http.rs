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
use super::{Active, Tls, TlsError, Upgrade, cert, current, normalize_host, note_rejection};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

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
    let base = crate::sync::proxy::http_client_for(route.clone())
        // Each connection's certificate, version and cipher suite, for the
        // layer's checks and notes.
        .tls_info(true);
    let active = source.get();
    // With a client certificate, the connector verifying servers as usual
    // is the certificate's own (the same roots, and its identity).
    let (usual, usual_generation) = match tls.client() {
        Some(client) => match client.verified(&active) {
            Ok(connector) => (connector, active.generation),
            // Never quietly without it: every connection fails instead.
            Err(e) => return refusing(base, e.to_string()),
        },
        None => (tls.base().clone(), tls.generation()),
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
                                route,
                            })),
                            refusal: None,
                            notes: noted.then_some(Notes { client_certificate }),
                        })
                }
                // Never quietly without it: every connection fails instead.
                Err(e) => refusing(base, e.to_string()),
            };
        }
        // Without one, nothing is sent before the layer's check.
        if let Ok(lenient) = super::unverified() {
            return base
                .use_preconfigured_tls(lenient)
                .connector_layer(TrustLayer {
                    verifier: Some(Arc::new(Verifier {
                        usual,
                        generation: usual_generation,
                        source,
                        in_handshake: false,
                        route,
                    })),
                    refusal: None,
                    notes: noted.then_some(Notes { client_certificate }),
                });
        }
    }
    base.use_preconfigured_tls(usual)
        .connector_layer(TrustLayer {
            verifier: None,
            refusal: None,
            notes: noted.then_some(Notes { client_certificate }),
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
            let shown = tokio::task::spawn_blocking(move || {
                verifier.usual_certificate(&blocking_host, port)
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
    /// it as usual. Blocks.
    fn usual_certificate(&self, host: &str, port: u16) -> Result<[u8; 32], BoxError> {
        let wire = match crate::sync::imap::tcp_for(
            &self.route,
            crate::sync::proxy::Service::Web,
            host,
            port,
        ) {
            Ok(wire) => wire,
            // No tunnel of Picacho's own (an HTTPS proxy): through the web
            // client's, which takes every kind.
            Err(e) => {
                return self
                    .usual_certificate_over_web(host, port)
                    .map_err(|_| BoxError::from(format!("{e:#}")));
            }
        };
        let name = host.trim_matches(['[', ']']);
        let secured = self.usual.connect(name, wire).map_err(|e| {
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
        let client = crate::sync::proxy::http_client_for(self.route.clone())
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
fn destination<R: std::fmt::Debug>(request: &R) -> Option<(String, String, u16)> {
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
fn chain_text(error: &(dyn std::error::Error + 'static)) -> String {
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
}

impl<S> tower_layer::Layer<S> for TrustLayer {
    type Service = TrustService<S>;
    fn layer(&self, inner: S) -> Self::Service {
        TrustService {
            inner,
            verifier: self.verifier.clone(),
            refusal: self.refusal.clone(),
            notes: self.notes,
        }
    }
}

#[derive(Clone)]
struct TrustService<S> {
    inner: S,
    verifier: Option<Arc<Verifier>>,
    refusal: Option<Arc<str>>,
    notes: Option<Notes>,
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
    S: tower_service::Service<R, Error = BoxError>,
    S::Future: Send + 'static,
    S::Response: hyper_util::client::legacy::connect::Connection + Send + 'static,
    R: std::fmt::Debug,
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
        let connecting = self.inner.call(request);
        let verifier = self.verifier.clone();
        let notes = self.notes;
        let started = Instant::now();
        Box::pin(async move {
            let conn = match connecting.await {
                Ok(conn) => conn,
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
            let checked = match (&verifier, &target) {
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
                                .check(host.clone(), *port, found)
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
