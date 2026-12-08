//! Certificates as Settings → Network → Certificates takes and shows them:
//! read from PEM, DER or PKCS#7 (`.p7b`) files, described (subject,
//! issuer, validity, fingerprint), and matched against a server's name.
use anyhow::{Result, bail, ensure};
use sha2::Digest;
use std::net::IpAddr;

/// The largest certificate taken. Real ones are a few kilobytes; this
/// leaves room for long name lists without letting a file fill memory.
pub(crate) const MAX_CERT: usize = 64 * 1024;
/// The most certificates read from one file (a bundle of authorities).
pub(crate) const MAX_PER_FILE: usize = 256;

/// What a certificate says about itself, read from its DER.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertInfo {
    /// Its common name, or the whole subject where it has none.
    pub subject: String,
    /// The whole subject (RFC 4514).
    pub subject_dn: String,
    /// The issuer's common name, or the whole issuer.
    pub issuer: String,
    pub issuer_dn: String,
    /// Valid from and until (Unix seconds).
    pub not_before: i64,
    pub not_after: i64,
    /// SHA-256 of the DER: the fingerprint exceptions are kept by.
    pub sha256: [u8; 32],
    /// It says it is a certificate authority (basic constraints, cA).
    pub ca: bool,
    /// Its issuer is its subject: a root, or a server's self-signed one.
    pub self_issued: bool,
    /// The names it is for: DNS names and IP addresses (subject
    /// alternative names), lowercase.
    pub names: Vec<String>,
    /// Its serial number, hex.
    pub serial: String,
}

/// Whether `der` is a certificate OpenSSL never takes as an authority,
/// so that standing as a root it vouches for itself alone: version 3, not
/// `cA` in its basic constraints, without `keyCertSign` in its key usage,
/// and without Netscape's certificate type. A version 1 certificate (no
/// extensions) that is self-signed, or a version 3 one without basic
/// constraints whose key usage allows signing certificates, OpenSSL takes
/// as one (its `check_ca`), able to sign a certificate for any server.
pub fn cannot_sign_certificates(der: &[u8]) -> bool {
    use x509_parser::oid_registry::Oid;
    let Ok((rest, cert)) = x509_parser::parse_x509_certificate(der) else {
        return false;
    };
    if !rest.is_empty() || cert.version() != x509_parser::x509::X509Version::V3 {
        return false;
    }
    let netscape_type = Oid::from(&[2, 16, 840, 1, 113_730, 1, 1]).expect("a valid OID");
    let Ok(constraints) = cert.basic_constraints() else {
        return false;
    };
    let Ok(usage) = cert.key_usage() else {
        return false;
    };
    !constraints.is_some_and(|b| b.value.ca)
        && !usage.is_some_and(|u| u.value.key_cert_sign())
        && !cert.extensions().iter().any(|e| e.oid == netscape_type)
}

impl CertInfo {
    /// Reads `der`. Fails on anything that isn't one whole certificate.
    pub fn parse(der: &[u8]) -> Result<Self> {
        ensure!(
            !der.is_empty() && der.len() <= MAX_CERT,
            t!("trust-not-a-certificate")
        );
        let (rest, cert) = x509_parser::parse_x509_certificate(der)
            .map_err(|_| anyhow::anyhow!(t!("trust-not-a-certificate")))?;
        ensure!(rest.is_empty(), t!("trust-not-a-certificate"));
        let common_name = |name: &x509_parser::x509::X509Name| {
            name.iter_common_name()
                .next()
                .and_then(|cn| cn.as_str().ok())
                .map(|cn| clean(cn, 256))
                .filter(|cn| !cn.is_empty())
                .unwrap_or_else(|| clean(&name.to_string(), 512))
        };
        let names = cert
            .subject_alternative_name()
            .ok()
            .flatten()
            .map(|san| {
                san.value
                    .general_names
                    .iter()
                    .filter_map(|n| match n {
                        x509_parser::extensions::GeneralName::DNSName(d) => {
                            Some(clean(d, 255).trim_end_matches('.').to_ascii_lowercase())
                        }
                        x509_parser::extensions::GeneralName::IPAddress(ip) => {
                            ip_from_bytes(ip).map(|ip| ip.to_string())
                        }
                        _ => None,
                    })
                    .take(512)
                    .collect()
            })
            .unwrap_or_default();
        let ca = cert
            .basic_constraints()
            .ok()
            .flatten()
            .is_some_and(|b| b.value.ca);
        Ok(Self {
            subject: common_name(cert.subject()),
            subject_dn: clean(&cert.subject().to_string(), 1024),
            issuer: common_name(cert.issuer()),
            issuer_dn: clean(&cert.issuer().to_string(), 1024),
            not_before: cert.validity().not_before.timestamp(),
            not_after: cert.validity().not_after.timestamp(),
            sha256: sha256(der),
            ca,
            self_issued: cert.subject().as_raw() == cert.issuer().as_raw(),
            names,
            serial: clean(&cert.raw_serial_as_string(), 128),
        })
    }
    /// The fingerprint as people compare it: pairs of hex digits.
    pub fn fingerprint(&self) -> String {
        colon_hex(&self.sha256)
    }
    /// Whether it is valid at `now` (Unix seconds).
    pub fn current_at(&self, now: i64) -> bool {
        self.not_before <= now && now <= self.not_after
    }
    /// Whether it is for `host` (RFC 6125 §6): one of its DNS names, a
    /// leftmost `*` standing for one label, or its IP address; its common
    /// name only where it names no DNS names at all.
    pub fn matches_host(&self, host: &str) -> bool {
        let host = normalize_host(host);
        if host.is_empty() {
            return false;
        }
        if let Ok(ip) = host.parse::<IpAddr>() {
            return self
                .names
                .iter()
                .any(|n| n.parse::<IpAddr>().is_ok_and(|n| n == ip));
        }
        let dns: Vec<&str> = self
            .names
            .iter()
            .filter(|n| n.parse::<IpAddr>().is_err())
            .map(String::as_str)
            .collect();
        if dns.is_empty() {
            let cn = self.subject.trim_end_matches('.').to_ascii_lowercase();
            return name_matches(&cn, &host);
        }
        dns.iter().any(|pattern| name_matches(pattern, &host))
    }
}

