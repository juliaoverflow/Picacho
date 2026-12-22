//! DNS blocklists (DNSBLs, RFC 5782): whether a few widely used lists name
//! the account's mail servers' addresses or its domain, for Sync
//! Diagnostics' checks. Receivers that use these lists refuse or junk
//! mail from what they name.
//!
//! An address is asked as `<reversed address>.<zone>` (§2.1, §2.4), a
//! domain as `<domain>.<zone>` (§2.2); an A record in 127.0.0.0/8 says it
//! is listed, and the TXT record beside it says why. Before trusting a
//! list's answers, its test entries are asked (§5): one that must be
//! listed, one that must not. Lists that refuse the resolver (Spamhaus
//! answers public resolvers with 127.255.255.x, or not at all) fail that
//! test, and are reported as unusable rather than as clean. Only public
//! addresses are asked about: a private one tells nothing and would leak.
use std::net::{IpAddr, Ipv4Addr};

/// The most addresses asked about.
const MOST_ADDRESSES: usize = 8;
/// The most domains asked about.
const MOST_DOMAINS: usize = 4;
/// The longest a listing's reason is kept.
const MAX_REASON: usize = 300;

/// What a list names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keys {
    /// IPv4 addresses, and IPv6 ones where `v6`.
    Ip {
        v6: bool,
    },
    Domain,
}

/// A blocklist asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct List {
    pub(crate) name: &'static str,
    pub(crate) zone: &'static str,
    pub(crate) keys: Keys,
    /// The domain a domain list must list (§5 says `TEST`; Spamhaus's DBL
    /// lists `dbltest.com` instead).
    test: &'static str,
}

/// The lists asked: free for occasional lookups like these.
pub(crate) const LISTS: &[List] = &[
    List {
        name: "Spamhaus ZEN",
        zone: "zen.spamhaus.org",
        keys: Keys::Ip { v6: true },
        test: "",
    },
    List {
        name: "SpamCop",
        zone: "bl.spamcop.net",
        keys: Keys::Ip { v6: false },
        test: "",
    },
    List {
        name: "PSBL",
        zone: "psbl.surriel.com",
        keys: Keys::Ip { v6: false },
        test: "",
    },
    List {
        name: "Spamhaus DBL",
        zone: "dbl.spamhaus.org",
        keys: Keys::Domain,
        test: "dbltest.com",
    },
];

/// The name asking `zone` about `ip`: its octets (IPv4) or nibbles (IPv6)
/// in reverse.
pub(crate) fn ip_name(ip: IpAddr, zone: &str) -> String {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, c, d] = v4.octets();
            format!("{d}.{c}.{b}.{a}.{zone}")
        }
        IpAddr::V6(v6) => {
            let mut name = String::with_capacity(64 + zone.len());
            for byte in v6.octets().iter().rev() {
                name.push_str(&format!("{:x}.{:x}.", byte & 0xf, byte >> 4));
            }
            name.push_str(zone);
            name
        }
    }
}

/// The name asking `zone` about `domain`.
pub(crate) fn domain_name(domain: &str, zone: &str) -> String {
    format!("{}.{zone}", domain.trim().trim_end_matches('.'))
}

/// What a list's A records say of one name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    NotListed,
    /// Listed, with the codes it answered.
    Listed(Vec<Ipv4Addr>),
    /// Something other than a listing: an error code (Spamhaus's
    /// 127.255.255.x and 127.0.1.255), or an address outside 127.0.0.0/8
    /// (a resolver that answers every name).
    Refused,
}

/// What `found` (the A records for one name) says.
pub(crate) fn answer(found: &[IpAddr]) -> Answer {
    let mut codes = Vec::new();
    for ip in found {
        let IpAddr::V4(v4) = ip else { continue };
        let [a, b, c, d] = v4.octets();
        let error = a != 127 || (b == 255 && c == 255) || (b == 0 && c == 1 && d == 255);
        // 127.0.0.1 is never a listing (§5), and some lists answer it for
        // queries they won't serve.
        if error || *v4 == Ipv4Addr::new(127, 0, 0, 1) {
            return Answer::Refused;
        }
        codes.push(*v4);
    }
    if codes.is_empty() {
        Answer::NotListed
    } else {
        Answer::Listed(codes)
    }
}

/// Whether a list answers its test entries as §5 says it must: the one
/// listed, the other not.
pub(crate) fn works(listed: &Answer, unlisted: &Answer) -> bool {
    matches!(listed, Answer::Listed(_)) && *unlisted == Answer::NotListed
}

/// The test entries of `list`: what must be listed, what mustn't.
fn test_names(list: &List) -> [String; 2] {
    match list.keys {
        Keys::Ip { .. } => [
            ip_name(Ipv4Addr::new(127, 0, 0, 2).into(), list.zone),
            ip_name(Ipv4Addr::new(127, 0, 0, 1).into(), list.zone),
        ],
        Keys::Domain => [
            domain_name(
                if list.test.is_empty() {
                    "test"
                } else {
                    list.test
                },
                list.zone,
            ),
            domain_name("invalid", list.zone),
        ],
    }
}

