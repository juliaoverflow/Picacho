//! HTTPS records (RFC 9460) for the web clients' lookups: where a name
//! publishes one, its servers are reached at the addresses the record
//! names (a CDN's, an alias's) before the name's own, which are tried
//! after them (§3's fallback).
//!
//! Where the TLS library has Encrypted ClientHello (RFC 9849), web
//! connections plan their way here before connecting (`ways`, for
//! `trust::ech`), by the address's own port (§9.1) and with each
//! endpoint's `ech` (RFC 9848). Elsewhere, and for plain http, reqwest's
//! resolver asks (`lookup_web`), given only the name: the record at the
//! name itself is used and `ech` isn't known, which §4.1 allows a client
//! to ignore.
//!
//! A record moving the service to another port is passed over, since
//! reqwest connects to the address's own, as is one whose protocols
//! (`alpn`) include neither HTTP/2 nor HTTP/1.1 (§7.1.2), or that makes a
//! key Picacho doesn't know mandatory (§8). Lookups go where the name's
//! addresses' would: the system's resolver, or the encrypted DNS service
//! chosen.
//!
//! Only HTTP has a mapping for these records here: no RFC defines one for
//! IMAP, POP3, SMTP, ManageSieve or LDAP (§2.4.3 has each protocol define
//! its own), so those servers are never asked about.
use super::*;
use hickory_resolver::net::DnsError;
use hickory_resolver::proto::op::ResponseCode;
use hickory_resolver::proto::rr::{
    RData, RecordType,
    rdata::svcb::{SVCB, SvcParamKey, SvcParamValue},
};

/// The most aliases followed (§2.4.2 asks for a limit; 8 is what
/// resolvers allow CNAME chains).
pub(super) const MAX_ALIASES: usize = 8;
/// The most service endpoints reached for, of a name's records.
const MAX_ENDPOINTS: usize = 4;
/// How long the records are waited for: their lookup comes before the
/// connection, so a slow answer is given up on and the name's addresses
/// used.
const RECORD_TIMEOUT: Duration = Duration::from_secs(3);
/// The keys Picacho reads (§7), which a record may make mandatory.
pub(super) const KNOWN: [SvcParamKey; 5] = [
    SvcParamKey::Alpn,
    SvcParamKey::NoDefaultAlpn,
    SvcParamKey::Port,
    SvcParamKey::Ipv4Hint,
    SvcParamKey::Ipv6Hint,
];
/// The port an https address has unless it names another.
const HTTPS_PORT: u16 = 443;

/// A service endpoint Picacho can reach: its name, and the addresses its
/// record hints at (§7.3), used where its own can't be looked up.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Endpoint {
    target: String,
    hints: Vec<IpAddr>,
    /// Its ECHConfigList (RFC 9848 §3).
    ech: Option<Vec<u8>>,
}

/// What a name's HTTPS records say.
#[derive(Debug, PartialEq, Eq)]
enum Found {
    /// AliasMode (§2.4.2): the service is at another name's records.
    Alias(String),
    /// ServiceMode (§2.4.3): its usable endpoints, in order.
    Service(Vec<Endpoint>),
    /// None, none usable, or "service unavailable" (§2.5.1), which is
    /// advisory: the name's own addresses are used.
    Nothing,
}

/// The records' lookup failed in a way someone in between could have caused
/// (§3.1): refusing the connection is then the way not to be downgraded.
#[derive(Debug, PartialEq, Eq)]
struct Unresolved;

pub(super) fn name_text(name: &hickory_resolver::proto::rr::Name) -> String {
    name.to_ascii().trim_end_matches('.').to_ascii_lowercase()
}

