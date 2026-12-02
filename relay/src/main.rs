//! `picacho-push-relay`: serves the relay (configured by its environment,
//! see relay/README.md), or `picacho-push-relay generate-seal-key` prints a
//! new key for RELAY_SEAL_KEY.
use base64::Engine as _;
use bytes::Bytes;
use http_body_util::Full;
use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use picacho_push_relay::apns::{Apns, Credentials};
use picacho_push_relay::config::Config;
use picacho_push_relay::server::{Relay, Settings};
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
        return Err("no trusted roots to check APNs' certificate with (install ca-certificates or set APNS_CA_FILE)".into());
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
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .map_err(|e| format!("the TLS certificate and key don't go together: {e}"))?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(tokio_rustls::TlsAcceptor::from(Arc::new(config)))
}

fn generate_seal_key() -> Result<String, String> {
    let mut key = [0u8; 32];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut key))
        .map_err(|e| format!("couldn't read random bytes: {e}"))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(key))
}

async fn serve(config: Config) -> Result<(), String> {
    let pem = std::fs::read_to_string(&config.apns_key)
        .map_err(|e| format!("{}: {e}", config.apns_key.display()))?;
    let credentials = Credentials::from_pem(&pem, &config.apns_key_id, &config.apns_team_id)?;
    drop(pem);
    let apns = Apns::new(credentials, load_roots(config.apns_ca.as_deref())?)?;
    let tls = config
        .tls
        .as_ref()
        .map(|(cert, key)| tls_acceptor(cert, key))
        .transpose()?;
    let relay = Arc::new(Relay::new(
        Settings {
            origin: config.origin.clone(),
            topics: config.topics.clone(),
            seal_key: config.seal_key,
            old_seal_keys: config.old_seal_keys.clone(),
            trust_proxy: config.trust_proxy,
            register_limit: config.register_limit,
            push_limit: config.push_limit,
        },
        apns,
    ));
    let listener = TcpListener::bind(config.listen)
        .await
        .map_err(|e| format!("couldn't listen on {}: {e}", config.listen))?;
    eprintln!(
        "relay: serving {} on {}{}",
        config.origin,
        config.listen,
        if tls.is_some() { " (TLS)" } else { "" }
    );
    let connections = Arc::new(tokio::sync::Semaphore::new(config.max_connections));
    let graceful = hyper_util::server::graceful::GracefulShutdown::new();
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
    let builder = Arc::new(builder);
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
        let builder = builder.clone();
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
                    let connection = builder
                        .serve_connection(TokioIo::new(stream), service)
                        .into_owned();
                    let _ = watcher.watch(connection).await;
                }
                None => {
                    let connection = builder
                        .serve_connection(TokioIo::new(stream), service)
                        .into_owned();
                    let _ = watcher.watch(connection).await;
                }
            }
        });
    }
    eprintln!("relay: stopping");
    tokio::select! {
        _ = graceful.shutdown() => {}
        _ = tokio::time::sleep(SHUTDOWN_GRACE) => eprintln!("relay: connections cut off"),
    }
    Ok(())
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
        Some("-h" | "--help") => {
            println!(
                "usage: picacho-push-relay [generate-seal-key]\nConfigured by its environment; see relay/README.md."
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
