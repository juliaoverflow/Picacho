//! Ed25519 (RFC 8419), X25519 (RFC 8418), ML-DSA (RFC 9882) and ML-KEM (RFC
//! 9936, RFC 9629) mail, with the RFCs' own examples, the `openssl` command
//! line and messages Bouncy Castle wrote.
use super::keys::{Algorithm, seed_key};
use super::rfc8550_tests::{authority, ec, issue, pem_pair, rsa, signed_by, store};
use super::tests::openssl_cli;
use super::*;
use crate::manage::compose_rules::KeyState;
use openssl::x509::extension::{ExtendedKeyUsage, KeyUsage, SubjectAlternativeName};

const MESSAGE: &[u8] = b"From: Ana <ana@example.org>\r\nTo: bo@example.se\r\nSubject: Plans\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nMeet at noon.\r\n";
const ANA: &str = "ana@example.org";
const BO: &str = "bo@example.se";

const ML_DSA: [(Algorithm, &str); 3] = [
    (Algorithm::MlDsa44, "44"),
    (Algorithm::MlDsa65, "65"),
    (Algorithm::MlDsa87, "87"),
];
const ML_KEM: [(Algorithm, &str); 3] = [
    (Algorithm::MlKem512, "512"),
    (Algorithm::MlKem768, "768"),
    (Algorithm::MlKem1024, "1024"),
];

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/smime/{name}", env!("CARGO_MANIFEST_DIR"));
    crate::sys::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn pem_der(pem: &[u8]) -> Vec<u8> {
    use base64::Engine as _;
    let text: String = std::str::from_utf8(pem)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with("-----"))
        .collect();
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .unwrap()
}

/// Whether the OpenSSL linked has ML-DSA and ML-KEM in CMS; with an older
/// one the tests that need them pass by doing nothing.
pub(super) fn post_quantum() -> bool {
    let has = Algorithm::MlDsa65.supported() && Algorithm::MlKem768.supported();
    if !has {
        eprintln!(
            "skipped: {} has no ML-KEM in CMS",
            openssl::version::version()
        );
    }
    has
}

/// Whether the `openssl` command line opens RFC 9936's example.
fn cli_post_quantum() -> bool {
    let key = format!(
        "{}/tests/fixtures/smime/rfc/rfc9936-ml-kem-512-key.pem",
        env!("CARGO_MANIFEST_DIR")
    );
    openssl_cli(
        ["cms", "-decrypt", "-inform", "PEM", "-inkey", &key],
        Some(&fixture("rfc/rfc9936-ml-kem-512-encrypted.pem")),
    )
    .is_ok_and(|o| o.stdout == b"Hello, world!")
}

/// Whether the `openssl` command line checks `algorithm` in CMS (3.0's can't
/// check Ed25519).
fn cli_signs(algorithm: Algorithm) -> bool {
    if algorithm.ml_dsa() {
        return cli_post_quantum();
    }
    let signed = fixture("bouncy-castle/ed25519-signed.pem");
    openssl_cli(
        ["cms", "-verify", "-noverify", "-inform", "PEM"],
        Some(&signed),
    )
    .is_ok_and(|o| o.status.success())
}

pub(super) fn generate(algorithm: Algorithm) -> PKey<Private> {
    let mut seed = [0; 64];
    openssl::rand::rand_bytes(&mut seed).unwrap();
    match algorithm {
        Algorithm::Rsa => rsa(2048),
        Algorithm::Ec => ec(),
        Algorithm::Ed25519 => PKey::generate_ed25519().unwrap(),
        Algorithm::X25519 => PKey::generate_x25519().unwrap(),
        Algorithm::X448 => PKey::generate_x448().unwrap(),
        a if a.ml_dsa() => seed_key(a, &seed[..32]).unwrap(),
        a if a.ml_kem() => seed_key(a, &seed).unwrap(),
        other => panic!("{other:?}"),
    }
}

/// The key usage each algorithm's certificates have (RFC 8410 §5, RFC 9881
/// §5, RFC 9935 §5).
pub(super) fn usage(algorithm: Algorithm) -> KeyUsage {
    let mut usage = KeyUsage::new();
    usage.critical();
    if algorithm.signs() {
        usage.digital_signature();
    } else if algorithm.ml_kem() {
        usage.key_encipherment();
    } else {
        usage.key_agreement();
    }
    usage
}

pub(super) struct Ca {
    pub cert: X509,
    pub key: PKey<Private>,
}

pub(super) fn ca() -> Ca {
    let key = ec();
    Ca {
        cert: authority(&key),
        key,
    }
}

pub(super) type Pair = (X509, PKey<Private>);

impl Ca {
    fn certify(&self, address: &str, key: PKey<Private>, usage: &KeyUsage) -> Pair {
        let cert = issue(address, &key, Some((&self.cert, &self.key)), |b| {
            vec![
                SubjectAlternativeName::new()
                    .email(address)
                    .build(&b.x509v3_context(Some(&self.cert), None))
                    .unwrap(),
                usage.build().unwrap(),
                ExtendedKeyUsage::new().email_protection().build().unwrap(),
            ]
        });
        (cert, key)
    }
    pub fn identity(&self, address: &str, algorithm: Algorithm) -> Pair {
        self.certify(address, generate(algorithm), &usage(algorithm))
    }
    /// An RSA or EC identity that signs and encrypts.
    pub fn both(&self, address: &str, algorithm: Algorithm) -> Pair {
        let mut usage = KeyUsage::new();
        usage.digital_signature();
        if algorithm == Algorithm::Rsa {
            usage.key_encipherment();
        } else {
            usage.key_agreement();
        }
        self.certify(address, generate(algorithm), &usage)
    }
    pub fn own(&self, pairs: &[&Pair]) -> Certificates {
        Certificates {
            own: pairs
                .iter()
                .map(|(cert, key)| pem_pair(cert, &self.cert, key))
                .collect(),
            ..Default::default()
        }
    }
    pub fn store(&self) -> openssl::x509::store::X509Store {
        store(&[&self.cert])
    }
}

pub(super) fn others(certs: &[&X509]) -> Certificates {
    Certificates {
        others: certs
            .iter()
            .map(|c| String::from_utf8(c.to_pem().unwrap()).unwrap())
            .collect(),
        ..Default::default()
    }
}

pub(super) fn enveloped(message: &[u8]) -> Vec<u8> {
    mailparse::parse_mail(message)
        .unwrap()
        .get_body_raw()
        .unwrap()
}

fn encrypted_to(certs: &[&X509], cipher: Cipher) -> Vec<u8> {
    let mut stack = Stack::new().unwrap();
    for cert in certs {
        stack.push((*cert).clone()).unwrap();
    }
    x25519::encrypt(&stack, b"Content-Type: text/plain\r\n\r\nHi.\r\n", cipher).unwrap()
}

fn chosen(certs: &Certificates, address: &str) -> Option<String> {
    certs
        .encryption_certificate(address)
        .map(|c| fingerprint(&c))
}

