//! The proxy Picacho's connections go through (Settings → Network): the
//! system's (its environment variables, or macOS's and Windows' settings),
//! none, one given by hand (HTTP or SOCKS5), Tor, or a proxy
//! auto-configuration (PAC) file.
//!
//! Web requests (reqwest) ask `for_url_for` for each request's proxy, so a
//! change applies to clients already built. Mail servers (IMAP, POP3,
//! SMTP, ManageSieve) and the other plain TCP connections open through
//! `connect`, which makes the tunnel itself: HTTP CONNECT, SOCKS5 or
//! SOCKS4a (`tunnel`).
//!
//! This computer (`localhost`, 127.0.0.0/8, ::1) is always reached
//! directly: Proton Mail Bridge and other local servers listen there, and
//! no proxy can reach them for Picacho. With Tor, nothing else is: names
//! are looked up by Tor (SOCKS5 with the name), the DNS checks Picacho
//! would make itself (DKIM, SPF, DMARC, DANE) are left out
//! (`local_dns_allowed`), and each server gets its own circuit (stream
//! isolation by SOCKS credentials).
//!
//! Each account may have settings of its own instead of the profile's
//! (`save_account`): a personal account over Tor or a SOCKS5 proxy beside
//! a work account that goes straight to its Exchange server or follows the
//! company's PAC file. A connection follows its `Route`: the account it is
//! for, carried with what makes it (an IMAP sign-in, an SMTP `Endpoint`, a
//! web client's `trust::Tls`), or the thread's (`scope`, set where work for
//! one account runs), captured when a web client is built. A connection
//! made for no account in particular (`Route::default`) follows the
//! profile, except to a server only accounts with settings of their own
//! use (their incoming and outgoing servers): then theirs, the most private
//! where they differ (`State::claims`), so work that didn't say whose it
//! was doesn't leave an account's Tor. Accounts with settings of their own
//! have their own Tor circuits, their own PAC file's answers, and their own
//! proxy password in the keychain.
//!
//! An organization's policy (`manage::policy`) may set the profile's
//! settings (`set_managed`): as the default while none were saved, or, when
//! locked, in place of the profile's and accounts' own, which Settings then
//! can't change. Such settings carry no password.
mod pac;
mod tunnel;

/// What's allocated since a limit was set: for measuring memory in tests.
#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
pub(crate) use pac::allocated_since_limit;
/// A PAC file's own process (`main.rs`): its flag, its entry point, and
/// the allocator that limits its memory (which the attachment preview's
/// PDF renderer's process uses too).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) use pac::{
    LimitedAllocator,
    child::{FLAG as PAC_WORKER_FLAG, main as pac_worker},
    limit_memory as limit_process_memory,
};
pub(crate) use tunnel::TunnelError;

use hyper_util::client::proxy::matcher::Matcher;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::marker::PhantomData;
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The preference the settings are saved under (JSON), in the database:
/// it may hold a user name, so it isn't in the plain settings file, and
/// it belongs to this computer's network, so it isn't shared.
pub const PREFERENCE: &str = "network_proxy";
/// The keychain entry of the proxy's password.
const PASSWORD_SECRET: &str = "network-proxy-password";
/// The preference accounts' own settings are saved under (a JSON object of
/// `Settings` by account id), beside the profile's and for the same
/// reasons: in the database, not shared.
pub const ACCOUNTS_PREFERENCE: &str = "network_proxy_accounts";
/// The keychain entry of an account's own proxy password: this, then the
/// account's id.
const ACCOUNT_PASSWORD_PREFIX: &str = "network-proxy-password-account-";
/// The most accounts with settings of their own, and the longest JSON
/// they're read from: past these, the saved value isn't Picacho's.
const MAX_ACCOUNT_ROUTES: usize = 256;
const MAX_ACCOUNTS_JSON: usize = 2 * 1024 * 1024;
/// The most servers accounts' settings claim for connections made for no
/// account in particular (`State::claims`).
const MAX_CLAIMED_HOSTS: usize = 4096;
/// The most web clients `kept_client` keeps for each use: one per route
/// asked for, the least recently built going first.
const MAX_KEPT_CLIENTS: usize = 16;
/// How long fetching a PAC file may take.
pub(crate) const FETCH_TIMEOUT: Duration = Duration::from_secs(10);
/// Tor's SOCKS port (the Tor daemon's; Tor Browser's is 9150).
pub const DEFAULT_TOR_PORT: u16 = 9050;
pub const DEFAULT_TOR_HOST: &str = "127.0.0.1";
/// The usual ports, suggested in Settings.
pub const DEFAULT_HTTP_PORT: u16 = 8080;
pub const DEFAULT_SOCKS_PORT: u16 = 1080;
/// The longest bypass list and PAC address taken.
const MAX_BYPASS: usize = 4096;
const MAX_URL: usize = 2048;
/// At most this many proxy names PAC files named are remembered (for
/// `is_proxy_host`).
const MAX_KNOWN_HOSTS: usize = 64;

/// Where connections go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// The system's proxy settings.
    #[default]
    System,
    /// Straight to every server, whatever the system says.
    Direct,
    /// The proxy given in `Settings`.
    Manual,
    /// Tor's SOCKS port.
    Tor,
    /// A proxy auto-configuration file.
    Pac,
}

/// What kind of proxy one given by hand is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// HTTP, tunnelling with CONNECT.
    #[default]
    Http,
    Socks5,
}

/// Settings → Network.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    pub kind: Kind,
    pub host: String,
    pub port: u16,
    /// For a proxy that asks who is connecting (and, with a PAC file, for
    /// the proxies it names). Empty: none.
    pub username: String,
    /// The password is in the keychain (`PASSWORD_SECRET`).
    pub has_password: bool,
    /// SOCKS5: the proxy looks names up (rather than this computer).
    pub remote_dns: bool,
    pub tor_host: String,
    pub tor_port: u16,
    pub pac_url: String,
    /// Servers reached directly, comma-separated, as `NO_PROXY` writes
    /// them (`example.com, .corp, 10.0.0.0/8, <local>`).
    pub bypass: String,
    /// Mail servers go through the proxy too, not only web requests.
    pub mail: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::System,
            kind: Kind::Http,
            host: String::new(),
            port: 0,
            username: String::new(),
            has_password: false,
            remote_dns: true,
            tor_host: DEFAULT_TOR_HOST.into(),
            tor_port: DEFAULT_TOR_PORT,
            pac_url: String::new(),
            bypass: String::new(),
            mail: true,
        }
    }
}

/// What's wrong with settings, for Settings to point at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Host,
    Port,
    User,
    Password,
    TorHost,
    TorPort,
    PacUrl,
    Bypass,
}
impl Problem {
    pub fn message(self) -> String {
        match self {
            Self::Host => t!("sync-proxy-problem-host").into(),
            Self::Port => t!("sync-proxy-problem-port").into(),
            Self::User => t!("sync-proxy-problem-user").into(),
            Self::Password => t!("sync-proxy-problem-password").into(),
            Self::TorHost => t!("sync-proxy-problem-tor-host").into(),
            Self::TorPort => t!("sync-proxy-problem-tor-port").into(),
            Self::PacUrl => t!("sync-proxy-problem-pac-url").into(),
            Self::Bypass => t!("sync-proxy-problem-bypass").into(),
        }
    }
}

/// A host name as a proxy is given it: ASCII (international names in their
/// `xn--` form), lowercase, without brackets around an IPv6 address.
/// `None` if it can't be one.
fn proxy_host(text: &str) -> Option<String> {
    let text = text.trim().trim_matches(['[', ']']);
    if text.is_empty() || text.len() > 253 {
        return None;
    }
    if let Ok(ip) = text.parse::<IpAddr>() {
        return Some(ip.to_string());
    }
    let ascii = idna::domain_to_ascii(text).ok()?;
    let ok = !ascii.is_empty()
        && ascii.len() <= 253
        && ascii.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        });
    ok.then_some(ascii)
}

impl Settings {
    /// Trimmed, with host names in their ASCII form where they can be.
    pub fn normalized(mut self) -> Self {
        for host in [&mut self.host, &mut self.tor_host] {
            let trimmed = host.trim().to_owned();
            *host = proxy_host(&trimmed).unwrap_or(trimmed);
        }
        self.username = self.username.trim().to_owned();
        self.pac_url = self.pac_url.trim().to_owned();
        self.bypass = self
            .bypass
            .split([',', ';', '\n'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        self
    }

    /// Whether the settings can be used; `password` is one being set now.
    pub fn check(&self, password: Option<&str>) -> Result<(), Problem> {
        let user_ok = self.username.len() <= 255
            && !self.username.chars().any(char::is_control)
            // Basic authentication can't carry a colon in the user name
            // (RFC 7617 §2).
            && !(self.kind == Kind::Http && self.username.contains(':'));
        let password_ok = password.is_none_or(|p| {
            p.len() <= 255 && !p.chars().any(|c| c == '\0' || c == '\r' || c == '\n')
        });
        match self.mode {
            Mode::System | Mode::Direct => Ok(()),
            Mode::Manual => {
                if proxy_host(&self.host).is_none() {
                    return Err(Problem::Host);
                }
                if self.port == 0 {
                    return Err(Problem::Port);
                }
                if !user_ok {
                    return Err(Problem::User);
                }
                if !password_ok {
                    return Err(Problem::Password);
                }
                self.check_bypass()
            }
            Mode::Tor => {
                if proxy_host(&self.tor_host).is_none() {
                    return Err(Problem::TorHost);
                }
                if self.tor_port == 0 {
                    return Err(Problem::TorPort);
                }
                Ok(())
            }
            Mode::Pac => {
                let url_ok = self.pac_url.len() <= MAX_URL
                    && url::Url::parse(&self.pac_url).is_ok_and(|u| {
                        matches!(u.scheme(), "http" | "https" | "file")
                            && (u.scheme() == "file" || u.host_str().is_some())
                    });
                if !url_ok {
                    return Err(Problem::PacUrl);
                }
                if !user_ok {
                    return Err(Problem::User);
                }
                if !password_ok {
                    return Err(Problem::Password);
                }
                self.check_bypass()
            }
        }
    }

    fn check_bypass(&self) -> Result<(), Problem> {
        if self.bypass.len() > MAX_BYPASS || self.bypass.chars().any(char::is_control) {
            Err(Problem::Bypass)
        } else {
            Ok(())
        }
    }

    /// As an account's own settings: they cover every connection of the
    /// account's, its mail servers' too (the profile's "mail servers too"
    /// is the profile's choice; an account choosing its own route chose it
    /// for all of them).
    fn for_account(mut self) -> Self {
        self.mail = true;
        self
    }

    /// Whether connections may be made through these settings at all with
    /// a proxy of their own (for `configured`).
    fn proxied(&self) -> bool {
        matches!(self.mode, Mode::Manual | Mode::Tor | Mode::Pac)
    }
}

/// Whether `id` can be an account's id here: what Picacho makes (UUIDs) and
/// tests use, and nothing that could change the keychain entry's meaning.
pub(crate) fn valid_account_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'@'))
}

