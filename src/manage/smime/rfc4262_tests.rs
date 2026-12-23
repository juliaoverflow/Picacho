//! RFC 4262: certificates that list their holder's S/MIME capabilities,
//! and what mail to them is encrypted with.
use super::capabilities::Capabilities;
use super::keys::Algorithm;
use super::modern_tests::{Ca, Pair, ca, enveloped, generate, others, post_quantum, usage};
use super::rfc8550_tests::issue;
use super::*;
use openssl::asn1::{Asn1Object, Asn1OctetString};
use openssl::x509::X509Extension;
use openssl::x509::extension::{ExtendedKeyUsage, KeyUsage, SubjectAlternativeName};

const MESSAGE: &[u8] = b"From: Bo <bo@example.se>\r\nTo: ana@example.org\r\nSubject: Plans\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nMeet at noon.\r\n";
const ANA: &str = "ana@example.org";
const BO: &str = "bo@example.se";
const CY: &str = "cy@example.com";
const GCM: &str = "2.16.840.1.101.3.4.1.46";
const CBC: &str = "2.16.840.1.101.3.4.1.42";

/// des-ede3-cbc, 1.2.840.113549.3.7.
const TRIPLE_DES: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x03, 0x07];
/// rc2-cbc, 1.2.840.113549.3.2.
const RC2: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x03, 0x02];
/// 1.3.6.1.4.1.99999.1, which is nobody's.
const UNKNOWN: &[u8] = &[0x2b, 0x06, 0x01, 0x04, 0x01, 0x86, 0x8d, 0x1f, 0x01];

fn capability(oid: &[u8], parameters: &[u8]) -> Vec<u8> {
    der::encode(der::SEQUENCE, &[&der::oid(oid), parameters])
}

fn sequence(parts: &[Vec<u8>]) -> Vec<u8> {
    let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    der::encode(der::SEQUENCE, &parts)
}

fn list(oids: &[&[u8]]) -> Vec<u8> {
    sequence(&oids.iter().map(|o| capability(o, &[])).collect::<Vec<_>>())
}

fn gcm_first() -> Vec<u8> {
    list(&[oids::AES256_GCM, oids::AES256_CBC])
}

fn extension(value: &[u8], critical: bool) -> X509Extension {
    X509Extension::new_from_der(
        &Asn1Object::from_str("1.2.840.113549.1.9.15").unwrap(),
        critical,
        &Asn1OctetString::new_from_bytes(value).unwrap(),
    )
    .unwrap()
}

/// `address`'s certificate for `key`, with `extra` extensions.
fn certify(
    ca: &Ca,
    address: &str,
    key: &PKey<Private>,
    usage: &KeyUsage,
    extra: Vec<X509Extension>,
) -> X509 {
    issue(address, key, Some((&ca.cert, &ca.key)), |b| {
        let mut all = vec![
            SubjectAlternativeName::new()
                .email(address)
                .build(&b.x509v3_context(Some(&ca.cert), None))
                .unwrap(),
            usage.build().unwrap(),
            ExtendedKeyUsage::new().email_protection().build().unwrap(),
        ];
        all.extend(extra);
        all
    })
}

/// An encryption certificate for `address` listing `capabilities`.
fn listing(ca: &Ca, address: &str, algorithm: Algorithm, capabilities: &[u8]) -> Pair {
    let key = generate(algorithm);
    let extra = vec![extension(capabilities, false)];
    let cert = certify(ca, address, &key, &takes_keys(algorithm), extra);
    (cert, key)
}

fn takes_keys(algorithm: Algorithm) -> KeyUsage {
    match algorithm {
        Algorithm::Rsa => {
            let mut usage = KeyUsage::new();
            usage.digital_signature().key_encipherment();
            usage
        }
        Algorithm::Ec => {
            let mut usage = KeyUsage::new();
            usage.digital_signature().key_agreement();
            usage
        }
        _ => usage(algorithm),
    }
}

fn cipher(certs: &Certificates, to: &[&X509]) -> ContentCipher {
    let to: Vec<X509> = to.iter().map(|c| (*c).clone()).collect();
    capabilities::content_cipher(certs, &to)
}

/// The cipher for a certificate with these extensions and nothing learned.
fn cipher_with(ca: &Ca, key: &PKey<Private>, extra: Vec<X509Extension>) -> ContentCipher {
    let cert = certify(ca, ANA, key, &takes_keys(Algorithm::Ec), extra);
    assert!(profile::encrypts(&cert), "still encrypted to");
    cipher(&others(&[&cert]), &[&cert])
}

