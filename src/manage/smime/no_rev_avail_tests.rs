//! RFC 9608: noRevAvail certificates, end to end.
use super::revocation::{CrlCache, FakeFetcher, Status, status};
use super::rfc8550_tests::{authority, carrying_crls, ec, issue, signed_by, store};
use super::*;
use openssl::asn1::{Asn1Object, Asn1OctetString, Asn1Time};
use openssl::hash::MessageDigest;
use openssl::x509::extension::{BasicConstraints, ExtendedKeyUsage, SubjectAlternativeName};
use openssl::x509::{X509Crl, X509Extension, X509NameBuilder};

const NO_REV_AVAIL: &str = "2.5.29.56";
const OCSP_NOCHECK: &str = "1.3.6.1.5.5.7.48.1.5";
const CRL_URL: &str = "http://crl.example.org/ca.crl";
const OCSP_URL: &str = "http://ocsp.example.org/";
const ANA: &str = "ana@example.org";

fn extension(oid: &str, value: &[u8]) -> X509Extension {
    X509Extension::new_from_der(
        &Asn1Object::from_str(oid).unwrap(),
        false,
        &Asn1OctetString::new_from_bytes(value).unwrap(),
    )
    .unwrap()
}

fn no_rev_avail() -> X509Extension {
    extension(NO_REV_AVAIL, &[5, 0])
}

fn nocheck() -> X509Extension {
    extension(OCSP_NOCHECK, &[5, 0])
}

/// The purpose of an OCSP responder's certificate.
fn responder() -> X509Extension {
    ExtendedKeyUsage::new()
        .other("OCSPSigning")
        .build()
        .unwrap()
}

fn ca_true() -> X509Extension {
    BasicConstraints::new().critical().ca().build().unwrap()
}

fn uri(url: &str) -> Vec<u8> {
    der::encode(0x86, &[url.as_bytes()])
}

/// CRL Distribution Points and Freshest CRL share a syntax.
fn points(oid: &str) -> X509Extension {
    let name = der::encode(0xa0, &[&der::encode(0xa0, &[&uri(CRL_URL)])]);
    extension(oid, &der::encode(0x30, &[&der::encode(0x30, &[&name])]))
}

/// Authority Information Access with one method: id-ad-ocsp (1) or
/// id-ad-caIssuers (2).
fn access(method: u8) -> X509Extension {
    let oid = [0x06, 0x08, 0x2b, 6, 1, 5, 5, 7, 0x30, method];
    let description = der::encode(0x30, &[&oid, &uri(OCSP_URL)]);
    extension("1.3.6.1.5.5.7.1.1", &der::encode(0x30, &[&description]))
}

