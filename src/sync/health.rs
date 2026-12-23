//! What Picacho's own connections learn of the servers they reach, for
//! Settings → Developer → Sync Diagnostics: how each TLS handshake went (the version and
//! cipher suite it settled on, the server's certificate, whether it was
//! verified or an exception let it through, whether a client certificate
//! went along, how long it took, or why it failed), and what each server
//! says it can do (IMAP's CAPABILITY, SMTP's EHLO, POP3's CAPA,
//! ManageSieve's capabilities, a JMAP session's capabilities, Exchange's
//! version, a DAV server's compliance classes), with the RFC each
//! capability comes from (`rfc`).
//!
//! Protocol code notes what it sees (`note_handshake`, `note_server`) as it
//! goes; nothing here touches the database (Sync never does). The notes are
//! kept in memory, bounded, and the coordinator saves those changed since
//! it last asked (`take_changes`) beside each sync's record, so the window
//! sees what the background process learned too (`manage::diagnostics`).
//!
//! Nothing is noted until Settings → Developer → Sync Diagnostics is
//! turned on (`set_enabled`, from `manage::diagnostics`): until then each
//! note returns at once, and turning it off forgets what was noted.
//!
//! Nothing secret is kept: no credentials, no tokens, no mail. Servers'
//! greetings and capability lists are what they say to anyone who
//! connects; certificates are public. Every string is cut to a length and
//! every list to a count, so a server can't fill memory through them.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use web_time::Instant;

use super::trust::{CertInfo, Upgrade};

/// The most servers whose last handshake is kept, and the most servers'
/// capabilities: an account has a few; calendars, contacts and directories
/// a few more.
pub(crate) const MAX_HANDSHAKES: usize = 128;
pub(crate) const MAX_SERVERS: usize = 128;
/// The most capabilities kept of one server, and the longest kept.
const MAX_CAPABILITIES: usize = 256;
const MAX_CAPABILITY: usize = 160;
/// The most details (`key: value`) kept of one server.
const MAX_DETAILS: usize = 32;
/// The longest text kept (a greeting, a detail, an error).
pub(crate) const MAX_TEXT: usize = 600;
/// The most names kept of a certificate.
const MAX_NAMES: usize = 32;

/// A protocol Picacho speaks to a server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Protocol {
    Imap,
    Pop3,
    Smtp,
    ManageSieve,
    Jmap,
    Ews,
    Graph,
    GmailApi,
    ProtonApi,
    TutaApi,
    PinalApi,
    CalDav,
    CardDav,
    WebDav,
    Ldap,
    /// An iCalendar feed (a subscribed calendar's `webcal:`/`https:` file).
    Feed,
}

impl Protocol {
    /// Its name: a protocol's or a service's proper name, the same in
    /// every language.
    pub fn label(self) -> &'static str {
        match self {
            Self::Imap => "IMAP",
            Self::Pop3 => "POP3",
            Self::Smtp => "SMTP",
            Self::ManageSieve => "ManageSieve",
            Self::Jmap => "JMAP",
            Self::Ews => "Exchange Web Services",
            Self::Graph => "Microsoft Graph",
            Self::GmailApi => "Gmail API",
            Self::ProtonApi => "Proton API",
            Self::TutaApi => "Tuta API",
            Self::PinalApi => "Pinal Mail API",
            Self::CalDav => "CalDAV",
            Self::CardDav => "CardDAV",
            Self::WebDav => "WebDAV",
            Self::Ldap => "LDAP",
            Self::Feed => "iCalendar feed",
        }
    }
    /// The RFC that defines it, where one does.
    pub fn rfc(self) -> Option<u16> {
        match self {
            Self::Imap => Some(9051),
            Self::Pop3 => Some(1939),
            Self::Smtp => Some(5321),
            Self::ManageSieve => Some(5804),
            Self::Jmap => Some(8620),
            Self::CalDav => Some(4791),
            Self::CardDav => Some(6352),
            Self::WebDav => Some(4918),
            Self::Ldap => Some(4511),
            Self::Feed => Some(5545),
            Self::Ews
            | Self::Graph
            | Self::GmailApi
            | Self::ProtonApi
            | Self::TutaApi
            | Self::PinalApi => None,
        }
    }
}

/// A server's certificate, as a handshake showed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Certificate {
    pub subject: String,
    pub issuer: String,
    /// Valid from and until (Unix seconds).
    pub not_before: i64,
    pub not_after: i64,
    /// SHA-256 of its DER, as pairs of hex digits.
    pub sha256: String,
    /// The names it is for (at most `MAX_NAMES`).
    pub names: Vec<String>,
    pub self_issued: bool,
}

