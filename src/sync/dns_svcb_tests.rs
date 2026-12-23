use super::*;
use hickory_resolver::proto::rr::{
    Name,
    rdata::{
        A, AAAA,
        svcb::{Alpn, EchConfigList, IpHint, Mandatory},
    },
};
use std::collections::HashMap;
use std::prelude::v1::test;

fn record(priority: u16, target: &str, params: Vec<SvcParamValue>) -> SVCB {
    let params = params
        .into_iter()
        .map(|value| {
            let key = match &value {
                SvcParamValue::Mandatory(_) => SvcParamKey::Mandatory,
                SvcParamValue::Alpn(_) => SvcParamKey::Alpn,
                SvcParamValue::NoDefaultAlpn => SvcParamKey::NoDefaultAlpn,
                SvcParamValue::Port(_) => SvcParamKey::Port,
                SvcParamValue::Ipv4Hint(_) => SvcParamKey::Ipv4Hint,
                SvcParamValue::Ipv6Hint(_) => SvcParamKey::Ipv6Hint,
                SvcParamValue::EchConfigList(_) => SvcParamKey::EchConfigList,
                _ => SvcParamKey::Unknown(9),
            };
            (key, value)
        })
        .collect();
    SVCB::new(priority, Name::from_ascii(target).unwrap(), params)
}

fn at(owner: &str, records: Vec<SVCB>) -> Vec<(String, SVCB)> {
    records.into_iter().map(|r| (owner.to_owned(), r)).collect()
}

fn alpn(ids: &[&str]) -> SvcParamValue {
    SvcParamValue::Alpn(Alpn(ids.iter().map(|s| (*s).to_owned()).collect()))
}

fn read_443(records: &[(String, SVCB)]) -> Found {
    read(records, 443)
}

fn endpoint(target: &str, ech: Option<&[u8]>) -> Endpoint {
    Endpoint {
        target: target.into(),
        hints: Vec::new(),
        ech: ech.map(<[u8]>::to_vec),
    }
}

/// An ECHConfigList of a version nobody knows.
const UNKNOWN: &[u8] = &[0, 5, 0xfe, 0x0c, 0, 1, 0];

/// RFC 9848 §3's example.
fn example() -> Vec<u8> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(concat!(
            "AEj+DQBEAQAgACAdd+scUi0IYFsXnUIU7ko2Nd9+F8M26pAGZVpz/KrWPgAEAAE",
            "AAWQVZWNoLXNpdGVzLmV4YW1wbGUubmV0AAA="
        ))
        .unwrap()
}

fn ech(list: &[u8]) -> SvcParamValue {
    SvcParamValue::EchConfigList(EchConfigList(list.to_vec()))
}

fn mandatory_ech() -> SvcParamValue {
    SvcParamValue::Mandatory(Mandatory(vec![SvcParamKey::EchConfigList]))
}

#[test]
fn service_records_are_taken_in_priority_order() {
    let found = read_443(&at(
        "mail.example",
        vec![
            record(2, "b.cdn.example.", vec![]),
            record(
                1,
                ".",
                vec![
                    alpn(&["h2"]),
                    SvcParamValue::Ipv4Hint(IpHint(vec![A("192.0.2.1".parse().unwrap())])),
                    SvcParamValue::Ipv6Hint(IpHint(vec![AAAA("2001:db8::1".parse().unwrap())])),
                ],
            ),
        ],
    ));
    assert_eq!(
        found,
        Found::Service(vec![
            Endpoint {
                target: "mail.example".into(),
                hints: vec!["192.0.2.1".parse().unwrap(), "2001:db8::1".parse().unwrap()],
                ech: None,
            },
            endpoint("b.cdn.example", None),
        ])
    );
}

