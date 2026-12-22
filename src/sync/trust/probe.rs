//! Looking at a server's certificate (Settings → Network → Certificates →
//! Examine): the certificates it shows, what's wrong with them, and
//! whether Picacho accepts it now. Nothing is sent but what reaching TLS
//! takes (STARTTLS), and no credentials.
use super::{Active, CertInfo};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};

/// How a connection gets to TLS: from its first byte, or by a protocol's
/// STARTTLS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Upgrade {
    /// TLS from the first byte (IMAPS, POP3S, submissions, HTTPS, LDAPS).
    #[default]
    None,
    /// IMAP's STARTTLS (RFC 3501 §6.2.1).
    Imap,
    /// POP3's STLS (RFC 2595 §4).
    Pop,
    /// SMTP's STARTTLS (RFC 3207).
    Smtp,
    /// ManageSieve's STARTTLS (RFC 5804 §2.2).
    Sieve,
    /// LDAP's StartTLS (RFC 4511 §4.14).
    Ldap,
}

impl Upgrade {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Imap,
        Self::Pop,
        Self::Smtp,
        Self::Sieve,
        Self::Ldap,
    ];
    /// The proxy's service for a connection reached this way.
    fn service(self, port: u16) -> crate::sync::proxy::Service {
        use crate::sync::proxy::Service;
        match self {
            Self::Imap => Service::Imap,
            Self::Pop => Service::Pop,
            Self::Smtp => Service::Smtp,
            Self::Sieve => Service::Sieve,
            Self::Ldap => Service::Ldap,
            Self::None => match port {
                993 => Service::Imap,
                995 => Service::Pop,
                465 => Service::Smtp,
                636 => Service::Ldap,
                _ => Service::Web,
            },
        }
    }
    /// Its name in Settings.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => t!("trust-upgrade-none"),
            Self::Imap => t!("trust-upgrade-imap"),
            Self::Pop => t!("trust-upgrade-pop"),
            Self::Smtp => t!("trust-upgrade-smtp"),
            Self::Sieve => t!("trust-upgrade-sieve"),
            Self::Ldap => t!("trust-upgrade-ldap"),
        }
    }
}

/// What's wrong with a server's certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    Expired,
    NotYetValid,
    /// It vouches for itself, and no one trusted vouches for it.
    SelfSigned,
    /// It was issued by an authority not trusted here (or the server
    /// didn't send the authorities in between).
    UnknownIssuer,
    /// It is for other names than the server's.
    NameMismatch,
    /// Something else OpenSSL found.
    Other(String),
}

impl Problem {
    pub fn message(&self) -> String {
        match self {
            Self::Expired => t!("trust-problem-expired").into(),
            Self::NotYetValid => t!("trust-problem-not-yet-valid").into(),
            Self::SelfSigned => t!("trust-problem-self-signed").into(),
            Self::UnknownIssuer => t!("trust-problem-unknown-issuer").into(),
            Self::NameMismatch => t!("trust-problem-name-mismatch").into(),
            Self::Other(e) => t!("trust-problem-other", error = e.as_str()),
        }
    }
}

/// Why Picacho accepts a server's certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acceptance {
    /// It verifies: the system's roots or an authority trusted here.
    Verified,
    /// An exception accepts it.
    Exception,
}

/// What looking at a server's certificate found.
#[derive(Clone, Debug)]
pub struct Probe {
    /// Normalized.
    pub host: String,
    pub port: u16,
    pub upgrade: Upgrade,
    /// The certificates the server showed, its own first.
    pub chain: Vec<(Vec<u8>, CertInfo)>,
    pub problems: Vec<Problem>,
    /// Whether a connection now would be accepted, and why; or why not.
    pub acceptance: Result<Acceptance, String>,
    /// The protocol version ("TLS 1.3") and cipher suite (OpenSSL's name
    /// for it) the look's own handshake settled on.
    pub version: Option<String>,
    pub cipher: Option<String>,
}

