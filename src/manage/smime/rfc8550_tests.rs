//! RFC 8550 (S/MIME 4.0 certificate handling) and RFC 9598
//! (internationalized addresses in certificates), end to end.
use super::*;
use openssl::asn1::{Asn1Object, Asn1Time};
use openssl::bn::{BigNum, MsbOption};
use openssl::hash::MessageDigest;
use openssl::x509::extension::{
    BasicConstraints, ExtendedKeyUsage, KeyUsage, SubjectAlternativeName,
};
use openssl::x509::{X509Builder, X509Extension, X509NameBuilder};

pub(super) fn rsa(bits: u32) -> PKey<Private> {
    PKey::from_rsa(openssl::rsa::Rsa::generate(bits).unwrap()).unwrap()
}

pub(super) fn ec() -> PKey<Private> {
    let group = openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::X9_62_PRIME256V1).unwrap();
    PKey::from_ec_key(openssl::ec::EcKey::generate(&group).unwrap()).unwrap()
}

/// A certificate for `cn` and `key`, issued by `issuer` (itself when
/// None), with the extensions `extensions` makes.
pub(super) fn issue(
    cn: &str,
    key: &PKey<Private>,
    issuer: Option<(&X509, &PKey<Private>)>,
    extensions: impl FnOnce(&X509Builder) -> Vec<X509Extension>,
) -> X509 {
    let mut name = X509NameBuilder::new().unwrap();
    name.append_entry_by_text("CN", cn).unwrap();
    let name = name.build();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    let mut serial = BigNum::new().unwrap();
    serial.rand(64, MsbOption::MAYBE_ZERO, false).unwrap();
    b.set_serial_number(&serial.to_asn1_integer().unwrap())
        .unwrap();
    b.set_subject_name(&name).unwrap();
    b.set_issuer_name(issuer.map_or(&*name, |(c, _)| c.subject_name()))
        .unwrap();
    b.set_pubkey(key).unwrap();
    b.set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    b.set_not_after(&Asn1Time::days_from_now(30).unwrap())
        .unwrap();
    for extension in extensions(&b) {
        b.append_extension(extension).unwrap();
    }
    b.sign(issuer.map_or(key, |(_, k)| k), MessageDigest::sha256())
        .unwrap();
    b.build()
}

pub(super) fn authority(key: &PKey<Private>) -> X509 {
    issue("Picacho RFC 8550 CA", key, None, |_| {
        vec![
            BasicConstraints::new().critical().ca().build().unwrap(),
            KeyUsage::new()
                .critical()
                .key_cert_sign()
                .crl_sign()
                .build()
                .unwrap(),
        ]
    })
}

pub(super) fn store(roots: &[&X509]) -> openssl::x509::store::X509Store {
    let mut b = X509StoreBuilder::new().unwrap();
    for root in roots {
        b.add_cert((*root).clone()).unwrap();
    }
    b.build()
}

/// An SmtpUTF8Mailbox otherName's value: a UTF8String (RFC 9598 §3).
fn utf8_string(text: &str) -> Vec<u8> {
    der::encode(0x0c, &[text.as_bytes()])
}

fn mailbox_oid() -> Asn1Object {
    Asn1Object::from_str("1.3.6.1.5.5.7.8.9").unwrap()
}

/// `content` signed by `cert` and `key`, as a message from `from`.
pub(super) fn signed_by(cert: &X509, chain: &[X509], key: &PKey<Private>, from: &str) -> Vec<u8> {
    let content = b"Content-Type: text/plain; charset=utf-8\r\n\r\nHello.\r\n";
    let mut raw =
        format!("From: {from}\r\nTo: ana@example.org\r\nSubject: Hi\r\nMIME-Version: 1.0\r\n")
            .into_bytes();
    raw.extend(sign_part(cert, chain, key, content).unwrap());
    raw
}

const MESSAGE: &[u8] = b"From: Ana <ana@example.org>\r\nTo: bo@example.se\r\nSubject: Plans\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nMeet at noon.\r\n";

fn results(verdict: &Verdict) -> Vec<(&str, SignerResult)> {
    verdict
        .signers
        .iter()
        .map(|s| (s.address.as_str(), s.result))
        .collect()
}

