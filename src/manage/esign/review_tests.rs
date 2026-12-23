//! Certificates and documents made up to be judged better than they are.
use super::testing::{World, agreement, service, stamped, xades};
use super::*;
use crate::manage::smime::testing::{DAY, Kind, Party, TIMESTAMPING};

const LISTED: &str = "http://crl.example.org/listed.crl";
const SUB: &str = "http://crl.example.org/sub.crl";
/// 1 June 2026.
const NOW: i64 = 1_780_315_200;
/// QcCompliance, QcSSCD, and QcType for signatures (EN 319 412-5).
fn qualified() -> (&'static str, bool, Vec<u8>) {
    let tlv = |tag: u8, body: &[u8]| [&[tag, body.len() as u8], body].concat();
    let qcs = |last: &[u8]| tlv(6, &[&[0x04, 0x00, 0x8e, 0x46, 0x01], last].concat());
    let statements = [
        tlv(0x30, &qcs(&[1])),
        tlv(0x30, &qcs(&[4])),
        tlv(0x30, &[qcs(&[6]), tlv(0x30, &qcs(&[6, 1]))].concat()),
    ];
    ("1.3.6.1.5.5.7.1.3", false, tlv(0x30, &statements.concat()))
}

fn authority(lists: &'static [&'static str]) -> Kind<'static> {
    Kind {
        authority: true,
        lists,
        ..Kind::default()
    }
}

/// The signer is issued by an authority under the listed one, which was
/// revoked. The file doesn't carry the listed one: the list has it.
#[test]
fn every_authority_up_to_the_listed_one_is_asked_about() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let sub = Party::new("Sub CA", Some(&listed), &authority(&[LISTED]));
    let ana = Party::new(
        "Ana",
        Some(&sub),
        &Kind {
            lists: &[SUB],
            more: vec![qualified()],
            ..Kind::default()
        },
    );
    let file = agreement(&ana, &[&ana.certificate, &sub.certificate]);
    let world = |revoked: &[(&X509, i64)]| {
        World::new(
            &[service("CA/QC", &listed.certificate)],
            &[
                (LISTED, listed.list(NOW - DAY, revoked, &[])),
                (SUB, sub.list(NOW - DAY, &[], &[])),
            ],
        )
    };
    let good = world(&[]).ask(&file, NOW).signatures.remove(0);
    assert_eq!(good.integrity, Integrity::Intact);
    assert_eq!(good.revocation, Revocation::Good);
    let bad = world(&[(&sub.certificate, NOW - 100 * DAY)])
        .ask(&file, NOW)
        .signatures
        .remove(0);
    assert_eq!(bad.revocation, Revocation::Revoked);
    assert!(!matches!(
        bad.qualified,
        Qualified::Signature | Qualified::CertificateOnly
    ));
}

/// An authority with the genuine one's name and key, long ended and signed
/// by nobody, put first in the file: OpenSSL passes it over, and whoever
/// looks for an issuer by name and key alone stops there.
#[test]
fn an_authority_made_up_beside_the_genuine_one_doesnt_end_the_chain() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let sub = Party::new("Sub CA", Some(&listed), &authority(&[LISTED]));
    let impostor = Party::new("Listed CA", None, &authority(&[]));
    let fake = Party::new(
        "Sub CA",
        Some(&impostor),
        &Kind {
            from: 900_000_000,
            to: 1_000_000_000,
            key: Some(sub.key.clone()),
            ..authority(&[])
        },
    );
    let ana = Party::new(
        "Ana",
        Some(&sub),
        &Kind {
            lists: &[SUB],
            more: vec![qualified()],
            ..Kind::default()
        },
    );
    let certificates = [&ana, &fake, &sub, &listed].map(|p| &p.certificate);
    let file = agreement(&ana, &certificates);
    let world = World::new(
        &[service("CA/QC", &listed.certificate)],
        &[
            (
                LISTED,
                listed.list(NOW - DAY, &[(&sub.certificate, NOW - 100 * DAY)], &[]),
            ),
            (SUB, sub.list(NOW - DAY, &[], &[])),
        ],
    );
    let s = world.ask(&file, NOW).signatures.remove(0);
    assert_eq!(s.revocation, Revocation::Revoked);
}

