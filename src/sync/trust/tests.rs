//! Trust settings, against real TLS: local servers with certificates made
//! here (self-signed, from a private authority, expired, for other names).
//! The process's own settings are left alone (other tests run alongside):
//! each test builds the `Active` settings it checks with.
use super::probe::Problem;
use super::*;
use openssl::asn1::Asn1Time;
use openssl::bn::{BigNum, MsbOption};
use openssl::ec::{EcGroup, EcKey};
use openssl::hash::MessageDigest;
use openssl::nid::Nid;
use openssl::pkey::{PKey, Private};
use openssl::x509::extension::{
    BasicConstraints, ExtendedKeyUsage, KeyUsage, SubjectAlternativeName,
};
use openssl::x509::{X509, X509NameBuilder};
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::time::Duration;

pub(in crate::sync) struct Made {
    pub(in crate::sync) cert: X509,
    pub(in crate::sync) key: PKey<Private>,
}
impl Made {
    pub(in crate::sync) fn der(&self) -> Vec<u8> {
        self.cert.to_der().unwrap()
    }
    pub(in crate::sync) fn pem(&self) -> Vec<u8> {
        self.cert.to_pem().unwrap()
    }
    fn sha256(&self) -> [u8; 32] {
        cert::sha256(&self.der())
    }
}

/// A certificate: an authority (`ca`) or a server's for `names` (DNS
/// names, or IP addresses), signed by `issuer` or itself, valid from
/// `from` until `until` days from now.
pub(in crate::sync) fn make(
    cn: &str,
    names: &[&str],
    ca: bool,
    issuer: Option<&Made>,
    from: i64,
    until: i64,
) -> Made {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", cn).unwrap();
    let name = name.build();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    let mut serial = BigNum::new().unwrap();
    serial.rand(64, MsbOption::MAYBE_ZERO, false).unwrap();
    b.set_serial_number(&serial.to_asn1_integer().unwrap())
        .unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(issuer.map_or(&name, |i| i.cert.subject_name()))
        .unwrap();
    b.set_pubkey(&key).unwrap();
    let day = 86_400;
    let now = chrono::Utc::now().timestamp();
    b.set_not_before(&Asn1Time::from_unix(now + from * day).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::from_unix(now + until * day).unwrap())
        .unwrap();
    if ca {
        b.append_extension(BasicConstraints::new().critical().ca().build().unwrap())
            .unwrap();
        b.append_extension(
            KeyUsage::new()
                .critical()
                .key_cert_sign()
                .crl_sign()
                .build()
                .unwrap(),
        )
        .unwrap();
    } else {
        b.append_extension(BasicConstraints::new().critical().build().unwrap())
            .unwrap();
        b.append_extension(
            KeyUsage::new()
                .critical()
                .digital_signature()
                .key_agreement()
                .build()
                .unwrap(),
        )
        .unwrap();
        b.append_extension(ExtendedKeyUsage::new().server_auth().build().unwrap())
            .unwrap();
    }
    if !names.is_empty() {
        let mut san = SubjectAlternativeName::new();
        for n in names {
            if n.parse::<std::net::IpAddr>().is_ok() {
                san.ip(n);
            } else {
                san.dns(n);
            }
        }
        let ext = san
            .build(&b.x509v3_context(issuer.map(|i| &*i.cert), None))
            .unwrap();
        b.append_extension(ext).unwrap();
    }
    b.sign(issuer.map_or(&key, |i| &i.key), MessageDigest::sha256())
        .unwrap();
    Made {
        cert: b.build(),
        key,
    }
}

fn acceptor(leaf: &Made, chain: &[&Made]) -> native_tls::TlsAcceptor {
    let mut stack = openssl::stack::Stack::new().unwrap();
    for c in chain {
        stack.push(c.cert.clone()).unwrap();
    }
    let p12 = openssl::pkcs12::Pkcs12::builder()
        .name("test")
        .pkey(&leaf.key)
        .cert(&leaf.cert)
        .ca(stack)
        .build2("test")
        .unwrap();
    let identity = native_tls::Identity::from_pkcs12(&p12.to_der().unwrap(), "test").unwrap();
    native_tls::TlsAcceptor::new(identity).unwrap()
}

/// What a test server does once a connection is secured.
#[derive(Clone, Copy)]
enum Speaks {
    /// Says hello.
    Hello,
    /// Answers one HTTP request with "ok".
    Http,
    /// IMAP's STARTTLS first, then says hello.
    Imap,
}