/// Reads one name's records, each with the name it's for (`.` in
/// ServiceMode is that name, §2.5.2).
fn read(records: &[(String, SVCB)], port: u16) -> Found {
    // §2.2: one malformed record rules them all out.
    if records.iter().any(|(_, r)| {
        r.svc_priority != 0 && ech(r).is_some_and(|list| !native_tls::ech_well_formed(list))
    }) {
        return Found::Nothing;
    }
    // §2.4.1: an alias means any service records beside it are ignored.
    if let Some((_, alias)) = records.iter().find(|(_, r)| r.svc_priority == 0) {
        return if alias.target_name.is_root() {
            Found::Nothing
        } else {
            Found::Alias(name_text(&alias.target_name))
        };
    }
    let mut services: Vec<&(String, SVCB)> = records.iter().collect();
    services.sort_by_key(|(_, r)| r.svc_priority);
    let endpoints: Vec<Endpoint> = services
        .into_iter()
        .filter(|(_, r)| usable(r, port))
        .map(|(owner, r)| Endpoint {
            target: if r.target_name.is_root() {
                owner.clone()
            } else {
                name_text(&r.target_name)
            },
            hints: hints(r),
            ech: ech(r).map(<[u8]>::to_vec),
        })
        .collect();
    if endpoints.is_empty() {
        Found::Nothing
    } else {
        Found::Service(endpoints)
    }
}

/// The addresses a record hints at (§7.3).
pub(super) fn hints(record: &SVCB) -> Vec<IpAddr> {
    record
        .svc_params
        .iter()
        .flat_map(|(_, value)| match value {
            SvcParamValue::Ipv4Hint(h) => h.0.iter().map(|a| IpAddr::V4(a.0)).collect(),
            SvcParamValue::Ipv6Hint(h) => h.0.iter().map(|a| IpAddr::V6(a.0)).collect(),
            _ => Vec::new(),
        })
        .collect()
}

fn ech(record: &SVCB) -> Option<&[u8]> {
    record.svc_params.iter().find_map(|(_, value)| match value {
        SvcParamValue::EchConfigList(list) => Some(list.0.as_slice()),
        _ => None,
    })
}

/// Whether a service record can be followed for a connection to `port`. One
/// that makes `ech` mandatory can where a configuration can be used (§8).
fn usable(record: &SVCB, port: u16) -> bool {
    let mut alpn: Vec<&str> = Vec::new();
    let mut default_alpn = true;
    for (_, value) in &record.svc_params {
        match value {
            SvcParamValue::Mandatory(keys)
                if keys.0.iter().any(|k| match k {
                    SvcParamKey::EchConfigList => !ech(record).is_some_and(native_tls::ech_usable),
                    k => !KNOWN.contains(k),
                }) =>
            {
                return false;
            }
            SvcParamValue::Port(p) if *p != port => return false,
            SvcParamValue::Alpn(ids) => alpn.extend(ids.0.iter().map(String::as_str)),
            SvcParamValue::NoDefaultAlpn => default_alpn = false,
            _ => {}
        }
    }
    // §7.1.1: HTTPS records' default protocol is HTTP/1.1.
    default_alpn || alpn.iter().any(|id| matches!(*id, "h2" | "http/1.1"))
}

/// `name`'s HTTPS records, with the names they're for.
fn records(resolver: &TokioResolver, name: &str) -> Result<Vec<(String, SVCB)>, Unresolved> {
    let runtime = crate::sync::shared_runtime().ok_or(Unresolved)?;
    let (tx, rx) = std::sync::mpsc::channel();
    let (resolver, asked) = (resolver.clone(), name.to_owned());
    runtime.spawn(async move {
        let _ = tx.send(resolver.lookup(asked.as_str(), RecordType::HTTPS).await);
    });
    let found = match rx.recv_timeout(RECORD_TIMEOUT).map_err(|_| Unresolved)? {
        Ok(found) => found,
        Err(e) if says_none(&e) => return Ok(Vec::new()),
        Err(_) => return Err(Unresolved),
    };
    Ok(found
        .answers()
        .iter()
        .filter_map(|r| match &r.data {
            RData::HTTPS(https) => Some((name_text(&r.name), https.0.clone())),
            _ => None,
        })
        .collect())
}

