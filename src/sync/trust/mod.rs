//! Certificates Picacho trusts beyond the system's (Settings → Network →
//! Certificates), without changing the system's trust store:
//!
//! - **Certificate authorities** (a company's or a private root): taken as
//!   roots for Picacho's connections (`connections`), for S/MIME
//!   signatures (`smime`), or both. They are added to the system's roots,
//!   never replace them.
//! - **Server exceptions**: one server's (`host`:`port`) exact certificate,
//!   accepted although it doesn't verify (self-signed, expired, another
//!   name, an unknown issuer). An exception names the certificate by its
//!   SHA-256 fingerprint: a different certificate from that server, even a
//!   valid-looking one, is refused, and the exception covers no other
//!   server.
//!
//! Plain TLS connections (IMAP, POP3, SMTP, ManageSieve, LDAP, MTQP,
//! WebSockets) are secured through `connect`, which takes exceptions into
//! account. Web clients for the account's servers are built with
//! `http_client`, whose connector layer (`http`) checks each connection
//! before anything is sent on it. Other web clients get the authorities as
//! extra roots (`add_web_roots`). Where an account (or calendar or contacts
//! source) has a TLS client certificate, `Tls` carries it beside the
//! connector, presented under an exception as when verified as usual.
//!
//! A client certificate goes only to a server already verified within the
//! handshake (native-tls takes no verifying callback, so nothing can be
//! checked between the server's certificate and the client's): under an
//! exception, with the exception's certificate as the only root
//! (`ClientCert::anchored`), so a server showing any other is refused
//! before the certificate is sent. Such an exception's certificate must
//! then be able to stand as a root: self-signed and current.
//!
//! The settings are a preference in the database (`PREFERENCE`): they
//! belong to this computer and are never shared through settings sync,
//! which only takes the settings it lists.
//!
//! An organization's policy (`manage::policy`) may add authorities of its
//! own (`set_managed_authorities`): trusted beside the profile's, shown in
//! Settings, never saved in the database nor removable there.
mod cert;
pub(crate) mod ech;
mod http;
mod probe;
#[cfg(test)]
pub(in crate::sync) mod tests;

pub use cert::{CertInfo, normalize_host, read_certificates, valid_host};
pub(crate) use http::{
    http_client, http_client_provider, http_client_public, same_server_redirects, secure_redirects,
};
pub use probe::{Acceptance, Probe, Upgrade, probe};

use anyhow::{Result, bail, ensure};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// The preference the settings are saved under (JSON), in the database.
pub const PREFERENCE: &str = "network_trust";
/// The most authorities and exceptions kept.
pub const MAX_AUTHORITIES: usize = 64;
pub const MAX_EXCEPTIONS: usize = 256;
/// The largest file read for authorities.
pub const MAX_FILE: u64 = 4 * 1024 * 1024;
/// The most recent certificate problems remembered (`recent`).
const MAX_RECENT: usize = 16;
/// The longest error kept with one.
const MAX_ERROR: usize = 600;

/// A certificate authority trusted here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
    pub der: Vec<u8>,
    pub info: CertInfo,
    /// A root for Picacho's connections to servers.
    pub connections: bool,
    /// A root for S/MIME signers' certificates.
    pub smime: bool,
    /// When it was added (Unix seconds).
    pub added: i64,
}

/// A server's certificate accepted although it doesn't verify.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception {
    /// The server's name, normalized (`normalize_host`).
    pub host: String,
    pub port: u16,
    pub der: Vec<u8>,
    pub info: CertInfo,
    pub added: i64,
}