/// A TLS server on 127.0.0.1, until dropped.
struct Server {
    port: u16,
    stop: Arc<AtomicBool>,
    /// Connections that got as far as a finished handshake.
    secured: Arc<AtomicUsize>,
    thread: Option<crate::sys::thread::JoinHandle<()>>,
}
impl Server {
    fn start(acceptor: native_tls::TlsAcceptor, speaks: Speaks) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let secured = Arc::new(AtomicUsize::new(0));
        let (stopping, counting) = (stop.clone(), secured.clone());
        let acceptor = Arc::new(acceptor);
        let thread = crate::sys::thread::spawn(move || {
            while !stopping.load(Ordering::Relaxed) {
                let socket = match listener.accept() {
                    Ok((s, _)) => s,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        crate::sys::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(_) => break,
                };
                let (acceptor, counting) = (acceptor.clone(), counting.clone());
                crate::sys::thread::spawn(move || {
                    socket.set_nonblocking(false).unwrap();
                    socket
                        .set_read_timeout(Some(Duration::from_secs(5)))
                        .unwrap();
                    let mut socket = socket;
                    if let Speaks::Imap = speaks {
                        socket.write_all(b"* OK ready\r\n").unwrap();
                        let mut line = Vec::new();
                        let mut byte = [0u8; 1];
                        while !line.ends_with(b"\r\n") {
                            if socket.read(&mut byte).unwrap_or(0) == 0 {
                                return;
                            }
                            line.push(byte[0]);
                        }
                        assert_eq!(line, b"p1 STARTTLS\r\n");
                        socket.write_all(b"p1 OK go\r\n").unwrap();
                    }
                    let Ok(mut tls) = acceptor.accept(socket) else {
                        return;
                    };
                    counting.fetch_add(1, Ordering::SeqCst);
                    match speaks {
                        Speaks::Hello | Speaks::Imap => {
                            let _ = tls.write_all(b"hello\n");
                        }
                        Speaks::Http => {
                            let mut reader = BufReader::new(&mut tls);
                            let mut line = String::new();
                            while reader.read_line(&mut line).unwrap_or(0) > 0 {
                                if line.ends_with("\r\n\r\n") || line == "\r\n" {
                                    break;
                                }
                                if line.ends_with("\r\n") && line.len() > 2 {
                                    line.clear();
                                }
                            }
                            let _ = tls.write_all(
                                b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                            );
                        }
                    }
                    let _ = tls.shutdown();
                });
            }
        });
        Self {
            port,
            stop,
            secured,
            thread: Some(thread),
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub(super) fn active(settings: Settings) -> Arc<Active> {
    Arc::new(Active::new(settings))
}

fn tcp(port: u16) -> std::net::TcpStream {
    let s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    s
}

fn hello<S: Read + Write>(mut s: native_tls::TlsStream<S>) -> String {
    let mut line = String::new();
    BufReader::new(&mut s).read_line(&mut line).unwrap();
    line
}

#[test]
fn certificates_are_described_and_matched_to_names() {
    let ca = make("Example Root", &[], true, None, -1, 365);
    let leaf = make(
        "mail.example.com",
        &["mail.example.com", "*.example.org", "192.0.2.7"],
        false,
        Some(&ca),
        -1,
        30,
    );
    let info = CertInfo::parse(&leaf.der()).unwrap();
    assert_eq!(info.subject, "mail.example.com");
    assert_eq!(info.issuer, "Example Root");
    assert!(!info.ca && !info.self_issued);
    assert_eq!(info.sha256, leaf.sha256());
    assert_eq!(info.fingerprint().len(), 32 * 3 - 1);
    assert!(info.current_at(chrono::Utc::now().timestamp()));
    assert!(info.matches_host("mail.example.com"));
    assert!(info.matches_host("MAIL.Example.com."));
    assert!(info.matches_host("imap.example.org"));
    assert!(
        !info.matches_host("example.org"),
        "a wildcard needs its label"
    );
    assert!(
        !info.matches_host("a.b.example.org"),
        "and covers one label only"
    );
    assert!(info.matches_host("192.0.2.7"));
    assert!(!info.matches_host("192.0.2.8"));
    assert!(!info.matches_host("other.example.com"));
    let root = CertInfo::parse(&ca.der()).unwrap();
    assert!(root.ca && root.self_issued);
    // RFC 9525: the common name never stands for a DNS name.
    let bare = make("legacy.example.net", &[], false, None, -1, 30);
    assert!(
        !CertInfo::parse(&bare.der())
            .unwrap()
            .matches_host("legacy.example.net")
    );
    // Nor a DNS name for an address, nor a partial wildcard for a name.
    let odd = make("odd", &["w*.example.com"], false, None, -1, 30);
    let mut odd = CertInfo::parse(&odd.der()).unwrap();
    assert!(!odd.matches_host("www.example.com"));
    odd.dns_names.push("192.0.2.9".into());
    assert!(!odd.matches_host("192.0.2.9"));
    assert!(CertInfo::parse(b"not a certificate").is_err());
    let mut trailing = leaf.der();
    trailing.push(0);
    assert!(CertInfo::parse(&trailing).is_err(), "nothing may follow it");
}

#[test]
fn files_of_certificates_are_read_in_each_format() {
    let a = make("A Root", &[], true, None, -1, 365);
    let b = make("B Root", &[], true, None, -1, 365);
    let mut bundle = a.pem();
    bundle.extend_from_slice(b"\n# a comment between\n");
    bundle.extend_from_slice(&b.pem());
    assert_eq!(read_certificates(&bundle).unwrap(), vec![a.der(), b.der()]);
    assert_eq!(read_certificates(&a.der()).unwrap(), vec![a.der()]);
    // PKCS#7, as Windows exports chains (.p7b).
    let mut certs = openssl::stack::Stack::new().unwrap();
    certs.push(a.cert.clone()).unwrap();
    certs.push(b.cert.clone()).unwrap();
    let p7 = openssl::pkcs7::Pkcs7::sign(
        &a.cert,
        &a.key,
        &certs,
        b"",
        openssl::pkcs7::Pkcs7Flags::DETACHED | openssl::pkcs7::Pkcs7Flags::NOSMIMECAP,
    )
    .unwrap();
    let found = read_certificates(&p7.to_der().unwrap()).unwrap();
    assert!(found.contains(&a.der()) && found.contains(&b.der()));
    assert!(
        read_certificates(&p7.to_pem().unwrap())
            .unwrap()
            .contains(&b.der())
    );
    assert!(read_certificates(b"garbage").is_err());
    assert!(
        read_certificates(b"-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n")
            .is_err()
    );
}

#[test]
fn authorities_are_checked_merged_and_limited() {
    let root = make("Corp Root", &[], true, None, -1, 365);
    let leaf = make(
        "mail.corp.test",
        &["mail.corp.test"],
        false,
        Some(&root),
        -1,
        30,
    );
    let expired = make("Old Root", &[], true, None, -30, -1);
    let mut s = Settings::default();
    assert_eq!(s.add_authorities(&root.pem(), true, false).unwrap(), 1);
    assert!(
        s.add_authorities(&leaf.pem(), true, false).is_err(),
        "a server's isn't an authority"
    );
    assert!(s.add_authorities(&expired.pem(), true, false).is_err());
    // Added again for S/MIME: one entry, trusted for both.
    assert_eq!(s.add_authorities(&root.der(), false, true).unwrap(), 0);
    assert_eq!(s.authorities.len(), 1);
    assert!(s.authorities[0].connections && s.authorities[0].smime);
    assert!(s.set_scope(&root.sha256(), false, true));
    assert!(!s.authorities[0].connections);
    assert!(s.remove_authority(&root.sha256()));
    assert!(s.authorities.is_empty());
    // A server's whole chain: its authorities are taken, the rest left out.
    let intermediate = make("Corp Issuing", &[], true, Some(&root), -1, 365);
    let server = make(
        "mail.corp.test",
        &["mail.corp.test"],
        false,
        Some(&intermediate),
        -1,
        30,
    );
    let mut chain = server.pem();
    chain.extend_from_slice(&intermediate.pem());
    chain.extend_from_slice(&root.pem());
    chain.extend_from_slice(&expired.pem());
    assert_eq!(s.add_authorities(&chain, true, false).unwrap(), 2);
    assert!(s.authority(&intermediate.sha256()).is_some());
    assert!(s.authority(&server.sha256()).is_none());
    assert!(s.authority(&expired.sha256()).is_none());
    // A file of nothing but servers' certificates is refused.
    let mut servers = server.pem();
    servers.extend_from_slice(&leaf.pem());
    assert!(s.add_authorities(&servers, true, false).is_err());
    s.authorities.clear();
    // At most MAX_AUTHORITIES.
    for i in 0..MAX_AUTHORITIES {
        let r = make(&format!("Root {i}"), &[], true, None, -1, 30);
        s.add_authorities(&r.der(), true, false).unwrap();
    }
    let one_more = make("One too many", &[], true, None, -1, 30);
    assert!(s.add_authorities(&one_more.der(), true, false).is_err());
}

#[test]
fn settings_survive_saving_and_drop_what_doesnt_read() {
    let root = make("Corp Root", &[], true, None, -1, 365);
    let server = make("self", &["nas.home.test"], false, None, -1, 30);
    let mut s = Settings::default();
    s.add_authorities(&root.pem(), true, true).unwrap();
    s.add_exception("NAS.home.test.", 993, &server.der())
        .unwrap();
    assert_eq!(s.exceptions[0].host, "nas.home.test");
    // A new certificate for the same server replaces the one before.
    let renewed = make("self", &["nas.home.test"], false, None, -1, 60);
    s.add_exception("nas.home.test", 993, &renewed.der())
        .unwrap();
    assert_eq!(s.exceptions.len(), 1);
    assert_eq!(
        s.exception_for("nas.home.test", 993).unwrap().info.sha256,
        renewed.sha256()
    );
    assert!(s.exception_for("nas.home.test", 995).is_none());
    assert!(s.add_exception("bad host!", 993, &server.der()).is_err());
    assert!(s.add_exception("ok.test", 0, &server.der()).is_err());
    let json = s.to_json().unwrap();
    assert_eq!(Settings::from_json(&json), s);
    // Tampered or broken entries are left out; the rest stays.
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    value["authorities"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"der": "bm90IGEgY2VydA=="}));
    let der = value["exceptions"][0]["der"].clone();
    value["exceptions"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"host": "x y", "port": 1, "der": der}));
    assert_eq!(Settings::from_json(&value.to_string()), s);
    assert_eq!(Settings::from_json("{not json"), Settings::default());
    // Entries too long to be a certificate aren't even decoded.
    assert!(decode(&"A".repeat(cert::MAX_CERT * 2)).is_none());
    assert_eq!(decode(&encode(&server.der())), Some(server.der()));
    assert!(s.remove_exception("nas.home.test", 993));
    assert!(!s.remove_exception("nas.home.test", 993));
}