impl Probe {
    /// The server's own certificate.
    pub fn leaf(&self) -> &(Vec<u8>, CertInfo) {
        &self.chain[0]
    }
    /// The authority furthest up the chain the server showed, for trusting
    /// it rather than this one server: the root where it sent one.
    pub fn authority(&self) -> Option<&(Vec<u8>, CertInfo)> {
        self.chain.iter().skip(1).rev().find(|(_, info)| info.ca)
    }
}

/// The most certificates kept from a chain.
const MAX_CHAIN: usize = 10;
/// The longest line read before TLS, and the most lines.
const MAX_LINE: usize = 8192;
const MAX_LINES: usize = 200;

/// Looks at `host`:`port`'s certificate, reaching TLS by `upgrade`.
/// Blocks: two connections, through the proxy Settings → Network names.
pub fn probe(host: &str, port: u16, upgrade: Upgrade) -> Result<Probe> {
    let tls = super::connector()?;
    probe_with(&super::current(), &tls, host, port, upgrade)
}

pub(super) fn probe_with(
    active: &Active,
    tls: &native_tls::TlsConnector,
    host: &str,
    port: u16,
    upgrade: Upgrade,
) -> Result<Probe> {
    let host = super::check_target(host, port)?;
    let open = || -> Result<crate::sync::wire::Wire> {
        let mut wire = crate::sync::imap::tcp(upgrade.service(port), &host, port)?;
        starttls(&mut wire, upgrade)?;
        Ok(wire)
    };
    // A web server is looked at as web clients connect to it: its name
    // hidden where its records say how.
    let web = upgrade.service(port) == crate::sync::proxy::Service::Web;
    let hidden = web
        .then(|| {
            super::ech::connect_blocking(&host, port, tls, |stream| fetch_hidden(&host, stream))
        })
        .flatten();
    let hides = hidden.is_some();
    let Fetched {
        chain,
        version,
        cipher,
    } = match hidden {
        Some(fetched) => fetched?,
        None => fetch_chain(&host, open()?)?,
    };
    let problems = diagnose(active, &host, &chain);
    let accepted = |excepted: bool| {
        if excepted {
            Acceptance::Exception
        } else {
            Acceptance::Verified
        }
    };
    let refused = |e: super::TlsError| match e {
        // The hint points at the page already open.
        super::TlsError::Handshake { error, .. } => error,
        e => e.to_string(),
    };
    // Not noted as a problem: it is being looked at.
    let again = hides
        .then(|| {
            super::ech::connect_blocking(&host, port, tls, |stream| {
                super::connect_with(active, tls, &host, port, upgrade, stream, false)
            })
        })
        .flatten();
    let acceptance = match again {
        Some(made) => made
            .map(|(_, e)| accepted(e))
            .map_err(|e| match e.downcast() {
                Ok(e) => refused(e),
                Err(e) => format!("{e:#}"),
            }),
        // Its records changed in between: not shown its name after all.
        None if hides => Err(t!("trust-no-certificate").to_owned()),
        None => match open() {
            Ok(wire) => super::connect_with(active, tls, &host, port, upgrade, wire, false)
                .map(|(_, e)| accepted(e))
                .map_err(refused),
            Err(e) => Err(format!("{e:#}")),
        },
    };
    // Looked at: the problem is in front of the person now.
    if acceptance.is_ok() {
        super::forget_recent(&host, port);
    }
    Ok(Probe {
        host,
        port,
        upgrade,
        chain,
        problems,
        acceptance,
        version,
        cipher,
    })
}

/// What `fetch_chain` saw.
struct Fetched {
    chain: Vec<(Vec<u8>, CertInfo)>,
    version: Option<String>,
    cipher: Option<String>,
}