/// Files for the `openssl` command line, removed when done.
struct Files(std::path::PathBuf);
impl Files {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-modern-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn put(&self, name: &str, data: &[u8]) -> String {
        let path = self.0.join(name);
        crate::sys::fs::write(&path, data).unwrap();
        path.to_str().unwrap().to_owned()
    }
    /// `pair`'s certificate and key.
    fn pair(&self, pair: &Pair) -> (String, String) {
        (
            self.put("cert.pem", &pair.0.to_pem().unwrap()),
            self.put("key.pem", &pair.1.private_key_to_pem_pkcs8().unwrap()),
        )
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

fn cli(args: &[&str], input: Option<&[u8]>) -> Option<Vec<u8>> {
    let output = openssl_cli(args, input).unwrap();
    if !output.status.success() {
        eprintln!("{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    output.status.success().then_some(output.stdout)
}

/// OpenSSL 4.1, which we build in and develop with, has them all: were
/// `supported` to break, the tests below would pass by doing nothing.
#[test]
fn a_current_openssl_has_every_algorithm() {
    if openssl::version::number() >= 0x4010_0000 {
        for (algorithm, _) in ML_DSA.iter().chain(&ML_KEM) {
            assert!(algorithm.supported(), "{algorithm:?}");
        }
    }
}

// Certificates and keys.

#[test]
fn certificates_name_their_keys_algorithm_and_use() {
    let of = |name: &str| X509::from_pem(&fixture(name)).unwrap();
    let agreement = of("rfc/rfc8410-x25519-certificate.pem");
    assert_eq!(Algorithm::of(&agreement), Algorithm::X25519);
    assert!(profile::encrypts(&agreement) && !profile::signs(&agreement));
    for (algorithm, n) in ML_DSA {
        let cert = of(&format!("rfc/rfc9881-ml-dsa-{n}-certificate.pem"));
        assert_eq!(Algorithm::of(&cert), algorithm);
        assert_eq!(keys::description(&cert), format!("ML-DSA-{n}"));
        assert!(profile::signs(&cert) && !profile::for_encrypting(&cert));
    }
    for (algorithm, n) in ML_KEM {
        let cert = of(&format!("rfc/rfc9935-ml-kem-{n}-certificate.pem"));
        assert_eq!(Algorithm::of(&cert), algorithm);
        assert_eq!(keys::description(&cert), format!("ML-KEM-{n}"));
        assert!(profile::for_encrypting(&cert) && !profile::signs(&cert));
        assert_eq!(profile::encrypts(&cert), algorithm.supported());
        assert_eq!(
            profile::purpose(&cert),
            profile::Purpose::EncryptingPostQuantum
        );
    }
    let ca = ca();
    assert_eq!(keys::description(&ca.cert), "EC P-256");
    let rsa = ca.both(ANA, Algorithm::Rsa).0;
    assert_eq!(keys::description(&rsa), "RSA 2048");
    assert!(info(&rsa, true).key == "RSA 2048" && !info(&rsa, true).post_quantum);
}

/// RFC 9629 §3: an ML-KEM certificate with a key usage needs keyEncipherment;
/// RFC 8410 §5: an X25519 one keyAgreement. With none, neither signs.
#[test]
fn key_usage_is_honoured_for_the_new_algorithms() {
    let ca = ca();
    let mut kinds = vec![Algorithm::X25519];
    if post_quantum() {
        kinds.push(Algorithm::MlKem768);
    }
    for algorithm in kinds {
        let key = generate(algorithm);
        let (right, _) = ca.certify(BO, key.clone(), &usage(algorithm));
        assert!(profile::encrypts(&right), "{algorithm:?}");
        let mut wrong = KeyUsage::new();
        if algorithm.ml_kem() {
            wrong.key_agreement();
        } else {
            wrong.key_encipherment();
        }
        let (wrong, _) = ca.certify(BO, key.clone(), &wrong);
        assert!(!profile::encrypts(&wrong), "{algorithm:?}");
        assert_eq!(others(&[&wrong]).encryption_state(BO), KeyState::Missing);
        let bare = issue("Bo", &key, Some((&ca.cert, &ca.key)), |_| Vec::new());
        assert!(profile::encrypts(&bare) && !profile::signs(&bare));
    }
}

/// RFC 9881 §6, RFC 9935 §6 and RFC 8410 §7: every private key form the
/// RFCs print is imported from a PKCS#12 file, and found again.
#[test]
fn identities_import_with_every_private_key_form() {
    let ca = ca();
    let mut keys: Vec<(String, Algorithm)> =
        vec![("rfc8410-ed25519-key.pem".into(), Algorithm::Ed25519)];
    if post_quantum() {
        // One holding its public key too, which OpenSSL 3.0 can't read.
        let with_public = "rfc8410-ed25519-key-with-public.pem";
        keys.push((with_public.into(), Algorithm::Ed25519));
        for form in ["seed", "expanded", "both"] {
            for (algorithm, n) in ML_DSA {
                keys.push((format!("rfc9881-ml-dsa-{n}-{form}.pem"), algorithm));
            }
            for (algorithm, n) in ML_KEM {
                keys.push((format!("rfc9935-ml-kem-{n}-{form}.pem"), algorithm));
            }
        }
    }
    for (name, algorithm) in keys {
        let key = PKey::private_key_from_pem(&fixture(&format!("rfc/{name}"))).unwrap();
        let (cert, key) = ca.certify(ANA, key, &usage(algorithm));
        let file = openssl::pkcs12::Pkcs12::builder()
            .name("Ana")
            .pkey(&key)
            .cert(&cert)
            .build2("pw")
            .unwrap()
            .to_der()
            .unwrap();
        let mut certs = Certificates::default();
        let added = certs.import_identity(&file, "pw").unwrap();
        assert_eq!(added.key, algorithm.name().unwrap(), "{name}");
        assert_eq!(added.post_quantum, algorithm.post_quantum());
        let [(kept, _, kept_key)] = certs.identities().try_into().ok().unwrap();
        assert_eq!(fingerprint(&kept), fingerprint(&cert), "{name}");
        assert!(kept_key.public_eq(&key), "{name}");
        if algorithm.signs() {
            let signature = signatures::sign_pure(&kept_key, b"x").unwrap();
            assert!(signatures::verify_pure(&key, &signature, b"x"), "{name}");
        } else {
            let message = encrypted_to(&[&cert], Cipher::aes_256_cbc());
            assert!(decrypt(&message, &certs).is_some(), "{name}");
        }
    }
}

/// PKCS#12 files as `openssl pkcs12` writes them, holding ML-KEM and ML-DSA
/// keys only as seeds or only expanded.
#[test]
fn identities_import_from_the_command_lines_files() {
    if !post_quantum() || !cli_post_quantum() {
        return;
    }
    let ca = ca();
    for (algorithm, parameter) in [
        (Algorithm::MlKem768, "ml-kem.output_formats"),
        (Algorithm::MlDsa65, "ml-dsa.output_formats"),
    ] {
        for form in ["seed-only", "priv-only"] {
            let files = Files::new();
            let pair = ca.identity(ANA, algorithm);
            let (cert, key) = files.pair(&pair);
            let file = cli(
                &[
                    "pkcs12",
                    "-export",
                    "-provparam",
                    &format!("{parameter}={form}"),
                    "-in",
                    &cert,
                    "-inkey",
                    &key,
                    "-passout",
                    "pass:pw",
                ],
                None,
            )
            .unwrap();
            let mut certs = Certificates::default();
            certs.import_identity(&file, "pw").unwrap();
            assert!(certs.identities()[0].2.public_eq(&pair.1), "{form}");
        }
    }
}

/// RFC 9881 §8.2 and RFC 9935 §8: a key whose seed and expanded form differ,
/// or whose expanded form contradicts itself, is refused.
#[test]
fn inconsistent_private_keys_are_refused() {
    let names = (1..=3)
        .map(|k| format!("rfc/rfc9881-ml-dsa-44-inconsistent-{k}.pem"))
        .chain((1..=4).map(|k| format!("rfc/rfc9935-ml-kem-512-inconsistent-{k}.pem")));
    for name in names {
        assert!(
            PKey::private_key_from_pem(&fixture(&name)).is_err(),
            "{name}"
        );
    }
}

// Signing.

/// The signer info of `signature`, and its attributes' types.
fn signer_fields(signature: &[u8]) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let signed = der::SignedData::parse(signature).unwrap();
    let mut fields = signed.signer_infos[0].children().unwrap();
    let mut out = Vec::new();
    let mut kinds = Vec::new();
    while !fields.is_empty() {
        let field = fields.read().unwrap();
        if field.tag == der::CONTEXT_0 {
            let mut each = field.children().unwrap();
            while !each.is_empty() {
                let attribute = each.read().unwrap();
                kinds.push(attribute.children().unwrap().read().unwrap().value.to_vec());
            }
        }
        out.push(field.raw.to_vec());
    }
    (out, kinds)
}

fn signing_algorithms() -> Vec<Algorithm> {
    let mut all = vec![Algorithm::Ed25519];
    if post_quantum() {
        all.extend(ML_DSA.map(|(a, _)| a));
    }
    all
}

/// RFC 8419 §3.1 and RFC 9882 §3.3: SHA-512 with signed attributes, the
/// algorithms without parameters, `micalg=sha-512`; `openssl cms` agrees.
#[test]
fn ed25519_and_ml_dsa_sign_mail() {
    let ca = ca();
    for algorithm in signing_algorithms() {
        let pair = ca.identity(ANA, algorithm);
        let mine = ca.own(&[&pair]);
        let signed = protect_with(&mine, MESSAGE, ANA, &[], true, false).unwrap();
        let text = String::from_utf8_lossy(&signed);
        assert!(text.contains("; micalg=sha-512; "), "{text}");
        let (_, signature) = signed_parts(&signed).unwrap();
        let (fields, attributes) = signer_fields(&signature);
        let sha512 = der::encode(der::SEQUENCE, &[&der::oid(signatures::SHA512)]);
        let named = der::encode(der::SEQUENCE, &[&der::oid(algorithm.oid())]);
        assert_eq!((&fields[2], &fields[4]), (&sha512, &named));
        assert!(attributes.contains(&oids::MESSAGE_DIGEST.to_vec()));
        assert!(attributes.contains(&oids::CONTENT_TYPE.to_vec()));
        assert_eq!(
            attributes.contains(&signatures::ALGORITHM_PROTECTION.to_vec()),
            algorithm.ml_dsa(),
            "RFC 9882 §4"
        );

        let none = Certificates::default();
        let (_, verdict, signer) = open_with(&signed, &none, &ca.store()).unwrap();
        assert_eq!(verdict.signature, Signature::Good(ANA.into()));
        assert_eq!(signer.map(|c| fingerprint(&c)), Some(fingerprint(&pair.0)));
        let (_, verdict, _) = open_with(&signed, &none, &store(&[])).unwrap();
        assert_eq!(verdict.signature, Signature::Untrusted(ANA.into()));
        let changed = text.replace("Meet at noon.", "Meet at nine.");
        let (_, verdict, _) = open_with(changed.as_bytes(), &none, &ca.store()).unwrap();
        assert_eq!(verdict.signature, Signature::Bad);

        if cli_signs(algorithm) {
            let files = Files::new();
            let root = files.put("ca.pem", &ca.cert.to_pem().unwrap());
            let args = ["cms", "-verify", "-CAfile", &root];
            assert!(cli(&args, Some(&signed)).is_some(), "{algorithm:?}");
            assert!(cli(&args, Some(changed.as_bytes())).is_none());
        }
    }
}

/// Signatures `openssl cms` makes: with signed attributes (ML-DSA's with
/// SHAKE256, its default there, or another digest) and without, inside the
/// message or beside it.
#[test]
fn signatures_by_the_command_line_are_checked() {
    let ca = ca();
    // "OpenSSL 4.1.1 1 Dec 2026": 3.6 has no default digest for these keys,
    // and can't sign without attributes.
    let version = String::from_utf8(cli(&["version"], None).unwrap()).unwrap();
    let current = !version.starts_with("OpenSSL 3.");
    let content = b"Content-Type: text/plain\r\n\r\nHello.\r\n";
    for algorithm in signing_algorithms() {
        if !cli_signs(algorithm) {
            continue;
        }
        let pair = ca.identity(ANA, algorithm);
        let files = Files::new();
        let (cert, key) = files.pair(&pair);
        let input = files.put("content", content);
        let mut ways: Vec<&[&str]> = vec![&[], &["-nodetach"]];
        if current {
            ways.extend([&["-noattr"][..], &["-noattr", "-nodetach"]]);
        }
        if algorithm.ml_dsa() {
            ways.extend([&["-md", "sha512"][..], &["-md", "sha256"]]);
        }
        for way in ways {
            let mut args = vec![
                "cms", "-sign", "-binary", "-outform", "DER", "-signer", &cert, "-inkey", &key,
            ];
            args.extend(way);
            args.extend(["-in", &input]);
            if !current && !way.contains(&"-md") {
                args.extend(["-md", "sha512"]);
            }
            let signature = cli(&args, None).unwrap();
            let detached = (!way.contains(&"-nodetach")).then_some(&content[..]);
            let result = |der: &[u8], detached: Option<&[u8]>, store: &X509StoreRef| {
                let (_, signers) = check_signers(der, detached, store, None, &[]).unwrap();
                signers[0].0.result
            };
            let what = format!("{algorithm:?} {way:?}");
            assert_eq!(
                result(&signature, detached, &ca.store()),
                SignerResult::Good,
                "{what}"
            );
            assert_eq!(
                result(&signature, detached, &store(&[])),
                SignerResult::Untrusted,
                "{what}"
            );
            let changed = if detached.is_some() {
                result(&signature, Some(b"other"), &ca.store())
            } else {
                let at = signature.windows(5).position(|w| w == b"Hello").unwrap();
                let mut changed = signature.clone();
                changed[at] = b'J';
                result(&changed, None, &ca.store())
            };
            assert_eq!(changed, SignerResult::Bad, "{what}");
        }
    }
}

/// RFC 9882 Appendix B's signed messages, checked with RFC 9881 Appendix
/// C.3's certificates.
#[test]
fn rfc_9882_examples_verify() {
    if !post_quantum() {
        return;
    }
    for (_, n) in ML_DSA {
        let cert = X509::from_pem(&fixture(&format!("rfc/rfc9881-ml-dsa-{n}-certificate.pem")));
        let cert = cert.unwrap();
        let signed = pem_der(&fixture(&format!("rfc/rfc9882-ml-dsa-{n}-signed.pem")));
        let known = [cert.clone()];
        let (content, signers) =
            check_signers(&signed, None, &store(&[&cert]), None, &known).unwrap();
        assert_eq!(
            String::from_utf8(content).unwrap(),
            format!("ML-DSA-{n} signed-data example with signed attributes")
        );
        assert_eq!(signers[0].0.result, SignerResult::Good, "{n}");
        assert_eq!(signers[0].0.address, "LAMPS WG");
        let at = signed.windows(7).position(|w| w == b"example").unwrap();
        let mut changed = signed.clone();
        changed[at] ^= 1;
        let (_, signers) = check_signers(&changed, None, &store(&[&cert]), None, &known).unwrap();
        assert_eq!(signers[0].0.result, SignerResult::Bad, "{n}");
    }
}

/// What `written` signs with, each part as it goes in the message.
struct Signing<'a> {
    digest: (openssl::hash::MessageDigest, &'a [u8]),
    digest_parameters: &'a [u8],
    signature_algorithm: Vec<u8>,
    attributes: bool,
    /// Signed attributes beside the content type and digest.
    extra: Vec<Vec<u8>>,
}

/// A SignedData over `content` (inside) by `pair`, correct but for what
/// `signing` says: the signature itself always matches.
fn written(pair: &Pair, content: &[u8], signing: &Signing<'_>) -> Vec<u8> {
    let (cert, key) = pair;
    let digest_algorithm = der::encode(
        der::SEQUENCE,
        &[&der::oid(signing.digest.1), signing.digest_parameters],
    );
    let encoded = cert.to_der().unwrap();
    let (issuer, serial) = der::issuer_and_serial(&encoded).unwrap();
    let sid = der::encode(
        der::SEQUENCE,
        &[issuer, &der::encode(der::INTEGER, &[serial])],
    );
    let (signature, implicit) = if signing.attributes {
        let digest = openssl::hash::hash(signing.digest.0, content).unwrap();
        let mut attributes = vec![
            attribute(oids::CONTENT_TYPE, &der::oid(oids::DATA)),
            attribute(
                oids::MESSAGE_DIGEST,
                &der::encode(der::OCTET_STRING, &[&digest]),
            ),
        ];
        attributes.extend(signing.extra.iter().cloned());
        let mut set = der::set_of(&attributes);
        let signature = signatures::sign_pure(key, &set).unwrap();
        set[0] = der::CONTEXT_0;
        (signature, set)
    } else {
        (signatures::sign_pure(key, content).unwrap(), Vec::new())
    };
    let version = der::unsigned_integer(&[1]);
    let signer_info = der::encode(
        der::SEQUENCE,
        &[
            &version,
            &sid,
            &digest_algorithm,
            &implicit,
            &signing.signature_algorithm,
            &der::encode(der::OCTET_STRING, &[&signature]),
        ],
    );
    let inside = der::encode(
        der::CONTEXT_0,
        &[&der::encode(der::OCTET_STRING, &[content])],
    );
    let signed_data = der::encode(
        der::SEQUENCE,
        &[
            &version,
            &der::encode(der::SET, &[&digest_algorithm]),
            &der::encode(der::SEQUENCE, &[&der::oid(oids::DATA), &inside]),
            &der::encode(der::CONTEXT_0, &[&encoded]),
            &der::encode(der::SET, &[&signer_info]),
        ],
    );
    der::encode(
        der::SEQUENCE,
        &[
            &der::oid(der::SIGNED_DATA),
            &der::encode(der::CONTEXT_0, &[&signed_data]),
        ],
    )
}

/// RFC 8419 §3 and RFC 9882 §3.3: signatures that match but aren't made as
/// the RFCs say are refused, and those they allow taken.
#[test]
fn signer_infos_are_held_to_their_rfcs() {
    use openssl::hash::MessageDigest;
    let ca = ca();
    let null = [der::NULL, 0];
    let sha512 = (MessageDigest::sha512(), signatures::SHA512);
    let sha256 = (MessageDigest::sha256(), oids::SHA256);
    // 1.3.14.3.2.26, and an OID no digest has.
    let sha1 = (MessageDigest::sha1(), &[0x2b, 0x0e, 0x03, 0x02, 0x1a][..]);
    let unknown = (MessageDigest::sha512(), &[0x2a, 0x03, 0x04][..]);
    let result = |pair: &Pair, signing: Signing<'_>| {
        let signed = written(pair, b"content", &signing);
        let (_, signers) = check_signers(&signed, None, &ca.store(), None, &[]).unwrap();
        signers[0].0.result
    };
    let named =
        |oid: &[u8], parameters: &[u8]| der::encode(der::SEQUENCE, &[&der::oid(oid), parameters]);
    for algorithm in signing_algorithms() {
        let pair = ca.identity(ANA, algorithm);
        let good = |digest, attributes| Signing {
            digest,
            digest_parameters: &[],
            signature_algorithm: named(algorithm.oid(), &[]),
            attributes,
            extra: Vec::new(),
        };
        use SignerResult::{Bad, Good};
        for attributes in [true, false] {
            let what = format!("{algorithm:?}, attributes {attributes}");
            assert_eq!(result(&pair, good(sha512, attributes)), Good, "{what}");
            // RFC 5754 §2: a NULL is accepted in a SHA-2 identifier.
            let with_null = Signing {
                digest_parameters: &null,
                ..good(sha512, attributes)
            };
            assert_eq!(result(&pair, with_null), Good, "{what}, NULL");
            // The signature algorithm's parameters MUST be absent, and it
            // MUST be the key's.
            let with_null = Signing {
                signature_algorithm: named(algorithm.oid(), &null),
                ..good(sha512, attributes)
            };
            assert_eq!(result(&pair, with_null), Bad, "{what}, parameters");
            let other = Signing {
                signature_algorithm: named(oids::ECDSA_SHA256, &[]),
                ..good(sha512, attributes)
            };
            assert_eq!(result(&pair, other), Bad, "{what}, another algorithm");
        }
        if algorithm == Algorithm::Ed25519 {
            // §3.1, §3.2: MUST be id-sha512, with attributes or without.
            for attributes in [true, false] {
                assert_eq!(result(&pair, good(sha256, attributes)), Bad);
            }
        } else {
            assert_eq!(result(&pair, good(sha256, true)), Good);
            assert_eq!(result(&pair, good(sha1, true)), Bad, "weak digest");
            // §3.3: with no attributes the digest algorithm MUST be ignored.
            for digest in [sha256, sha1, unknown] {
                assert_eq!(result(&pair, good(digest, false)), Good);
            }
        }
        // RFC 6211 §3.1: a CMSAlgorithmProtection has to name the same.
        let protection = |digest: &[u8], signature: &[u8]| {
            let value = der::encode(
                der::SEQUENCE,
                &[
                    &named(digest, &[]),
                    &der::encode(der::CONTEXT_1, &[&der::oid(signature)]),
                ],
            );
            attribute(signatures::ALGORITHM_PROTECTION, &value)
        };
        let right = protection(signatures::SHA512, algorithm.oid());
        let digest = der::encode(der::OCTET_STRING, &[&openssl::sha::sha512(b"content")]);
        let digest = attribute(oids::MESSAGE_DIGEST, &digest);
        let content_type = attribute(oids::CONTENT_TYPE, &der::oid(oids::DATA));
        for (extra, expected) in [
            (vec![right.clone()], Good),
            (vec![protection(oids::SHA256, algorithm.oid())], Bad),
            (
                vec![protection(signatures::SHA512, oids::ECDSA_SHA256)],
                Bad,
            ),
            // RFC 5652 §11.1, §11.2 and RFC 6211 §2: one of each at most.
            (vec![right.clone(), right], Bad),
            (vec![digest], Bad),
            (vec![content_type], Bad),
        ] {
            let with_more = Signing {
                extra,
                ..good(sha512, true)
            };
            assert_eq!(result(&pair, with_more), expected, "{algorithm:?}");
        }
    }
}

/// An encryption key's certificate doesn't make a signature good, and a
/// certificate for something other than mail doesn't either.
#[test]
fn signatures_current_still_need_a_mail_certificate() {
    let ca = ca();
    let mut agreeing = KeyUsage::new();
    agreeing.key_agreement();
    let pair = ca.certify(ANA, generate(Algorithm::Ed25519), &agreeing);
    let signed = written(
        &pair,
        b"content",
        &Signing {
            digest: (openssl::hash::MessageDigest::sha512(), signatures::SHA512),
            digest_parameters: &[],
            signature_algorithm: der::encode(der::SEQUENCE, &[&der::oid(Algorithm::Ed25519.oid())]),
            attributes: false,
            extra: Vec::new(),
        },
    );
    let (_, signers) = check_signers(&signed, None, &ca.store(), None, &[]).unwrap();
    assert_eq!(signers[0].0.result, SignerResult::Bad);
}

// Encrypting.

/// The recipient infos of a DER EnvelopedData or AuthEnvelopedData, and the
/// structure's version.
fn recipient_infos(message: &[u8]) -> (u8, Vec<Vec<u8>>) {
    let (_, content) = der::content_info(message).unwrap();
    let mut fields = content.children().unwrap();
    let version = fields.read_tag(der::INTEGER).unwrap().value[0];
    let mut infos = fields.read_tag(der::SET).unwrap().children().unwrap();
    let mut out = Vec::new();
    while !infos.is_empty() {
        out.push(infos.read().unwrap().raw.to_vec());
    }
    (version, out)
}

/// RFC 9936 Appendix C: Bob's key opens Alice's message, in a certificate
/// with the subject key identifier the message names (none is printed).
#[test]
fn rfc_9936_example_opens() {
    if !post_quantum() {
        return;
    }
    let ca = ca();
    let key = PKey::private_key_from_pem(&fixture("rfc/rfc9936-ml-kem-512-key.pem")).unwrap();
    let certified = |key_id: &[u8]| {
        let cert = issue("Bob", &key, Some((&ca.cert, &ca.key)), |_| {
            let oid = openssl::asn1::Asn1Object::from_str("2.5.29.14").unwrap();
            let value = der::encode(der::OCTET_STRING, &[key_id]);
            let value = openssl::asn1::Asn1OctetString::new_from_bytes(&value).unwrap();
            vec![openssl::x509::X509Extension::new_from_der(&oid, false, &value).unwrap()]
        });
        ca.own(&[&(cert, key.clone())])
    };
    let message = pem_der(&fixture("rfc/rfc9936-ml-kem-512-encrypted.pem"));
    let bob = certified(&[
        0x59, 0x97, 0x88, 0xc3, 0x7a, 0xed, 0x40, 0x0e, 0xe4, 0x05, 0xd1, 0xb2, 0xa3, 0x36, 0x6a,
        0xb1, 0x7d, 0x82, 0x4a, 0x51,
    ]);
    assert_eq!(
        decrypt(&message, &bob).as_deref(),
        Some(&b"Hello, world!"[..])
    );
    assert!(decrypt(&message, &certified(&[1; 20])).is_none());
}

/// RFC 9936 §2.1: HKDF with SHA-256 and AES-256 key wrap, whichever cipher;
/// opened here and by `openssl cms`, by the recipient only.
#[test]
fn ml_kem_recipients_open_their_mail() {
    if !post_quantum() {
        return;
    }
    let ca = ca();
    let with_cli = cli_post_quantum();
    for (algorithm, _) in ML_KEM {
        let bo = ca.identity(BO, algorithm);
        let sent = protect_with(&others(&[&bo.0]), MESSAGE, ANA, &[BO.into()], false, true);
        let sent = sent.unwrap();
        let (readable, verdict, _) = open_with(&sent, &ca.own(&[&bo]), &ca.store()).unwrap();
        assert!(verdict.decrypted);
        assert!(String::from_utf8_lossy(&readable).contains("Meet at noon."));
        let outsider = ca.identity(BO, algorithm);
        assert!(open_with(&sent, &ca.own(&[&outsider]), &ca.store()).is_none());

        let (version, infos) = recipient_infos(&enveloped(&sent));
        assert_eq!((version, infos.len()), (3, 1), "RFC 5652 §6.1");
        let ori = der::single(&infos[0]).unwrap();
        assert_eq!(ori.tag, 0xa4);
        let mut ori = ori.children().unwrap();
        // id-ori-kem, 1.2.840.113549.1.9.16.13.3.
        assert!(
            ori.read()
                .unwrap()
                .value
                .ends_with(&[0x09, 0x10, 0x0d, 0x03])
        );
        let mut kem = ori.read().unwrap().children().unwrap();
        assert_eq!(kem.read().unwrap().value, [0], "version");
        kem.read().unwrap();
        let named = der::encode(der::SEQUENCE, &[&der::oid(algorithm.oid())]);
        assert_eq!(kem.read().unwrap().raw, named);
        kem.read().unwrap();
        // id-alg-hkdf-with-sha256, without parameters.
        let hkdf = [
            0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x03, 0x1c,
        ];
        assert_eq!(
            kem.read().unwrap().raw,
            der::encode(der::SEQUENCE, &[&der::oid(&hkdf)])
        );
        assert_eq!(kem.read().unwrap().value, [32], "kekLength");
        let aes256_wrap = [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2d];
        assert_eq!(
            kem.read().unwrap().raw,
            der::encode(der::SEQUENCE, &[&der::oid(&aes256_wrap)])
        );

        if with_cli {
            let files = Files::new();
            let (cert, key) = files.pair(&bo);
            let args = ["cms", "-decrypt", "-recip", &cert, "-inkey", &key];
            let opened = cli(&args, Some(&sent)).unwrap();
            assert!(String::from_utf8_lossy(&opened).contains("Meet at noon."));
            // Theirs, whatever cipher (and so key wrap) they chose.
            for cipher in [
                "-aes-128-cbc",
                "-aes-256-cbc",
                "-aes-128-gcm",
                "-aes-256-gcm",
            ] {
                let args = [
                    "cms", "-encrypt", "-binary", "-outform", "DER", cipher, &cert,
                ];
                let theirs = cli(&args, Some(b"Hi.")).unwrap();
                assert_eq!(
                    decrypt(&theirs, &ca.own(&[&bo])).as_deref(),
                    Some(&b"Hi."[..]),
                    "{algorithm:?} {cipher}"
                );
            }
        }
    }
}

/// RFC 8418 §3.2: a KeyAgreeRecipientInfo with an ephemeral key, HKDF with
/// SHA-256 and AES-256 key wrap.
#[test]
fn x25519_recipients_open_their_mail() {
    let ca = ca();
    for (algorithm, scheme) in [(Algorithm::X25519, 19), (Algorithm::X448, 21)] {
        let bo = ca.identity(BO, algorithm);
        let to = [BO.to_owned()];
        let sent = protect_with(&others(&[&bo.0]), MESSAGE, ANA, &to, false, true).unwrap();
        let (readable, verdict, _) = open_with(&sent, &ca.own(&[&bo]), &ca.store()).unwrap();
        assert!(verdict.decrypted);
        assert!(String::from_utf8_lossy(&readable).contains("Meet at noon."));
        let outsider = ca.identity(BO, algorithm);
        assert!(open_with(&sent, &ca.own(&[&outsider]), &ca.store()).is_none());

        let (version, infos) = recipient_infos(&enveloped(&sent));
        assert_eq!((version, infos.len()), (2, 1), "RFC 5652 §6.1");
        let mut kari = der::single(&infos[0]).unwrap().children().unwrap();
        assert_eq!(kari.read().unwrap().value, [3], "version");
        let originator = kari.read_tag(der::CONTEXT_0).unwrap();
        let mut key = originator.children().unwrap();
        let mut key = key.read_tag(der::CONTEXT_1).unwrap().children().unwrap();
        assert_eq!(
            key.read().unwrap().raw,
            der::encode(der::SEQUENCE, &[&der::oid(algorithm.oid())])
        );
        let ephemeral = key.read_tag(der::BIT_STRING).unwrap().value;
        let theirs = bo.0.public_key().unwrap().raw_public_key().unwrap();
        assert_eq!(ephemeral.len(), theirs.len() + 1);
        assert_ne!(ephemeral[1..], theirs);
        let mut used = kari.read_tag(der::SEQUENCE).unwrap().children().unwrap();
        assert_eq!(used.read().unwrap().value.last(), Some(&scheme));
        assert_eq!(
            used.read()
                .unwrap()
                .children()
                .unwrap()
                .read()
                .unwrap()
                .value,
            [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2d]
        );
        // A new ephemeral key for every message.
        let again = protect_with(&others(&[&bo.0]), MESSAGE, ANA, &to, false, true).unwrap();
        let again = recipient_infos(&enveloped(&again)).1.remove(0);
        assert!(!again.windows(32).any(|w| w == &ephemeral[1..33]));
    }
}

/// Messages Bouncy Castle encrypted to X25519 and X448 certificates, with
/// each of RFC 8418 §7's HKDF schemes, both key wraps, and a ukm (§2.2; see
/// the fixtures' README.md).
#[test]
fn bouncy_castles_key_agreement_mail_opens() {
    for (who, names) in [
        (
            "x25519",
            &[
                "hkdf-sha256",
                "hkdf-sha256-ukm",
                "hkdf-sha256-aes128-wrap-gcm",
                "hkdf-sha384",
                "hkdf-sha512-gcm",
            ][..],
        ),
        ("x448", &["hkdf-sha512"]),
    ] {
        let read = |name: &str| fixture(&format!("bouncy-castle/{name}"));
        let certs = Certificates {
            own: vec![(
                String::from_utf8(read(&format!("{who}.pem"))).unwrap(),
                String::from_utf8(read(&format!("{who}.key"))).unwrap(),
            )],
            ..Default::default()
        };
        for name in names {
            let message = pem_der(&read(&format!("{who}-{name}.pem")));
            assert_eq!(
                decrypt(&message, &certs).as_deref(),
                Some(&b"Content-Type: text/plain\r\n\r\nFrom Bouncy Castle.\r\n"[..]),
                "{who} {name}"
            );
        }
    }
}

/// Bouncy Castle's Ed25519 and ML-DSA signatures, with and without signed
/// attributes, and a message it encrypted to an ML-KEM certificate.
#[test]
fn bouncy_castles_signatures_and_ml_kem_mail_are_read() {
    let read = |name: &str| fixture(&format!("bouncy-castle/{name}"));
    let content = b"Content-Type: text/plain\r\n\r\nFrom Bouncy Castle.\r\n";
    let trusted = store(&[&X509::from_pem(&read("ca.pem")).unwrap()]);
    let mut signers = vec!["ed25519"];
    if post_quantum() {
        signers.push("ml-dsa-65");
        let certs = Certificates {
            own: vec![(
                String::from_utf8(read("ml-kem-768.pem")).unwrap(),
                String::from_utf8(read("ml-kem-768.key")).unwrap(),
            )],
            ..Default::default()
        };
        let message = pem_der(&read("ml-kem-768-hkdf-sha256-gcm.pem"));
        assert_eq!(decrypt(&message, &certs).as_deref(), Some(&content[..]));
    }
    for who in signers {
        for name in ["signed", "signed-no-attributes"] {
            let signed = pem_der(&read(&format!("{who}-{name}.pem")));
            let (inside, found) = check_signers(&signed, None, &trusted, None, &[]).unwrap();
            assert_eq!(inside, content);
            assert_eq!(found[0].0.result, SignerResult::Good, "{who} {name}");
        }
    }
}

/// RFC 8418 §2.1: the ANSI X9.63 KDF is allowed with X25519 too.
#[test]
fn x25519_with_the_x963_kdf_opens() {
    let ca = ca();
    let bo = ca.identity(BO, Algorithm::X25519);
    let cek = [7u8; 32];
    let hkdf = x25519::recipient_info(&bo.0, &cek, None).unwrap();
    let info = der::single(&hkdf).unwrap();
    let mut fields = info.children().unwrap();
    let version = fields.read().unwrap().raw;
    let originator = fields.read().unwrap();
    fields.read().unwrap();
    let keys = fields.read().unwrap();
    // The same agreement, its key derived the other way: SHA-256 over the
    // secret, a counter and the shared info is 32 octets, one round.
    let mut key = originator.children().unwrap().read().unwrap();
    let mut parts = key.children().unwrap();
    parts.read().unwrap();
    key = parts.read().unwrap();
    use token::PrivateOps as _;
    let secret = x25519::AgreementKey(&bo.1).ecdh(&key.value[1..]).unwrap();
    let wrap = [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2d];
    let shared = x25519::shared_info(&wrap, None, 256);
    let kek = openssl::sha::sha256(&[&secret, &[0, 0, 0, 1][..], &shared].concat());
    let aes = openssl::aes::AesKey::new_encrypt(&kek).unwrap();
    let mut wrapped = [0; 40];
    openssl::aes::wrap_key(&aes, None, &mut wrapped, &cek).unwrap();
    let mut each = keys.children().unwrap().read().unwrap().children().unwrap();
    let rid = each.read().unwrap().raw;
    // dhSinglePass-stdDH-sha256kdf-scheme, 1.3.132.1.11.1.
    let scheme = der::encode(
        der::SEQUENCE,
        &[
            &der::oid(&[0x2b, 0x81, 0x04, 0x01, 0x0b, 0x01]),
            &der::encode(der::SEQUENCE, &[&der::oid(&wrap)]),
        ],
    );
    let key = der::encode(
        der::SEQUENCE,
        &[rid, &der::encode(der::OCTET_STRING, &[&wrapped])],
    );
    let x963 = der::encode(
        der::CONTEXT_1,
        &[
            version,
            originator.raw,
            &scheme,
            &der::encode(der::SEQUENCE, &[&key]),
        ],
    );
    let opened = token::agreed_key(
        &der::single(&x963).unwrap(),
        &bo.0.to_der().unwrap(),
        &bo.0,
        &x25519::AgreementKey(&bo.1),
    );
    assert_eq!(opened.unwrap().unwrap().as_slice(), cek);
}

/// One message to RSA, EC, X25519 and ML-KEM recipients opens for each of
/// them, in both ciphers, and for no one else.
#[test]
fn mixed_recipients_each_open_the_message() {
    let ca = ca();
    let mut readers = vec![
        ca.both(BO, Algorithm::Rsa),
        ca.both(BO, Algorithm::Ec),
        ca.identity(BO, Algorithm::X25519),
        ca.identity(BO, Algorithm::X25519),
        ca.identity(BO, Algorithm::X448),
    ];
    let with_kem = post_quantum();
    if with_kem {
        readers.extend(ML_KEM.map(|(a, _)| ca.identity(BO, a)));
    }
    let certs: Vec<&X509> = readers.iter().map(|(c, _)| c).collect();
    for cipher in [Cipher::aes_256_cbc(), Cipher::aes_256_gcm()] {
        let message = encrypted_to(&certs, cipher);
        let (version, infos) = recipient_infos(&message);
        assert_eq!(infos.len(), readers.len(), "no throwaway left");
        let mut sorted = infos.clone();
        sorted.sort();
        assert_eq!(infos, sorted, "X.690 §11.6 order");
        let gcm = cipher == Cipher::aes_256_gcm();
        // RFC 5083 §2.1: always 0; RFC 5652 §6.1: 3 with an ori.
        assert_eq!(version, if gcm { 0 } else { 2 + u8::from(with_kem) });
        for reader in &readers {
            let algorithm = Algorithm::of(&reader.0);
            assert_eq!(
                decrypt(&message, &ca.own(&[reader])).as_deref(),
                Some(&b"Content-Type: text/plain\r\n\r\nHi.\r\n"[..]),
                "{algorithm:?}"
            );
            // OpenSSL's command line finds its recipient among ours.
            if !algorithm.montgomery() && (!algorithm.ml_kem() || cli_post_quantum()) {
                let files = Files::new();
                let (cert, key) = files.pair(reader);
                let args = [
                    "cms", "-decrypt", "-inform", "DER", "-recip", &cert, "-inkey", &key,
                ];
                assert!(cli(&args, Some(&message)).is_some(), "{algorithm:?}");
            }
            let outsider = ca.certify(BO, generate(algorithm), &usage(algorithm));
            assert!(decrypt(&message, &ca.own(&[&outsider])).is_none());
        }
        // Their signing certificates open nothing, and don't get in the way.
        let signing = ca.identity(BO, Algorithm::Ed25519);
        assert!(decrypt(&message, &ca.own(&[&signing])).is_none());
        assert!(decrypt(&message, &ca.own(&[&signing, &readers[2]])).is_some());
    }
}

/// Any octet of a recipient info changed gives nothing, and nothing else:
/// an ML-KEM ciphertext that was changed gives another secret (implicit
/// rejection), and so a key that doesn't unwrap, not a different answer.
#[test]
fn changed_recipient_infos_open_nothing() {
    let ca = ca();
    let mut kinds = vec![Algorithm::X25519];
    if post_quantum() {
        kinds.push(Algorithm::MlKem768);
    }
    for algorithm in kinds {
        let bo = ca.identity(BO, algorithm);
        for cipher in [Cipher::aes_256_cbc(), Cipher::aes_256_gcm()] {
            let message = encrypted_to(&[&bo.0], cipher);
            let info = recipient_infos(&message).1.remove(0);
            let start = message.windows(info.len()).position(|w| w == info).unwrap();
            // The ciphertext or ephemeral key, and the wrapped key at the
            // end; the X25519 key's last octet's top bit is ignored (RFC
            // 7748 §5), so not that one.
            let ephemeral = match algorithm {
                Algorithm::X25519 => {
                    let key = [der::BIT_STRING, 33, 0];
                    info.windows(3).position(|w| w == key).unwrap() + 3
                }
                _ => {
                    let key = [der::OCTET_STRING, 0x82, 0x04, 0x40];
                    info.windows(4).position(|w| w == key).unwrap() + 4
                }
            };
            for at in [ephemeral, ephemeral + 20, info.len() - 1, info.len() - 40] {
                let mut changed = message.clone();
                changed[start + at] ^= 1;
                assert_eq!(
                    decrypt(&changed, &ca.own(&[&bo])),
                    None,
                    "{algorithm:?} {at}"
                );
            }
        }
    }
}

/// RFC 8418 §2: an all-zero shared secret, from an ephemeral key of small
/// order, is refused, as is a key of another length or kind.
#[test]
fn x25519_refuses_keys_of_small_order() {
    use token::PrivateOps as _;
    let ca = ca();
    let bo = ca.identity(BO, Algorithm::X25519);
    let key = x25519::AgreementKey(&bo.1);
    let mut one = [0; 32];
    one[0] = 1;
    for point in [&[0; 32][..], &one, &[9; 31], &[9; 33], &[]] {
        assert!(key.ecdh(point).is_err(), "{point:?}");
    }
    assert!(key.ecdh(&[9; 32]).is_ok());

    let info = x25519::recipient_info(&bo.0, &[7; 32], None).unwrap();
    let encoded = bo.0.to_der().unwrap();
    let agreed = |info: &[u8]| {
        let info = der::single(info).unwrap();
        token::agreed_key(&info, &encoded, &bo.0, &x25519::AgreementKey(&bo.1))
    };
    assert_eq!(agreed(&info).unwrap().unwrap().as_slice(), [7; 32]);
    // The originator's algorithm said to be X448.
    let at = info
        .windows(5)
        .position(|w| w == [der::OID, 3, 0x2b, 0x65, 0x6e])
        .unwrap();
    let mut other = info.clone();
    other[at + 4] = 0x6f;
    assert!(agreed(&other).is_err());
}

// Certificates apart for signing and encrypting.

/// Ana signs with Ed25519 and is written to at X25519 (imported first): her
/// mail is signed with the one and names the other, which Bo then writes to.
#[test]
fn split_ed25519_and_x25519_identities_work_together() {
    let ca = ca();
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    let encrypting = ca.identity(ANA, Algorithm::X25519);
    let ana = ca.own(&[&encrypting, &signing]);
    let signed = protect_with(&ana, MESSAGE, ANA, &[], true, false).unwrap();
    let none = Certificates::default();
    let (_, verdict, signer) = open_with(&signed, &none, &ca.store()).unwrap();
    assert_eq!(verdict.signature, Signature::Good(ANA.into()));
    let signer = signer.unwrap();
    assert_eq!(fingerprint(&signer), fingerprint(&signing.0));
    assert_eq!(
        verdict.encryption,
        [(signing.0.to_der().unwrap(), encrypting.0.to_der().unwrap())]
    );
    let bo_key = ca.both(BO, Algorithm::Ec);
    let mut bo = ca.own(&[&bo_key]);
    assert!(learn_from_message(&mut bo, &signer, &verdict, ANA));
    assert_eq!(bo.others.len(), 2);
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&encrypting.0)));
    // Her capabilities ask for AES-GCM, and her copy and his both open.
    let reply = b"From: bo@example.se\r\nTo: ana@example.org\r\nSubject: Re\r\nContent-Type: text/plain\r\n\r\nYes.\r\n";
    let sent = protect_with(&bo, reply, BO, &[ANA.into()], true, true).unwrap();
    assert!(String::from_utf8_lossy(&sent).contains("smime-type=authEnveloped-data"));
    for reader in [&ana, &bo] {
        let (readable, verdict, _) = open_with(&sent, reader, &ca.store()).unwrap();
        assert!(verdict.decrypted && verdict.signature.good());
        assert!(String::from_utf8_lossy(&readable).contains("Yes."));
    }
    // To herself (a draft): sealed to the encryption certificate.
    assert!(ana.can_seal_to(ANA));
    let draft = protect_with(&ana, MESSAGE, ANA, &[], true, true).unwrap();
    assert!(open_with(&draft, &ana, &ca.store()).is_some());
    assert!(open_with(&draft, &ca.own(&[&signing]), &ca.store()).is_none());
}