fn learn_at(certs: &mut Certificates, cert: &X509, time: i64, algorithms: &[&str]) -> bool {
    learn_capabilities(
        certs,
        &Verdict {
            capabilities: vec![Capabilities {
                fingerprint: fingerprint(cert),
                signing_time: time,
                algorithms: algorithms.iter().map(|a| (*a).to_owned()).collect(),
            }],
            ..Verdict::default()
        },
    )
}

/// The first mail to someone, before any signed mail from them, is sent
/// with what their certificate lists, whatever its key.
#[test]
fn a_certificates_capabilities_choose_the_cipher() {
    let ca = ca();
    let mut kinds = vec![
        Algorithm::Rsa,
        Algorithm::Ec,
        Algorithm::X25519,
        Algorithm::X448,
    ];
    if post_quantum() {
        kinds.push(Algorithm::MlKem768);
    }
    for algorithm in kinds {
        for (capabilities, expected) in [
            (gcm_first(), "smime-type=authEnveloped-data;"),
            (
                list(&[oids::AES256_CBC, oids::AES256_GCM]),
                "smime-type=enveloped-data;",
            ),
        ] {
            let ana = listing(&ca, ANA, algorithm, &capabilities);
            let bo = others(&[&ana.0]);
            let sent = protect_with(&bo, MESSAGE, BO, &[ANA.into()], false, true).unwrap();
            assert!(
                String::from_utf8_lossy(&sent).contains(expected),
                "{algorithm:?}"
            );
            let opened = decrypt(&enveloped(&sent), &ca.own(&[&ana])).unwrap();
            assert!(String::from_utf8_lossy(&opened).contains("Meet at noon."));
        }
    }
}

#[test]
fn a_certificate_without_capabilities_gets_cbc() {
    let ca = ca();
    let key = generate(Algorithm::Ec);
    assert_eq!(cipher_with(&ca, &key, vec![]), ContentCipher::Aes256Cbc);
}

/// Whatever a certificate lists, nothing under AES-256 is sent, and what
/// isn't known, or is for something else, is passed over.
#[test]
fn weak_and_unknown_capabilities_are_ignored() {
    let ca = ca();
    let key = generate(Algorithm::Ec);
    let with = |value: Vec<u8>| cipher_with(&ca, &key, vec![extension(&value, false)]);
    // RC2 with its 40-bit effective key length (RFC 2268 §6) as parameter.
    let rc2 = capability(RC2, &der::encode(der::INTEGER, &[&[0xa0]]));
    for value in [
        list(&[]),
        list(&[UNKNOWN]),
        list(&[TRIPLE_DES]),
        list(&[TRIPLE_DES, oids::AES128_CBC]),
        list(&[oids::AES128_GCM]),
        list(&[Algorithm::MlKem768.oid()]),
        sequence(std::slice::from_ref(&rc2)),
    ] {
        assert_eq!(with(value), ContentCipher::Aes256Cbc);
    }
    // 2.25 and a UUID: an arc past 64 bits.
    let mut uuid = vec![0x69, 0x83];
    uuid.extend([0xff; 17]);
    uuid.push(0x7f);
    let mixed = [
        rc2,
        capability(&uuid, &[]),
        capability(UNKNOWN, &der::encode(der::SEQUENCE, &[&[der::NULL, 0]])),
        capability(TRIPLE_DES, &[]),
        capability(Algorithm::X25519.oid(), &[]),
        capability(oids::AES256_GCM, &[]),
        capability(oids::AES256_CBC, &[]),
    ];
    assert_eq!(with(sequence(&mixed)), ContentCipher::Aes256Gcm);
}

