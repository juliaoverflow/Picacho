//! Which router the network has, so that two networks giving the same
//! resolver and the same address (`192.168.1.10` behind `192.168.1.1`,
//! again and again) aren't taken for one (`ddr`, RFC 9462 §4.1.1): the
//! hardware address of the default gateway, which Linux tells every
//! program. Android keeps it from apps, and elsewhere it takes calls this
//! isn't worth; there the resolver and the address have to do.

/// The default gateway's hardware address, where it's known.
#[cfg(target_os = "linux")]
pub(super) fn hardware_address() -> Option<String> {
    use std::io::Read as _;
    /// The most of each table read.
    const MAX_TABLE: u64 = 256 * 1024;
    let read = |path| {
        let mut text = String::new();
        let file = crate::sys::fs::File::open(path).ok()?;
        file.take(MAX_TABLE).read_to_string(&mut text).ok()?;
        Some(text)
    };
    in_tables(&read("/proc/net/route")?, &read("/proc/net/arp")?)
}
#[cfg(not(target_os = "linux"))]
pub(super) fn hardware_address() -> Option<String> {
    None
}

/// The same, from the kernel's tables of routes and of neighbours
/// (proc_net(5)).
#[cfg(any(target_os = "linux", test))]
fn in_tables(routes: &str, neighbours: &str) -> Option<String> {
    /// The route goes through a gateway (RTF_GATEWAY).
    const THROUGH_GATEWAY: u32 = 2;
    /// The entry has a hardware address (ATF_COM).
    const COMPLETE: u32 = 2;
    let (_, device, gateway) = routes
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let [device, to, gateway, flags, _, _, metric, mask, ..] = fields[..] else {
                return None;
            };
            let flags = u32::from_str_radix(flags, 16).ok()?;
            let default = [to, mask].iter().all(|f| f.bytes().all(|b| b == b'0'));
            // Written as the number the address's bytes make in memory.
            let gateway = u32::from_str_radix(gateway, 16).ok()?.to_ne_bytes();
            (default && flags & THROUGH_GATEWAY != 0).then_some((
                metric.parse::<u32>().ok()?,
                device,
                std::net::Ipv4Addr::from(gateway),
            ))
        })
        .min_by_key(|(metric, ..)| *metric)?;
    neighbours.lines().skip(1).find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [address, _, flags, hardware, _, on, ..] = fields[..] else {
            return None;
        };
        let flags = u32::from_str_radix(flags.trim_start_matches("0x"), 16).ok()?;
        (on == device && flags & COMPLETE != 0 && address.parse() == Ok(gateway))
            .then(|| hardware.to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn hex(address: [u8; 4]) -> String {
        format!("{:08X}", u32::from_ne_bytes(address))
    }

    #[test]
    fn the_default_gateways_address_is_read() {
        let gateway = hex([192, 168, 1, 1]);
        let other = hex([10, 0, 0, 1]);
        let routes = format!(
            "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
             eth0\t00000000\t{other}\t0003\t0\t0\t700\t00000000\t0\t0\t0\n\
             wlan0\t00000000\t{gateway}\t0003\t0\t0\t600\t00000000\t0\t0\t0\n\
             wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n"
        );
        let heading =
            "IP address       HW type     Flags       HW address            Mask     Device\n";
        let neighbour = |flags: &str, device: &str| {
            format!(
                "{heading}192.168.1.7 0x1 0x2 aa:00:00:00:00:07 * wlan0\n\
                 192.168.1.1 0x1 {flags} aa:00:00:00:00:01 * {device}\n"
            )
        };
        assert_eq!(
            in_tables(&routes, &neighbour("0x2", "wlan0")).as_deref(),
            Some("aa:00:00:00:00:01")
        );
        // Not known yet, or on another network.
        assert_eq!(in_tables(&routes, &neighbour("0x0", "wlan0")), None);
        assert_eq!(in_tables(&routes, &neighbour("0x2", "eth0")), None);
        // A VPN's default route has no gateway.
        let tunnel = "heading\ntun0\t00000000\t00000000\t0001\t0\t0\t50\t00000000\t0\t0\t0\n";
        assert_eq!(in_tables(tunnel, &neighbour("0x2", "tun0")), None);
        assert_eq!(in_tables("", ""), None);
    }
}