/// Everything trusted here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub authorities: Vec<Authority>,
    pub exceptions: Vec<Exception>,
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    authorities: Vec<SavedAuthority>,
    #[serde(default)]
    exceptions: Vec<SavedException>,
}
#[derive(Serialize, Deserialize)]
struct SavedAuthority {
    /// The certificate (DER, base64). Everything shown is read from it,
    /// not saved beside it.
    der: String,
    #[serde(default = "yes")]
    connections: bool,
    #[serde(default)]
    smime: bool,
    #[serde(default)]
    added: i64,
}
#[derive(Serialize, Deserialize)]
struct SavedException {
    host: String,
    port: u16,
    der: String,
    #[serde(default)]
    added: i64,
}
fn yes() -> bool {
    true
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn decode(b64: &str) -> Option<Vec<u8>> {
    let b64 = b64.trim();
    // Too long to decode to a certificate that fits: not decoded at all.
    if b64.len() > cert::MAX_CERT.div_ceil(3) * 4 {
        return None;
    }
    base64::engine::general_purpose::STANDARD
        .decode(b64)
        .ok()
        .filter(|der| der.len() <= cert::MAX_CERT)
}
fn encode(der: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(der)
}

impl Settings {
    /// Reads saved settings. Entries that don't read (or are past the
    /// limits) are left out rather than failing the rest.
    pub fn from_json(json: &str) -> Self {
        let Ok(saved) = serde_json::from_str::<Saved>(json) else {
            return Self::default();
        };
        let mut settings = Self::default();
        for a in saved.authorities {
            let Some(der) = decode(&a.der) else { continue };
            let Ok(info) = CertInfo::parse(&der) else {
                continue;
            };
            if settings.authorities.len() >= MAX_AUTHORITIES
                || settings.authority(&info.sha256).is_some()
            {
                continue;
            }
            settings.authorities.push(Authority {
                der,
                info,
                connections: a.connections,
                smime: a.smime,
                added: a.added,
            });
        }
        for e in saved.exceptions {
            let host = normalize_host(&e.host);
            if e.port == 0 || !valid_host(&host) {
                continue;
            }
            let Some(der) = decode(&e.der) else { continue };
            let Ok(info) = CertInfo::parse(&der) else {
                continue;
            };
            if settings.exceptions.len() >= MAX_EXCEPTIONS
                || settings
                    .exceptions
                    .iter()
                    .any(|x| x.host == host && x.port == e.port && x.info.sha256 == info.sha256)
            {
                continue;
            }
            settings.exceptions.push(Exception {
                host,
                port: e.port,
                der,
                info,
                added: e.added,
            });
        }
        settings
    }
    pub fn to_json(&self) -> Result<String> {
        let saved = Saved {
            authorities: self
                .authorities
                .iter()
                .map(|a| SavedAuthority {
                    der: encode(&a.der),
                    connections: a.connections,
                    smime: a.smime,
                    added: a.added,
                })
                .collect(),
            exceptions: self
                .exceptions
                .iter()
                .map(|e| SavedException {
                    host: e.host.clone(),
                    port: e.port,
                    der: encode(&e.der),
                    added: e.added,
                })
                .collect(),
        };
        Ok(serde_json::to_string(&saved)?)
    }
    pub fn authority(&self, sha256: &[u8; 32]) -> Option<&Authority> {
        self.authorities.iter().find(|a| a.info.sha256 == *sha256)
    }
    /// Adds the authorities in a file's `data` (see `read_certificates`),
    /// for connections and/or S/MIME. Returns how many were new. Refuses
    /// certificates that aren't authorities (a server's own certificate
    /// is an exception instead) and ones no longer valid.
    pub fn add_authorities(
        &mut self,
        data: &[u8],
        connections: bool,
        smime: bool,
    ) -> Result<usize> {
        let found = read_certificates(data)?;
        let now = now();
        // A file of several (a server's whole chain) has what isn't a
        // usable authority left out, and is refused only when it holds
        // no authority that is.
        let several = found.len() > 1;
        let mut added = 0;
        let mut usable = 0;
        let mut refusal = None;
        for der in found {
            let info = CertInfo::parse(&der)?;
            // An authority says so (basic constraints); an old root that
            // predates them is its own issuer and names no servers.
            let problem = if !(info.ca || (info.self_issued && info.names.is_empty())) {
                Some(t!("trust-not-an-authority", name = info.subject.as_str()))
            } else if info.not_after < now {
                Some(t!("trust-authority-expired", name = info.subject.as_str()))
            } else {
                None
            };
            if let Some(problem) = problem {
                if !several {
                    bail!(problem);
                }
                refusal.get_or_insert(problem);
                continue;
            }
            usable += 1;
            if let Some(existing) = self
                .authorities
                .iter_mut()
                .find(|a| a.info.sha256 == info.sha256)
            {
                // Added again: for what it is added for now too.
                existing.connections |= connections;
                existing.smime |= smime;
                continue;
            }
            ensure!(
                self.authorities.len() < MAX_AUTHORITIES,
                t!("trust-too-many-authorities", n = MAX_AUTHORITIES)
            );
            self.authorities.push(Authority {
                der,
                info,
                connections,
                smime,
                added: now,
            });
            added += 1;
        }
        if usable == 0
            && let Some(problem) = refusal
        {
            bail!(problem);
        }
        Ok(added)
    }
    /// Adds one authority already read (the issuer `probe` found).
    pub fn add_authority_der(&mut self, der: &[u8]) -> Result<bool> {
        let before = self.authorities.len();
        self.add_authorities(der, true, false)?;
        Ok(self.authorities.len() > before)
    }
    pub fn remove_authority(&mut self, sha256: &[u8; 32]) -> bool {
        let before = self.authorities.len();
        self.authorities.retain(|a| a.info.sha256 != *sha256);
        self.authorities.len() != before
    }
    /// What `sha256`'s authority is trusted for. Neither removes it.
    pub fn set_scope(&mut self, sha256: &[u8; 32], connections: bool, smime: bool) -> bool {
        match self
            .authorities
            .iter_mut()
            .find(|a| a.info.sha256 == *sha256)
        {
            Some(a) => {
                a.connections = connections;
                a.smime = smime;
                true
            }
            None => false,
        }
    }
    /// Accepts `der` from `host`:`port`. The server keeps one exception:
    /// a new certificate for it replaces the one accepted before.
    pub fn add_exception(&mut self, host: &str, port: u16, der: &[u8]) -> Result<()> {
        let host = normalize_host(host);
        ensure!(valid_host(&host), t!("trust-invalid-host"));
        ensure!(port != 0, t!("trust-invalid-port"));
        let info = CertInfo::parse(der)?;
        self.exceptions
            .retain(|e| !(e.host == host && e.port == port));
        ensure!(
            self.exceptions.len() < MAX_EXCEPTIONS,
            t!("trust-too-many-exceptions", n = MAX_EXCEPTIONS)
        );
        self.exceptions.push(Exception {
            host,
            port,
            der: der.to_vec(),
            info,
            added: now(),
        });
        Ok(())
    }
    pub fn remove_exception(&mut self, host: &str, port: u16) -> bool {
        let host = normalize_host(host);
        let before = self.exceptions.len();
        self.exceptions
            .retain(|e| !(e.host == host && e.port == port));
        self.exceptions.len() != before
    }
    /// The fingerprint accepted for `host`:`port`, if any.
    pub fn exception_for(&self, host: &str, port: u16) -> Option<&Exception> {
        let host = normalize_host(host);
        self.exceptions
            .iter()
            .find(|e| e.host == host && e.port == port)
    }
}

/// The settings in effect in this process, ready for use.
pub(crate) struct Active {
    settings: Settings,
    /// The organization's authorities (`set_managed_authorities`).
    managed: Arc<Vec<Authority>>,
    /// Bumped by every change: connectors and stores built from the
    /// settings are kept until it moves.
    generation: u64,
    /// The authorities for connections, as native-tls and reqwest take them.
    tls_roots: Vec<native_tls::Certificate>,
    web_roots: Vec<reqwest::Certificate>,
    /// Exceptions' fingerprints by server.
    pins: HashMap<(String, u16), [u8; 32]>,
}

static GENERATION: AtomicU64 = AtomicU64::new(1);

impl Active {
    fn new(settings: Settings) -> Self {
        Self::with_managed(settings, managed_now())
    }
    fn with_managed(settings: Settings, managed: Arc<Vec<Authority>>) -> Self {
        let connections = || {
            settings
                .authorities
                .iter()
                .chain(managed.iter())
                .filter(|a| a.connections)
        };
        let tls_roots = connections()
            .filter_map(|a| native_tls::Certificate::from_der(&a.der).ok())
            .collect();
        let web_roots = connections()
            .filter_map(|a| reqwest::Certificate::from_der(&a.der).ok())
            .collect();
        let pins = settings
            .exceptions
            .iter()
            .map(|e| ((e.host.clone(), e.port), e.info.sha256))
            .collect();
        Self {
            settings,
            managed,
            generation: GENERATION.fetch_add(1, Ordering::AcqRel) + 1,
            tls_roots,
            web_roots,
            pins,
        }
    }
    /// The fingerprint accepted for `host` (normalized) on `port`.
    fn pin(&self, host: &str, port: u16) -> Option<[u8; 32]> {
        self.pins.get(&(host.to_owned(), port)).copied()
    }
    /// The exception for `host` (normalized) on `port`.
    fn exception(&self, host: &str, port: u16) -> Option<&Exception> {
        self.settings
            .exceptions
            .iter()
            .find(|e| e.host == host && e.port == port)
    }
    /// Whether `fingerprint` is the self-signed certificate of an exception
    /// for another server than `host`:`port`: one that, standing as a root
    /// (`exception_roots`), would verify itself anywhere it names.
    fn excepted_elsewhere(&self, fingerprint: &[u8; 32], host: &str, port: u16) -> bool {
        self.settings.exceptions.iter().any(|e| {
            e.info.sha256 == *fingerprint
                && e.info.self_issued
                && !(e.host == host && e.port == port)
        })
    }
    /// The exceptions' certificates that may stand as roots for a server
    /// named in them: servers', never authorities' (one accepted for a
    /// server must not vouch for others it signs), nor one OpenSSL would
    /// take as an authority anyway (`cert::cannot_sign_certificates`: a
    /// self-signed version 1 certificate, which says nothing).
    fn exception_roots(&self) -> Vec<native_tls::Certificate> {
        self.settings
            .exceptions
            .iter()
            .filter(|e| !e.info.ca && cert::cannot_sign_certificates(&e.der))
            .filter_map(|e| native_tls::Certificate::from_der(&e.der).ok())
            .collect()
    }
    fn has_exceptions(&self) -> bool {
        !self.pins.is_empty()
    }
    /// The authorities trusted for connections: the profile's, then the
    /// organization's.
    fn connection_authorities(&self) -> impl Iterator<Item = &Authority> {
        self.settings
            .authorities
            .iter()
            .chain(self.managed.iter())
            .filter(|a| a.connections)
    }
}

/// The organization's authorities, as its policy last set them.
static MANAGED: RwLock<Option<Arc<Vec<Authority>>>> = RwLock::new(None);

fn managed_now() -> Arc<Vec<Authority>> {
    MANAGED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

/// Authorities an organization's policy trusts (`manage::policy`), beside
/// the profile's: the data of each (`read_certificates`'s formats), with
/// what it is trusted for. Each is checked as `Settings::add_authorities`
/// checks a file added in Settings (an authority, still valid), and at most
/// `MAX_AUTHORITIES` are kept. Returns what each entry's problem was, by
/// its index, for the policy's own list of problems.
pub fn managed_from(entries: &[(Vec<u8>, bool, bool)]) -> (Vec<Authority>, Vec<(usize, String)>) {
    let mut settings = Settings::default();
    let mut problems = Vec::new();
    for (i, (data, connections, smime)) in entries.iter().enumerate() {
        if let Err(e) = settings.add_authorities(data, *connections, *smime) {
            problems.push((i, format!("{e:#}")));
        }
    }
    (settings.authorities, problems)
}

/// Puts the organization's authorities in effect for this process's
/// connections and S/MIME, replacing those set before.
pub fn set_managed_authorities(authorities: Vec<Authority>) {
    let managed = Arc::new(authorities);
    *MANAGED.write().unwrap_or_else(|e| e.into_inner()) = Some(managed.clone());
    let mut slot = ACTIVE.write().unwrap_or_else(|e| e.into_inner());
    let (settings, json) = match slot.as_ref() {
        Some((active, json)) => (active.settings.clone(), json.clone()),
        None => (Settings::default(), String::new()),
    };
    *slot = Some((Arc::new(Active::with_managed(settings, managed)), json));
}

/// The organization's authorities in effect, for Settings to list.
pub fn managed_authorities() -> Vec<Authority> {
    current().managed.to_vec()
}

/// The settings in effect, and the JSON they were loaded from.
static ACTIVE: RwLock<Option<(Arc<Active>, String)>> = RwLock::new(None);

pub(crate) fn current() -> Arc<Active> {
    if let Some((active, _)) = &*ACTIVE.read().unwrap_or_else(|e| e.into_inner()) {
        return active.clone();
    }
    let mut slot = ACTIVE.write().unwrap_or_else(|e| e.into_inner());
    slot.get_or_insert_with(|| (Arc::new(Active::new(Settings::default())), String::new()))
        .0
        .clone()
}

fn install(settings: Settings, json: String) {
    // Built holding the slot, so the organization's authorities set
    // meanwhile (`set_managed_authorities`) aren't replaced by older ones.
    let mut slot = ACTIVE.write().unwrap_or_else(|e| e.into_inner());
    *slot = Some((Arc::new(Active::new(settings)), json));
}

/// The settings in effect in this process.
pub fn active() -> Settings {
    current().settings.clone()
}

/// Bumped whenever the settings in effect change.
pub fn generation() -> u64 {
    current().generation
}

/// The settings as saved in `store`.
pub fn saved(store: &crate::manage::store::Store) -> Settings {
    Settings::from_json(&store.preference(PREFERENCE).unwrap_or_default())
}

/// Loads the saved settings for this process's connections, if they
/// changed (every process that opens the store, and the background
/// checks, which another process's Settings may have changed meanwhile).
pub fn load(store: &crate::manage::store::Store) {
    let json = store.preference(PREFERENCE).unwrap_or_default();
    if ACTIVE
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|(_, loaded)| *loaded == json)
    {
        return;
    }
    install(Settings::from_json(&json), json);
}

/// Saves `settings` and applies them to this process's connections.
pub fn save(store: &crate::manage::store::Store, settings: &Settings) -> Result<()> {
    let json = settings.to_json()?;
    store.set_preference(PREFERENCE, &json)?;
    // Read back as saved, so this process uses exactly what the next
    // one will load.
    install(Settings::from_json(&json), json);
    Ok(())
}

/// The system's roots and the authorities trusted for S/MIME, as OpenSSL
/// certificates (`manage::smime`).
pub fn smime_roots() -> Vec<openssl::x509::X509> {
    let active = current();
    active
        .settings
        .authorities
        .iter()
        .chain(active.managed.iter())
        .filter(|a| a.smime)
        .filter_map(|a| openssl::x509::X509::from_der(&a.der).ok())
        .collect()
}

/// TLS 1.2 at least: native-tls would otherwise accept 1.0 and 1.1, which
/// no mail server needs and RFC 8996 retired.
fn base_builder() -> native_tls::TlsConnectorBuilder {
    let mut builder = native_tls::TlsConnector::builder();
    builder.min_protocol_version(Some(native_tls::Protocol::Tlsv12));
    builder.encrypted_hello(ech::hello);
    builder
}

/// The application protocols web connections offer (ALPN, RFC 7301):
/// HTTP/2, then HTTP/1.1; HTTP/1.1 alone where `PICACHO_HTTP1_ONLY` is set
/// (a server or middlebox whose HTTP/2 misbehaves). Only web clients offer
/// them: IMAP, POP3, SMTP and the like never name HTTP.
pub(crate) fn web_alpn() -> &'static [&'static str] {
    static HTTP1_ONLY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *HTTP1_ONLY.get_or_init(|| {
        std::env::var_os("PICACHO_HTTP1_ONLY").is_some_and(|v| !v.is_empty() && v != "0")
    }) {
        &["http/1.1"]
    } else {
        &["h2", "http/1.1"]
    }
}

