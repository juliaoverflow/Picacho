//! `picacho-push-relay`: serves the relay (configured by its environment,
//! see relay/README.md), or `picacho-push-relay generate-seal-key` prints a
//! new key for RELAY_SEAL_KEY (or, `generate-secret`, a secret for
//! GMAIL_PUSH_SECRET).
use base64::Engine as _;
use bytes::Bytes;
use http_body_util::Full;
use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use picacho_push_relay::apns::{Apns, Credentials};
use picacho_push_relay::config::Config;
use picacho_push_relay::deliver::Outlets;
use picacho_push_relay::fcm::{Fcm, ServiceAccount};
use picacho_push_relay::gmail::Gmail;
use picacho_push_relay::mcs;
use picacho_push_relay::proton::Proton;
use picacho_push_relay::server::{ProtonSettings, Relay, Settings, TutaSettings};
use picacho_push_relay::webpush_out::WebPushOut;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;

/// How long a client may take to finish the TLS handshake, to send a
/// request's headers, and for the relay to answer one.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const HEADER_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long connections get to finish once the relay is told to stop.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(20);

fn load_roots(extra: Option<&std::path::Path>) -> Result<rustls::RootCertStore, String> {
    let mut roots = rustls::RootCertStore::empty();
    let found = rustls_native_certs::load_native_certs();
    for cert in found.certs {
        let _ = roots.add(cert);
    }
    if let Some(path) = extra {
        use rustls::pki_types::pem::PemObject;
        for cert in rustls::pki_types::CertificateDer::pem_file_iter(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
        {
            roots
                .add(cert.map_err(|e| format!("{}: {e}", path.display()))?)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    if roots.is_empty() {
        return Err("no trusted roots to check certificates with (install ca-certificates or set RELAY_CA_FILE)".into());
    }
    Ok(roots)
}

fn tls_acceptor(
    cert: &std::path::Path,
    key: &std::path::Path,
) -> Result<tokio_rustls::TlsAcceptor, String> {
    use rustls::pki_types::pem::PemObject;
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    let chain = CertificateDer::pem_file_iter(cert)
        .and_then(|certs| certs.collect::<Result<Vec<_>, _>>())
        .map_err(|e| format!("{}: {e}", cert.display()))?;
    let key = PrivateKeyDer::from_pem_file(key).map_err(|e| format!("{}: {e}", key.display()))?;
    let provider = Arc::new(picacho_push_relay::tls_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(|e| format!("the TLS certificate and key don't go together: {e}"))?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(tokio_rustls::TlsAcceptor::from(Arc::new(config)))
}

fn random_bytes() -> Result<[u8; 32], String> {
    let mut key = [0u8; 32];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut key))
        .map_err(|e| format!("couldn't read random bytes: {e}"))?;
    Ok(key)
}

fn generate_seal_key() -> Result<String, String> {
    Ok(base64::engine::general_purpose::STANDARD.encode(random_bytes()?))
}

fn generate_secret() -> Result<String, String> {
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(random_bytes()?))
}

/// How often Gmail's registrations are written out, when they changed.
const SAVE_EVERY: Duration = Duration::from_secs(10);

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The HTTP/2 connection preface (RFC 9113 §3.4).
const H2_PREFACE: &[u8] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

struct Builders {
    http1: hyper_util::server::conn::auto::Builder<TokioExecutor>,
    http2: hyper_util::server::conn::auto::Builder<TokioExecutor>,
}

fn builder() -> hyper_util::server::conn::auto::Builder<TokioExecutor> {
    let mut builder = hyper_util::server::conn::auto::Builder::new(TokioExecutor::new());
    builder
        .http1()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_TIMEOUT)
        .max_buf_size(64 * 1024);
    builder
        .http2()
        .timer(TokioTimer::new())
        .max_concurrent_streams(64)
        .max_header_list_size(16 * 1024)
        .keep_alive_interval(Duration::from_secs(60))
        .keep_alive_timeout(Duration::from_secs(20));
    builder
}

/// Whether a connection that began with `start` speaks HTTP/2
/// (`Some(true)`) or HTTP/1 (`Some(false)`); `None` while it can't be told.
fn protocol_of(start: &[u8]) -> Option<bool> {
    let n = start.len().min(H2_PREFACE.len());
    if start[..n] != H2_PREFACE[..n] {
        Some(false)
    } else if n == H2_PREFACE.len() {
        Some(true)
    } else {
        None
    }
}

