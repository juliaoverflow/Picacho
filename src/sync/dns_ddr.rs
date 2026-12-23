//! Discovery of Designated Resolvers (RFC 9462): the network's own
//! resolver, asked encrypted where it says how and proves it's the same one
//! (`Doh::Network`).
//!
//! Each of the system's resolvers is asked in the clear for the SVCB
//! records of `_dns.resolver.arpa` (§4), which name the encrypted servers
//! to use in its place (RFC 9461: `alpn`, `port`, `dohpath`, address
//! hints). Anyone on the way can write that answer, so a server counts only
//! once it has answered over a connection whose certificate chains to a
//! trusted root and has the asked resolver's own IP address among its
//! subjectAltNames (§4.2, Verified Discovery). That address is the name
//! every later connection is checked against too, and DNS over HTTPS's URI
//! host (§6.3); TLS sends no SNI for an address.
//!
//! Opportunistic Discovery (§4.3), which takes any certificate where both
//! addresses are the same private one, isn't done: it would have Picacho
//! call encrypted what anyone on the network could have answered. No public
//! authority certifies a private address, so a home router's resolver never
//! passes, and neither does a resolver on this computer. systemd-resolved's
//! is looked past, to the servers it asks itself.
//!
//! A designation stands only for the resolver that made it (§4.1), and
//! which one the system would ask about a name isn't known here (a VPN's
//! has the VPN's names), so all of them must have one. Otherwise, and once
//! none answers any more, the system's resolver is used as before: this
//! hides lookups from others on the network's path, and is no protection
//! from someone who can block the encrypted ones (§7).
//!
//! What's found is kept until the records expire, and looked for again when
//! the system's resolvers, this computer's address or the network's router
//! change (§4.1.1).
//!
//! The first lookup on a network waits for all this, so the servers a
//! resolver names are tried at once and the most preferred taken of those
//! that proved themselves, and `dns::load` has it start before any lookup.
use super::{
    GENERATION, Over, build, build_shared, gateway,
    svcb::{KNOWN, MAX_ALIASES, hints, name_text, says_none},
};
use futures::{StreamExt as _, stream::FuturesUnordered};
use hickory_resolver::{
    TokioResolver,
    config::{NameServerConfig, ResolveHosts, ResolverConfig, ResolverOpts},
    net::{DnsError, NetError},
    proto::{
        op::ResponseCode,
        rr::{
            Name, RData, RecordType,
            rdata::svcb::{SVCB, SvcParamValue},
        },
    },
};
use std::{
    net::{IpAddr, SocketAddr, UdpSocket},
    sync::{Arc, Mutex, MutexGuard, OnceLock, atomic::Ordering},
    time::Duration,
};
use tokio::time::{timeout, timeout_at};
use web_time::Instant;

/// The zone a resolver describes itself under (§8.1). Asked only of the
/// system's resolvers, and never for addresses.
pub(super) const ZONE: &str = "resolver.arpa";
/// RFC 9461 §5: the URI template of DNS over HTTPS.
const DOHPATH: u16 = 7;

/// The most resolvers of the system's asked; with more, none is.
const MAX_RESOLVERS: usize = 8;
/// The most records read of one answer.
const MAX_RECORDS: usize = 16;
/// The most encrypted servers of one resolver tried.
const MAX_OFFERS: usize = 6;
/// The most addresses of one encrypted server used, of each family.
const MAX_ADDRESSES: usize = 2;
/// The longest `dohpath` taken.
const MAX_PATH: usize = 512;

/// How long a resolver's records are waited for, aliases included.
const OFFERS_TIMEOUT: Duration = Duration::from_secs(2);
/// How long the encrypted servers are waited for, all at once: until each
/// has proved whose it is or failed to.
const VERIFY_TIMEOUT: Duration = Duration::from_millis(2500);
/// How much of that looking up a server's addresses may take, before the
/// ones hinted at are used.
const ADDRESSES_TIMEOUT: Duration = Duration::from_secs(1);
/// How much longer servers preferred to one that proved itself are waited
/// for.
const PREFERRED_FOR: Duration = Duration::from_millis(500);

