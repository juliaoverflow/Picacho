//! The proxy Picacho's connections go through (Settings → Network): the
//! system's (its environment variables, or macOS's and Windows' settings),
//! none, one given by hand (HTTP or SOCKS5), Tor, or a proxy
//! auto-configuration (PAC) file.
//!
//! Web requests (reqwest) ask `for_url` for each request's proxy, so a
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
mod pac;
mod tunnel;

/// A PAC file's own process (`main.rs`): its flag, its entry point, and
/// the allocator that limits its memory.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) use pac::{
    LimitedAllocator,
    child::{FLAG as PAC_WORKER_FLAG, main as pac_worker},
};
pub(crate) use tunnel::TunnelError;

use hyper_util::client::proxy::matcher::Matcher;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// The preference the settings are saved under (JSON), in the database:
/// it may hold a user name, so it isn't in the plain settings file, and
/// it belongs to this computer's network, so it isn't shared.
pub const PREFERENCE: &str = "network_proxy";
/// The keychain entry of the proxy's password.
const PASSWORD_SECRET: &str = "network-proxy-password";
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

/// The settings in effect, with what they need at hand.
struct Active {
    settings: Settings,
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
    fn new(settings: Settings, password: Option<Option<Zeroizing<String>>>) -> Self {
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
        let pac = (settings.mode == Mode::Pac).then(|| pac::Pac::start(settings.pac_url.clone()));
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
            let read = crate::manage::store::read_secret_text(PASSWORD_SECRET);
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

/// The settings in effect, and the JSON they were loaded from.
static ACTIVE: RwLock<Option<(Arc<Active>, String)>> = RwLock::new(None);

fn current() -> Arc<Active> {
    if let Some((active, _)) = &*ACTIVE.read().unwrap_or_else(|e| e.into_inner()) {
        return active.clone();
    }
    let mut slot = ACTIVE.write().unwrap_or_else(|e| e.into_inner());
    slot.get_or_insert_with(|| {
        (
            Arc::new(Active::new(Settings::default(), None)),
            String::new(),
        )
    })
    .0
    .clone()
}

fn install(settings: Settings, password: Option<Option<Zeroizing<String>>>, json: String) {
    let mut slot = ACTIVE.write().unwrap_or_else(|e| e.into_inner());
    // A password already read stays at hand, unless it changed.
    let password = password.or_else(|| {
        let (old, _) = slot.as_ref()?;
        if !(old.settings.has_password && settings.has_password) {
            return None;
        }
        old.password
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    });
    *slot = Some((Arc::new(Active::new(settings, password)), json));
}

/// The settings as saved in `store` (the defaults where none or unreadable).
pub fn saved(store: &crate::manage::store::Store) -> Settings {
    parse(&store.preference(PREFERENCE).unwrap_or_default())
}

fn parse(json: &str) -> Settings {
    serde_json::from_str::<Settings>(json)
        .ok()
        .map(Settings::normalized)
        .filter(|s| s.check(None).is_ok())
        .unwrap_or_default()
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
    install(parse(&json), None, json);
}

/// What happens to the saved password.
pub enum PasswordChange {
    Keep,
    Set(Zeroizing<String>),
    Clear,
}

/// Saves `settings` (and the password, to the keychain) and applies them
/// to this process's connections. Blocks on the keychain: not for the
/// interface's thread.
pub fn save(
    store: &crate::manage::store::Store,
    settings: Settings,
    password: PasswordChange,
) -> anyhow::Result<()> {
    let mut settings = settings.normalized();
    let typed = match &password {
        PasswordChange::Set(p) => Some(p.as_str()),
        _ => None,
    };
    settings
        .check(typed)
        .map_err(|p| anyhow::anyhow!(p.message()))?;
    let preloaded = match password {
        PasswordChange::Set(p) if !p.is_empty() => {
            crate::manage::store::write_secret_text(PASSWORD_SECRET, &p)?;
            settings.has_password = true;
            Some(Some(p))
        }
        PasswordChange::Set(_) | PasswordChange::Clear => {
            if settings.has_password || saved(store).has_password {
                crate::manage::store::delete_secret(PASSWORD_SECRET)?;
            }
            settings.has_password = false;
            Some(None)
        }
        PasswordChange::Keep => {
            settings.has_password = saved(store).has_password;
            None
        }
    };
    let json = serde_json::to_string(&settings)?;
    store.set_preference(PREFERENCE, &json)?;
    install(settings, preloaded, json);
    Ok(())
}

/// Whether Picacho may look names up itself, with the system's resolver
/// (DKIM, SPF, DMARC and DANE checks, and the checks that keep requests
/// from reaching the local network): not with Tor, where every lookup
/// would tell the network which servers and senders are involved.
pub(crate) fn local_dns_allowed() -> bool {
    current().settings.mode != Mode::Tor
}

/// Connections Picacho doesn't make itself, so can't send through a proxy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unroutable {
    /// Proton's API client and its push receiver, which follow only the
    /// system's proxy.
    Proton,
    /// The system's Kerberos, which finds and asks its realm's servers
    /// (KDCs) itself, as its own settings say.
    Kerberos,
}

/// Fails with Tor for connections Picacho can't route itself (`what`):
/// those would leave Tor, so they aren't made.
pub(crate) fn ensure_routable(what: Unroutable) -> anyhow::Result<()> {
    if current().settings.mode == Mode::Tor {
        anyhow::bail!(match what {
            Unroutable::Proton => t!("sync-proxy-not-through-tor"),
            Unroutable::Kerberos => t!("sync-proxy-kerberos-not-through-tor"),
        });
    }
    Ok(())
}

/// Whether the proxy refuses to connect to this computer and its network
/// itself: Tor does (`ClientRejectInternalAddresses`, and exits'
/// `ExitPolicyRejectPrivate`).
pub(crate) fn filters_egress() -> bool {
    current().settings.mode == Mode::Tor
}

/// Whether any proxy is in use.
pub(crate) fn configured() -> bool {
    let active = current();
    match active.settings.mode {
        Mode::Direct => false,
        Mode::System => !active
            .known_hosts
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_empty(),
        Mode::Manual | Mode::Tor | Mode::Pac => true,
    }
}

/// Whether `name` is a proxy's own name (which may be on the local network).
pub(crate) fn is_proxy_host(name: &str) -> bool {
    let name = name.trim_matches(['[', ']']).to_ascii_lowercase();
    current()
        .known_hosts
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .contains(&name)
}

/// Whether a web request to `url` goes through a proxy.
pub(crate) fn intercepts(url: &url::Url) -> bool {
    let (Some(host), Some(port)) = (url.host_str(), url.port_or_known_default()) else {
        return false;
    };
    matches!(
        current().ways(url.scheme(), host, port, false).first(),
        Some(Way::Proxy(_))
    )
}

/// The proxy for a web request to `url`, as reqwest takes it, or `None` to
/// go straight there.
pub(crate) fn for_url(url: &url::Url) -> Option<url::Url> {
    let host = url.host_str()?;
    let port = url.port_or_known_default()?;
    let active = current();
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

/// The proxy every web client takes: asked per request, so Settings'
/// changes apply to clients already built.
pub(crate) fn reqwest_proxy() -> reqwest::Proxy {
    reqwest::Proxy::custom(for_url)
}

/// A blocking web client's builder with the proxy set, and the
/// certificate authorities Settings → Network → Certificates trusts.
pub(crate) fn http_client() -> reqwest::blocking::ClientBuilder {
    crate::sync::trust::add_web_roots(reqwest::blocking::Client::builder().proxy(reqwest_proxy()))
}

/// A web client kept in `slot`, built by `build` the first time and again
/// once the trust settings change (`http_client` builds their authorities
/// in; the proxy is looked up for each request, so it may change freely).
/// Building one per request loaded the system's roots again, started a
/// thread, and kept no connection for the next.
pub(crate) fn kept_client(
    slot: &'static std::sync::Mutex<Option<(u64, reqwest::blocking::Client)>>,
    build: impl FnOnce() -> anyhow::Result<reqwest::blocking::Client>,
) -> anyhow::Result<reqwest::blocking::Client> {
    let generation = crate::sync::trust::generation();
    if let Some((built, client)) = &*slot.lock().unwrap_or_else(|e| e.into_inner())
        && *built == generation
    {
        return Ok(client.clone());
    }
    let client = build()?;
    *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some((generation, client.clone()));
    Ok(client)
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
/// name for it. Blocks.
pub(crate) fn connect(
    service: Service,
    host: &str,
    port: u16,
    patience: Patience,
) -> Result<TcpStream, ConnectError> {
    connect_with(&current(), service, host, port, patience, false).map(|(s, _)| s)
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
    connect_with(&current(), service, host, port, patience, true).map(|(s, _)| s)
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
                // unless the proxy refuses the local network itself.
                if public_only
                    && crate::sync::public_net::proxied_reaches_inside(
                        &ascii,
                        crate::sync::public_net::proxy_filters_egress(),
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
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|_| Failure::Unresolved)?
        .collect();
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
                None => match (host, port)
                    .to_socket_addrs()
                    .ok()
                    .and_then(|mut a| a.next())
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
    let mut settings = settings.normalized();
    let typed = match &password {
        PasswordChange::Set(p) => Some(p.as_str()),
        _ => None,
    };
    settings
        .check(typed)
        .map_err(|p| anyhow::anyhow!(p.message()))?;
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
            settings.has_password = current().settings.has_password;
            None
        }
    };
    let active = Active::new(settings, preloaded);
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

/// The last failure of the PAC file in effect, if any.
pub fn pac_error() -> Option<String> {
    current().pac.as_ref().and_then(|p| p.last_error())
}

#[cfg(test)]
mod tests;