/// Reads the first bytes of a connection, as many as tell its protocol,
/// within HEADER_TIMEOUT. `None` if it sent too little in time or closed.
async fn sniff<T: tokio::io::AsyncRead + Unpin>(stream: &mut T) -> Option<(bool, Vec<u8>)> {
    use tokio::io::AsyncReadExt as _;
    let read = async {
        let mut start = Vec::with_capacity(H2_PREFACE.len());
        loop {
            let mut buf = [0u8; 24];
            let want = H2_PREFACE.len() - start.len();
            let n = stream.read(&mut buf[..want]).await.ok()?;
            if n == 0 {
                return None;
            }
            start.extend_from_slice(&buf[..n]);
            if let Some(h2) = protocol_of(&start) {
                return Some((h2, start));
            }
        }
    };
    tokio::time::timeout(HEADER_TIMEOUT, read)
        .await
        .ok()
        .flatten()
}

async fn serve_sniffed<T, S>(
    mut stream: T,
    builders: &Builders,
    service: S,
    watcher: hyper_util::server::graceful::Watcher,
) where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
    S: hyper::service::Service<
            hyper::Request<hyper::body::Incoming>,
            Response = hyper::Response<Full<Bytes>>,
            Error = Infallible,
        > + Send
        + 'static,
    S::Future: Send + 'static,
{
    let Some((h2, start)) = sniff(&mut stream).await else {
        return;
    };
    let builder = if h2 { &builders.http2 } else { &builders.http1 };
    let connection = builder
        .serve_connection(TokioIo::new(Prefixed::new(stream, start)), service)
        .into_owned();
    let _ = watcher.watch(connection).await;
}

/// A stream whose first bytes, already read, are read again first.
struct Prefixed<T> {
    start: Vec<u8>,
    at: usize,
    inner: T,
}

impl<T> Prefixed<T> {
    fn new(inner: T, start: Vec<u8>) -> Self {
        Self {
            start,
            at: 0,
            inner,
        }
    }
}