/// The shortest and longest what was found is kept, whatever the records'
/// TTL.
const MIN_KEPT: Duration = Duration::from_secs(60);
const MAX_KEPT: Duration = Duration::from_secs(24 * 3600);
/// The longest a designation that didn't verify is left at that (§4.2 lets
/// a client cut a long TTL short, against passing interference).
const MAX_REFUSED: Duration = Duration::from_secs(3600);
/// How long a resolver that offers nothing is left at that, or one whose
/// servers didn't answer in time: that's no failed check.
const NOTHING_FOR: Duration = Duration::from_secs(600);
/// The same for one that didn't answer.
const SILENT_FOR: Duration = Duration::from_secs(60);
/// How often the system's resolvers are read again, at most.
const LOOK_EVERY: Duration = Duration::from_secs(5);

/// Ports above 1023 whose services could take a TLS handshake for a command
/// (RFC 9461 §4.2, from Fetch's "bad ports"). Below, only DNS's own are
/// followed.
const BAD_PORTS: [u16; 20] = [
    1719, 1720, 1723, 2049, 3659, 4045, 4190, 5060, 5061, 6000, 6566, 6665, 6666, 6667, 6668, 6669,
    6679, 6697, 10080, 65535,
];

/// How the network's resolver is asked now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Now {
    /// Encrypted, by the server `resolver` (the system's) designated.
    Encrypted { resolver: IpAddr, over: Over },
    /// It offers nothing Picacho can use, or didn't say.
    NotOffered,
    /// It offers encryption, but no server proved to be its own.
    Unverified,
    /// A resolver on this computer answers, and what it does isn't known.
    Local,
}

/// The system's resolvers, and where this computer is.
#[derive(Clone, Default)]
pub(super) struct Network {
    pub(super) resolvers: Vec<NameServerConfig>,
    /// A resolver on this computer answers.
    pub(super) local: bool,
    /// This computer's addresses toward the resolvers.
    pub(super) from: Vec<IpAddr>,
    /// Its router (`gateway`), where that's known.
    pub(super) router: Option<String>,
    pub(super) system: Option<(ResolverConfig, ResolverOpts)>,
}

impl Network {
    fn look() -> Self {
        let system = hickory_resolver::system_conf::read_system_conf().ok();
        let listed = system
            .as_ref()
            .map(|(config, _)| config.name_servers.clone())
            .unwrap_or_default();
        let (resolvers, local) = asked(listed, uplinks);
        let mut from: Vec<IpAddr> = resolvers.iter().filter_map(|r| toward(r.ip)).collect();
        from.dedup();
        Self {
            resolvers,
            local,
            from,
            router: gateway::hardware_address(),
            system,
        }
    }

    fn is(&self, other: &Self) -> bool {
        let ips = |n: &Self| n.resolvers.iter().map(|r| r.ip).collect::<Vec<_>>();
        // The kernel forgets a router it hasn't heard from in a while.
        let routers = self.router.as_ref().zip(other.router.as_ref());
        self.local == other.local
            && self.from == other.from
            && ips(self) == ips(other)
            && routers.is_none_or(|(one, two)| one == two)
    }
}

/// The resolvers to ask in place of `listed`, and whether one on this
/// computer stands in the way: only systemd-resolved says who it asks.
pub(super) fn asked(
    listed: Vec<NameServerConfig>,
    uplinks: impl Fn() -> Vec<NameServerConfig>,
) -> (Vec<NameServerConfig>, bool) {
    const STUBS: [IpAddr; 2] = [
        IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 53)),
        IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 54)),
    ];
    let here = |servers: &[NameServerConfig]| servers.iter().any(|s| s.ip.is_loopback());
    if !here(&listed) {
        return (listed, false);
    }
    if listed.iter().all(|s| STUBS.contains(&s.ip)) {
        let uplinks = uplinks();
        if !uplinks.is_empty() && !here(&uplinks) {
            return (uplinks, false);
        }
    }
    (Vec::new(), true)
}

/// The servers systemd-resolved asks, from the file it lists them in for
/// other programs (systemd-resolved.service(8), "/etc/resolv.conf").
#[cfg(target_os = "linux")]
fn uplinks() -> Vec<NameServerConfig> {
    use std::io::Read as _;
    /// The most of the file read.
    const MAX_FILE: u64 = 64 * 1024;
    let mut text = Vec::new();
    crate::sys::fs::File::open("/run/systemd/resolve/resolv.conf")
        .and_then(|file| file.take(MAX_FILE).read_to_end(&mut text))
        .ok()
        .and_then(|_| hickory_resolver::system_conf::parse_resolv_conf(&text).ok())
        .map(|(config, _)| config.name_servers)
        .unwrap_or_default()
}
#[cfg(not(target_os = "linux"))]
fn uplinks() -> Vec<NameServerConfig> {
    Vec::new()
}

