use super::super::{
    KeyVersion as Made, Keyring, Protect, Signature, encryption_subkey, open, preferred_cipher,
    protect, reads_seipd_v2, seipd_v2_suite,
};
use super::{encrypts_post_quantum, has_pq_key};
use pgp::composed::{
    ArmorOptions, EncryptionCaps, KeyType, Message, SecretKeyParamsBuilder, SignedPublicKey,
    SignedSecretKey, SubkeyParamsBuilder,
};
use pgp::crypto::sym::SymmetricKeyAlgorithm::{AES128, AES256};
use pgp::crypto::{aead::AeadAlgorithm, public_key::PublicKeyAlgorithm as Alg};
use pgp::types::{KeyDetails as _, KeyVersion};

const PLANS: &[u8] =
    b"From: Ana <ana@example.org>\r\nTo: Bo <bo@example.se>\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\nMeet at noon.\r\n";

fn made(uid_name: &str, email: &str, version: Made) -> Keyring {
    let mut ring = Keyring::default();
    ring.create(uid_name, email, None, version).unwrap();
    ring
}

fn public(ring: &Keyring) -> SignedPublicKey {
    SignedPublicKey::from(ring.secret_keys()[0].clone())
}

/// Each keyring given the other's public key.
fn exchanged(ana: &Keyring, bo: &Keyring) -> (Keyring, Keyring) {
    let armored = |ring: &Keyring| {
        public(ring)
            .to_armored_string(ArmorOptions::default())
            .unwrap()
    };
    let (mut anas, mut bos) = (ana.clone(), bo.clone());
    anas.import(&armored(bo), "").unwrap();
    bos.import(&armored(ana), "").unwrap();
    (anas, bos)
}

/// The SEIPD version of a PGP/MIME message, its cipher and AEAD mode when
/// v2, and its PKESKs' versions.
fn encryption_of(
    sent: &[u8],
) -> (
    usize,
    Option<(pgp::crypto::sym::SymmetricKeyAlgorithm, AeadAlgorithm)>,
    Vec<pgp::types::PkeskVersion>,
) {
    use pgp::composed::{Edata, Esk};
    use pgp::packet::{ProtectedDataConfig, SymEncryptedProtectedDataConfig};
    let (armored, _) = crate::manage::crypto::encrypted_part(sent).unwrap();
    let (encrypted, _) = Message::from_string(&armored).unwrap();
    let Message::Encrypted { esk, edata, .. } = &encrypted else {
        panic!("encrypted: {encrypted:?}")
    };
    let Edata::SymEncryptedProtectedData { reader } = edata else {
        panic!("SEIPD: {edata:?}")
    };
    let (seipd, suite) = match reader.config() {
        ProtectedDataConfig::Seipd(SymEncryptedProtectedDataConfig::V1) => (1, None),
        ProtectedDataConfig::Seipd(SymEncryptedProtectedDataConfig::V2 {
            sym_alg, aead, ..
        }) => (2, Some((*sym_alg, *aead))),
        other => panic!("not SEIPD: {other:?}"),
    };
    let pkesks = esk
        .iter()
        .map(|e| match e {
            Esk::PublicKeyEncryptedSessionKey(p) => p.version(),
            other => panic!("not a PKESK: {other:?}"),
        })
        .collect();
    (seipd, suite, pkesks)
}

const BOTH: Protect = Protect {
    sign: true,
    encrypt: true,
    subject: false,
    legacy_display: false,
    inline: false,
};