/// An encryption certificate whose key usage is keyAgreement alone (RFC 8410
/// §5, RFC 5753) is kept from a vouched-for signer's mail, though OpenSSL's
/// own check for encrypting asks for keyEncipherment.
#[test]
fn key_agreement_certificates_are_learned() {
    let ca = ca();
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    for algorithm in [Algorithm::Ec, Algorithm::X25519] {
        let mut agreeing = KeyUsage::new();
        agreeing.critical().key_agreement();
        let encrypting = ca.certify(ANA, generate(algorithm), &agreeing);
        let ana = ca.own(&[&signing, &encrypting]);
        let signed = protect_with(&ana, MESSAGE, ANA, &[], true, false).unwrap();
        let mut bo = Certificates::default();
        let (_, verdict, signer) = open_with(&signed, &bo, &ca.store()).unwrap();
        assert!(learn_from_message(&mut bo, &signer.unwrap(), &verdict, ANA));
        assert_eq!(chosen(&bo, ANA), Some(fingerprint(&encrypting.0)));
        // From another authority than the signer's, it isn't.
        let (stranger, _) = ca_named_otherwise().certify(ANA, generate(algorithm), &agreeing);
        let store = ca.store();
        let encrypt = constraints::Purpose::Encrypt;
        assert!(constraints::verified_chain(&store, &stranger, &[], encrypt).is_none());
        assert!(constraints::verified_chain(&store, &signing.0, &[], encrypt).is_none());
    }
}