/// The keychain entry of account `id`'s own proxy password.
fn account_secret(id: &str) -> String {
    format!("{ACCOUNT_PASSWORD_PREFIX}{id}")
}

/// How a proxy is spoken to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Protocol {
    Http,
    /// HTTP over TLS to the proxy: web requests only (reqwest speaks it;
    /// the mail connections here don't).
    Https,
    Socks4,
    Socks5 {
        /// The proxy looks the server's name up.
        remote_dns: bool,
    },
}

/// Whose credentials a proxy gets. Its `Debug` leaves them out.
#[derive(Clone)]
enum Auth {
    None,
    /// The user name and password in Settings (keychain).
    Configured,
    /// Tor's stream isolation: credentials of their own per server.
    Isolated,
    /// A user name and password the system's settings gave.
    Given(String, Zeroizing<String>),
    /// A whole `Proxy-Authorization` value the system's settings gave.
    Header(Zeroizing<String>),
}

impl std::fmt::Debug for Auth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::None => "None",
            Self::Configured => "Configured",
            Self::Isolated => "Isolated",
            Self::Given(..) => "Given(…)",
            Self::Header(_) => "Header(…)",
        })
    }
}

/// A proxy to go through.
#[derive(Clone, Debug)]
pub(crate) struct Hop {
    protocol: Protocol,
    host: String,
    port: u16,
    auth: Auth,
}
impl Hop {
    /// How Settings names it: `socks5://host:port`, without credentials.
    fn label(&self) -> String {
        let scheme = match self.protocol {
            Protocol::Http => "http",
            Protocol::Https => "https",
            Protocol::Socks4 => "socks4a",
            Protocol::Socks5 { remote_dns: true } => "socks5h",
            Protocol::Socks5 { remote_dns: false } => "socks5",
        };
        format!("{scheme}://{}", authority(&self.host, self.port))
    }
}

/// One way to a server.
#[derive(Clone, Debug)]
pub(crate) enum Way {
    Direct,
    Proxy(Hop),
}

/// `host:port`, an IPv6 address in brackets.
fn authority(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// What kind of connection is being made: mail protocols go by Settings'
/// "mail servers too"; PAC files are told the protocol by the URL's scheme
/// (as Thunderbird tells them: `imap://host:port/`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Imap,
    Pop,
    Smtp,
    Sieve,
    /// Message tracking (MTQP, RFC 3887).
    Mtqp,
    /// HTTPS by hand (WebSocket push).
    Web,
    /// Directories (LDAP and LDAPS), for the address book.
    Ldap,
}
impl Service {
    fn scheme(self) -> &'static str {
        match self {
            Self::Imap => "imap",
            Self::Pop => "pop",
            Self::Smtp => "smtp",
            Self::Sieve => "sieve",
            Self::Mtqp => "mtqp",
            Self::Web => "https",
            Self::Ldap => "ldap",
        }
    }
    fn mail(self) -> bool {
        self != Self::Web
    }
    /// The service a mail port usually is, for probing servers.
    pub fn for_port(port: u16) -> Self {
        match port {
            110 | 995 => Self::Pop,
            143 | 993 => Self::Imap,
            4190 => Self::Sieve,
            _ => Self::Smtp,
        }
    }
}

/// Whether `host` is this computer, which is never reached through a proxy.
pub(crate) fn loopback(host: &str) -> bool {
    let host = host.trim_matches(['[', ']']).trim_end_matches('.');
    if host.eq_ignore_ascii_case("localhost")
        || host
            .get(host.len().saturating_sub(10)..)
            .is_some_and(|tail| tail.eq_ignore_ascii_case(".localhost"))
    {
        return true;
    }
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => v4.is_loopback(),
        Ok(IpAddr::V6(v6)) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
        Err(_) => false,
    }
}

/// Servers to reach directly: a `NO_PROXY`-style list, plus `<local>` for
/// names without a dot (Windows' and browsers' word for the intranet).
struct Bypass {
    matcher: Option<Matcher>,
    plain_names: bool,
}
impl Bypass {
    fn new(list: &str) -> Self {
        let mut plain_names = false;
        let rest: Vec<&str> = list
            .split(',')
            .map(str::trim)
            .filter(|entry| {
                if entry.eq_ignore_ascii_case("<local>") {
                    plain_names = true;
                    false
                } else {
                    !entry.is_empty()
                }
            })
            .collect();
        // hyper-util's own NO_PROXY rules, through a matcher whose proxy is
        // never used: a host it doesn't intercept is in the list.
        let matcher = (!rest.is_empty()).then(|| {
            Matcher::builder()
                .all("http://bypass.invalid:9")
                .no(rest.join(","))
                .build()
        });
        Self {
            matcher,
            plain_names,
        }
    }
    fn contains(&self, host: &str) -> bool {
        let bare = host.trim_matches(['[', ']']);
        if self.plain_names && !bare.contains('.') && !bare.contains(':') {
            return true;
        }
        let Some(matcher) = &self.matcher else {
            return false;
        };
        let uri = format!("http://{}/", authority_host(bare));
        uri.parse::<http::Uri>()
            .is_ok_and(|uri| matcher.intercept(&uri).is_none())
    }
}

/// A host as a URL's authority writes it (IPv6 in brackets).
fn authority_host(host: &str) -> String {
    if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_owned()
    }
}

/// The settings in effect, with what they need at hand: the profile's, or
/// an account's own.
pub(crate) struct Active {
    settings: Settings,
    /// The keychain entry of the password (`PASSWORD_SECRET`, or an
    /// account's `account_secret`).
    secret: String,
    /// The password, once read from the keychain: `None` until then.
    password: Mutex<Option<Option<Zeroizing<String>>>>,
    /// System: web requests' proxies, as reqwest would find them.
    system_web: Option<Matcher>,
    /// System: mail's proxy, `ALL_PROXY` (with `NO_PROXY`): the variables
    /// for every protocol. `HTTP(S)_PROXY` are for the web, and their
    /// proxies often allow CONNECT to port 443 only.
    system_mail: Option<Matcher>,
    bypass: Bypass,
    pac: Option<Arc<pac::Pac>>,
    /// The proxies' own names (lowercase), which may be on the local
    /// network: `public_net`'s checks let them through.
    known_hosts: Mutex<HashSet<String>>,
    /// Tor's stream isolation: this run's own SOCKS user name.
    nonce: String,
}

impl Active {
    /// The profile's settings, with their own PAC worker.
    fn new(settings: Settings, password: Option<Option<Zeroizing<String>>>) -> Self {
        Self::with_secret(
            settings,
            password,
            PASSWORD_SECRET.to_owned(),
            &mut PacPool::default(),
        )
    }

    /// Settings whose password is in the keychain as `secret`; a PAC file
    /// another of the same build already runs is shared (`pacs`).
    fn with_secret(
        settings: Settings,
        password: Option<Option<Zeroizing<String>>>,
        secret: String,
        pacs: &mut PacPool,
    ) -> Self {
        let (system_web, system_mail) = if settings.mode == Mode::System {
            let env = |names: [&str; 2]| {
                names
                    .iter()
                    .find_map(|n| std::env::var(n).ok())
                    .unwrap_or_default()
            };
            let all = env(["ALL_PROXY", "all_proxy"]);
            let mail = (!all.trim().is_empty()).then(|| {
                Matcher::builder()
                    .all(all)
                    .no(env(["NO_PROXY", "no_proxy"]))
                    .build()
            });
            (Some(Matcher::from_system()), mail)
        } else {
            (None, None)
        };
        let pac = (settings.mode == Mode::Pac).then(|| pacs.get(&settings.pac_url));
        let mut known = HashSet::new();
        match settings.mode {
            Mode::Manual => {
                known.insert(settings.host.to_ascii_lowercase());
            }
            Mode::Tor => {
                known.insert(settings.tor_host.to_ascii_lowercase());
            }
            _ => {}
        }
        for matcher in [&system_web, &system_mail].into_iter().flatten() {
            for probe in ["http://example.com/", "https://example.com/"] {
                if let Some(host) =
                    matcher
                        .intercept(&http::Uri::from_static(probe))
                        .and_then(|i| {
                            i.uri()
                                .host()
                                .map(|h| h.trim_matches(['[', ']']).to_ascii_lowercase())
                        })
                {
                    known.insert(host);
                }
            }
        }
        let bypass = Bypass::new(if matches!(settings.mode, Mode::Manual | Mode::Pac) {
            &settings.bypass
        } else {
            ""
        });
        let nonce = rand::random::<[u8; 8]>()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        Self {
            settings,
            secret,
            password: Mutex::new(password),
            system_web,
            system_mail,
            bypass,
            pac,
            known_hosts: Mutex::new(known),
            nonce,
        }
    }