/// RFC 9598: an address with a non-ASCII local part is read from an
/// SmtpUTF8Mailbox, matched against the From whose domain is in U-labels,
/// the local part compared byte for byte; the certificate is then kept,
/// and found for writing to that address.
#[test]
fn internationalized_addresses_sign_and_are_found() {
    let ca_key = ec();
    let ca = authority(&ca_key);
    let key = rsa(2048);
    let cert = issue("医生", &key, Some((&ca, &ca_key)), |b| {
        vec![
            SubjectAlternativeName::new()
                .email("doctor@xn--pss25c.example.com")
                .other_name2(mailbox_oid(), &utf8_string("医生@xn--pss25c.example.com"))
                // Not as RFC 9598 writes it: a U-label domain, and an
                // ASCII local part.
                .other_name2(mailbox_oid(), &utf8_string("护士@大学.example.com"))
                .other_name2(mailbox_oid(), &utf8_string("nurse@example.com"))
                .build(&b.x509v3_context(Some(&ca), None))
                .unwrap(),
        ]
    });
    assert_eq!(
        emails(&cert),
        [
            "doctor@xn--pss25c.example.com",
            "医生@xn--pss25c.example.com"
        ]
    );
    let trusted = store(&[&ca]);
    let signed = signed_by(&cert, &[], &key, "医生 <医生@大学.example.com>");
    let (_, verdict, signer) = open_with(&signed, &Certificates::default(), &trusted).unwrap();
    assert_eq!(
        verdict.signature,
        Signature::Good("医生@xn--pss25c.example.com".into())
    );
    let mut kept = Certificates::default();
    assert!(
        learn(
            &mut kept,
            &signer.unwrap(),
            &verdict.signature,
            "医生@大学.example.com"
        )
        .unwrap()
    );
    assert!(kept.has_cert("医生@xn--pss25c.example.com"));
    assert!(kept.has_cert("doctor@大学.example.com"));
    assert!(!kept.has_cert("护士@大学.example.com"));

    // Another local part, or the same in another case, is someone else.
    for other in ["医师@大学.example.com", "Doctor2@xn--pss25c.example.com"] {
        let signed = signed_by(&cert, &[], &key, other);
        let (_, verdict, _) = open_with(&signed, &Certificates::default(), &trusted).unwrap();
        assert!(
            matches!(verdict.signature, Signature::OtherSender(_)),
            "{other}: {:?}",
            verdict.signature
        );
    }
}

/// RFC 8550 §3: a certificate naming no address is accepted, and the
/// signature names its subject; the From can't be checked against it.
#[test]
fn certificates_without_an_address_name_their_subject() {
    let ca_key = ec();
    let ca = authority(&ca_key);
    let key = ec();
    let cert = issue("Ana Example", &key, Some((&ca, &ca_key)), |_| Vec::new());
    assert!(emails(&cert).is_empty());
    let signed = signed_by(&cert, &[], &key, "ana@example.org");
    let (_, verdict, signer) =
        open_with(&signed, &Certificates::default(), &store(&[&ca])).unwrap();
    assert_eq!(verdict.signature, Signature::Good("Ana Example".into()));
    // Nothing to keep it for: it names no address to write to.
    let mut kept = Certificates::default();
    assert!(
        learn(
            &mut kept,
            &signer.unwrap(),
            &verdict.signature,
            "ana@example.org"
        )
        .is_err()
    );
    assert_eq!(kept, Certificates::default());
}