/// Only one half: an encryption certificate alone doesn't sign, and a
/// signing one alone isn't encrypted to.
#[test]
fn half_an_identity_does_only_its_half() {
    let ca = ca();
    let encrypting = ca.own(&[&ca.identity(ANA, Algorithm::X25519)]);
    assert!(protect_with(&encrypting, MESSAGE, ANA, &[], true, false).is_err());
    assert!(encrypting.can_seal_to(ANA));
    assert!(protect_with(&encrypting, MESSAGE, ANA, &[], false, true).is_ok());

    let signing = ca.own(&[&ca.identity(ANA, Algorithm::Ed25519)]);
    assert!(protect_with(&signing, MESSAGE, ANA, &[], true, false).is_ok());
    assert!(!signing.can_seal_to(ANA));
    assert_eq!(signing.encryption_state(ANA), KeyState::Missing);
    // Nothing to seal a draft to: refused, not written for no one.
    assert!(protect_with(&signing, MESSAGE, ANA, &[], true, true).is_err());
    // Mail to someone else still goes.
    let bo = ca.identity(BO, Algorithm::X25519);
    let mut writer = signing.clone();
    writer.others = others(&[&bo.0]).others;
    let sent = protect_with(&writer, MESSAGE, ANA, &[BO.into()], true, true).unwrap();
    let (_, verdict, _) = open_with(&sent, &ca.own(&[&bo]), &ca.store()).unwrap();
    assert!(verdict.signature.good());
}