    /// The configured password, read from the keychain when first needed.
    fn password(&self) -> Option<Zeroizing<String>> {
        if !self.settings.has_password {
            return None;
        }
        let mut slot = self.password.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            let read = crate::manage::store::read_secret_text(&self.secret);
            if let Err(e) = &read {
                eprintln!("Picacho: couldn't read the proxy's password: {e:#}");
            }
            *slot = Some(read.ok().flatten().map(Zeroizing::new));
        }
        slot.clone().flatten()
    }

    /// The ways to `host`:`port` for `scheme`, in order of preference;
    /// `mail` for mail protocols (Settings may leave those direct).
    fn ways(&self, scheme: &str, host: &str, port: u16, mail: bool) -> Vec<Way> {
        if loopback(host) {
            return vec![Way::Direct];
        }
        let s = &self.settings;
        match s.mode {
            Mode::Direct => vec![Way::Direct],
            Mode::System => {
                let matcher = if mail {
                    if !s.mail {
                        return vec![Way::Direct];
                    }
                    self.system_mail.as_ref()
                } else {
                    self.system_web.as_ref()
                };
                let scheme = if mail { "https" } else { scheme };
                let uri = format!(
                    "{scheme}://{}/",
                    authority(host.trim_matches(['[', ']']), port)
                );
                let hop = matcher
                    .zip(uri.parse::<http::Uri>().ok())
                    .and_then(|(m, uri)| m.intercept(&uri))
                    .and_then(|i| hop_of(&i));
                vec![hop.map_or(Way::Direct, Way::Proxy)]
            }
            Mode::Manual => {
                if (mail && !s.mail) || self.bypass.contains(host) {
                    return vec![Way::Direct];
                }
                let protocol = match s.kind {
                    Kind::Http => Protocol::Http,
                    Kind::Socks5 => Protocol::Socks5 {
                        remote_dns: s.remote_dns,
                    },
                };
                vec![Way::Proxy(Hop {
                    protocol,
                    host: s.host.clone(),
                    port: s.port,
                    auth: if s.username.is_empty() {
                        Auth::None
                    } else {
                        Auth::Configured
                    },
                })]
            }
            // Never direct, and never a bypass: either would leave Tor.
            Mode::Tor => vec![Way::Proxy(Hop {
                protocol: Protocol::Socks5 { remote_dns: true },
                host: s.tor_host.clone(),
                port: s.tor_port,
                auth: Auth::Isolated,
            })],
            Mode::Pac => {
                if (mail && !s.mail) || self.bypass.contains(host) {
                    return vec![Way::Direct];
                }
                let Some(pac) = &self.pac else {
                    return vec![Way::Direct];
                };
                let auth = || {
                    if s.username.is_empty() {
                        Auth::None
                    } else {
                        Auth::Configured
                    }
                };
                let ways: Vec<Way> = pac
                    .find(scheme, &host.to_ascii_lowercase(), port)
                    .into_iter()
                    .map(|hop| {
                        let (protocol, host, port) = match hop {
                            pac::PacHop::Direct => return Way::Direct,
                            pac::PacHop::Http(h, p) => (Protocol::Http, h, p),
                            pac::PacHop::Https(h, p) => (Protocol::Https, h, p),
                            pac::PacHop::Socks4(h, p) => (Protocol::Socks4, h, p),
                            pac::PacHop::Socks5(h, p) => {
                                (Protocol::Socks5 { remote_dns: true }, h, p)
                            }
                        };
                        Way::Proxy(Hop {
                            protocol,
                            host,
                            port,
                            auth: auth(),
                        })
                    })
                    .collect();
                let mut known = self.known_hosts.lock().unwrap_or_else(|e| e.into_inner());
                for way in &ways {
                    if let Way::Proxy(hop) = way
                        && known.len() < MAX_KNOWN_HOSTS
                    {
                        known.insert(hop.host.clone());
                    }
                }
                ways
            }
        }
    }

    /// The user name and password `hop` gets for reaching `dest`.
    fn credentials(&self, hop: &Hop, dest: &str) -> Option<(String, Zeroizing<String>)> {
        match &hop.auth {
            Auth::None | Auth::Header(_) => None,
            Auth::Configured => Some((
                self.settings.username.clone(),
                self.password().unwrap_or_default(),
            )),
            // IsolateSOCKSAuth (on by default in Tor): different credentials,
            // different circuits. The server's name: one circuit per server,
            // so an exit can't tie one account's server to another's.
            Auth::Isolated => Some((
                format!("picacho-{}", self.nonce),
                Zeroizing::new(dest.to_ascii_lowercase()),
            )),
            Auth::Given(user, pass) => Some((user.clone(), pass.clone())),
        }
    }

    /// `hop` as reqwest takes it: a URL with its credentials. `None` for a
    /// proxy reqwest can't use.
    fn proxy_url(&self, hop: &Hop, dest: &str) -> Option<url::Url> {
        let mut url = url::Url::parse(&hop.label()).ok()?;
        let credentials = match &hop.auth {
            Auth::Header(value) => basic_pair(value),
            _ => self.credentials(hop, dest),
        };
        if let Some((user, pass)) = credentials {
            url.set_username(&user).ok()?;
            if !pass.is_empty() {
                url.set_password(Some(&pass)).ok()?;
            }
        }
        Some(url)
    }
}

/// The user name and password in a `Basic` authorization value.
fn basic_pair(value: &str) -> Option<(String, Zeroizing<String>)> {
    use base64::Engine as _;
    let encoded = value.strip_prefix("Basic ")?;
    let decoded = Zeroizing::new(
        base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .ok()?,
    );
    let text = std::str::from_utf8(&decoded).ok()?;
    let (user, pass) = text.split_once(':')?;
    Some((user.to_owned(), Zeroizing::new(pass.to_owned())))
}

/// A proxy the system's settings name, as a `Hop`.
fn hop_of(intercept: &hyper_util::client::proxy::matcher::Intercept) -> Option<Hop> {
    let uri = intercept.uri();
    let (protocol, default) = match uri.scheme_str()? {
        "http" => (Protocol::Http, 80),
        "https" => (Protocol::Https, 443),
        "socks4" | "socks4a" => (Protocol::Socks4, 1080),
        "socks5" => (Protocol::Socks5 { remote_dns: false }, 1080),
        "socks5h" => (Protocol::Socks5 { remote_dns: true }, 1080),
        _ => return None,
    };
    let host = uri.host()?.trim_matches(['[', ']']).to_ascii_lowercase();
    let auth = if let Some((user, pass)) = intercept.raw_auth() {
        Auth::Given(user.to_owned(), Zeroizing::new(pass.to_owned()))
    } else if let Some(value) = intercept.basic_auth().and_then(|v| v.to_str().ok()) {
        Auth::Header(Zeroizing::new(value.to_owned()))
    } else {
        Auth::None
    };
    Some(Hop {
        protocol,
        host,
        port: uri.port_u16().unwrap_or(default),
        auth,
    })
}

/// PAC workers by file address, shared by the settings of one build that
/// name the same file: one worker (and process) per file, not per account.
#[derive(Default)]
struct PacPool(HashMap<String, Arc<pac::Pac>>);
impl PacPool {
    fn get(&mut self, url: &str) -> Arc<pac::Pac> {
        self.0
            .entry(url.to_owned())
            .or_insert_with(|| pac::Pac::start(url.to_owned()))
            .clone()
    }
}

/// Whose settings a connection follows: an account's (its own where it has
/// them, else the profile's), or no account's in particular. Cheap to
/// clone; carried by what makes connections, and captured by web clients
/// when they're built (`http_client_for`).
#[derive(Clone, Default)]
pub(crate) struct Route(Via);

#[derive(Clone, Default)]
enum Via {
    /// No account in particular: the profile's settings, or those of the
    /// accounts that claim the server (`State::claims`).
    #[default]
    Unscoped,
    /// This account's own settings where it has them, else the profile's,
    /// as they are when each connection is made.
    Account(Arc<str>),
    /// The settings an account had when pinned (`Route::pinned`), for work
    /// that may outlive them (a sign-in revoked as the account goes).
    Pinned(Arc<Active>),
}

impl Route {
    /// Account `id`'s; no account's if `id` is empty.
    pub(crate) fn account(id: &str) -> Self {
        if id.is_empty() {
            Self(Via::Unscoped)
        } else {
            Self(Via::Account(Arc::from(id)))
        }
    }
    /// The route of the work running on this thread (`scope`), else no
    /// account's.
    pub(crate) fn ambient() -> Self {
        SCOPE.try_with(|s| s.borrow().clone()).unwrap_or_default()
    }
    /// Whether this is `Route::account(id)`, without making one.
    pub(crate) fn is_account(&self, id: &str) -> bool {
        match &self.0 {
            Via::Unscoped => id.is_empty(),
            Via::Account(account) => **account == *id,
            Via::Pinned(_) => false,
        }
    }
    /// The account it is, where it names one (not a pinned route's).
    pub(crate) fn account_id(&self) -> Option<String> {
        match &self.0 {
            Via::Account(account) => Some(account.to_string()),
            Via::Unscoped | Via::Pinned(_) => None,
        }
    }
    /// Whether this is some account's.
    pub(crate) fn scoped(&self) -> bool {
        !matches!(self.0, Via::Unscoped)
    }
    /// This route with the settings it has now, kept whatever happens to
    /// them (the account removed, its settings changed).
    pub(crate) fn pinned(&self) -> Self {
        match &self.0 {
            Via::Account(_) => Self(Via::Pinned(current().active_for(self, None))),
            _ => self.clone(),
        }
    }
    /// Makes this the route of this thread's work until the returned guard
    /// is dropped (then the one before is again).
    pub(crate) fn enter(&self) -> Scope {
        let previous = SCOPE
            .try_with(|s| std::mem::replace(&mut *s.borrow_mut(), self.clone()))
            .ok();
        Scope {
            previous,
            _thread: PhantomData,
        }
    }
    /// What tells kept web clients of different routes apart.
    fn key(&self) -> String {
        match &self.0 {
            Via::Unscoped => String::new(),
            Via::Account(id) => format!("a:{id}"),
            Via::Pinned(active) => format!("p:{:p}", Arc::as_ptr(active)),
        }
    }
}