/// RFC 8550 §4.4.2 and §4.4.4: what a key may do is what both key usage
/// and extended key usage allow, where they are given.
#[test]
fn key_usage_says_what_a_certificate_signs_and_encrypts() {
    let make = |key: &PKey<Private>, usage: Option<KeyUsage>, web: bool| {
        issue("Bo", key, None, |b| {
            let mut out = vec![
                SubjectAlternativeName::new()
                    .email("bo@example.se")
                    .build(&b.x509v3_context(None, None))
                    .unwrap(),
            ];
            if let Some(mut usage) = usage {
                out.push(usage.critical().build().unwrap());
            }
            let mut eku = ExtendedKeyUsage::new();
            if web {
                eku.server_auth();
            } else {
                eku.email_protection();
            }
            out.push(eku.build().unwrap());
            out
        })
    };
    let ku = || KeyUsage::new();
    let (rsa_key, ec_key) = (rsa(2048), ec());
    let signing = make(
        &rsa_key,
        Some({
            let mut k = ku();
            k.digital_signature();
            k
        }),
        false,
    );
    assert!(profile::signs(&signing) && !profile::encrypts(&signing));
    let rsa_encrypting = make(
        &rsa_key,
        Some({
            let mut k = ku();
            k.key_encipherment();
            k
        }),
        false,
    );
    assert!(profile::encrypts(&rsa_encrypting) && !profile::signs(&rsa_encrypting));
    let ec_agreeing = make(
        &ec_key,
        Some({
            let mut k = ku();
            k.key_agreement();
            k
        }),
        false,
    );
    assert!(profile::encrypts(&ec_agreeing));
    let ec_enciphering = make(
        &ec_key,
        Some({
            let mut k = ku();
            k.key_encipherment();
            k
        }),
        false,
    );
    assert!(
        !profile::encrypts(&ec_enciphering),
        "ECDH needs keyAgreement"
    );
    let web = make(&rsa_key, None, true);
    assert!(!profile::encrypts(&web) && !profile::signs(&web));
    let anything = make(&rsa_key, None, false);
    assert!(profile::encrypts(&anything) && profile::signs(&anything));

    // Bo's signing-only certificate isn't written to.
    let mut certs = Certificates::default();
    certs
        .import_certificate(&signing.to_pem().unwrap())
        .unwrap();
    assert!(!certs.has_cert("bo@example.se"));
    assert_eq!(
        certs.encryption_state("bo@example.se"),
        crate::manage::compose_rules::KeyState::Missing
    );
    certs
        .import_certificate(&rsa_encrypting.to_pem().unwrap())
        .unwrap();
    assert_eq!(
        certs
            .encryption_certificate("Bo@Example.se")
            .map(|c| fingerprint(&c)),
        Some(fingerprint(&rsa_encrypting))
    );
}

/// With a certificate for signing and another for encrypting, mail is
/// signed with the first and the sender's copy encrypted to the second.
#[test]
fn separate_signing_and_encryption_certificates_are_each_used_for_theirs() {
    let identity = |usage: &mut KeyUsage| {
        let key = rsa(2048);
        let cert = issue("Ana", &key, None, |b| {
            vec![
                SubjectAlternativeName::new()
                    .email("ana@example.org")
                    .build(&b.x509v3_context(None, None))
                    .unwrap(),
                usage.critical().build().unwrap(),
            ]
        });
        let pem = String::from_utf8(cert.to_pem().unwrap()).unwrap();
        let key = String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap();
        (cert, (pem, key))
    };
    let (encrypting, enc) = identity(KeyUsage::new().key_encipherment());
    let (signing, sig) = identity(KeyUsage::new().digital_signature());
    let mine = Certificates {
        own: vec![enc, sig],
        ..Default::default()
    };
    let signed = protect_with(&mine, MESSAGE, "ana@example.org", &[], true, false).unwrap();
    let trusted = store(&[&signing, &encrypting]);
    let (_, verdict, signer) = open_with(&signed, &Certificates::default(), &trusted).unwrap();
    assert!(verdict.signature.good(), "{:?}", verdict.signature);
    assert_eq!(signer.map(|c| fingerprint(&c)), Some(fingerprint(&signing)));
    // The copy for yourself: only the encryption certificate's key opens it.
    let sent = protect_with(&mine, MESSAGE, "ana@example.org", &[], false, true).unwrap();
    let der = mailparse::parse_mail(&sent)
        .unwrap()
        .get_body_raw()
        .unwrap();
    let only = |pair: &(String, String)| Certificates {
        own: vec![pair.clone()],
        ..Default::default()
    };
    assert!(decrypt(&der, &only(&mine.own[0])).is_some());
    assert!(decrypt(&der, &only(&mine.own[1])).is_none());
}