/// More authorities than are asked about, one above the other: not known,
/// whatever the first few say.
#[test]
fn a_chain_too_long_to_ask_about_isnt_good() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let mut chain = vec![listed.clone()];
    let mut answers = vec![(LISTED, listed.list(NOW - DAY, &[], &[]))];
    for i in 0..12 {
        let above = chain.last().unwrap();
        let url: &'static str = Box::leak(format!("http://crl.example.org/{i}.crl").into());
        let of_above = answers.last().unwrap().0;
        let lists: &'static [&'static str] = Box::leak(Box::new([of_above]));
        let next = Party::new(&format!("Sub CA {i}"), Some(above), &authority(lists));
        answers.push((url, next.list(NOW - DAY, &[], &[])));
        chain.push(next);
    }
    let lists = [answers.last().unwrap().0];
    let ana = Party::new(
        "Ana",
        chain.last(),
        &Kind {
            lists: &lists,
            ..Kind::default()
        },
    );
    let mut certificates = vec![&ana.certificate];
    certificates.extend(chain.iter().map(|p| &p.certificate));
    let file = agreement(&ana, &certificates);
    let world = World::new(&[service("CA/QC", &listed.certificate)], &answers);
    let s = world.ask(&file, NOW).signatures.remove(0);
    assert!(matches!(s.revocation, Revocation::Unknown(_)), "{s:?}");
}

/// RFC 5280 §3.3: a list may leave out certificates that have ended, so one
/// that was revoked before isn't in it any more. A timestamp shows the
/// signature to be from before it ended, not from before it was revoked.
#[test]
fn a_list_from_after_a_certificate_ended_doesnt_clear_it() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let clock = Party::new(
        "Clock",
        None,
        &Kind {
            purposes: &[TIMESTAMPING],
            ..Kind::default()
        },
    );
    let ended = NOW - 100 * DAY;
    let ana = Party::new(
        "Ana",
        Some(&listed),
        &Kind {
            to: ended,
            lists: &[LISTED],
            more: vec![qualified()],
            ..Kind::default()
        },
    );
    let file = stamped(&xades(&ana, &[&ana.certificate]), &clock, ended - 50 * DAY);
    let ask = |list: Vec<u8>| {
        let services = [
            service("CA/QC", &listed.certificate),
            service("TSA/QTST", &clock.certificate),
        ];
        let s = World::new(&services, &[(LISTED, list)])
            .ask(&file, NOW)
            .signatures
            .remove(0);
        assert!(s.stamp.as_ref().unwrap().proven);
        assert_eq!((s.integrity, s.fault), (Integrity::Intact, None));
        assert_eq!(s.qualified == Qualified::Signature, s.revocation.settled());
        s.revocation
    };
    let dropped = ask(listed.list(NOW - DAY, &[], &[]));
    assert!(matches!(dropped, Revocation::Unknown(_)), "{dropped:?}");
    // It says it keeps those that ended since (X.509 §9.5.2.8), or not as
    // far back.
    let keeps = |since: i64| {
        let since = crate::manage::smime::testing::time(since);
        ask(listed.list(NOW - DAY, &[], &[("2.5.29.60", &since)]))
    };
    assert!(keeps(ended - DAY).settled());
    assert!(matches!(keeps(ended + DAY), Revocation::Unknown(_)));
    // One still naming it is as good as ever.
    let named = [(&ana.certificate, ended - 60 * DAY)];
    assert_eq!(
        ask(listed.list(NOW - DAY, &named, &[])),
        Revocation::Revoked
    );
}

