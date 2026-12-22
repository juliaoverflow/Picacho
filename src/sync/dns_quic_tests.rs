//! DNS over QUIC (RFC 9250) with a server on this computer.
use super::testing::*;
use super::*;
use crate::sync::trust::tests::{Made, make};
use hickory_resolver::proto::{
    op::Message,
    rr::rdata::opt::{EdnsCode, EdnsOption},
};
use mail_auth::MessageAuthenticator;
use std::prelude::v1::test;

/// Asks the server on `port` for a name's addresses, its certificate to be
/// `service`'s.
fn asked(port: u16, service: &str) -> io::Result<Vec<SocketAddr>> {
    ask(resolver_at(port, service), "imap.example.com.", 993).map_err(|(_, e)| e)
}

fn resolver_at(port: u16, service: &str) -> Option<TokioResolver> {
    let connection = Over::Quic.connection(&Arc::from(service), "", port);
    let server = NameServerConfig::new(HERE, true, vec![connection]);
    build_shared((
        ResolverConfig::from_name_servers(vec![server]),
        ResolverOpts::default(),
    ))
}

fn certificate(names: &[&str], issuer: Option<&Made>, until: i64) -> Made {
    make("resolver", names, false, issuer, -20, until)
}

fn framed(reply: &Message) -> Vec<u8> {
    let bytes = reply.to_vec().unwrap();
    [&(bytes.len() as u16).to_be_bytes()[..], &bytes].concat()
}

/// §4.2: a stream a query, the length first and a FIN after; §4.2.1: ID 0;
/// §5.5.1: connections used again; §5.5.2: no edns-tcp-keepalive; §5.4:
/// padded.
#[test]
fn queries_are_sent_as_the_rfc_has_them() {
    let server = Quic::new(&leaf(&["dns.example"]));
    let resolver = resolver_at(server.port, "dns.example");
    for host in ["imap.example.com.", "a.much-longer-name.mail.example.org."] {
        assert_eq!(
            ask(resolver.clone(), host, 993).unwrap(),
            vec![SocketAddr::new(FOUND, 993)]
        );
    }
    let heard = server.heard.lock().unwrap().clone();
    // A and AAAA of each.
    assert_eq!(heard.len(), 4);
    // The first two may each have made a connection, asked at once; the
    // others make none.
    let connections = heard.iter().map(|h| h.connection).max().unwrap() + 1;
    assert!(connections <= 2);
    for connection in 0..connections {
        let mut streams: Vec<u64> = heard
            .iter()
            .filter(|h| h.connection == connection)
            .map(|h| h.stream)
            .collect();
        streams.sort_unstable();
        let next: Vec<u64> = (0..).step_by(4).take(streams.len()).collect();
        assert_eq!(streams, next);
    }
    for query in &heard {
        let (length, message) = query.bytes.split_first_chunk::<2>().unwrap();
        assert_eq!(usize::from(u16::from_be_bytes(*length)), message.len());
        assert_eq!(message.len() % 128, 0, "{}", message.len());
        let message = Message::from_vec(message).unwrap();
        assert_eq!(message.metadata.id, 0);
        assert_eq!(message.queries.len(), 1);
        let edns = message.edns.as_ref().unwrap();
        assert!(edns.option(EdnsCode::Keepalive).is_none());
        assert!(matches!(
            edns.option(EdnsCode::Padding),
            Some(EdnsOption::Unknown(12, zeros)) if zeros.iter().all(|b| *b == 0)
        ));
    }
    let shown = server.shown.lock().unwrap();
    assert!(shown.iter().all(|n| n.as_deref() == Some("dns.example")));
}

