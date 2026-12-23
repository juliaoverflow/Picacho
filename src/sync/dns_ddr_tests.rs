//! Discovery of Designated Resolvers (RFC 9462) with servers on this
//! computer.
use super::ddr::{Keeper, Network, Now, Offer, Proof, Records, asked, post_path, preferred, read};
use super::testing::*;
use super::*;
use crate::sync::trust::tests::make;
use hickory_resolver::proto::{
    op::ResponseCode,
    rr::{
        RData, Record, RecordType,
        rdata::{
            NULL,
            svcb::{Alpn, IpHint, Mandatory, SVCB, SvcParamKey, SvcParamValue, Unknown},
        },
    },
};
use std::prelude::v1::test;
use std::sync::Mutex;

const ASKED: &str = "_dns.resolver.arpa.";

fn alpn(ids: &[&str]) -> (SvcParamKey, SvcParamValue) {
    let ids = ids.iter().map(|id| (*id).to_owned()).collect();
    (SvcParamKey::Alpn, SvcParamValue::Alpn(Alpn(ids)))
}
fn port(port: u16) -> (SvcParamKey, SvcParamValue) {
    (SvcParamKey::Port, SvcParamValue::Port(port))
}
fn hint(ip: IpAddr) -> (SvcParamKey, SvcParamValue) {
    let IpAddr::V4(ip) = ip else { unreachable!() };
    let hint = SvcParamValue::Ipv4Hint(IpHint(vec![ip.into()]));
    (SvcParamKey::Ipv4Hint, hint)
}
fn dohpath(template: &str) -> (SvcParamKey, SvcParamValue) {
    let value = SvcParamValue::Unknown(Unknown(template.as_bytes().to_vec()));
    (SvcParamKey::Unknown(7), value)
}
fn mandatory(keys: &[u16]) -> (SvcParamKey, SvcParamValue) {
    let keys = keys.iter().map(|k| SvcParamKey::from(*k)).collect();
    let value = SvcParamValue::Mandatory(Mandatory(keys));
    (SvcParamKey::Mandatory, value)
}
fn svcb(priority: u16, target: &str, params: Vec<(SvcParamKey, SvcParamValue)>) -> SVCB {
    SVCB::new(priority, name(target), params)
}

fn record(owner: &str, svcb: SVCB) -> Record {
    Record::from_rdata(name(owner), 300, RData::SVCB(svcb))
}

/// A resolver that says `designated` of itself, and has no other records.
fn designating(designated: Vec<SVCB>) -> (NameServerConfig, Asked) {
    designating_at(HERE, designated).unwrap()
}

fn designating_at(ip: IpAddr, designated: Vec<SVCB>) -> io::Result<(NameServerConfig, Asked)> {
    plain_at(ip, move |query| {
        let question = &query.queries[0];
        let answers = if question.query_type() == RecordType::SVCB {
            designated
                .iter()
                .map(|d| record(ASKED, d.clone()))
                .collect()
        } else {
            Vec::new()
        };
        Some(reply(query, ResponseCode::NoError, answers))
    })
}

fn network(resolvers: Vec<NameServerConfig>) -> Network {
    Network {
        resolvers,
        ..Network::default()
    }
}

fn keeper(resolver: NameServerConfig) -> Arc<Keeper> {
    Arc::new(Keeper::new(move || network(vec![resolver.clone()])))
}

fn found(designated: Vec<SVCB>) -> Now {
    keeper(designating(designated).0).standing().now.clone()
}

fn encrypted(over: Over) -> Now {
    Now::Encrypted {
        resolver: HERE,
        over,
    }
}

/// What `keeper`'s network answers for a name.
fn lookup_through(keeper: &Arc<Keeper>) -> Result<Vec<SocketAddr>, (Unanswered, io::Error)> {
    ask(keeper.standing().resolver(), "imap.example.com.", 993)
}