/// The same for a timestamping authority under a listed one.
#[test]
fn a_timestamp_isnt_proven_by_a_list_that_dropped_its_maker() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let ended = NOW - 100 * DAY;
    let clock = Party::new(
        "Clock",
        Some(&listed),
        &Kind {
            to: ended,
            purposes: &[TIMESTAMPING],
            lists: &[LISTED],
            ..Kind::default()
        },
    );
    let ana = Party::new("Ana", None, &Kind::default());
    let file = stamped(&xades(&ana, &[&ana.certificate]), &clock, ended - DAY);
    let world = World::new(
        &[service("TSA/QTST", &listed.certificate)],
        &[(LISTED, listed.list(NOW - DAY, &[], &[]))],
    );
    let s = world.ask(&file, NOW).signatures.remove(0);
    assert!(!s.stamp.unwrap().proven);
}

/// A signature nobody made can't have much work done over it.
#[test]
fn canonicalizing_a_made_up_signature_is_bounded() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let file = agreement(&listed, &[&listed.certificate]);
    let exclusive =
        "<ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/>";
    let list = |prefixes: usize| {
        file.replacen(
            exclusive,
            &format!(
                "<ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"><ec:InclusiveNamespaces xmlns:ec=\"http://www.w3.org/2001/10/xml-exc-c14n#\" PrefixList=\"{}\"/></ds:CanonicalizationMethod>",
                "a ".repeat(prefixes)
            ),
            1,
        )
    };
    let of = |text: &str| {
        let doc = xml::parse(text, xml::ATTACHMENT, &Budget::new())?;
        Some(
            xmldsig::signatures(&doc, &xmldsig::NoFiles, &Budget::new())
                .remove(0)
                .integrity,
        )
    };
    let unsupported = Some(Integrity::Unchecked(Unchecked::Unsupported));
    assert_eq!(of(&file), Some(Integrity::Intact));
    assert_eq!(of(&list(5)), Some(Integrity::Altered));
    assert_eq!(of(&list(5_000)), unsupported);
    // A SignedInfo longer than any signature needs.
    let long = file.replacen(
        exclusive,
        &format!("{exclusive}{}", "<a/>".repeat(500_000)),
        1,
    );
    assert_eq!(of(&long), unsupported);
    // Attributes past any document's, each compared with every other.
    let attributes: String = (0..50_000).map(|i| format!(" a{i}=''")).collect();
    assert_eq!(
        of(&file.replacen("<Text>", &format!("<Text{attributes}>"), 1)),
        None
    );
}

/// Many references to a file that is small and writes out large.
#[test]
fn what_references_write_out_is_paid_for_once() {
    let name = "n".repeat(1_000);
    let text = format!(
        "<Agreement xmlns:a=\"urn:{name}\">{}{{}}</Agreement>",
        "<a:b/>".repeat(10_000)
    );
    let ana = Party::new("Ana", None, &Kind::default());
    let file = testing::signed(&text, None, &ana, &[&ana.certificate]);
    let whole = 40 << 20;
    let budget = Budget::of(1_000_000, whole);
    let doc = xml::parse(&file, xml::ATTACHMENT, &Budget::new()).unwrap();
    assert_eq!(
        xmldsig::signatures(&doc, &xmldsig::NoFiles, &budget)[0].integrity,
        Integrity::Intact
    );
    // 10,000 elements of 1 KB each, once.
    let one = whole - budget.unread();
    assert!((10_000_000..12_000_000).contains(&one), "{one}");
    // Twice the budget's worth isn't done.
    let budget = Budget::of(1_000_000, one / 2);
    assert_eq!(
        xmldsig::signatures(&doc, &xmldsig::NoFiles, &budget)[0].integrity,
        Integrity::Unchecked(Unchecked::Unsupported)
    );
}

/// XAdES' signed certificate can't be got around by a second set of
/// properties beside the first.
#[test]
fn the_certificate_signed_is_the_one_judged() {
    let file = crate::sys::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/esign/xml/enveloped.xml"
    ))
    .unwrap();
    let of = |text: &str| {
        let doc = xml::parse(text, xml::ATTACHMENT, &Budget::new()).unwrap();
        xmldsig::signatures(&doc, &xmldsig::NoFiles, &Budget::new())
            .remove(0)
            .integrity
    };
    assert_eq!(of(&file), Integrity::Intact);
    let second = "<ds:Object><xades:QualifyingProperties xmlns:xades=\"http://uri.etsi.org/01903/v1.3.2#\"/></ds:Object></ds:Signature>";
    let twice = file.replacen("</ds:Signature>", second, 1);
    assert_eq!(of(&twice), Integrity::Unchecked(Unchecked::Damaged));
}

