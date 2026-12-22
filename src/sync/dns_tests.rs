use super::*;
use std::prelude::v1::test;

fn https(service: Doh) -> Choice {
    Choice {
        service,
        over: Over::Https,
    }
}
fn tls(service: Doh) -> Choice {
    Choice {
        service,
        over: Over::Tls,
    }
}

#[test]
fn service_addresses_are_checked() {
    let endpoint = Doh::endpoint("https://dns.example/dns-query{?dns}").unwrap();
    assert_eq!(endpoint.host, "dns.example");
    assert_eq!(endpoint.path, "/dns-query");
    assert_eq!(endpoint.port, 443);
    let endpoint = Doh::endpoint(" https://DNS.Example:8443 ").unwrap();
    assert_eq!(endpoint.host, "dns.example");
    assert_eq!(endpoint.path, DEFAULT_PATH);
    assert_eq!(endpoint.port, 8443);
    assert_eq!(
        Doh::endpoint("https://[2606:4700::1111]/q").unwrap().host,
        "2606:4700::1111"
    );
    assert_eq!(
        Doh::endpoint("http://dns.example/dns-query"),
        Err(Problem::NotHttps)
    );
    for bad in [
        "",
        "dns.example",
        "https://user:pw@dns.example/q",
        "https://dns.example/q?dns=AAAB",
        "https://dns.example/q#x",
    ] {
        assert!(Doh::endpoint(bad).is_err(), "{bad}");
    }
    assert!(
        https(Doh::Custom {
            url: "https://dns.example/dns-query".into()
        })
        .check()
        .is_ok()
    );
    assert!(https(Doh::Quad9).check().is_ok());
}

#[test]
fn tls_services_are_named_with_their_port() {
    let endpoint = Doh::tls_endpoint("dns.example").unwrap();
    assert_eq!(
        (endpoint.host.as_str(), endpoint.port),
        ("dns.example", 853)
    );
    let endpoint = Doh::tls_endpoint(" TLS://DNS.Example:8853 ").unwrap();
    assert_eq!(
        (endpoint.host.as_str(), endpoint.port),
        ("dns.example", 8853)
    );
    assert_eq!(Doh::tls_endpoint("9.9.9.9").unwrap().host, "9.9.9.9");
    assert_eq!(
        Doh::tls_endpoint("[2620:fe::fe]:853").unwrap().host,
        "2620:fe::fe"
    );
    assert_eq!(
        Doh::tls_endpoint("https://dns.example/dns-query"),
        Err(Problem::NotTls)
    );
    for bad in [
        "",
        "dns",
        "dns.example/q",
        "user@dns.example",
        "dns.example:x",
    ] {
        assert!(Doh::tls_endpoint(bad).is_err(), "{bad}");
    }
    // Each protocol's address is checked as that protocol's.
    let custom = |url: &str| Doh::Custom { url: url.into() };
    assert!(tls(custom("dns.example")).check().is_ok());
    assert!(https(custom("dns.example")).check().is_err());
    assert!(
        tls(custom("https://dns.example/dns-query"))
            .check()
            .is_err()
    );
}

/// RFC 9250 §4.1.1: port 853 unless given, and never DNS's own.
#[test]
fn quic_services_are_named_with_their_port() {
    let named = |given: &str| Doh::quic_endpoint(given).map(|e| (e.host, e.port));
    assert_eq!(named("dns.example"), Ok(("dns.example".into(), 853)));
    assert_eq!(
        named(" QUIC://DNS.Example:8853 "),
        Ok(("dns.example".into(), 8853))
    );
    assert_eq!(
        named("quic://[2620:fe::fe]"),
        Ok(("2620:fe::fe".into(), 853))
    );
    assert_eq!(named("dns.example:53"), Err(Problem::QuicPort));
    assert_eq!(named("tls://dns.example"), Err(Problem::NotQuic));
    assert_eq!(named("https://dns.example/q"), Err(Problem::NotQuic));
    for bad in ["", "dns", "dns.example/q", "user@dns.example"] {
        assert_eq!(named(bad), Err(Problem::QuicAddress), "{bad}");
    }
    assert_eq!(
        Doh::tls_endpoint("quic://dns.example"),
        Err(Problem::NotTls)
    );
}

/// Only Quad9 documents DNS over QUIC; the others are refused, and never
/// asked another way instead.
#[test]
fn quic_is_only_for_services_that_have_it() {
    use hickory_resolver::config::ProtocolConfig;
    let quic = |service| Choice {
        service,
        over: Over::Quic,
    };
    assert!(quic(Doh::Quad9).check().is_ok());
    let found = servers(&quic(Doh::Quad9)).unwrap();
    assert!(!found.is_empty());
    for server in found {
        assert_eq!(server.connections.len(), 1);
        assert_eq!(server.connections[0].port, 853);
        assert!(matches!(
            &server.connections[0].protocol,
            ProtocolConfig::Quic { server_name } if &**server_name == "dns.quad9.net"
        ));
    }
    for service in [Doh::Cloudflare, Doh::Google] {
        assert_eq!(quic(service.clone()).check(), Err(Problem::NoQuic));
        assert!(servers(&quic(service.clone())).is_err());
        let saved = Active::new(&serde_json::to_string(&quic(service)).unwrap());
        assert!(lookup_as(Some(&saved), "imap.example.com", 993).is_err());
    }
}