/// The certificates the server shows, without verifying them, and the
/// version and cipher suite the handshake settled on.
fn fetch_chain<S>(host: &str, stream: S) -> Result<Fetched>
where
    S: Read + Write + std::fmt::Debug,
{
    use openssl::ssl::{SslConnector, SslMethod, SslVerifyMode, SslVersion};
    let mut builder = SslConnector::builder(SslMethod::tls_client())?;
    builder.set_verify(SslVerifyMode::NONE);
    builder.set_min_proto_version(Some(SslVersion::TLS1_2))?;
    let connector = builder.build();
    let mut config = connector.configure()?;
    config.set_verify_hostname(false);
    let ip = host.parse::<std::net::IpAddr>().is_ok();
    config.set_use_server_name_indication(!ip);
    let secured = config
        .connect(host, stream)
        .map_err(|e| anyhow::anyhow!(t!("trust-handshake-failed", error = e.to_string())))?;
    let ssl = secured.ssl();
    let version = ssl.version2().map(|v| {
        match v {
            SslVersion::TLS1_3 => "TLS 1.3",
            SslVersion::TLS1_2 => "TLS 1.2",
            SslVersion::TLS1_1 => "TLS 1.1",
            SslVersion::TLS1 => "TLS 1.0",
            SslVersion::SSL3 => "SSL 3.0",
            _ => "TLS",
        }
        .to_owned()
    });
    let cipher = ssl
        .current_cipher()
        .map(|c| crate::sync::health::clip(c.name(), 96))
        .filter(|c| !c.is_empty() && c != "(NONE)");
    let leaf = ssl
        .peer_certificate()
        .context(t!("trust-no-certificate"))?
        .to_der()?;
    let mut chain = vec![(leaf.clone(), CertInfo::parse(&leaf)?)];
    if let Some(stack) = ssl.peer_cert_chain() {
        for cert in stack.iter() {
            if chain.len() >= MAX_CHAIN {
                break;
            }
            let der = cert.to_der()?;
            if chain.iter().any(|(d, _)| *d == der) {
                continue;
            }
            if let Ok(info) = CertInfo::parse(&der) {
                chain.push((der, info));
            }
        }
    }
    Ok(Fetched {
        chain,
        version,
        cipher,
    })
}

/// `fetch_chain` with the connectors that hide a server's name (`ech`).
#[allow(clippy::disallowed_methods, reason = "trust::connect's own handshake")]
fn fetch_hidden(host: &str, stream: std::net::TcpStream) -> Result<Fetched, super::TlsError> {
    let failed = |error: String| super::TlsError::Handshake {
        error,
        certificate: false,
    };
    let secured = super::unverified()
        .map_err(|e| failed(e.to_string()))?
        .connect(host, stream)
        .map_err(|e| failed(t!("trust-handshake-failed", error = e.to_string())))?;
    let mut chain: Vec<(Vec<u8>, CertInfo)> = Vec::new();
    for der in super::peer_chain(&secured).into_iter().take(MAX_CHAIN) {
        match CertInfo::parse(&der) {
            Ok(info) => chain.push((der, info)),
            Err(e) if chain.is_empty() => return Err(failed(e.to_string())),
            Err(_) => {}
        }
    }
    if chain.is_empty() {
        return Err(super::TlsError::NoCertificate);
    }
    Ok(Fetched {
        chain,
        version: secured
            .negotiated_protocol()
            .ok()
            .flatten()
            .map(|v| crate::sync::health::version_name(v).to_owned()),
        cipher: secured
            .negotiated_cipher()
            .ok()
            .flatten()
            .map(|c| crate::sync::health::clip(&c, 96)),
    })
}

/// The system's roots, as OpenSSL takes them. Read once.
fn system_roots() -> &'static [openssl::x509::X509] {
    static ROOTS: std::sync::OnceLock<Vec<openssl::x509::X509>> = std::sync::OnceLock::new();
    ROOTS.get_or_init(|| {
        rustls_native_certs::load_native_certs()
            .certs
            .iter()
            .filter_map(|der| openssl::x509::X509::from_der(der.as_ref()).ok())
            .collect()
    })
}