/// Saved in the database, and read back as saved.
#[test]
fn settings_are_saved_in_the_store() {
    let path = crate::sys::temp_dir().join(format!("picacho-trust-{}", uuid::Uuid::new_v4()));
    let store = crate::manage::store::Store::open(&path).unwrap();
    assert_eq!(saved(&store), Settings::default());
    let root = make("Saved Root", &[], true, None, -1, 365);
    let mut s = Settings::default();
    s.add_authorities(&root.der(), true, false).unwrap();
    save(&store, &s).unwrap();
    assert_eq!(saved(&store), s);
    assert!(store.preference(PREFERENCE).unwrap().contains("der"));
    drop(store);
    let _ = crate::sys::fs::remove_dir_all(&path);
}

#[test]
fn a_server_hanging_up_mid_handshake_is_tried_again() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = crate::sys::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut hello = [0u8; 16];
        let _ = s.read(&mut hello);
    });
    let settings = active(Settings::default());
    let tls = connector_for(&settings, false).unwrap();
    let error = connect_with(
        &settings,
        &tls,
        "127.0.0.1",
        port,
        Upgrade::None,
        tcp(port),
        false,
    )
    .expect_err("hung up");
    server.join().unwrap();
    assert!(error.dropped(), "{error}");
    let error = error.into_anyhow("failed".into());
    assert!(crate::sync::retry::transient(&error));
    assert_eq!(error.to_string(), "failed");

    let refused = TlsError::Handshake {
        error: "unexpected eof".into(),
        certificate: true,
    };
    assert!(!crate::sync::retry::transient(
        &refused.into_anyhow("failed".into())
    ));
}

/// A self-signed server: refused (and remembered) as usual; accepted
/// with an exception for its exact certificate; refused with an exception
/// for another certificate.
#[test]
fn exceptions_accept_exactly_their_certificate() {
    let own = make("nas", &["nas.home.test"], false, None, -1, 30);
    let server = Server::start(acceptor(&own, &[]), Speaks::Hello);
    let usual = connector_for(&active(Settings::default()), false).unwrap();
    let error = connect_with(
        &active(Settings::default()),
        &usual,
        "127.0.0.1",
        server.port,
        Upgrade::None,
        tcp(server.port),
        true,
    )
    .expect_err("refused");
    assert!(
        matches!(
            error,
            TlsError::Handshake {
                certificate: true,
                ..
            }
        ),
        "{error}"
    );
    assert!(error.to_string().contains(t!("trust-hint-settings")));
    assert!(
        recent()
            .iter()
            .any(|r| r.host == "127.0.0.1" && r.port == server.port),
        "remembered for Settings"
    );
    forget_recent("127.0.0.1", server.port);
    assert!(!recent().iter().any(|r| r.port == server.port));

    let mut s = Settings::default();
    s.add_exception("127.0.0.1", server.port, &own.der())
        .unwrap();
    let (stream, excepted) = connect_with(
        &active(s),
        &usual,
        "127.0.0.1",
        server.port,
        Upgrade::None,
        tcp(server.port),
        true,
    )
    .unwrap();
    assert!(excepted);
    assert_eq!(hello(stream), "hello\n");

    // Another certificate, even for the same name: refused.
    let other = make("nas", &["nas.home.test"], false, None, -1, 30);
    let mut s = Settings::default();
    s.add_exception("127.0.0.1", server.port, &other.der())
        .unwrap();
    let error = connect_with(
        &active(s),
        &usual,
        "127.0.0.1",
        server.port,
        Upgrade::None,
        tcp(server.port),
        true,
    )
    .expect_err("refused");
    assert!(matches!(error, TlsError::Mismatch { .. }), "{error}");
    // The exception is for its port only.
    let mut s = Settings::default();
    s.add_exception("127.0.0.1", server.port.wrapping_add(1).max(1), &own.der())
        .unwrap();
    assert!(
        connect_with(
            &active(s),
            &usual,
            "127.0.0.1",
            server.port,
            Upgrade::None,
            tcp(server.port),
            true
        )
        .is_err()
    );
}

/// A server whose certificate a private authority issued: refused with
/// the system's roots, accepted once the authority is trusted for
/// connections, and not when it is trusted for S/MIME only.
#[test]
fn authorities_vouch_for_their_servers() {
    let root = make("Corp Root", &[], true, None, -1, 365);
    let leaf = make(
        "localhost",
        &["localhost", "127.0.0.1"],
        false,
        Some(&root),
        -1,
        30,
    );
    let server = Server::start(acceptor(&leaf, &[]), Speaks::Hello);
    let none = active(Settings::default());
    assert!(
        connect_with(
            &none,
            &connector_for(&none, false).unwrap(),
            "localhost",
            server.port,
            Upgrade::None,
            tcp(server.port),
            true
        )
        .is_err()
    );
    let mut s = Settings::default();
    s.add_authorities(&root.pem(), false, true).unwrap();
    let smime_only = active(s.clone());
    assert!(
        connect_with(
            &smime_only,
            &connector_for(&smime_only, false).unwrap(),
            "localhost",
            server.port,
            Upgrade::None,
            tcp(server.port),
            true
        )
        .is_err()
    );
    s.set_scope(&root.sha256(), true, false);
    let trusted = active(s);
    let (stream, excepted) = connect_with(
        &trusted,
        &connector_for(&trusted, false).unwrap(),
        "localhost",
        server.port,
        Upgrade::None,
        tcp(server.port),
        true,
    )
    .unwrap();
    assert!(!excepted);
    assert_eq!(hello(stream), "hello\n");
    // The name is still checked.
    let wrong_name = make("other", &["other.test"], false, Some(&root), -1, 30);
    let other = Server::start(acceptor(&wrong_name, &[]), Speaks::Hello);
    assert!(
        connect_with(
            &trusted,
            &connector_for(&trusted, false).unwrap(),
            "localhost",
            other.port,
            Upgrade::None,
            tcp(other.port),
            true
        )
        .is_err()
    );
    // RFC 9525: a common name alone doesn't name the server, though
    // OpenSSL's own check would take it.
    let named_by_cn = make("localhost", &[], false, Some(&root), -1, 30);
    let legacy = Server::start(acceptor(&named_by_cn, &[]), Speaks::Hello);
    let refused = connect_with(
        &trusted,
        &connector_for(&trusted, false).unwrap(),
        "localhost",
        legacy.port,
        Upgrade::None,
        tcp(legacy.port),
        true,
    );
    assert!(matches!(
        refused,
        Err(TlsError::Handshake {
            certificate: true,
            ..
        })
    ));
}

