//! How Picacho looks names up: with the system's resolver, or with DNS
//! over HTTPS (RFC 8484), TLS (RFC 7858) or QUIC (RFC 9250) when Settings →
//! Network names a service, or has it use the network's own resolver
//! encrypted where that offers it (RFC 9462, `ddr`).
//!
//! Over HTTPS, each query goes to the service as an `application/dns-message`
//! over HTTP/2 and TLS (§4.1, §5.2); over TLS, as DNS messages on a TLS
//! connection to port 853 (RFC 7858 §3.1), the service's certificate
//! checked against its name (RFC 8310's strict profile: nothing is asked
//! in the clear if it fails); over QUIC, each on a stream of its own to UDP
//! port 853 (RFC 9250 §4.1.1, §4.2), the certificate checked the same way
//! and the query padded (by hickory-net's patch, which pads mail-auth's too). Either way the network in between sees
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
//! Only the network's own resolver does (`Doh::Network`), which the system
//! asks in the clear anyway.
use hickory_resolver::{
    TokioResolver,
    config::{
        CLOUDFLARE, ConnectionConfig, GOOGLE, LookupIpStrategy, NameServerConfig, QUAD9,
        ResolverConfig, ResolverOpts, ServerGroup,
    },
    net::{NetError, runtime::TokioRuntimeProvider},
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
/// DNS over TLS's port (RFC 7858 §3.1), and over QUIC's (RFC 9250 §4.1.1).
const TLS_PORT: u16 = 853;
/// The port DNS over QUIC must not use (RFC 9250 §4.1.1).
const PLAIN_PORT: u16 = 53;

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
    /// DNS over QUIC (RFC 9250).
    Quic,
}
impl Over {
    fn is_https(&self) -> bool {
        *self == Self::Https
    }
    /// The connection to a service whose certificate must be for `name`,
    /// a name or an address. `path` is for HTTPS.
    fn connection(self, name: &Arc<str>, path: &str, port: u16) -> ConnectionConfig {
        let mut connection = match self {
            Self::Https => ConnectionConfig::https(name.clone(), Some(Arc::from(path))),
            Self::Tls => ConnectionConfig::tls(name.clone()),
            Self::Quic => ConnectionConfig::quic(name.clone()),
        };
        connection.port = port;
        connection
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
    /// an https address over HTTPS, a name (and port) over TLS and QUIC; a
    /// known one offers the protocol.
    pub fn check(&self) -> Result<(), Problem> {
        match &self.service {
            Doh::Custom { url } => Doh::custom_endpoint(url, self.over).map(|_| ()),
            service if !service.offers(self.over) => Err(Problem::NoQuic),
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
    /// The network's own resolver, encrypted where it offers that and
    /// proves it's the same one (RFC 9462, `ddr`), else the system's.
    Network,
    Cloudflare,
    Google,
    Quad9,
    /// A service by its address: over HTTPS, `https://dns.example/dns-query`
    /// or the URI template RFC 8484 §3 has services publish; over TLS or
    /// QUIC, its name and port (`dns.example`, `dns.example:853`, `tls://…`,
    /// `quic://…`).
    Custom {
        url: String,
    },
}

impl Doh {
    pub fn is_on(&self) -> bool {
        *self != Self::Off
    }
    /// Whether the service can be asked over `over`. Of the known ones only
    /// Quad9 answers DNS over QUIC, by their own documentation (Cloudflare's
    /// and Google's list DNS over TLS and HTTPS, December 2026).
    pub fn offers(&self, over: Over) -> bool {
        !matches!((self, over), (Self::Cloudflare | Self::Google, Over::Quic))
    }
    /// Whether the system's resolver is asked where no encrypted one is
    /// found. A service somebody chose never gives way to it.
    fn gives_way(&self) -> bool {
        *self == Self::Network
    }
    fn custom_endpoint(given: &str, over: Over) -> Result<Endpoint, Problem> {
        match over {
            Over::Https => Self::endpoint(given),
            Over::Tls => Self::tls_endpoint(given),
            Over::Quic => Self::quic_endpoint(given),
        }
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
        Self::named_endpoint(given, "tls://", Problem::NotTls, Problem::TlsAddress)
    }
    /// A DNS over QUIC service's name and port, given as `tls_endpoint`'s
    /// are, with `quic://`.
    pub fn quic_endpoint(given: &str) -> Result<Endpoint, Problem> {
        let endpoint =
            Self::named_endpoint(given, "quic://", Problem::NotQuic, Problem::QuicAddress)?;
        if endpoint.port == PLAIN_PORT {
            return Err(Problem::QuicPort);
        }
        Ok(endpoint)
    }
    fn named_endpoint(
        given: &str,
        scheme: &str,
        other_scheme: Problem,
        invalid: Problem,
    ) -> Result<Endpoint, Problem> {
        let given = given.trim();
        if given.is_empty() || given.len() > MAX_URL {
            return Err(invalid);
        }
        if given.contains("://") && !given.to_ascii_lowercase().starts_with(scheme) {
            return Err(other_scheme);
        }
        let rest = given
            .get(given.find("://").map_or(0, |i| i + 3)..)
            .unwrap_or_default();
        let parsed = url::Url::parse(&format!("{scheme}{rest}")).map_err(|_| invalid)?;
        if !parsed.username().is_empty()
            || parsed.password().is_some()
            || !matches!(parsed.path(), "" | "/")
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(invalid);
        }
        let host = match parsed.host() {
            Some(url::Host::Domain(d)) if d.contains('.') || d.parse::<IpAddr>().is_ok() => {
                d.to_ascii_lowercase()
            }
            Some(url::Host::Ipv4(ip)) => ip.to_string(),
            Some(url::Host::Ipv6(ip)) => ip.to_string(),
            _ => return Err(invalid),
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
    NotQuic,
    QuicAddress,
    /// DNS over QUIC on DNS's own port.
    QuicPort,
    /// The service has no DNS over QUIC.
    NoQuic,
}
impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Self::Address => t!("sync-dns-address-invalid"),
            Self::NotHttps => t!("sync-dns-address-not-https"),
            Self::NotTls => t!("sync-dns-address-not-tls"),
            Self::TlsAddress => t!("sync-dns-tls-address-invalid"),
            Self::NotQuic => t!("sync-dns-address-not-quic"),
            Self::QuicAddress => t!("sync-dns-quic-address-invalid"),
            Self::QuicPort => t!("sync-dns-quic-port-refused"),
            Self::NoQuic => t!("sync-dns-service-without-quic"),
        }
    }
}

/// The choice in effect, and the resolver built for it once asked.
struct Active {
    json: String,
    choice: Choice,
    resolver: OnceLock<Option<TokioResolver>>,
    /// What the network's own resolver offers, for `Doh::Network`.
    network: Arc<ddr::Keeper>,
}
impl Active {
    fn new(json: &str) -> Arc<Self> {
        Arc::new(Self {
            json: json.to_owned(),
            choice: Choice::parse(json),
            resolver: OnceLock::new(),
            network: Arc::default(),
        })
    }
}

static ACTIVE: RwLock<Option<Arc<Active>>> = RwLock::new(None);
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn current() -> Option<Arc<Active>> {
    ACTIVE.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The choice in effect.
#[cfg(test)]
pub(crate) fn choice() -> Choice {
    current().map(|a| a.choice.clone()).unwrap_or_default()
}

/// Whether a service was chosen that the system's resolver never stands in
/// for.
fn strict() -> bool {
    current().is_some_and(|a| a.choice.is_on() && !a.choice.service.gives_way())
}

/// Changes each time the choice does, or what the network's resolver
/// offers, for resolvers built from `config` to be built again.
pub(crate) fn generation() -> u64 {
    if let Some(active) = current().filter(|a| a.choice.service.gives_way()) {
        active.network.kept();
    }
    GENERATION.load(Ordering::Acquire)
}

/// How the network's own resolver is asked now; `None` where it isn't the
/// choice, or hasn't been looked into yet.
pub fn network_now() -> Option<Now> {
    current()
        .filter(|a| a.choice.service.gives_way())?
        .network
        .now()
}

/// `network_now`, looked into first. Blocks.
pub fn check_network() {
    if let Some(active) = current().filter(|a| a.choice.service.gives_way()) {
        active.network.standing();
    }
}

/// Takes the saved choice for this process's lookups, if it changed
/// (another process's Settings may have changed it): with the proxy's
/// settings, from `proxy::load`, once those are in effect.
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
    let active = Active::new(json);
    *slot = Some(active.clone());
    drop(slot);
    // With Tor nothing is looked up here, so there's nothing to get ready.
    if crate::sync::proxy::local_dns_allowed() {
        get_ready(active);
    }
}

/// Looks into what the network's own resolver offers, where that's the
/// choice, so that the first lookup needn't wait for all of it.
fn get_ready(active: Arc<Active>) {
    if active.choice.service.gives_way()
        && let Some(runtime) = crate::sync::shared_runtime()
    {
        runtime.spawn_blocking(move || active.network.standing());
    }
}

/// Saves `choice` and uses it from now on. Servers left alone for not
/// answering over QUIC are tried again: someone may have just fixed that.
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
    hickory_resolver::net::quic::forget_servers();
    apply(&json);
    Ok(())
}

