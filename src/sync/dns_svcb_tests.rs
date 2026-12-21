use super::*;
use hickory_resolver::proto::rr::{
    Name,
    rdata::{
        A, AAAA,
        svcb::{Alpn, IpHint, Mandatory},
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

#[test]
fn service_records_are_taken_in_priority_order() {
    let found = read(&at(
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
            },
            Endpoint {
                target: "b.cdn.example".into(),
                hints: Vec::new(),
            },
        ])
    );
}

/// §2.4.1: an alias outranks service records beside it; "." in AliasMode
/// is the service unavailable (§2.5.1).
#[test]
fn aliases_come_first_and_a_root_alias_is_nothing() {
    assert_eq!(
        read(&at(
            "a.example",
            vec![
                record(1, "svc.example.", vec![]),
                record(0, "Pool.CDN.example.", vec![]),
            ]
        )),
        Found::Alias("pool.cdn.example".into())
    );
    assert_eq!(
        read(&at("a.example", vec![record(0, ".", vec![])])),
        Found::Nothing
    );
    assert_eq!(read(&[]), Found::Nothing);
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
            vec![SvcParamValue::Mandatory(Mandatory(vec![
                SvcParamKey::EchConfigList,
            ]))],
        ),
    ] {
        assert_eq!(read(&at("a.example", vec![unusable])), Found::Nothing);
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
            read(&at("a.example", vec![usable])),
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
    let lookup = |name: &str| zone.get(name).cloned().unwrap_or_default();
    assert_eq!(
        endpoints("A.example.", lookup),
        vec![Endpoint {
            target: "b.example".into(),
            hints: Vec::new()
        }]
    );
    // An alias's target with no records of its own: its addresses.
    zone.insert(
        "c.example",
        at("c.example", vec![record(0, "d.example.", vec![])]),
    );
    let lookup = |name: &str| zone.get(name).cloned().unwrap_or_default();
    assert_eq!(
        endpoints("c.example", lookup),
        vec![Endpoint {
            target: "d.example".into(),
            hints: Vec::new()
        }]
    );
    assert!(endpoints("none.example", lookup).is_empty());
    // A loop ends.
    let looped = |name: &str| {
        let next = if name == "x.example" {
            "y.example."
        } else {
            "x.example."
        };
        at(name, vec![record(0, next, vec![])])
    };
    assert!(endpoints("x.example", looped).is_empty());
}

/// Addresses and local names aren't asked about.
#[test]
fn addresses_and_local_names_need_no_records() {
    assert_eq!(
        lookup_web("192.0.2.7").unwrap(),
        vec!["192.0.2.7:0".parse().unwrap()]
    );
}