impl Certificate {
    pub(crate) fn of(info: &CertInfo) -> Self {
        Self {
            subject: clip(&info.subject, MAX_TEXT),
            issuer: clip(&info.issuer, MAX_TEXT),
            not_before: info.not_before,
            not_after: info.not_after,
            sha256: info.fingerprint(),
            names: info
                .names
                .iter()
                .take(MAX_NAMES)
                .map(|n| clip(n, 255))
                .collect(),
            self_issued: info.self_issued,
        }
    }
}

/// How a server's last TLS handshake went.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handshake {
    /// Normalized, as `trust::normalize_host`.
    pub host: String,
    pub port: u16,
    /// How the connection got to TLS (from its first byte, or STARTTLS).
    pub upgrade: Upgrade,
    /// The protocol version settled on ("TLS 1.3"), where the platform's
    /// TLS library says.
    #[serde(default)]
    pub version: Option<String>,
    /// The cipher suite, by the TLS library's name for it.
    #[serde(default)]
    pub cipher: Option<String>,
    #[serde(default)]
    pub certificate: Option<Certificate>,
    /// A certificate exception (Settings → Network → Certificates) let it
    /// through, rather than verification.
    #[serde(default)]
    pub exception: bool,
    /// The account's client certificate was presented.
    #[serde(default)]
    pub client_certificate: bool,
    /// The certificate was also checked against configured pins (Proton's
    /// API, its certificate pinning).
    #[serde(default)]
    pub pinned: bool,
    /// How long the handshake took, where it was timed (a connection only
    /// seen by its answers wasn't).
    #[serde(default)]
    pub millis: Option<u64>,
    /// Why it failed; `None` where it succeeded.
    #[serde(default)]
    pub error: Option<String>,
    /// When (Unix seconds).
    pub at: i64,
}

/// What a server says it can do, as last heard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Server {
    pub protocol: Protocol,
    /// Normalized, as `trust::normalize_host`.
    pub host: String,
    pub port: u16,
    /// The account whose connection heard it ("" where it was none's in
    /// particular): capabilities may differ by sign-in.
    #[serde(default)]
    pub account: String,
    /// Its capabilities as it names them (IMAP atoms, EHLO keywords with
    /// their parameters, JMAP capability URIs, DAV compliance classes).
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// The SASL mechanisms it offers.
    #[serde(default)]
    pub sasl: Vec<String>,
    /// Other things it said: its greeting, version, limits.
    #[serde(default)]
    pub details: Vec<(String, String)>,
    pub at: i64,
}

impl Server {
    /// A server's capabilities as heard just now: `capabilities` and `sasl`
    /// cut to their bounds, duplicates dropped.
    pub(crate) fn new(
        protocol: Protocol,
        host: &str,
        port: u16,
        capabilities: impl IntoIterator<Item = impl AsRef<str>>,
        sasl: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        Self {
            protocol,
            host: super::trust::normalize_host(host),
            port,
            account: ambient_account(),
            capabilities: bounded_list(capabilities),
            sasl: bounded_list(sasl),
            details: Vec::new(),
            at: now(),
        }
    }
    /// With a detail (empty values are left out).
    pub(crate) fn detail(mut self, key: &str, value: impl AsRef<str>) -> Self {
        let value = clip(value.as_ref(), MAX_TEXT);
        if !value.is_empty() && self.details.len() < MAX_DETAILS {
            self.details.push((clip(key, 64), value));
        }
        self
    }
    /// The key it is kept by: one per protocol, server and sign-in.
    pub fn key(&self) -> String {
        format!(
            "{}|{}|{}|{}",
            self.protocol.label(),
            self.host,
            self.port,
            self.account
        )
    }
    /// Whether it is kept by the same key as `other` (`key`), without
    /// making the keys.
    fn same_key(&self, other: &Self) -> bool {
        self.protocol == other.protocol
            && self.port == other.port
            && self.host == other.host
            && self.account == other.account
    }
    /// Whether it says the same as `other` (when aside).
    fn same_as(&self, other: &Self) -> bool {
        self.capabilities == other.capabilities
            && self.sasl == other.sasl
            && self.details == other.details
    }
}