/// The name servers for `choice`, over its protocol; none for `Off` and
/// `Network`, which name none. A custom service's name is looked up with
/// the system's resolver here.
fn servers(choice: &Choice) -> io::Result<Vec<NameServerConfig>> {
    let refused = |p: Problem| io::Error::new(io::ErrorKind::InvalidInput, p.message());
    choice.check().map_err(refused)?;
    let group = |g: &ServerGroup<'_>| match choice.over {
        Over::Https => g.https().collect::<Vec<_>>(),
        Over::Tls => g.tls().collect(),
        Over::Quic => g.quic().collect(),
    };
    Ok(match &choice.service {
        Doh::Off | Doh::Network => Vec::new(),
        Doh::Cloudflare => group(&CLOUDFLARE),
        Doh::Google => group(&GOOGLE),
        Doh::Quad9 => group(&QUAD9),
        Doh::Custom { url } => {
            let endpoint = Doh::custom_endpoint(url, choice.over).map_err(refused)?;
            let ips: Vec<IpAddr> = match endpoint.host.parse::<IpAddr>() {
                Ok(ip) => vec![ip],
                Err(_) => (endpoint.host.as_str(), endpoint.port)
                    .to_socket_addrs()?
                    .map(|a| a.ip())
                    .take(MAX_SERVERS)
                    .collect(),
            };
            let name: Arc<str> = Arc::from(endpoint.host.as_str());
            let connection = choice.over.connection(&name, &endpoint.path, endpoint.port);
            ips.into_iter()
                .map(|ip| NameServerConfig::new(ip, true, vec![connection.clone()]))
                .collect()
        }
    })
}