/// §5.4 for the resolver mail-auth builds itself, for DKIM, SPF and DMARC.
/// It takes no other roots than Mozilla's, so the resolver is built here as
/// `MessageAuthenticator::new` does.
#[test]
fn mail_auths_lookups_are_padded() {
    let _its_resolver: fn(&MessageAuthenticator) -> &TokioResolver = MessageAuthenticator::resolver;
    let server = Quic::new(&leaf(&["dns.example"]));
    let connection = Over::Quic.connection(&Arc::from("dns.example"), "", server.port);
    let config = ResolverConfig::from_name_servers(vec![NameServerConfig::new(
        HERE,
        true,
        vec![connection],
    )]);
    let names = [
        "example.com.",
        "_dmarc.example.com.",
        "a-long-selector-name.2026._domainkey.mail.example.com.",
    ];
    on_runtime(async {
        let resolver = TokioResolver::builder_with_config(config, TokioRuntimeProvider::default())
            .with_options(ResolverOpts::default())
            .with_tls_config(trusting())
            .build()
            .unwrap();
        for name in names {
            // Nothing there, says the server.
            assert!(resolver.txt_lookup(name).await.is_err());
        }
    });
    let heard = server.heard.lock().unwrap();
    assert_eq!(heard.len(), names.len());
    for query in heard.iter() {
        assert_eq!((query.bytes.len() - 2) % 128, 0, "{}", query.bytes.len());
    }
}

/// §5.1 with RFC 8310's strict profile: nothing is asked of a server that
/// isn't the service.
#[test]
fn a_certificate_that_isnt_the_services_ends_it() {
    let other = Quic::new(&leaf(&["other.example"]));
    assert!(asked(other.port, "dns.example").is_err());
    let expired = Quic::new(&certificate(&["dns.example"], Some(authority()), -1));
    assert!(asked(expired.port, "dns.example").is_err());
    let untrusted = Quic::new(&certificate(&["dns.example"], None, 30));
    assert!(asked(untrusted.port, "dns.example").is_err());
    for server in [other, expired, untrusted] {
        assert!(server.heard.lock().unwrap().is_empty());
    }
}

/// §4.1: `doq` is agreed on, or there's no connection.
#[test]
fn another_protocol_isnt_taken() {
    let server = Quic::with(&leaf(&["dns.example"]), b"h3", None, |query| {
        framed(&resolved(query))
    });
    assert!(asked(server.port, "dns.example").is_err());
    assert!(server.heard.lock().unwrap().is_empty());
}

/// §4.3.3: a message ID that isn't 0, or an end before the length given.
#[test]
fn malformed_answers_are_refused() {
    let numbered = Quic::with(&leaf(&["dns.example"]), b"doq", None, |query| {
        let mut reply = resolved(query);
        reply.metadata.id = 7;
        framed(&reply)
    });
    assert!(asked(numbered.port, "dns.example").is_err());
    let cut = Quic::with(&leaf(&["dns.example"]), b"doq", None, |query| {
        let mut bytes = framed(&resolved(query));
        bytes.truncate(bytes.len() - 3);
        bytes
    });
    assert!(asked(cut.port, "dns.example").is_err());
}

/// §4.4: once the connection idled out, the next query makes another.
#[test]
fn an_idle_connection_is_made_again() {
    let idle = Duration::from_millis(300);
    let server = Quic::with(&leaf(&["dns.example"]), b"doq", Some(idle), |query| {
        framed(&resolved(query))
    });
    let resolver = resolver_at(server.port, "dns.example");
    let last = || server.heard.lock().unwrap().last().unwrap().connection;
    assert!(ask(resolver.clone(), "one.example.com.", 993).is_ok());
    let first = last();
    server.wait_idle();
    assert!(ask(resolver, "two.example.com.", 993).is_ok());
    assert!(last() > first);
}

/// A service chosen is asked at its own address, and nobody is instead of
/// it.
#[test]
fn a_custom_service_answers_or_nothing_does() {
    let server = Quic::new(&leaf(&["127.0.0.1"]));
    let active = Active::new(&format!(
        r#"{{"service":"custom","url":"quic://127.0.0.1:{}","over":"quic"}}"#,
        server.port
    ));
    let found = lookup_as(Some(&active), "imap.example.com", 993).unwrap();
    assert_eq!(found, vec![SocketAddr::new(FOUND, 993)]);
    server.stop();
    assert!(lookup_as(Some(&active), "smtp.example.com", 465).is_err());
}

/// Run alone, with a network that lets UDP port 853 through.
#[test]
#[ignore = "asks Quad9 over the network"]
fn quad9_answers_over_quic() {
    let active = Active::new(r#"{"service":"quad9","over":"quic"}"#);
    let found = lookup_as(Some(&active), "dns.quad9.net", 853).unwrap();
    assert!(found.contains(&"9.9.9.9:853".parse().unwrap()), "{found:?}");
}
