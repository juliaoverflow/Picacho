//! Name servers for tests, on this computer: plain (UDP), over TLS, HTTPS
//! and QUIC, with certificates from an authority only tests trust.
use super::*;
use crate::sync::trust::tests::{Made, make};
use hickory_resolver::proto::{
    op::{Message, MessageType, ResponseCode},
    rr::{Name, RData, Record, RecordType},
};
use quinn::rustls::{self, pki_types::PrivatePkcs8KeyDer};
use std::sync::Mutex;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

/// The address the encrypted servers give every name.
pub(super) const FOUND: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 7));
pub(super) const HERE: IpAddr = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);

pub(super) fn authority() -> &'static Made {
    static CA: OnceLock<Made> = OnceLock::new();
    CA.get_or_init(|| make("DNS Test Root", &[], true, None, -1, 365))
}

/// A server's certificate for `names`, from `authority`.
pub(super) fn leaf(names: &[&str]) -> Made {
    make("resolver", names, false, Some(authority()), -1, 30)
}

/// What `build`'s resolvers trust in tests: the computer's authorities (for
/// the ignored tests with real services) and `authority`.
pub(super) fn trusting() -> rustls::ClientConfig {
    static CONFIG: OnceLock<rustls::ClientConfig> = OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let mut roots = rustls::RootCertStore::empty();
            roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
            roots.add(authority().der().into()).unwrap();
            let provider = Arc::new(hickory_resolver::net::tls::default_provider());
            rustls::ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_root_certificates(roots)
                .with_no_client_auth()
        })
        .clone()
}

pub(super) fn name(name: &str) -> Name {
    Name::from_ascii(name).unwrap()
}

/// `query`'s answer with `answers` in it.
pub(super) fn reply(query: &Message, code: ResponseCode, answers: Vec<Record>) -> Message {
    let mut reply = query.clone();
    reply.metadata.message_type = MessageType::Response;
    reply.metadata.response_code = code;
    reply.edns = None;
    reply.answers = answers;
    reply
}

/// A resolver's answer to anything: `FOUND` for a name, a name server for
/// the root, nothing else.
pub(super) fn resolved(query: &Message) -> Message {
    let asked = &query.queries[0];
    let data = match asked.query_type() {
        RecordType::A => Some(RData::A("192.0.2.7".parse().unwrap())),
        RecordType::NS => Some(RData::NS(hickory_resolver::proto::rr::rdata::NS(name(
            "a.root-servers.net.",
        )))),
        _ => None,
    };
    let answers = data
        .map(|data| Record::from_rdata(asked.name().clone(), 60, data))
        .into_iter()
        .collect();
    reply(query, ResponseCode::NoError, answers)
}

pub(super) type Asked = Arc<Mutex<Vec<(String, RecordType)>>>;

/// A plain name server over UDP: its configuration, and what it's asked.
/// `None` from `answer` is silence.
pub(super) fn plain(
    answer: impl Fn(&Message) -> Option<Message> + Send + 'static,
) -> (NameServerConfig, Asked) {
    plain_at(HERE, answer).unwrap()
}

/// `plain` at `ip`, where this computer has it.
pub(super) fn plain_at(
    ip: IpAddr,
    answer: impl Fn(&Message) -> Option<Message> + Send + 'static,
) -> io::Result<(NameServerConfig, Asked)> {
    let socket = std::net::UdpSocket::bind((ip, 0))?;
    let mut connection = ConnectionConfig::udp();
    connection.port = socket.local_addr().unwrap().port();
    let asked = Asked::default();
    let heard = asked.clone();
    crate::sys::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok((n, from)) = socket.recv_from(&mut buf) {
            let query = Message::from_vec(&buf[..n]).unwrap();
            let question = &query.queries[0];
            heard
                .lock()
                .unwrap()
                .push((question.name().to_ascii(), question.query_type()));
            if let Some(reply) = answer(&query) {
                let _ = socket.send_to(&reply.to_vec().unwrap(), from);
            }
        }
    });
    let server = NameServerConfig::new(ip, true, vec![connection]);
    Ok((server, asked))
}

pub(super) fn on_runtime<T>(run: impl Future<Output = T>) -> T {
    crate::sync::shared_runtime().unwrap().block_on(run)
}

fn identity(cert: &Made) -> native_tls::Identity {
    native_tls::Identity::from_pkcs8(&cert.pem(), &cert.key.private_key_to_pem_pkcs8().unwrap())
        .unwrap()
}

/// A DNS over TLS server answering with `resolved`. Its port.
pub(super) fn tls(cert: &Made) -> u16 {
    let acceptor = native_tls::TlsAcceptor::new(identity(cert)).unwrap();
    let acceptor = tokio_native_tls::TlsAcceptor::from(acceptor);
    let listener = on_runtime(tokio::net::TcpListener::bind((HERE, 0))).unwrap();
    let port = listener.local_addr().unwrap().port();
    crate::sync::shared_runtime().unwrap().spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                let mut tls = acceptor.accept(tcp).await.ok()?;
                loop {
                    let mut query = vec![0; tls.read_u16().await.ok()?.into()];
                    tls.read_exact(&mut query).await.ok()?;
                    let reply = resolved(&Message::from_vec(&query).unwrap());
                    let reply = reply.to_vec().unwrap();
                    let framed = [&(reply.len() as u16).to_be_bytes()[..], &reply].concat();
                    tls.write_all(&framed).await.ok()?;
                }
                #[allow(unreachable_code)]
                Some(())
            });
        }
    });
    port
}

/// Each request's URI authority and path.
pub(super) type Requests = Arc<Mutex<Vec<(String, String)>>>;