/// An extension that can't be relied on is as none: the certificate is
/// still written to, with the usual cipher.
#[test]
fn malformed_and_repeated_extensions_are_ignored() {
    let ca = ca();
    let key = generate(Algorithm::Ec);
    let good = gcm_first();
    let one = |value: &[u8]| cipher_with(&ca, &key, vec![extension(value, false)]);
    assert_eq!(one(&good), ContentCipher::Aes256Gcm);

    let gcm = capability(oids::AES256_GCM, &[]);
    let null = [der::NULL, 0];
    let mut padded = vec![0x80];
    padded.extend(oids::AES256_GCM);
    let mut unfinished = oids::AES256_GCM.to_vec();
    unfinished.push(0x86);
    let mut nested = der::encode(der::SEQUENCE, &[]);
    for _ in 0..200 {
        nested = der::encode(der::SEQUENCE, &[&nested]);
    }
    let mut malformed = vec![
        Vec::new(),
        null.to_vec(),
        der::encode(der::SET, &[&gcm]),
        // The OID without its SMIMECapability, and one with no OID.
        der::encode(der::SEQUENCE, &[&der::oid(oids::AES256_GCM)]),
        sequence(&[gcm.clone(), der::encode(der::SEQUENCE, &[])]),
        // Two parameters.
        sequence(&[capability(oids::AES256_GCM, &[null, null].concat())]),
        sequence(&[capability(&[], &[])]),
        sequence(&[gcm.clone(), capability(&padded, &[])]),
        sequence(&[gcm.clone(), capability(&unfinished, &[])]),
        // Something after the list, and an indefinite length.
        [good.as_slice(), &null].concat(),
        [&[der::SEQUENCE, 0x80], gcm.as_slice(), &[0, 0]].concat(),
        vec![der::SEQUENCE, 0x84, 0xff, 0xff, 0xff, 0xff],
        nested,
        // Well-formed, but over 4096 octets.
        sequence(&vec![gcm.clone(); 400]),
    ];
    malformed.extend((1..good.len()).map(|n| good[..n].to_vec()));
    for value in malformed {
        assert_eq!(one(&value), ContentCipher::Aes256Cbc, "{value:02x?}");
    }
    // Any octet changed: never a panic.
    for at in 0..good.len() {
        for changed in [0x00, 0x7f, 0x80, 0xff] {
            let mut value = good.clone();
            value[at] = changed;
            one(&value);
        }
    }
    // RFC 5280 §4.2: no extension twice, even saying the same.
    let twice = vec![extension(&good, false), extension(&good, false)];
    assert_eq!(cipher_with(&ca, &key, twice), ContentCipher::Aes256Cbc);
    // RFC 4262 §2: MUST NOT be marked critical.
    let critical = vec![extension(&good, true)];
    assert_eq!(cipher_with(&ca, &key, critical), ContentCipher::Aes256Cbc);
}

/// RFC 4262 §3 and §4: what someone's signed mail said is used over their
/// certificate's list, unless it is from before the certificate.
#[test]
fn signed_mail_since_the_certificate_overrides_its_list() {
    let ca = ca();
    let cbc_first = list(&[oids::AES256_CBC, oids::AES256_GCM]);
    for (listed, announced, by_certificate, by_mail) in [
        (
            gcm_first(),
            [CBC, GCM],
            ContentCipher::Aes256Gcm,
            ContentCipher::Aes256Cbc,
        ),
        (
            cbc_first,
            [GCM, CBC],
            ContentCipher::Aes256Cbc,
            ContentCipher::Aes256Gcm,
        ),
    ] {
        let (cert, _) = listing(&ca, ANA, Algorithm::Ec, &listed);
        let issued = unix(cert.not_before());
        for (time, expected) in [
            (issued - 1, by_certificate),
            (issued, by_mail),
            (issued + 60, by_mail),
        ] {
            let mut bo = others(&[&cert]);
            assert_eq!(cipher(&bo, &[&cert]), by_certificate);
            assert!(learn_at(&mut bo, &cert, time, &announced));
            assert_eq!(cipher(&bo, &[&cert]), expected, "{}", time - issued);
        }
    }
    // An older list still counts where the certificate has none to use.
    let key = generate(Algorithm::Ec);
    for extra in [vec![], vec![extension(&[der::NULL, 0], false)]] {
        let cert = certify(&ca, ANA, &key, &takes_keys(Algorithm::Ec), extra);
        let mut bo = others(&[&cert]);
        let before = unix(cert.not_before()) - 60;
        assert!(learn_at(&mut bo, &cert, before, &[GCM, CBC]));
        assert_eq!(cipher(&bo, &[&cert]), ContentCipher::Aes256Gcm);
    }
}

/// The same with real signed mail, whose list goes to the encryption
/// certificate it names, not only the signer's own.
#[test]
fn announced_capabilities_override_the_encryption_certificates_list() {
    let ca = ca();
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    let cbc_only = list(&[oids::AES256_CBC]);
    let encrypting = listing(&ca, ANA, Algorithm::X25519, &cbc_only);
    let mut bo = others(&[&encrypting.0]);
    assert_eq!(cipher(&bo, &[&encrypting.0]), ContentCipher::Aes256Cbc);
    let ana = ca.own(&[&signing, &encrypting]);
    let signed = protect_with(&ana, MESSAGE, ANA, &[], true, false).unwrap();
    let (_, verdict, signer) = open_with(&signed, &bo, &ca.store()).unwrap();
    assert!(learn_from_message(&mut bo, &signer.unwrap(), &verdict, ANA));
    assert_eq!(cipher(&bo, &[&encrypting.0]), ContentCipher::Aes256Gcm);
}