/// With RSA, Ed25519 and ML-DSA certificates for one address, mail is
/// signed with the one most people can check.
#[test]
fn the_most_widely_checked_certificate_signs() {
    if !post_quantum() {
        return;
    }
    let ca = ca();
    let dsa = ca.identity(ANA, Algorithm::MlDsa65);
    let ed = ca.identity(ANA, Algorithm::Ed25519);
    let ec = ca.both(ANA, Algorithm::Ec);
    let signs = |pairs: &[&Pair]| fingerprint(&ca.own(pairs).own_for(ANA).unwrap().0);
    assert_eq!(signs(&[&dsa]), fingerprint(&dsa.0));
    assert_eq!(signs(&[&dsa, &ed]), fingerprint(&ed.0));
    assert_eq!(signs(&[&dsa, &ed, &ec]), fingerprint(&ec.0));
}

/// The SMIMECapabilities `signature` announces, each as its DER.
fn announced(signature: &[u8]) -> Vec<Vec<u8>> {
    let signed = der::SignedData::parse(signature).unwrap();
    let mut fields = signed.signer_infos[0].children().unwrap();
    for _ in 0..3 {
        fields.read().unwrap();
    }
    let mut attributes = fields.read().unwrap().children().unwrap();
    while !attributes.is_empty() {
        let mut attribute = attributes.read().unwrap().children().unwrap();
        if attribute.read().unwrap().value == oids::SMIME_CAPABILITIES {
            let mut value = attribute.read().unwrap().children().unwrap();
            let mut each = value.read().unwrap().children().unwrap();
            let mut out = Vec::new();
            while !each.is_empty() {
                out.push(each.read().unwrap().raw.to_vec());
            }
            return out;
        }
    }
    Vec::new()
}