impl<T: tokio::io::AsyncRead + Unpin> tokio::io::AsyncRead for Prefixed<T> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        if self.at < self.start.len() {
            let n = (self.start.len() - self.at).min(buf.remaining());
            let at = self.at;
            buf.put_slice(&self.start[at..at + n]);
            self.at += n;
            if self.at == self.start.len() {
                self.start = Vec::new();
                self.at = 0;
            }
            return std::task::Poll::Ready(Ok(()));
        }
        std::pin::Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<T: tokio::io::AsyncWrite + Unpin> tokio::io::AsyncWrite for Prefixed<T> {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        std::pin::Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_write_vectored(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        bufs: &[std::io::IoSlice<'_>],
    ) -> std::task::Poll<std::io::Result<usize>> {
        std::pin::Pin::new(&mut self.inner).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// The ways the relay delivers, as configured.
fn outlets(config: &Config) -> Result<Outlets, String> {
    let roots = load_roots(config.ca.as_deref())?;
    let read = |path: &std::path::Path| {
        std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let apns = match &config.apns {
        Some(a) => {
            let pem = read(&a.key)?;
            let credentials = Credentials::from_pem(&pem, &a.key_id, &a.team_id)?;
            Some(Apns::new(credentials, roots.clone())?)
        }
        None => None,
    };
    let webpush = match &config.webpush {
        Some(w) => {
            let pem = w.vapid_key.as_deref().map(read).transpose()?;
            let key = WebPushOut::key_from(pem.as_deref(), &config.seal_key)?;
            Some(WebPushOut::new(key, w.subject.clone(), roots.clone())?)
        }
        None => None,
    };
    let fcm = match &config.fcm {
        Some(f) => {
            let account =
                ServiceAccount::from_json(&read(&f.service_account)?, f.project.as_deref())?;
            Some(Fcm::new(account, roots)?)
        }
        None => None,
    };
    Ok(Outlets { apns, webpush, fcm })
}

async fn serve(config: Config) -> Result<(), String> {
    let outlets = outlets(&config)?;
    let ways: Vec<&str> = [
        outlets.apns.as_ref().map(|_| "APNs"),
        outlets.webpush.as_ref().map(|_| "Web Push"),
        outlets.fcm.as_ref().map(|_| "FCM"),
    ]
    .into_iter()
    .flatten()
    .collect();
    let gmail = config
        .gmail
        .as_ref()
        .map(|g| {
            Gmail::new(
                g.topic.clone(),
                g.secret.clone(),
                &config.seal_key,
                &config.old_seal_keys,
                config.state_dir.clone(),
            )
        })
        .transpose()?;
    let proton = match (config.proton, &config.state_dir) {
        (Some(most), Some(dir)) => Some(ProtonSettings {
            state_dir: dir.clone(),
            most,
            tls: Proton::<Outlets>::connector(load_roots(config.ca.as_deref())?)?,
            address: (mcs::HOST.to_owned(), mcs::PORT),
        }),
        _ => None,
    };
    let tuta = match (&config.tuta, &config.state_dir) {
        (Some(t), Some(dir)) => Some(TutaSettings {
            state_dir: dir.clone(),
            most: t.most,
            client: picacho_push_relay::deliver::https_client(load_roots(config.ca.as_deref())?)?,
            origin: t.origin.clone(),
        }),
        _ => None,
    };
    let tls = config
        .tls
        .as_ref()
        .map(|(cert, key)| tls_acceptor(cert, key))
        .transpose()?;
    let relay = Arc::new(Relay::try_new(
        Settings {
            origin: config.origin.clone(),
            topics: config.topics.clone(),
            seal_key: config.seal_key,
            old_seal_keys: config.old_seal_keys.clone(),
            trust_proxy: config.trust_proxy,
            trusted_proxies: config.trusted_proxies.clone(),
            allow_sandbox: config.allow_sandbox,
            register_limit: config.register_limit,
            push_limit: config.push_limit,
            device_push_limit: config.device_push_limit,
            sender_limit: config.sender_limit,
            gmail,
            proton,
            tuta,
        },
        outlets,
    )?);
    let gmail = relay.gmail();
    let proton = relay.proton();
    let tuta = relay.tuta();
    if gmail.is_some() || proton.is_some() || tuta.is_some() {
        let (gmail, proton, tuta) = (gmail.clone(), proton.clone(), tuta.clone());
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(SAVE_EVERY).await;
                // Written and synced to disk on the blocking pool, not on
                // a worker serving requests.
                let (gmail, proton, tuta) = (gmail.clone(), proton.clone(), tuta.clone());
                let saved = tokio::task::spawn_blocking(move || {
                    if let Some(gmail) = &gmail
                        && let Err(e) = gmail.save(now_unix())
                    {
                        eprintln!("relay: couldn't keep Gmail's registrations: {e}");
                    }
                    if let Some(proton) = &proton
                        && let Err(e) = proton.save(now_unix())
                    {
                        eprintln!("relay: couldn't keep Proton's registrations: {e}");
                    }
                    if let Some(tuta) = &tuta
                        && let Err(e) = tuta.save(now_unix())
                    {
                        eprintln!("relay: couldn't keep Tuta's registrations: {e}");
                    }
                })
                .await;
                if let Err(e) = saved {
                    eprintln!("relay: saving registrations failed: {e}");
                }
            }
        });
    }
    let listener = TcpListener::bind(config.listen)
        .await
        .map_err(|e| format!("couldn't listen on {}: {e}", config.listen))?;
    eprintln!(
        "relay: serving {} on {}{}, delivering through {}{}",
        config.origin,
        config.listen,
        if tls.is_some() { " (TLS)" } else { "" },
        ways.join(", "),
        taking(
            gmail.is_some(),
            proton.as_ref().map(|p| p.len()),
            tuta.as_ref().map(|t| t.len())
        )
    );
    let connections = Arc::new(tokio::sync::Semaphore::new(config.max_connections));
    let graceful = hyper_util::server::graceful::GracefulShutdown::new();
    // One builder per protocol: hyper's own detection (auto::Builder
    // without a version) waits for the HTTP/2 preface with no time limit,
    // so a client that sends nothing would hold its connection slot for
    // ever. The protocol is picked here instead, from TLS's ALPN or from
    // the first bytes read within HEADER_TIMEOUT.
    let builders = Arc::new(Builders {
        http1: builder().http1_only(),
        http2: builder().http2_only(),
    });
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .map_err(|e| e.to_string())?;
    loop {
        let (stream, peer) = tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("relay: accept failed: {e}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
            },
            _ = tokio::signal::ctrl_c() => break,
            _ = terminate.recv() => break,
        };
        let Ok(permit) = connections.clone().try_acquire_owned() else {
            // Full: the connection is closed at once rather than queued.
            drop(stream);
            continue;
        };
        let _ = stream.set_nodelay(true);
        let relay = relay.clone();
        let service = service_fn(move |request| {
            let relay = relay.clone();
            async move {
                let response =
                    match tokio::time::timeout(REQUEST_TIMEOUT, relay.handle(request, peer.ip()))
                        .await
                    {
                        Ok(r) => r,
                        Err(_) => {
                            let mut r =
                                hyper::Response::new(Full::new(Bytes::from_static(b"timed out\n")));
                            *r.status_mut() = hyper::StatusCode::SERVICE_UNAVAILABLE;
                            r
                        }
                    };
                Ok::<_, Infallible>(response)
            }
        });
        let builders = builders.clone();
        let watcher = graceful.watcher();
        let tls = tls.clone();
        tokio::spawn(async move {
            let _permit = permit;
            match tls {
                Some(acceptor) => {
                    let Ok(Ok(stream)) =
                        tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(stream)).await
                    else {
                        return;
                    };
                    let alpn = stream.get_ref().1.alpn_protocol().map(<[u8]>::to_vec);
                    let builder = match alpn.as_deref() {
                        Some(b"h2") => &builders.http2,
                        Some(b"http/1.1") => &builders.http1,
                        // No ALPN: told apart by what the client sends.
                        _ => return serve_sniffed(stream, &builders, service, watcher).await,
                    };
                    let connection = builder
                        .serve_connection(TokioIo::new(Prefixed::new(stream, Vec::new())), service)
                        .into_owned();
                    let _ = watcher.watch(connection).await;
                }
                None => serve_sniffed(stream, &builders, service, watcher).await,
            }
        });
    }
    eprintln!("relay: stopping");
    if let Some(gmail) = &gmail
        && let Err(e) = gmail.save(now_unix())
    {
        eprintln!("relay: couldn't keep Gmail's registrations: {e}");
    }
    if let Some(proton) = &proton
        && let Err(e) = proton.save(now_unix())
    {
        eprintln!("relay: couldn't keep Proton's registrations: {e}");
    }
    if let Some(tuta) = &tuta
        && let Err(e) = tuta.save(now_unix())
    {
        eprintln!("relay: couldn't keep Tuta's registrations: {e}");
    }
    tokio::select! {
        _ = graceful.shutdown() => {}
        _ = tokio::time::sleep(SHUTDOWN_GRACE) => eprintln!("relay: connections cut off"),
    }
    Ok(())
}