/// An organization's authorities (its policy's) are checked as Settings
/// checks a file, and vouch for their servers beside the profile's, which
/// they don't change.
#[test]
fn an_organizations_authorities_vouch_beside_the_profiles() {
    let root = make("Org Root", &[], true, None, -1, 365);
    let expired = make("Old Root", &[], true, None, -30, -1);
    let server_cert = make("srv", &["srv.test"], false, Some(&root), -1, 30);
    let (managed, problems) = managed_from(&[
        (root.pem(), true, false),
        (expired.pem(), true, false),
        (server_cert.pem(), true, false),
        (b"not a certificate".to_vec(), true, true),
    ]);
    assert_eq!(managed.len(), 1, "only the valid authority is kept");
    assert_eq!(managed[0].info.sha256, root.sha256());
    assert_eq!(
        problems.iter().map(|(i, _)| *i).collect::<Vec<_>>(),
        vec![1, 2, 3],
        "each refused entry is named"
    );
    let leaf = make(
        "localhost",
        &["localhost", "127.0.0.1"],
        false,
        Some(&root),
        -1,
        30,
    );
    let server = Server::start(acceptor(&leaf, &[]), Speaks::Hello);
    let with = Arc::new(Active::with_managed(
        Settings::default(),
        Arc::new(managed.clone()),
    ));
    assert_eq!(with.connection_authorities().count(), 1);
    assert!(with.settings.authorities.is_empty(), "not the profile's");
    let (stream, excepted) = connect_with(
        &with,
        &connector_for(&with, false).unwrap(),
        "localhost",
        server.port,
        Upgrade::None,
        tcp(server.port),
        true,
    )
    .unwrap();
    assert!(!excepted);
    assert_eq!(hello(stream), "hello\n");
    // Trusted for S/MIME only, it vouches for no server.
    let mut smime = managed;
    smime[0].connections = false;
    smime[0].smime = true;
    let smime_only = Arc::new(Active::with_managed(Settings::default(), Arc::new(smime)));
    assert_eq!(smime_only.connection_authorities().count(), 0);
    assert!(
        connect_with(
            &smime_only,
            &connector_for(&smime_only, false).unwrap(),
            "localhost",
            server.port,
            Upgrade::None,
            tcp(server.port),
            true
        )
        .is_err()
    );
}

fn get(client: &reqwest::blocking::Client, port: u16) -> Result<String, String> {
    client
        .get(format!("https://127.0.0.1:{port}/"))
        .send()
        .and_then(|r| r.text())
        .map_err(|e| super::http::chain_text_for_tests(&e))
}

/// Web clients: an exception lets its server through, and nothing else;
/// other servers are verified as usual through a second handshake.
#[test]
fn web_clients_take_exceptions_and_verify_the_rest() {
    let own = make("nas", &["nas.home.test"], false, None, -1, 30);
    let pinned = Server::start(acceptor(&own, &[]), Speaks::Http);
    let root = make("Corp Root", &[], true, None, -1, 365);
    let leaf = make("localhost", &["127.0.0.1"], false, Some(&root), -1, 30);
    let verified = Server::start(acceptor(&leaf, &[]), Speaks::Http);
    let stranger = make("evil", &["127.0.0.1"], false, None, -1, 30);
    let unknown = Server::start(acceptor(&stranger, &[]), Speaks::Http);

    let mut s = Settings::default();
    s.add_exception("127.0.0.1", pinned.port, &own.der())
        .unwrap();
    s.add_authorities(&root.pem(), true, false).unwrap();
    let settings = active(s);
    let usual = connector_for(&settings, false).unwrap();
    let client = super::http::client_with(usual.clone(), settings.clone())
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    assert_eq!(get(&client, pinned.port).unwrap(), "ok");
    assert_eq!(
        pinned.secured.load(Ordering::SeqCst),
        1,
        "no second handshake for an exception"
    );

    // Trusted through the authority: verified with a second handshake,
    // which is then remembered.
    assert_eq!(get(&client, verified.port).unwrap(), "ok");
    assert_eq!(verified.secured.load(Ordering::SeqCst), 2);
    assert_eq!(get(&client, verified.port).unwrap(), "ok");
    assert_eq!(verified.secured.load(Ordering::SeqCst), 3);

    // A certificate nothing vouches for: nothing is sent.
    let error = get(&client, unknown.port).unwrap_err();
    assert!(about_certificate(&error), "{error}");
    assert!(recent().iter().any(|r| r.port == unknown.port));

    // Each connection was noted for Settings → Developer → Sync Diagnostics: the version
    // and cipher suite (through the patched reqwest and native-tls), the
    // certificate, and whether an exception let it through.
    let (handshakes, _) = crate::sync::health::snapshot();
    let noted = |port: u16| {
        handshakes
            .iter()
            .find(|h| h.host == "127.0.0.1" && h.port == port)
            .cloned()
            .unwrap_or_else(|| panic!("{port} noted"))
    };
    let by_exception = noted(pinned.port);
    assert!(by_exception.exception && by_exception.error.is_none());
    assert!(matches!(
        by_exception.version.as_deref(),
        Some("TLS 1.2" | "TLS 1.3")
    ));
    assert!(by_exception.cipher.is_some());
    assert_eq!(by_exception.certificate.as_ref().unwrap().subject, "nas");
    let verified_noted = noted(verified.port);
    assert!(!verified_noted.exception && verified_noted.error.is_none());
    assert_eq!(
        verified_noted.certificate.as_ref().unwrap().issuer,
        "Corp Root"
    );
    assert!(noted(unknown.port).error.is_some());

    // The exception names a different certificate: refused.
    let mut s = Settings::default();
    s.add_exception("127.0.0.1", pinned.port, &stranger.der())
        .unwrap();
    let settings = active(s);
    let client = super::http::client_with(usual.clone(), settings)
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    let error = get(&client, pinned.port).unwrap_err();
    assert!(error.contains("SHA-256"), "{error}");

    // Without exceptions, the usual connector, and problems noted.
    let client = super::http::client_with(usual, active(Settings::default()))
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    forget_recent("127.0.0.1", pinned.port);
    assert!(get(&client, pinned.port).is_err());
    assert!(recent().iter().any(|r| r.port == pinned.port));
    assert_eq!(get(&client, verified.port).unwrap(), "ok");
}