/// Whether `ip` is a public unicast address: only those are listed.
pub(crate) fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_multicast()
                || a == 0
                || a >= 240
                // Shared address space (RFC 6598), as carriers' NAT uses.
                || (a == 100 && (64..128).contains(&b)))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public(v4.into());
            }
            let first = v6.segments()[0];
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
                || (first == 0x2001 && v6.segments()[1] == 0x0db8))
        }
    }
}

/// What a list was asked about: a server's address, or a domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Subject {
    /// The host that has the address, and the address.
    Address(String, IpAddr),
    Domain(String),
}

impl Subject {
    /// As shown: `host (address)`, or the domain.
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Address(host, ip) if host.is_empty() || *host == ip.to_string() => ip.to_string(),
            Self::Address(host, ip) => format!("{host} ({ip})"),
            Self::Domain(domain) => domain.clone(),
        }
    }
}

/// One list naming one subject.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listing {
    pub(crate) list: &'static str,
    pub(crate) subject: Subject,
    pub(crate) codes: Vec<Ipv4Addr>,
    /// Its TXT record: usually a link saying why, and how to be removed.
    pub(crate) reason: String,
}

/// What the lists say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// What was asked about.
    pub(crate) subjects: Vec<Subject>,
    /// The lists that answered their test entries rightly.
    pub(crate) usable: Vec<&'static str>,
    /// The lists that didn't, whose answers aren't counted.
    pub(crate) unusable: Vec<&'static str>,
    pub(crate) listings: Vec<Listing>,
}

/// The public addresses `hosts` have (a host may be an address itself),
/// each once, at most `MOST_ADDRESSES`.
fn addresses(hosts: &[String]) -> Vec<Subject> {
    let mut names = Vec::new();
    let mut out: Vec<Subject> = Vec::new();
    let push = |out: &mut Vec<Subject>, host: &str, ip: IpAddr| {
        let ip = match ip {
            IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(ip),
            v4 => v4,
        };
        if is_public(ip)
            && out.len() < MOST_ADDRESSES
            && !out
                .iter()
                .any(|s| matches!(s, Subject::Address(_, seen) if *seen == ip))
        {
            out.push(Subject::Address(host.to_owned(), ip));
        }
    };
    for host in hosts {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        if let Ok(ip) = bare.parse::<IpAddr>() {
            push(&mut out, bare, ip);
        } else if !host.is_empty() && !names.contains(&host) {
            names.push(host);
        }
    }
    if names.is_empty() {
        return out;
    }
    for (host, found) in names
        .iter()
        .zip(crate::sync::auth::addresses_many(&names, true))
    {
        for ip in found.unwrap_or_default() {
            push(&mut out, host, ip);
        }
    }
    out
}