fn with(
    key: &PKey<Private>,
    issuer: (&X509, &PKey<Private>),
    extensions: Vec<X509Extension>,
) -> X509 {
    issue("Ana", key, Some(issuer), |b| {
        let address = SubjectAlternativeName::new()
            .email(ANA)
            .build(&b.x509v3_context(Some(issuer.0), None))
            .unwrap();
        std::iter::once(address).chain(extensions).collect()
    })
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/smime/{name}", env!("CARGO_MANIFEST_DIR"));
    crate::sys::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// An identity for `email` whose issuer, not among the certificates,
/// publishes no revocation for it.
pub(crate) fn identity(email: &str) -> Certificates {
    let (ca_key, key) = (ec(), ec());
    let ca = authority(&ca_key);
    let cert = issue("Ana", &key, Some((&ca, &ca_key)), |b| {
        let address = SubjectAlternativeName::new()
            .email(email)
            .build(&b.x509v3_context(Some(&ca), None))
            .unwrap();
        vec![address, no_rev_avail()]
    });
    let pem = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    Certificates {
        own: vec![(
            pem(cert.to_pem().unwrap()),
            pem(key.private_key_to_pem_pkcs8().unwrap()),
        )],
        ..Default::default()
    }
}

/// §3: what a certificate with noRevAvail must not also carry.
#[test]
fn contradictions_make_a_certificate_invalid() {
    let (ca_key, key) = (ec(), ec());
    let ca = authority(&ca_key);
    let make = |extensions| with(&key, (&ca, &ca_key), extensions);
    let ca_false = BasicConstraints::new().critical().build().unwrap();

    for (what, extensions) in [
        ("alone", vec![no_rev_avail()]),
        ("cA FALSE", vec![no_rev_avail(), ca_false]),
        ("caIssuers", vec![no_rev_avail(), access(2)]),
        (
            "with ocsp-nocheck",
            vec![no_rev_avail(), extension(OCSP_NOCHECK, &[5, 0])],
        ),
    ] {
        let cert = make(extensions);
        assert!(!no_rev_avail::invalid(&cert), "{what}");
        assert!(no_rev_avail::skips_revocation(&cert), "{what}");
        assert!(profile::signs(&cert) && profile::encrypts(&cert), "{what}");
    }
    for (what, extensions) in [
        ("cA TRUE", vec![no_rev_avail(), ca_true()]),
        (
            "CRL distribution points",
            vec![no_rev_avail(), points("2.5.29.31")],
        ),
        ("freshest CRL", vec![no_rev_avail(), points("2.5.29.46")]),
        ("an OCSP responder", vec![no_rev_avail(), access(1)]),
        ("a value not NULL", vec![extension(NO_REV_AVAIL, &[4, 0])]),
    ] {
        let cert = make(extensions);
        assert!(no_rev_avail::invalid(&cert), "{what}");
        assert!(!no_rev_avail::skips_revocation(&cert), "{what}");
        assert!(
            !profile::signs(&cert) && !profile::encrypts(&cert),
            "{what}"
        );
    }
    // Without noRevAvail, all of those are as usual.
    let usual = make(vec![points("2.5.29.31"), points("2.5.29.46"), access(1)]);
    assert!(!no_rev_avail::invalid(&usual) && !no_rev_avail::skips_revocation(&usual));
    assert!(!no_rev_avail::invalid(&ca));
}

/// §4: neither the responder nor a list is asked about a certificate with
/// noRevAvail, or an OCSP responder's with ocsp-nocheck (RFC 6960
/// §4.2.2.2.1); one without them is checked as before.
#[test]
fn revocation_isnt_looked_up() {
    let (ca_key, key) = (ec(), ec());
    let ca = authority(&ca_key);
    let cache = CrlCache {
        folder: crate::sys::temp_dir().join("picacho-no-rev-avail-unused"),
    };
    let now = chrono::Utc::now().timestamp();
    for (extensions, asked) in [
        (vec![no_rev_avail()], 0),
        (vec![nocheck(), responder(), access(1)], 0),
        // Not a responder's, or an authority's too.
        (vec![nocheck(), access(1)], 1),
        (
            vec![
                nocheck(),
                ExtendedKeyUsage::new().email_protection().build().unwrap(),
                access(1),
            ],
            1,
        ),
        (vec![nocheck(), responder(), ca_true(), access(1)], 1),
        (vec![points("2.5.29.31"), access(1)], 2),
        // Invalid, so nothing is skipped on its word.
        (vec![no_rev_avail(), access(1)], 1),
    ] {
        let cert = with(&key, (&ca, &ca_key), extensions);
        let fetcher = FakeFetcher::default();
        let found = status(&cert, &ca, &cache, Some(&fetcher), now);
        assert_eq!(fetcher.asked.lock().unwrap().len(), asked);
        assert_eq!(found == Status::NotPublished, asked == 0, "{found:?}");
    }
}

/// §3: a signature by an invalid certificate is bad, and an authority
/// carrying noRevAvail vouches for no one.
#[test]
fn invalid_certificates_dont_sign_or_vouch() {
    let (ca_key, middle_key, key) = (ec(), ec(), ec());
    let ca = authority(&ca_key);
    let trusted = store(&[&ca]);
    let read = |cert: &X509, chain: &[X509]| {
        let raw = signed_by(cert, chain, &key, ANA);
        open_with(&raw, &Certificates::default(), &trusted)
            .unwrap()
            .1
            .signature
    };
    let good = with(&key, (&ca, &ca_key), vec![no_rev_avail()]);
    assert_eq!(read(&good, &[]), Signature::Good(ANA.into()));
    let bad = with(&key, (&ca, &ca_key), vec![no_rev_avail(), access(1)]);
    assert_eq!(read(&bad, &[]), Signature::Bad);

    let middle = |extra: Option<X509Extension>| {
        issue("Middle", &middle_key, Some((&ca, &ca_key)), |_| {
            let ca = BasicConstraints::new().critical().ca().build().unwrap();
            std::iter::once(ca).chain(extra).collect()
        })
    };
    let (valid, invalid) = (middle(None), middle(Some(no_rev_avail())));
    let cert = with(&key, (&valid, &middle_key), vec![]);
    assert_eq!(
        read(&cert, std::slice::from_ref(&valid)),
        Signature::Good(ANA.into())
    );
    assert_eq!(
        read(&cert, std::slice::from_ref(&invalid)),
        Signature::Untrusted(ANA.into())
    );
    // Even past the certificates of the message that are read: the signer's
    // and smaller ones come before it (DER sorts a set).
    let padded = issue("Middle", &middle_key, Some((&ca, &ca_key)), |_| {
        let padding = der::encode(0x16, &[&[b'x'; 1000]]);
        vec![
            ca_true(),
            no_rev_avail(),
            extension("2.16.840.1.113730.1.13", &padding),
        ]
    });
    let fillers = (1..MAX_CERTIFICATES).map(|_| issue("F", &ec(), None, |_| vec![]));
    let many: Vec<X509> = fillers.chain([padded]).collect();
    assert_eq!(read(&cert, &many), Signature::Untrusted(ANA.into()));
    // Beside a valid certificate of the same authority, that one vouches.
    assert_eq!(read(&cert, &[invalid, valid]), Signature::Good(ANA.into()));
}

/// §4: a list naming the certificate (it can't, from a conforming
/// authority) isn't looked at, carried or added in Settings.
#[test]
fn lists_arent_looked_at() {
    let ca = X509::from_pem(&fixture("ca.pem")).unwrap();
    let ca_key = PKey::private_key_from_pem(&fixture("ca.key")).unwrap();
    let bo = X509::from_pem(&fixture("bo.pem")).unwrap();
    let key = ec();
    // With Bo's serial number, which the list revokes.
    let make = |extra: Option<X509Extension>| {
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "Ana").unwrap();
        let mut b = X509::builder().unwrap();
        b.set_version(2).unwrap();
        b.set_serial_number(bo.serial_number()).unwrap();
        b.set_subject_name(&name.build()).unwrap();
        b.set_issuer_name(ca.subject_name()).unwrap();
        b.set_pubkey(&key).unwrap();
        b.set_not_before(&Asn1Time::days_from_now(0).unwrap())
            .unwrap();
        b.set_not_after(&Asn1Time::days_from_now(30).unwrap())
            .unwrap();
        let address = SubjectAlternativeName::new()
            .email(ANA)
            .build(&b.x509v3_context(Some(&ca), None))
            .unwrap();
        for e in std::iter::once(address).chain(extra) {
            b.append_extension(e).unwrap();
        }
        b.sign(&ca_key, MessageDigest::sha256()).unwrap();
        b.build()
    };
    let crl = fixture("crl-bo-revoked.pem");
    let crl_der = X509Crl::from_pem(&crl).unwrap().to_der().unwrap();
    let mut builder = X509StoreBuilder::new().unwrap();
    builder.add_cert(ca.clone()).unwrap();
    let added = CrlCheck {
        files: vec![
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/smime/crl-bo-revoked.pem"),
        ],
    }
    .store(builder)
    .unwrap();
    let trusted = store(&[&ca]);
    for (extra, expected) in [
        (None, Signature::Revoked(ANA.into())),
        (Some(no_rev_avail()), Signature::Good(ANA.into())),
        (Some(nocheck()), Signature::Revoked(ANA.into())),
    ] {
        let raw = signed_by(&make(extra), &[], &key, ANA);
        let none = Certificates::default();
        let (_, with_added, _) = open_checked(&raw, &none, &trusted, Some(&added)).unwrap();
        assert_eq!(with_added.signature, expected);
        let carrying = carrying_crls(&raw, &[&crl_der]);
        let (_, carried, _) = open_with(&carrying, &none, &trusted).unwrap();
        assert_eq!(carried.signature, expected);
    }
}