/// Examining: the chain, what's wrong with it, and whether it's accepted
/// now; through IMAP's STARTTLS too.
#[test]
fn examining_a_server_shows_its_problems() {
    let own = make("nas", &["nas.home.test"], false, None, -1, 30);
    let server = Server::start(acceptor(&own, &[]), Speaks::Imap);
    let none = active(Settings::default());
    let probe = probe::probe_with(
        &none,
        &connector_for(&none, false).unwrap(),
        "127.0.0.1",
        server.port,
        Upgrade::Imap,
    )
    .unwrap();
    assert_eq!(probe.chain.len(), 1);
    assert_eq!(probe.leaf().0, own.der());
    assert!(
        probe.problems.contains(&Problem::SelfSigned),
        "{:?}",
        probe.problems
    );
    assert!(
        probe.problems.contains(&Problem::NameMismatch),
        "{:?}",
        probe.problems
    );
    assert!(!probe.problems.contains(&Problem::Expired));
    assert!(probe.acceptance.is_err());
    assert!(probe.authority().is_none());
    assert!(
        !recent().iter().any(|r| r.port == server.port),
        "a server examined isn't listed as a problem"
    );

    let mut s = Settings::default();
    s.add_exception("127.0.0.1", server.port, &probe.leaf().0)
        .unwrap();
    let excepted = active(s);
    let again = probe::probe_with(
        &excepted,
        &connector_for(&excepted, false).unwrap(),
        "127.0.0.1",
        server.port,
        Upgrade::Imap,
    )
    .unwrap();
    assert_eq!(again.acceptance, Ok(Acceptance::Exception));

    // An expired certificate from an unknown authority, which sent itself.
    let root = make("Unknown Root", &[], true, None, -1, 365);
    let old = make("localhost", &["127.0.0.1"], false, Some(&root), -60, -1);
    let server = Server::start(acceptor(&old, &[&root]), Speaks::Hello);
    let probe = probe::probe_with(
        &none,
        &connector_for(&none, false).unwrap(),
        "127.0.0.1",
        server.port,
        Upgrade::None,
    )
    .unwrap();
    assert!(
        probe.problems.contains(&Problem::Expired),
        "{:?}",
        probe.problems
    );
    assert!(
        probe.problems.contains(&Problem::UnknownIssuer),
        "{:?}",
        probe.problems
    );
    assert!(!probe.problems.contains(&Problem::NameMismatch));
    assert_eq!(
        probe.authority().map(|(der, _)| der.clone()),
        Some(root.der())
    );
    // Trusting the authority leaves only the date.
    let mut s = Settings::default();
    s.add_authorities(&root.der(), true, false).unwrap();
    let trusted = active(s);
    let probe = probe::probe_with(
        &trusted,
        &connector_for(&trusted, false).unwrap(),
        "127.0.0.1",
        server.port,
        Upgrade::None,
    )
    .unwrap();
    assert_eq!(probe.problems, vec![Problem::Expired]);
    assert!(probe.acceptance.is_err());

    assert!(
        probe::probe_with(
            &none,
            &connector_for(&none, false).unwrap(),
            "not a host",
            993,
            Upgrade::None
        )
        .is_err()
    );
    assert!(
        probe::probe_with(
            &none,
            &connector_for(&none, false).unwrap(),
            "example.com",
            0,
            Upgrade::None
        )
        .is_err()
    );
}

/// A server that asks for a client certificate from `ca` and refuses the
/// handshake without one; says hello to each connection it takes, until
/// dropped. Its port.
fn client_cert_server(leaf: &Made, ca: &Made) -> (u16, Arc<AtomicBool>) {
    client_cert_server_speaking(leaf, ca, false)
}

/// `client_cert_server`, answering one HTTP request on each connection
/// with "ok" where `http`.
fn client_cert_server_speaking(leaf: &Made, ca: &Made, http: bool) -> (u16, Arc<AtomicBool>) {
    use openssl::ssl::{SslAcceptor, SslMethod, SslVerifyMode};
    let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
    b.set_private_key(&leaf.key).unwrap();
    b.set_certificate(&leaf.cert).unwrap();
    let mut roots = openssl::x509::store::X509StoreBuilder::new().unwrap();
    roots.add_cert(ca.cert.clone()).unwrap();
    b.set_verify_cert_store(roots.build()).unwrap();
    b.set_client_ca_list({
        let mut names = openssl::stack::Stack::new().unwrap();
        names
            .push(ca.cert.subject_name().to_owned().unwrap())
            .unwrap();
        names
    });
    b.set_verify(SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT);
    let acceptor = Arc::new(b.build());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let done = Arc::new(AtomicBool::new(false));
    let stop = done.clone();
    crate::sys::thread::spawn(move || {
        for stream in listener.incoming() {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            let Ok(stream) = stream else { continue };
            let acceptor = acceptor.clone();
            crate::sys::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                if let Ok(mut tls) = acceptor.accept(stream) {
                    if http {
                        let mut request = Vec::new();
                        let mut byte = [0u8; 1];
                        while !request.ends_with(b"\r\n\r\n") && request.len() < 16_384 {
                            match tls.read(&mut byte) {
                                Ok(1) => request.push(byte[0]),
                                _ => return,
                            }
                        }
                        let _ = tls.write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                        );
                    } else {
                        let _ = tls.write_all(b"hello\n");
                    }
                    let _ = tls.flush();
                }
            });
        }
    });
    (port, done)
}

/// A client's certificate for `cn`, from `ca`, for signing in (TLS client
/// authentication).
fn make_client(cn: &str, ca: &Made) -> Made {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let key = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", cn).unwrap();
    let name = name.build();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    let mut serial = BigNum::new().unwrap();
    serial.rand(64, MsbOption::MAYBE_ZERO, false).unwrap();
    b.set_serial_number(&serial.to_asn1_integer().unwrap())
        .unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(ca.cert.subject_name()).unwrap();
    b.set_pubkey(&key).unwrap();
    let now = chrono::Utc::now().timestamp();
    b.set_not_before(&Asn1Time::from_unix(now - 86_400).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::from_unix(now + 30 * 86_400).unwrap())
        .unwrap();
    b.append_extension(ExtendedKeyUsage::new().client_auth().build().unwrap())
        .unwrap();
    b.sign(&ca.key, MessageDigest::sha256()).unwrap();
    Made {
        cert: b.build(),
        key,
    }
}

/// An account's client certificate is presented to servers that ask for
/// one, verified as usual or under an exception; without it, they refuse.
#[test]
fn client_certificates_are_presented_when_asked() {
    let ca = make("Client Root", &[], true, None, -1, 365);
    let server = make("mail", &["127.0.0.1"], false, Some(&ca), -1, 30);
    let (port, done) = client_cert_server(&server, &ca);
    let client = make_client("ana", &ca);
    let identity = native_tls::Identity::from_pkcs8(
        &client.pem(),
        &client.key.private_key_to_pem_pkcs8().unwrap(),
    )
    .unwrap();
    let cert = ClientCert::new(identity);
    let mut trusting = Settings::default();
    trusting.add_authority_der(&ca.der()).unwrap();
    let trusting = active(trusting);
    let usual = connector_for(&trusting, false).unwrap();
    let connect = |active: &Active, client: Option<&ClientCert>| {
        connect_inner(
            active,
            &usual,
            client,
            "127.0.0.1",
            port,
            Upgrade::None,
            tcp(port),
            false,
        )
        .map(|(stream, _)| stream)
    };
    // The server's certificate verifies through the authority.
    assert_eq!(hello(connect(&trusting, Some(&cert)).unwrap()), "hello\n");
    // Without the certificate, the server ends the handshake (TLS 1.3
    // may only say so at the first read).
    let refused = connect(&trusting, None).map(|mut stream| {
        let mut line = String::new();
        BufReader::new(&mut stream)
            .read_line(&mut line)
            .map(|_| line)
    });
    assert!(
        matches!(refused, Err(_) | Ok(Err(_))) || matches!(&refused, Ok(Ok(l)) if l.is_empty()),
        "refused without one"
    );
    // A server with an exception for a certificate an authority issued
    // gets it once the authority is trusted (verified as usual, then its
    // fingerprint checked)...
    let mut excepted = Settings::default();
    excepted
        .add_exception("127.0.0.1", port, &server.der())
        .unwrap();
    excepted.add_authority_der(&ca.der()).unwrap();
    let excepted = active(excepted);
    assert_eq!(hello(connect(&excepted, Some(&cert)).unwrap()), "hello\n");
    // ...and never while the server can't be verified before it would
    // be sent.
    let mut unverifiable = Settings::default();
    unverifiable
        .add_exception("127.0.0.1", port, &server.der())
        .unwrap();
    let error = connect(&active(unverifiable), Some(&cert)).unwrap_err();
    assert!(error.to_string().contains("client certificate"), "{error}");
    done.store(true, Ordering::SeqCst);
    let _ = std::net::TcpStream::connect(("127.0.0.1", port));
}