/// This computer's address toward `ip`. Sends nothing: connecting a UDP
/// socket only picks the way.
fn toward(ip: IpAddr) -> Option<IpAddr> {
    let any: SocketAddr = match ip {
        IpAddr::V4(_) => (std::net::Ipv4Addr::UNSPECIFIED, 0).into(),
        IpAddr::V6(_) => (std::net::Ipv6Addr::UNSPECIFIED, 0).into(),
    };
    let socket = UdpSocket::bind(any).ok()?;
    socket.connect((ip, 53)).ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// An encrypted server a resolver designates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Offer {
    pub(super) over: Over,
    pub(super) target: String,
    pub(super) port: u16,
    /// DNS over HTTPS's, as POST has it.
    pub(super) path: String,
    pub(super) hints: Vec<IpAddr>,
}

/// What a name's SVCB records say.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Records {
    /// AliasMode (RFC 9460 §2.4.2): another name's records.
    Alias(String),
    /// ServiceMode: the servers Picacho can use, in order.
    Offers(Vec<Offer>),
}

/// Reads the records, each with the name it's for.
pub(super) fn read(records: &[(String, SVCB)]) -> Records {
    if let Some((_, alias)) = records.iter().find(|(_, r)| r.svc_priority == 0) {
        return if alias.target_name.is_root() {
            Records::Offers(Vec::new())
        } else {
            Records::Alias(name_text(&alias.target_name))
        };
    }
    let mut services: Vec<&(String, SVCB)> = records.iter().take(MAX_RECORDS).collect();
    services.sort_by_key(|(_, r)| r.svc_priority);
    let mut offers: Vec<Offer> = services
        .into_iter()
        .flat_map(|(owner, record)| offered(owner, record))
        .collect();
    offers.truncate(MAX_OFFERS);
    Records::Offers(offers)
}

/// The servers one record offers, by protocol. RFC 9461 §4.1: without
/// `alpn` there's none. HTTP/3 isn't spoken here.
fn offered(owner: &str, record: &SVCB) -> Vec<Offer> {
    let target = if record.target_name.is_root() {
        owner.to_owned()
    } else {
        name_text(&record.target_name)
    };
    // §4: such a record names no server, and has no addresses to ask for.
    if super::describes_resolvers(&target) || !understood(record) {
        return Vec::new();
    }
    let mut protocols: Vec<&str> = Vec::new();
    let mut port = None;
    let mut path = None;
    for (key, value) in &record.svc_params {
        match value {
            SvcParamValue::Alpn(ids) => protocols.extend(ids.0.iter().map(String::as_str)),
            SvcParamValue::Port(p) => port = Some(*p),
            SvcParamValue::Unknown(template) if u16::from(*key) == DOHPATH => {
                path = post_path(&template.0);
            }
            _ => {}
        }
    }
    [(Over::Https, "h2"), (Over::Tls, "dot"), (Over::Quic, "doq")]
        .into_iter()
        .filter(|(_, id)| protocols.contains(id))
        .filter_map(|(over, _)| {
            let path = match over {
                Over::Https => path.clone()?,
                _ => String::new(),
            };
            let port = port.unwrap_or(match over {
                Over::Https => 443,
                _ => super::TLS_PORT,
            });
            may_connect(port).then(|| Offer {
                over,
                target: target.clone(),
                port,
                path,
                hints: hints(record),
            })
        })
        .collect()
}

/// Whether every key the record makes mandatory is there and known (RFC
/// 9460 §8). Encrypted ClientHello isn't: hickory can't use it.
fn understood(record: &SVCB) -> bool {
    record.svc_params.iter().all(|(_, value)| match value {
        SvcParamValue::Mandatory(keys) => keys.0.iter().all(|key| {
            let known = KNOWN.contains(key) || u16::from(*key) == DOHPATH;
            known && record.svc_params.iter().any(|(k, _)| k == key)
        }),
        _ => true,
    })
}

fn may_connect(port: u16) -> bool {
    match port {
        443 | super::TLS_PORT => true,
        _ => port > 1023 && !BAD_PORTS.contains(&port),
    }
}