/// A post-quantum key Picacho makes is v6 (RFC 9980 §5.3.2), ML-DSA-65+
/// Ed25519 for certifying and signing and ML-KEM-768+X25519 for
/// encryption, the pair §2 requires; it names AES-256 and AES-256 with OCB
/// first (§7.1) and reads SEIPD v2, and Settings says it's post-quantum.
#[test]
fn post_quantum_keys_are_ml_dsa_65_and_ml_kem_768() {
    let ana = made("Ana", "ana@example.org", Made::PostQuantum);
    let key = public(&ana);
    key.verify_bindings().unwrap();
    assert_eq!(key.primary_key.version(), KeyVersion::V6);
    assert_eq!(key.primary_key.algorithm(), Alg::MlDsa65Ed25519);
    let subkeys: Vec<_> = key
        .public_subkeys
        .iter()
        .map(|s| (s.key.version(), s.key.algorithm()))
        .collect();
    assert_eq!(
        subkeys,
        [
            (KeyVersion::V6, Alg::MlDsa65Ed25519),
            (KeyVersion::V6, Alg::MlKem768X25519)
        ]
    );
    let [direct] = key.details.direct_signatures.as_slice() else {
        panic!("one direct-key signature")
    };
    assert_eq!(direct.preferred_symmetric_algs(), [AES256, AES128]);
    assert_eq!(
        direct.preferred_aead_algs(),
        [(AES256, AeadAlgorithm::Ocb), (AES128, AeadAlgorithm::Ocb)]
    );
    assert!(reads_seipd_v2(&key));
    assert!(has_pq_key(&key) && encrypts_post_quantum(&key));
    let [info] = ana.list().try_into().unwrap();
    assert!(info.post_quantum && info.secret);

    let v4 = made("Bo", "bo@example.se", Made::V4);
    assert!(!v4.list()[0].post_quantum);
    let v6 = made("Bo", "bo@example.se", Made::V6);
    assert!(!v6.list()[0].post_quantum && !has_pq_key(&public(&v6)));
}

/// Between two post-quantum keys, mail is signed with ML-DSA and encrypted
/// with ML-KEM in SEIPD v2 with AES-256 and OCB (§9.5), and opens with a
/// good signature at either end; the expiry and renewal of v6 keys work
/// on it too.
#[test]
fn post_quantum_mail_signs_encrypts_and_opens() {
    let mut ana = made("Ana", "ana@example.org", Made::PostQuantum);
    let bo = made("Bo", "bo@example.se", Made::PostQuantum);
    let fp = ana.list()[0].fingerprint.clone();
    ana.renew(&fp, Some(std::time::Duration::from_secs(365 * 86_400)))
        .unwrap();
    public(&ana).verify_bindings().unwrap();
    let (anas, bos) = exchanged(&ana, &bo);
    let sent = protect(
        PLANS,
        "ana@example.org",
        &["bo@example.se".into()],
        BOTH,
        &anas,
    )
    .unwrap();
    let (seipd, suite, pkesks) = encryption_of(&sent);
    assert_eq!(seipd, 2);
    assert_eq!(suite, Some((AES256, AeadAlgorithm::Ocb)));
    assert_eq!(pkesks, [pgp::types::PkeskVersion::V6; 2]);
    let (readable, verdict) = open(&sent, &bos).unwrap();
    assert!(verdict.decrypted);
    assert_eq!(
        verdict.signature,
        Signature::Good("Ana <ana@example.org>".into())
    );
    assert!(readable.ends_with(b"Meet at noon."));
    assert!(open(&sent, &anas).unwrap().0.ends_with(b"Meet at noon."));

    let signed = Protect {
        encrypt: false,
        ..BOTH
    };
    let sent = protect(PLANS, "ana@example.org", &[], signed, &anas).unwrap();
    assert_eq!(
        open(&sent, &bos).unwrap().1.signature,
        Signature::Good("Ana <ana@example.org>".into())
    );
}

