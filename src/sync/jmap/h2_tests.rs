// A JMAP server speaking HTTP/2 over loopback TLS (hyper's, ALPN `h2`),
// with Extended CONNECT (RFC 8441) for its WebSocket where asked: the
// session's requests, pushes and blobs are to share its one connection.
use super::*;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper_util::rt::{TokioExecutor, TokioIo};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Default)]
struct Seen {
    /// TCP connections accepted.
    connections: usize,
    /// Each request: method, path, HTTP version.
    requests: Vec<(String, String, http::Version)>,
    /// Requests that came over the WebSocket, and WebSocketPushEnables.
    ws_requests: usize,
    push_enables: usize,
}

struct Fixture {
    port: u16,
    root: Vec<u8>,
    seen: Arc<Mutex<Seen>>,
    _runtime: tokio::runtime::Runtime,
}

/// A self-signed certificate for localhost (PEM) and its identity.
fn certificate() -> (Vec<u8>, native_tls::Identity) {
    use openssl::{asn1::Asn1Time, ec, hash::MessageDigest, nid::Nid, pkey::PKey, x509};
    let group = ec::EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let key = PKey::from_ec_key(ec::EcKey::generate(&group).unwrap()).unwrap();
    let mut name = x509::X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", "localhost").unwrap();
    let name = name.build();
    let mut b = x509::X509Builder::new().unwrap();
    b.set_version(2).unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(&name).unwrap();
    b.set_pubkey(&key).unwrap();
    b.set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::days_from_now(7).unwrap())
        .unwrap();
    let serial = openssl::bn::BigNum::from_u32(7)
        .unwrap()
        .to_asn1_integer()
        .unwrap();
    b.set_serial_number(&serial).unwrap();
    let context = b.x509v3_context(None, None);
    let san = x509::extension::SubjectAlternativeName::new()
        .dns("localhost")
        .ip("127.0.0.1")
        .build(&context)
        .unwrap();
    b.append_extension(san).unwrap();
    b.append_extension(
        x509::extension::ExtendedKeyUsage::new()
            .server_auth()
            .build()
            .unwrap(),
    )
    .unwrap();
    b.sign(&key, MessageDigest::sha256()).unwrap();
    let cert = b.build().to_pem().unwrap();
    let identity =
        native_tls::Identity::from_pkcs8(&cert, &key.private_key_to_pem_pkcs8().unwrap()).unwrap();
    (cert, identity)
}

/// Starts the server: `extended_connect` lets the WebSocket open as a
/// stream (SETTINGS_ENABLE_CONNECT_PROTOCOL).
fn start(extended_connect: bool) -> Fixture {
    let (root, identity) = certificate();
    let mut acceptor = native_tls::TlsAcceptor::builder(identity);
    acceptor.accept_alpn(&["h2"]);
    let acceptor = tokio_native_tls::TlsAcceptor::from(acceptor.build().unwrap());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Seen::default()));
    let state = seen.clone();
    runtime.spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            state.lock().unwrap().connections += 1;
            let (acceptor, state) = (acceptor.clone(), state.clone());
            tokio::spawn(async move {
                let Ok(tls) = acceptor.accept(tcp).await else {
                    return;
                };
                let mut server = hyper::server::conn::http2::Builder::new(TokioExecutor::new());
                if extended_connect {
                    server.enable_connect_protocol();
                }
                let service = hyper::service::service_fn(move |req| {
                    let state = state.clone();
                    async move { Ok::<_, std::convert::Infallible>(handle(req, port, &state).await) }
                });
                let _ = server.serve_connection(TokioIo::new(tls), service).await;
            });
        }
    });
    Fixture {
        port,
        root,
        seen,
        _runtime: runtime,
    }
}

fn session_document(port: u16) -> Value {
    let base = format!("https://localhost:{port}");
    json!({
        "capabilities": {
            CORE: { "maxConcurrentRequests": 8 },
            MAIL: {},
            WEBSOCKET: { "url": format!("wss://localhost:{port}/ws"), "supportsPush": true },
        },
        "accounts": { "u1": { "name": "qa@example.com", "accountCapabilities": { MAIL: {} } } },
        "primaryAccounts": { MAIL: "u1" },
        "username": "qa@example.com",
        "apiUrl": format!("{base}/api"),
        "downloadUrl": format!("{base}/download/{{accountId}}/{{blobId}}/{{name}}?type={{type}}"),
        "uploadUrl": format!("{base}/upload/{{accountId}}/"),
        "state": "s1",
    })
}