/// What a viewer shows and no digest is of.
#[test]
fn unsigned_content_beside_what_is_signed_shows() {
    let read = |name: &str| {
        crate::sys::fs::read_to_string(format!(
            "{}/tests/fixtures/esign/xml/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    };
    let of = |text: &str| {
        let doc = xml::parse(text, xml::ATTACHMENT, &Budget::new()).unwrap();
        let s = xmldsig::signatures(&doc, &xmldsig::NoFiles, &Budget::new()).remove(0);
        (s.integrity, s.coverage)
    };
    let whole = (Integrity::Intact, Coverage::Whole);
    let part = (Integrity::Intact, Coverage::Part);
    // A stylesheet before a root signed by its id.
    let ana = Party::new("Ana", None, &Kind::default());
    let text = "<Agreement Id=\"all\"><Text>Agreed.</Text>{}</Agreement>";
    let file = testing::signed(text, Some("all"), &ana, &[&ana.certificate]);
    assert_eq!(of(&file), whole);
    let style = "<?xml-stylesheet type=\"text/xsl\" href=\"https://evil.example/x.xsl\"?>";
    assert_eq!(of(&format!("{style}{file}")), part);
    // Elements beside the base64 that was signed.
    let text = read("enveloping-base64.xml");
    assert_eq!(of(&text), whole);
    let at = text.find("Encoding=").unwrap();
    let at = at + text[at..].find('>').unwrap() + 1;
    let with = format!(
        "{}<Note text=\"Pay 9000 EUR\"/>{}",
        &text[..at],
        &text[at..]
    );
    assert_eq!(of(&with), part);
    // In the key and the unsigned properties.
    let text = read("enveloped.xml");
    assert_eq!(of(&text), whole);
    let key = text.replacen("</ds:KeyInfo>", "<Note>Pay 9000 EUR</Note></ds:KeyInfo>", 1);
    assert_eq!(of(&key), part);
    let end = "</xades:SignedProperties>";
    let known = text.replacen(
        end,
        &format!("{end}<xades:UnsignedProperties><xades:UnsignedSignatureProperties><xades:CertificateValues/></xades:UnsignedSignatureProperties></xades:UnsignedProperties>"),
        1,
    );
    assert_eq!(of(&known), whole);
    let note = known.replacen("<xades:CertificateValues/>", "<Note>Pay 9000 EUR</Note>", 1);
    assert_eq!(of(&note), part);
}

/// A key for websites signs no documents.
#[test]
fn a_websites_certificate_doesnt_sign_documents() {
    let fault = |purposes: &[&str]| {
        let site = Party::new(
            "contracts.example",
            None,
            &Kind {
                purposes,
                ..Kind::default()
            },
        );
        World::new(&[], &[])
            .ask(&agreement(&site, &[&site.certificate]), NOW)
            .signatures
            .remove(0)
            .fault
    };
    let (server, client) = ("1.3.6.1.5.5.7.3.1", "1.3.6.1.5.5.7.3.2");
    assert_eq!(fault(&[server]), Some(Fault::NotForSigning));
    assert_eq!(fault(&[server, client]), Some(Fault::NotForSigning));
    // Email, documents (RFC 9336, and Microsoft's and Adobe's before it),
    // any; client authentication, which signature cards often have.
    for purpose in [
        "1.3.6.1.5.5.7.3.4",
        "1.3.6.1.5.5.7.3.36",
        "1.3.6.1.4.1.311.10.3.12",
        "1.2.840.113583.1.1.5",
        "0.4.0.2231.3.0",
        "2.5.29.37.0",
    ] {
        assert_eq!(fault(&[purpose, client]), None, "{purpose}");
    }
}

/// A certificate naming thousands of addresses to ask.
#[test]
fn only_a_few_addresses_are_asked() {
    let listed = Party::new("Listed CA", None, &authority(&[]));
    let responders: Vec<String> = (0..2_000)
        .map(|i| format!("http://ocsp{i}.example.org/"))
        .collect();
    let ana = Party::new(
        "Ana",
        Some(&listed),
        &Kind {
            responders: &responders,
            ..Kind::default()
        },
    );
    let file = agreement(&ana, &[&ana.certificate]);
    let world = World::new(&[service("CA/QC", &listed.certificate)], &[]);
    world.ask(&file, NOW);
    let asked = world.answers.posted.lock().unwrap().len();
    assert!((1..=4).contains(&asked), "{asked}");
    // Nobody vouches for this one: its issuer isn't asked at all.
    let stranger = Party::new("Someone's CA", None, &authority(&[]));
    let bob = Party::new(
        "Bob",
        Some(&stranger),
        &Kind {
            responders: &responders,
            ..Kind::default()
        },
    );
    let file = agreement(&bob, &[&bob.certificate, &stranger.certificate]);
    let world = World::new(&[service("CA/QC", &listed.certificate)], &[]);
    let s = world.ask(&file, NOW).signatures.remove(0);
    assert_eq!(world.answers.posted.lock().unwrap().len(), 0);
    assert!(matches!(s.revocation, Revocation::Unknown(_)));
}

/// Past its time nothing more is asked, and what failed isn't asked twice.
#[test]
fn asking_ends() {
    use super::lists::Fetch as _;
    use super::online::Asking;
    use crate::manage::smime::revocation::{FakeFetcher, RevocationFetcher as _};
    let url = "http://crl.example.org/a.crl";
    let fake = FakeFetcher::with(&[(url, b"list".to_vec())]);
    let asking = Asking::new(&fake, &fake, std::time::Duration::from_secs(3_600));
    assert_eq!(asking.get(url).unwrap(), b"list");
    for _ in 0..3 {
        assert!(asking.get("http://crl.example.org/b.crl").is_err());
        assert!(asking.list("http://lists.example.org/ee.xml").is_err());
    }
    assert_eq!(fake.asked.lock().unwrap().len(), 3);
    let late = Asking::new(&fake, &fake, std::time::Duration::ZERO);
    assert!(late.get(url).is_err() && late.post_ocsp(url, b"").is_err() && late.list(url).is_err());
    assert_eq!(fake.asked.lock().unwrap().len(), 3);
}

/// A page in a pivot's place isn't kept as it, and a list is no longer gone
/// by once the list of lists names others for it.
#[test]
fn lists_are_kept_only_for_as_long_as_they_are_who_they_should_be_by() {
    use super::lists::Lists;
    use super::trusted_list::{Journal, LOTL_URL, Signers};
    use crate::manage::smime::revocation::FakeFetcher;
    let fixture = |name: &str| {
        crate::sys::fs::read(format!(
            "{}/tests/fixtures/esign/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    };
    let folder = crate::sys::temp_dir().join(format!("picacho-pivot-{}", uuid::Uuid::new_v4()));
    let first = X509::from_pem(&fixture("certs/lotl.pem")).unwrap();
    let pivot = "https://ec.europa.eu/tools/lotl/eu-lotl-pivot-2.xml";
    let lotl = fixture("lists/lotl-pivoted.xml");
    let lists = Lists::with(folder.clone(), Journal::with(Signers::of([&first])));
    let busy = FakeFetcher::with(&[
        (LOTL_URL, lotl.clone()),
        (pivot, b"<html>Busy</html>".to_vec()),
    ]);
    assert!(lists.lotl(Some(&busy), NOW).is_err());
    let well = FakeFetcher::with(&[
        (LOTL_URL, lotl),
        (pivot, fixture("lists/eu-lotl-pivot-2.xml")),
    ]);
    assert!(lists.lotl(Some(&well), NOW).is_ok());
    let _ = crate::sys::fs::remove_dir_all(&folder);

    let world = World::new(&[], &[]);
    world.list(NOW);
    assert!(world.lists().country("EE", None, NOW).is_ok());
    world.renames(&Party::new("Others", None, &Kind::default()));
    assert!(world.lists().country("EE", None, NOW).is_err());
}