/// What the relay takes besides Web Push and Graph, for its start-up line.
fn taking(gmail: bool, proton: Option<usize>, tuta: Option<usize>) -> String {
    let mut parts = Vec::new();
    if gmail {
        parts.push("Gmail's".to_owned());
    }
    if let Some(n) = proton {
        parts.push(format!("Proton's ({n} devices)"));
    }
    if let Some(n) = tuta {
        parts.push(format!("Tuta's ({n} accounts)"));
    }
    if parts.is_empty() {
        return String::new();
    }
    format!("; taking {} pushes", parts.join(", "))
}

fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("generate-seal-key") => match generate_seal_key() {
            Ok(key) => {
                println!("{key}");
                return std::process::ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("{e}");
                return std::process::ExitCode::FAILURE;
            }
        },
        Some("generate-secret") => match generate_secret() {
            Ok(secret) => {
                println!("{secret}");
                return std::process::ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("{e}");
                return std::process::ExitCode::FAILURE;
            }
        },
        Some("-h" | "--help") => {
            println!(
                "usage: picacho-push-relay [generate-seal-key | generate-secret]\nConfigured by its environment; see relay/README.md."
            );
            return std::process::ExitCode::SUCCESS;
        }
        Some(other) => {
            eprintln!("unknown argument {other:?}; see --help");
            return std::process::ExitCode::from(2);
        }
        None => {}
    }
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("relay: {e}");
            return std::process::ExitCode::from(2);
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("relay: {e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    match runtime.block_on(serve(config)) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("relay: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    #[test]
    fn protocols_are_told_apart() {
        assert_eq!(protocol_of(b"GET / HTTP/1.1\r\n"), Some(false));
        assert_eq!(protocol_of(b"POST"), Some(false));
        assert_eq!(protocol_of(b"P"), None);
        assert_eq!(protocol_of(b"PRI * HTTP/2"), None);
        assert_eq!(protocol_of(H2_PREFACE), Some(true));
    }

    #[tokio::test(start_paused = true)]
    async fn silent_clients_are_dropped() {
        let (mut client, mut server) = tokio::io::duplex(64);
        client.write_all(b"P").await.unwrap();
        // Paused time: the timeout passes at once once nothing else can run.
        assert!(sniff(&mut server).await.is_none());
        drop(client);
    }

    #[tokio::test]
    async fn sniffed_bytes_are_read_again() {
        let (mut client, mut server) = tokio::io::duplex(64);
        client.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
        let (h2, start) = sniff(&mut server).await.unwrap();
        assert!(!h2);
        let mut prefixed = Prefixed::new(server, start);
        let mut buf = [0u8; 16];
        prefixed.read_exact(&mut buf).await.unwrap();
        assert_eq!(&buf, b"GET / HTTP/1.1\r\n");
    }
}