/// Whether `chain` (DER, the server's own first) verifies for `host` as a
/// server's would with the usual settings (`diagnose` finds nothing
/// wrong): for DANE's PKIX records on a connection whose handshake didn't
/// verify (`super::handshake`).
pub(super) fn verifies(active: &Active, host: &str, chain: &[Vec<u8>]) -> bool {
    let parsed: Option<Vec<(Vec<u8>, CertInfo)>> = chain
        .iter()
        .take(MAX_CHAIN)
        .map(|der| CertInfo::parse(der).ok().map(|info| (der.clone(), info)))
        .collect();
    match parsed {
        Some(parsed) if !parsed.is_empty() => diagnose(active, host, &parsed).is_empty(),
        _ => false,
    }
}

/// What's wrong with `chain` for `host`, checked as a server's certificate
/// against the system's roots and the authorities trusted for connections.
/// Dates and the name are checked on their own, so each problem shows.
fn diagnose(active: &Active, host: &str, chain: &[(Vec<u8>, CertInfo)]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let leaf = &chain[0].1;
    let now = super::now();
    if leaf.not_after < now {
        problems.push(Problem::Expired);
    } else if leaf.not_before > now {
        problems.push(Problem::NotYetValid);
    }
    if let Some(problem) = chain_problem(active, chain) {
        problems.push(problem);
    }
    if !leaf.matches_host(host) {
        problems.push(Problem::NameMismatch);
    }
    problems
}

fn chain_problem(active: &Active, chain: &[(Vec<u8>, CertInfo)]) -> Option<Problem> {
    use openssl::x509::store::X509StoreBuilder;
    use openssl::x509::verify::X509VerifyFlags;
    use openssl::x509::{X509, X509PurposeId, X509StoreContext};
    let check = || -> Result<Option<Problem>> {
        let mut builder = X509StoreBuilder::new()?;
        let _ = builder.set_default_paths();
        for root in system_roots() {
            let _ = builder.add_cert(root.clone());
        }
        for a in active.connection_authorities() {
            let _ = builder.add_cert(X509::from_der(&a.der)?);
        }
        builder.set_flags(X509VerifyFlags::NO_CHECK_TIME)?;
        builder.set_purpose(X509PurposeId::SSL_SERVER)?;
        let store = builder.build();
        let leaf = X509::from_der(&chain[0].0)?;
        let mut rest = openssl::stack::Stack::new()?;
        for (der, _) in &chain[1..] {
            rest.push(X509::from_der(der)?)?;
        }
        let mut context = X509StoreContext::new()?;
        let error = context.init(&store, &leaf, &rest, |c| {
            Ok(if c.verify_cert()? {
                None
            } else {
                Some(c.error())
            })
        })?;
        Ok(error.map(|e| match e.as_raw() {
            // X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT
            18 => Problem::SelfSigned,
            // SELF_SIGNED_CERT_IN_CHAIN, UNABLE_TO_GET_ISSUER_CERT(_LOCALLY),
            // UNABLE_TO_VERIFY_LEAF_SIGNATURE
            2 | 19 | 20 | 21 => Problem::UnknownIssuer,
            _ => Problem::Other(e.error_string().to_owned()),
        }))
    };
    check().unwrap_or_else(|e| Some(Problem::Other(e.to_string())))
}