impl PartialEq for Route {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Via::Unscoped, Via::Unscoped) => true,
            (Via::Account(a), Via::Account(b)) => a == b,
            (Via::Pinned(a), Via::Pinned(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl Eq for Route {}

impl std::fmt::Debug for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            Via::Unscoped => f.write_str("Route(unscoped)"),
            Via::Account(id) => write!(f, "Route({id})"),
            Via::Pinned(_) => f.write_str("Route(pinned)"),
        }
    }
}

thread_local! {
    /// The route of the work running on this thread (`Route::enter`).
    static SCOPE: RefCell<Route> = RefCell::new(Route::default());
}

/// Work for one route on this thread, until dropped (`Route::enter`). Not
/// `Send`: it restores the thread it was made on.
#[must_use = "the route applies only while the scope is kept"]
pub(crate) struct Scope {
    previous: Option<Route>,
    _thread: PhantomData<*const ()>,
}
impl Drop for Scope {
    fn drop(&mut self) {
        if let Some(previous) = self.previous.take() {
            let _ = SCOPE.try_with(|s| *s.borrow_mut() = previous);
        }
    }
}

/// Makes account `id`'s settings this thread's until the guard is dropped:
/// what connects for it meanwhile without saying whose it is (DNS checks,
/// web clients built now, plain connections) follows them.
pub(crate) fn scope(id: &str) -> Scope {
    Route::account(id).enter()
}

/// Every set of settings in effect: the profile's, and accounts' own.
pub(crate) struct State {
    profile: Arc<Active>,
    accounts: HashMap<Arc<str>, Arc<Active>>,
    /// Servers (`claim_key`) that connections made for no account follow
    /// accounts' own settings to, rather than the profile's: those only
    /// accounts with settings of their own use, or where accounts differ,
    /// the most private of theirs (`privacy`). Empty while no account has
    /// settings of its own.
    claims: HashMap<String, Arc<Active>>,
}

impl State {
    fn new(profile: Arc<Active>) -> Self {
        Self {
            profile,
            accounts: HashMap::new(),
            claims: HashMap::new(),
        }
    }

    /// The settings `route` follows, to `host` where known.
    fn active_for(&self, route: &Route, host: Option<&str>) -> Arc<Active> {
        match &route.0 {
            Via::Pinned(active) => active.clone(),
            Via::Account(id) => self.accounts.get(id).unwrap_or(&self.profile).clone(),
            Via::Unscoped => host
                .filter(|_| !self.claims.is_empty())
                .and_then(|h| self.claims.get(&claim_key(h)))
                .unwrap_or(&self.profile)
                .clone(),
        }
    }

    fn actives(&self) -> impl Iterator<Item = &Arc<Active>> {
        std::iter::once(&self.profile).chain(self.accounts.values())
    }

    /// Whether names may be looked up here for `route`'s work: not for an
    /// account on Tor; and for work of no account in particular, only
    /// while no account is (it may be that account's, said nowhere).
    fn local_dns_allowed(&self, route: &Route) -> bool {
        match &route.0 {
            Via::Unscoped => self.actives().all(|a| a.settings.mode != Mode::Tor),
            _ => self.active_for(route, None).settings.mode != Mode::Tor,
        }
    }
}

/// How private a way of connecting is, for servers accounts share
/// (`State::claims`): Tor, then a proxy given by hand or a PAC file's, then
/// the system's, then none.
fn privacy(mode: Mode) -> u8 {
    match mode {
        Mode::Tor => 4,
        Mode::Manual => 3,
        Mode::Pac => 2,
        Mode::System => 1,
        Mode::Direct => 0,
    }
}

/// A server's name as claims are kept: ASCII, lowercase, without brackets
/// or a final dot.
fn claim_key(host: &str) -> String {
    let bare = host.trim().trim_matches(['[', ']']).trim_end_matches('.');
    if bare.parse::<IpAddr>().is_ok() {
        return bare.to_ascii_lowercase();
    }
    idna::domain_to_ascii(bare)
        .unwrap_or_else(|_| bare.to_owned())
        .to_ascii_lowercase()
}