/// §3: nor does an authority carrying noRevAvail vouch for a brand's logo,
/// however far up it is.
#[test]
fn a_logos_authorities_are_checked_up_to_the_root() {
    let [root_key, upper_key, issuer_key, key] = std::array::from_fn(|_| ec());
    let root = authority(&root_key);
    let mark = |extra: Option<X509Extension>| {
        let upper = issue("Upper", &upper_key, Some((&root, &root_key)), |_| {
            std::iter::once(ca_true()).chain(extra).collect()
        });
        let issuer = issue("Issuer", &issuer_key, Some((&upper, &upper_key)), |_| {
            vec![ca_true()]
        });
        let leaf = issue("Shop", &key, Some((&issuer, &issuer_key)), |b| {
            let name = SubjectAlternativeName::new()
                .dns("shop.example")
                .build(&b.x509v3_context(Some(&issuer), None))
                .unwrap();
            let purpose = ExtendedKeyUsage::new()
                .other("1.3.6.1.5.5.7.3.31")
                .build()
                .unwrap();
            let logo = der::encode(0x16, &[b"data:image/svg+xml,%3Csvg/%3E"]);
            let logo = extension("1.3.6.1.5.5.7.1.12", &der::encode(0x30, &[&logo]));
            vec![name, purpose, logo]
        });
        let pem: Vec<u8> = [&leaf, &issuer, &upper]
            .iter()
            .flat_map(|c| c.to_pem().unwrap())
            .collect();
        let now = chrono::Utc::now().timestamp();
        let roots = std::slice::from_ref(&root);
        crate::sync::bimi::verify_with(&pem, &["shop.example"], now, roots).unwrap()
    };
    assert!(!crate::manage::bimi::contradictory(&mark(None)));
    let bad = mark(Some(no_rev_avail()));
    // Neither the certificate nor its issuer says so.
    assert!(!no_rev_avail::invalid(&bad.leaf) && !no_rev_avail::invalid(&bad.issuer));
    assert!(crate::manage::bimi::contradictory(&bad));
}
