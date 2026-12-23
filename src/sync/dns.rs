//! How Picacho looks names up: with the system's resolver, or with DNS
//! over HTTPS (RFC 8484) or DNS over TLS (RFC 7858) when Settings → Network
//! names a service.
//!
//! Over HTTPS, each query goes to the service as an `application/dns-message`
//! over HTTP/2 and TLS (§4.1, §5.2); over TLS, as DNS messages on a TLS
//! connection to port 853 (RFC 7858 §3.1), the service's certificate
//! checked against its name (RFC 8310's strict profile: nothing is asked
//! in the clear if it fails). Either way the network in between sees
//! neither the names asked for nor the answers. That covers the mail servers'
//! names (`lookup_each` and `lookup`, which `proxy::connect` and the web clients' `Resolver`
//! use) and the records Picacho checks itself (DKIM, SPF, DMARC, MX, TLSA:
//! `config`, which `auth`'s resolvers are built from).
//!
//! A service is reached at its own addresses: the presets' are known, and a
//! service given by address is looked up once with the system's resolver
//! (§10 calls this bootstrapping; its certificate is still checked, so a
//! forged answer can't stand in for it). Names no public service can know
//! (`localhost`, a single label, `.local`, `.home.arpa`, `.internal`) are
//! still asked of the system. Nothing else falls back to the system when
//! the service fails: that would tell the network what was kept from it.
use hickory_resolver::{
    TokioResolver,
    config::{
        CLOUDFLARE, ConnectionConfig, GOOGLE, LookupIpStrategy, NameServerConfig, QUAD9,
        ResolverConfig, ResolverOpts, ServerGroup,
    },
    net::runtime::TokioRuntimeProvider,
};
use serde::{Deserialize, Serialize};
use std::{
    io,
    net::{IpAddr, SocketAddr, ToSocketAddrs},
    sync::{
        Arc, OnceLock, RwLock,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

/// The preference the choice is saved under (JSON), in the database: it
/// belongs to this computer's network, as the proxy does. Named for DNS
/// over HTTPS, the first way it had.
pub const PREFERENCE: &str = "dns_over_https";
/// The longest service address taken.
const MAX_URL: usize = 2048;
/// The most addresses a service given by address is reached at.
const MAX_SERVERS: usize = 8;
/// How long one lookup may take, retries included.
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the service is waited for, each try.
const QUERY_TIMEOUT: Duration = Duration::from_secs(4);
/// The path RFC 8484 §4.1's examples and every preset use.
const DEFAULT_PATH: &str = "/dns-query";
/// DNS over TLS's port (RFC 7858 §3.1).
const TLS_PORT: u16 = 853;

/// Settings → Network → Encrypted DNS: the service, and how it's asked.
/// Saved as the service's JSON with `over` beside it, so a choice saved
/// before DNS over TLS reads back as over HTTPS.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    #[serde(flatten)]
    pub service: Doh,
    #[serde(default, skip_serializing_if = "Over::is_https")]
    pub over: Over,
}

/// How the service is asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Over {
    /// DNS over HTTPS (RFC 8484).
    #[default]
    Https,
    /// DNS over TLS (RFC 7858).
    Tls,
}
impl Over {
    fn is_https(&self) -> bool {
        *self == Self::Https
    }
}

impl Choice {
    pub fn is_on(&self) -> bool {
        self.service.is_on()
    }
    /// Read back from the saved preference; anything unreadable is off.
    pub fn parse(json: &str) -> Self {
        serde_json::from_str(json).unwrap_or_default()
    }
    /// Checks a choice before it's saved: a custom service's address is
    /// an https address over HTTPS, a name (and port) over TLS.
    pub fn check(&self) -> Result<(), Problem> {
        match (&self.service, self.over) {
            (Doh::Custom { url }, Over::Https) => Doh::endpoint(url).map(|_| ()),
            (Doh::Custom { url }, Over::Tls) => Doh::tls_endpoint(url).map(|_| ()),
            _ => Ok(()),
        }
    }
}

/// Settings → Network → Encrypted DNS's service.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "service", rename_all = "lowercase")]
pub enum Doh {
    /// The system's resolver.
    #[default]
    Off,
    Cloudflare,
    Google,
    Quad9,
    /// A service by its address: over HTTPS, `https://dns.example/dns-query`
    /// or the URI template RFC 8484 §3 has services publish; over TLS, its
    /// name and port (`dns.example`, `dns.example:853`, `tls://…`).
    Custom {
        url: String,
    },
}