/// The servers account `a` itself connects to, which its settings claim
/// (`State::claims`): incoming, outgoing (its own and its addresses'), and
/// Exchange's.
fn servers_of(a: &crate::manage::model::Account) -> Vec<String> {
    let mut hosts = vec![a.incoming_host.clone(), a.smtp_host.clone()];
    if let Some(host) = url::Url::parse(&a.ews_url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
    {
        hosts.push(host);
    }
    hosts.extend(
        a.identities
            .iter()
            .filter_map(|i| i.smtp.as_ref().map(|s| s.host.clone())),
    );
    let mut keys: Vec<String> = hosts
        .iter()
        .map(|h| claim_key(h))
        .filter(|h| !h.is_empty() && !loopback(h))
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

/// Which servers follow accounts' own settings when connected to for no
/// account in particular (see `State::claims`).
fn claims(
    hosts: &[(String, Vec<String>)],
    accounts: &HashMap<Arc<str>, Arc<Active>>,
    profile: &Arc<Active>,
) -> HashMap<String, Arc<Active>> {
    if accounts.is_empty() {
        return HashMap::new();
    }
    let mut by_host: HashMap<&str, Vec<&Arc<Active>>> = HashMap::new();
    for (id, servers) in hosts {
        let active = accounts.get(id.as_str()).unwrap_or(profile);
        for host in servers {
            if by_host.len() >= MAX_CLAIMED_HOSTS && !by_host.contains_key(host.as_str()) {
                continue;
            }
            let candidates = by_host.entry(host.as_str()).or_default();
            if !candidates.iter().any(|c| Arc::ptr_eq(c, active)) {
                candidates.push(active);
            }
        }
    }
    by_host
        .into_iter()
        .filter_map(|(host, candidates)| {
            // The most private; of equals, the first (accounts by id).
            let best = candidates
                .iter()
                .copied()
                .fold(None, |best: Option<&Arc<Active>>, c| match best {
                    Some(b) if privacy(b.settings.mode) >= privacy(c.settings.mode) => Some(b),
                    _ => Some(c),
                })?;
            (!Arc::ptr_eq(best, profile)).then(|| (host.to_owned(), best.clone()))
        })
        .collect()
}

/// What the settings in effect are built from, as saved.
struct Saved {
    profile: Settings,
    accounts: BTreeMap<String, Settings>,
    /// Each account's servers by id, in id order (`servers_of`); read only
    /// while some account has settings of its own.
    hosts: Vec<(String, Vec<String>)>,
}

/// Whose settings were just saved, built anew whether or not they changed
/// (a PAC file fetched again), with the password set or cleared with them.
struct Fresh {
    target: Target,
    password: Option<Option<Zeroizing<String>>>,
}
#[derive(Clone, PartialEq, Eq)]
enum Target {
    Profile,
    Account(String),
}

/// The settings in effect for `saved`; what didn't change keeps what it
/// has from `old` (its PAC worker, the password read, its Tor circuits).
fn build(saved: &Saved, fresh: Option<Fresh>, old: Option<&State>) -> State {
    let (target, mut preload) = match fresh {
        Some(f) => (Some(f.target), Some(f.password)),
        None => (None, None),
    };
    // PAC workers of the settings kept, shared with new settings naming
    // the same file.
    let mut pacs = PacPool::default();
    let kept = |old_active: Option<&Arc<Active>>, settings: &Settings, renewed: bool| {
        old_active
            .filter(|a| !renewed && a.settings == *settings)
            .cloned()
    };
    let old_accounts = old.map(|o| &o.accounts);
    let renewed_profile = target == Some(Target::Profile);
    let mut make = |settings: &Settings,
                    secret: String,
                    old_active: Option<&Arc<Active>>,
                    renewed: bool,
                    pacs: &mut PacPool|
     -> Arc<Active> {
        if let Some(active) = kept(old_active, settings, renewed) {
            return active;
        }
        let password = if renewed {
            preload.take().flatten()
        } else {
            None
        };
        // A password already read stays at hand, unless it changed.
        let password = password.or_else(|| {
            let old = old_active?;
            if !(old.settings.has_password && settings.has_password) || old.secret != secret {
                return None;
            }
            old.password
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()
        });
        if renewed {
            // Fetched again, not taken from another's worker.
            Arc::new(Active::with_secret(
                settings.clone(),
                password,
                secret,
                &mut PacPool::default(),
            ))
        } else {
            Arc::new(Active::with_secret(
                settings.clone(),
                password,
                secret,
                pacs,
            ))
        }
    };
    // First what is kept, so new settings can share its PAC workers.
    let mut seed = |active: &Arc<Active>| {
        if let Some(pac) = &active.pac {
            pacs.0
                .entry(active.settings.pac_url.clone())
                .or_insert_with(|| pac.clone());
        }
    };
    if let Some(old) = old {
        if !renewed_profile && old.profile.settings == saved.profile {
            seed(&old.profile);
        }
        for (id, active) in &old.accounts {
            let renewed = target.as_ref() == Some(&Target::Account(id.to_string()));
            if !renewed && saved.accounts.get(&**id) == Some(&active.settings) {
                seed(active);
            }
        }
    }
    let profile = make(
        &saved.profile,
        PASSWORD_SECRET.to_owned(),
        old.map(|o| &o.profile),
        renewed_profile,
        &mut pacs,
    );
    let accounts: HashMap<Arc<str>, Arc<Active>> = saved
        .accounts
        .iter()
        .map(|(id, settings)| {
            let renewed = target.as_ref() == Some(&Target::Account(id.clone()));
            let old_active = old_accounts.and_then(|a| a.get(id.as_str()));
            let active = make(settings, account_secret(id), old_active, renewed, &mut pacs);
            (Arc::from(id.as_str()), active)
        })
        .collect();
    let claims = claims(&saved.hosts, &accounts, &profile);
    State {
        profile,
        accounts,
        claims,
    }
}

/// The settings in effect, with what they were built from: the saved JSON,
/// a digest of the accounts' servers and the organization's settings' turn.
struct Loaded {
    state: Arc<State>,
    profile_json: String,
    accounts_json: String,
    hosts: u64,
    managed: u64,
}
static LOADED: RwLock<Option<Loaded>> = RwLock::new(None);
/// Counted each time other settings are put in effect, for connections
/// kept open (`smtp::pool`) to be let go once their way may be stale.
static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many times the settings in effect have changed in this process.
pub(crate) fn turn() -> u64 {
    TURN.load(std::sync::atomic::Ordering::Acquire)
}

/// Settings an organization's policy sets (`manage::policy`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Managed {
    /// The profile's settings, normalized and checked; never a password.
    pub settings: Settings,
    /// They replace the profile's and accounts' own, and Settings can't
    /// change them; otherwise they are only the default until the person
    /// saves settings of their own.
    pub locked: bool,
}

/// The organization's settings, with a turn counted at each change so the
/// settings in effect are built again (`Loaded::managed`).
static MANAGED: RwLock<(u64, Option<Managed>)> = RwLock::new((0, None));

/// Puts an organization's settings in effect (`None`: none). Refused (and
/// none set) where they aren't usable settings.
pub fn set_managed(managed: Option<Managed>) -> Result<(), Problem> {
    let managed = match managed {
        Some(mut m) => {
            m.settings = m.settings.normalized();
            m.settings.has_password = false;
            if let Err(problem) = m.settings.check(None) {
                let mut slot = MANAGED.write().unwrap_or_else(|e| e.into_inner());
                *slot = (slot.0 + 1, None);
                return Err(problem);
            }
            Some(m)
        }
        None => None,
    };
    let mut slot = MANAGED.write().unwrap_or_else(|e| e.into_inner());
    *slot = (slot.0 + 1, managed);
    Ok(())
}

/// The organization's settings, if its policy sets any.
pub fn managed() -> Option<Managed> {
    MANAGED.read().unwrap_or_else(|e| e.into_inner()).1.clone()
}

/// Whether the organization's settings replace the person's.
pub fn locked() -> bool {
    managed().is_some_and(|m| m.locked)
}

fn managed_turn() -> (u64, Option<Managed>) {
    MANAGED.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The profile's settings in effect: the organization's when locked or
/// while none were saved, else those saved as `json`.
fn effective_profile(json: &str, managed: Option<&Managed>) -> Settings {
    match managed {
        Some(m) if m.locked || json.trim().is_empty() => m.settings.clone(),
        _ => parse(json),
    }
}

/// Accounts' own settings in effect: none while the organization's are
/// locked, else those saved as `json`.
fn effective_accounts(json: &str, managed: Option<&Managed>) -> BTreeMap<String, Settings> {
    if managed.is_some_and(|m| m.locked) {
        return BTreeMap::new();
    }
    parse_accounts(json)
}

fn current() -> Arc<State> {
    if let Some(loaded) = &*LOADED.read().unwrap_or_else(|e| e.into_inner()) {
        return loaded.state.clone();
    }
    let mut slot = LOADED.write().unwrap_or_else(|e| e.into_inner());
    slot.get_or_insert_with(|| Loaded {
        state: Arc::new(State::new(Arc::new(Active::new(Settings::default(), None)))),
        profile_json: String::new(),
        accounts_json: String::new(),
        hosts: 0,
        managed: 0,
    })
    .state
    .clone()
}

/// The profile's settings as saved in `store` (the defaults where none or
/// unreadable), or the organization's where they apply
/// (`effective_profile`).
pub fn saved(store: &crate::manage::store::Store) -> Settings {
    effective_profile(
        &store.preference(PREFERENCE).unwrap_or_default(),
        managed().as_ref(),
    )
}

fn parse(json: &str) -> Settings {
    if json.len() > MAX_ACCOUNTS_JSON {
        return Settings::default();
    }
    serde_json::from_str::<Settings>(json)
        .ok()
        .map(Settings::normalized)
        .filter(|s| s.check(None).is_ok())
        .unwrap_or_default()
}

/// Accounts' own settings as saved: each that is valid, by account id. An
/// unreadable entry is left out, not the others with it.
fn parse_accounts(json: &str) -> BTreeMap<String, Settings> {
    if json.trim().is_empty() || json.len() > MAX_ACCOUNTS_JSON {
        return BTreeMap::new();
    }
    let Ok(entries) = serde_json::from_str::<BTreeMap<String, serde_json::Value>>(json) else {
        return BTreeMap::new();
    };
    entries
        .into_iter()
        .filter(|(id, _)| valid_account_id(id))
        .filter_map(|(id, value)| {
            let settings = serde_json::from_value::<Settings>(value)
                .ok()?
                .normalized()
                .for_account();
            settings.check(None).is_ok().then_some((id, settings))
        })
        .take(MAX_ACCOUNT_ROUTES)
        .collect()
}

/// Accounts' own settings as saved in `store`, by account id (none while
/// the organization's are locked).
pub fn saved_accounts(store: &crate::manage::store::Store) -> BTreeMap<String, Settings> {
    effective_accounts(
        &store.preference(ACCOUNTS_PREFERENCE).unwrap_or_default(),
        managed().as_ref(),
    )
}

/// Account `id`'s own settings as saved in `store`; `None` where it
/// follows the profile's.
#[cfg(test)]
pub fn saved_account(store: &crate::manage::store::Store, id: &str) -> Option<Settings> {
    saved_accounts(store).remove(id)
}

/// Each account's servers, by id (`servers_of`).
fn account_hosts(store: &crate::manage::store::Store) -> Vec<(String, Vec<String>)> {
    let mut hosts: Vec<(String, Vec<String>)> = store
        .accounts()
        .unwrap_or_default()
        .iter()
        .map(|a| (a.id.clone(), servers_of(a)))
        .collect();
    hosts.sort_by(|a, b| a.0.cmp(&b.0));
    hosts
}

fn digest(hosts: &[(String, Vec<String>)]) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(hosts)
}

/// Builds the settings in effect from `store` anew if anything they're
/// built from changed, or `fresh` names settings just saved.
fn refresh(store: &crate::manage::store::Store, fresh: Option<Fresh>) {
    let profile_json = store.preference(PREFERENCE).unwrap_or_default();
    let accounts_json = store.preference(ACCOUNTS_PREFERENCE).unwrap_or_default();
    let (managed_turn, managed) = managed_turn();
    let accounts = effective_accounts(&accounts_json, managed.as_ref());
    // Accounts' servers matter only while some have settings of their own.
    let hosts = if accounts.is_empty() {
        Vec::new()
    } else {
        account_hosts(store)
    };
    let hosts_digest = digest(&hosts);
    if fresh.is_none()
        && LOADED
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|l| {
                l.profile_json == profile_json
                    && l.accounts_json == accounts_json
                    && l.hosts == hosts_digest
                    && l.managed == managed_turn
            })
    {
        return;
    }
    let saved = Saved {
        profile: effective_profile(&profile_json, managed.as_ref()),
        accounts,
        hosts,
    };
    let mut slot = LOADED.write().unwrap_or_else(|e| e.into_inner());
    let state = build(&saved, fresh, slot.as_ref().map(|l| &*l.state));
    *slot = Some(Loaded {
        state: Arc::new(state),
        profile_json,
        accounts_json,
        hosts: hosts_digest,
        managed: managed_turn,
    });
    TURN.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
}

/// Loads the saved settings for this process's connections, if they
/// changed (every process that opens the store, and the background
/// checks, which another process's Settings may have changed meanwhile):
/// the profile's, accounts' own, and the servers accounts use.
pub fn load(store: &crate::manage::store::Store) {
    refresh(store, None);
    // DNS over HTTPS is chosen on the same page, and read when these are.
    crate::sync::dns::load(store);
}

/// What happens to the saved password.
pub enum PasswordChange {
    Keep,
    Set(Zeroizing<String>),
    Clear,
}

/// Normalizes and checks `settings`, with the password being typed.
fn checked(settings: Settings, password: &PasswordChange) -> anyhow::Result<Settings> {
    let settings = settings.normalized();
    let typed = match password {
        PasswordChange::Set(p) => Some(p.as_str()),
        _ => None,
    };
    settings
        .check(typed)
        .map_err(|p| anyhow::anyhow!(p.message()))?;
    Ok(settings)
}

