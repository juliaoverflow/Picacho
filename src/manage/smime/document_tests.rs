use super::*;

fn check(contents: &[u8], signed: &[u8]) -> Signed {
    super::check(contents, signed, &Budget::new())
}

fn fixture(name: &str) -> Vec<u8> {
    crate::sys::fs::read(format!(
        "{}/tests/fixtures/esign/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn cert(name: &str) -> X509 {
    X509::from_pem(&fixture(&format!("certs/{name}.pem"))).unwrap()
}

/// 1 June 2026, when the fixtures say they were signed.
const SIGNED: i64 = 1_780_315_200;

#[test]
fn certificates_are_judged_at_the_time_asked_about() {
    let (root, ca, ana) = (cert("root"), cert("ca"), cert("ana"));
    let store = |c: &X509| {
        let mut b = X509StoreBuilder::new().unwrap();
        b.add_cert(c.clone()).unwrap();
        b
    };
    let carried = [ca.clone()];
    let chain = chain_in(store(&root), false, &ana, &carried, SIGNED).unwrap();
    assert_eq!(chain.len(), 3);
    // Before it was issued, after it ends, without the one between, and
    // under another authority.
    for (authority, carried, at) in [
        (&root, &carried[..], 1_700_000_000),
        (&root, &carried, 2_800_000_000),
        (&root, &[], SIGNED),
        (&cert("lotl"), &carried, SIGNED),
    ] {
        assert!(chain_in(store(authority), false, &ana, carried, at).is_none());
    }
    // An authority that isn't a root, as trusted lists name them.
    assert!(chain_in(store(&ca), false, &ana, &[], SIGNED).is_none());
    assert!(chain_under(&ca, &ana, &[], SIGNED).is_some());
    assert!(chain_under(&root, &ana, &[], SIGNED).is_none());
    assert!(chain_under(&root, &ana, &carried, SIGNED).is_some());
    assert!(chain_under(&ana, &ana, &[], SIGNED).is_none());
    assert!(chain_under(&ca, &cert("stranger"), &[], SIGNED).is_none());
    // The system doesn't trust the tests' authority.
    assert!(trusted_chain(&ana, &carried, SIGNED).is_none());
}

#[test]
fn qc_statements_are_read() {
    let of = |name: &str| QcStatements::of(&cert(name)).unwrap();
    let ana = of("ana");
    assert!(ana.qualified && ana.device && ana.signatures && !ana.seals);
    let seal = of("seal");
    assert!(seal.qualified && seal.device && seal.seals && !seal.signatures);
    let software = of("software");
    assert!(software.qualified && !software.device);
    assert_eq!(of("plain"), QcStatements::default());
    // Another country's law, and what can't be read.
    let elsewhere = der::encode(
        der::SEQUENCE,
        &[&der::encode(
            der::SEQUENCE,
            &[&der::oid(&[0x04, 0x00, 0x8e, 0x46, 0x01, 7])],
        )],
    );
    assert!(QcStatements::read(&elsewhere).unwrap().elsewhere);
    assert!(QcStatements::read(b"\x30\x05\x30\x03\x02\x01\x01").is_err());
}

#[test]
fn only_a_timestamping_key_makes_timestamps() {
    assert!(makes_timestamps(&cert("tsa")));
    assert!(!makes_timestamps(&cert("ana")));
    assert!(timestamp(b"", b"x", &Budget::new()).is_none());
}

/// A signature made without its signer's certificate, over other bytes, and
/// with SHA-1, by OpenSSL.
#[test]
fn each_way_a_signature_fails_is_told_apart() {
    let key = openssl::pkey::PKey::from_rsa(openssl::rsa::Rsa::generate(2048).unwrap()).unwrap();
    let mut name = openssl::x509::X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", "Someone").unwrap();
    let name = name.build();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(&name).unwrap();
    b.set_pubkey(&key).unwrap();
    let day = |n| openssl::asn1::Asn1Time::days_from_now(n).unwrap();
    b.set_not_before(&day(0)).unwrap();
    b.set_not_after(&day(30)).unwrap();
    b.sign(&key, openssl::hash::MessageDigest::sha256())
        .unwrap();
    let someone = b.build();
    let sign = |flags: CMSOptions| {
        CmsContentInfo::sign(
            Some(&someone),
            Some(&key),
            None,
            Some(b"the file"),
            CMSOptions::BINARY | CMSOptions::DETACHED | flags,
        )
        .unwrap()
        .to_der()
        .unwrap()
    };
    let good = sign(CMSOptions::empty());
    let signed = check(&good, b"the file");
    assert_eq!(signed.outcome, Outcome::Matches);
    assert!(signed.certificate.is_some() && signed.claimed.is_some());
    // Zeros after it, as a PDF has.
    let mut padded = good.clone();
    padded.extend([0; 500]);
    assert_eq!(check(&padded, b"the file").outcome, Outcome::Matches);
    // Anything else after it is of the file, and nobody signed it.
    padded.extend(b"The rent is 900.");
    let read = signers(&padded, Some(b"the file"), &Budget::new()).unwrap();
    assert_eq!(read[0].outcome, Outcome::Damaged);
    // A PDF leaves it out, with the rest of its Contents.
    assert_eq!(check(&padded, b"the file").outcome, Outcome::Matches);
    assert!(holds_content(&padded, &Budget::new()).is_some());
    let other = check(&good, b"another");
    assert_eq!(other.outcome, Outcome::Differs);
    assert!(other.certificate.is_none() && other.claimed.is_none());
    let anonymous = sign(CMSOptions::CMS_NOCERTS);
    assert_eq!(
        check(&anonymous, b"the file").outcome,
        Outcome::NoCertificate
    );
    // Not detached: what it signs is inside, not the file.
    let inside = CmsContentInfo::sign(
        Some(&someone),
        Some(&key),
        None,
        Some(b"the file"),
        CMSOptions::BINARY,
    )
    .unwrap()
    .to_der()
    .unwrap();
    assert_eq!(check(&inside, b"the file").outcome, Outcome::Damaged);
    for cut in (0..good.len()).step_by(7) {
        assert_eq!(check(&good[..cut], b"the file").outcome, Outcome::Damaged);
    }
    for at in (0..good.len()).step_by(5) {
        let mut bad = good.clone();
        bad[at] ^= 0x55;
        // Outside what is signed (its version, say) it may still match.
        let _ = check(&bad, b"the file");
    }
}

/// Attributes signed in the order they are sent, though that isn't DER's:
/// the document wasn't changed.
#[test]
fn attributes_out_of_order_are_signed_all_the_same() {
    use super::super::testing::{Kind, Party};
    let ana = Party::new("Ana", None, &Kind::default());
    for reversed in [false, true] {
        let mut signature = ana.detached(b"the file", reversed);
        signature.extend([0; 100]);
        let signed = check(&signature, b"the file");
        assert_eq!(signed.outcome, Outcome::Matches, "{reversed}");
        assert_eq!(check(&signature, b"another").outcome, Outcome::Differs);
    }
}

#[test]
fn pss_goes_by_the_digest_the_signer_names() {
    const PSS: [u8; 9] = [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 10];
    let hash = der::encode(der::SEQUENCE, &[&der::oid(oids::SHA256)]);
    let sha256 = der::encode(der::SEQUENCE, &[&der::encode(der::CONTEXT_0, &[&hash])]);
    let agrees = |digest, parameters| {
        pss_agrees(&signatures::Info {
            digest: (digest, None),
            attributes: None,
            signature_algorithm: (&PSS, parameters),
            signature: &[],
        })
    };
    assert!(agrees(oids::SHA256, Some(&sha256)));
    assert!(!agrees(signatures::SHA512, Some(&sha256)));
    assert!(!agrees(oids::SHA256, None));
}

#[test]
fn algorithms_openssl_would_misjudge_arent_asked_about() {
    let oid = |b: &[u8]| known(b);
    assert!(oid(oids::RSA_ENCRYPTION) && oid(oids::ECDSA_SHA256));
    // sha256WithRSAEncryption, RSASSA-PSS, Ed25519.
    for last in [11, 10] {
        assert!(oid(&[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, last]));
    }
    assert!(oid(&[0x2b, 0x65, 0x70]));
    // md5WithRSAEncryption, sha1WithRSAEncryption, ecdsa-with-SHA1.
    for last in [4, 5] {
        assert!(!oid(&[
            0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, last
        ]));
    }
    assert!(!oid(&[0x2a, 0x86, 0x48, 0xce, 0x3d, 4, 1]));
}

/// An authority vouches for those it may name (RFC 5280 §4.2.1.10), and
/// for what it may issue certificates for, whoever is above it.
#[test]
fn an_authority_vouches_only_within_its_limits() {
    use super::super::testing::{Kind, Party, TIMESTAMPING};
    const NAME_CONSTRAINTS: &str = "2.5.29.30";
    const ALTERNATIVE: &str = "2.5.29.17";
    let at = 1_780_315_200;
    // An SmtpUTF8Mailbox (RFC 9598), which OpenSSL leaves to who asks.
    let mailbox = {
        let address = der::encode(0x0c, &["bö@bank.example".as_bytes()]);
        let other = der::encode(
            0xa0,
            &[
                &der::oid(&super::super::testing::oid("1.3.6.1.5.5.7.8.9")),
                &der::encode(0xa0, &[&address]),
            ],
        );
        (ALTERNATIVE, false, der::encode(der::SEQUENCE, &[&other]))
    };
    let root = Party::new("Root", None, &authority(&[], None));
    let vouched = |ca: &Kind<'_>, purposes: &[&str], names: bool| {
        let ca = Party::new("CA", Some(&root), ca);
        let someone = Party::new(
            "Some Bank",
            Some(&ca),
            &Kind {
                purposes,
                more: names.then(|| mailbox.clone()).into_iter().collect(),
                ..Kind::default()
            },
        );
        let carried = [ca.certificate.clone()];
        let mut store = X509StoreBuilder::new().unwrap();
        store.add_cert(root.certificate.clone()).unwrap();
        let device = chain_in(store, false, &someone.certificate, &carried, at).is_some();
        let listed = chain_under(&ca.certificate, &someone.certificate, &[], at).is_some();
        assert_eq!(device, listed);
        device
    };
    // directoryName permitted: another country and organization.
    let elsewhere = {
        let mut name = openssl::x509::X509NameBuilder::new().unwrap();
        name.append_entry_by_text("C", "EE").unwrap();
        name.append_entry_by_text("O", "Example").unwrap();
        let base = der::encode(0xa4, &[&name.build().to_der().unwrap()]);
        let subtree = der::encode(der::SEQUENCE, &[&base]);
        der::encode(der::SEQUENCE, &[&der::encode(0xa0, &[&subtree])])
    };
    let limited = (NAME_CONSTRAINTS, true, elsewhere);
    for names in [false, true] {
        assert!(vouched(&authority(&[], None), &[], names));
        assert!(
            !vouched(&authority(&[], Some(&limited)), &[], names),
            "{names}"
        );
    }
    const EMAIL: &str = "1.3.6.1.5.5.7.3.4";
    const WEBSITES: &str = "1.3.6.1.5.5.7.3.1";
    const CLIENTS: &str = "1.3.6.1.5.5.7.3.2";
    for (may, purposes, expected) in [
        (&[EMAIL][..], &[][..], true),
        (&[EMAIL, CLIENTS], &[EMAIL], true),
        (&["2.5.29.37.0"], &[], true),
        (&["1.3.6.1.5.5.7.3.36"], &[], true),
        (&[WEBSITES], &[], false),
        (&[WEBSITES, CLIENTS], &[], false),
        (&[WEBSITES], &[EMAIL], false),
        (&[TIMESTAMPING], &[], false),
        (&[TIMESTAMPING], &[TIMESTAMPING], true),
        (&[EMAIL], &[TIMESTAMPING], false),
        (&[], &[TIMESTAMPING], true),
    ] {
        assert_eq!(
            vouched(&authority(may, None), purposes, false),
            expected,
            "{may:?} {purposes:?}"
        );
    }
}

fn authority<'a>(
    purposes: &'a [&'a str],
    more: Option<&(&'a str, bool, Vec<u8>)>,
) -> super::super::testing::Kind<'a> {
    super::super::testing::Kind {
        authority: true,
        purposes,
        more: more.cloned().into_iter().collect(),
        ..Default::default()
    }
}