/// A `dohpath` template (RFC 9461 §5) as POST has it: expanded with no
/// variable set (RFC 8484 §4.1), which leaves nothing of its expressions
/// (RFC 6570 §3.2.1). One must be for `dns`.
pub(super) fn post_path(template: &[u8]) -> Option<String> {
    let template = std::str::from_utf8(template).ok()?;
    if template.len() > MAX_PATH || !template.starts_with('/') {
        return None;
    }
    let mut path = String::new();
    let mut takes_dns = false;
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        let (expression, after) = after.split_once('}')?;
        path.push_str(before);
        takes_dns |= expression
            .trim_start_matches(['+', '#', '.', '/', ';', '?', '&'])
            .split(',')
            .any(|variable| variable.split([':', '*']).next() == Some("dns"));
        rest = after;
    }
    path.push_str(rest);
    let plain = path
        .chars()
        .all(|c| c.is_ascii_graphic() && !matches!(c, '{' | '}' | '#' | '"' | '<' | '>' | '\\'));
    (takes_dns && plain).then_some(path)
}

/// What a resolver answered of its designations.
struct Answer {
    offers: Vec<Offer>,
    /// Addresses that came along (§4), by name.
    addresses: Vec<(String, IpAddr)>,
    ttl: Duration,
}

/// Asks through `plain` what it designates. An error says for how long not
/// to ask again.
async fn designations(plain: &TokioResolver) -> Result<Answer, Duration> {
    let mut name = format!("_dns.{ZONE}");
    let mut ttl = MAX_KEPT;
    for _ in 0..=MAX_ALIASES {
        let found = match plain.lookup(format!("{name}."), RecordType::SVCB).await {
            Ok(found) => found,
            Err(e) if says_none(&e) => return Err(NOTHING_FOR),
            Err(_) => return Err(SILENT_FOR),
        };
        let mut records = Vec::new();
        for record in found.answers() {
            if let RData::SVCB(svcb) = &record.data {
                ttl = ttl.min(Duration::from_secs(record.ttl.into()));
                records.push((name_text(&record.name), svcb.clone()));
            }
        }
        // RFC 9460 §2.4.1: those of one priority in any order.
        rand::seq::SliceRandom::shuffle(&mut records[..], &mut rand::rng());
        match read(&records) {
            Records::Alias(next) if next != name => name = next,
            Records::Alias(_) => break,
            Records::Offers(offers) => {
                return Ok(Answer {
                    offers,
                    addresses: found
                        .additionals()
                        .iter()
                        .filter_map(|r| Some((name_text(&r.name), r.data.ip_addr()?)))
                        .collect(),
                    ttl,
                });
            }
        }
    }
    Err(NOTHING_FOR)
}

/// Where `offer`'s server is: at the addresses that came with it, else
/// those `plain` gives its name, else the ones hinted at.
async fn addresses(
    plain: &TokioResolver,
    offer: &Offer,
    known: &[(String, IpAddr)],
    designating: IpAddr,
) -> Vec<IpAddr> {
    let mut found: Vec<IpAddr> = known
        .iter()
        .filter(|(name, _)| *name == offer.target)
        .map(|(_, ip)| *ip)
        .collect();
    if found.is_empty() {
        let name = format!("{}.", offer.target);
        let both = futures::future::join(
            timeout(ADDRESSES_TIMEOUT, plain.ipv4_lookup(name.as_str())),
            timeout(ADDRESSES_TIMEOUT, plain.ipv6_lookup(name.as_str())),
        );
        let (v4, v6) = both.await;
        for lookup in [v4, v6].into_iter().flatten().flatten() {
            found.extend(lookup.answers().iter().filter_map(|r| r.data.ip_addr()));
        }
    }
    if found.is_empty() {
        found.clone_from(&offer.hints);
    }
    // Nobody else's resolver is on this computer.
    found.retain(|ip| {
        !ip.is_unspecified()
            && !ip.is_multicast()
            && (!ip.is_loopback() || designating.is_loopback())
    });
    let (v4, v6): (Vec<IpAddr>, Vec<IpAddr>) = found.into_iter().partition(IpAddr::is_ipv4);
    v4.into_iter()
        .take(MAX_ADDRESSES)
        .chain(v6.into_iter().take(MAX_ADDRESSES))
        .collect()
}