impl Doh {
    pub fn is_on(&self) -> bool {
        *self != Self::Off
    }
    /// The service's host, path and port for a custom address, checked:
    /// https, a host, no credentials, query or fragment (hickory sends
    /// POST to the path, §4.1); RFC 6570's `{?dns}` is dropped.
    pub fn endpoint(url: &str) -> Result<Endpoint, Problem> {
        let url = url.trim();
        if url.is_empty() || url.len() > MAX_URL {
            return Err(Problem::Address);
        }
        let url = url.replace("{?dns}", "");
        let parsed = url::Url::parse(&url).map_err(|_| Problem::Address)?;
        if parsed.scheme() != "https" {
            return Err(Problem::NotHttps);
        }
        if !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(Problem::Address);
        }
        let host = match parsed.host() {
            Some(url::Host::Domain(d)) => d.to_ascii_lowercase(),
            Some(url::Host::Ipv4(ip)) => ip.to_string(),
            Some(url::Host::Ipv6(ip)) => ip.to_string(),
            None => return Err(Problem::Address),
        };
        let path = match parsed.path() {
            "" | "/" => DEFAULT_PATH.to_owned(),
            p => p.to_owned(),
        };
        Ok(Endpoint {
            host,
            path,
            port: parsed.port().unwrap_or(443),
        })
    }
    /// A DNS over TLS service's name (the one its certificate is checked
    /// against, RFC 8310 §8.1) and port, from `dns.example`,
    /// `dns.example:853` or `tls://dns.example:853`; an address alone is
    /// its own name. No path, credentials, query or fragment.
    pub fn tls_endpoint(given: &str) -> Result<Endpoint, Problem> {
        let given = given.trim();
        if given.is_empty() || given.len() > MAX_URL {
            return Err(Problem::TlsAddress);
        }
        if given.contains("://") && !given.to_ascii_lowercase().starts_with("tls://") {
            return Err(Problem::NotTls);
        }
        let rest = given
            .get(given.find("://").map_or(0, |i| i + 3)..)
            .unwrap_or_default();
        let parsed = url::Url::parse(&format!("tls://{rest}")).map_err(|_| Problem::TlsAddress)?;
        if !parsed.username().is_empty()
            || parsed.password().is_some()
            || !matches!(parsed.path(), "" | "/")
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(Problem::TlsAddress);
        }
        let host = match parsed.host() {
            Some(url::Host::Domain(d)) if d.contains('.') || d.parse::<IpAddr>().is_ok() => {
                d.to_ascii_lowercase()
            }
            Some(url::Host::Ipv4(ip)) => ip.to_string(),
            Some(url::Host::Ipv6(ip)) => ip.to_string(),
            _ => return Err(Problem::TlsAddress),
        };
        Ok(Endpoint {
            host,
            path: String::new(),
            port: parsed.port().unwrap_or(TLS_PORT),
        })
    }
}

/// Where a service given by address answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint {
    pub host: String,
    pub path: String,
    pub port: u16,
}

/// Why a service's address can't be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Address,
    NotHttps,
    NotTls,
    TlsAddress,
}
impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Self::Address => t!("sync-dns-address-invalid"),
            Self::NotHttps => t!("sync-dns-address-not-https"),
            Self::NotTls => t!("sync-dns-address-not-tls"),
            Self::TlsAddress => t!("sync-dns-tls-address-invalid"),
        }
    }
}

/// The choice in effect, and the resolver built for it once asked.
struct Active {
    json: String,
    choice: Choice,
    resolver: OnceLock<Option<TokioResolver>>,
}

