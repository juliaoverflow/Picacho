//! A loopback HTTP server for the sign-in tests: each request's method,
//! path, headers and body, and what it answers, headers included.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

pub(crate) struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}
impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    pub fn form(&self) -> std::collections::HashMap<String, String> {
        url::form_urlencoded::parse(self.body.as_bytes())
            .into_owned()
            .collect()
    }
}

pub(crate) struct Reply {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}
pub(crate) fn json(status: u16, body: serde_json::Value) -> Reply {
    Reply {
        status,
        headers: Vec::new(),
        body: body.to_string(),
    }
}

/// Serves `count` requests with `respond`; the handle gives back what was
/// asked. The origin is `http://127.0.0.1:port`.
pub(crate) fn serve(
    count: usize,
    respond: impl Fn(&Request) -> Reply + Send + 'static,
) -> (String, crate::sys::thread::JoinHandle<Vec<Request>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    listener.set_nonblocking(true).unwrap();
    let handle = crate::sys::thread::spawn(move || {
        let mut seen = Vec::new();
        while seen.len() < count {
            let deadline = Instant::now() + Duration::from_secs(30);
            let mut stream = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline, "fewer requests than expected");
                        crate::sys::thread::sleep(Duration::from_millis(10));
                    }
                    Err(e) => panic!("{e}"),
                }
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap();
            let request = read(&mut stream).expect("a whole request");
            let reply = respond(&request);
            write(&mut stream, &reply);
            seen.push(request);
        }
        seen
    });
    (origin, handle)
}

/// Reads one request; `None` where the connection ends first.
fn read(stream: &mut impl Read) -> Option<Request> {
    let mut data = Vec::new();
    let mut buf = [0u8; 8192];
    let head_end = loop {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        data.extend_from_slice(&buf[..n]);
        if let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
    };
    let head = String::from_utf8_lossy(&data[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (method, path) = (
        first.next().unwrap_or_default().to_owned(),
        first.next().unwrap_or_default().to_owned(),
    );
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
        .collect();
    let length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    while data.len() < head_end + 4 + length {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        data.extend_from_slice(&buf[..n]);
    }
    Some(Request {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&data[head_end + 4..]).into_owned(),
    })
}

fn write(stream: &mut impl Write, reply: &Reply) {
    let mut extra = String::new();
    for (k, v) in &reply.headers {
        extra.push_str(&format!("{k}: {v}\r\n"));
    }
    write!(
        stream,
        "HTTP/1.1 {} X\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        reply.status,
        reply.body.len(),
        reply.body
    )
    .unwrap();
}

/// A loopback server over TLS that asks for a client certificate and takes
/// any, or none, as an authorization server with self-signed ones does.
pub(crate) struct TlsServer {
    pub origin: String,
    /// Its certificate, for clients that show none to trust.
    pub certificate: Vec<u8>,
    seen: Arc<Mutex<Vec<Seen>>>,
    stop: Arc<AtomicBool>,
}
/// A request, and the certificates its connection showed (`x5t#S256`), the
/// client's own first.
pub(crate) struct Seen {
    pub request: Request,
    pub shown: Vec<String>,
}

/// A self-signed certificate for 127.0.0.1, and its key.
fn loopback_identity() -> (
    openssl::x509::X509,
    openssl::pkey::PKey<openssl::pkey::Private>,
) {
    use openssl::{asn1::Asn1Time, hash::MessageDigest, nid::Nid, x509};
    let group = openssl::ec::EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let key = openssl::ec::EcKey::generate(&group).unwrap();
    let key = openssl::pkey::PKey::from_ec_key(key).unwrap();
    let mut name = x509::X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", &format!("loopback {}", uuid::Uuid::new_v4()))
        .unwrap();
    let name = name.build();
    let mut b = x509::X509::builder().unwrap();
    b.set_version(2).unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(&name).unwrap();
    b.set_pubkey(&key).unwrap();
    b.set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::days_from_now(1).unwrap())
        .unwrap();
    let san = x509::extension::SubjectAlternativeName::new()
        .ip("127.0.0.1")
        .build(&b.x509v3_context(None, None))
        .unwrap();
    b.append_extension(san).unwrap();
    b.sign(&key, MessageDigest::sha256()).unwrap();
    (b.build(), key)
}

impl TlsServer {
    pub fn start(respond: impl Fn(&Request) -> Reply + Send + 'static) -> Self {
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
        use openssl::ssl::{SslAcceptor, SslMethod, SslVerifyMode};
        let (cert, key) = loopback_identity();
        let certificate = cert.to_pem().unwrap();
        crate::sync::client_tls::trust_in_tests(&certificate);
        let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
        b.set_private_key(&key).unwrap();
        b.set_certificate(&cert).unwrap();
        b.set_session_id_context(b"mtls").unwrap();
        b.set_verify_callback(SslVerifyMode::PEER, |_, _| true);
        let acceptor = b.build();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("https://{}", listener.local_addr().unwrap());
        let (seen, stop) = (
            Arc::<Mutex<Vec<Seen>>>::default(),
            Arc::<AtomicBool>::default(),
        );
        let (keep, stopping) = (seen.clone(), stop.clone());
        crate::sys::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                if stopping.load(Ordering::SeqCst) {
                    return;
                }
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let Ok(mut tls) = acceptor.accept(stream) else {
                    continue;
                };
                let thumb = |c: &openssl::x509::X509Ref| {
                    let digest = c.digest(openssl::hash::MessageDigest::sha256()).unwrap();
                    URL_SAFE_NO_PAD.encode(digest)
                };
                let mut shown: Vec<String> = tls
                    .ssl()
                    .peer_certificate()
                    .iter()
                    .map(|c| thumb(c))
                    .collect();
                shown.extend(tls.ssl().peer_cert_chain().into_iter().flatten().map(thumb));
                shown.dedup();
                let Some(request) = read(&mut tls) else {
                    continue;
                };
                let reply = respond(&request);
                keep.lock().unwrap().push(Seen { request, shown });
                write(&mut tls, &reply);
                let _ = tls.shutdown();
            }
        });
        Self {
            origin,
            certificate,
            seen,
            stop,
        }
    }
    /// What was asked since the last time.
    pub fn seen(&self) -> Vec<Seen> {
        std::mem::take(&mut self.seen.lock().unwrap())
    }
}

impl Drop for TlsServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        #[allow(clippy::disallowed_methods, reason = "wakes the loopback server")]
        let _ = std::net::TcpStream::connect(self.origin.trim_start_matches("https://"));
    }
}