/// A server asking for a client certificate, showing `leaf`: whether the
/// client presented one to it, for each connection, until dropped.
fn recording_server(leaf: &Made, http: bool) -> (u16, Arc<AtomicUsize>) {
    use openssl::ssl::{SslAcceptor, SslMethod, SslVerifyMode};
    let mut b = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls()).unwrap();
    b.set_private_key(&leaf.key).unwrap();
    b.set_certificate(&leaf.cert).unwrap();
    let presented = Arc::new(AtomicUsize::new(0));
    let seen = presented.clone();
    b.set_verify_callback(SslVerifyMode::PEER, move |_, ctx| {
        if ctx.error_depth() == 0 {
            seen.fetch_add(1, Ordering::SeqCst);
        }
        true
    });
    let acceptor = Arc::new(b.build());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    crate::sys::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let acceptor = acceptor.clone();
            crate::sys::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                if let Ok(mut tls) = acceptor.accept(stream) {
                    if http {
                        let mut request = Vec::new();
                        let mut byte = [0u8; 1];
                        while !request.ends_with(b"\r\n\r\n") && request.len() < 16_384 {
                            match tls.read(&mut byte) {
                                Ok(1) => request.push(byte[0]),
                                _ => return,
                            }
                        }
                        let _ = tls.write_all(
                            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                        );
                    } else {
                        let _ = tls.write_all(b"hello\n");
                    }
                    let _ = tls.flush();
                }
            });
        }
    });
    (port, presented)
}

/// Under an exception, a client certificate goes only to a server showing
/// the exception's certificate, checked within the handshake: one showing
/// another (a machine in the middle) never sees it.
#[test]
fn client_certificates_go_only_to_the_excepted_certificate() {
    let ca = make("Client Root", &[], true, None, -1, 365);
    let client = make_client("ana", &ca);
    let identity = native_tls::Identity::from_pkcs8(
        &client.pem(),
        &client.key.private_key_to_pem_pkcs8().unwrap(),
    )
    .unwrap();
    let cert = ClientCert::new(identity);
    // Self-signed, for another name: an exception's usual reasons.
    let real = make("nas.local", &["nas.local"], false, None, -1, 30);
    let impostor = make("nas.local", &["nas.local"], false, None, -1, 30);
    for (shown, accepted) in [(&real, true), (&impostor, false)] {
        let (port, presented) = recording_server(shown, false);
        let mut settings = Settings::default();
        settings
            .add_exception("127.0.0.1", port, &real.der())
            .unwrap();
        let settings = active(settings);
        let usual = connector_for(&settings, false).unwrap();
        let result = connect_inner(
            &settings,
            &usual,
            Some(&cert),
            "127.0.0.1",
            port,
            Upgrade::None,
            tcp(port),
            false,
        );
        if accepted {
            assert_eq!(hello(result.unwrap().0), "hello\n");
            assert!(presented.load(Ordering::SeqCst) >= 1);
        } else {
            assert!(result.is_err());
            // Give the server's side a moment to finish.
            crate::sys::thread::sleep(Duration::from_millis(200));
            assert_eq!(
                presented.load(Ordering::SeqCst),
                0,
                "presented to the impostor"
            );
        }
    }
    let web = |settings: Arc<Active>| {
        let identity = native_tls::Identity::from_pkcs8(
            &client.pem(),
            &client.key.private_key_to_pem_pkcs8().unwrap(),
        )
        .unwrap();
        let tls = Tls::new(connector_for(&settings, false).unwrap())
            .with_client(Some(Arc::new(ClientCert::new(identity))));
        super::http::client_with(tls, settings)
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap()
    };
    // Web clients check names (their servers aren't known when the
    // connector is made): an exception's certificate for another name
    // can't be verified first, so the certificate goes to neither.
    for shown in [&real, &impostor] {
        let (port, presented) = recording_server(shown, true);
        let mut settings = Settings::default();
        settings
            .add_exception("127.0.0.1", port, &real.der())
            .unwrap();
        assert!(get(&web(active(settings)), port).is_err());
        crate::sys::thread::sleep(Duration::from_millis(200));
        assert_eq!(presented.load(Ordering::SeqCst), 0);
    }
    // One naming the server's address: verified first, then presented;
    // an impostor's (the same name, another key) is refused in the
    // handshake.
    let named = make("127.0.0.1", &["127.0.0.1"], false, None, -1, 30);
    let impostor = make("127.0.0.1", &["127.0.0.1"], false, None, -1, 30);
    for (shown, accepted) in [(&named, true), (&impostor, false)] {
        let (port, presented) = recording_server(shown, true);
        let mut settings = Settings::default();
        settings
            .add_exception("127.0.0.1", port, &named.der())
            .unwrap();
        let result = get(&web(active(settings)), port);
        if accepted {
            assert_eq!(result.unwrap(), "ok");
            assert!(presented.load(Ordering::SeqCst) >= 1);
        } else {
            assert!(result.is_err());
            crate::sys::thread::sleep(Duration::from_millis(200));
            assert_eq!(
                presented.load(Ordering::SeqCst),
                0,
                "presented to the impostor"
            );
        }
    }
}

/// Web clients for an account's servers present its client certificate,
/// to servers verified as usual (also through the second handshake made
/// while there are exceptions) or under an exception; without it, or for
/// servers others name (`Tls::public`), they don't, and are refused.
#[test]
fn web_clients_present_client_certificates() {
    let ca = make("Client Root", &[], true, None, -1, 365);
    let server = make("dav", &["127.0.0.1"], false, Some(&ca), -1, 30);
    let (port, done) = client_cert_server_speaking(&server, &ca, true);
    let client = make_client("ana", &ca);
    let identity = native_tls::Identity::from_pkcs8(
        &client.pem(),
        &client.key.private_key_to_pem_pkcs8().unwrap(),
    )
    .unwrap();
    let mut trusting = Settings::default();
    trusting.add_authority_der(&ca.der()).unwrap();
    let trusting = active(trusting);
    let usual = connector_for(&trusting, false).unwrap();
    let tls = Tls::new(usual.clone()).with_client(Some(Arc::new(ClientCert::new(identity))));
    assert!(tls.presents());
    assert!(!tls.public().presents());
    assert!(!format!("{tls:?}").contains("BEGIN"), "never the key");
    let build = |tls: Tls, settings: &Arc<Active>| {
        super::http::client_with(tls, settings.clone())
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap()
    };
    // Verified through the authority, presenting the certificate.
    assert_eq!(get(&build(tls.clone(), &trusting), port).unwrap(), "ok");
    // Without it, or stripped for servers others name: refused.
    assert!(get(&build(Tls::new(usual.clone()), &trusting), port).is_err());
    assert!(get(&build(tls.public(), &trusting), port).is_err());
    // Under an exception for a certificate an authority issued, not
    // trusted: never presented to a server that can't be verified first.
    let mut excepted = Settings::default();
    excepted
        .add_exception("127.0.0.1", port, &server.der())
        .unwrap();
    let excepted = active(excepted);
    assert!(get(&build(tls.clone(), &excepted), port).is_err());
    assert!(get(&build(Tls::new(usual.clone()), &excepted), port).is_err());
    // With the authority trusted too: verified, then its fingerprint
    // checked.
    let mut excepted = Settings::default();
    excepted
        .add_exception("127.0.0.1", port, &server.der())
        .unwrap();
    excepted.add_authority_der(&ca.der()).unwrap();
    assert_eq!(
        get(&build(tls.clone(), &active(excepted)), port).unwrap(),
        "ok"
    );
    // Exceptions for others: this server is verified as usual, in the
    // one handshake, which presents the certificate.
    let mut both = Settings::default();
    both.add_authority_der(&ca.der()).unwrap();
    both.add_exception("127.0.0.1", 1, &server.der()).unwrap();
    let both = active(both);
    assert_eq!(get(&build(tls, &both), port).unwrap(), "ok");
    done.store(true, Ordering::SeqCst);
    let _ = std::net::TcpStream::connect(("127.0.0.1", port));
}