/// Whether a lookup's error is an answer: that there are no such records,
/// or that the resolver doesn't answer such questions. §3.1 names what
/// isn't one: SERVFAIL, bogus DNSSEC, a lost connection and a timeout.
pub(super) fn says_none(error: &NetError) -> bool {
    match error {
        NetError::Dns(DnsError::NoRecordsFound(none)) => {
            none.response_code != ResponseCode::ServFail
        }
        NetError::Dns(DnsError::ResponseCode(code)) => *code != ResponseCode::ServFail,
        NetError::Dns(DnsError::DnssecBogus) => false,
        NetError::Dns(_) => true,
        _ => false,
    }
}

/// The name asked about `host`'s web server on `port` (§9.1).
fn query_name(host: &str, port: u16) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if port == HTTPS_PORT {
        host
    } else {
        format!("_{port}._https.{host}")
    }
}

/// The service endpoints the HTTPS records of `host`'s web server on `port`
/// lead to, aliases followed; none where it has none Picacho can use.
fn endpoints(
    host: &str,
    port: u16,
    lookup: impl Fn(&str) -> Result<Vec<(String, SVCB)>, Unresolved>,
) -> Result<Vec<Endpoint>, Unresolved> {
    let mut name = query_name(host, port);
    for hop in 0..=MAX_ALIASES {
        match read(&lookup(&name)?, port) {
            Found::Service(endpoints) => return Ok(endpoints),
            // §2.4.2: an alias's target without records of its own is
            // reached at its addresses.
            Found::Nothing if hop > 0 => {
                return Ok(vec![Endpoint {
                    target: name,
                    hints: Vec::new(),
                    ech: None,
                }]);
            }
            Found::Nothing => return Ok(Vec::new()),
            Found::Alias(next) if hop < MAX_ALIASES && next != name => name = next,
            Found::Alias(_) => return Ok(Vec::new()),
        }
    }
    Ok(Vec::new())
}

/// Whether `host` is looked up here at all, and may have such records.
pub(super) fn asked_about(host: &str) -> bool {
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .is_err()
        && !stays_local(host)
        && !describes_resolvers(host)
        && crate::sync::proxy::local_dns_allowed()
}

/// One way to reach a web server: where, and its `ech`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Way {
    /// The endpoint's ECHConfigList, usable or not.
    pub(crate) ech: Option<Vec<u8>>,
    /// Tried in turn, before `origin`.
    endpoints: Vec<Endpoint>,
    /// The server's own name, whose addresses come last; `None` where they
    /// aren't to be used.
    origin: Option<String>,
}

impl Way {
    fn merged(endpoints: Vec<Endpoint>, host: &str) -> Self {
        Self {
            ech: None,
            endpoints,
            origin: Some(host.to_owned()),
        }
    }
    /// The addresses it leads to, each endpoint's own or else its hints;
    /// port 0, for the address's own port to be used. Blocks.
    pub(crate) fn addresses(&self) -> io::Result<Vec<SocketAddr>> {
        let own = self.origin.as_deref().map(|host| lookup(host, 0));
        let origin = self
            .origin
            .as_deref()
            .map(|host| host.trim_end_matches('.').to_ascii_lowercase());
        let mut found: Vec<SocketAddr> = Vec::new();
        for endpoint in &self.endpoints {
            // The name's own addresses come last; its hints only where
            // those can't be looked up.
            let looked_up = match &own {
                Some(own) if origin.as_ref() == Some(&endpoint.target) => {
                    own.as_ref().map(|_| Vec::new()).map_err(|_| ())
                }
                _ => lookup(&endpoint.target, 0).map_err(|_| ()),
            };
            match looked_up {
                Ok(addrs) => found.extend(addrs),
                Err(()) => found.extend(endpoint.hints.iter().map(|ip| SocketAddr::new(*ip, 0))),
            }
        }
        if let Some(Ok(addrs)) = &own {
            found.extend(addrs.iter().copied());
        }
        let mut seen = std::collections::HashSet::new();
        found.retain(|a| seen.insert(*a));
        match own {
            Some(own) if found.is_empty() => own,
            _ if found.is_empty() => Err(io::Error::new(
                io::ErrorKind::NotFound,
                t!("sync-dns-not-found"),
            )),
            _ => Ok(found),
        }
    }
}