/// §2.4.1: an alias outranks service records beside it; "." in AliasMode
/// is the service unavailable (§2.5.1).
#[test]
fn aliases_come_first_and_a_root_alias_is_nothing() {
    assert_eq!(
        read_443(&at(
            "a.example",
            vec![
                record(1, "svc.example.", vec![]),
                record(0, "Pool.CDN.example.", vec![]),
            ]
        )),
        Found::Alias("pool.cdn.example".into())
    );
    assert_eq!(
        read_443(&at("a.example", vec![record(0, ".", vec![])])),
        Found::Nothing
    );
    assert_eq!(read_443(&[]), Found::Nothing);
}

/// What reqwest can't follow is passed over: another port, protocols
/// without HTTP/2 or 1.1, and an unknown mandatory key (§8).
#[test]
fn records_reqwest_cant_follow_are_passed_over() {
    for unusable in [
        record(1, "x.example.", vec![SvcParamValue::Port(8443)]),
        record(
            1,
            "x.example.",
            vec![alpn(&["h3"]), SvcParamValue::NoDefaultAlpn],
        ),
        record(
            1,
            "x.example.",
            vec![SvcParamValue::Mandatory(Mandatory(vec![SvcParamKey::Key(
                65400,
            )]))],
        ),
        // Mandatory, and no configuration here can be used.
        record(1, "x.example.", vec![mandatory_ech(), ech(UNKNOWN)]),
    ] {
        assert_eq!(read_443(&at("a.example", vec![unusable])), Found::Nothing);
    }
    for usable in [
        record(1, "x.example.", vec![SvcParamValue::Port(443)]),
        record(1, "x.example.", vec![alpn(&["h3"])]),
        record(
            1,
            "x.example.",
            vec![
                alpn(&["h3", "h2"]),
                SvcParamValue::NoDefaultAlpn,
                SvcParamValue::Mandatory(Mandatory(vec![SvcParamKey::Alpn])),
            ],
        ),
    ] {
        assert!(matches!(
            read_443(&at("a.example", vec![usable])),
            Found::Service(_)
        ));
    }
}

#[test]
fn aliases_are_followed_a_bounded_number_of_times() {
    let mut zone: HashMap<&str, Vec<(String, SVCB)>> = HashMap::new();
    zone.insert(
        "a.example",
        at("a.example", vec![record(0, "b.example.", vec![])]),
    );
    zone.insert("b.example", at("b.example", vec![record(1, ".", vec![])]));
    let lookup = |name: &str| Ok(zone.get(name).cloned().unwrap_or_default());
    assert_eq!(
        endpoints("A.example.", 443, lookup),
        Ok(vec![endpoint("b.example", None)])
    );
    // An alias's target with no records of its own: its addresses.
    zone.insert(
        "c.example",
        at("c.example", vec![record(0, "d.example.", vec![])]),
    );
    let lookup = |name: &str| Ok(zone.get(name).cloned().unwrap_or_default());
    assert_eq!(
        endpoints("c.example", 443, lookup),
        Ok(vec![endpoint("d.example", None)])
    );
    assert_eq!(endpoints("none.example", 443, lookup), Ok(Vec::new()));
    // A loop ends.
    let looped = |name: &str| {
        let next = if name == "x.example" {
            "y.example."
        } else {
            "x.example."
        };
        Ok(at(name, vec![record(0, next, vec![])]))
    };
    assert_eq!(endpoints("x.example", 443, looped), Ok(Vec::new()));
}

/// Addresses and local names aren't asked about.
#[test]
fn addresses_and_local_names_need_no_records() {
    assert_eq!(
        lookup_web("192.0.2.7").unwrap(),
        vec!["192.0.2.7:0".parse().unwrap()]
    );
}

