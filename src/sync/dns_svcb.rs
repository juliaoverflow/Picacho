//! HTTPS records (RFC 9460) for the web clients' lookups: where a name
//! publishes one, its servers are reached at the addresses the record
//! names (a CDN's, an alias's) before the name's own, which are tried
//! after them (§3's fallback).
//!
//! reqwest's resolver is given only the name, not the address's scheme or
//! port, so what can be honoured is limited: the record at the name itself
//! is used (§9.1's form for https on 443), a record moving the service to
//! another port is passed over, as is one whose protocols (`alpn`) include
//! neither HTTP/2 nor HTTP/1.1 (§7.1.2), or that makes a key Picacho
//! doesn't know mandatory (§8). Encrypted Client Hello (`ech`) isn't
//! offered, which §4.1 allows a client to ignore. Lookups go where the
//! name's addresses' would: the system's resolver, or the encrypted DNS
//! service chosen.
use super::*;
use hickory_resolver::proto::rr::{
    RData, RecordType,
    rdata::svcb::{SVCB, SvcParamKey, SvcParamValue},
};

/// The most aliases followed (§2.4.2 asks for a limit; 8 is what
/// resolvers allow CNAME chains).
const MAX_ALIASES: usize = 8;
/// The most service endpoints reached for, of a name's records.
const MAX_ENDPOINTS: usize = 4;
/// How long the records are waited for: their lookup comes before the
/// connection, so a slow answer is given up on and the name's addresses
/// used.
const RECORD_TIMEOUT: Duration = Duration::from_secs(3);
/// The keys Picacho reads (§7), which a record may make mandatory.
const KNOWN: [SvcParamKey; 5] = [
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
#[derive(Debug, PartialEq, Eq)]
struct Endpoint {
    target: String,
    hints: Vec<IpAddr>,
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

fn name_text(name: &hickory_resolver::proto::rr::Name) -> String {
    name.to_ascii().trim_end_matches('.').to_ascii_lowercase()
}

/// Reads one name's records, each with the name it's for (`.` in
/// ServiceMode is that name, §2.5.2).
fn read(records: &[(String, SVCB)]) -> Found {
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
        .filter(|(_, r)| usable(r))
        .take(MAX_ENDPOINTS)
        .map(|(owner, r)| Endpoint {
            target: if r.target_name.is_root() {
                owner.clone()
            } else {
                name_text(&r.target_name)
            },
            hints: r
                .svc_params
                .iter()
                .flat_map(|(_, value)| match value {
                    SvcParamValue::Ipv4Hint(h) => h.0.iter().map(|a| IpAddr::V4(a.0)).collect(),
                    SvcParamValue::Ipv6Hint(h) => h.0.iter().map(|a| IpAddr::V6(a.0)).collect(),
                    _ => Vec::new(),
                })
                .collect(),
        })
        .collect();
    if endpoints.is_empty() {
        Found::Nothing
    } else {
        Found::Service(endpoints)
    }
}

/// Whether a service record can be followed with what reqwest is given.
fn usable(record: &SVCB) -> bool {
    let mut alpn: Vec<&str> = Vec::new();
    let mut default_alpn = true;
    for (_, value) in &record.svc_params {
        match value {
            SvcParamValue::Mandatory(keys) if keys.0.iter().any(|k| !KNOWN.contains(k)) => {
                return false;
            }
            SvcParamValue::Port(port) if *port != HTTPS_PORT => return false,
            SvcParamValue::Alpn(ids) => alpn.extend(ids.0.iter().map(String::as_str)),
            SvcParamValue::NoDefaultAlpn => default_alpn = false,
            _ => {}
        }
    }
    // §7.1.1: HTTPS records' default protocol is HTTP/1.1.
    default_alpn || alpn.iter().any(|id| matches!(*id, "h2" | "http/1.1"))
}

/// `name`'s HTTPS records, with the names they're for; none where the
/// lookup fails.
fn records(resolver: &TokioResolver, name: &str) -> Vec<(String, SVCB)> {
    let Some(runtime) = crate::sync::shared_runtime() else {
        return Vec::new();
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let (resolver, asked) = (resolver.clone(), name.to_owned());
    runtime.spawn(async move {
        let _ = tx.send(resolver.lookup(asked.as_str(), RecordType::HTTPS).await);
    });
    let Ok(Ok(found)) = rx.recv_timeout(RECORD_TIMEOUT) else {
        return Vec::new();
    };
    found
        .answers()
        .iter()
        .filter_map(|r| match &r.data {
            RData::HTTPS(https) => Some((name_text(&r.name), https.0.clone())),
            _ => None,
        })
        .collect()
}

/// The service endpoints `host`'s HTTPS records lead to, aliases
/// followed; none where it has none Picacho can use.
fn endpoints(host: &str, lookup: impl Fn(&str) -> Vec<(String, SVCB)>) -> Vec<Endpoint> {
    let mut name = host.trim_end_matches('.').to_ascii_lowercase();
    for hop in 0..=MAX_ALIASES {
        match read(&lookup(&name)) {
            Found::Service(endpoints) => return endpoints,
            // §2.4.2: an alias's target without records of its own is
            // reached at its addresses.
            Found::Nothing if hop > 0 => {
                return vec![Endpoint {
                    target: name,
                    hints: Vec::new(),
                }];
            }
            Found::Nothing => return Vec::new(),
            Found::Alias(next) if hop < MAX_ALIASES && next != name => name = next,
            Found::Alias(_) => return Vec::new(),
        }
    }
    Vec::new()
}

/// `host`'s addresses for a web client: its HTTPS records' endpoints'
/// first (each's own addresses, else its hints), then its own; port 0, for
/// the address's own port to be used.
pub(super) fn lookup_web(host: &str) -> io::Result<Vec<SocketAddr>> {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    if bare.parse::<IpAddr>().is_ok()
        || stays_local(host)
        || !crate::sync::proxy::local_dns_allowed()
    {
        return lookup(host, 0);
    }
    let own = lookup(host, 0);
    let endpoints = record_resolver()
        .map(|resolver| endpoints(host, |name| records(&resolver, name)))
        .unwrap_or_default();
    if endpoints.is_empty() {
        return own;
    }
    let origin = host.trim_end_matches('.').to_ascii_lowercase();
    let mut found: Vec<SocketAddr> = Vec::new();
    for endpoint in endpoints {
        // The name's own addresses come last; its hints only where those
        // can't be looked up.
        let looked_up = if endpoint.target == origin {
            own.as_ref().map(|_| Vec::new()).map_err(|_| ())
        } else {
            lookup(&endpoint.target, 0).map_err(|_| ())
        };
        match looked_up {
            Ok(addrs) => found.extend(addrs),
            Err(_) => found.extend(endpoint.hints.iter().map(|ip| SocketAddr::new(*ip, 0))),
        }
    }
    if let Ok(addrs) = &own {
        found.extend(addrs.iter().copied());
    }
    let mut seen = std::collections::HashSet::new();
    found.retain(|a| seen.insert(*a));
    if found.is_empty() { own } else { Ok(found) }
}

#[cfg(test)]
#[path = "dns_svcb_tests.rs"]
mod tests;