/// RFC 8418 §8 and RFC 9936 §2.4: X25519 and ML-KEM are announced only by
/// someone with such a certificate, in the RFCs' own encoding.
#[test]
fn capabilities_name_what_can_be_read() {
    let ca = ca();
    let hex = |text: &str| -> Vec<u8> {
        text.split_whitespace()
            .map(|b| u8::from_str_radix(b, 16).unwrap())
            .collect()
    };
    let x25519 = [
        hex("30 1A 06 0B 2A 86 48 86 F7 0D 01 09 10 03 13 30 0B 06 09 60 86 48 01 65 03 04 01 2D"),
        hex("30 1A 06 0B 2A 86 48 86 F7 0D 01 09 10 03 13 30 0B 06 09 60 86 48 01 65 03 04 01 05"),
    ];
    let plain = |a: Algorithm| der::encode(der::SEQUENCE, &[&der::oid(a.oid())]);
    let of = |certs: &Certificates| {
        let signed = protect_with(certs, MESSAGE, ANA, &[], true, false).unwrap();
        announced(&signed_parts(&signed).unwrap().1)
    };
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    let alone = of(&ca.own(&[&signing]));
    assert!(alone.contains(&plain(Algorithm::Ed25519)));
    assert!(!alone.contains(&x25519[0]) && !alone.contains(&plain(Algorithm::MlKem768)));
    assert_eq!(
        alone.contains(&plain(Algorithm::MlDsa65)),
        Algorithm::MlDsa65.supported()
    );
    let agreement = ca.identity(ANA, Algorithm::X25519);
    let split = of(&ca.own(&[&signing, &agreement]));
    assert!(split.ends_with(&x25519));
    if post_quantum() {
        let kem = ca.identity(ANA, Algorithm::MlKem768);
        let all = of(&ca.own(&[&signing, &agreement, &kem]));
        assert!(all.ends_with(&x25519) && all.contains(&plain(Algorithm::MlKem768)));
        assert!(!all.contains(&plain(Algorithm::MlKem1024)));
    }
}

