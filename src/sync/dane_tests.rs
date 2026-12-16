//! What a server's TLSA answer asks of its connections (`policy`), and
//! how long it is kept.
use super::*;

fn answer(host: &str, port: u16, records: Vec<Record>, validation: Validation) -> Answer {
    Answer {
        name: format!("_{port}._tcp.{host}."),
        records,
        validation,
    }
}

fn record(usage: u8) -> Record {
    Record {
        tlsa: Tlsa {
            usage,
            selector: 1,
            matching: 1,
        },
        data: vec![7; 32],
    }
}

fn give(host: &str, port: u16, given: Answer) {
    let mut fake = FAKE.lock().unwrap_or_else(|e| e.into_inner());
    fake.retain(|(h, p, _)| !(h == host && *p == port));
    fake.push((host.to_owned(), port, given));
}

#[test]
fn dane_applies_only_to_names_in_public_zones() {
    for host in [
        "",
        "localhost",
        "nas",
        "127.0.0.1",
        "::1",
        "printer.local",
        "mail.home.arpa",
        "box.localhost",
        "abcdefghijklmnop.onion",
        "db.internal",
    ] {
        assert!(!applies(host), "{host}");
    }
    assert!(applies("mail.example.com"));
    assert!(applies("imap.example.org"));
}

/// RFC 6698 §4.1 and RFC 7671 §4: records count only when DNSSEC vouches
/// for them; bogus ones refuse; none, unsigned ones and unusable ones
/// leave the usual verification.
#[test]
fn answers_become_policies() {
    let port = 993;
    let cases = [
        ("secure.policy.test", vec![record(3)], Validation::Secure),
        ("bogus.policy.test", vec![], Validation::Bogus),
        (
            "unsigned.policy.test",
            vec![record(3)],
            Validation::Insecure,
        ),
        ("none.policy.test", vec![], Validation::Secure),
        ("unusable.policy.test", vec![record(9)], Validation::Secure),
    ];
    for (host, records, validation) in cases {
        give(host, port, answer(host, port, records, validation));
    }
    let Policy::Match { answer: found, .. } = policy("secure.policy.test", port) else {
        panic!("secure records are matched");
    };
    assert!(found.authenticates() && !found.needs_pkix());
    assert!(matches!(policy("bogus.policy.test", port), Policy::Bogus));
    for host in [
        "unsigned.policy.test",
        "none.policy.test",
        "unusable.policy.test",
        "unknown.policy.test",
    ] {
        assert!(matches!(policy(host, port), Policy::Usual), "{host}");
    }
    // Another port is another server.
    assert!(matches!(policy("secure.policy.test", 465), Policy::Usual));
}

/// What was looked up is kept, so connections don't each wait on DNS; a
/// mismatch forgets it, so new records are read at once.
#[test]
fn answers_are_kept_until_forgotten() {
    let (host, port) = ("kept.policy.test", 587);
    give(
        host,
        port,
        answer(host, port, vec![record(1)], Validation::Secure),
    );
    let Policy::Match { answer: first, .. } = policy(host, port) else {
        panic!("matched");
    };
    assert!(first.needs_pkix() && !first.authenticates());
    give(
        host,
        port,
        answer(host, port, vec![record(2)], Validation::Secure),
    );
    let Policy::Match { answer: kept, .. } = policy(host, port) else {
        panic!("matched");
    };
    assert_eq!(kept.records[0].tlsa.usage, 1, "kept");
    forget(host, port);
    let Policy::Match { answer: fresh, .. } = policy(host, port) else {
        panic!("matched");
    };
    assert_eq!(fresh.records[0].tlsa.usage, 2, "looked up again");
}

fn lead(host: &str, target: &str) {
    let mut fake = FAKE_CNAMES.lock().unwrap_or_else(|e| e.into_inner());
    fake.retain(|(h, _)| h != host);
    fake.push((host.to_owned(), target.to_owned()));
}

/// RFC 7671 §7: where a name's signed CNAMEs lead elsewhere, the records
/// there come first, and the certificate may be for either name; with
/// none usable there, the records at the name itself.
#[test]
fn cnames_lead_to_the_records_of_where_they_go() {
    let port = 443;
    lead("dav.cname.test", "host.provider.test");
    give(
        "host.provider.test",
        port,
        answer(
            "host.provider.test",
            port,
            vec![record(2)],
            Validation::Secure,
        ),
    );
    give(
        "dav.cname.test",
        port,
        answer("dav.cname.test", port, vec![record(3)], Validation::Secure),
    );
    let Policy::Match {
        answer: found,
        names,
    } = policy("dav.cname.test", port)
    else {
        panic!("matched");
    };
    assert_eq!(found.name, "_443._tcp.host.provider.test.");
    assert_eq!(&*names, ["dav.cname.test", "host.provider.test"]);
    // Nothing usable where it leads: the name's own.
    lead("own.cname.test", "nothing.provider.test");
    give(
        "own.cname.test",
        port,
        answer("own.cname.test", port, vec![record(3)], Validation::Secure),
    );
    let Policy::Match {
        answer: found,
        names,
    } = policy("own.cname.test", port)
    else {
        panic!("matched");
    };
    assert_eq!(found.name, "_443._tcp.own.cname.test.");
    assert_eq!(&*names, ["own.cname.test"]);
    // Bogus where it leads: refused.
    lead("bad.cname.test", "bogus.provider.test");
    give(
        "bogus.provider.test",
        port,
        answer("bogus.provider.test", port, vec![], Validation::Bogus),
    );
    assert!(matches!(policy("bad.cname.test", port), Policy::Bogus));
    // A CNAME to a local name isn't followed.
    lead("local.cname.test", "nas.local");
    give(
        "nas.local",
        port,
        answer("nas.local", port, vec![record(3)], Validation::Secure),
    );
    assert!(matches!(policy("local.cname.test", port), Policy::Usual));
}

/// The chain followed only where every link is signed, never further than
/// `MOST_CNAMES` (nor round a loop).
#[test]
fn cname_chains_are_followed_only_where_signed() {
    use crate::sync::auth::follow_cnames;
    let link =
        |owner: &str, target: &str, secure: bool| (owner.to_owned(), target.to_owned(), secure);
    assert_eq!(
        follow_cnames(
            "A.example.com.",
            &[
                link("b.example.net.", "c.example.org.", true),
                link("a.example.com.", "b.example.net.", true),
            ]
        )
        .as_deref(),
        Some("c.example.org")
    );
    assert_eq!(follow_cnames("a.example.com", &[]), None);
    assert_eq!(
        follow_cnames(
            "a.example.com",
            &[
                link("a.example.com.", "b.example.net.", true),
                link("b.example.net.", "c.example.org.", false),
            ]
        ),
        None
    );
    assert_eq!(
        follow_cnames(
            "a.example.com",
            &[
                link("a.example.com.", "b.example.net.", true),
                link("b.example.net.", "a.example.com.", true),
            ]
        ),
        None
    );
}