/// `base_builder`, for web clients: offering `web_alpn`'s protocols.
fn web_builder() -> native_tls::TlsConnectorBuilder {
    let mut builder = base_builder();
    builder.request_alpns(web_alpn());
    builder
}

fn connector_for(active: &Active, web: bool) -> Result<native_tls::TlsConnector> {
    let mut builder = if web { web_builder() } else { base_builder() };
    for root in &active.tls_roots {
        builder.add_root_certificate(root.clone());
    }
    Ok(builder.build()?)
}

/// The TLS settings for Picacho's connections: the system's roots and the
/// authorities trusted for connections. Kept until the settings change:
/// each build loads the system's root certificates again (milliseconds of
/// CPU, for every connection and retry).
pub fn connector() -> Result<native_tls::TlsConnector> {
    static KEPT: Mutex<Option<(u64, native_tls::TlsConnector)>> = Mutex::new(None);
    kept_connector(&KEPT, false)
}

/// `connector`, for web clients (`Tls::with_web`): the same trust,
/// offering HTTP/2 (`web_alpn`).
pub fn web_connector() -> Result<native_tls::TlsConnector> {
    static KEPT: Mutex<Option<(u64, native_tls::TlsConnector)>> = Mutex::new(None);
    kept_connector(&KEPT, true)
}