impl Handshake {
    /// The key it is kept by: one per server (host and port).
    pub fn key(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// Whether anything is noted (Settings → Developer → Sync Diagnostics).
/// Tests note always: their backends' stores never turn it on, and each
/// test's notes are its own servers'.
static ENABLED: AtomicBool = AtomicBool::new(cfg!(test));

/// Whether connections note what they learn now.
pub(crate) fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Turns noting on or off; off forgets what was noted in this process.
pub(crate) fn set_enabled(on: bool) {
    let was = ENABLED.swap(on, Ordering::Relaxed);
    if was && !on {
        clear();
    }
}

/// The handshakes and servers noted in this process, and which changed
/// since `take_changes` last asked.
#[derive(Default)]
struct Registry {
    handshakes: Vec<Handshake>,
    servers: Vec<Server>,
    changed_handshakes: BTreeSet<String>,
    changed_servers: BTreeSet<String>,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry {
    handshakes: Vec::new(),
    servers: Vec::new(),
    changed_handshakes: BTreeSet::new(),
    changed_servers: BTreeSet::new(),
});

fn registry() -> std::sync::MutexGuard<'static, Registry> {
    REGISTRY.lock().unwrap_or_else(|e| e.into_inner())
}

/// `text` without control characters, at most `most` characters.
pub(crate) fn clip(text: &str, most: usize) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(most)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn bounded_list(items: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if out.len() >= MAX_CAPABILITIES {
            break;
        }
        let item = clip(item.as_ref(), MAX_CAPABILITY);
        if !item.is_empty() && !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// The account whose work runs on this thread (`proxy::scope`), if any.
fn ambient_account() -> String {
    super::proxy::Route::ambient()
        .account_id()
        .unwrap_or_default()
}

/// A TLS version as people name it.
pub(crate) fn version_name(protocol: native_tls::Protocol) -> &'static str {
    match protocol {
        native_tls::Protocol::Sslv3 => "SSL 3.0",
        native_tls::Protocol::Tlsv10 => "TLS 1.0",
        native_tls::Protocol::Tlsv11 => "TLS 1.1",
        native_tls::Protocol::Tlsv12 => "TLS 1.2",
        native_tls::Protocol::Tlsv13 => "TLS 1.3",
        // native_tls::Protocol is non-exhaustive.
        _ => "TLS",
    }
}

/// Notes a handshake to `host`:`port` that succeeded on `stream`, begun at
/// `started`.
pub(crate) fn note_handshake<S>(
    host: &str,
    port: u16,
    upgrade: Upgrade,
    stream: &native_tls::TlsStream<S>,
    exception: bool,
    client_certificate: bool,
    started: Instant,
) where
    S: std::io::Read + std::io::Write,
{
    if !enabled() {
        return;
    }
    note_handshake_parts(Seen {
        host,
        port,
        upgrade,
        der: stream
            .peer_certificate()
            .ok()
            .flatten()
            .and_then(|c| c.to_der().ok()),
        version: stream
            .negotiated_protocol()
            .ok()
            .flatten()
            .map(|p| version_name(p).to_owned()),
        cipher: stream.negotiated_cipher().ok().flatten(),
        exception,
        client_certificate,
        pinned: false,
        millis: Some(elapsed_millis(started)),
    });
}

/// What a successful handshake showed, for `note_handshake_parts`.
pub(crate) struct Seen<'a> {
    pub(crate) host: &'a str,
    pub(crate) port: u16,
    pub(crate) upgrade: Upgrade,
    /// The server's certificate (DER).
    pub(crate) der: Option<Vec<u8>>,
    pub(crate) version: Option<String>,
    pub(crate) cipher: Option<String>,
    pub(crate) exception: bool,
    pub(crate) client_certificate: bool,
    pub(crate) pinned: bool,
    pub(crate) millis: Option<u64>,
}

/// Notes a successful handshake from its parts (a web connection's are
/// read from reqwest's `TlsInfo`). The certificate is read again only
/// where it changed since last noted.
pub(crate) fn note_handshake_parts(seen: Seen<'_>) {
    if !enabled() {
        return;
    }
    let host = super::trust::normalize_host(seen.host);
    if host.is_empty() {
        return;
    }
    let fingerprint = seen.der.as_deref().map(|d| {
        use sha2::Digest as _;
        let digest: [u8; 32] = sha2::Sha256::digest(d).into();
        digest
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(":")
    });
    let kept = registry().certificate_of(&host, seen.port);
    let certificate = match (kept, fingerprint) {
        (Some(kept), Some(found)) if kept.sha256 == found => Some(kept),
        _ => seen
            .der
            .as_deref()
            .and_then(|d| CertInfo::parse(d).ok())
            .map(|info| Certificate::of(&info)),
    };
    let handshake = Handshake {
        host,
        port: seen.port,
        upgrade: seen.upgrade,
        version: seen.version.map(|v| clip(&v, 32)),
        cipher: seen.cipher.map(|c| clip(&c, 96)),
        certificate,
        exception: seen.exception,
        client_certificate: seen.client_certificate,
        pinned: seen.pinned,
        millis: seen.millis,
        error: None,
        at: now(),
    };
    registry().keep_handshake(handshake);
}

