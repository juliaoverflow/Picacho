//! Extended DNS Errors read from a loopback name server.
use super::*;
use hickory_resolver::{
    config::NameServerConfig,
    proto::{
        op::{Edns, Message, MessageType, ResponseCode},
        rr::{RData, Record},
    },
};
use std::prelude::v1::test;

fn option(code: u16, text: &str) -> (EdnsCode, EdnsOption) {
    let data = [&code.to_be_bytes()[..], text.as_bytes()].concat();
    (EdnsCode::Unknown(EDE), EdnsOption::Unknown(EDE, data))
}

/// A name server over UDP answering everything with `rcode`, the options of
/// `ede`, and `address` for a name's A record. Its configuration.
fn server(
    rcode: ResponseCode,
    ede: Vec<(EdnsCode, EdnsOption)>,
    address: Option<IpAddr>,
) -> ResolverConfig {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    crate::sys::thread::spawn(move || {
        let mut buf = [0u8; 4096];
        while let Ok((n, from)) = socket.recv_from(&mut buf) {
            let query = Message::from_vec(&buf[..n]).unwrap();
            assert!(query.edns.is_some(), "asked with EDNS");
            let mut reply = query.clone();
            reply.metadata.message_type = MessageType::Response;
            reply.metadata.response_code = rcode;
            let mut edns = Edns::new();
            edns.options_mut().options = ede.clone();
            reply.edns = Some(edns);
            if let Some(IpAddr::V4(ip)) = address
                && query.queries[0].query_type() == RecordType::A
            {
                let name = query.queries[0].name().clone();
                reply.answers = vec![Record::from_rdata(name, 60, RData::A(ip.into()))];
            }
            let _ = socket.send_to(&reply.to_vec().unwrap(), from);
        }
    });
    let mut connection = ConnectionConfig::udp();
    connection.port = port;
    ResolverConfig::from_name_servers(vec![NameServerConfig::new(
        IpAddr::from([127, 0, 0, 1]),
        true,
        vec![connection],
    )])
}

fn heard(config: ResolverConfig) -> Vec<Reason> {
    ask(
        config,
        ResolverOpts::default(),
        "imap.example.com",
        &[RecordType::A],
    )
}

fn reason(code: u16, text: &str) -> Reason {
    Reason {
        code,
        text: text.into(),
    }
}

/// §1's case: a validating resolver's SERVFAIL says it's about DNSSEC.
#[test]
fn a_refused_lookup_says_why() {
    let bogus = server(
        ResponseCode::ServFail,
        vec![option(6, "no SEP matching the DS found for example.com.")],
        None,
    );
    assert_eq!(
        heard(bogus),
        [reason(6, "no SEP matching the DS found for example.com.")]
    );
    let blocked = server(ResponseCode::NXDomain, vec![option(15, "")], None);
    assert_eq!(heard(blocked), [reason(15, "")]);
    let silent = server(ResponseCode::ServFail, Vec::new(), None);
    assert_eq!(heard(silent), []);
}

/// §3: with any response code, and several to a response.
#[test]
fn an_answer_may_come_with_reasons() {
    let forged = server(
        ResponseCode::NoError,
        vec![option(4, "policy"), option(3, ""), option(4, "policy")],
        Some(IpAddr::from([0, 0, 0, 0])),
    );
    assert_eq!(heard(forged), [reason(4, "policy"), reason(3, "")]);
    let many = (100..200).map(|code| option(code, "")).collect();
    assert_eq!(
        heard(server(ResponseCode::Refused, many, None)).len(),
        MAX_REASONS
    );
}

/// §2: the text ends with the option, with or without a NUL. It's a
/// stranger's: one line, bounded, nothing hidden in it.
#[test]
fn the_servers_text_is_made_fit_to_show() {
    let text = |bytes: &[u8]| Reason::read(&[&[0, 15], bytes].concat()).unwrap().text;
    assert_eq!(text(b"blocked by example\0"), "blocked by example");
    assert_eq!(text(b"two\r\nlines\x1b[31m"), "two lines [31m");
    assert_eq!(
        text("a\u{202E}b\u{2066}c\u{200B}d\u{2028}e".as_bytes()),
        "abcd e"
    );
    assert_eq!(text(b"caf\xc3"), "caf\u{FFFD}");
    assert_eq!(text(&[b'x'; 60_000]).len(), MAX_TEXT);
    assert_eq!(Reason::read(&[0]), None);
    assert_eq!(Reason::read(&[]), None);
}

/// Registered codes by name, the others by number.
#[test]
fn reasons_are_worded() {
    assert!(reason(15, "").label().contains("15"));
    assert_ne!(reason(15, "").label(), reason(17, "").label());
    let named = |code| t!("diagnostics-dns-reason", code = code);
    let unknown = named(49_152u16);
    for code in 0..=35u16 {
        assert_ne!(named(code), unknown, "{code}");
    }
    assert_eq!(named(36u16), unknown);
    let private = reason(49_152, "see https://help.example").label();
    assert!(private.contains("49152") && private.contains("https://help.example"));
}

/// Names only this network knows aren't asked of a resolver again.
#[test]
fn local_names_and_addresses_arent_asked_about() {
    for host in ["localhost", "nas.local", "127.0.0.1", "[::1]"] {
        assert_eq!(of_host(host), []);
        assert_eq!(of_tlsa(host, 993), []);
    }
}

/// Over DNS over HTTPS, as over UDP: a domain whose DNSSEC is broken on
/// purpose.
#[test]
#[ignore = "asks Cloudflare over the network"]
fn an_encrypted_service_says_why_too() {
    let choice = crate::sync::dns::Choice {
        service: crate::sync::dns::Doh::Cloudflare,
        ..Default::default()
    };
    let (config, options) = crate::sync::dns::config_for(&choice).unwrap();
    let said = ask(config, options, "dnssec-failed.org", &[RecordType::A]);
    assert!(said.iter().any(|r| (1..=12).contains(&r.code)), "{said:?}");
    println!("{}", said[0].label());
}