/// `web_connector` that refuses TLS 1.2 (PACC,
/// draft-ietf-mailmaint-pacc §7.4.1). Not kept: asked once a setup.
pub(crate) fn tls13_connector() -> Result<native_tls::TlsConnector> {
    let mut builder = web_builder();
    builder.min_protocol_version(Some(native_tls::Protocol::Tlsv13));
    for root in &current().tls_roots {
        builder.add_root_certificate(root.clone());
    }
    Ok(builder.build()?)
}

fn kept_connector(
    kept: &Mutex<Option<(u64, native_tls::TlsConnector)>>,
    web: bool,
) -> Result<native_tls::TlsConnector> {
    let active = current();
    if let Some((generation, connector)) = &*kept.lock().unwrap_or_else(|e| e.into_inner())
        && *generation == active.generation
    {
        return Ok(connector.clone());
    }
    let connector = connector_for(&active, web)?;
    *kept.lock().unwrap_or_else(|e| e.into_inner()) = Some((active.generation, connector.clone()));
    Ok(connector)
}

/// A connector that doesn't verify the server's certificate itself, for
/// connections whose certificate is checked against an exception's
/// fingerprint (or verified another way) before anything is sent.
fn unverified() -> Result<native_tls::TlsConnector> {
    static KEPT: std::sync::OnceLock<native_tls::TlsConnector> = std::sync::OnceLock::new();
    if let Some(c) = KEPT.get() {
        return Ok(c.clone());
    }
    let connector = base_builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()?;
    Ok(KEPT.get_or_init(|| connector).clone())
}

/// `unverified`, for web clients: offering HTTP/2 (`web_alpn`). The
/// connection is checked before anything is sent on it, as `unverified`'s.
fn unverified_web() -> Result<native_tls::TlsConnector> {
    static KEPT: std::sync::OnceLock<native_tls::TlsConnector> = std::sync::OnceLock::new();
    if let Some(c) = KEPT.get() {
        return Ok(c.clone());
    }
    let connector = web_builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()?;
    Ok(KEPT.get_or_init(|| connector).clone())
}

/// `builder` with the authorities trusted for connections as extra roots,
/// for web clients using reqwest's own TLS settings.
pub(crate) fn add_web_roots(
    mut builder: reqwest::blocking::ClientBuilder,
) -> reqwest::blocking::ClientBuilder {
    for root in &current().web_roots {
        builder = builder.add_root_certificate(root.clone());
    }
    builder
}