/// Notes a connection to `host`:`port` that failed for TLS with `error`,
/// where the handshake wasn't timed (another library's connection).
pub(crate) fn note_failure(host: &str, port: u16, upgrade: Upgrade, error: &str) {
    if !enabled() {
        return;
    }
    registry().keep_failure(host, port, upgrade, error, None);
}

/// Notes a handshake to `host`:`port` that failed with `error`.
pub(crate) fn note_handshake_failed(
    host: &str,
    port: u16,
    upgrade: Upgrade,
    error: &str,
    started: Instant,
) {
    if !enabled() {
        return;
    }
    registry().keep_failure(host, port, upgrade, error, Some(elapsed_millis(started)));
}

pub(crate) fn elapsed_millis(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

impl Registry {
    /// What was last seen of `host`:`port`'s certificate.
    fn certificate_of(&self, host: &str, port: u16) -> Option<Certificate> {
        self.handshakes
            .iter()
            .find(|h| h.host == host && h.port == port)
            .and_then(|h| h.certificate.clone())
    }

    fn keep_handshake(&mut self, handshake: Handshake) {
        self.handshakes
            .retain(|h| !(h.host == handshake.host && h.port == handshake.port));
        // Full: the one seen longest ago makes room (never this one).
        if self.handshakes.len() >= MAX_HANDSHAKES
            && let Some(oldest) = (0..self.handshakes.len()).min_by_key(|&i| self.handshakes[i].at)
        {
            let gone = self.handshakes.remove(oldest);
            self.changed_handshakes.remove(&gone.key());
        }
        self.changed_handshakes.insert(handshake.key());
        self.handshakes.push(handshake);
    }

    /// A failed handshake; what was last seen of the server's certificate
    /// stays, for comparing.
    fn keep_failure(
        &mut self,
        host: &str,
        port: u16,
        upgrade: Upgrade,
        error: &str,
        millis: Option<u64>,
    ) {
        let host = super::trust::normalize_host(host);
        if host.is_empty() {
            return;
        }
        let certificate = self.certificate_of(&host, port);
        self.keep_handshake(Handshake {
            host,
            port,
            upgrade,
            version: None,
            cipher: None,
            certificate,
            exception: false,
            client_certificate: false,
            pinned: false,
            millis,
            error: Some(clip(error, MAX_TEXT)),
            at: now(),
        });
    }

    fn note_server(&mut self, server: Server) {
        if server.host.is_empty() {
            return;
        }
        if let Some(kept) = self.servers.iter_mut().find(|s| s.same_key(&server)) {
            if kept.same_as(&server) && server.at - kept.at < 60 {
                return;
            }
            let key = server.key();
            *kept = server;
            self.changed_servers.insert(key);
            return;
        }
        // Full: the one heard longest ago makes room (never this one).
        if self.servers.len() >= MAX_SERVERS
            && let Some(oldest) = (0..self.servers.len()).min_by_key(|&i| self.servers[i].at)
        {
            let gone = self.servers.remove(oldest);
            self.changed_servers.remove(&gone.key());
        }
        self.changed_servers.insert(server.key());
        self.servers.push(server);
    }

    fn take_changes(&mut self) -> (Vec<Handshake>, Vec<Server>) {
        if self.changed_handshakes.is_empty() && self.changed_servers.is_empty() {
            return (Vec::new(), Vec::new());
        }
        let handshakes_changed = std::mem::take(&mut self.changed_handshakes);
        let servers_changed = std::mem::take(&mut self.changed_servers);
        let handshakes = self
            .handshakes
            .iter()
            .filter(|h| handshakes_changed.contains(&h.key()))
            .cloned()
            .collect();
        let servers = self
            .servers
            .iter()
            .filter(|s| servers_changed.contains(&s.key()))
            .cloned()
            .collect();
        (handshakes, servers)
    }

    fn restore_changes(&mut self, handshakes: &[Handshake], servers: &[Server]) {
        for h in handshakes {
            let key = h.key();
            if self.handshakes.iter().any(|k| k.key() == key) {
                self.changed_handshakes.insert(key);
            }
        }
        for s in servers {
            let key = s.key();
            if self.servers.iter().any(|k| k.key() == key) {
                self.changed_servers.insert(key);
            }
        }
    }

    fn snapshot(&self) -> (Vec<Handshake>, Vec<Server>) {
        let mut handshakes = self.handshakes.clone();
        let mut servers = self.servers.clone();
        handshakes.sort_by_key(|h| std::cmp::Reverse(h.at));
        servers.sort_by_key(|s| std::cmp::Reverse(s.at));
        (handshakes, servers)
    }
}

/// Notes what a server says it can do. A server saying again what it said
/// last is only noted as heard again once a minute, so a sync that
/// connects often doesn't write it each time.
pub(crate) fn note_server(server: Server) {
    if !enabled() {
        return;
    }
    registry().note_server(server);
}

/// The handshakes and servers noted since this was last asked, for saving.
pub(crate) fn take_changes() -> (Vec<Handshake>, Vec<Server>) {
    registry().take_changes()
}

/// Puts back changes `take_changes` gave that couldn't be saved, so the
/// next save tries them again (unless newer ones replaced them).
pub(crate) fn restore_changes(handshakes: &[Handshake], servers: &[Server]) {
    registry().restore_changes(handshakes, servers);
}

/// Everything noted in this process, newest first.
pub(crate) fn snapshot() -> (Vec<Handshake>, Vec<Server>) {
    registry().snapshot()
}

/// Forgets everything noted in this process (Settings → Developer → Sync Diagnostics →
/// Clear).
pub(crate) fn clear() {
    *registry() = Registry::default();
}

/// Forgets what account `id`'s own connections heard (the account is
/// gone). Handshakes are servers', not accounts': they stay.
pub(crate) fn forget_account(id: &str) {
    let mut registry = registry();
    let gone: Vec<String> = registry
        .servers
        .iter()
        .filter(|s| s.account == id)
        .map(Server::key)
        .collect();
    registry.servers.retain(|s| s.account != id);
    for key in gone {
        registry.changed_servers.remove(&key);
    }
}

/// The RFC a capability comes from, where Picacho knows one: `capability`
/// as `protocol`'s server names it (IMAP's `CONDSTORE`, `AUTH=PLAIN`;
/// SMTP's `SIZE 35882577`; a JMAP capability URI; a DAV compliance class;
/// a Sieve extension). Case doesn't matter, nor a parameter after `=` or
/// a space.
pub fn rfc(protocol: Protocol, capability: &str) -> Option<u16> {
    let full = capability.trim();
    let upper = full.to_ascii_uppercase();
    // `AUTH=PLAIN`, `THREAD=REFERENCES`, `SIZE 35882577`, `LIMITS RCPTMAX=…`.
    let name = upper
        .split(['=', ' '])
        .next()
        .unwrap_or_default()
        .to_owned();
    match protocol {
        Protocol::Imap => imap_rfc(&upper, &name),
        Protocol::Smtp => smtp_rfc(&name),
        Protocol::Pop3 => pop_rfc(&name),
        Protocol::ManageSieve => sieve_rfc(&upper, &name, full),
        Protocol::Jmap => jmap_rfc(full),
        Protocol::CalDav | Protocol::CardDav | Protocol::WebDav => dav_rfc(full),
        _ => None,
    }
}

fn imap_rfc(upper: &str, name: &str) -> Option<u16> {
    Some(match name {
        "IMAP4REV1" => 3501,
        "IMAP4REV2" => 9051,
        "STARTTLS" | "LOGINDISABLED" => 3501,
        "AUTH" => 3501,
        "IDLE" => 2177,
        "NAMESPACE" => 2342,
        "UIDPLUS" => 4315,
        "MOVE" => 6851,
        "CONDSTORE" | "QRESYNC" => 7162,
        "ENABLE" => 5161,
        "LITERAL+" | "LITERAL-" => 7888,
        "SASL-IR" => 4959,
        "SPECIAL-USE" | "CREATE-SPECIAL-USE" => 6154,
        "LIST-EXTENDED" => 5258,
        "LIST-STATUS" => 5819,
        "ESEARCH" => 4731,
        "SEARCHRES" => 5182,
        "SORT" | "THREAD" => 5256,
        "ESORT" | "CONTEXT" => 5267,
        "ID" => 2971,
        "COMPRESS" => 4978,
        "UTF8" => 6855,
        "QUOTA" | "QUOTASET" => 9208,
        "ACL" | "RIGHTS" => 4314,
        "METADATA" | "METADATA-SERVER" => 5464,
        "NOTIFY" => 5465,
        "OBJECTID" => 8474,
        "PREVIEW" => 8970,
        "SAVEDATE" => 8514,
        "STATUS" if upper.starts_with("STATUS=SIZE") => 8438,
        "APPENDLIMIT" => 7889,
        "BINARY" => 3516,
        "CATENATE" => 4469,
        "URLAUTH" | "URLAUTH=BINARY" => 4467,
        "CONVERT" => 5259,
        "WITHIN" => 5032,
        "I18NLEVEL" | "LANGUAGE" => 5255,
        "UNSELECT" => 3691,
        "CHILDREN" => 3348,
        "MULTIAPPEND" => 3502,
        "IMAPSIEVE" => 6785,
        "FILTERS" => 5466,
        "MULTISEARCH" => 7377,
        "LIST-METADATA" => 9590,
        "LIST-MYRIGHTS" => 8440,
        "REPLACE" => 8508,
        "UNAUTHENTICATE" => 8437,
        "UIDONLY" => 9586,
        "UIDBATCHES" => 10022,
        "INPROGRESS" => 9585,
        "JMAPACCESS" => 9698,
        "MAILBOX-REFERRALS" => 2193,
        "LOGIN-REFERRALS" => 2221,
        "SEARCH" if upper.starts_with("SEARCH=FUZZY") => 6203,
        "ANNOTATE-EXPERIMENT-1" => 5257,
        "PARTIAL" => 9394,
        "MESSAGELIMIT" | "SAVELIMIT" => 9738,
        _ => return None,
    })
}

fn smtp_rfc(name: &str) -> Option<u16> {
    Some(match name {
        "SIZE" => 1870,
        "PIPELINING" => 2920,
        "8BITMIME" => 6152,
        "SMTPUTF8" => 6531,
        "STARTTLS" => 3207,
        "AUTH" => 4954,
        "ENHANCEDSTATUSCODES" => 2034,
        "DSN" => 3461,
        "CHUNKING" | "BINARYMIME" => 3030,
        "REQUIRETLS" => 8689,
        "DELIVERBY" => 2852,
        "FUTURERELEASE" => 4865,
        "MT-PRIORITY" => 6710,
        "LIMITS" => 9422,
        "BURL" => 4468,
        "SUBMITTER" => 4405,
        "MTRK" => 3885,
        "RRVS" => 7293,
        "CONPERM" | "CONNEG" => 4141,
        "ETRN" => 1985,
        "ATRN" => 2645,
        "HELP" | "VRFY" | "EXPN" => 5321,
        "NO-SOLICITING" => 3865,
        "CHECKPOINT" => 1845,
        _ => return None,
    })
}

fn pop_rfc(name: &str) -> Option<u16> {
    Some(match name {
        "TOP" | "USER" | "RESP-CODES" | "LOGIN-DELAY" | "PIPELINING" | "EXPIRE" | "UIDL"
        | "IMPLEMENTATION" => 2449,
        "SASL" => 5034,
        "STLS" => 2595,
        "UTF8" | "LANG" => 6856,
        "AUTH-RESP-CODE" => 3206,
        _ => return None,
    })
}

fn sieve_rfc(upper: &str, name: &str, full: &str) -> Option<u16> {
    // ManageSieve's own capabilities first, then Sieve's extensions (as
    // the SIEVE capability lists them, lowercase).
    match name {
        "SASL" | "SIEVE" | "STARTTLS" | "VERSION" | "MAXREDIRECTS" | "OWNER" | "LANGUAGE"
        | "IMPLEMENTATION" => return Some(5804),
        "NOTIFY" if upper.starts_with("NOTIFY ") => return Some(5804),
        _ => {}
    }
    let extension = full.to_ascii_lowercase();
    Some(match extension.as_str() {
        "fileinto" | "envelope" | "encoded-character" => 5228,
        "reject" | "ereject" => 5429,
        "vacation" => 5230,
        "vacation-seconds" => 6131,
        "imap4flags" => 5232,
        "relational" => 5231,
        "subaddress" => 5233,
        "copy" => 3894,
        "body" => 5173,
        "date" | "index" => 5260,
        "variables" => 5229,
        "include" => 6609,
        "mailbox" | "mboxmetadata" | "servermetadata" => 5490,
        "enotify" => 5435,
        "ihave" => 5463,
        "editheader" => 5293,
        "duplicate" => 7352,
        "spamtest" | "spamtestplus" | "virustest" => 5235,
        "environment" => 5183,
        "foreverypart" | "mime" | "extracttext" | "replace" | "enclose" => 5703,
        "special-use" => 8579,
        "fcc" => 8580,
        "mailboxid" => 9042,
        "extlists" => 6134,
        "convert" => 6558,
        "envelope-dsn" | "envelope-deliverby" | "redirect-dsn" | "redirect-deliverby" => 6009,
        "imapsieve" => 6785,
        e if e.starts_with("comparator-i;ascii-numeric") => 4790,
        _ => return None,
    })
}

fn jmap_rfc(uri: &str) -> Option<u16> {
    Some(match uri.trim().to_ascii_lowercase().as_str() {
        "urn:ietf:params:jmap:core" => 8620,
        "urn:ietf:params:jmap:mail"
        | "urn:ietf:params:jmap:submission"
        | "urn:ietf:params:jmap:vacationresponse" => 8621,
        "urn:ietf:params:jmap:websocket" => 8887,
        "urn:ietf:params:jmap:mdn" => 9007,
        "urn:ietf:params:jmap:smimeverify" => 9219,
        "urn:ietf:params:jmap:blob" => 9404,
        "urn:ietf:params:jmap:quota" => 9425,
        "urn:ietf:params:jmap:contacts" => 9610,
        "urn:ietf:params:jmap:sieve" => 9661,
        "urn:ietf:params:jmap:webpush-vapid" => 9749,
        _ => return None,
    })
}

fn dav_rfc(class: &str) -> Option<u16> {
    Some(match class.trim().to_ascii_lowercase().as_str() {
        "1" | "2" | "3" => 4918,
        "access-control" => 3744,
        "calendar-access" => 4791,
        "addressbook" => 6352,
        "calendar-auto-schedule" => 6638,
        "extended-mkcol" => 5689,
        "bind" => 5842,
        "calendar-no-timezone" => 7809,
        "calendar-managed-attachments" => 8607,
        "ordered-collections" => 3648,
        "redirectrefs" => 4437,
        _ => return None,
    })
}

/// A DAV server's protocol, from its compliance classes.
pub(crate) fn dav_protocol(classes: &[String]) -> Protocol {
    if classes.iter().any(|c| c == "calendar-access") {
        Protocol::CalDav
    } else if classes.iter().any(|c| c == "addressbook") {
        Protocol::CardDav
    } else {
        Protocol::WebDav
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_name_their_rfcs() {
        assert_eq!(rfc(Protocol::Imap, "CONDSTORE"), Some(7162));
        assert_eq!(rfc(Protocol::Imap, "auth=plain"), Some(3501));
        assert_eq!(rfc(Protocol::Imap, "THREAD=REFERENCES"), Some(5256));
        assert_eq!(rfc(Protocol::Imap, "STATUS=SIZE"), Some(8438));
        assert_eq!(rfc(Protocol::Imap, "X-GM-EXT-1"), None);
        assert_eq!(rfc(Protocol::Smtp, "SIZE 35882577"), Some(1870));
        assert_eq!(rfc(Protocol::Smtp, "LIMITS RCPTMAX=100"), Some(9422));
        assert_eq!(rfc(Protocol::Pop3, "SASL PLAIN"), Some(5034));
        assert_eq!(rfc(Protocol::ManageSieve, "vacation"), Some(5230));
        assert_eq!(rfc(Protocol::ManageSieve, "SIEVE"), Some(5804));
        assert_eq!(rfc(Protocol::Jmap, "urn:ietf:params:jmap:mail"), Some(8621));
        assert_eq!(rfc(Protocol::CalDav, "calendar-auto-schedule"), Some(6638));
        assert_eq!(rfc(Protocol::Graph, "anything"), None);
    }

    #[test]
    fn text_is_clipped_and_lists_bounded() {
        assert_eq!(clip("a\r\nb", 10), "a  b");
        assert_eq!(clip(&"x".repeat(1000), 5), "xxxxx");
        let many: Vec<String> = (0..1000).map(|i| format!("CAP{i}")).collect();
        let list = bounded_list(&many);
        assert_eq!(list.len(), MAX_CAPABILITIES);
        assert_eq!(bounded_list(["A", "A", "", "B"]), vec!["A", "B"]);
    }

    #[test]
    fn sieve_extensions_name_their_rfcs() {
        for (extension, rfc) in [
            ("ihave", 5463),
            ("environment", 5183),
            ("envelope-dsn", 6009),
            ("redirect-dsn", 6009),
            ("envelope-deliverby", 6009),
            ("redirect-deliverby", 6009),
            ("convert", 6558),
        ] {
            assert_eq!(super::rfc(Protocol::ManageSieve, extension), Some(rfc));
        }
    }

    #[test]
    fn servers_are_kept_once_bounded_and_saved_once_changed() {
        let mut registry = Registry::default();
        for i in 0..(MAX_SERVERS + 10) {
            registry.note_server(Server::new(
                Protocol::Imap,
                &format!("imap{i}.example.com"),
                993,
                ["IMAP4rev1"],
                ["PLAIN"],
            ));
        }
        let (_, servers) = registry.snapshot();
        assert_eq!(servers.len(), MAX_SERVERS);
        // Heard in the same second: the last heard stays, the first went.
        let last = format!("imap{}.example.com", MAX_SERVERS + 9);
        assert!(servers.iter().any(|s| s.host == last));
        assert!(!servers.iter().any(|s| s.host == "imap0.example.com"));
        let (_, changed) = registry.take_changes();
        assert_eq!(changed.len(), MAX_SERVERS);
        assert!(registry.take_changes().1.is_empty());
        // Said again, unchanged, within the minute: nothing to save.
        registry.note_server(Server::new(
            Protocol::Imap,
            "imap20.example.com",
            993,
            ["IMAP4rev1"],
            ["PLAIN"],
        ));
        assert!(registry.take_changes().1.is_empty());
        // Changed: saved again.
        registry.note_server(Server::new(
            Protocol::Imap,
            "imap20.example.com",
            993,
            ["IMAP4rev1", "IDLE"],
            ["PLAIN"],
        ));
        let (_, changed) = registry.take_changes();
        assert_eq!(changed.len(), 1);
        registry.restore_changes(&[], &changed);
        assert_eq!(registry.take_changes().1.len(), 1);
    }

    /// A real handshake (over loopback) is noted with the version and
    /// cipher suite native-tls says it settled on (Picacho's patch 0001),
    /// and the server's certificate.
    #[test]
    fn handshakes_are_noted_with_their_parameters() {
        let (cert, key) = crate::sync::client_tls::tests::made("localhost", 30);
        let der = crate::sync::client_tls::tests::pkcs12(&cert, &key, "pw");
        let identity = native_tls::Identity::from_pkcs12(&der, "pw").unwrap();
        let acceptor = native_tls::TlsAcceptor::new(identity).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = crate::sys::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let mut tls = acceptor.accept(socket).unwrap();
            use std::io::Read as _;
            let mut byte = [0u8; 1];
            let _ = tls.read(&mut byte);
        });
        let connector = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .unwrap();
        let started = Instant::now();
        let socket = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let mut stream = connector.connect("localhost", socket).unwrap();
        note_handshake(
            "localhost",
            port,
            Upgrade::None,
            &stream,
            false,
            false,
            started,
        );
        use std::io::Write as _;
        stream.write_all(b"x").unwrap();
        server.join().unwrap();
        let (handshakes, _) = snapshot();
        let noted = handshakes
            .iter()
            .find(|h| h.host == "localhost" && h.port == port)
            .expect("noted");
        assert!(
            matches!(noted.version.as_deref(), Some("TLS 1.2" | "TLS 1.3")),
            "{:?}",
            noted.version
        );
        assert!(noted.cipher.as_deref().is_some_and(|c| !c.is_empty()));
        let certificate = noted.certificate.as_ref().expect("certificate");
        assert_eq!(certificate.subject, "localhost");
        assert!(certificate.self_issued);
        assert_eq!(certificate.sha256.len(), 32 * 3 - 1);
        assert!(noted.error.is_none());
    }

    #[test]
    fn failed_handshakes_keep_the_certificate_last_seen() {
        let mut registry = Registry::default();
        registry.keep_handshake(Handshake {
            host: "mail.example.com".into(),
            port: 993,
            upgrade: Upgrade::None,
            version: Some("TLS 1.3".into()),
            cipher: Some("TLS_AES_256_GCM_SHA384".into()),
            certificate: Some(Certificate {
                subject: "mail.example.com".into(),
                issuer: "Example CA".into(),
                not_before: 0,
                not_after: 1,
                sha256: "AA".into(),
                names: vec![],
                self_issued: false,
            }),
            exception: false,
            client_certificate: false,
            pinned: false,
            millis: Some(12),
            error: None,
            at: 1,
        });
        registry.keep_failure(
            "Mail.Example.com",
            993,
            Upgrade::None,
            "certificate verify failed",
            Some(3),
        );
        let (handshakes, _) = registry.snapshot();
        assert_eq!(handshakes.len(), 1);
        assert_eq!(
            handshakes[0].error.as_deref(),
            Some("certificate verify failed")
        );
        assert_eq!(
            handshakes[0]
                .certificate
                .as_ref()
                .map(|c| c.sha256.as_str()),
            Some("AA")
        );
        assert_eq!(handshakes[0].version, None);
        assert!(handshakes[0].key() == "mail.example.com:993");
    }
}