/// Writes or removes the password kept as `secret` for `settings` (which
/// had one saved when `had`), noting in them whether there is one; returns
/// it when it was set or cleared now. Blocks on the keychain.
fn keep_password(
    secret: &str,
    settings: &mut Settings,
    had: bool,
    password: PasswordChange,
) -> anyhow::Result<Option<Option<Zeroizing<String>>>> {
    Ok(match password {
        PasswordChange::Set(p) if !p.is_empty() => {
            crate::manage::store::write_secret_text(secret, &p)?;
            settings.has_password = true;
            Some(Some(p))
        }
        PasswordChange::Set(_) | PasswordChange::Clear => {
            if settings.has_password || had {
                crate::manage::store::delete_secret(secret)?;
            }
            settings.has_password = false;
            Some(None)
        }
        PasswordChange::Keep => {
            settings.has_password = had;
            None
        }
    })
}

/// Saves `settings` (and the password, to the keychain) and applies them
/// to this process's connections. Blocks on the keychain: not for the
/// interface's thread.
pub fn save(
    store: &crate::manage::store::Store,
    settings: Settings,
    password: PasswordChange,
) -> anyhow::Result<()> {
    anyhow::ensure!(!locked(), t!("network-set-by-organization"));
    let mut settings = checked(settings, &password)?;
    // The password saved before, not the organization's settings' (none).
    let had = parse(&store.preference(PREFERENCE).unwrap_or_default()).has_password;
    let preloaded = keep_password(PASSWORD_SECRET, &mut settings, had, password)?;
    let json = serde_json::to_string(&settings)?;
    store.set_preference(PREFERENCE, &json)?;
    refresh(
        store,
        Some(Fresh {
            target: Target::Profile,
            password: preloaded,
        }),
    );
    Ok(())
}

/// Saves account `id`'s own settings (`None`: it follows the profile's
/// again, and its own password is forgotten) and applies them to this
/// process's connections. Blocks on the keychain: not for the interface's
/// thread.
pub fn save_account(
    store: &crate::manage::store::Store,
    id: &str,
    settings: Option<Settings>,
    password: PasswordChange,
) -> anyhow::Result<()> {
    anyhow::ensure!(valid_account_id(id), "not an account's id");
    // Forgetting an account's settings as it is removed works while locked.
    anyhow::ensure!(
        settings.is_none() || !locked(),
        t!("network-set-by-organization")
    );
    let mut all = parse_accounts(&store.preference(ACCOUNTS_PREFERENCE).unwrap_or_default());
    let secret = account_secret(id);
    let had = all.get(id).is_some_and(|s| s.has_password);
    let preloaded = match settings {
        None => {
            if all.remove(id).is_some() && had {
                crate::manage::store::delete_secret(&secret)?;
            }
            Some(None)
        }
        Some(settings) => {
            let mut settings = checked(settings, &password)?.for_account();
            anyhow::ensure!(
                all.contains_key(id) || all.len() < MAX_ACCOUNT_ROUTES,
                "too many accounts with network settings of their own"
            );
            let preloaded = keep_password(&secret, &mut settings, had, password)?;
            all.insert(id.to_owned(), settings);
            preloaded
        }
    };
    if all.is_empty() {
        store.remove_preference(ACCOUNTS_PREFERENCE)?;
    } else {
        store.set_preference(ACCOUNTS_PREFERENCE, &serde_json::to_string(&all)?)?;
    }
    refresh(
        store,
        Some(Fresh {
            target: Target::Account(id.to_owned()),
            password: preloaded,
        }),
    );
    Ok(())
}

/// Forgets account `id`'s own settings and password, as it is removed.
/// Blocks on the keychain.
pub fn forget_account(store: &crate::manage::store::Store, id: &str) -> anyhow::Result<()> {
    let all = parse_accounts(&store.preference(ACCOUNTS_PREFERENCE).unwrap_or_default());
    if !valid_account_id(id) || !all.contains_key(id) {
        return Ok(());
    }
    save_account(store, id, None, PasswordChange::Clear)
}

/// Whether Picacho may look names up itself, with the system's resolver
/// (DKIM, SPF, DMARC and DANE checks, and the checks that keep requests
/// from reaching the local network), for the work on this thread
/// (`local_dns_allowed_for`).
pub(crate) fn local_dns_allowed() -> bool {
    local_dns_allowed_for(&Route::ambient())
}

/// Whether Picacho may look names up itself for `route`'s work: not with
/// Tor, where every lookup would tell the network which servers and
/// senders are involved; and for work of no account in particular, not
/// while any account goes through Tor (it may be that account's).
pub(crate) fn local_dns_allowed_for(route: &Route) -> bool {
    current().local_dns_allowed(route)
}

/// Whether `route`'s connections go through Tor.
pub(crate) fn tor_for(route: &Route) -> bool {
    current().active_for(route, None).settings.mode == Mode::Tor
}

/// Connections Picacho doesn't make itself, so can't send through a proxy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unroutable {
    /// Proton's push receiver (Firebase's connection), which follows only
    /// the system's proxy, and the registration that ties an account to it.
    ProtonPush,
    /// The system's Kerberos, which finds and asks its realm's servers
    /// (KDCs) itself, as its own settings say.
    Kerberos,
}

/// Fails with Tor, for the work on this thread, for connections Picacho
/// can't route itself (`what`): those would leave Tor, so they aren't made.
pub(crate) fn ensure_routable(what: Unroutable) -> anyhow::Result<()> {
    ensure_routable_for(&Route::ambient(), what)
}

/// `ensure_routable` for `route`'s work.
pub(crate) fn ensure_routable_for(route: &Route, what: Unroutable) -> anyhow::Result<()> {
    if tor_for(route) {
        anyhow::bail!(match what {
            Unroutable::ProtonPush => t!("sync-proxy-proton-push-not-through-tor"),
            Unroutable::Kerberos => t!("sync-proxy-kerberos-not-through-tor"),
        });
    }
    Ok(())
}

/// Whether the proxy refuses to connect to this computer and its network
/// itself, for the work on this thread: Tor does
/// (`ClientRejectInternalAddresses`, and exits' `ExitPolicyRejectPrivate`).
pub(crate) fn filters_egress() -> bool {
    filters_egress_for(&Route::ambient())
}

/// `filters_egress` for `route`'s connections.
pub(crate) fn filters_egress_for(route: &Route) -> bool {
    tor_for(route)
}

impl Active {
    /// Whether these settings use any proxy.
    fn configured(&self) -> bool {
        match self.settings.mode {
            Mode::Direct => false,
            Mode::System => !self
                .known_hosts
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_empty(),
            Mode::Manual | Mode::Tor | Mode::Pac => true,
        }
    }
}

/// Whether any proxy is in use for the work on this thread; for work of no
/// account in particular, whether the profile or any account uses one.
pub(crate) fn configured() -> bool {
    let route = Route::ambient();
    let state = current();
    if route.scoped() {
        return state.active_for(&route, None).configured();
    }
    state.profile.configured() || state.accounts.values().any(|a| a.settings.proxied())
}

/// Whether `name` is a proxy's own name (which may be on the local
/// network): the profile's or any account's.
pub(crate) fn is_proxy_host(name: &str) -> bool {
    let name = name.trim_matches(['[', ']']).to_ascii_lowercase();
    current().actives().any(|a| {
        a.known_hosts
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&name)
    })
}

/// Whether a web request to `url` goes through a proxy, for the work on
/// this thread.
pub(crate) fn intercepts(url: &url::Url) -> bool {
    intercepts_for(&Route::ambient(), url)
}

/// Whether `route`'s web request to `url` goes through a proxy.
pub(crate) fn intercepts_for(route: &Route, url: &url::Url) -> bool {
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return false;
    };
    matches!(
        current()
            .active_for(route, Some(host))
            .ways(url.scheme(), host, port, false)
            .first(),
        Some(Way::Proxy(_))
    )
}

/// The proxy for `route`'s web request to `url`, as reqwest takes it, or
/// `None` to go straight there.
pub(crate) fn for_url_for(route: &Route, url: &url::Url) -> Option<url::Url> {
    let host = url.host_str()?;
    let port = url.port_or_known_default()?;
    let active = current().active_for(route, Some(host));
    for way in active.ways(url.scheme(), host, port, false) {
        match way {
            Way::Direct => return None,
            Way::Proxy(hop) => {
                if let Some(proxy) = active.proxy_url(&hop, host.trim_matches(['[', ']'])) {
                    return Some(proxy);
                }
            }
        }
    }
    // With Tor, nothing goes direct: a proxy that can't be named fails the
    // request rather than leaving Tor.
    (active.settings.mode == Mode::Tor)
        .then(|| url::Url::parse("socks5h://unusable.invalid:9").expect("a valid URL"))
}

/// The proxy a web client takes for `route`'s requests: asked per request,
/// so Settings' changes apply to clients already built.
pub(crate) fn reqwest_proxy_for(route: Route) -> reqwest::Proxy {
    reqwest::Proxy::custom(move |url| for_url_for(&route, url))
}

/// A blocking web client's builder with the proxy set for the work on
/// this thread, and the certificate authorities Settings → Network →
/// Certificates trusts.
pub(crate) fn http_client() -> reqwest::blocking::ClientBuilder {
    http_client_for(Route::ambient())
}

/// `http_client` for `route`'s requests.
pub(crate) fn http_client_for(route: Route) -> reqwest::blocking::ClientBuilder {
    crate::sync::trust::add_web_roots(
        reqwest::blocking::Client::builder()
            .proxy(reqwest_proxy_for(route))
            .dns_resolver(Arc::new(crate::sync::dns::Resolver))
            .user_agent(crate::sync::USER_AGENT),
    )
}

/// Web clients kept for one use (`kept_client`): by trust settings'
/// generation and route.
pub(crate) struct KeptClients(Mutex<Vec<(u64, String, reqwest::blocking::Client)>>);
impl KeptClients {
    pub(crate) const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
}