/// Whether the DNS name `pattern` (from a certificate) covers `host`.
fn name_matches(pattern: &str, host: &str) -> bool {
    let pattern = idna::domain_to_ascii(pattern).unwrap_or_else(|_| pattern.to_owned());
    if let Some(rest) = pattern.strip_prefix("*.") {
        // A wildcard covers exactly one label, and never a public suffix
        // alone ("*.com") or a name with fewer than two labels after it.
        if !rest.contains('.') || rest.contains('*') {
            return false;
        }
        return host
            .split_once('.')
            .is_some_and(|(first, after)| !first.is_empty() && after == rest);
    }
    !pattern.contains('*') && pattern == host
}

/// `host` as names are compared: trimmed, without brackets or a trailing
/// dot, lowercase, international names in their ASCII form.
pub fn normalize_host(host: &str) -> String {
    let bare = host
        .trim()
        .trim_matches(['[', ']'])
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if bare.parse::<IpAddr>().is_ok() {
        return bare;
    }
    idna::domain_to_ascii(&bare).unwrap_or(bare)
}

/// Whether `host` (normalized) could be a server's name or address.
pub fn valid_host(host: &str) -> bool {
    if host.parse::<IpAddr>().is_ok() {
        return true;
    }
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

fn ip_from_bytes(bytes: &[u8]) -> Option<IpAddr> {
    match bytes.len() {
        4 => Some(IpAddr::from(<[u8; 4]>::try_from(bytes).ok()?)),
        16 => Some(IpAddr::from(<[u8; 16]>::try_from(bytes).ok()?)),
        _ => None,
    }
}

/// Text from a certificate as shown: control characters out (a name can
/// hold anything), at most `max` characters.
fn clean(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

pub(crate) fn sha256(der: &[u8]) -> [u8; 32] {
    sha2::Sha256::digest(der).into()
}

pub(crate) fn colon_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// The certificates in a file: PEM (any number, `CERTIFICATE` or
/// OpenSSL's `TRUSTED CERTIFICATE`), PKCS#7 (`.p7b`/`.p7c`, PEM or DER), or
/// one DER certificate. Each is checked to read as a certificate.
pub fn read_certificates(data: &[u8]) -> Result<Vec<Vec<u8>>> {
    let looks_pem = data.windows(11).any(|w| w == b"-----BEGIN ");
    let mut found = Vec::new();
    if looks_pem {
        for pem in x509_parser::pem::Pem::iter_from_buffer(data) {
            let Ok(pem) = pem else { break };
            match pem.label.as_str() {
                "CERTIFICATE" | "X509 CERTIFICATE" => found.push(pem.contents),
                // A certificate followed by OpenSSL's trust settings.
                "TRUSTED CERTIFICATE" => {
                    if let Ok((rest, _)) = x509_parser::parse_x509_certificate(&pem.contents) {
                        let len = pem.contents.len() - rest.len();
                        found.push(pem.contents[..len].to_vec());
                    }
                }
                "PKCS7" => found.extend(pkcs7(&pem.contents)?),
                _ => {}
            }
            ensure!(
                found.len() <= MAX_PER_FILE,
                t!("trust-too-many-in-file", n = MAX_PER_FILE)
            );
        }
    } else if x509_parser::parse_x509_certificate(data).is_ok_and(|(rest, _)| rest.is_empty()) {
        found.push(data.to_vec());
    } else {
        found.extend(pkcs7(data)?);
    }
    ensure!(!found.is_empty(), t!("trust-no-certificates-in-file"));
    ensure!(
        found.len() <= MAX_PER_FILE,
        t!("trust-too-many-in-file", n = MAX_PER_FILE)
    );
    for der in &found {
        CertInfo::parse(der)?;
    }
    Ok(found)
}

/// The certificates a PKCS#7 bundle carries.
fn pkcs7(der: &[u8]) -> Result<Vec<Vec<u8>>> {
    let Ok(p7) = openssl::pkcs7::Pkcs7::from_der(der) else {
        bail!(t!("trust-no-certificates-in-file"));
    };
    let mut out = Vec::new();
    if let Some(certs) = p7.signed().and_then(|s| s.certificates()) {
        for cert in certs.iter().take(MAX_PER_FILE + 1) {
            out.push(cert.to_der()?);
        }
    }
    Ok(out)
}
