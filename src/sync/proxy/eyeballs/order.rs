//! Destination Address Selection (RFC 6724 §6), for addresses that didn't
//! come from the system's resolver, which orders its own. Rules 3, 4 and 7
//! (deprecated, home and tunnelled source addresses) need what the system
//! doesn't tell portably, and are passed over.
use std::{
    cmp::Reverse,
    net::{IpAddr, Ipv6Addr, SocketAddr, UdpSocket},
};

const LINK_LOCAL: u8 = 0x2;
const SITE_LOCAL: u8 = 0x5;
const GLOBAL: u8 = 0xe;

/// Best first; equals keep their order (rule 10).
pub(super) fn sort(addrs: &mut [SocketAddr]) {
    addrs.sort_by_cached_key(|a| rank(a.ip(), source(*a)));
}

/// The address this computer would connect to `to` from; none without a
/// route. Connecting a UDP socket sends nothing.
pub(super) fn source(to: SocketAddr) -> Option<IpAddr> {
    let any: IpAddr = if to.is_ipv6() {
        Ipv6Addr::UNSPECIFIED.into()
    } else {
        std::net::Ipv4Addr::UNSPECIFIED.into()
    };
    let socket = UdpSocket::bind((any, 0)).ok()?;
    socket.connect(to).ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Rules 1, 2, 5, 6, 8 and 9 as a key, lower first.
fn rank(to: IpAddr, from: Option<IpAddr>) -> impl Ord {
    let (to, from) = (to.to_canonical(), from.map(|f| f.to_canonical()));
    let (precedence, label) = policy(to);
    let shared = match (to, from) {
        (IpAddr::V6(to), Some(IpAddr::V6(from))) => {
            // Past the /64 it's the interface, which says nothing of the way.
            (to.to_bits() ^ from.to_bits()).leading_zeros().min(64)
        }
        _ => 0,
    };
    (
        from.is_none(),
        from.is_none_or(|f| scope(f) != scope(to)),
        from.is_none_or(|f| policy(f).1 != label),
        Reverse(precedence),
        scope(to),
        Reverse(shared),
    )
}

/// Precedence and label in §2.1's default policy table.
fn policy(ip: IpAddr) -> (u8, u8) {
    let IpAddr::V6(ip) = ip else {
        return (35, 4);
    };
    let s = ip.segments();
    match s {
        _ if ip.is_loopback() => (50, 0),
        [0, 0, 0, 0, 0, 0, ..] => (1, 3),
        [0x2001, 0, ..] => (5, 5),
        [0x2002, ..] => (30, 2),
        [0x3ffe, ..] => (1, 12),
        _ if s[0] & 0xffc0 == 0xfec0 => (1, 11),
        _ if s[0] & 0xfe00 == 0xfc00 => (3, 13),
        _ => (40, 1),
    }
}

/// §3.1 and §3.2: private IPv4 addresses count as global.
fn scope(ip: IpAddr) -> u8 {
    match ip {
        IpAddr::V4(ip) if ip.is_loopback() || ip.is_link_local() => LINK_LOCAL,
        IpAddr::V4(_) => GLOBAL,
        IpAddr::V6(ip) if ip.is_multicast() => ip.octets()[1] & 0xf,
        IpAddr::V6(ip) if ip.is_loopback() || ip.is_unicast_link_local() => LINK_LOCAL,
        IpAddr::V6(ip) if ip.segments()[0] & 0xffc0 == 0xfec0 => SITE_LOCAL,
        IpAddr::V6(_) => GLOBAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn best(pairs: [(&str, Option<&str>); 2]) -> String {
        pairs
            .into_iter()
            .min_by_key(|(to, from)| rank(to.parse().unwrap(), from.map(|f| f.parse().unwrap())))
            .unwrap()
            .0
            .to_owned()
    }

    /// RFC 6724 §10.2, but for the examples on rules 3, 4 and 7.
    #[test]
    fn the_rfcs_examples() {
        for (winner, loser) in [
            (
                ("2001:db8:1::1", "2001:db8:1::2"),
                ("198.51.100.121", "169.254.13.78"),
            ),
            (
                ("198.51.100.121", "198.51.100.117"),
                ("2001:db8:1::1", "fe80::1"),
            ),
            (("2001:db8:1::1", "2001:db8:1::2"), ("10.1.2.3", "10.1.2.4")),
            (("fe80::1", "fe80::2"), ("2001:db8:1::1", "2001:db8:1::2")),
            (
                ("2001:db8:1::1", "2001:db8:1::2"),
                ("2001:db8:3ffe::1", "2001:db8:3f44::2"),
            ),
            (
                ("2002:c633:6401::1", "2002:c633:6401::2"),
                ("2001:db8:1::1", "2002:c633:6401::2"),
            ),
        ] {
            let (w, l) = ((winner.0, Some(winner.1)), (loser.0, Some(loser.1)));
            assert_eq!(best([w, l]), winner.0);
            assert_eq!(best([l, w]), winner.0);
        }
    }

    #[test]
    fn an_address_without_a_route_comes_last() {
        assert_eq!(
            best([("2001:db8::1", None), ("192.0.2.1", Some("192.0.2.9"))]),
            "192.0.2.1"
        );
    }

    #[test]
    fn a_mapped_address_ranks_as_ipv4() {
        assert_eq!(
            best([
                ("::ffff:192.0.2.1", Some("::ffff:192.0.2.9")),
                ("2001:db8::1", Some("2001:db8::9")),
            ]),
            "2001:db8::1"
        );
    }
}