/// A web client kept in `slot` for the work on this thread's route, built
/// by `build` the first time and again once the trust settings change
/// (`http_client` builds their authorities in; the proxy is looked up for
/// each request, so it may change freely). Building one per request loaded
/// the system's roots again, started a thread, and kept no connection for
/// the next. Each route has its own: one account's connections are never
/// another's (a kept connection would go the other's way).
pub(crate) fn kept_client(
    slot: &'static KeptClients,
    build: impl FnOnce() -> anyhow::Result<reqwest::blocking::Client>,
) -> anyhow::Result<reqwest::blocking::Client> {
    let generation = crate::sync::trust::generation();
    let key = Route::ambient().key();
    {
        let mut kept = slot.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|(built, ..)| *built == generation);
        if let Some((_, _, client)) = kept.iter().find(|(_, k, _)| *k == key) {
            return Ok(client.clone());
        }
    }
    let client = build()?;
    let mut kept = slot.0.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|(built, k, _)| *built == generation && *k != key);
    if kept.len() >= MAX_KEPT_CLIENTS {
        kept.remove(0);
    }
    kept.push((generation, key, client.clone()));
    Ok(client)
}

/// The proxy a webview should be given for `route`'s page at `url` (Proton's
/// human verification): `Ok(None)` to leave it the system's way;
/// `Err` where a webview can't follow the route (a proxy that wants a
/// password, one over TLS, SOCKS4, or none on this system), so the page
/// isn't shown rather than shown around it.
pub(crate) fn webview_proxy(route: &Route, url: &url::Url) -> anyhow::Result<Option<WebviewProxy>> {
    let active = current().active_for(route, url.host_str());
    webview_proxy_of(&active, url)
}

/// `webview_proxy` by `active`'s settings.
fn webview_proxy_of(active: &Active, url: &url::Url) -> anyhow::Result<Option<WebviewProxy>> {
    let host = url.host_str().unwrap_or_default();
    let port = url.port_or_known_default().unwrap_or(443);
    let refused = || anyhow::anyhow!(t!("sync-proxy-webview-cannot-follow"));
    if active.settings.mode == Mode::System {
        return Ok(None);
    }
    let way = active
        .ways(url.scheme(), host, port, false)
        .into_iter()
        .next();
    let hop = match way {
        None | Some(Way::Direct) if active.settings.mode != Mode::Tor => return Ok(None),
        Some(Way::Proxy(hop)) => hop,
        _ => return Err(refused()),
    };
    let socks = match hop.protocol {
        Protocol::Http => false,
        // Webviews look names up through SOCKS5 proxies themselves.
        Protocol::Socks5 { .. } => true,
        Protocol::Https | Protocol::Socks4 => return Err(refused()),
    };
    // Tor's isolation credentials are optional; a proxy's password can't be given.
    let needs_password = match &hop.auth {
        Auth::None | Auth::Isolated => false,
        Auth::Configured | Auth::Given(..) | Auth::Header(_) => true,
    };
    if needs_password || !cfg!(any(target_os = "linux", target_os = "freebsd", windows)) {
        return Err(refused());
    }
    Ok(Some(WebviewProxy {
        socks,
        host: hop.host,
        port: hop.port,
    }))
}

/// A proxy for a webview (`webview_proxy`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub(crate) struct WebviewProxy {
    /// SOCKS5 rather than HTTP CONNECT.
    pub(crate) socks: bool,
    pub(crate) host: String,
    pub(crate) port: u16,
}
// Phones show the page in the app's own webview, which takes no proxy.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
impl WebviewProxy {
    /// One line, as the verification window reads it from its input:
    /// `socks5 host port` or `http host port`.
    pub(crate) fn line(&self) -> String {
        format!(
            "{} {} {}",
            if self.socks { "socks5" } else { "http" },
            self.host,
            self.port
        )
    }
    /// The line `line` wrote, if it is one (and names a server a proxy can be).
    pub(crate) fn parse(line: &str) -> Option<Self> {
        let mut words = line.split_ascii_whitespace();
        let socks = match words.next()? {
            "socks5" => true,
            "http" => false,
            _ => return None,
        };
        let host = proxy_host(words.next()?)?;
        let port: u16 = words.next()?.parse().ok().filter(|p| *p != 0)?;
        words.next().is_none().then_some(Self { socks, host, port })
    }
}

/// Why a connection couldn't be made.
#[derive(Debug)]
pub(crate) struct ConnectError {
    host: String,
    port: u16,
    kind: Failure,
}
#[derive(Debug)]
enum Failure {
    /// Straight there, the name didn't resolve.
    Unresolved,
    /// Straight there, it resolved only to this computer or its network,
    /// which this connection may not reach.
    Inside,
    /// Straight there, no address answered: the last error.
    Unreachable(io::Error),
    /// Through a proxy, which may reach this computer or its network.
    ProxiedInside,
    /// Through `proxy`, this went wrong.
    Proxy(String, TunnelError),
    /// The proxy speaks a protocol plain connections can't use.
    Unsupported(String),
}
impl std::fmt::Display for ConnectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (host, port) = (self.host.as_str(), self.port.to_string());
        let text = match &self.kind {
            Failure::Unresolved => t!("sync-proxy-unresolved", host = host),
            Failure::Inside => t!("sync-proxy-inside", host = host),
            Failure::Unreachable(e) => t!(
                "sync-proxy-could-not-connect",
                host = host,
                port = port,
                error = e.to_string()
            ),
            Failure::ProxiedInside => t!("sync-proxy-proxied-inside", host = host),
            Failure::Proxy(proxy, e) => t!(
                "sync-proxy-through-failed",
                host = host,
                port = port,
                proxy = proxy.as_str(),
                error = e.to_string()
            ),
            Failure::Unsupported(proxy) => t!("sync-proxy-unsupported", proxy = proxy.as_str()),
        };
        f.write_str(&text)
    }
}
impl std::error::Error for ConnectError {}
impl ConnectError {
    /// Whether trying later may work: the network, not the settings.
    pub(crate) fn transient(&self) -> bool {
        match &self.kind {
            Failure::Unresolved | Failure::Unreachable(_) => true,
            Failure::Proxy(_, e) => e.transient(),
            Failure::Inside | Failure::ProxiedInside | Failure::Unsupported(_) => false,
        }
    }
    /// The name didn't resolve (or only to addresses not allowed).
    pub(crate) fn not_found(&self) -> bool {
        matches!(self.kind, Failure::Unresolved | Failure::Inside)
    }
    /// What went wrong, without the server's name.
    pub(crate) fn cause(&self) -> String {
        match &self.kind {
            Failure::Unreachable(e) => e.to_string(),
            Failure::Proxy(_, e) => e.to_string(),
            _ => self.to_string(),
        }
    }
    /// As an `anyhow` error, `retry::Unreachable` when trying later may work.
    pub(crate) fn into_anyhow(self) -> anyhow::Error {
        if self.transient() {
            super::retry::Unreachable(self.to_string()).into()
        } else {
            anyhow::Error::new(self)
        }
    }
}

/// How long a connection may take: in all, and for each address tried.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Patience {
    pub(crate) total: Duration,
    pub(crate) each: Duration,
}
impl Patience {
    /// A mail server's: 12 seconds in all, 3 per address.
    pub(crate) const MAIL: Self = Self {
        total: Duration::from_secs(12),
        each: Duration::from_secs(3),
    };
}

/// Connects to `host`:`port` for `service`, through the proxy Settings
/// name for it, for the work on this thread (its `Route`). Blocks.
pub(crate) fn connect(
    service: Service,
    host: &str,
    port: u16,
    patience: Patience,
) -> Result<TcpStream, ConnectError> {
    connect_for(&Route::ambient(), service, host, port, patience)
}

/// `connect` for `route`'s work.
pub(crate) fn connect_for(
    route: &Route,
    service: Service,
    host: &str,
    port: u16,
    patience: Patience,
) -> Result<TcpStream, ConnectError> {
    let active = current().active_for(route, Some(host));
    connect_with(&active, service, host, port, patience, false).map(|(s, _)| s)
}

/// `connect` to a server another server named (a stranger's choice): never
/// to this computer or its network, straight there or through a proxy
/// that might reach them (see `public_net::proxied_reaches_inside`).
pub(crate) fn connect_public(
    service: Service,
    host: &str,
    port: u16,
    patience: Patience,
) -> Result<TcpStream, ConnectError> {
    let active = current().active_for(&Route::ambient(), Some(host));
    connect_with(&active, service, host, port, patience, true).map(|(s, _)| s)
}