/// How a designated server took being asked to prove whose it is.
pub(super) enum Proof<T> {
    Given(T),
    Refused,
    /// It didn't answer in time.
    Awaited,
}

/// Has one of `servers` answer over a connection that proves it's the
/// resolver's own (§4.2): hickory checks the certificate against the
/// address given as its name. The question is one any resolver can answer
/// and that tells nothing.
async fn answers(servers: Vec<NameServerConfig>) -> Proof<Vec<NameServerConfig>> {
    let mut options = unshared();
    options.timeout = VERIFY_TIMEOUT;
    options.attempts = 0;
    let Some(resolver) = build(ResolverConfig::from_name_servers(servers.clone()), options) else {
        return Proof::Refused;
    };
    match resolver.lookup(Name::root(), RecordType::NS).await {
        Ok(_) => Proof::Given(servers),
        Err(NetError::Dns(DnsError::NoRecordsFound(none)))
            if none.response_code == ResponseCode::NoError =>
        {
            Proof::Given(servers)
        }
        Err(NetError::Timeout) => Proof::Awaited,
        Err(NetError::Io(e)) if e.kind() == std::io::ErrorKind::TimedOut => Proof::Awaited,
        Err(_) => Proof::Refused,
    }
}

/// The most preferred of `asked` to give proof, asked all at once, the
/// preferred first. Without any, whether it's because of the time.
pub(super) async fn preferred<T>(
    asked: impl IntoIterator<Item = impl Future<Output = Proof<T>>>,
) -> Result<T, bool> {
    let end = tokio::time::Instant::now() + VERIFY_TIMEOUT;
    let mut answers: FuturesUnordered<_> = asked
        .into_iter()
        .enumerate()
        .map(|(rank, proof)| async move { (rank, proof.await) })
        .collect();
    let mut waited: Vec<usize> = (0..answers.len()).collect();
    let mut late = false;
    let mut found: Option<(usize, T)> = None;
    let mut until = end;
    while !waited.is_empty() {
        let Ok(Some((rank, proof))) = timeout_at(until, answers.next()).await else {
            late = true;
            break;
        };
        // One less preferred than what's found.
        if !waited.contains(&rank) {
            continue;
        }
        waited.retain(|other| *other != rank);
        match proof {
            Proof::Given(given) => {
                waited.retain(|other| *other < rank);
                found = Some((rank, given));
                until = until.min(tokio::time::Instant::now() + PREFERRED_FOR);
            }
            Proof::Refused => {}
            Proof::Awaited => late = true,
        }
    }
    found.map(|(_, given)| given).ok_or(late)
}

/// Options for questions to one resolver, nothing of this computer mixed
/// in.
fn unshared() -> ResolverOpts {
    let mut options = ResolverOpts::default();
    options.timeout = OFFERS_TIMEOUT / 2;
    options.attempts = 1;
    options.cache_size = 0;
    options.use_hosts_file = ResolveHosts::Never;
    options
}

/// The encrypted servers one of the system's resolvers designated.
struct Designated {
    servers: Vec<NameServerConfig>,
    now: Now,
}

/// Verified Discovery (§4.2) with one of the system's resolvers, and how
/// long the outcome is good for.
async fn designated(resolver: NameServerConfig) -> (Result<Designated, Now>, Duration) {
    let ip = resolver.ip;
    let config = ResolverConfig::from_name_servers(vec![resolver]);
    let Some(plain) = build(config, unshared()) else {
        return (Err(Now::NotOffered), SILENT_FOR);
    };
    let answer = match timeout(OFFERS_TIMEOUT, designations(&plain)).await {
        Ok(Ok(answer)) => answer,
        Ok(Err(again)) => return (Err(Now::NotOffered), again),
        Err(_) => return (Err(Now::NotOffered), SILENT_FOR),
    };
    let refused_for = answer.ttl.clamp(MIN_KEPT, MAX_REFUSED);
    if answer.offers.is_empty() {
        return (Err(Now::NotOffered), refused_for);
    }
    let name: Arc<str> = Arc::from(ip.to_string());
    let (plain, answer, name) = (&plain, &answer, &name);
    let asked = answer.offers.iter().map(|offer| async move {
        let connection = offer.over.connection(name, &offer.path, offer.port);
        let servers: Vec<NameServerConfig> = addresses(plain, offer, &answer.addresses, ip)
            .await
            .into_iter()
            .map(|at| NameServerConfig::new(at, true, vec![connection.clone()]))
            .collect();
        if servers.is_empty() {
            return Proof::Refused;
        }
        match answers(servers).await {
            Proof::Given(servers) => Proof::Given(Designated {
                servers,
                now: Now::Encrypted {
                    resolver: ip,
                    over: offer.over,
                },
            }),
            Proof::Refused => Proof::Refused,
            Proof::Awaited => Proof::Awaited,
        }
    });
    match preferred(asked).await {
        Ok(found) => (Ok(found), answer.ttl.clamp(MIN_KEPT, MAX_KEPT)),
        Err(true) => (Err(Now::Unverified), refused_for.min(NOTHING_FOR)),
        Err(false) => (Err(Now::Unverified), refused_for),
    }
}