/// Why a TLS connection wasn't made.
#[derive(Debug)]
pub enum TlsError {
    /// The handshake failed; whether the certificate seems to be why.
    Handshake { error: String, certificate: bool },
    /// The server has an exception, and showed another certificate.
    Mismatch {
        host: String,
        port: u16,
        found: String,
    },
    /// The server showed no certificate at all.
    NoCertificate,
    /// The server's DANE records (RFC 6698), which DNSSEC vouches for,
    /// name none of the certificates it showed; or DNSSEC found them
    /// bogus (`bogus`). Neither an exception nor an authority overrides
    /// them.
    Dane {
        host: String,
        port: u16,
        bogus: bool,
    },
    /// The server refused Encrypted ClientHello, and nothing it said could
    /// be acted on (`ech`).
    EncryptedHello { host: String },
}

impl std::fmt::Display for TlsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Handshake { error, certificate } => {
                f.write_str(error)?;
                if *certificate {
                    write!(f, " ({})", t!("trust-hint-settings"))?;
                }
                Ok(())
            }
            Self::Mismatch { host, port, found } => f.write_str(&t!(
                "trust-exception-mismatch",
                host = host.as_str(),
                port = port.to_string(),
                found = found.as_str()
            )),
            Self::NoCertificate => f.write_str(t!("trust-no-certificate")),
            Self::EncryptedHello { host } => {
                f.write_str(&t!("trust-encrypted-hello-refused", host = host.as_str()))
            }
            Self::Dane { host, port, bogus } => f.write_str(&if *bogus {
                t!(
                    "trust-dane-records-bogus",
                    host = host.as_str(),
                    port = port.to_string()
                )
            } else {
                t!(
                    "trust-dane-mismatch",
                    host = host.as_str(),
                    port = port.to_string()
                )
            }),
        }
    }
}
impl std::error::Error for TlsError {}

impl TlsError {
    /// The server hung up mid-handshake (OpenSSL's "unexpected eof while
    /// reading", a reset). Busy servers do this when a client opens too many
    /// connections at once; a moment later it usually works.
    pub(crate) fn dropped(&self) -> bool {
        let Self::Handshake {
            error,
            certificate: false,
        } = self
        else {
            return false;
        };
        let error = error.to_ascii_lowercase();
        [
            "unexpected eof",
            "connection reset",
            "broken pipe",
            "connection aborted",
        ]
        .iter()
        .any(|needle| error.contains(needle))
    }

    /// `message` as an error that `retry::transient` counts as a lost
    /// connection when the server hung up mid-handshake.
    pub(crate) fn into_anyhow(self, message: String) -> anyhow::Error {
        if self.dropped() {
            std::io::Error::new(std::io::ErrorKind::UnexpectedEof, message).into()
        } else {
            anyhow::anyhow!(message)
        }
    }
}

/// Whether an error from a TLS library is about the server's certificate:
/// OpenSSL's "certificate verify failed", Secure Transport's and
/// SChannel's "certificate … not trusted" and the like.
fn about_certificate(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    error.contains("certif") || error.contains("x509") || error.contains("self signed")
}

/// Secures `stream` to `host`:`port` with `tls`, or, where the server has
/// an exception, accepts exactly its certificate. A certificate problem is
/// remembered (`recent`) for Settings to offer to look at. `upgrade` is how
/// the connection got to TLS, for looking at it again the same way.
pub fn connect<S>(
    tls: &native_tls::TlsConnector,
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: S,
) -> Result<native_tls::TlsStream<S>, TlsError>
where
    S: Read + Write + std::fmt::Debug + 'static,
{
    connect_with(&current(), tls, host, port, upgrade, stream, true).map(|(s, _)| s)
}

/// A TLS client certificate and its key, presented to servers that ask
/// for one (an account's, `sync::client_tls`), with the connectors made
/// for it: one verifying the server as `connector` does, and one that also
/// takes the exceptions' certificates as roots (web clients), each kept
/// until the trust settings change; and, for a server with an exception,
/// one taking only its certificate as root (`anchored`). None ever
/// presents the certificate to a server it hasn't verified.
pub struct ClientCert {
    identity: native_tls::Identity,
    verified: Mutex<Option<(u64, native_tls::TlsConnector)>>,
    /// `verified`, offering HTTP/2 (web clients).
    verified_web: Mutex<Option<(u64, native_tls::TlsConnector)>>,
    with_exceptions: Mutex<Option<(u64, native_tls::TlsConnector)>>,
    /// Extra roots the server is verified with (tests' own authorities,
    /// without touching the process's settings).
    #[cfg(test)]
    roots: Vec<native_tls::Certificate>,
}