/// Connects by the first of `active`'s ways that works; returns the
/// stream and the proxy it went through (`None`: directly).
fn connect_with(
    active: &Active,
    service: Service,
    host: &str,
    port: u16,
    patience: Patience,
    public_only: bool,
) -> Result<(TcpStream, Option<String>), ConnectError> {
    let deadline = Instant::now() + patience.total;
    let bare = host.trim().trim_matches(['[', ']']);
    // International names in their ASCII form, as DNS and proxies take them.
    let ascii = if bare.parse::<IpAddr>().is_ok() {
        bare.to_owned()
    } else {
        idna::domain_to_ascii(bare).unwrap_or_else(|_| bare.to_owned())
    };
    let error = |kind| ConnectError {
        host: bare.to_owned(),
        port,
        kind,
    };
    let mut last = None;
    for way in active.ways(service.scheme(), &ascii, port, service.mail()) {
        let attempt = match way {
            Way::Direct => direct(&ascii, port, deadline, patience.each, public_only)
                .map(|s| (s, None))
                .map_err(error),
            Way::Proxy(hop) => {
                // Through a proxy, which looks the name up itself: refused
                // unless the proxy refuses the local network itself. These
                // settings' own: Tor refuses it, and names aren't looked
                // up here for a connection through Tor.
                let tor = active.settings.mode == Mode::Tor;
                if public_only
                    && crate::sync::public_net::proxied_reaches_inside_for(
                        &ascii,
                        tor || crate::sync::public_net::proxy_filters_egress_declared(),
                        tor,
                        !tor,
                    )
                {
                    Err(error(Failure::ProxiedInside))
                } else {
                    let label = hop.label();
                    through(active, &hop, &ascii, port, deadline, patience.each)
                        .map(|s| (s, Some(label)))
                        .map_err(error)
                }
            }
        };
        match attempt {
            Ok(done) => return Ok(done),
            Err(e) => last = Some(e),
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    Err(last.unwrap_or_else(|| error(Failure::Unresolved)))
}

/// A TCP connection to the first of `host`'s addresses that answers;
/// with `public_only`, to addresses on the internet only.
fn direct(
    host: &str,
    port: u16,
    deadline: Instant,
    each: Duration,
    public_only: bool,
) -> Result<TcpStream, Failure> {
    let addrs: Vec<SocketAddr> =
        crate::sync::dns::lookup(host, port).map_err(|_| Failure::Unresolved)?;
    if addrs.is_empty() {
        return Err(Failure::Unresolved);
    }
    let allowed: Vec<SocketAddr> = addrs
        .into_iter()
        .filter(|a| !public_only || crate::sync::public_net::public_ip(a.ip()))
        .collect();
    if allowed.is_empty() {
        return Err(Failure::Inside);
    }
    let mut last = None;
    for addr in allowed {
        let Some(remaining) = deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
        else {
            break;
        };
        match TcpStream::connect_timeout(&addr, remaining.min(each)) {
            Ok(s) => return Ok(s),
            Err(e) => last = Some(e),
        }
    }
    Err(Failure::Unreachable(last.unwrap_or_else(|| {
        io::Error::new(io::ErrorKind::TimedOut, t!("sync-proxy-timed-out"))
    })))
}

/// A tunnel to `host`:`port` through `hop`.
fn through(
    active: &Active,
    hop: &Hop,
    host: &str,
    port: u16,
    deadline: Instant,
    each: Duration,
) -> Result<TcpStream, Failure> {
    let label = hop.label();
    if hop.protocol == Protocol::Https {
        return Err(Failure::Unsupported(label));
    }
    let mut stream = direct(
        &hop.host,
        hop.port,
        deadline,
        each.max(Duration::from_secs(5)),
        false,
    )
    .map_err(|f| match f {
        Failure::Unreachable(e) => Failure::Proxy(label.clone(), TunnelError::Io(e)),
        Failure::Unresolved | Failure::Inside => Failure::Proxy(
            label.clone(),
            TunnelError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                t!("sync-proxy-proxy-unresolved"),
            )),
        ),
        other => other,
    })?;
    // The handshake within what's left, at least a moment.
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .unwrap_or_default()
        .max(Duration::from_secs(2));
    let fail = |e: TunnelError| Failure::Proxy(label.clone(), e);
    stream
        .set_read_timeout(Some(remaining))
        .map_err(|e| fail(e.into()))?;
    stream
        .set_write_timeout(Some(remaining))
        .map_err(|e| fail(e.into()))?;
    let _ = stream.set_nodelay(true);
    let credentials = active.credentials(hop, host);
    let as_ip = host.parse::<IpAddr>().ok();
    let result = match hop.protocol {
        Protocol::Http => {
            let header = match &hop.auth {
                Auth::Header(value) => Some(value.clone()),
                _ => credentials
                    .as_ref()
                    .map(|(user, pass)| tunnel::basic_authorization(user, pass)),
            };
            tunnel::http_connect(
                &mut stream,
                host,
                port,
                header.as_deref().map(String::as_str),
            )
        }
        Protocol::Socks5 { remote_dns } => {
            let dest = match as_ip {
                Some(ip) => tunnel::Dest::Ip(ip),
                None if remote_dns => tunnel::Dest::Name(host),
                // Looked up here, as the proxy is set to be given addresses.
                None => match crate::sync::dns::lookup(host, port)
                    .ok()
                    .and_then(|a| a.into_iter().next())
                {
                    Some(addr) => tunnel::Dest::Ip(addr.ip()),
                    None => return Err(Failure::Unresolved),
                },
            };
            tunnel::socks5(
                &mut stream,
                dest,
                port,
                credentials.as_ref().map(|(u, p)| (u.as_str(), p.as_str())),
            )
        }
        Protocol::Socks4 => {
            let dest = as_ip.map_or(tunnel::Dest::Name(host), tunnel::Dest::Ip);
            let user = credentials.as_ref().map_or("", |(u, _)| u.as_str());
            tunnel::socks4a(&mut stream, dest, port, user)
        }
        Protocol::Https => unreachable!("refused above"),
    };
    result.map_err(fail)?;
    // Handed over as a direct connection is: the caller sets its own limits
    // (a WebSocket waits on its server for a long time).
    stream.set_read_timeout(None).map_err(|e| fail(e.into()))?;
    stream.set_write_timeout(None).map_err(|e| fail(e.into()))?;
    Ok(stream)
}

/// The server Settings' test connects to.
pub struct TestTarget {
    pub service: Service,
    pub host: String,
    pub port: u16,
}

/// Tries `settings` (not yet saved) for Settings: connects to `target`
/// through them, or with none, reaches the proxy (or loads the PAC file).
/// Returns what happened, in words. Blocks.
pub fn test(
    settings: Settings,
    password: PasswordChange,
    target: Option<TestTarget>,
) -> anyhow::Result<String> {
    let kept = current().profile.settings.has_password;
    try_settings(settings, password, kept, PASSWORD_SECRET.to_owned(), target)
}

/// `test` for account `id`'s own settings (not yet saved), whose saved
/// password, if any, is the account's.
pub fn test_account(
    id: &str,
    settings: Settings,
    password: PasswordChange,
    target: Option<TestTarget>,
) -> anyhow::Result<String> {
    anyhow::ensure!(valid_account_id(id), "not an account's id");
    let kept = current()
        .accounts
        .get(id)
        .is_some_and(|a| a.settings.has_password);
    let settings = settings.for_account();
    try_settings(settings, password, kept, account_secret(id), target)
}

fn try_settings(
    settings: Settings,
    password: PasswordChange,
    kept: bool,
    secret: String,
    target: Option<TestTarget>,
) -> anyhow::Result<String> {
    let mut settings = checked(settings, &password)?;
    let preloaded = match password {
        PasswordChange::Set(p) => {
            settings.has_password = !p.is_empty();
            Some((!p.is_empty()).then_some(p))
        }
        PasswordChange::Clear => {
            settings.has_password = false;
            Some(None)
        }
        PasswordChange::Keep => {
            settings.has_password = kept;
            None
        }
    };
    let active = Active::with_secret(settings, preloaded, secret, &mut PacPool::default());
    if let Some(pac) = &active.pac {
        pac.check()
            .map_err(|e| anyhow::anyhow!(t!("sync-proxy-pac-failed", error = e)))?;
    }
    let patience = Patience {
        total: Duration::from_secs(20),
        each: Duration::from_secs(8),
    };
    if let Some(target) = target {
        let (stream, through) = connect_with(
            &active,
            target.service,
            &target.host,
            target.port,
            patience,
            false,
        )
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        drop(stream);
        let server = authority(target.host.trim_matches(['[', ']']), target.port);
        return Ok(match through {
            Some(proxy) => t!("sync-proxy-test-through", server = server, proxy = proxy),
            None => t!("sync-proxy-test-direct", server = server),
        });
    }
    let hop = match active.settings.mode {
        Mode::Manual | Mode::Tor => match active
            .ways("https", "example.com", 443, false)
            .into_iter()
            .next()
        {
            Some(Way::Proxy(hop)) => Some(hop),
            _ => None,
        },
        Mode::Pac => return Ok(t!("sync-proxy-test-pac-loaded").into()),
        Mode::System | Mode::Direct => None,
    };
    match hop {
        Some(hop) => {
            direct(
                &hop.host,
                hop.port,
                Instant::now() + patience.total,
                patience.each,
                false,
            )
            .map_err(|f| {
                anyhow::anyhow!(t!(
                    "sync-proxy-test-unreachable",
                    proxy = hop.label(),
                    error = match f {
                        Failure::Unreachable(e) => e.to_string(),
                        _ => t!("sync-proxy-proxy-unresolved").into(),
                    }
                ))
            })?;
            Ok(t!("sync-proxy-test-reached", proxy = hop.label()))
        }
        None => Ok(t!("sync-proxy-test-nothing").into()),
    }
}

/// The proxies the system's settings give web requests and mail, for
/// Settings to show (without credentials).
pub fn system_proxies() -> (Option<String>, Option<String>) {
    let active = Active::new(Settings::default(), Some(None));
    let label = |mail: bool| match active
        .ways("https", "example.com", 443, mail)
        .into_iter()
        .next()
    {
        Some(Way::Proxy(hop)) => Some(hop.label()),
        _ => None,
    };
    (label(false), label(true))
}

/// The last failure of the profile's PAC file in effect, if any.
pub fn pac_error() -> Option<String> {
    current().profile.pac.as_ref().and_then(|p| p.last_error())
}

/// The last failure of account `id`'s own PAC file in effect, if any.
pub fn pac_error_for(id: &str) -> Option<String> {
    current()
        .accounts
        .get(id)
        .and_then(|a| a.pac.as_ref())
        .and_then(|p| p.last_error())
}

#[cfg(test)]
mod tests;