/// With an ML-KEM certificate beside another, the ML-KEM one is named and
/// written to, and the other sent along; mail to someone with only an
/// ordinary certificate stays as it was.
#[test]
fn ml_kem_certificates_are_preferred_where_there_is_one() {
    if !post_quantum() {
        return;
    }
    let ca = ca();
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    let ordinary = ca.identity(ANA, Algorithm::X25519);
    let kem = ca.identity(ANA, Algorithm::MlKem768);
    let ana = ca.own(&[&ordinary, &signing, &kem]);
    let signed = protect_with(&ana, MESSAGE, ANA, &[], true, false).unwrap();
    let none = Certificates::default();
    let (_, verdict, signer) = open_with(&signed, &none, &ca.store()).unwrap();
    for cert in [&signing.0, &ordinary.0, &kem.0] {
        assert!(verdict.carried.contains(&cert.to_der().unwrap()));
    }
    let mut bo = Certificates::default();
    assert!(learn_from_message(&mut bo, &signer.unwrap(), &verdict, ANA));
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&kem.0)));

    // Imported in either order, both are kept and the ML-KEM one chosen.
    for order in [[&ordinary, &kem], [&kem, &ordinary]] {
        let mut certs = Certificates::default();
        for (cert, _) in order {
            certs.import_certificate(&cert.to_pem().unwrap()).unwrap();
        }
        assert_eq!(certs.others.len(), 2);
        assert_eq!(chosen(&certs, ANA), Some(fingerprint(&kem.0)));
    }
    // Your own copy goes to your ML-KEM key too.
    let to_self = ana.own_encryption(ANA, None).unwrap();
    assert_eq!(fingerprint(&to_self), fingerprint(&kem.0));

    // Bo has only an EC certificate: written to with that, whatever Ana has.
    let bo = ca.both(BO, Algorithm::Ec);
    let mut writer = ana.clone();
    writer.others = others(&[&bo.0]).others;
    let sent = protect_with(&writer, MESSAGE, ANA, &[BO.into()], false, true).unwrap();
    let kinds: Vec<u8> = recipient_infos(&enveloped(&sent))
        .1
        .iter()
        .map(|i| i[0])
        .collect();
    assert_eq!(kinds.iter().filter(|k| **k == 0xa1).count(), 1);
    assert!(open_with(&sent, &ca.own(&[&bo]), &ca.store()).is_some());
}