/// Reaches TLS on `stream` by `upgrade`'s protocol. Refuses anything the
/// server sends past the protocol's answer: it could be an attacker's,
/// injected before encryption.
fn starttls<S: Read + Write>(stream: &mut S, upgrade: Upgrade) -> Result<()> {
    match upgrade {
        Upgrade::None => Ok(()),
        Upgrade::Ldap => ldap_starttls(stream),
        _ => {
            let mut reader = BufReader::new(stream);
            match upgrade {
                Upgrade::Imap => {
                    let greeting = line(&mut reader)?;
                    ensure!(
                        greeting.starts_with("* OK"),
                        t!("trust-starttls-refused", said = greeting.trim())
                    );
                    send(&mut reader, "p1 STARTTLS")?;
                    let said = until(&mut reader, |l| l.starts_with("p1 "))?;
                    ensure!(
                        said.starts_with("p1 OK"),
                        t!("trust-starttls-refused", said = said.trim())
                    );
                }
                Upgrade::Pop => {
                    let greeting = line(&mut reader)?;
                    ensure!(
                        greeting.starts_with("+OK"),
                        t!("trust-starttls-refused", said = greeting.trim())
                    );
                    send(&mut reader, "STLS")?;
                    let said = line(&mut reader)?;
                    ensure!(
                        said.starts_with("+OK"),
                        t!("trust-starttls-refused", said = said.trim())
                    );
                }
                Upgrade::Smtp => {
                    let greeting = smtp_reply(&mut reader)?;
                    ensure!(
                        greeting.starts_with("220"),
                        t!("trust-starttls-refused", said = greeting.trim())
                    );
                    send(&mut reader, "EHLO [127.0.0.1]")?;
                    let ehlo = smtp_reply(&mut reader)?;
                    ensure!(
                        ehlo.starts_with("250"),
                        t!("trust-starttls-refused", said = ehlo.trim())
                    );
                    send(&mut reader, "STARTTLS")?;
                    let said = smtp_reply(&mut reader)?;
                    ensure!(
                        said.starts_with("220"),
                        t!("trust-starttls-refused", said = said.trim())
                    );
                }
                Upgrade::Sieve => {
                    let ends = |l: &str| {
                        let upper = l.to_ascii_uppercase();
                        upper.starts_with("OK")
                            || upper.starts_with("NO")
                            || upper.starts_with("BYE")
                    };
                    let greeting = until(&mut reader, ends)?;
                    ensure!(
                        greeting.to_ascii_uppercase().starts_with("OK"),
                        t!("trust-starttls-refused", said = greeting.trim())
                    );
                    send(&mut reader, "STARTTLS")?;
                    let said = until(&mut reader, ends)?;
                    ensure!(
                        said.to_ascii_uppercase().starts_with("OK"),
                        t!("trust-starttls-refused", said = said.trim())
                    );
                }
                Upgrade::None | Upgrade::Ldap => unreachable!(),
            }
            ensure!(reader.buffer().is_empty(), t!("trust-data-before-tls"));
            Ok(())
        }
    }
}

fn send<S: Write>(reader: &mut BufReader<S>, command: &str) -> Result<()> {
    let stream = reader.get_mut();
    stream.write_all(command.as_bytes())?;
    stream.write_all(b"\r\n")?;
    stream.flush()?;
    Ok(())
}

/// One line, at most `MAX_LINE` bytes.
fn line<R: Read>(reader: &mut BufReader<R>) -> Result<String> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_LINE as u64 + 1)
        .read_until(b'\n', &mut bytes)?;
    ensure!(
        !bytes.is_empty() && bytes.len() <= MAX_LINE && bytes.ends_with(b"\n"),
        t!("trust-starttls-garbled")
    );
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Lines until one `ends`, which is returned.
fn until<R: Read>(reader: &mut BufReader<R>, ends: impl Fn(&str) -> bool) -> Result<String> {
    for _ in 0..MAX_LINES {
        let l = line(reader)?;
        if ends(&l) {
            return Ok(l);
        }
    }
    bail!(t!("trust-starttls-garbled"))
}

/// An SMTP reply, through its last line ("250 …" after "250-…").
fn smtp_reply<R: Read>(reader: &mut BufReader<R>) -> Result<String> {
    until(reader, |l| l.as_bytes().get(3) != Some(&b'-'))
}