/// A request's reply (RFC 8620 §3.4): Core/echo answered, nothing else.
fn answer(request: &Value) -> Value {
    let responses: Vec<Value> = request["methodCalls"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|call| match call[0].as_str() {
            Some("Core/echo") => json!(["Core/echo", call[1], call[2]]),
            _ => json!(["error", { "type": "unknownMethod" }, call[2]]),
        })
        .collect();
    json!({ "methodResponses": responses, "sessionState": "s1" })
}

async fn handle(
    mut req: hyper::Request<hyper::body::Incoming>,
    port: u16,
    seen: &Arc<Mutex<Seen>>,
) -> hyper::Response<Full<Bytes>> {
    let path = req.uri().path().to_owned();
    seen.lock()
        .unwrap()
        .requests
        .push((req.method().to_string(), path.clone(), req.version()));
    let reply = |status: u16, body: Vec<u8>| {
        hyper::Response::builder()
            .status(status)
            .body(Full::new(Bytes::from(body)))
            .unwrap()
    };
    match (req.method().as_str(), path.as_str()) {
        ("GET", "/.well-known/jmap") => reply(200, session_document(port).to_string().into_bytes()),
        ("POST", "/api") => {
            let body = req.into_body().collect().await.unwrap().to_bytes();
            let request: Value = serde_json::from_slice(&body).unwrap();
            reply(200, answer(&request).to_string().into_bytes())
        }
        ("GET", p) if p.starts_with("/download/u1/B1/") => reply(200, b"blob bytes".to_vec()),
        ("CONNECT", "/ws") => {
            // RFC 8441 §4: `:protocol` websocket, and the subprotocol.
            let protocol = req.extensions().get::<hyper::ext::Protocol>().cloned();
            let jmap = req
                .headers()
                .get("sec-websocket-protocol")
                .is_some_and(|v| v == "jmap");
            if protocol.as_ref().map(|p| p.as_str()) != Some("websocket") || !jmap {
                return reply(400, Vec::new());
            }
            let upgrade = hyper::upgrade::on(&mut req);
            let seen = seen.clone();
            tokio::spawn(async move {
                if let Ok(upgraded) = upgrade.await {
                    serve_websocket(TokioIo::new(upgraded), &seen).await;
                }
            });
            hyper::Response::builder()
                .status(200)
                .header("sec-websocket-protocol", "jmap")
                .body(Full::new(Bytes::new()))
                .unwrap()
        }
        _ => reply(404, Vec::new()),
    }
}

/// The WebSocket's messages (RFC 8887): Requests answered, a push enable
/// answered by a StateChange at once.
async fn serve_websocket<S>(mut io: S, seen: &Arc<Mutex<Seen>>)
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    loop {
        let mut head = [0u8; 2];
        if io.read_exact(&mut head).await.is_err() {
            return;
        }
        let len = match head[1] & 0x7f {
            126 => io.read_u16().await.unwrap() as usize,
            127 => io.read_u64().await.unwrap() as usize,
            n => n as usize,
        };
        let mut mask = [0u8; 4];
        io.read_exact(&mut mask).await.unwrap();
        let mut payload = vec![0u8; len];
        io.read_exact(&mut payload).await.unwrap();
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
        let out = match head[0] & 0x0f {
            0x1 => {
                let message: Value = serde_json::from_slice(&payload).unwrap();
                match message["@type"].as_str() {
                    Some("Request") => {
                        seen.lock().unwrap().ws_requests += 1;
                        let mut reply = answer(&message);
                        reply["@type"] = json!("Response");
                        reply["requestId"] = message["id"].clone();
                        reply
                    }
                    Some("WebSocketPushEnable") => {
                        seen.lock().unwrap().push_enables += 1;
                        json!({ "@type": "StateChange", "changed": { "u1": { "Email": "s2" } } })
                    }
                    _ => continue,
                }
            }
            0x9 => {
                let _ = io.write_all(&[0x8A, 0]).await;
                continue;
            }
            _ => return,
        };
        let text = out.to_string();
        let mut frame = vec![0x81];
        if text.len() < 126 {
            frame.push(text.len() as u8);
        } else {
            frame.push(126);
            frame.extend_from_slice(&(text.len() as u16).to_be_bytes());
        }
        frame.extend_from_slice(text.as_bytes());
        if io.write_all(&frame).await.is_err() || io.flush().await.is_err() {
            return;
        }
    }
}