/// RFC 8550 §6: a signature whose chain has an RSA key under 2048 bits
/// is matched, but marked weak, as is one made with such a key.
#[test]
fn short_rsa_keys_in_the_chain_are_weak() {
    let short_ca_key = rsa(1024);
    let short_ca = authority(&short_ca_key);
    let key = ec();
    let leaf = |issuer: (&X509, &PKey<Private>), key: &PKey<Private>| {
        issue("Ana", key, Some(issuer), |b| {
            vec![
                SubjectAlternativeName::new()
                    .email("ana@example.org")
                    .build(&b.x509v3_context(Some(issuer.0), None))
                    .unwrap(),
            ]
        })
    };
    let cert = leaf((&short_ca, &short_ca_key), &key);
    let signed = signed_by(&cert, &[], &key, "ana@example.org");
    let (_, verdict, signer) =
        open_with(&signed, &Certificates::default(), &store(&[&short_ca])).unwrap();
    assert_eq!(verdict.signature, Signature::Weak("ana@example.org".into()));
    assert_eq!(results(&verdict), [("ana@example.org", SignerResult::Weak)]);
    // Not kept for writing back.
    let mut kept = Certificates::default();
    assert!(
        !learn(
            &mut kept,
            &signer.unwrap(),
            &verdict.signature,
            "ana@example.org"
        )
        .unwrap()
    );

    let ca_key = ec();
    let ca = authority(&ca_key);
    let short_key = rsa(1024);
    let cert = leaf((&ca, &ca_key), &short_key);
    let signed = signed_by(&cert, &[], &short_key, "ana@example.org");
    let (_, verdict, _) = open_with(&signed, &Certificates::default(), &store(&[&ca])).unwrap();
    assert_eq!(verdict.signature, Signature::Weak("ana@example.org".into()));
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/smime/{name}", env!("CARGO_MANIFEST_DIR"));
    crate::sys::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn crl_der(name: &str) -> Vec<u8> {
    openssl::x509::X509Crl::from_pem(&fixture(name))
        .unwrap()
        .to_der()
        .unwrap()
}

/// `signed` (a multipart/signed message), its SignedData carrying `crls`
/// as well: they aren't signed, so the signatures still match.
pub(crate) fn carrying_crls(signed: &[u8], crls: &[&[u8]]) -> Vec<u8> {
    let (_, head) = split(signed);
    let (content, signature) = signed_parts(signed).unwrap();
    let der = CmsContentInfo::from_der(&signature)
        .unwrap()
        .to_der()
        .unwrap();
    let with = der::SignedData::parse(&der).unwrap().with_crls(crls);
    let mut out = head;
    out.extend_from_slice(b"MIME-Version: 1.0\r\n");
    out.extend(multipart_signed(&content, &with, "sha-256"));
    out
}

/// RFC 8550 §2.1: a CRL the message carries, signed by the signer's
/// issuer, is read with it; one revoking nobody changes nothing.
#[test]
fn crls_carried_in_a_message_are_read() {
    let trusted = store(&[&X509::from_pem(&fixture("ca.pem")).unwrap()]);
    let raw = fixture("two-signers.eml");
    let revoking = carrying_crls(&raw, &[&crl_der("crl-bo-revoked.pem")]);
    let (_, verdict, _) = open_with(&revoking, &Certificates::default(), &trusted).unwrap();
    let mut found = results(&verdict);
    found.sort_by_key(|(who, _)| *who);
    assert_eq!(
        found,
        [
            ("ana@example.org", SignerResult::Good),
            ("bo@example.se", SignerResult::Revoked)
        ]
    );
    assert_eq!(
        verdict.signature,
        Signature::Revoked("bo@example.se".into())
    );
    assert_eq!(verdict.crls, [crl_der("crl-bo-revoked.pem")]);

    let empty = carrying_crls(&raw, &[&crl_der("crl-empty.pem")]);
    let (_, verdict, _) = open_with(&empty, &Certificates::default(), &trusted).unwrap();
    assert!(
        verdict
            .signers
            .iter()
            .all(|s| s.result == SignerResult::Good)
    );

    // A list only for authorities' certificates says nothing of theirs.
    let other = carrying_crls(&raw, &[&crl_der("crl-ca-only-empty.pem")]);
    let (_, verdict, _) = open_with(&other, &Certificates::default(), &trusted).unwrap();
    assert!(verdict.signature.good());
}

/// RFC 8550 §4.2: where the signed attributes name the signer's
/// certificate by its hash, a certificate with the same issuer and serial
/// number isn't taken for it.
#[test]
fn signing_certificate_attributes_pick_the_signers_certificate() {
    let ana = X509::from_pem(&fixture("ana.pem")).unwrap();
    let key = PKey::private_key_from_pem(&fixture("ana.key")).unwrap();
    let content = b"Content-Type: text/plain\r\n\r\nHi.\r\n";
    // OpenSSL writes signingCertificateV2 when asked for CAdES
    // (CMS_CADES, which the openssl crate doesn't name).
    let cades = CMSOptions::from_bits_retain(0x10_0000);
    let cms = CmsContentInfo::sign(
        Some(&ana),
        Some(&key),
        None,
        Some(content),
        CMSOptions::BINARY | CMSOptions::DETACHED | cades,
    )
    .unwrap()
    .to_der()
    .unwrap();
    let signed = der::SignedData::parse(&cms).unwrap();
    assert!(matches!(
        ess::named(&signed.signer_infos[0]),
        ess::Named::Hash(..)
    ));
    let candidates = |certs: &[X509]| -> Option<X509> {
        let list: Vec<(&X509, Option<Vec<u8>>)> =
            certs.iter().map(|c| (c, c.to_der().ok())).collect();
        signer_certificate(&signed.signer_infos[0], &list)
    };
    assert!(candidates(std::slice::from_ref(&ana)).is_some());
    // Ana's issuer and serial, on a certificate made with another key.
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    b.set_serial_number(ana.serial_number()).unwrap();
    b.set_subject_name(ana.subject_name()).unwrap();
    b.set_issuer_name(ana.issuer_name()).unwrap();
    let other = rsa(2048);
    b.set_pubkey(&other).unwrap();
    b.set_not_before(ana.not_before()).unwrap();
    b.set_not_after(ana.not_after()).unwrap();
    b.sign(&other, MessageDigest::sha256()).unwrap();
    let twin = b.build();
    assert!(candidates(std::slice::from_ref(&twin)).is_none());
    assert_eq!(
        candidates(&[twin, ana.clone()]).map(|c| fingerprint(&c)),
        Some(fingerprint(&ana))
    );
}

/// A critical nameConstraints extension (RFC 5280 §4.2.1.10) for
/// addresses: `permitted` and `excluded` rfc822Name subtrees.
fn mail_constraints(permitted: &[&str], excluded: &[&str]) -> X509Extension {
    let subtrees = |tag: u8, names: &[&str]| -> Vec<u8> {
        if names.is_empty() {
            return Vec::new();
        }
        let each: Vec<Vec<u8>> = names
            .iter()
            .map(|n| der::encode(der::SEQUENCE, &[&der::encode(0x81, &[n.as_bytes()])]))
            .collect();
        let each: Vec<&[u8]> = each.iter().map(Vec::as_slice).collect();
        der::encode(tag, &each)
    };
    let value = der::encode(
        der::SEQUENCE,
        &[&subtrees(0xa0, permitted), &subtrees(0xa1, excluded)],
    );
    X509Extension::new_from_der(
        &Asn1Object::from_str("2.5.29.30").unwrap(),
        true,
        &openssl::asn1::Asn1OctetString::new_from_bytes(&value).unwrap(),
    )
    .unwrap()
}

/// RFC 9598 §6: an internationalized address is within an authority's
/// constraint by its domain in A-labels. OpenSSL refuses those that are;
/// they verify here, and those that aren't still don't.
#[test]
fn name_constraints_cover_internationalized_addresses_by_their_domain() {
    let ca_key = ec();
    let ca = issue("Constrained CA", &ca_key, None, |_| {
        vec![
            BasicConstraints::new().critical().ca().build().unwrap(),
            KeyUsage::new()
                .critical()
                .key_cert_sign()
                .crl_sign()
                .build()
                .unwrap(),
            mail_constraints(
                &["xn--pss25c.example.com"],
                &["xn--pss25c.example.com.evil"],
            ),
        ]
    });
    let trusted = store(&[&ca]);
    let signed_as = |mailbox: &str, from: &str| {
        let key = ec();
        let cert = issue("Doctor", &key, Some((&ca, &ca_key)), |b| {
            vec![
                SubjectAlternativeName::new()
                    .other_name2(mailbox_oid(), &utf8_string(mailbox))
                    .build(&b.x509v3_context(Some(&ca), None))
                    .unwrap(),
            ]
        });
        let signed = signed_by(&cert, &[], &key, from);
        let signature = open_with(&signed, &Certificates::default(), &trusted)
            .unwrap()
            .1
            .signature;
        // What OpenSSL alone says of the chain.
        let alone = {
            let mut context = openssl::x509::X509StoreContext::new().unwrap();
            let none = Stack::new().unwrap();
            context
                .init(&trusted, &cert, &none, |c| {
                    Ok((c.verify_cert()?, c.error().as_raw()))
                })
                .unwrap()
        };
        (signature, alone)
    };
    assert_eq!(
        signed_as("医生@xn--pss25c.example.com", "医生@大学.example.com"),
        (
            Signature::Good("医生@xn--pss25c.example.com".into()),
            // X509_V_ERR_PERMITTED_VIOLATION
            (false, 47)
        )
    );
    assert_eq!(
        signed_as("医生@other.example", "医生@other.example").0,
        Signature::Untrusted("医生@other.example".into())
    );
}

/// An identity for `address` issued by `ca`, its key usage `usage`.
fn identity(
    ca: (&X509, &PKey<Private>),
    cn: &str,
    address: &str,
    usage: &mut KeyUsage,
) -> (X509, PKey<Private>) {
    let key = rsa(2048);
    let cert = issue(cn, &key, Some(ca), |b| {
        vec![
            SubjectAlternativeName::new()
                .email(address)
                .build(&b.x509v3_context(Some(ca.0), None))
                .unwrap(),
            usage.critical().build().unwrap(),
            ExtendedKeyUsage::new().email_protection().build().unwrap(),
        ]
    });
    (cert, key)
}

pub(super) fn pem_pair(cert: &X509, chain: &X509, key: &PKey<Private>) -> (String, String) {
    let mut pem = String::from_utf8(cert.to_pem().unwrap()).unwrap();
    pem.push_str(&String::from_utf8(chain.to_pem().unwrap()).unwrap());
    let key = String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap();
    (pem, key)
}

/// RFC 8550 §3: a signature by a certificate for the Sender, not the
/// From, is said to be the Sender's, sent for the From; its certificate
/// is kept for the Sender.
#[test]
fn a_senders_signature_is_shown_as_sent_for_the_from() {
    let ca_key = ec();
    let ca = authority(&ca_key);
    let (bo, key) = identity(
        (&ca, &ca_key),
        "Bo",
        "bo@example.se",
        KeyUsage::new().digital_signature().key_encipherment(),
    );
    let content = b"Content-Type: text/plain\r\n\r\nFor Ana.\r\n";
    let mut raw = b"From: Ana <ana@example.org>\r\nSender: Bo <bo@example.se>\r\nTo: cy@example.com\r\nSubject: Hi\r\nMIME-Version: 1.0\r\n".to_vec();
    raw.extend(sign_part(&bo, &[], &key, content).unwrap());
    let (_, verdict, signer) = open_with(&raw, &Certificates::default(), &store(&[&ca])).unwrap();
    assert_eq!(
        verdict.signature,
        Signature::OnBehalf {
            who: "bo@example.se".into(),
            vouched: true
        }
    );
    assert!(!verdict.signature.good());
    let mut kept = Certificates::default();
    assert!(learn_from_message(
        &mut kept,
        &signer.unwrap(),
        &verdict,
        "ana@example.org"
    ));
    assert!(kept.has_cert("bo@example.se") && !kept.has_cert("ana@example.org"));

    // Without a trusted authority: said too.
    let (_, verdict, _) = open_with(&raw, &Certificates::default(), &store(&[])).unwrap();
    assert_eq!(
        verdict.signature,
        Signature::OnBehalf {
            who: "bo@example.se".into(),
            vouched: false
        }
    );
    // No Sender, or another one: someone else's signature.
    let other = String::from_utf8(raw.clone())
        .unwrap()
        .replace("Sender: Bo <bo@example.se>", "Sender: dee@example.net");
    let (_, verdict, _) =
        open_with(other.as_bytes(), &Certificates::default(), &store(&[&ca])).unwrap();
    assert_eq!(
        verdict.signature,
        Signature::OtherSender("bo@example.se".into())
    );
}

/// RFC 8551 §2.5.3: with a certificate for signing and another for
/// encrypting, the signature names the second, which the receiver keeps
/// and encrypts to, with the capabilities the signature announced.
#[test]
fn the_certificate_a_signer_prefers_is_kept_for_encrypting() {
    let ca_key = ec();
    let ca = authority(&ca_key);
    let (signing, signing_key) = identity(
        (&ca, &ca_key),
        "Ana",
        "ana@example.org",
        KeyUsage::new().digital_signature(),
    );
    let (encrypting, encrypting_key) = identity(
        (&ca, &ca_key),
        "Ana",
        "ana@example.org",
        KeyUsage::new().key_encipherment(),
    );
    let ana = Certificates {
        own: vec![
            pem_pair(&signing, &ca, &signing_key),
            pem_pair(&encrypting, &ca, &encrypting_key),
        ],
        ..Default::default()
    };
    let signed = protect_with(&ana, MESSAGE, "ana@example.org", &[], true, false).unwrap();
    let (_, verdict, signer) =
        open_with(&signed, &Certificates::default(), &store(&[&ca])).unwrap();
    assert_eq!(verdict.signature, Signature::Good("ana@example.org".into()));
    assert_eq!(
        verdict.encryption,
        [(signing.to_der().unwrap(), encrypting.to_der().unwrap())]
    );
    let mut bo = Certificates::default();
    assert!(learn_from_message(
        &mut bo,
        &signer.unwrap(),
        &verdict,
        "ana@example.org"
    ));
    assert_eq!(
        bo.encryption_certificate("ana@example.org")
            .map(|c| fingerprint(&c)),
        Some(fingerprint(&encrypting))
    );
    assert!(
        bo.capabilities
            .iter()
            .any(|c| c.fingerprint == fingerprint(&encrypting))
    );
    // Both are kept; reading the next message changes nothing.
    assert_eq!(bo.others.len(), 2);
    let (_, again, signer) = open_with(&signed, &Certificates::default(), &store(&[&ca])).unwrap();
    assert!(!learn_from_message(
        &mut bo,
        &signer.unwrap(),
        &again,
        "ana@example.org"
    ));
    // Mail to Ana is now encrypted to that certificate.
    let sent = protect_with(
        &with_own_identity(&bo),
        MESSAGE,
        "bo@example.se",
        &["ana@example.org".into()],
        false,
        true,
    )
    .unwrap();
    let der = mailparse::parse_mail(&sent)
        .unwrap()
        .get_body_raw()
        .unwrap();
    let only = |cert: &X509, key: &PKey<Private>| Certificates {
        own: vec![pem_pair(cert, &ca, key)],
        ..Default::default()
    };
    assert!(decrypt(&der, &only(&encrypting, &encrypting_key)).is_some());
    assert!(decrypt(&der, &only(&signing, &signing_key)).is_none());

    // Without the attribute, a signing-only certificate's twin for
    // encrypting, carried in the message, is taken.
    let signed = signed_by(
        &signing,
        std::slice::from_ref(&encrypting),
        &signing_key,
        "ana@example.org",
    );
    let (_, verdict, _) = open_with(&signed, &Certificates::default(), &store(&[&ca])).unwrap();
    assert_eq!(
        verdict.encryption,
        [(signing.to_der().unwrap(), encrypting.to_der().unwrap())]
    );
    // One that doesn't verify for a vouched signer isn't.
    let stranger_key = ec();
    let stranger = authority(&stranger_key);
    let (elsewhere, _) = identity(
        (&stranger, &stranger_key),
        "Ana",
        "ana@example.org",
        KeyUsage::new().key_encipherment(),
    );
    let signed = signed_by(
        &signing,
        std::slice::from_ref(&elsewhere),
        &signing_key,
        "ana@example.org",
    );
    let (_, verdict, _) = open_with(&signed, &Certificates::default(), &store(&[&ca])).unwrap();
    assert!(verdict.encryption.is_empty());
}

/// `certs`, with an identity of Bo's own to send from.
pub(super) fn with_own_identity(certs: &Certificates) -> Certificates {
    let mut writer = certs.clone();
    let key = rsa(2048);
    let cert = issue("Bo", &key, None, |b| {
        vec![
            SubjectAlternativeName::new()
                .email("bo@example.se")
                .build(&b.x509v3_context(None, None))
                .unwrap(),
        ]
    });
    writer.own.push((
        String::from_utf8(cert.to_pem().unwrap()).unwrap(),
        String::from_utf8(key.private_key_to_pem_pkcs8().unwrap()).unwrap(),
    ));
    writer
}
