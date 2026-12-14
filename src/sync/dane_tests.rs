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
    let Policy::Match(found) = policy("secure.policy.test", port) else {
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
    let Policy::Match(first) = policy(host, port) else {
        panic!("matched");
    };
    assert!(first.needs_pkix() && !first.authenticates());
    give(
        host,
        port,
        answer(host, port, vec![record(2)], Validation::Secure),
    );
    let Policy::Match(kept) = policy(host, port) else {
        panic!("matched");
    };
    assert_eq!(kept.records[0].tlsa.usage, 1, "kept");
    forget(host, port);
    let Policy::Match(fresh) = policy(host, port) else {
        panic!("matched");
    };
    assert_eq!(fresh.records[0].tlsa.usage, 2, "looked up again");
}