/// Asks `LISTS` about the addresses of `hosts` and about `domains`.
/// Blocks for a few DNS round trips. Fails only where DNS can't be used.
pub(crate) fn check(hosts: &[String], domains: &[String]) -> anyhow::Result<Report> {
    let mut subjects = addresses(hosts);
    for domain in domains.iter().take(MOST_DOMAINS) {
        let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
        if !domain.is_empty() && !subjects.contains(&Subject::Domain(domain.clone())) {
            subjects.push(Subject::Domain(domain));
        }
    }
    // Every name at once: each list's test entries, then each subject it
    // takes.
    let mut names = Vec::new();
    let mut asked: Vec<(usize, Option<usize>)> = Vec::new();
    for (l, list) in LISTS.iter().enumerate() {
        for name in test_names(list) {
            names.push(name);
            asked.push((l, None));
        }
        for (s, subject) in subjects.iter().enumerate() {
            let name = match (subject, list.keys) {
                (Subject::Address(_, ip @ IpAddr::V4(_)), Keys::Ip { .. })
                | (Subject::Address(_, ip @ IpAddr::V6(_)), Keys::Ip { v6: true }) => {
                    ip_name(*ip, list.zone)
                }
                (Subject::Domain(d), Keys::Domain) => domain_name(d, list.zone),
                _ => continue,
            };
            names.push(name);
            asked.push((l, Some(s)));
        }
    }
    let found = crate::sync::auth::addresses_many(&names, false);
    if let Some(Err(e)) = found.iter().find(|f| f.is_err())
        && found.iter().all(Result::is_err)
    {
        anyhow::bail!("{e:#}");
    }
    let answers: Vec<Answer> = found
        .iter()
        .map(|f| f.as_deref().map(answer).unwrap_or(Answer::Refused))
        .collect();
    let mut report = Report {
        subjects: subjects.clone(),
        ..Report::default()
    };
    let mut listed = Vec::new();
    for (l, list) in LISTS.iter().enumerate() {
        let of_list: Vec<(Option<usize>, &Answer, &String)> = asked
            .iter()
            .zip(&answers)
            .zip(&names)
            .filter(|(((at, _), _), _)| *at == l)
            .map(|(((_, s), a), n)| (*s, a, n))
            .collect();
        let tests: Vec<&Answer> = of_list
            .iter()
            .filter(|(s, ..)| s.is_none())
            .map(|(_, a, _)| *a)
            .collect();
        if tests.len() == 2 && works(tests[0], tests[1]) {
            report.usable.push(list.name);
        } else {
            report.unusable.push(list.name);
            continue;
        }
        for (s, a, name) in of_list {
            if let (Some(s), Answer::Listed(codes)) = (s, a) {
                listed.push((name.clone(), list.name, subjects[s].clone(), codes.clone()));
            }
        }
    }
    let reasons =
        crate::sync::auth::txt_many(&listed.iter().map(|(n, ..)| n.clone()).collect::<Vec<_>>());
    for ((_, list, subject, codes), reason) in listed.into_iter().zip(reasons) {
        let reason = reason.unwrap_or_default().join(" ");
        report.listings.push(Listing {
            list,
            subject,
            codes,
            reason: crate::sync::health::clip(reason.trim(), MAX_REASON),
        });
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// §2.1 and §2.4's examples.
    #[test]
    fn addresses_are_asked_in_reverse() {
        assert_eq!(
            ip_name("192.0.2.99".parse().unwrap(), "bad.example.com"),
            "99.2.0.192.bad.example.com"
        );
        assert_eq!(
            ip_name(
                "2001:db8:1:2:3:4:567:89ab".parse().unwrap(),
                "ugly.example.com"
            ),
            "b.a.9.8.7.6.5.0.4.0.0.0.3.0.0.0.2.0.0.0.1.0.0.0.8.b.d.0.1.0.0.2.ugly.example.com"
        );
        assert_eq!(
            domain_name("Example.net.", "dbl.example.org"),
            "Example.net.dbl.example.org"
        );
    }

    #[test]
    fn only_loopback_codes_are_listings() {
        let ips =
            |list: &[&str]| -> Vec<IpAddr> { list.iter().map(|i| i.parse().unwrap()).collect() };
        assert_eq!(answer(&[]), Answer::NotListed);
        assert_eq!(
            answer(&ips(&["127.0.0.2", "127.0.0.10"])),
            Answer::Listed(vec![
                Ipv4Addr::new(127, 0, 0, 2),
                Ipv4Addr::new(127, 0, 0, 10)
            ])
        );
        // DBL's listings.
        assert!(matches!(answer(&ips(&["127.0.1.2"])), Answer::Listed(_)));
        // Spamhaus's errors: a public resolver, or an address asked of DBL.
        assert_eq!(answer(&ips(&["127.255.255.254"])), Answer::Refused);
        assert_eq!(answer(&ips(&["127.0.1.255"])), Answer::Refused);
        assert_eq!(answer(&ips(&["127.0.0.1"])), Answer::Refused);
        // A resolver that answers every name.
        assert_eq!(answer(&ips(&["198.51.100.7"])), Answer::Refused);
    }

    /// §5: a list counts only where its test entries answer rightly.
    #[test]
    fn lists_must_pass_their_tests() {
        let listed = Answer::Listed(vec![Ipv4Addr::new(127, 0, 0, 2)]);
        assert!(works(&listed, &Answer::NotListed));
        // Spamhaus through a public resolver.
        assert!(!works(&Answer::Refused, &Answer::Refused));
        assert!(!works(&Answer::NotListed, &Answer::NotListed));
        // A list that names everything.
        assert!(!works(&listed, &listed));
        assert_eq!(
            test_names(&LISTS[0]),
            ["2.0.0.127.zen.spamhaus.org", "1.0.0.127.zen.spamhaus.org"]
        );
        assert_eq!(
            test_names(&LISTS[3]),
            ["dbltest.com.dbl.spamhaus.org", "invalid.dbl.spamhaus.org"]
        );
    }

    #[test]
    fn private_addresses_arent_asked_about() {
        for ip in [
            "10.1.2.3",
            "192.168.1.1",
            "172.16.0.1",
            "127.0.0.1",
            "100.64.0.1",
            "169.254.1.1",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["203.0.114.1", "8.8.8.8", "2a00:1450::1", "::ffff:8.8.8.8"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
        let subjects = addresses(&["[10.0.0.1]".into(), "8.8.8.8".into(), "8.8.8.8".into()]);
        assert_eq!(
            subjects,
            [Subject::Address(
                "8.8.8.8".into(),
                "8.8.8.8".parse().unwrap()
            )]
        );
        assert_eq!(subjects[0].label(), "8.8.8.8");
        assert_eq!(
            Subject::Address("mx.example.com".into(), "8.8.8.8".parse().unwrap()).label(),
            "mx.example.com (8.8.8.8)"
        );
    }
}