/// A v4 key's owner writes to a post-quantum key: ML-KEM-768+X25519 goes in
/// a v3 PKESK beside the v4 key's own (§4.3.2 allows it with v4 and v6
/// keys), in SEIPD v1, as the v4 key doesn't read v2; both open it.
#[test]
fn a_v4_key_writes_to_a_post_quantum_one() {
    let ana = made("Ana", "ana@example.org", Made::V4);
    let bo = made("Bo", "bo@example.se", Made::PostQuantum);
    let (anas, bos) = exchanged(&ana, &bo);
    let sent = protect(
        PLANS,
        "ana@example.org",
        &["bo@example.se".into()],
        BOTH,
        &anas,
    )
    .unwrap();
    let (seipd, _, pkesks) = encryption_of(&sent);
    assert_eq!(seipd, 1);
    assert_eq!(pkesks, [pgp::types::PkeskVersion::V3; 2]);
    let (readable, verdict) = open(&sent, &bos).unwrap();
    assert!(verdict.decrypted && readable.ends_with(b"Meet at noon."));
    assert_eq!(
        verdict.signature,
        Signature::Good("Ana <ana@example.org>".into())
    );
    assert!(open(&sent, &anas).unwrap().0.ends_with(b"Meet at noon."));

    // And back, from the post-quantum key to the v4 one.
    let reply = b"From: Bo <bo@example.se>\r\nTo: Ana <ana@example.org>\r\nSubject: Re: Plans\r\nContent-Type: text/plain\r\n\r\nNoon it is.\r\n";
    let sent = protect(
        reply,
        "bo@example.se",
        &["ana@example.org".into()],
        BOTH,
        &bos,
    )
    .unwrap();
    let (readable, verdict) = open(&sent, &anas).unwrap();
    assert!(readable.ends_with(b"Noon it is."));
    assert_eq!(
        verdict.signature,
        Signature::Good("Bo <bo@example.se>".into())
    );
}

/// A v6 key with Ed25519 and these encryption subkeys, in this order; its
/// preferences list only AES-128.
fn v6_key(encryption: &[KeyType]) -> SignedSecretKey {
    let subkeys = encryption
        .iter()
        .map(|t| {
            SubkeyParamsBuilder::default()
                .version(KeyVersion::V6)
                .key_type(t.clone())
                .can_encrypt(EncryptionCaps::All)
                .build()
                .unwrap()
        })
        .collect();
    SecretKeyParamsBuilder::default()
        .version(KeyVersion::V6)
        .key_type(KeyType::Ed25519)
        .can_certify(true)
        .primary_user_id("Cy <cy@example.net>".into())
        .preferred_symmetric_algorithms(vec![AES128].into())
        .preferred_aead_algorithms(vec![(AES128, AeadAlgorithm::Ocb)].into())
        .subkeys(subkeys)
        .build()
        .unwrap()
        .generate(rand08::thread_rng())
        .unwrap()
}

/// A certificate with an X25519 subkey and a later ML-KEM one is encrypted
/// to the ML-KEM one; one without is encrypted as before.
#[test]
fn the_post_quantum_subkey_is_chosen() {
    let both = SignedPublicKey::from(v6_key(&[KeyType::X25519, KeyType::MlKem768X25519]));
    let sub = encryption_subkey(&both).unwrap();
    assert_eq!(sub.key.algorithm(), Alg::MlKem768X25519);
    assert!(encrypts_post_quantum(&both));
    let classic = SignedPublicKey::from(v6_key(&[KeyType::X25519]));
    assert_eq!(
        encryption_subkey(&classic).unwrap().key.algorithm(),
        Alg::X25519
    );
    assert!(!encrypts_post_quantum(&classic));
}

/// §7.1: a certificate with post-quantum parts reads AES-256 and AES-256
/// with OCB unlisted, so §9.5's AES-256 is used where every recipient reads
/// it; a classic certificate listing only AES-128 still gets AES-128.
#[test]
fn post_quantum_certificates_read_aes_256_unlisted() {
    let pq = SignedPublicKey::from(v6_key(&[KeyType::MlKem768X25519]));
    let classic = SignedPublicKey::from(v6_key(&[KeyType::X25519]));
    assert_eq!(preferred_cipher(std::slice::from_ref(&pq)), AES256);
    assert_eq!(
        seipd_v2_suite(std::slice::from_ref(&pq)),
        (AES256, AeadAlgorithm::Ocb)
    );
    assert_eq!(preferred_cipher(std::slice::from_ref(&classic)), AES128);
    assert_eq!(
        seipd_v2_suite(&[pq.clone(), classic.clone()]),
        (AES128, AeadAlgorithm::Ocb)
    );
    assert_eq!(preferred_cipher(&[pq, classic]), AES128);
}
