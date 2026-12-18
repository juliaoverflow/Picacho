//! How Picacho looks names up: with the system's resolver, or with DNS
//! over HTTPS (RFC 8484) when Settings → Network names a service.
//!
//! Over HTTPS, each query goes to the service as an `application/dns-message`
//! over HTTP/2 and TLS (§4.1, §5.2), so the network in between sees neither
//! the names asked for nor the answers. That covers the mail servers'
//! names (`lookup`, which `proxy::connect` and the web clients' `Resolver`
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
/// belongs to this computer's network, as the proxy does.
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

/// Settings → Network → DNS over HTTPS.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "service", rename_all = "lowercase")]
pub enum Doh {
    /// The system's resolver.
    #[default]
    Off,
    Cloudflare,
    Google,
    Quad9,
    /// A service by its address (`https://dns.example/dns-query`, or the
    /// URI template RFC 8484 §3 has services publish).
    Custom {
        url: String,
    },
}

impl Doh {
    pub fn is_on(&self) -> bool {
        *self != Self::Off
    }
    /// Read back from the saved preference; anything unreadable is off.
    pub fn parse(json: &str) -> Self {
        serde_json::from_str(json).unwrap_or_default()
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
    /// Checks a choice before it's saved.
    pub fn check(&self) -> Result<(), Problem> {
        match self {
            Self::Custom { url } => Self::endpoint(url).map(|_| ()),
            _ => Ok(()),
        }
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
}
impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Self::Address => t!("sync-dns-address-invalid"),
            Self::NotHttps => t!("sync-dns-address-not-https"),
        }
    }
}

/// The choice in effect, and the resolver built for it once asked.
struct Active {
    json: String,
    choice: Doh,
    resolver: OnceLock<Option<TokioResolver>>,
}

static ACTIVE: RwLock<Option<Arc<Active>>> = RwLock::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn current() -> Option<Arc<Active>> {
    ACTIVE.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The choice in effect.
pub fn choice() -> Doh {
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
        choice: Doh::parse(json),
        resolver: OnceLock::new(),
    }));
}

/// Saves `choice` and uses it from now on.
pub fn save(store: &crate::manage::store::Store, choice: &Doh) -> anyhow::Result<()> {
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

/// The name servers for `choice`, over HTTPS; none for `Off`. A custom
/// service's name is looked up with the system's resolver here.
fn servers(choice: &Doh) -> io::Result<Vec<NameServerConfig>> {
    let group = |g: &ServerGroup<'_>| g.https().collect::<Vec<_>>();
    Ok(match choice {
        Doh::Off => Vec::new(),
        Doh::Cloudflare => group(&CLOUDFLARE),
        Doh::Google => group(&GOOGLE),
        Doh::Quad9 => group(&QUAD9),
        Doh::Custom { url } => {
            let endpoint = Doh::endpoint(url)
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
                    let mut connection = ConnectionConfig::https(name.clone(), Some(path.clone()));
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

fn config_for(choice: &Doh) -> Option<(ResolverConfig, ResolverOpts)> {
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

/// Whether `host` is a name only this computer or its network can answer
/// for, so it's asked of the system whatever the choice.
fn stays_local(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    !host.contains('.')
        || ["localhost", "local", "home.arpa", "internal"]
            .iter()
            .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

/// `host`'s addresses with `port`, looked up as Settings → Network says.
/// Blocks; call from outside Tokio, or from `spawn_blocking`.
pub(crate) fn lookup(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = bare.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let active = current();
    let Some(active) = active.filter(|a| a.choice.is_on() && !stays_local(host)) else {
        return Ok((host, port).to_socket_addrs()?.collect());
    };
    let unavailable = || io::Error::other(t!("sync-dns-service-unavailable"));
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
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, t!("sync-dns-timed-out")))?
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

/// Web clients' lookups (`proxy::http_client_for`), through `lookup`.
pub(crate) struct Resolver;
impl reqwest::dns::Resolve for Resolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let found = tokio::task::spawn_blocking(move || lookup(&host, 0)).await??;
            Ok(Box::new(found.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

#[cfg(test)]
#[path = "dns_tests.rs"]
mod tests;