/// What each of `resolvers` designated, in their order, or as soon as one
/// has nothing, why: then the others' don't count either.
async fn all_designated(
    resolvers: Vec<NameServerConfig>,
) -> Result<Vec<(Designated, Duration)>, (Now, Duration)> {
    futures::future::try_join_all(resolvers.into_iter().map(|resolver| async {
        let (outcome, good_for) = designated(resolver).await;
        outcome
            .map(|found| (found, good_for))
            .map_err(|why| (why, good_for))
    }))
    .await
}

/// What discovery on a network found, until it's looked for again.
pub(super) struct Standing {
    network: Network,
    servers: Vec<NameServerConfig>,
    pub(super) now: Now,
    until: Instant,
    /// Shared with what renews this with the same servers, connections
    /// and all.
    resolver: Arc<OnceLock<Option<TokioResolver>>>,
}

impl Standing {
    /// Blocks.
    fn find(look: &(dyn Fn() -> Network + Send + Sync)) -> Self {
        let mut network = look();
        let (servers, now, lasts) = discover(&network);
        // Known once something was sent through it.
        if network.router.is_none() {
            let after = look();
            if after.is(&network) {
                network.router = after.router;
            }
        }
        Self {
            network,
            servers,
            now,
            until: Instant::now() + lasts,
            resolver: Arc::default(),
        }
    }

    pub(super) fn encrypted(&self) -> bool {
        matches!(self.now, Now::Encrypted { .. })
    }

    /// The designated servers' configuration, or the system's.
    pub(super) fn config(&self) -> Option<(ResolverConfig, ResolverOpts)> {
        if !self.encrypted() {
            return self.network.system.clone();
        }
        let options = self.network.system.as_ref().map(|(_, o)| o.clone());
        Some((
            ResolverConfig::from_name_servers(self.servers.clone()),
            options.unwrap_or_default(),
        ))
    }

    pub(super) fn resolver(&self) -> Option<TokioResolver> {
        self.resolver
            .get_or_init(|| build_shared(self.config()?))
            .clone()
    }

    fn asks_as(&self, other: &Self) -> bool {
        let ways = |s: &Self| {
            s.servers
                .iter()
                .flat_map(|server| {
                    let ip = server.ip;
                    server
                        .connections
                        .iter()
                        .map(move |c| (ip, c.port, c.protocol.clone()))
                })
                .collect::<Vec<_>>()
        };
        self.now == other.now && self.network.is(&other.network) && ways(self) == ways(other)
    }
}

/// The servers all of `network`'s resolvers designated, or none, and for
/// how long. Blocks.
fn discover(network: &Network) -> (Vec<NameServerConfig>, Now, Duration) {
    if network.local {
        return (Vec::new(), Now::Local, NOTHING_FOR);
    }
    if network.resolvers.is_empty() || network.resolvers.len() > MAX_RESOLVERS {
        return (Vec::new(), Now::NotOffered, SILENT_FOR);
    }
    let Some(runtime) = crate::sync::shared_runtime() else {
        return (Vec::new(), Now::NotOffered, SILENT_FOR);
    };
    let asked = network.resolvers.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    runtime.spawn(async move {
        let _ = tx.send(all_designated(asked).await);
    });
    /// For the tasks to be run at all.
    const SLACK: Duration = Duration::from_secs(1);
    let Ok(outcomes) = rx.recv_timeout(OFFERS_TIMEOUT + VERIFY_TIMEOUT + SLACK) else {
        return (Vec::new(), Now::NotOffered, SILENT_FOR);
    };
    let outcomes = match outcomes {
        Ok(outcomes) => outcomes,
        Err((why, good_for)) => return (Vec::new(), why, good_for),
    };
    let mut servers = Vec::new();
    let mut now = None;
    let mut lasts = MAX_KEPT;
    for (found, good_for) in outcomes {
        servers.extend(found.servers);
        now.get_or_insert(found.now);
        lasts = lasts.min(good_for);
    }
    (servers, now.unwrap_or(Now::NotOffered), lasts)
}