#[test]
fn the_choice_is_read_back_and_anything_else_is_off() {
    for choice in [
        https(Doh::Cloudflare),
        https(Doh::Google),
        tls(Doh::Quad9),
        https(Doh::Custom {
            url: "https://dns.example/dns-query".into(),
        }),
        tls(Doh::Custom {
            url: "dns.example:853".into(),
        }),
        https(Doh::Network),
        Choice {
            service: Doh::Quad9,
            over: Over::Quic,
        },
    ] {
        let json = serde_json::to_string(&choice).unwrap();
        assert_eq!(Choice::parse(&json), choice);
    }
    // Saved before DNS over TLS: over HTTPS.
    assert_eq!(
        serde_json::to_string(&https(Doh::Google)).unwrap(),
        r#"{"service":"google"}"#
    );
    assert_eq!(
        Choice::parse(r#"{"service":"quad9","over":"tls"}"#),
        tls(Doh::Quad9)
    );
    assert_eq!(
        Choice::parse(r#"{"service":"quad9","over":"quic"}"#).over,
        Over::Quic
    );
    assert_eq!(
        serde_json::to_string(&https(Doh::Network)).unwrap(),
        r#"{"service":"network"}"#
    );
    assert_eq!(Choice::parse(""), Choice::default());
    assert_eq!(Choice::parse("{\"service\":\"nope\"}"), Choice::default());
}

#[test]
fn presets_are_asked_over_https_at_their_own_addresses() {
    for (choice, name) in [
        (Doh::Cloudflare, "cloudflare-dns.com"),
        (Doh::Google, "dns.google"),
        (Doh::Quad9, "dns.quad9.net"),
    ] {
        let found = servers(&https(choice)).unwrap();
        assert!(!found.is_empty());
        for server in found {
            assert_eq!(server.connections.len(), 1);
            match &server.connections[0].protocol {
                hickory_resolver::config::ProtocolConfig::Https { server_name, path } => {
                    assert_eq!(&**server_name, name);
                    assert_eq!(&**path, "/dns-query");
                }
                other => panic!("not over HTTPS: {other:?}"),
            }
        }
    }
    // A service given by its address needs no lookup to be reached.
    let custom = servers(&https(Doh::Custom {
        url: "https://9.9.9.9:5443/q".into(),
    }))
    .unwrap();
    assert_eq!(custom.len(), 1);
    assert_eq!(custom[0].ip, "9.9.9.9".parse::<IpAddr>().unwrap());
    assert_eq!(custom[0].connections[0].port, 5443);
    assert!(servers(&https(Doh::Off)).unwrap().is_empty());
}

/// RFC 7858 §3.1: port 853, the certificate checked against the
/// service's name (RFC 8310 §8.1).
#[test]
fn tls_services_are_asked_on_853_by_name() {
    use hickory_resolver::config::ProtocolConfig;
    for (service, name) in [
        (Doh::Cloudflare, "cloudflare-dns.com"),
        (Doh::Google, "dns.google"),
        (Doh::Quad9, "dns.quad9.net"),
    ] {
        let found = servers(&tls(service)).unwrap();
        assert!(!found.is_empty());
        for server in found {
            let connection = &server.connections[0];
            assert_eq!(connection.port, 853);
            match &connection.protocol {
                ProtocolConfig::Tls { server_name } => assert_eq!(&**server_name, name),
                other => panic!("not over TLS: {other:?}"),
            }
        }
    }
    let custom = servers(&tls(Doh::Custom {
        url: "9.9.9.9:8853".into(),
    }))
    .unwrap();
    assert_eq!(custom.len(), 1);
    assert_eq!(custom[0].connections[0].port, 8853);
    assert!(matches!(
        &custom[0].connections[0].protocol,
        ProtocolConfig::Tls { server_name } if &**server_name == "9.9.9.9"
    ));
}

#[test]
fn local_names_stay_with_the_system() {
    for local in [
        "localhost",
        "mail.localhost",
        "nas",
        "printer.local",
        "router.home.arpa",
        "git.corp.internal.",
    ] {
        assert!(stays_local(local), "{local}");
    }
    for public in ["imap.example.com", "localhost.example.com", "local.example"] {
        assert!(!stays_local(public), "{public}");
    }
}

/// Addresses are used as they are, whatever the choice: nothing is asked.
#[test]
fn addresses_need_no_lookup() {
    assert_eq!(
        lookup("192.0.2.1", 993).unwrap(),
        vec!["192.0.2.1:993".parse().unwrap()]
    );
    assert_eq!(
        lookup("[2001:db8::1]", 443).unwrap(),
        vec!["[2001:db8::1]:443".parse().unwrap()]
    );
}

/// Changes the choice for the whole process, so run it alone.
#[test]
#[ignore = "asks Cloudflare over the network"]
fn an_encrypted_service_answers_each_family_by_itself() {
    apply(&serde_json::to_string(&https(Doh::Cloudflare)).unwrap());
    let (tx, rx) = std::sync::mpsc::channel();
    crate::sync::shared_runtime().unwrap().spawn(async move {
        lookup_each("one.one.one.one", 443, move |answer| {
            let _ = tx.send(answer);
        });
    });
    let answers: Vec<Answer> = rx.iter().collect();
    assert_eq!(answers.len(), 2);
    for answer in answers {
        match answer {
            Answer::Ipv6(a) => assert!(!a.is_empty() && a.iter().all(SocketAddr::is_ipv6)),
            Answer::Ipv4(a) => assert!(!a.is_empty() && a.iter().all(SocketAddr::is_ipv4)),
            Answer::Both(_) => panic!("asked for both at once"),
        }
    }
}