/// §4.2: a server whose certificate has the resolver's address is used, by
/// each protocol, and later lookups go to it.
#[test]
fn a_server_that_proves_itself_is_used() {
    let cert = leaf(&["doh.example", "127.0.0.1"]);
    let quic = Quic::new(&cert);
    let (https, requests) = https(&cert);
    for (over, params) in [
        (
            Over::Quic,
            vec![alpn(&["doq"]), port(quic.port), hint(HERE)],
        ),
        (
            Over::Tls,
            vec![alpn(&["dot"]), port(tls(&cert)), hint(HERE)],
        ),
        (
            Over::Https,
            vec![alpn(&["h2"]), port(https), hint(HERE), dohpath("/q{?dns}")],
        ),
    ] {
        let (resolver, asked) = designating(vec![svcb(1, "doh.example.", params)]);
        let keeper = keeper(resolver);
        assert_eq!(keeper.now(), None);
        assert_eq!(keeper.standing().now, encrypted(over));
        assert_eq!(keeper.now(), Some(encrypted(over)));
        assert_eq!(
            lookup_through(&keeper).unwrap(),
            vec![SocketAddr::new(FOUND, 993)]
        );
        // The network's resolver is asked of itself and its server only,
        // never for its own zone's addresses (§4).
        for (name, kind) in asked.lock().unwrap().iter() {
            match kind {
                RecordType::SVCB => assert_eq!(name, ASKED),
                _ => assert_eq!(name, "doh.example."),
            }
        }
    }
    // §6.3: no name in TLS, and the address as the URI's host.
    assert!(quic.shown.lock().unwrap().iter().all(Option::is_none));
    let requests = requests.lock().unwrap();
    assert!(!requests.is_empty());
    assert!(
        requests
            .iter()
            .all(|r| *r == (format!("127.0.0.1:{https}"), "/q".to_owned())),
        "{requests:?}"
    );
}

/// §4.2: a certificate without the resolver's address, or from nobody
/// trusted, isn't enough, wherever the server is. Its name isn't either.
#[test]
fn a_server_that_doesnt_prove_itself_is_refused() {
    let named = leaf(&["dot.example"]);
    let elsewhere = leaf(&["dot.example", "192.0.2.53"]);
    let untrusted = make("dot", &["127.0.0.1"], false, None, -1, 30);
    let expired = make("dot", &["127.0.0.1"], false, Some(authority()), -20, -1);
    for cert in [&named, &elsewhere, &untrusted, &expired] {
        let quic = Quic::new(cert);
        let over_quic = vec![alpn(&["doq"]), port(quic.port), hint(HERE)];
        assert_eq!(
            found(vec![svcb(1, "dot.example.", over_quic)]),
            Now::Unverified
        );
        assert!(quic.heard.lock().unwrap().is_empty());
        let over_tls = vec![alpn(&["dot"]), port(tls(cert)), hint(HERE)];
        assert_eq!(
            found(vec![svcb(1, "dot.example.", over_tls)]),
            Now::Unverified
        );
    }
}

/// An IPv6 resolver's DNS over HTTPS server: its address is the name in the
/// certificate as it is, and the URI's host in brackets.
#[test]
fn an_ipv6_resolvers_https_server_is_used() {
    let ip: IpAddr = "2001:db8::53".parse().unwrap();
    let (at, requests) = https(&leaf(&["2001:db8::53"]));
    let connection = Over::Https.connection(&Arc::from(ip.to_string()), "/q", at);
    let server = NameServerConfig::new(HERE, true, vec![connection]);
    let resolver = build_shared((
        ResolverConfig::from_name_servers(vec![server]),
        ResolverOpts::default(),
    ));
    assert!(ask(resolver, "imap.example.com.", 993).is_ok());
    let expected = (format!("[2001:db8::53]:{at}"), "/q".to_owned());
    let requests = requests.lock().unwrap();
    assert!(requests.iter().all(|r| *r == expected), "{requests:?}");
}