/// LDAP's StartTLS extended operation (OID 1.3.6.1.4.1.1466.20037), and
/// its answer's result code.
fn ldap_starttls<S: Read + Write>(stream: &mut S) -> Result<()> {
    const OID: &[u8] = b"1.3.6.1.4.1.1466.20037";
    let mut request = vec![
        0x30,
        0x1d,
        0x02,
        0x01,
        0x01,
        0x77,
        0x18,
        0x80,
        OID.len() as u8,
    ];
    request.extend_from_slice(OID);
    stream.write_all(&request)?;
    stream.flush()?;
    // LDAPMessage ::= SEQUENCE { messageID, ExtendedResponse ... }, read
    // a byte at a time so nothing past it is taken from the stream.
    let mut byte = [0u8; 1];
    let mut next = |stream: &mut S| -> Result<u8> {
        stream.read_exact(&mut byte)?;
        Ok(byte[0])
    };
    ensure!(next(stream)? == 0x30, t!("trust-starttls-garbled"));
    let first = next(stream)?;
    let len = if first < 0x80 {
        first as usize
    } else {
        let count = (first & 0x7f) as usize;
        ensure!((1..=2).contains(&count), t!("trust-starttls-garbled"));
        let mut len = 0usize;
        for _ in 0..count {
            len = (len << 8) | next(stream)? as usize;
        }
        len
    };
    ensure!((8..=4096).contains(&len), t!("trust-starttls-garbled"));
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body)?;
    let code = ldap_result_code(&body).context(t!("trust-starttls-garbled"))?;
    ensure!(
        code == 0,
        t!(
            "trust-starttls-refused",
            said = format!("LDAP result {code}")
        )
    );
    Ok(())
}

/// The resultCode of an ExtendedResponse, given the LDAPMessage's body.
fn ldap_result_code(body: &[u8]) -> Option<u8> {
    // messageID INTEGER
    let (tag, id, rest) = tlv(body)?;
    if tag != 0x02 || id.is_empty() {
        return None;
    }
    // [APPLICATION 24] ExtendedResponse
    let (tag, response, _) = tlv(rest)?;
    if tag != 0x78 {
        return None;
    }
    let (tag, code, _) = tlv(response)?;
    (tag == 0x0a && code.len() == 1).then(|| code[0])
}

/// One BER tag, its value, and what follows.
fn tlv(data: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *data.first()?;
    let first = *data.get(1)?;
    let (len, start) = if first < 0x80 {
        (first as usize, 2)
    } else {
        let count = (first & 0x7f) as usize;
        if !(1..=2).contains(&count) {
            return None;
        }
        let mut len = 0usize;
        for i in 0..count {
            len = (len << 8) | *data.get(2 + i)? as usize;
        }
        (len, 2 + count)
    };
    let end = start.checked_add(len)?;
    Some((tag, data.get(start..end)?, data.get(end..)?))
}

#[cfg(test)]
pub(super) mod probe_tests {
    use super::*;

    #[test]
    fn ldap_answers_are_read() {
        // messageID 1, ExtendedResponse { resultCode success, "", "" }
        let ok = [
            0x02, 0x01, 0x01, 0x78, 0x07, 0x0a, 0x01, 0x00, 0x04, 0x00, 0x04, 0x00,
        ];
        assert_eq!(ldap_result_code(&ok), Some(0));
        let refused = [
            0x02, 0x01, 0x01, 0x78, 0x07, 0x0a, 0x01, 0x02, 0x04, 0x00, 0x04, 0x00,
        ];
        assert_eq!(ldap_result_code(&refused), Some(2));
        assert_eq!(ldap_result_code(&[0x02, 0x01]), None);
        assert_eq!(ldap_result_code(&[0x02, 0x01, 0x01, 0x61, 0x00]), None);
        assert_eq!(tlv(&[0x04, 0x85, 1, 1, 1, 1, 1]), None);
    }