/// RFC 9848 §3: `ech` belongs to its endpoint; RFC 9460 §2.2: one that
/// can't be read rules every record out.
#[test]
fn configurations_are_read_with_their_endpoint() {
    let list = example();
    assert_eq!(
        read_443(&at(
            "a.example",
            vec![
                record(1, ".", vec![ech(&list)]),
                record(2, "b.example.", vec![ech(UNKNOWN)]),
                record(3, "c.example.", vec![]),
            ]
        )),
        Found::Service(vec![
            endpoint("a.example", Some(&list)),
            endpoint("b.example", Some(UNKNOWN)),
            endpoint("c.example", None),
        ])
    );
    assert_eq!(
        read_443(&at(
            "a.example",
            vec![
                record(1, ".", vec![ech(&list)]),
                record(2, "b.example.", vec![ech(&list[1..])]),
            ]
        )),
        Found::Nothing
    );
    // Mandatory: a record only for those who can use it.
    let found = read_443(&at(
        "a.example",
        vec![record(1, ".", vec![mandatory_ech(), ech(&list)])],
    ));
    if native_tls::ech_supported() {
        assert_eq!(
            found,
            Found::Service(vec![endpoint("a.example", Some(&list))])
        );
    } else {
        assert_eq!(found, Found::Nothing);
    }
}

/// RFC 9460 §9.1: another port's server has records of its own, and
/// `port` may name that port.
#[test]
fn other_ports_have_records_of_their_own() {
    let lookup = |name: &str| {
        Ok(if name == "_8443._https.a.example" {
            at(
                name,
                vec![record(1, "b.example.", vec![SvcParamValue::Port(8443)])],
            )
        } else {
            Vec::new()
        })
    };
    assert_eq!(
        endpoints("A.example", 8443, lookup),
        Ok(vec![endpoint("b.example", None)])
    );
    assert_eq!(endpoints("a.example", 443, lookup), Ok(Vec::new()));
}

/// RFC 9848 §5.1: the name's own addresses are no way to a server whose
/// every endpoint has `ech`, usable or not.
#[test]
fn endpoints_with_configurations_are_ways_of_their_own() {
    let list = example();
    let hidden = |target| Way {
        ech: Some(list.clone()),
        endpoints: vec![endpoint(target, Some(&list))],
        origin: None,
    };
    let (a, b) = (
        endpoint("a.example", Some(&list)),
        endpoint("b.example", Some(&list)),
    );
    let plain = endpoint("c.example", None);
    assert_eq!(
        in_ways(vec![a.clone(), b], "a.example"),
        [hidden("a.example"), hidden("b.example")]
    );
    assert_eq!(
        in_ways(vec![a.clone(), plain.clone()], "a.example"),
        [
            hidden("a.example"),
            Way {
                ech: None,
                endpoints: vec![plain.clone()],
                origin: None,
            },
            Way::merged(Vec::new(), "a.example"),
        ]
    );
    assert_eq!(
        in_ways(vec![plain.clone()], "a.example"),
        [Way::merged(vec![plain.clone()], "a.example")]
    );
    // One left out for the limit still counts.
    let many = [vec![a; MAX_ENDPOINTS], vec![plain]].concat();
    assert_eq!(in_ways(many, "a.example").len(), MAX_ENDPOINTS + 1);
}

/// RFC 9460 §3.1 tells an answer from a failure someone could have caused.
#[test]
fn failed_lookups_are_told_from_empty_ones() {
    use hickory_resolver::net::NoRecords;
    use hickory_resolver::proto::op::Query;
    let none = |code| NetError::Dns(DnsError::NoRecordsFound(NoRecords::new(Query::new(), code)));
    for answer in [
        none(ResponseCode::NoError),
        none(ResponseCode::NXDomain),
        NetError::Dns(DnsError::ResponseCode(ResponseCode::NotImp)),
    ] {
        assert!(says_none(&answer), "{answer}");
    }
    for failure in [
        none(ResponseCode::ServFail),
        NetError::Dns(DnsError::ResponseCode(ResponseCode::ServFail)),
        NetError::Dns(DnsError::DnssecBogus),
        NetError::ConnectionClosed,
        NetError::Timeout,
    ] {
        assert!(!says_none(&failure), "{failure}");
    }
    assert_eq!(
        endpoints("a.example", 443, |_| Err(Unresolved)),
        Err(Unresolved)
    );
}