/// The ways to reach `host`'s web server on `port`, in the order to try
/// them. Without `ech` in the records, one: their endpoints' addresses, then
/// the name's own (§3's fallback). With it, one an endpoint, and the name's
/// own addresses only where some endpoint has none (RFC 9848 §5.1). Fails
/// where encrypted DNS couldn't answer (§3.1). Blocks.
pub(crate) fn ways(host: &str, port: u16) -> io::Result<Vec<Way>> {
    #[cfg(test)]
    if let Some(ways) = testing::ways(host, port) {
        return Ok(ways);
    }
    if !asked_about(host) {
        return Ok(vec![Way::merged(Vec::new(), host)]);
    }
    let found = record_resolver()
        .ok_or(Unresolved)
        .and_then(|resolver| endpoints(host, port, |name| records(&resolver, name)));
    match found {
        Ok(endpoints) => Ok(in_ways(endpoints, host)),
        Err(Unresolved) if strict() => Err(io::Error::other(t!(
            "sync-dns-service-records-unavailable",
            host = host
        ))),
        Err(Unresolved) => Ok(vec![Way::merged(Vec::new(), host)]),
    }
}

fn in_ways(mut endpoints: Vec<Endpoint>, host: &str) -> Vec<Way> {
    let reliant = endpoints.iter().all(|e| e.ech.is_some());
    let any = endpoints.iter().any(|e| e.ech.is_some());
    endpoints.truncate(MAX_ENDPOINTS);
    if !any {
        return vec![Way::merged(endpoints, host)];
    }
    let mut ways: Vec<Way> = endpoints
        .into_iter()
        .map(|e| Way {
            ech: e.ech.clone(),
            endpoints: vec![e],
            origin: None,
        })
        .collect();
    if !reliant {
        ways.push(Way::merged(Vec::new(), host));
    }
    ways
}

/// `host`'s addresses for a web client whose connection wasn't planned
/// (`ways`): its HTTPS records' endpoints' first (each's own addresses, else
/// its hints), then its own; port 0, for the address's own port to be used.
pub(super) fn lookup_web(host: &str) -> io::Result<Vec<SocketAddr>> {
    if !asked_about(host) {
        return lookup(host, 0);
    }
    let mut endpoints = record_resolver()
        .ok_or(Unresolved)
        .and_then(|resolver| endpoints(host, HTTPS_PORT, |name| records(&resolver, name)))
        .unwrap_or_default();
    endpoints.truncate(MAX_ENDPOINTS);
    Way::merged(endpoints, host).addresses()
}

/// Records for tests' servers, without DNS.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use std::sync::Mutex;

    static WAYS: Mutex<Vec<(String, u16, Vec<Way>)>> = Mutex::new(Vec::new());

    pub(super) fn ways(host: &str, port: u16) -> Option<Vec<Way>> {
        WAYS.lock()
            .unwrap()
            .iter()
            .find(|(h, p, _)| h == host && *p == port)
            .map(|(.., ways)| ways.clone())
    }
    /// `host`'s server on `port` publishes these endpoints: an address each,
    /// and its `ech`. `own` is where the name's own addresses lead.
    pub(crate) fn publish(host: &str, port: u16, endpoints: &[(IpAddr, Option<Vec<u8>>)]) {
        let endpoints = endpoints
            .iter()
            .map(|(ip, ech)| Endpoint {
                target: ip.to_string(),
                hints: Vec::new(),
                ech: ech.clone(),
            })
            .collect();
        let mut kept = WAYS.lock().unwrap();
        kept.retain(|(h, p, _)| !(h == host && *p == port));
        kept.push((host.to_owned(), port, in_ways(endpoints, "127.0.0.1")));
    }
}

#[cfg(test)]
#[path = "dns_svcb_tests.rs"]
mod tests;
