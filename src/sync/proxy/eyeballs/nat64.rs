//! IPv4 addresses on IPv6-only networks (RFC 8305 §7): where nothing
//! connected and IPv4 has no route, the network's NAT64 prefix is looked
//! up (RFC 7050) and the addresses are tried through it (RFC 6052). Covers
//! servers entered as an IPv4 address, names whose IPv6 addresses are dead,
//! and names a VPN's or an encrypted resolver gave only IPv4 for.
use super::order::source;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};

/// The name with only IPv4 addresses, which a network with NAT64 answers
/// with IPv6 ones (RFC 7050 §3). The dot keeps search domains out.
const IPV4_ONLY: &str = "ipv4only.arpa.";
const IPV4_ONLY_ADDRESSES: [Ipv4Addr; 2] =
    [Ipv4Addr::new(192, 0, 0, 170), Ipv4Addr::new(192, 0, 0, 171)];
/// The most prefixes used, of those the network gives.
const MAX_PREFIXES: usize = 4;
/// Where each prefix length puts the IPv4 address (RFC 6052 §2.2): byte 8
/// stays zero.
const LAYOUTS: [[usize; 4]; 6] = [
    [12, 13, 14, 15],
    [9, 10, 11, 12],
    [7, 9, 10, 11],
    [6, 7, 9, 10],
    [5, 6, 7, 9],
    [4, 5, 6, 7],
];

/// A NAT64 prefix, its other bytes zero, and where the address goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Prefix {
    bytes: [u8; 16],
    layout: [usize; 4],
}
impl Prefix {
    /// From one of `IPV4_ONLY`'s IPv6 addresses.
    fn find(answer: Ipv6Addr) -> Option<Self> {
        let mut bytes = answer.octets();
        let layout = LAYOUTS.into_iter().find(|layout| {
            IPV4_ONLY_ADDRESSES.contains(&Ipv4Addr::from(layout.map(|at| bytes[at])))
        })?;
        for at in layout {
            bytes[at] = 0;
        }
        Some(Self { bytes, layout })
    }
    fn with(self, ip: Ipv4Addr) -> Ipv6Addr {
        let mut bytes = self.bytes;
        for (at, byte) in self.layout.into_iter().zip(ip.octets()) {
            bytes[at] = byte;
        }
        bytes.into()
    }
}

/// `addrs`, all IPv4, as they are reached through this network's NAT64;
/// none where IPv4 has a route, IPv6 has none, or there is no NAT64.
pub(super) async fn synthesize(addrs: Vec<SocketAddr>) -> Vec<SocketAddr> {
    let stranded: Vec<(Ipv4Addr, u16)> = addrs
        .into_iter()
        .filter(|a| crate::sync::public_net::public_ip(a.ip()) && source(*a).is_none())
        .filter_map(|a| match a.ip() {
            IpAddr::V4(ip) => Some((ip, a.port())),
            IpAddr::V6(_) => None,
        })
        .collect();
    let anywhere = Ipv6Addr::new(0x64, 0xff9b, 0, 0, 0, 0, 0xc000, 0xaa);
    if stranded.is_empty() || source((anywhere, 443).into()).is_none() {
        return Vec::new();
    }
    // The system's resolver, whatever Settings says: only the network's own
    // knows its prefix (RFC 7050 §3), and the name tells it nothing.
    let answers = tokio::task::spawn_blocking(|| {
        (IPV4_ONLY, 0)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    let mut prefixes: Vec<Prefix> = Vec::new();
    for answer in answers {
        if let IpAddr::V6(ip) = answer.ip()
            && let Some(prefix) = Prefix::find(ip)
            && !prefixes.contains(&prefix)
            && prefixes.len() < MAX_PREFIXES
        {
            prefixes.push(prefix);
        }
    }
    stranded
        .into_iter()
        .flat_map(|(ip, port)| prefixes.iter().map(move |p| (p.with(ip), port).into()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 6052 §2.4's table.
    #[test]
    fn addresses_are_embedded_at_every_prefix_length() {
        let ip = Ipv4Addr::new(192, 0, 2, 33);
        for (prefix, layout, expected) in [
            ("2001:db8::", LAYOUTS[5], "2001:db8:c000:221::"),
            ("2001:db8:100::", LAYOUTS[4], "2001:db8:1c0:2:21::"),
            ("2001:db8:122::", LAYOUTS[3], "2001:db8:122:c000:2:2100::"),
            ("2001:db8:122:300::", LAYOUTS[2], "2001:db8:122:3c0:0:221::"),
            (
                "2001:db8:122:344::",
                LAYOUTS[1],
                "2001:db8:122:344:c0:2:2100::",
            ),
            (
                "2001:db8:122:344::",
                LAYOUTS[0],
                "2001:db8:122:344::c000:221",
            ),
        ] {
            let prefix = Prefix {
                bytes: prefix.parse::<Ipv6Addr>().unwrap().octets(),
                layout,
            };
            assert_eq!(prefix.with(ip), expected.parse::<Ipv6Addr>().unwrap());
            for known in IPV4_ONLY_ADDRESSES {
                assert_eq!(Prefix::find(prefix.with(known)), Some(prefix));
            }
        }
    }

    #[test]
    fn an_answer_without_the_known_addresses_is_no_prefix() {
        assert_eq!(Prefix::find("2001:db8::1".parse().unwrap()), None);
    }
}