/// A TLSA record for `made`: `usage`, its public key (selector 1), SHA-256.
fn tlsa_for(made: &Made, usage: u8) -> crate::sync::dane::Record {
    use sha2::Digest as _;
    let der = made.der();
    let (_, cert) = x509_parser::parse_x509_certificate(&der).unwrap();
    crate::sync::dane::Record {
        tlsa: crate::sync::auth::Tlsa {
            usage,
            selector: 1,
            matching: 1,
        },
        data: sha2::Sha256::digest(cert.tbs_certificate.subject_pki.raw).to_vec(),
    }
}

/// `records` as `host`'s answer for `port` (tests never ask DNS).
fn publish(
    host: &str,
    port: u16,
    records: Vec<crate::sync::dane::Record>,
    validation: crate::sync::auth::Validation,
) {
    let mut fake = crate::sync::dane::FAKE
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    fake.retain(|(h, p, _)| !(h == host && *p == port));
    fake.push((
        host.to_owned(),
        port,
        crate::sync::dane::Answer {
            name: format!("_{port}._tcp.{host}."),
            records,
            validation,
        },
    ));
    drop(fake);
    crate::sync::dane::forget(host, port);
}

fn dane_connect(
    host: &str,
    port: u16,
) -> Result<(native_tls::TlsStream<std::net::TcpStream>, bool), TlsError> {
    let none = active(Settings::default());
    connect_with(
        &none,
        &connector_for(&none, false).unwrap(),
        host,
        port,
        Upgrade::None,
        tcp(port),
        true,
    )
}

/// RFC 7671 §5.1: a DANE-EE record DNSSEC vouches for authenticates a
/// self-signed server on its own, without an exception; one naming
/// another key refuses it before anything is sent; bogus records refuse
/// every connection; unsigned ones leave the usual verification.
#[test]
fn dane_ee_records_authenticate_and_refuse() {
    use crate::sync::auth::Validation;
    let own = make("dane", &["ee.dane.test"], false, None, -1, 30);
    let server = Server::start(acceptor(&own, &[]), Speaks::Hello);
    let port = server.port;
    let host = "ee.dane.test";
    // No records: refused as any self-signed server is.
    assert!(matches!(
        dane_connect(host, port),
        Err(TlsError::Handshake {
            certificate: true,
            ..
        })
    ));
    publish(host, port, vec![tlsa_for(&own, 3)], Validation::Secure);
    let (stream, excepted) = dane_connect(host, port).expect("DANE-EE vouches");
    assert!(!excepted);
    assert_eq!(hello(stream), "hello\n");
    // Another key published: refused, whatever else trusts the server.
    let other = make("dane", &["ee.dane.test"], false, None, -1, 30);
    publish(host, port, vec![tlsa_for(&other, 3)], Validation::Secure);
    let error = dane_connect(host, port).expect_err("refused");
    assert!(
        matches!(&error, TlsError::Dane { bogus: false, .. }),
        "{error}"
    );
    assert!(error.to_string().contains("DANE"), "{error}");
    let mut s = Settings::default();
    s.add_exception(host, port, &own.der()).unwrap();
    let excepted = active(s);
    let error = connect_with(
        &excepted,
        &connector_for(&excepted, false).unwrap(),
        host,
        port,
        Upgrade::None,
        tcp(port),
        true,
    )
    .expect_err("an exception doesn't override DANE");
    assert!(matches!(error, TlsError::Dane { .. }), "{error}");
    // Bogus: refused before the handshake.
    publish(host, port, vec![], Validation::Bogus);
    let error = dane_connect(host, port).expect_err("refused");
    assert!(
        matches!(error, TlsError::Dane { bogus: true, .. }),
        "{error}"
    );
    // Unsigned records are anyone's: verified as usual (and refused).
    publish(host, port, vec![tlsa_for(&own, 3)], Validation::Insecure);
    assert!(matches!(
        dane_connect(host, port),
        Err(TlsError::Handshake { .. })
    ));
}

/// RFC 7671 §5.2: a DANE-TA record names the authority that issued the
/// server's certificate, which must be for the server's name; a chain
/// that only shows the authority, beside a certificate it didn't issue,
/// is refused. PKIX-EE needs the usual verification too.
#[test]
fn dane_ta_and_pkix_records_need_the_chain_they_name() {
    use crate::sync::auth::Validation;
    let root = make("Dane Root", &[], true, None, -1, 365);
    let leaf = make("ta", &["ta.dane.test"], false, Some(&root), -1, 30);
    let server = Server::start(acceptor(&leaf, &[&root]), Speaks::Hello);
    let host = "ta.dane.test";
    publish(
        host,
        server.port,
        vec![tlsa_for(&root, 2)],
        Validation::Secure,
    );
    let (stream, _) = dane_connect(host, server.port).expect("issued by the authority");
    assert_eq!(hello(stream), "hello\n");
    // The same authority and chain, under another name: refused.
    publish(
        "other.dane.test",
        server.port,
        vec![tlsa_for(&root, 2)],
        Validation::Secure,
    );
    assert!(matches!(
        dane_connect("other.dane.test", server.port),
        Err(TlsError::Dane { .. })
    ));
    // The authority shown, but beside a certificate it didn't issue.
    let forged = make("ta", &["forged.dane.test"], false, None, -1, 30);
    let impostor = Server::start(acceptor(&forged, &[&root]), Speaks::Hello);
    publish(
        "forged.dane.test",
        impostor.port,
        vec![tlsa_for(&root, 2)],
        Validation::Secure,
    );
    assert!(matches!(
        dane_connect("forged.dane.test", impostor.port),
        Err(TlsError::Dane { .. })
    ));
    // PKIX-EE: the right key, but the chain doesn't verify as usual (its
    // root isn't trusted here).
    publish(
        host,
        server.port,
        vec![tlsa_for(&leaf, 1)],
        Validation::Secure,
    );
    assert!(dane_connect(host, server.port).is_err());
    // With the root trusted, it does.
    let mut s = Settings::default();
    s.add_authorities(&root.pem(), true, false).unwrap();
    let trusted = active(s);
    let (stream, _) = connect_with(
        &trusted,
        &connector_for(&trusted, false).unwrap(),
        host,
        server.port,
        Upgrade::None,
        tcp(server.port),
        true,
    )
    .expect("PKIX-EE with the usual verification");
    assert_eq!(hello(stream), "hello\n");
}