/// A DNS over HTTPS server answering with `resolved`: its port, and what
/// it's asked for.
pub(super) fn https(cert: &Made) -> (u16, Requests) {
    use http_body_util::{BodyExt as _, Full};
    use hyper_util::rt::{TokioExecutor, TokioIo};
    let mut acceptor = native_tls::TlsAcceptor::builder(identity(cert));
    acceptor.accept_alpn(&["h2"]);
    let acceptor = tokio_native_tls::TlsAcceptor::from(acceptor.build().unwrap());
    let listener = on_runtime(tokio::net::TcpListener::bind((HERE, 0))).unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Requests::default();
    let seen = requests.clone();
    crate::sync::shared_runtime().unwrap().spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let (acceptor, seen) = (acceptor.clone(), seen.clone());
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let service = hyper::service::service_fn(
                    move |request: http::Request<hyper::body::Incoming>| {
                        let seen = seen.clone();
                        async move {
                            let uri = request.uri().clone();
                            seen.lock().unwrap().push((
                                uri.authority().unwrap().to_string(),
                                uri.path_and_query().unwrap().to_string(),
                            ));
                            let body = request.into_body().collect().await?.to_bytes();
                            let reply = resolved(&Message::from_vec(&body).unwrap());
                            let reply = Full::new(bytes::Bytes::from(reply.to_vec().unwrap()));
                            let mut response = http::Response::new(reply);
                            response.headers_mut().insert(
                                http::header::CONTENT_TYPE,
                                http::HeaderValue::from_static("application/dns-message"),
                            );
                            Ok::<_, hyper::Error>(response)
                        }
                    },
                );
                let _ = hyper::server::conn::http2::Builder::new(TokioExecutor::new())
                    .serve_connection(TokioIo::new(tls), service)
                    .await;
            });
        }
    });
    (port, requests)
}

/// A query as a DNS over QUIC server got it.
#[derive(Clone, Debug)]
pub(super) struct Heard {
    /// The connection it came on, counted from 0.
    pub(super) connection: usize,
    /// The QUIC stream's number.
    pub(super) stream: u64,
    /// All the stream had before its FIN, the length first.
    pub(super) bytes: Vec<u8>,
}

/// A DNS over QUIC server (quinn's).
pub(super) struct Quic {
    pub(super) port: u16,
    pub(super) heard: Arc<Mutex<Vec<Heard>>>,
    /// The names clients asked for in TLS (SNI), one a connection.
    pub(super) shown: Arc<Mutex<Vec<Option<String>>>>,
    endpoint: quinn::Endpoint,
}

impl Quic {
    pub(super) fn stop(&self) {
        self.endpoint.close(0u32.into(), b"");
    }
    /// Waits until every connection is over.
    pub(super) fn wait_idle(&self) {
        let waited = web_time::Instant::now();
        while self.endpoint.open_connections() > 0 {
            assert!(waited.elapsed() < Duration::from_secs(20));
            crate::sys::thread::sleep(Duration::from_millis(20));
        }
    }
    /// What `resolved` answers, framed.
    pub(super) fn new(cert: &Made) -> Self {
        Self::with(cert, b"doq", None, |query| {
            let reply = resolved(query).to_vec().unwrap();
            [&(reply.len() as u16).to_be_bytes()[..], &reply].concat()
        })
    }
    /// `answer` gives all of a stream's bytes.
    pub(super) fn with(
        cert: &Made,
        protocol: &[u8],
        idle: Option<Duration>,
        answer: impl Fn(&Message) -> Vec<u8> + Send + Sync + 'static,
    ) -> Self {
        let key = PrivatePkcs8KeyDer::from(cert.key.private_key_to_pkcs8().unwrap());
        let provider = Arc::new(hickory_resolver::net::tls::default_provider());
        let mut tls = rustls::ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().into()], key.into())
            .unwrap();
        tls.alpn_protocols = vec![protocol.to_vec()];
        let crypto = quinn::crypto::rustls::QuicServerConfig::try_from(tls).unwrap();
        let mut config = quinn::ServerConfig::with_crypto(Arc::new(crypto));
        let mut transport = quinn::TransportConfig::default();
        transport.max_idle_timeout(idle.map(|idle| idle.try_into().unwrap()));
        config.transport_config(Arc::new(transport));
        let runtime = crate::sync::shared_runtime().unwrap();
        let _entered = runtime.enter();
        let endpoint = quinn::Endpoint::server(config, (HERE, 0).into()).unwrap();
        let server = Self {
            port: endpoint.local_addr().unwrap().port(),
            heard: Arc::default(),
            shown: Arc::default(),
            endpoint: endpoint.clone(),
        };
        let (heard, shown) = (server.heard.clone(), server.shown.clone());
        let answer = Arc::new(answer);
        runtime.spawn(async move {
            let mut count = 0;
            while let Some(incoming) = endpoint.accept().await {
                let Ok(connection) = incoming.await else {
                    continue;
                };
                let number = count;
                count += 1;
                let shake = connection.handshake_data().unwrap();
                let shake = shake.downcast::<quinn::crypto::rustls::HandshakeData>();
                shown.lock().unwrap().push(shake.unwrap().server_name);
                let (heard, answer) = (heard.clone(), answer.clone());
                tokio::spawn(async move {
                    while let Ok((mut send, mut receive)) = connection.accept_bi().await {
                        // Ends with the client's FIN.
                        let Ok(bytes) = receive.read_to_end(70_000).await else {
                            continue;
                        };
                        let query = Message::from_vec(&bytes[2..]).unwrap();
                        heard.lock().unwrap().push(Heard {
                            connection: number,
                            stream: receive.id().index() * 4,
                            bytes,
                        });
                        let _ = send.write_all(&answer(&query)).await;
                        let _ = send.finish();
                    }
                });
            }
        });
        server
    }
}