impl ClientCert {
    pub fn new(identity: native_tls::Identity) -> Self {
        Self {
            identity,
            verified: Mutex::new(None),
            verified_web: Mutex::new(None),
            with_exceptions: Mutex::new(None),
            #[cfg(test)]
            roots: Vec::new(),
        }
    }
    /// One whose servers are also verified with `roots` (tests).
    #[cfg(test)]
    pub(crate) fn trusting(
        identity: native_tls::Identity,
        roots: Vec<native_tls::Certificate>,
    ) -> Self {
        Self {
            roots,
            ..Self::new(identity)
        }
    }
    fn verified(&self, active: &Active) -> Result<native_tls::TlsConnector, native_tls::Error> {
        self.verified_as(active, false)
    }
    /// `verified`, for web clients: offering HTTP/2 (`web_alpn`).
    fn verified_web(&self, active: &Active) -> Result<native_tls::TlsConnector, native_tls::Error> {
        self.verified_as(active, true)
    }
    fn verified_as(
        &self,
        active: &Active,
        web: bool,
    ) -> Result<native_tls::TlsConnector, native_tls::Error> {
        let mut kept = if web {
            &self.verified_web
        } else {
            &self.verified
        }
        .lock()
        .unwrap_or_else(|e| e.into_inner());
        if let Some((generation, connector)) = &*kept
            && *generation == active.generation
        {
            return Ok(connector.clone());
        }
        let mut builder = if web { web_builder() } else { base_builder() };
        for root in &active.tls_roots {
            builder.add_root_certificate(root.clone());
        }
        #[cfg(test)]
        for root in &self.roots {
            builder.add_root_certificate(root.clone());
        }
        let connector = builder.identity(self.identity.clone()).build()?;
        *kept = Some((active.generation, connector.clone()));
        Ok(connector)
    }
    /// Verifying as `verified_web` does, with the exceptions' certificates
    /// as further roots (`Active::exception_roots`), names checked: for web
    /// clients, whose servers aren't known when the connector is made. An
    /// exception's server is then verified within the handshake, before
    /// the certificate is presented, where its certificate names it and
    /// stands as a root; its fingerprint is checked after (`http`).
    fn verified_with_exceptions(
        &self,
        active: &Active,
    ) -> Result<native_tls::TlsConnector, native_tls::Error> {
        let mut kept = self
            .with_exceptions
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some((generation, connector)) = &*kept
            && *generation == active.generation
        {
            return Ok(connector.clone());
        }
        let mut builder = web_builder();
        for root in active
            .tls_roots
            .iter()
            .cloned()
            .chain(active.exception_roots())
        {
            builder.add_root_certificate(root);
        }
        #[cfg(test)]
        for root in &self.roots {
            builder.add_root_certificate(root.clone());
        }
        let connector = builder.identity(self.identity.clone()).build()?;
        *kept = Some((active.generation, connector.clone()));
        Ok(connector)
    }
    /// For a server with an exception: its certificate (`der`) the only
    /// root, whatever names it holds. The server is verified with it during
    /// the handshake, so the certificate is presented only to one showing
    /// that certificate (or one it signed, which the fingerprint check
    /// after refuses).
    fn anchored(&self, der: &[u8]) -> Result<native_tls::TlsConnector, native_tls::Error> {
        base_builder()
            .disable_built_in_roots(true)
            .add_root_certificate(native_tls::Certificate::from_der(der)?)
            .danger_accept_invalid_hostnames(true)
            .identity(self.identity.clone())
            .build()
    }
}

/// The TLS settings for one account's (or calendar or contacts source's)
/// servers: the usual connector, and the client certificate presented to
/// them where there is one (`sync::client_tls`).
///
/// A `native_tls::TlsConnector` can't say whether it carries an identity,
/// nor give one to the connector made for a server with an exception, so
/// the certificate travels beside it: plain connections are secured with
/// `Tls::connect`, web clients built with `http_client`, both presenting
/// it. Servers others name (`http_client_public`, redirects elsewhere)
/// never see it: a certificate names its holder.
///
/// The account's network route (`proxy::Route`) travels with them too, so
/// its web clients go its way (Settings → Network's settings of its own)
/// whichever thread builds them.
#[derive(Clone)]
pub struct Tls {
    base: native_tls::TlsConnector,
    /// `base`'s trust, offering HTTP/2 to web servers (`web_connector`);
    /// `None`: web clients use `base`, HTTP/1.1 alone.
    web: Option<native_tls::TlsConnector>,
    /// The trust settings' generation when it was made: the authorities
    /// `base` trusts are that generation's (`http::Verifier`).
    generation: u64,
    client: Option<Arc<ClientCert>>,
    route: crate::sync::proxy::Route,
}

impl Tls {
    /// `base` alone, presenting no certificate, for no account in
    /// particular (web clients take the route of the thread building them).
    pub fn new(base: native_tls::TlsConnector) -> Self {
        Self {
            base,
            web: None,
            generation: generation(),
            client: None,
            route: crate::sync::proxy::Route::default(),
        }
    }
    /// The trust settings' generation `base` was made in.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }
    /// These settings, with `web` (`base`'s trust, offering HTTP/2) for
    /// web clients.
    pub fn with_web(self, web: native_tls::TlsConnector) -> Self {
        Self {
            web: Some(web),
            ..self
        }
    }
    /// The connector web clients verify servers with: `with_web`'s, else
    /// `base`.
    pub(crate) fn web(&self) -> &native_tls::TlsConnector {
        self.web.as_ref().unwrap_or(&self.base)
    }
    /// These settings, presenting `client` where there is one.
    pub fn with_client(self, client: Option<Arc<ClientCert>>) -> Self {
        Self { client, ..self }
    }
    /// These settings, for `route`'s connections.
    pub(crate) fn with_route(self, route: crate::sync::proxy::Route) -> Self {
        Self { route, ..self }
    }
    /// The route web clients built with these settings follow: theirs, else
    /// the thread's.
    pub(crate) fn route(&self) -> crate::sync::proxy::Route {
        if self.route.scoped() {
            self.route.clone()
        } else {
            crate::sync::proxy::Route::ambient()
        }
    }
    /// The certificate presented, if any.
    pub fn client(&self) -> Option<&ClientCert> {
        self.client.as_deref()
    }
    /// Whether a certificate is presented.
    pub fn presents(&self) -> bool {
        self.client.is_some()
    }
    /// The same settings without the certificate, for servers others name
    /// (still by the account's route: its network is its own whoever named
    /// the server).
    pub fn public(&self) -> Self {
        Self {
            base: self.base.clone(),
            web: self.web.clone(),
            generation: self.generation,
            client: None,
            route: self.route.clone(),
        }
    }
    /// Secures `stream` to `host`:`port` as `connect` does, presenting the
    /// certificate where there is one.
    pub fn connect<S>(
        &self,
        host: &str,
        port: u16,
        upgrade: Upgrade,
        stream: S,
    ) -> Result<native_tls::TlsStream<S>, TlsError>
    where
        S: Read + Write + std::fmt::Debug + 'static,
    {
        connect_as(&self.base, self.client(), host, port, upgrade, stream)
    }
    /// `connect` to a web server not reached through reqwest (a WebSocket),
    /// over a connection of its own made as a web client's would be: hiding
    /// the server's name where its records say how (`ech`). `None` where
    /// they don't: the caller then connects as to any server. Blocks.
    pub(crate) fn connect_hidden(
        &self,
        host: &str,
        port: u16,
    ) -> Option<Result<native_tls::TlsStream<std::net::TcpStream>>> {
        ech::connect_blocking(host, port, &self.base, |stream| {
            self.connect(host, port, Upgrade::None, stream)
        })
    }
}