/// A DANE-TA record holding `made` whole: its certificate (selector 0) or
/// its public key (selector 1), matching type 0.
fn tlsa_whole(made: &Made, selector: u8) -> crate::sync::dane::Record {
    let der = made.der();
    let data = match selector {
        0 => der,
        _ => {
            let (_, cert) = x509_parser::parse_x509_certificate(&der).unwrap();
            cert.tbs_certificate.subject_pki.raw.to_vec()
        }
    };
    crate::sync::dane::Record {
        tlsa: crate::sync::auth::Tlsa {
            usage: 2,
            selector,
            matching: 0,
        },
        data,
    }
}

/// RFC 7671 §5.2.2: an authority its DANE-TA record holds whole (its
/// certificate or its key) vouches for a server that doesn't show it; one
/// named by a hash must be shown.
#[test]
fn dane_ta_authorities_held_whole_need_not_be_shown() {
    use crate::sync::auth::Validation;
    let root = make("Unshown Root", &[], true, None, -1, 365);
    let leaf = make("whole", &["whole.dane.test"], false, Some(&root), -1, 30);
    let server = Server::start(acceptor(&leaf, &[]), Speaks::Hello);
    let host = "whole.dane.test";
    for selector in [0, 1] {
        publish(
            host,
            server.port,
            vec![tlsa_whole(&root, selector)],
            Validation::Secure,
        );
        let (stream, _) =
            dane_connect(host, server.port).unwrap_or_else(|e| panic!("selector {selector}: {e}"));
        assert_eq!(hello(stream), "hello\n");
    }
    // By its hash: not shown, so nothing to match.
    publish(
        host,
        server.port,
        vec![tlsa_for(&root, 2)],
        Validation::Secure,
    );
    assert!(matches!(
        dane_connect(host, server.port),
        Err(TlsError::Dane { .. })
    ));
    // Another authority's key: refused.
    let other = make("Other Root", &[], true, None, -1, 365);
    publish(
        host,
        server.port,
        vec![tlsa_whole(&other, 1)],
        Validation::Secure,
    );
    assert!(matches!(
        dane_connect(host, server.port),
        Err(TlsError::Dane { .. })
    ));
}

/// RFC 7671 §7: a name whose signed CNAME leads elsewhere is held to the
/// records there, and the certificate may be for the name it leads to.
#[test]
fn dane_follows_signed_cnames() {
    use crate::sync::auth::Validation;
    let root = make("Cname Root", &[], true, None, -1, 365);
    let leaf = make(
        "target",
        &["target.cname-dane.test"],
        false,
        Some(&root),
        -1,
        30,
    );
    let server = Server::start(acceptor(&leaf, &[&root]), Speaks::Hello);
    crate::sync::dane::FAKE_CNAMES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((
            "alias.cname-dane.test".into(),
            "target.cname-dane.test".into(),
        ));
    publish(
        "target.cname-dane.test",
        server.port,
        vec![tlsa_for(&root, 2)],
        Validation::Secure,
    );
    crate::sync::dane::forget("alias.cname-dane.test", server.port);
    let (stream, _) =
        dane_connect("alias.cname-dane.test", server.port).expect("for the name it leads to");
    assert_eq!(hello(stream), "hello\n");
}

fn get_named(client: &reqwest::blocking::Client, host: &str, port: u16) -> Result<String, String> {
    client
        .get(format!("https://{host}:{port}/"))
        .send()
        .and_then(|r| r.text())
        .map_err(|e| super::http::chain_text_for_tests(&e))
}

/// Web clients for the account's servers are held to DANE too: DANE-EE
/// lets a self-signed server through without a second handshake where the
/// client checks connections itself; records naming another key refuse
/// even a server that verifies as usual; bogus ones refuse.
#[test]
fn web_clients_are_held_to_dane() {
    use crate::sync::auth::Validation;
    let own = make("web", &["ee.web-dane.test"], false, None, -1, 30);
    let self_signed = Server::start(acceptor(&own, &[]), Speaks::Http);
    let root = make("Web Root", &[], true, None, -1, 365);
    let leaf = make("web", &["ta.web-dane.test"], false, Some(&root), -1, 30);
    let verified = Server::start(acceptor(&leaf, &[]), Speaks::Http);
    let local = |port| std::net::SocketAddr::from(([127, 0, 0, 1], port));
    // An exception elsewhere: connections are checked by the layer.
    let elsewhere = make("x", &["x.test"], false, None, -1, 30);
    let mut s = Settings::default();
    s.add_exception("x.test", 1, &elsewhere.der()).unwrap();
    s.add_authorities(&root.pem(), true, false).unwrap();
    let settings = active(s);
    let usual = connector_for(&settings, false).unwrap();
    let client = super::http::client_with(usual.clone(), settings.clone())
        .resolve("ee.web-dane.test", local(self_signed.port))
        .resolve("ta.web-dane.test", local(verified.port))
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap();
    publish(
        "ee.web-dane.test",
        self_signed.port,
        vec![tlsa_for(&own, 3)],
        Validation::Secure,
    );
    assert_eq!(
        get_named(&client, "ee.web-dane.test", self_signed.port).unwrap(),
        "ok"
    );
    assert_eq!(
        self_signed.secured.load(Ordering::SeqCst),
        1,
        "no second handshake"
    );
    let other = make("web", &["ee.web-dane.test"], false, None, -1, 30);
    publish(
        "ee.web-dane.test",
        self_signed.port,
        vec![tlsa_for(&other, 3)],
        Validation::Secure,
    );
    let error = get_named(&client, "ee.web-dane.test", self_signed.port).unwrap_err();
    assert!(error.contains("DANE"), "{error}");
    // Verified as usual, without exceptions: still held to the records.
    let plain = super::http::client_with(
        usual,
        active({
            let mut s = Settings::default();
            s.add_authorities(&root.pem(), true, false).unwrap();
            s
        }),
    )
    .resolve("ta.web-dane.test", local(verified.port))
    .timeout(Duration::from_secs(10))
    .build()
    .unwrap();
    publish(
        "ta.web-dane.test",
        verified.port,
        vec![tlsa_for(&other, 3)],
        Validation::Secure,
    );
    let error = get_named(&plain, "ta.web-dane.test", verified.port).unwrap_err();
    assert!(error.contains("DANE"), "{error}");
    // DANE-TA naming the authority, which the server doesn't show: the
    // chain is had from another connection, the certificate checked
    // against it.
    publish(
        "ta.web-dane.test",
        verified.port,
        vec![tlsa_for(&root, 2)],
        Validation::Secure,
    );
    let error = get_named(&plain, "ta.web-dane.test", verified.port).unwrap_err();
    assert!(error.contains("DANE"), "not shown: {error}");
    publish(
        "ta.web-dane.test",
        verified.port,
        vec![tlsa_whole(&root, 1)],
        Validation::Secure,
    );
    assert_eq!(
        get_named(&plain, "ta.web-dane.test", verified.port).unwrap(),
        "ok"
    );
    publish("ta.web-dane.test", verified.port, vec![], Validation::Bogus);
    let error = get_named(&plain, "ta.web-dane.test", verified.port).unwrap_err();
    assert!(error.contains("DANE"), "{error}");
}