static ACTIVE: RwLock<Option<Arc<Active>>> = RwLock::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn current() -> Option<Arc<Active>> {
    ACTIVE.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The choice in effect.
pub fn choice() -> Choice {
    current().map(|a| a.choice.clone()).unwrap_or_default()
}

/// Changes each time the choice does, for resolvers built from `config`
/// to be built again.
pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

/// Takes the saved choice for this process's lookups, if it changed
/// (another process's Settings may have changed it): with the proxy's
/// settings, from `proxy::load`.
pub fn load(store: &crate::manage::store::Store) {
    apply(&store.preference(PREFERENCE).unwrap_or_default());
}

fn apply(json: &str) {
    if current().is_some_and(|a| a.json == json) {
        return;
    }
    let mut slot = ACTIVE.write().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_some_and(|a| a.json == json) {
        return;
    }
    GENERATION.fetch_add(1, Ordering::AcqRel);
    *slot = Some(Arc::new(Active {
        json: json.to_owned(),
        choice: Choice::parse(json),
        resolver: OnceLock::new(),
    }));
}

/// Saves `choice` and uses it from now on.
pub fn save(store: &crate::manage::store::Store, choice: &Choice) -> anyhow::Result<()> {
    choice.check().map_err(|p| anyhow::anyhow!(p.message()))?;
    let json = if choice.is_on() {
        serde_json::to_string(choice)?
    } else {
        String::new()
    };
    if json.is_empty() {
        store.remove_preference(PREFERENCE)?;
    } else {
        store.set_preference(PREFERENCE, &json)?;
    }
    apply(&json);
    Ok(())
}

/// The name servers for `choice`, over HTTPS or TLS; none for `Off`. A
/// custom service's name is looked up with the system's resolver here.
fn servers(choice: &Choice) -> io::Result<Vec<NameServerConfig>> {
    let group = |g: &ServerGroup<'_>| match choice.over {
        Over::Https => g.https().collect::<Vec<_>>(),
        Over::Tls => g.tls().collect(),
    };
    Ok(match &choice.service {
        Doh::Off => Vec::new(),
        Doh::Cloudflare => group(&CLOUDFLARE),
        Doh::Google => group(&GOOGLE),
        Doh::Quad9 => group(&QUAD9),
        Doh::Custom { url } => {
            let endpoint = match choice.over {
                Over::Https => Doh::endpoint(url),
                Over::Tls => Doh::tls_endpoint(url),
            }
            .map_err(|p| io::Error::new(io::ErrorKind::InvalidInput, p.message()))?;
            let ips: Vec<IpAddr> = match endpoint.host.parse::<IpAddr>() {
                Ok(ip) => vec![ip],
                Err(_) => (endpoint.host.as_str(), endpoint.port)
                    .to_socket_addrs()?
                    .map(|a| a.ip())
                    .take(MAX_SERVERS)
                    .collect(),
            };
            let name: Arc<str> = Arc::from(endpoint.host.as_str());
            let path: Arc<str> = Arc::from(endpoint.path.as_str());
            ips.into_iter()
                .map(|ip| {
                    let mut connection = match choice.over {
                        Over::Https => ConnectionConfig::https(name.clone(), Some(path.clone())),
                        Over::Tls => ConnectionConfig::tls(name.clone()),
                    };
                    connection.port = endpoint.port;
                    NameServerConfig::new(ip, true, vec![connection])
                })
                .collect()
        }
    })
}

/// What a resolver is built from: the system's configuration, or the
/// chosen service's (with the system's options: hosts file, attempts).
/// None when neither can be had.
pub(crate) fn config() -> Option<(ResolverConfig, ResolverOpts)> {
    config_for(&choice())
}

fn config_for(choice: &Choice) -> Option<(ResolverConfig, ResolverOpts)> {
    let system = crate::sync::auth::system_conf();
    if !choice.is_on() {
        return system;
    }
    let servers = servers(choice).ok().filter(|s| !s.is_empty())?;
    let options = system.map(|(_, o)| o).unwrap_or_default();
    Some((ResolverConfig::from_name_servers(servers), options))
}

/// The resolver `lookup` uses while a service is chosen, built once per
/// choice on the shared runtime.
fn resolver(active: &Active) -> Option<TokioResolver> {
    active
        .resolver
        .get_or_init(|| {
            let runtime = crate::sync::shared_runtime()?;
            let _entered = runtime.enter();
            let (config, mut options) = config_for(&active.choice)?;
            options.timeout = QUERY_TIMEOUT;
            options.attempts = 2;
            options.ip_strategy = LookupIpStrategy::Ipv4AndIpv6;
            let mut builder =
                TokioResolver::builder_with_config(config, TokioRuntimeProvider::default());
            *builder.options_mut() = options;
            builder.build().ok()
        })
        .clone()
}

/// The resolver for records beyond addresses (HTTPS records, `svcb`),
/// whatever the choice: the system's configuration when it's off.
fn record_resolver() -> Option<TokioResolver> {
    static OFF: OnceLock<Arc<Active>> = OnceLock::new();
    let active = current().unwrap_or_else(|| {
        OFF.get_or_init(|| {
            Arc::new(Active {
                json: String::new(),
                choice: Choice::default(),
                resolver: OnceLock::new(),
            })
        })
        .clone()
    });
    resolver(&active)
}