impl From<native_tls::TlsConnector> for Tls {
    fn from(base: native_tls::TlsConnector) -> Self {
        Self::new(base)
    }
}

impl std::fmt::Debug for Tls {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the key: only whether there is one.
        f.debug_struct("Tls")
            .field("client_certificate", &self.presents())
            .finish()
    }
}

/// `connect`, presenting `client`'s certificate where there is one. With
/// one, the server is verified as `connector` would (or by its
/// exception), and `tls` isn't used.
pub fn connect_as<S>(
    tls: &native_tls::TlsConnector,
    client: Option<&ClientCert>,
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: S,
) -> Result<native_tls::TlsStream<S>, TlsError>
where
    S: Read + Write + std::fmt::Debug + 'static,
{
    connect_inner(&current(), tls, client, host, port, upgrade, stream, true).map(|(s, _)| s)
}

/// `connect` with `active`'s settings; also says whether an exception
/// was what let it through. Certificate problems are remembered for
/// Settings when `record`.
fn connect_with<S>(
    active: &Active,
    tls: &native_tls::TlsConnector,
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: S,
    record: bool,
) -> Result<(native_tls::TlsStream<S>, bool), TlsError>
where
    S: Read + Write + std::fmt::Debug + 'static,
{
    connect_inner(active, tls, None, host, port, upgrade, stream, record)
}

/// `connect_with`, presenting `client`'s certificate where there is one.
/// When `record`, how the handshake went is noted for Settings →
/// Diagnostics (`health`): its version, cipher suite and certificate, or
/// why it failed.
#[allow(clippy::too_many_arguments)]
fn connect_inner<S>(
    active: &Active,
    tls: &native_tls::TlsConnector,
    client: Option<&ClientCert>,
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: S,
    record: bool,
) -> Result<(native_tls::TlsStream<S>, bool), TlsError>
where
    S: Read + Write + std::fmt::Debug + 'static,
{
    let started = web_time::Instant::now();
    let secured = handshake(active, tls, client, host, port, upgrade, stream, record);
    if record {
        let name = host.trim().trim_matches(['[', ']']);
        match &secured {
            Ok((stream, excepted)) => crate::sync::health::note_handshake(
                name,
                port,
                upgrade,
                stream,
                *excepted,
                client.is_some(),
                started,
            ),
            Err(e) => crate::sync::health::note_handshake_failed(
                name,
                port,
                upgrade,
                &e.to_string(),
                started,
            ),
        }
    }
    secured
}

/// The most certificates of a server's chain looked at for DANE.
const MAX_DANE_CHAIN: usize = 16;

/// The handshake `connect_inner` makes, held to the server's DANE records
/// where DNSSEC vouches for them (`dane::policy`): the certificates it
/// shows must match one before anything is sent (`dane::verdict`). With
/// DANE-EE or DANE-TA records, which authenticate a server on their own
/// (RFC 7671 §5), the handshake takes whatever certificate the server
/// shows and the records decide, the usual verification counting for the
/// PKIX records beside them; except with a client certificate, which goes
/// only to a server verified within the handshake, and under an exception,
/// whose certificate decides. Otherwise the handshake verifies as usual
/// first. Bogus records refuse the connection before it starts.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::disallowed_methods, reason = "trust::connect's own handshake")]
fn handshake<S>(
    active: &Active,
    tls: &native_tls::TlsConnector,
    client: Option<&ClientCert>,
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: S,
    record: bool,
) -> Result<(native_tls::TlsStream<S>, bool), TlsError>
where
    S: Read + Write + std::fmt::Debug + 'static,
{
    let name = host.trim().trim_matches(['[', ']']);
    let normalized = normalize_host(name);
    let refused = |bogus: bool| TlsError::Dane {
        host: normalized.clone(),
        port,
        bogus,
    };
    let (answer, names) = match crate::sync::dane::policy(&normalized, port) {
        crate::sync::dane::Policy::Usual => {
            return usual_handshake(active, tls, client, host, port, upgrade, stream, record);
        }
        crate::sync::dane::Policy::Bogus => return Err(refused(true)),
        crate::sync::dane::Policy::Match { answer, names } => (answer, names),
    };
    let lenient =
        answer.authenticates() && client.is_none() && active.pin(&normalized, port).is_none();
    let (secured, excepted, chain, pkix) = if lenient {
        let connector = unverified().map_err(|e| TlsError::Handshake {
            error: e.to_string(),
            certificate: false,
        })?;
        let secured = connector
            .connect(name, stream)
            .map_err(|e| TlsError::Handshake {
                error: e.to_string(),
                certificate: false,
            })?;
        let chain = peer_chain(&secured);
        let pkix = answer.needs_pkix() && probe::verifies(active, &normalized, &chain);
        (secured, false, chain, pkix)
    } else {
        let (secured, excepted) =
            usual_handshake(active, tls, client, host, port, upgrade, stream, record)?;
        let chain = peer_chain(&secured);
        (secured, excepted, chain, !excepted)
    };
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    match crate::sync::dane::verdict(&answer, &chain, pkix, &names) {
        crate::sync::dane::Verdict::Matched { .. } => Ok((secured, excepted)),
        _ => {
            // Looked up again next time: the records may have changed
            // with the certificate.
            crate::sync::dane::forget(&normalized, port);
            Err(refused(false))
        }
    }
}