#[derive(Default)]
struct State {
    standing: Option<Arc<Standing>>,
    looked: Option<Instant>,
    renewing: bool,
}

/// Keeps what discovery found, and does it again when it's due.
pub(super) struct Keeper {
    look: Box<dyn Fn() -> Network + Send + Sync>,
    state: Mutex<State>,
    /// Held while discovering, so the lookups waiting do it once.
    discovering: Mutex<()>,
}

impl Default for Keeper {
    fn default() -> Self {
        Self::new(Network::look)
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Keeper {
    pub(super) fn new(look: impl Fn() -> Network + Send + Sync + 'static) -> Self {
        Self {
            look: Box::new(look),
            state: Mutex::default(),
            discovering: Mutex::default(),
        }
    }

    pub(super) fn now(&self) -> Option<Now> {
        Some(locked(&self.state).standing.as_ref()?.now.clone())
    }

    /// What's found on this network, discovered now where nothing is kept.
    /// Blocks.
    pub(super) fn standing(self: &Arc<Self>) -> Arc<Standing> {
        if let Some(standing) = self.kept() {
            return standing;
        }
        let _one = locked(&self.discovering);
        if let Some(standing) = self.kept() {
            return standing;
        }
        let standing = Arc::new(Standing::find(&*self.look));
        let mut state = locked(&self.state);
        state.standing = Some(standing.clone());
        state.looked = Some(Instant::now());
        standing
    }

    /// What's found and still good: let go once the network is another one,
    /// and once expired, used only while it's looked for again.
    pub(super) fn kept(self: &Arc<Self>) -> Option<Arc<Standing>> {
        let mut state = locked(&self.state);
        let standing = state.standing.clone()?;
        if state.looked.is_none_or(|at| at.elapsed() >= LOOK_EVERY) {
            state.looked = Some(Instant::now());
            drop(state);
            if !(self.look)().is(&standing.network) {
                self.failed(&standing);
                return None;
            }
            state = locked(&self.state);
        }
        if standing.until <= Instant::now() && !state.renewing {
            state.renewing = true;
            drop(state);
            let keeper = self.clone();
            match crate::sync::shared_runtime() {
                Some(runtime) => drop(runtime.spawn_blocking(move || keeper.renew())),
                None => locked(&self.state).renewing = false,
            }
        }
        Some(standing)
    }

    pub(super) fn renew(&self) {
        let mut found = Standing::find(&*self.look);
        let mut state = locked(&self.state);
        state.renewing = false;
        state.looked = Some(Instant::now());
        // Let go meanwhile: whoever needs one discovers it.
        let Some(before) = state.standing.clone() else {
            return;
        };
        let same = found.asks_as(&before);
        if same {
            found.resolver = before.resolver.clone();
        }
        state.standing = Some(Arc::new(found));
        drop(state);
        if !same {
            GENERATION.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// Lets go of `standing`: its network is gone, or its servers don't
    /// answer.
    pub(super) fn failed(&self, standing: &Arc<Standing>) {
        let mut state = locked(&self.state);
        if state
            .standing
            .as_ref()
            .is_some_and(|kept| Arc::ptr_eq(kept, standing))
        {
            state.standing = None;
            drop(state);
            GENERATION.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// As if the records' time were up.
    #[cfg(test)]
    pub(super) fn expire(&self) {
        let mut state = locked(&self.state);
        if let Some(old) = state.standing.take() {
            state.standing = Some(Arc::new(Standing {
                network: old.network.clone(),
                servers: old.servers.clone(),
                now: old.now.clone(),
                until: Instant::now(),
                resolver: old.resolver.clone(),
            }));
        }
    }

    /// As if `LOOK_EVERY` had passed.
    #[cfg(test)]
    pub(super) fn look_again(&self) {
        locked(&self.state).looked = None;
    }
}