/// Whether `host` is a name only this computer or its network can answer
/// for, so it's asked of the system whatever the choice.
fn stays_local(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    !host.contains('.')
        || ["localhost", "local", "home.arpa", "internal"]
            .iter()
            .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

/// An IPv6 address without its brackets.
fn bare(host: &str) -> &str {
    host.trim_start_matches('[').trim_end_matches(']')
}

/// `host`'s addresses with `port`, looked up as Settings → Network says.
/// Blocks; call from outside Tokio, or from `spawn_blocking`.
pub(crate) fn lookup(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    if let Ok(ip) = bare(host).parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let active = current();
    let Some(active) = active.filter(|a| a.choice.is_on() && !stays_local(host)) else {
        return Ok((host, port).to_socket_addrs()?.collect());
    };
    let unavailable = || io::Error::other(t!("sync-dns-encrypted-unavailable"));
    let resolver = resolver(&active).ok_or_else(unavailable)?;
    let runtime = crate::sync::shared_runtime().ok_or_else(unavailable)?;
    let (tx, rx) = std::sync::mpsc::channel();
    let name = host.to_owned();
    // On the shared runtime, where the resolver's connections live; waited
    // for here, so this may be called from another runtime's blocking pool.
    runtime.spawn(async move {
        let _ = tx.send(resolver.lookup_ip(name.as_str()).await);
    });
    let found = rx
        .recv_timeout(LOOKUP_TIMEOUT)
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, t!("sync-dns-encrypted-timed-out")))?
        .map_err(|e| io::Error::new(io::ErrorKind::NotFound, e.to_string()))?;
    let addrs: Vec<SocketAddr> = found.iter().map(|ip| SocketAddr::new(ip, port)).collect();
    if addrs.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            t!("sync-dns-not-found"),
        ));
    }
    Ok(addrs)
}

/// Some of a name's addresses, as `lookup_each` finds them; empty when its
/// lookup failed.
pub(crate) enum Answer {
    /// All there are, in the order to try them (RFC 6724, as the system
    /// has it set).
    Both(Vec<SocketAddr>),
    Ipv6(Vec<SocketAddr>),
    Ipv4(Vec<SocketAddr>),
}

/// `lookup` without waiting: `answer` gets `Both`, or `Ipv6` and `Ipv4` as
/// each arrives. Call on the shared runtime.
///
/// The system is asked for both at once: asked for one family, it would
/// look past a hosts file entry that has only the other.
pub(crate) fn lookup_each(host: &str, port: u16, answer: impl Fn(Answer) + Clone + Send + 'static) {
    let encrypted = current().filter(|a| {
        a.choice.is_on() && !stays_local(host) && bare(host).parse::<IpAddr>().is_err()
    });
    let host = host.to_owned();
    let Some(active) = encrypted else {
        tokio::task::spawn_blocking(move || {
            answer(Answer::Both(lookup(&host, port).unwrap_or_default()));
        });
        return;
    };
    tokio::spawn(async move {
        // Building the resolver may look the service itself up.
        let resolver = tokio::task::spawn_blocking(move || resolver(&active)).await;
        let Ok(Some(resolver)) = resolver else {
            return answer(Answer::Both(Vec::new()));
        };
        let (other, also, name) = (resolver.clone(), answer.clone(), host.clone());
        tokio::spawn(async move {
            let addrs = found(resolver.ipv6_lookup(name), port).await;
            answer(Answer::Ipv6(addrs));
        });
        tokio::spawn(async move {
            let addrs = found(other.ipv4_lookup(host), port).await;
            also(Answer::Ipv4(addrs));
        });
    });
}

/// The addresses in one family's answer.
async fn found<E>(
    lookup: impl Future<Output = Result<hickory_resolver::lookup::Lookup, E>>,
    port: u16,
) -> Vec<SocketAddr> {
    let Ok(Ok(lookup)) = tokio::time::timeout(LOOKUP_TIMEOUT, lookup).await else {
        return Vec::new();
    };
    lookup
        .answers()
        .iter()
        .filter_map(|r| r.data.ip_addr())
        .map(|ip| SocketAddr::new(ip, port))
        .collect()
}

/// Web clients' lookups (`proxy::http_client_for`): where the connection was
/// planned (`trust::ech`), the addresses it is to use, else through
/// `lookup`, with the endpoints a name's HTTPS records name first (`svcb`).
pub(crate) struct Resolver;
impl reqwest::dns::Resolve for Resolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let found = match crate::sync::trust::ech::planned(&host) {
                Some(addresses) => addresses,
                None => tokio::task::spawn_blocking(move || svcb::lookup_web(&host)).await??,
            };
            Ok(Box::new(found.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

#[path = "dns_svcb.rs"]
pub(crate) mod svcb;

#[cfg(test)]
#[path = "dns_tests.rs"]
mod tests;