/// What a resolver is built from: the system's configuration, or the
/// chosen service's (with the system's options: hosts file, attempts).
/// None when neither can be had. May ask the network's resolver what it
/// offers first; blocks.
pub(crate) fn config() -> Option<(ResolverConfig, ResolverOpts)> {
    match current() {
        Some(active) => config_of(&active),
        None => config_for(&Choice::default()),
    }
}

fn config_of(active: &Active) -> Option<(ResolverConfig, ResolverOpts)> {
    if active.choice.service.gives_way() {
        return active.network.standing().config();
    }
    config_for(&active.choice)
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

/// A resolver for `config`. Call on a runtime, or having entered one.
pub(crate) fn build(config: ResolverConfig, options: ResolverOpts) -> Option<TokioResolver> {
    let mut builder = TokioResolver::builder_with_config(config, TokioRuntimeProvider::default());
    #[cfg(test)]
    {
        builder = builder.with_tls_config(testing::trusting());
    }
    *builder.options_mut() = options;
    builder.build().ok()
}

/// `build`, with the time and tries `lookup` allows, on the shared runtime.
fn build_shared((config, mut options): (ResolverConfig, ResolverOpts)) -> Option<TokioResolver> {
    let _entered = crate::sync::shared_runtime()?.enter();
    options.timeout = QUERY_TIMEOUT;
    options.attempts = 2;
    options.ip_strategy = LookupIpStrategy::Ipv4AndIpv6;
    build(config, options)
}

/// The resolver `lookup` uses while a service is chosen, built once per
/// choice on the shared runtime. For the network's own, the system's
/// configuration where it isn't encrypted.
fn resolver(active: &Active) -> Option<TokioResolver> {
    if active.choice.service.gives_way() {
        return active.network.standing().resolver();
    }
    active
        .resolver
        .get_or_init(|| build_shared(config_for(&active.choice)?))
        .clone()
}

/// The resolver for records beyond addresses (HTTPS records, `svcb`),
/// whatever the choice: the system's configuration when it's off.
fn record_resolver() -> Option<TokioResolver> {
    static OFF: OnceLock<Arc<Active>> = OnceLock::new();
    let active = current().unwrap_or_else(|| OFF.get_or_init(|| Active::new("")).clone());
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

/// Whether `host` is in the zone resolvers describe themselves under, which
/// has no addresses to ask for (RFC 9462 §4).
fn describes_resolvers(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == ddr::ZONE || host.ends_with(&format!(".{}", ddr::ZONE))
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
    lookup_as(current().as_deref(), host, port)
}

fn lookup_as(active: Option<&Active>, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    if describes_resolvers(host) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            t!("sync-dns-not-found"),
        ));
    }
    let system = || Ok((host, port).to_socket_addrs()?.collect());
    let Some(active) = active.filter(|a| a.choice.is_on() && !stays_local(host)) else {
        return system();
    };
    if !active.choice.service.gives_way() {
        return ask(resolver(active), host, port).map_err(|(_, e)| e);
    }
    let standing = active.network.standing();
    if !standing.encrypted() {
        return system();
    }
    match ask(standing.resolver(), host, port) {
        Err((Unanswered::NoReply, _)) => {
            active.network.failed(&standing);
            let standing = active.network.standing();
            if standing.encrypted() {
                ask(standing.resolver(), host, port).map_err(|(_, e)| e)
            } else {
                system()
            }
        }
        answered => answered.map_err(|(_, e)| e),
    }
}