/// A stranger's ML-KEM certificate for an address doesn't take over mail to
/// the certificate kept for it, though ML-KEM ones are written to first.
#[test]
fn unvouched_ml_kem_certificates_dont_displace_kept_ones() {
    if !post_quantum() {
        return;
    }
    let (ca, stranger) = (ca(), ca_named_otherwise());
    let ana = ca.both(ANA, Algorithm::Ec);
    let mut bo = others(&[&ana.0]);
    let eve = stranger.own(&[
        &stranger.identity(ANA, Algorithm::Ed25519),
        &stranger.identity(ANA, Algorithm::MlKem768),
    ]);
    let signed = protect_with(&eve, MESSAGE, ANA, &[], true, false).unwrap();
    let (_, verdict, signer) = open_with(&signed, &bo, &ca.store()).unwrap();
    assert_eq!(verdict.signature, Signature::Untrusted(ANA.into()));
    learn_from_message(&mut bo, &signer.unwrap(), &verdict, ANA);
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&ana.0)));
}

fn ca_named_otherwise() -> Ca {
    let key = ec();
    let cert = issue("Someone else's CA", &key, None, |_| {
        vec![
            openssl::x509::extension::BasicConstraints::new()
                .critical()
                .ca()
                .build()
                .unwrap(),
        ]
    });
    Ca { cert, key }
}

/// Someone who stopped using ML-KEM is written to at their other
/// certificate again, once a message newer than their last word asks for
/// it; an older one, opened again, changes nothing.
#[test]
fn a_given_up_ml_kem_certificate_goes_on_newer_mail_only() {
    if !post_quantum() {
        return;
    }
    let ca = ca();
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    let ordinary = ca.identity(ANA, Algorithm::X25519);
    let kem = ca.identity(ANA, Algorithm::MlKem768);
    let now = chrono::Utc::now();
    let at = |minutes: i64, preferred: &X509| {
        let content = b"Content-Type: text/plain\r\n\r\nHi.\r\n";
        let (cert, key) = &signing;
        let time = now + chrono::Duration::minutes(minutes);
        let signature =
            signed_data_preferring(cert, &[], Some(preferred), content, time, |attributes| {
                signatures::sign_pure(key, attributes)
            })
            .unwrap();
        let mut raw = b"From: ana@example.org\r\nSubject: Hi\r\nMIME-Version: 1.0\r\n".to_vec();
        raw.extend(multipart_signed(content, &signature, "sha-512"));
        raw
    };
    let read = |bo: &mut Certificates, raw: &[u8]| {
        let (_, verdict, signer) = open_with(raw, bo, &ca.store()).unwrap();
        assert!(verdict.signature.good());
        learn_from_message(bo, &signer.unwrap(), &verdict, ANA)
    };
    let mut bo = Certificates::default();
    read(&mut bo, &at(10, &kem.0));
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&kem.0)));
    read(&mut bo, &at(5, &ordinary.0));
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&kem.0)), "older");
    read(&mut bo, &at(60 * 24 * 3, &ordinary.0));
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&kem.0)), "far ahead");
    assert!(read(&mut bo, &at(20, &ordinary.0)));
    assert_eq!(chosen(&bo, ANA), Some(fingerprint(&ordinary.0)), "newer");
    // Reading her own mail never costs Ana a key.
    let mut ana = ca.own(&[&signing, &ordinary, &kem]);
    read(&mut ana, &at(10, &kem.0));
    read(&mut ana, &at(20, &ordinary.0));
    assert_eq!(ana.own.len(), 3);
}

/// A signing-only signer without the preference attribute: the ML-KEM
/// certificate the message carries is taken before the other.
#[test]
fn carried_encryption_certificates_are_found_without_a_preference() {
    let ca = ca();
    let signing = ca.identity(ANA, Algorithm::Ed25519);
    let ordinary = ca.identity(ANA, Algorithm::X25519).0;
    let mut carried = vec![ordinary.clone()];
    let mut expected = ordinary;
    if post_quantum() {
        expected = ca.identity(ANA, Algorithm::MlKem768).0;
        carried.push(expected.clone());
    }
    let signed = signed_by(&signing.0, &carried, &signing.1, ANA);
    let (_, verdict, _) = open_with(&signed, &Certificates::default(), &ca.store()).unwrap();
    assert_eq!(
        verdict.encryption,
        [(signing.0.to_der().unwrap(), expected.to_der().unwrap())]
    );
}

/// Certificates signed by Ed25519 and ML-DSA authorities vouch for signers.
#[test]
fn ed25519_and_ml_dsa_authorities_vouch() {
    if !post_quantum() {
        return;
    }
    let files = Files::new();
    let root = X509::from_pem(&fixture("rfc/rfc9881-ml-dsa-44-certificate.pem")).unwrap();
    let kem = X509::from_pem(&fixture("rfc/rfc9935-ml-kem-512-certificate.pem")).unwrap();
    // RFC 9935 C.3: signed with RFC 9881's ML-DSA-44 key.
    assert!(kem.verify(&root.public_key().unwrap()).unwrap());
    assert!(
        constraints::verified_chain(&store(&[&root]), &kem, &[], constraints::Purpose::Encrypt)
            .is_some()
    );
    assert!(!profile::weak_chain(&kem, std::slice::from_ref(&root)));
    drop(files);
}

/// Mail for `tests/fixtures/smime/bouncy-castle/Interop.java` to read, with
/// the certificates and keys: PICACHO_SMIME_OUT=folder cargo test --locked
/// writes_mail_for_other_programs -- --ignored
#[test]
#[ignore = "writes files for another program to check"]
fn writes_mail_for_other_programs() {
    let out = std::path::PathBuf::from(std::env::var("PICACHO_SMIME_OUT").unwrap());
    let put = |name: &str, data: &[u8]| crate::sys::fs::write(out.join(name), data).unwrap();
    let pem = |der: &[u8]| {
        use base64::Engine as _;
        let text = base64::engine::general_purpose::STANDARD.encode(der);
        format!("-----BEGIN CMS-----\n{text}\n-----END CMS-----\n").into_bytes()
    };
    let ca = ca();
    let mut readers = vec![
        ca.both(BO, Algorithm::Rsa),
        ca.both(BO, Algorithm::Ec),
        ca.identity(BO, Algorithm::X25519),
        ca.identity(BO, Algorithm::X448),
    ];
    readers.extend(ML_KEM.map(|(a, _)| ca.identity(BO, a)));
    let certs: Vec<&X509> = readers.iter().map(|(c, _)| c).collect();
    put(
        "mixed-cbc.pem",
        &pem(&encrypted_to(&certs, Cipher::aes_256_cbc())),
    );
    put(
        "mixed-gcm.pem",
        &pem(&encrypted_to(&certs, Cipher::aes_256_gcm())),
    );
    for pair in &readers {
        let name = Algorithm::of(&pair.0).name().unwrap();
        put(&format!("{name}.pem"), &pair.0.to_pem().unwrap());
        put(
            &format!("{name}.key"),
            &pair.1.private_key_to_pem_pkcs8().unwrap(),
        );
    }
    for algorithm in signing_algorithms() {
        let pair = ca.identity(ANA, algorithm);
        let signed = protect_with(&ca.own(&[&pair]), MESSAGE, ANA, &[], true, false).unwrap();
        let (content, signature) = signed_parts(&signed).unwrap();
        let name = algorithm.name().unwrap();
        put(&format!("{name}.signed.pem"), &pem(&signature));
        put(&format!("{name}.content"), &content);
        put(&format!("{name}.pem"), &pair.0.to_pem().unwrap());
        put(
            &format!("{name}.key"),
            &pair.1.private_key_to_pem_pkcs8().unwrap(),
        );
    }
}