/// The same, discovered; on a computer that has IPv6.
#[test]
fn an_ipv6_resolver_designates_an_https_server() {
    let ip = IpAddr::V6(std::net::Ipv6Addr::LOCALHOST);
    let (at, requests) = https(&leaf(&["::1"]));
    let params = vec![alpn(&["h2"]), port(at), hint(HERE), dohpath("/q{?dns}")];
    let Ok((resolver, _)) = designating_at(ip, vec![svcb(1, "doh.example.", params)]) else {
        return;
    };
    let over = Over::Https;
    let now = Now::Encrypted { resolver: ip, over };
    assert_eq!(keeper(resolver).standing().now, now);
    assert_eq!(requests.lock().unwrap()[0].0, format!("[::1]:{at}"));
}

/// §3: the next server is tried where the preferred one fails.
#[test]
fn servers_are_tried_in_order() {
    let good = Quic::new(&leaf(&["127.0.0.1"]));
    let bad = Quic::new(&leaf(&["dot.example"]));
    let at = |server: &Quic| vec![alpn(&["doq"]), port(server.port), hint(HERE)];
    let (resolver, _) = designating(vec![
        svcb(9, "good.example.", at(&good)),
        svcb(1, "bad.example.", at(&bad)),
    ]);
    assert_eq!(keeper(resolver).standing().now, encrypted(Over::Quic));
    assert_eq!(bad.heard.lock().unwrap().len(), 0);
    assert!(!good.heard.lock().unwrap().is_empty());
}

/// A server nothing is heard from holds up neither the others nor the
/// lookups waiting.
#[test]
fn servers_that_dont_answer_are_not_waited_for_in_turn() {
    let good = Quic::new(&leaf(&["127.0.0.1"]));
    let silent = std::net::UdpSocket::bind((HERE, 0)).unwrap();
    let at = |at: u16| vec![alpn(&["doq"]), port(at), hint(HERE)];
    let silent = silent.local_addr().unwrap().port();
    let mut offered: Vec<SVCB> = (1..=5)
        .map(|priority| svcb(priority, "silent.example.", at(silent)))
        .collect();
    let begun = web_time::Instant::now();
    assert_eq!(found(offered.clone()), Now::Unverified);
    offered.push(svcb(9, "good.example.", at(good.port)));
    assert_eq!(found(offered), encrypted(Over::Quic));
    // Each would take 2.5 seconds.
    assert!(begun.elapsed() < Duration::from_secs(8));
}

#[test]
fn a_preferred_server_is_waited_for_a_little() {
    let run = |delays: Vec<(u64, Option<&'static str>)>| {
        let asked = delays.into_iter().map(|(delay, proof)| async move {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            proof.map_or(Proof::Refused, Proof::Given)
        });
        crate::sync::shared_runtime()
            .unwrap()
            .block_on(preferred(asked))
    };
    let (one, two, three) = (Some("one"), Some("two"), Some("three"));
    assert_eq!(run(vec![(50, one), (0, two), (0, three)]), Ok("one"));
    assert_eq!(run(vec![(60_000, one), (50, two), (0, three)]), Ok("two"));
    // The third, late, doesn't take the second's place.
    assert_eq!(run(vec![(60_000, one), (0, two), (50, three)]), Ok("two"));
    assert_eq!(run(vec![(0, None), (0, None), (50, three)]), Ok("three"));
    // Refused, which counts for longer than nobody answering in time.
    assert_eq!(run(vec![(0, None), (0, None)]), Err(false));
    assert_eq!(run(vec![(0, None), (60_000, two)]), Err(true));
    assert_eq!(run(Vec::new()), Err(false));
}