/// How an encrypted lookup failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unanswered {
    /// The resolver said so.
    Answer,
    /// The resolver couldn't be reached, or not in time.
    NoReply,
}

/// `host`'s addresses from `resolver`. Blocks.
fn ask(
    resolver: Option<TokioResolver>,
    host: &str,
    port: u16,
) -> Result<Vec<SocketAddr>, (Unanswered, io::Error)> {
    let unavailable = || {
        (
            Unanswered::NoReply,
            io::Error::other(t!("sync-dns-encrypted-unavailable")),
        )
    };
    let resolver = resolver.ok_or_else(unavailable)?;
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
        .map_err(|_| {
            (
                Unanswered::NoReply,
                io::Error::new(io::ErrorKind::TimedOut, t!("sync-dns-encrypted-timed-out")),
            )
        })?
        .map_err(|e| {
            let how = match &e {
                NetError::Dns(_) => Unanswered::Answer,
                _ => Unanswered::NoReply,
            };
            (how, io::Error::new(io::ErrorKind::NotFound, e.to_string()))
        })?;
    let addrs: Vec<SocketAddr> = found.iter().map(|ip| SocketAddr::new(ip, port)).collect();
    if addrs.is_empty() {
        return Err((
            Unanswered::Answer,
            io::Error::new(io::ErrorKind::NotFound, t!("sync-dns-not-found")),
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
/// look past a hosts file entry that has only the other. So is the
/// network's own resolver, which the system may have to stand in for.
pub(crate) fn lookup_each(host: &str, port: u16, answer: impl Fn(Answer) + Clone + Send + 'static) {
    let encrypted = current().filter(|a| {
        a.choice.is_on()
            && !a.choice.service.gives_way()
            && !stays_local(host)
            && !describes_resolvers(host)
            && bare(host).parse::<IpAddr>().is_err()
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

#[path = "dns_ddr.rs"]
mod ddr;
pub use ddr::Now;
#[path = "dns_ede.rs"]
pub(crate) mod ede;
#[path = "dns_gateway.rs"]
mod gateway;
#[path = "dns_svcb.rs"]
pub(crate) mod svcb;

#[cfg(test)]
#[path = "dns_ddr_tests.rs"]
mod ddr_tests;
#[cfg(test)]
#[path = "dns_quic_tests.rs"]
mod quic_tests;
#[cfg(test)]
#[path = "dns_testing.rs"]
mod testing;
#[cfg(test)]
#[path = "dns_tests.rs"]
mod tests;
