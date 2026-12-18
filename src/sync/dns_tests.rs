use super::*;
use std::prelude::v1::test;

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
        Doh::Custom {
            url: "https://dns.example/dns-query".into()
        }
        .check()
        .is_ok()
    );
    assert!(Doh::Quad9.check().is_ok());
}

#[test]
fn the_choice_is_read_back_and_anything_else_is_off() {
    for choice in [
        Doh::Cloudflare,
        Doh::Google,
        Doh::Quad9,
        Doh::Custom {
            url: "https://dns.example/dns-query".into(),
        },
    ] {
        let json = serde_json::to_string(&choice).unwrap();
        assert_eq!(Doh::parse(&json), choice);
    }
    assert_eq!(Doh::parse(""), Doh::Off);
    assert_eq!(Doh::parse("{\"service\":\"nope\"}"), Doh::Off);
}

#[test]
fn presets_are_asked_over_https_at_their_own_addresses() {
    for (choice, name) in [
        (Doh::Cloudflare, "cloudflare-dns.com"),
        (Doh::Google, "dns.google"),
        (Doh::Quad9, "dns.quad9.net"),
    ] {
        let found = servers(&choice).unwrap();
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
    let custom = servers(&Doh::Custom {
        url: "https://9.9.9.9:5443/q".into(),
    })
    .unwrap();
    assert_eq!(custom.len(), 1);
    assert_eq!(custom[0].ip, "9.9.9.9".parse::<IpAddr>().unwrap());
    assert_eq!(custom[0].connections[0].port, 5443);
    assert!(servers(&Doh::Off).unwrap().is_empty());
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