/// The first lookup finds the work done, or under way.
#[test]
fn the_network_is_looked_into_before_anything_is_looked_up() {
    let quic = Quic::new(&leaf(&["127.0.0.1"]));
    let at = vec![alpn(&["doq"]), port(quic.port), hint(HERE)];
    let active = |choice| {
        let (resolver, asked) = designating(vec![svcb(1, "r.example.", at.clone())]);
        let active = Arc::new(Active {
            json: String::new(),
            choice,
            resolver: OnceLock::new(),
            network: keeper(resolver),
        });
        (active, asked)
    };
    let (chosen, _) = active(network_choice());
    get_ready(chosen.clone());
    let waited = web_time::Instant::now();
    while chosen.network.now().is_none() {
        assert!(waited.elapsed() < Duration::from_secs(10));
        crate::sys::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(chosen.network.now(), Some(encrypted(Over::Quic)));
    let (off, asked) = active(Choice::default());
    get_ready(off.clone());
    crate::sys::thread::sleep(Duration::from_millis(100));
    assert!(asked.lock().unwrap().is_empty());
}

/// Nothing there, no such name, an answer that isn't one, and silence.
#[test]
fn nothing_offered_leaves_the_systems_resolver() {
    let missing = plain(|q| Some(reply(q, ResponseCode::NXDomain, Vec::new())));
    let empty = plain(|q| Some(reply(q, ResponseCode::NoError, Vec::new())));
    let refused = plain(|q| Some(reply(q, ResponseCode::Refused, Vec::new())));
    // An `alpn` whose id runs past its end.
    let malformed = plain(|q| {
        let data = [&[0, 1, 0][..], &[0, 1, 0, 2, 9, b'x']].concat();
        let answer = RData::Unknown {
            code: RecordType::Unknown(64),
            rdata: NULL::with(data),
        };
        let answer = Record::from_rdata(name(ASKED), 300, answer);
        Some(reply(q, ResponseCode::NoError, vec![answer]))
    });
    let silent = plain(|_| None);
    for (resolver, _) in [missing, empty, refused, malformed, silent] {
        let system = ResolverConfig::from_name_servers(vec![resolver.clone()]);
        let keeper = Arc::new(Keeper::new(move || Network {
            system: Some((system.clone(), ResolverOpts::default())),
            ..network(vec![resolver.clone()])
        }));
        let standing = keeper.standing();
        assert_eq!(standing.now, Now::NotOffered);
        assert!(!standing.encrypted());
        let (config, _) = standing.config().unwrap();
        assert!(matches!(
            config.name_servers[0].connections[0].protocol,
            hickory_resolver::config::ProtocolConfig::Udp
        ));
    }
}

fn offers(records: Vec<SVCB>) -> Vec<Offer> {
    let records: Vec<(String, SVCB)> = records
        .into_iter()
        .map(|r| ("_dns.resolver.arpa".to_owned(), r))
        .collect();
    match read(&records) {
        Records::Offers(offers) => offers,
        Records::Alias(name) => panic!("an alias to {name}"),
    }
}

#[test]
fn records_are_read_as_the_rfcs_have_them() {
    let ways = |params| -> Vec<(Over, u16)> {
        offers(vec![svcb(1, "r.example.", params)])
            .iter()
            .map(|o| (o.over, o.port))
            .collect()
    };
    // RFC 9461 §4.2's default ports, and §7's example.
    assert_eq!(
        ways(vec![alpn(&["dot", "doq", "h2", "h3"]), dohpath("/q{?dns}")]),
        [(Over::Https, 443), (Over::Tls, 853), (Over::Quic, 853)]
    );
    assert_eq!(ways(vec![alpn(&["dot"]), port(8530)]), [(Over::Tls, 8530)]);
    // §4.1: no protocol, none spoken here, and HTTP without its path.
    assert_eq!(ways(vec![port(853)]), []);
    assert_eq!(ways(vec![alpn(&["h3", "foo"]), dohpath("/q{?dns}")]), []);
    assert_eq!(ways(vec![alpn(&["h2"])]), []);
    // Ports other services listen on (§4.2).
    for other in [0, 22, 25, 53, 993, 6667] {
        assert_eq!(ways(vec![alpn(&["dot", "doq"]), port(other)]), []);
    }
    // RFC 9460 §8: known, there, or the record isn't used.
    assert_eq!(
        ways(vec![mandatory(&[1, 3]), alpn(&["dot"]), port(853)]).len(),
        1
    );
    assert_eq!(ways(vec![mandatory(&[1, 3]), alpn(&["dot"])]), []);
    for unknown in [5, 9, 65_400] {
        let params = vec![
            mandatory(&[unknown]),
            alpn(&["dot"]),
            (
                SvcParamKey::from(unknown),
                SvcParamValue::Unknown(Unknown(vec![1])),
            ),
        ];
        assert_eq!(ways(params), [], "{unknown}");
    }
    // An unknown key that isn't mandatory is passed over; the other records
    // stand (RFC 9462 §3).
    let mut unknown = vec![alpn(&["dot"])];
    unknown.push((
        SvcParamKey::Unknown(9),
        SvcParamValue::Unknown(Unknown(vec![1])),
    ));
    let targets: Vec<String> = offers(vec![
        svcb(3, "c.example.", vec![alpn(&["dot"])]),
        svcb(1, "a.example.", vec![mandatory(&[9]), alpn(&["dot"])]),
        svcb(2, "b.example.", unknown),
    ])
    .into_iter()
    .map(|o| o.target)
    .collect();
    assert_eq!(targets, ["b.example", "c.example"]);
    // RFC 9462 §4: a server is named, and not after the zone itself.
    for target in [".", "resolver.arpa.", "x.Resolver.ARPA."] {
        let record = svcb(1, target, vec![alpn(&["dot"]), hint(HERE)]);
        assert_eq!(offers(vec![record]), []);
    }
    // However many there are.
    let many = (0..500)
        .map(|i| {
            svcb(
                i + 1,
                &format!("r{i}.example."),
                vec![alpn(&["dot", "doq"])],
            )
        })
        .collect();
    assert_eq!(offers(many).len(), 6);
}

#[test]
fn doh_paths_are_expanded_for_post() {
    let path = |template: &str| post_path(template.as_bytes());
    assert_eq!(path("/dns-query{?dns}").as_deref(), Some("/dns-query"));
    assert_eq!(path("/{+dns}/q").as_deref(), Some("//q"));
    assert_eq!(path("/q?a=b{&x,dns}").as_deref(), Some("/q?a=b"));
    for bad in [
        "",
        "/dns-query",
        "/q{?name}",
        "/q{?dns",
        "/q}{?dns}",
        "https://evil.example/q{?dns}",
        "/q#x{?dns}",
        "/q\r\nx: y{?dns}",
        "/é{?dns}",
    ] {
        assert_eq!(path(bad), None, "{bad:?}");
    }
    assert_eq!(post_path(b"/\xff{?dns}"), None);
    assert_eq!(path(&format!("/{}{{?dns}}", "x".repeat(600))), None);
}

/// RFC 9460 §2.4.2, and addresses that come along (RFC 9462 §4).
#[test]
fn aliases_are_followed_and_loops_end() {
    let quic = Quic::new(&leaf(&["127.0.0.1"]));
    let port_of = quic.port;
    let (resolver, asked) = plain(move |query| {
        let owner = query.queries[0].name().to_ascii();
        let mut answer = reply(query, ResponseCode::NoError, Vec::new());
        if owner == ASKED {
            let alias = svcb(0, "_dns.isp.example.", Vec::new());
            answer.answers = vec![record(ASKED, alias)];
        } else if query.queries[0].query_type() == RecordType::SVCB {
            let server = svcb(1, "doq.isp.example.", vec![alpn(&["doq"]), port(port_of)]);
            answer.answers = vec![record(&owner, server)];
            answer.additionals = vec![Record::from_rdata(
                name("doq.isp.example."),
                300,
                RData::A("127.0.0.1".parse().unwrap()),
            )];
        }
        Some(answer)
    });
    assert_eq!(keeper(resolver).standing().now, encrypted(Over::Quic));
    // The address that came along spared asking for it.
    assert!(
        asked
            .lock()
            .unwrap()
            .iter()
            .all(|(_, k)| *k == RecordType::SVCB)
    );

    let (looping, asked) = plain(|query| {
        let owner = query.queries[0].name().to_ascii();
        let next = if owner == "_dns.a.example." {
            "_dns.b.example."
        } else {
            "_dns.a.example."
        };
        let alias = record(&owner, svcb(0, next, Vec::new()));
        Some(reply(query, ResponseCode::NoError, vec![alias]))
    });
    assert_eq!(keeper(looping).standing().now, Now::NotOffered);
    assert!(asked.lock().unwrap().len() <= svcb::MAX_ALIASES + 1);
}

/// §4.1: a designation stands for the resolver that made it, not for
/// another the system asks.
#[test]
fn every_resolver_has_to_have_one() {
    let quic = Quic::new(&leaf(&["127.0.0.1"]));
    let at = vec![alpn(&["doq"]), port(quic.port), hint(HERE)];
    let (one, _) = designating(vec![svcb(1, "r.example.", at.clone())]);
    let (two, _) = designating(vec![svcb(1, "r.example.", at)]);
    let (none, _) = designating(Vec::new());
    let now = |resolvers: Vec<NameServerConfig>| {
        Arc::new(Keeper::new(move || network(resolvers.clone())))
            .standing()
            .now
            .clone()
    };
    assert_eq!(now(vec![one.clone(), two]), encrypted(Over::Quic));
    assert_eq!(now(vec![one.clone(), none]), Now::NotOffered);
    assert_eq!(now(Vec::new()), Now::NotOffered);
    assert_eq!(now(vec![one; 9]), Now::NotOffered);
}

/// §4.1.1: looked for again on another network, even with a resolver at
/// the same address; when the records expire; and when the server is gone.
#[test]
fn whats_found_is_let_go_in_time() {
    let quic = Quic::new(&leaf(&["127.0.0.1"]));
    let at = vec![alpn(&["doq"]), port(quic.port), hint(HERE)];
    let (offering, asked) = designating(vec![svcb(1, "r.example.", at)]);
    let here = Arc::new(Mutex::new(Network {
        from: vec!["192.0.2.10".parse().unwrap()],
        ..network(vec![offering.clone()])
    }));
    let seen = here.clone();
    let keeper = Arc::new(Keeper::new(move || seen.lock().unwrap().clone()));
    let times = || {
        let asked = asked.lock().unwrap();
        asked.iter().filter(|(name, _)| name == ASKED).count()
    };
    let first = keeper.standing();
    assert!(Arc::ptr_eq(&first, &keeper.standing()));
    keeper.look_again();
    assert!(Arc::ptr_eq(&first, &keeper.standing()));
    assert_eq!(times(), 1);

    let built_for = generation();
    here.lock().unwrap().from = vec!["198.51.100.4".parse().unwrap()];
    keeper.look_again();
    assert!(keeper.kept().is_none());
    assert_ne!(generation(), built_for);
    assert!(!Arc::ptr_eq(&first, &keeper.standing()));
    assert_eq!(times(), 2);

    // The same addresses behind another router, once both are known.
    let behind = |router: Option<&str>| {
        here.lock().unwrap().router = router.map(str::to_owned);
        keeper.look_again();
        keeper.kept().is_some()
    };
    assert!(behind(Some("aa:00:00:00:00:01")));
    keeper.failed(&keeper.standing());
    keeper.standing();
    assert_eq!(times(), 3);
    assert!(behind(None));
    assert!(behind(Some("aa:00:00:00:00:01")));
    assert!(!behind(Some("aa:00:00:00:00:02")));
    keeper.standing();
    assert_eq!(times(), 4);

    // Expired: still used while it's renewed.
    keeper.expire();
    assert!(keeper.standing().encrypted());
    let waited = web_time::Instant::now();
    while times() < 5 {
        assert!(waited.elapsed() < Duration::from_secs(10));
        crate::sys::thread::sleep(Duration::from_millis(20));
    }

    quic.stop();
    let (how, _) = lookup_through(&keeper).unwrap_err();
    assert_eq!(how, Unanswered::NoReply);
    let gone = keeper.standing();
    keeper.failed(&gone);
    assert_eq!(keeper.now(), None);
    assert_eq!(keeper.standing().now, Now::Unverified);
}

/// A lookup itself goes to the designated server, and notices when it's
/// gone: only then is the system asked (what it says doesn't matter here).
#[test]
fn a_lookup_gives_way_only_once_the_server_is_gone() {
    let quic = Quic::new(&leaf(&["127.0.0.1"]));
    let at = vec![alpn(&["doq"]), port(quic.port), hint(HERE)];
    let active = Active {
        json: String::new(),
        choice: network_choice(),
        resolver: OnceLock::new(),
        network: keeper(designating(vec![svcb(1, "r.example.", at)]).0),
    };
    let found = lookup_as(Some(&active), "imap.example.com", 993).unwrap();
    assert_eq!(found, vec![SocketAddr::new(FOUND, 993)]);
    assert_eq!(active.network.now(), Some(encrypted(Over::Quic)));
    quic.stop();
    let _ = lookup_as(Some(&active), "smtp.example.com", 465);
    assert_eq!(active.network.now(), Some(Now::Unverified));
}

fn network_choice() -> Choice {
    Choice {
        service: Doh::Network,
        ..Choice::default()
    }
}

/// A resolver on this computer can't be verified; systemd-resolved's names
/// the servers it asks.
#[test]
fn resolvers_on_this_computer_are_looked_past_where_they_say() {
    let at = |ips: &[&str]| -> Vec<NameServerConfig> {
        ips.iter()
            .map(|ip| NameServerConfig::udp_and_tcp(ip.parse().unwrap()))
            .collect()
    };
    let ips = |(servers, local): (Vec<NameServerConfig>, bool)| {
        let ips: Vec<String> = servers.iter().map(|s| s.ip.to_string()).collect();
        (ips.join(" "), local)
    };
    let uplinks = || at(&["9.9.9.9", "2620:fe::fe"]);
    let unasked = || panic!("not systemd-resolved's");
    assert_eq!(
        ips(asked(at(&["192.0.2.1"]), unasked)),
        ("192.0.2.1".into(), false)
    );
    assert_eq!(
        ips(asked(at(&["127.0.0.53"]), uplinks)),
        ("9.9.9.9 2620:fe::fe".into(), false)
    );
    assert_eq!(ips(asked(at(&["127.0.0.53"]), Vec::new)), ("".into(), true));
    assert_eq!(
        ips(asked(at(&["127.0.0.53"]), || at(&["127.0.0.1"]))),
        ("".into(), true)
    );
    for local in [&["127.0.0.1"][..], &["::1"], &["192.0.2.1", "127.0.0.1"]] {
        assert_eq!(ips(asked(at(local), unasked)), ("".into(), true));
    }
    let keeper = Arc::new(Keeper::new(|| Network {
        local: true,
        ..Network::default()
    }));
    assert_eq!(keeper.standing().now, Now::Local);
}

/// §4, §6.4: the zone is the resolver's own; nothing in it is a server's
/// name, whoever is asked.
#[test]
fn the_zones_names_arent_looked_up() {
    let quad9 = Active::new(r#"{"service":"quad9"}"#);
    for host in ["resolver.arpa", "_dns.Resolver.Arpa."] {
        assert!(lookup_as(None, host, 443).is_err());
        assert!(lookup_as(Some(&quad9), host, 443).is_err());
        assert!(!svcb::asked_about(host));
    }
    assert!(!describes_resolvers("notresolver.arpa"));
}