    /// Each protocol's STARTTLS, against a scripted server: what's sent,
    /// and that anything sent early is refused.
    #[test]
    fn starttls_by_each_protocol() {
        struct Script {
            replies: std::io::Cursor<Vec<u8>>,
            sent: Vec<u8>,
        }
        impl Read for Script {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                self.replies.read(buf)
            }
        }
        impl Write for Script {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                self.sent.extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let run = |upgrade, replies: &str| {
            let mut s = Script {
                replies: std::io::Cursor::new(replies.as_bytes().to_vec()),
                sent: Vec::new(),
            };
            starttls(&mut s, upgrade).map(|_| String::from_utf8(s.sent).unwrap())
        };
        assert_eq!(
            run(Upgrade::Imap, "* OK ready\r\n* note\r\np1 OK go\r\n").unwrap(),
            "p1 STARTTLS\r\n"
        );
        assert!(run(Upgrade::Imap, "* OK ready\r\np1 NO\r\n").is_err());
        assert!(run(Upgrade::Imap, "* OK ready\r\np1 OK go\r\ninjected\r\n").is_err());
        assert_eq!(
            run(Upgrade::Pop, "+OK hi\r\n+OK go\r\n").unwrap(),
            "STLS\r\n"
        );
        assert!(run(Upgrade::Pop, "+OK hi\r\n-ERR no\r\n").is_err());
        assert_eq!(
            run(
                Upgrade::Smtp,
                "220-mx\r\n220 ready\r\n250-mx\r\n250 STARTTLS\r\n220 go\r\n"
            )
            .unwrap(),
            "EHLO [127.0.0.1]\r\nSTARTTLS\r\n"
        );
        assert!(run(Upgrade::Smtp, "220 ready\r\n250 ok\r\n454 no\r\n").is_err());
        assert_eq!(
            run(
                Upgrade::Sieve,
                "\"IMPLEMENTATION\" \"x\"\r\n\"STARTTLS\"\r\nOK\r\nOK \"go\"\r\n"
            )
            .unwrap(),
            "STARTTLS\r\n"
        );
        assert!(run(Upgrade::Sieve, "OK\r\nNO \"no\"\r\n").is_err());
        assert!(run(Upgrade::Imap, &"x".repeat(MAX_LINE + 10)).is_err());
        // LDAP: the request as RFC 4511 has it, and a success.
        let mut s = Script {
            replies: std::io::Cursor::new(vec![
                0x30, 0x0c, 0x02, 0x01, 0x01, 0x78, 0x07, 0x0a, 0x01, 0x00, 0x04, 0x00, 0x04, 0x00,
            ]),
            sent: Vec::new(),
        };
        starttls(&mut s, Upgrade::Ldap).unwrap();
        assert_eq!(s.sent.len(), 31);
        assert_eq!(
            &s.sent[..9],
            &[0x30, 0x1d, 0x02, 0x01, 0x01, 0x77, 0x18, 0x80, 0x16]
        );
    }

    #[test]
    fn the_authority_offered_is_the_furthest_up() {
        let info = |ca| CertInfo {
            subject: String::new(),
            subject_dn: String::new(),
            issuer: String::new(),
            issuer_dn: String::new(),
            not_before: 0,
            not_after: 0,
            sha256: [0; 32],
            ca,
            self_issued: false,
            names: Vec::new(),
            dns_names: Vec::new(),
            addresses: Vec::new(),
            serial: String::new(),
        };
        let mut probe = Probe {
            host: "h".into(),
            port: 1,
            upgrade: Upgrade::None,
            chain: vec![(vec![1], info(false))],
            problems: Vec::new(),
            acceptance: Ok(Acceptance::Verified),
            version: None,
            cipher: None,
        };
        assert!(probe.authority().is_none());
        probe.chain.push((vec![2], info(true)));
        probe.chain.push((vec![3], info(true)));
        assert_eq!(probe.authority().unwrap().0, vec![3]);
    }
}