/// RFC 9525's identity check of a verified connection's certificate,
/// before anything is sent: `host`'s name among its DNS names, or its
/// address among its IP addresses, and never its common name, which some
/// systems' verifiers still accept where a certificate names no DNS names.
/// An exception (§6.6's configured pin) is how to accept one regardless.
fn for_this_server<S: Read + Write>(
    stream: &native_tls::TlsStream<S>,
    host: &str,
) -> Result<(), TlsError> {
    let leaf = stream
        .peer_certificate()
        .ok()
        .flatten()
        .and_then(|c| c.to_der().ok())
        .ok_or(TlsError::NoCertificate)?;
    if CertInfo::parse(&leaf).is_ok_and(|info| info.matches_host(host)) {
        Ok(())
    } else {
        Err(TlsError::Handshake {
            error: t!("trust-problem-name-mismatch").into(),
            certificate: true,
        })
    }
}

/// The certificates a server showed (DER), its own first; at most
/// `MAX_DANE_CHAIN`.
fn peer_chain<S: Read + Write>(stream: &native_tls::TlsStream<S>) -> Vec<Vec<u8>> {
    stream
        .peer_certificate_chain()
        .unwrap_or_default()
        .iter()
        .take(MAX_DANE_CHAIN)
        .filter_map(|c| c.to_der().ok())
        .collect()
}

/// The handshake without DANE: verified as usual, or by the server's
/// exception.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::disallowed_methods, reason = "trust::connect's own handshake")]
fn usual_handshake<S>(
    active: &Active,
    tls: &native_tls::TlsConnector,
    client: Option<&ClientCert>,
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: S,
    record: bool,
) -> Result<(native_tls::TlsStream<S>, bool), TlsError>
where
    S: Read + Write + std::fmt::Debug + 'static,
{
    let unbuilt = |e: native_tls::Error| TlsError::Handshake {
        error: e.to_string(),
        certificate: false,
    };
    let name = host.trim().trim_matches(['[', ']']);
    let normalized = normalize_host(name);
    let failed = |e: native_tls::HandshakeError<S>| {
        let error = e.to_string();
        let certificate = about_certificate(&error);
        if certificate && record {
            note_rejection(&normalized, port, upgrade, &error);
        }
        TlsError::Handshake { error, certificate }
    };
    let Some(pin) = active.pin(&normalized, port) else {
        let verified;
        let tls = match client {
            Some(client) => {
                verified = client.verified(active).map_err(unbuilt)?;
                &verified
            }
            None => tls,
        };
        let secured = tls.connect(name, stream).map_err(failed)?;
        return for_this_server(&secured, &normalized)
            .map(|()| (secured, false))
            .inspect_err(|e| {
                if record {
                    note_rejection(&normalized, port, upgrade, &e.to_string());
                }
            });
    };
    let secured = match client {
        // Verified against the exception's certificate within the
        // handshake: a server showing another never gets the client's.
        // One self-signed is its own root; one an authority issued is
        // verified as usual (with the authorities trusted here), names and
        // all.
        Some(client) => {
            let exception = active
                .exception(&normalized, port)
                .ok_or(TlsError::NoCertificate)?;
            let connector = if exception.info.self_issued {
                client.anchored(&exception.der)
            } else {
                client.verified(active)
            }
            .map_err(unbuilt)?;
            connector.connect(name, stream).map_err(|e| {
                let error = e.to_string();
                let certificate = about_certificate(&error);
                if certificate && record {
                    note_rejection(&normalized, port, upgrade, &error);
                }
                TlsError::Handshake {
                    error: if certificate {
                        format!(
                            "{} ({error})",
                            t!(
                                "trust-exception-unverifiable-with-client-certificate",
                                host = normalized.as_str()
                            )
                        )
                    } else {
                        error
                    },
                    certificate,
                }
            })?
        }
        None => {
            let lenient = unverified().map_err(|e| TlsError::Handshake {
                error: e.to_string(),
                certificate: false,
            })?;
            lenient.connect(name, stream).map_err(failed)?
        }
    };
    // Nothing has been sent yet: the certificate is checked first.
    let found = secured
        .peer_certificate()
        .ok()
        .flatten()
        .and_then(|c| c.to_der().ok())
        .ok_or(TlsError::NoCertificate)?;
    let found = cert::sha256(&found);
    if found != pin {
        let found = cert::colon_hex(&found);
        let error = TlsError::Mismatch {
            host: normalized.clone(),
            port,
            found,
        };
        if record {
            note_rejection(&normalized, port, upgrade, &error.to_string());
        }
        return Err(error);
    }
    Ok((secured, true))
}

/// A connection refused for its certificate, lately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    pub host: String,
    pub port: u16,
    pub upgrade: Upgrade,
    pub error: String,
    /// When (Unix seconds).
    pub at: i64,
}

static RECENT: Mutex<VecDeque<Rejection>> = Mutex::new(VecDeque::new());

fn note_rejection(host: &str, port: u16, upgrade: Upgrade, error: &str) {
    if host.is_empty() {
        return;
    }
    let error: String = error.chars().take(MAX_ERROR).collect();
    let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    recent.retain(|r| !(r.host == host && r.port == port));
    recent.push_front(Rejection {
        host: host.to_owned(),
        port,
        upgrade,
        error,
        at: now(),
    });
    recent.truncate(MAX_RECENT);
}

/// The connections lately refused for their certificates, newest first.
pub fn recent() -> Vec<Rejection> {
    RECENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .cloned()
        .collect()
}

/// Forgets `host`:`port`'s problem (dealt with, or dismissed).
pub fn forget_recent(host: &str, port: u16) {
    let host = normalize_host(host);
    RECENT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|r| !(r.host == host && r.port == port));
}

/// Fails unless `port` could be a server's.
fn check_target(host: &str, port: u16) -> Result<String> {
    let host = normalize_host(host);
    if !valid_host(&host) {
        bail!(t!("trust-invalid-host"));
    }
    ensure!(port != 0, t!("trust-invalid-port"));
    Ok(host)
}