/// The client's TLS settings: the fixture's certificate as root, web
/// clients offering HTTP/2 as `trust::web_connector`'s do.
fn tls_for(f: &Fixture) -> crate::sync::trust::Tls {
    let root = native_tls::Certificate::from_pem(&f.root).unwrap();
    let base = native_tls::TlsConnector::builder()
        .add_root_certificate(root.clone())
        .build()
        .unwrap();
    let web = native_tls::TlsConnector::builder()
        .add_root_certificate(root)
        .request_alpns(crate::sync::trust::web_alpn())
        .build()
        .unwrap();
    crate::sync::trust::Tls::new(base).with_web(web)
}

fn open(f: &Fixture) -> Session {
    Session::open_at(
        &format!("https://localhost:{}/.well-known/jmap", f.port),
        "qa@example.com",
        "password",
        "",
        tls_for(f),
    )
    .unwrap()
}

/// HTTP/2 with Extended CONNECT: the session resource, eight requests at
/// once over the WebSocket, a download and a push all go over one TCP
/// connection; nothing is POSTed.
#[test]
fn requests_pushes_and_blobs_share_one_http2_connection() {
    let f = start(true);
    let s = open(&f);
    let items: Vec<usize> = (0..8).collect();
    for r in s.in_parallel(&items, |_| s.echo()) {
        r.unwrap();
    }
    assert_eq!(
        s.download("B1", "x.eml", "message/rfc822", 1024).unwrap(),
        b"blob bytes"
    );
    let stop = std::sync::atomic::AtomicBool::new(false);
    let push = Push {
        types: Vec::new(),
        close_after_state: true,
        pim: false,
    };
    let mut heard = Vec::new();
    s.listen_for(&push, &stop, &mut |h| {
        heard.push(h);
        s.echo()
    })
    .unwrap();
    assert_eq!(heard.len(), 1);
    assert!(heard[0].mail);
    let seen = f.seen.lock().unwrap();
    assert_eq!(seen.connections, 1, "{:?}", seen.requests);
    assert!(
        seen.requests
            .iter()
            .all(|(_, _, version)| *version == http::Version::HTTP_2),
        "{:?}",
        seen.requests
    );
    let methods: Vec<(&str, &str)> = seen
        .requests
        .iter()
        .map(|(m, p, _)| (m.as_str(), p.as_str()))
        .collect();
    assert!(methods.contains(&("CONNECT", "/ws")), "{methods:?}");
    assert!(!methods.contains(&("POST", "/api")), "{methods:?}");
    assert_eq!(seen.ws_requests, 9);
    assert_eq!(seen.push_enables, 1);
}

/// HTTP/2 without Extended CONNECT: the WebSocket can't be a stream, and
/// (this server speaking nothing else) not over HTTP/1.1 either; requests
/// are POSTed, still over HTTP/2.
#[test]
fn http2_without_extended_connect_posts_requests() {
    let f = start(false);
    let s = open(&f);
    s.echo().unwrap();
    s.echo().unwrap();
    let seen = f.seen.lock().unwrap();
    assert!(
        !seen.requests.iter().any(|(m, ..)| m == "CONNECT"),
        "{:?}",
        seen.requests
    );
    assert_eq!(
        seen.requests
            .iter()
            .filter(|(m, p, v)| m == "POST" && p == "/api" && *v == http::Version::HTTP_2)
            .count(),
        2
    );
    assert_eq!(seen.ws_requests, 0);
}