/// Mail naming its signer by key identifier, from before their certificate
/// was renewed with the same key, verifies with the new one; its older list
/// doesn't replace what the new certificate says.
#[test]
fn mail_from_before_a_renewal_doesnt_override_the_new_certificate() {
    use openssl::x509::extension::SubjectKeyIdentifier;
    let ca = ca();
    let key = generate(Algorithm::Rsa);
    let certificate = |capabilities: &[u8]| {
        issue(ANA, &key, Some((&ca.cert, &ca.key)), |b| {
            let context = b.x509v3_context(Some(&ca.cert), None);
            vec![
                SubjectAlternativeName::new()
                    .email(ANA)
                    .build(&context)
                    .unwrap(),
                SubjectKeyIdentifier::new().build(&context).unwrap(),
                extension(capabilities, false),
            ]
        })
    };
    let old = certificate(&list(&[oids::AES256_CBC]));
    let content = b"Content-Type: text/plain\r\n\r\nHi.\r\n";
    // OpenSSL's own list puts AES-256 CBC first.
    let signature = CmsContentInfo::sign(
        Some(&old),
        Some(&key),
        None,
        Some(content),
        CMSOptions::DETACHED | CMSOptions::BINARY | CMSOptions::USE_KEYID | CMSOptions::CMS_NOCERTS,
    )
    .unwrap()
    .to_der()
    .unwrap();
    let mut raw = b"From: ana@example.org\r\nSubject: Hi\r\nMIME-Version: 1.0\r\n".to_vec();
    raw.extend(multipart_signed(content, &signature, "sha-256"));
    // Certificates count time in seconds.
    crate::sys::thread::sleep(std::time::Duration::from_millis(1100));
    let new = certificate(&gcm_first());

    let mut bo = others(&[&new]);
    let (_, verdict, signer) = open_with(&raw, &bo, &ca.store()).unwrap();
    assert!(verdict.signature.good(), "{verdict:?}");
    assert!(learn_from_message(&mut bo, &signer.unwrap(), &verdict, ANA));
    assert_eq!(bo.capabilities[0].fingerprint, fingerprint(&new));
    assert_eq!(cipher(&bo, &[&new]), ContentCipher::Aes256Gcm);
}

/// One message to people known by their certificate, by their mail and not
/// at all: AES-256 GCM only where all of them are known to prefer it.
#[test]
fn several_recipients_get_gcm_only_when_all_prefer_it() {
    let ca = ca();
    let by_certificate = listing(&ca, ANA, Algorithm::X25519, &gcm_first());
    let by_mail = ca.both(CY, Algorithm::Rsa);
    let mut readers = vec![&by_certificate, &by_mail];
    let kem =
        post_quantum().then(|| listing(&ca, "di@example.net", Algorithm::MlKem768, &gcm_first()));
    readers.extend(&kem);
    let certs: Vec<&X509> = readers.iter().map(|(c, _)| c).collect();
    let mut bo = others(&certs);
    assert_eq!(cipher(&bo, &certs), ContentCipher::Aes256Cbc, "Cy unknown");
    let now = chrono::Utc::now().timestamp();
    assert!(learn_at(&mut bo, &by_mail.0, now, &[GCM, CBC]));
    assert_eq!(cipher(&bo, &certs), ContentCipher::Aes256Gcm);

    let to: Vec<String> = certs.iter().flat_map(|c| emails(c)).collect();
    let sent = protect_with(&bo, MESSAGE, BO, &to, false, true).unwrap();
    assert!(String::from_utf8_lossy(&sent).contains("smime-type=authEnveloped-data;"));
    for reader in readers {
        assert!(decrypt(&enveloped(&sent), &ca.own(&[reader])).is_some());
    }

    let weak = listing(&ca, "ed@example.net", Algorithm::Rsa, &list(&[TRIPLE_DES]));
    let mut with_weak = certs.clone();
    with_weak.push(&weak.0);
    assert_eq!(cipher(&bo, &with_weak), ContentCipher::Aes256Cbc);
}
