use super::super::{
    Keyring, Protect, Signature, Signer, card::CardKey, fingerprint, keys, open, protect, test_key,
};
use crate::manage::compose_rules::KeyState;
use crate::sync::keys::Source;
use pgp::composed::{
    ArmorOptions, EncryptionCaps, KeyType, SecretKeyParamsBuilder, SignedPublicKey,
    SignedSecretKey, SubkeyParamsBuilder,
};
use pgp::crypto::ecc_curve::ECCCurve;
use pgp::packet::{PacketTrait as _, Signature as Packet, SubpacketData};
use pgp::types::{KeyDetails as _, Password, Timestamp};

const VERA: &str = "vera@example.org";
const BO: &str = "bo@example.se";
const PLANS: &[u8] = b"From: Bo <bo@example.se>\r\nTo: Vera <vera@example.org>\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\nMeet at noon.\r\n";
const DAY: u32 = 86_400;

/// What a test key may do.
#[derive(Clone, Copy, Default)]
struct Made {
    rsa: bool,
    primary_signs: bool,
    primary_encrypts: bool,
    signing_subkey: bool,
    encryption_subkey: bool,
}

/// A key for `uid` made ten days ago.
fn made(uid: &str, how: Made) -> SignedSecretKey {
    let at = Timestamp::from_secs(Timestamp::now().as_secs() - 10 * DAY);
    let signing = if how.rsa {
        KeyType::Rsa(2048)
    } else {
        KeyType::Ed25519Legacy
    };
    let encryption = if how.rsa {
        KeyType::Rsa(2048)
    } else {
        KeyType::ECDH(ECCCurve::Curve25519Legacy)
    };
    let mut subkeys = Vec::new();
    if how.signing_subkey {
        let mut sub = SubkeyParamsBuilder::default();
        sub.key_type(signing.clone()).can_sign(true).created_at(at);
        subkeys.push(sub.build().unwrap());
    }
    if how.encryption_subkey {
        let mut sub = SubkeyParamsBuilder::default();
        sub.key_type(encryption)
            .can_encrypt(EncryptionCaps::All)
            .created_at(at);
        subkeys.push(sub.build().unwrap());
    }
    let mut params = SecretKeyParamsBuilder::default();
    params
        .key_type(signing)
        .can_certify(true)
        .can_sign(how.primary_signs)
        .can_encrypt(if how.primary_encrypts {
            EncryptionCaps::All
        } else {
            EncryptionCaps::None
        })
        .created_at(at)
        .primary_user_id(uid.into())
        .subkeys(subkeys);
    params.build().unwrap().generate(&mut rand::rng()).unwrap()
}

/// `key` with its subkeys ended nine days ago, or without any key flags, as
/// some old keys are.
enum Change {
    SubkeysEnded,
    NoFlags,
}
fn changed(mut key: SignedSecretKey, change: Change) -> SignedSecretKey {
    let config = |old: &Packet| {
        let mut config = old.config().unwrap().clone();
        match change {
            Change::SubkeysEnded => {
                let end = SubpacketData::KeyExpirationTime(keys::lasting(DAY));
                config
                    .hashed_subpackets
                    .push(pgp::packet::Subpacket::regular(end).unwrap());
            }
            Change::NoFlags => config
                .hashed_subpackets
                .retain(|p| !matches!(p.data, SubpacketData::KeyFlags(_))),
        }
        config
    };
    let primary = key.primary_key.clone();
    let (public, none) = (primary.public_key(), Password::empty());
    if matches!(change, Change::NoFlags) {
        for user in &mut key.details.users {
            for s in &mut user.signatures {
                *s = config(s)
                    .sign_certification(&primary, public, &none, user.id.tag(), &user.id)
                    .unwrap();
            }
        }
    }
    for sub in &mut key.secret_subkeys {
        for s in &mut sub.signatures {
            *s = config(s)
                .sign_subkey_binding(&primary, public, &none, sub.key.public_key())
                .unwrap();
        }
    }
    key.verify_bindings().unwrap();
    key
}

fn signs_only() -> Made {
    Made {
        primary_signs: true,
        ..Default::default()
    }
}
fn with_encryption() -> Made {
    Made {
        primary_signs: true,
        encryption_subkey: true,
        ..Default::default()
    }
}

fn secret(key: &SignedSecretKey) -> String {
    key.to_armored_string(ArmorOptions::default()).unwrap()
}
fn public(key: &SignedSecretKey) -> String {
    SignedPublicKey::from(key.clone())
        .to_armored_string(ArmorOptions::default())
        .unwrap()
}
fn ring(own: &[&SignedSecretKey], others: &[&SignedSecretKey]) -> Keyring {
    let mut ring = Keyring::default();
    for key in own {
        ring.import(&secret(key), "").unwrap();
    }
    for key in others {
        ring.import(&public(key), "").unwrap();
    }
    ring
}
fn send(ring: &Keyring, sign: bool, encrypt: bool, inline: bool) -> anyhow::Result<Vec<u8>> {
    let how = Protect {
        sign,
        encrypt,
        inline,
        ..Default::default()
    };
    protect(PLANS, BO, &[VERA.into()], how, ring)
}
fn opens(sent: &[u8], key: &SignedSecretKey) -> bool {
    open(sent, &ring(&[key], &[])).is_some_and(|(_, v)| v.decrypted)
}
/// No raw message of pgp's, and it says whose key.
fn assert_clear(error: &anyhow::Error, address: &str) {
    let said = format!("{error:#}");
    assert!(said.contains(address), "{said}");
    assert!(!said.contains("only used for"), "{said}");
}

/// Of someone's keys, one mail can be encrypted to comes first, whatever
/// the order they were added in; one that only signs, or whose encryption
/// subkey ended, isn't chosen.
#[test]
fn a_key_that_can_be_encrypted_to_comes_first() {
    let bo = test_key("Bo <bo@example.se>", "");
    let good = made("Vera <vera@example.org>", with_encryption());
    let ended = changed(
        made("Vera <vera@example.org>", with_encryption()),
        Change::SubkeysEnded,
    );
    let sign_only = made("Vera <vera@example.org>", signs_only());
    for other in [&sign_only, &ended] {
        for others in [[other, &good], [&good, other]] {
            let ring = ring(&[&bo], &others);
            assert!(ring.encryption_state(VERA).usable());
            let found = ring.key_for(VERA).unwrap();
            assert_eq!(
                fingerprint(&found),
                fingerprint(&SignedPublicKey::from(good.clone()))
            );
            for inline in [false, true] {
                let sent = send(&ring, false, true, inline).unwrap();
                assert!(opens(&sent, &good) && opens(&sent, &bo));
            }
        }
    }
}

/// A key nothing can be encrypted to isn't usable: the composer says so
/// before sending, and sending says why in words.
#[test]
fn a_key_that_cant_be_encrypted_to_isnt_usable() {
    let bo = test_key("Bo <bo@example.se>", "");
    let ended = changed(
        made("Vera <vera@example.org>", with_encryption()),
        Change::SubkeysEnded,
    );
    let cases = [
        (made("Vera <vera@example.org>", signs_only()), false),
        (ended, true),
    ];
    for (key, expired) in cases {
        let ring = ring(&[&bo], &[&key]);
        let state = ring.encryption_state(VERA);
        assert!(!state.usable());
        assert_eq!(
            matches!(state, KeyState::Expired { at: Some(_) }),
            expired,
            "{state:?}"
        );
        assert!(ring.key_for(VERA).is_none());
        for inline in [false, true] {
            assert_clear(&send(&ring, false, true, inline).unwrap_err(), VERA);
        }
    }
}

/// An RSA primary key is encrypted to only where its flags allow it, or
/// where it has none, as old keys do.
#[test]
fn a_primary_key_is_encrypted_to_as_its_flags_allow() {
    let bo = test_key("Bo <bo@example.se>", "");
    let rsa = |primary_encrypts| {
        let how = Made {
            rsa: true,
            primary_encrypts,
            ..signs_only()
        };
        made("Vera <vera@example.org>", how)
    };
    let refused = ring(&[&bo], &[&rsa(false)]);
    assert!(!refused.encryption_state(VERA).usable());
    assert_clear(&send(&refused, false, true, false).unwrap_err(), VERA);

    for key in [rsa(true), changed(rsa(false), Change::NoFlags)] {
        let ring = ring(&[&bo], &[&key]);
        assert!(ring.encryption_state(VERA).usable());
        assert!(opens(&send(&ring, false, true, false).unwrap(), &key));
    }
}

/// pgp can't encrypt to Elgamal, which old keys have beside DSA: such a key
/// isn't usable, and doesn't come before one that is.
#[test]
fn an_elgamal_key_isnt_usable() {
    const ELGA: &str = "elga@example.org";
    /// Made with GnuPG 2.4.9: DSA, and Elgamal for encryption.
    const OLD: &str = include_str!("elgamal-public-key.asc");
    let bo = test_key("Bo <bo@example.se>", "");
    let how = Protect {
        encrypt: true,
        ..Default::default()
    };
    let mut ring = ring(&[&bo], &[]);
    ring.import(OLD, "").unwrap();
    assert!(!ring.encryption_state(ELGA).usable());
    let error = protect(PLANS, BO, &[ELGA.into()], how, &ring).unwrap_err();
    assert_clear(&error, ELGA);
    assert!(!format!("{error:#}").contains("Elgamal"), "{error:#}");

    let good = made("Elga <elga@example.org>", with_encryption());
    ring.import(&public(&good), "").unwrap();
    let sent = protect(PLANS, BO, &[ELGA.into()], how, &ring).unwrap();
    assert!(opens(&sent, &good));
}

/// An encryption subkey without flags, as old keys have, is used.
#[test]
fn a_subkey_without_flags_is_encrypted_to() {
    let bo = test_key("Bo <bo@example.se>", "");
    let key = changed(
        made("Vera <vera@example.org>", with_encryption()),
        Change::NoFlags,
    );
    let ring = ring(&[&bo], &[&key]);
    assert!(ring.encryption_state(VERA).usable());
    assert!(opens(&send(&ring, false, true, false).unwrap(), &key));
}

/// When mail can be encrypted to a key until is the earlier of its own end
/// and its encryption subkey's.
#[test]
fn a_key_ends_with_its_encryption_subkey() {
    let key = made("Vera <vera@example.org>", with_encryption());
    let mut ends = changed(key, Change::SubkeysEnded);
    // Ends in twenty days, the primary key never.
    let primary = ends.primary_key.clone();
    let sub = &mut ends.secret_subkeys[0];
    let mut config = sub.signatures[0].config().unwrap().clone();
    config
        .hashed_subpackets
        .retain(|p| !matches!(p.data, SubpacketData::KeyExpirationTime(_)));
    let end = SubpacketData::KeyExpirationTime(keys::lasting(30 * DAY));
    config
        .hashed_subpackets
        .push(pgp::packet::Subpacket::regular(end).unwrap());
    sub.signatures[0] = config
        .sign_subkey_binding(
            &primary,
            primary.public_key(),
            &Password::empty(),
            sub.key.public_key(),
        )
        .unwrap();
    let at = i64::from(sub.key.created_at().as_secs()) + i64::from(30 * DAY);
    assert_eq!(
        ring(&[], &[&ends]).encryption_state(VERA),
        KeyState::Usable { expires: Some(at) }
    );
}

/// Your copy goes to a key of yours it can be encrypted to; without one,
/// encrypting is refused in words.
#[test]
fn your_own_copy_needs_a_key_that_can_be_encrypted_to() {
    let vera = test_key("Vera <vera@example.org>", "");
    let signs = made("Bo <bo@example.se>", signs_only());
    let reads = made("Bo <bo@example.se>", with_encryption());
    for inline in [false, true] {
        let error = send(&ring(&[&signs], &[&vera]), true, true, inline).unwrap_err();
        assert_clear(&error, BO);
        let sent = send(&ring(&[&signs, &reads], &[&vera]), true, true, inline).unwrap();
        assert!(opens(&sent, &vera) && opens(&sent, &reads));
    }
}

/// A primary key whose flags don't allow signing doesn't sign; one without
/// flags does, and so does one whose signing subkey ended.
#[test]
fn a_primary_key_signs_as_its_flags_allow() {
    let encrypts = Made {
        encryption_subkey: true,
        ..Default::default()
    };
    let certifies = made("Bo <bo@example.se>", encrypts);
    for inline in [false, true] {
        let error = send(&ring(&[&certifies], &[]), true, false, inline).unwrap_err();
        assert_clear(&error, BO);
    }
    let old = changed(certifies, Change::NoFlags);
    let ended = Made {
        primary_signs: true,
        signing_subkey: true,
        ..Default::default()
    };
    let ended = changed(made("Bo <bo@example.se>", ended), Change::SubkeysEnded);
    for key in [old, ended] {
        let sent = send(&ring(&[&key], &[]), true, false, false).unwrap();
        let (_, verdict) = open(&sent, &ring(&[], &[&key])).unwrap();
        assert!(
            matches!(verdict.signature, Signature::Good(_)),
            "{verdict:?}"
        );
    }
}

/// A key of yours that ended or was revoked gives way to one that signs,
/// here or on a card.
#[test]
fn a_key_of_yours_that_signs_comes_first() {
    let lapsed = keys::lapsed_test_key("Bo <bo@example.se>");
    let good = test_key("Bo <bo@example.se>", "");
    let print = |k: &SignedSecretKey| fingerprint(&SignedPublicKey::from(k.clone()));
    let mut both = ring(&[&lapsed, &good], &[]);
    let sent = send(&both, true, false, false).unwrap();
    let (_, verdict) = open(&sent, &ring(&[], &[&good])).unwrap();
    assert!(
        matches!(verdict.signature, Signature::Good(_)),
        "{verdict:?}"
    );
    assert_eq!(
        both.own_public(BO).map(|k| fingerprint(&k)),
        Some(print(&good))
    );

    both.remove(&print(&good));
    let signing = SignedPublicKey::from(good.clone());
    both.add_card(CardKey {
        ident: "0006:00000001".into(),
        public: public(&good),
        signing: Some(fingerprint(&signing.public_subkeys[0].key)),
        ..Default::default()
    });
    assert!(matches!(both.signer(BO), Some(Signer::Card(_))));
    assert_eq!(
        both.own_public(BO).map(|k| fingerprint(&k)),
        Some(print(&good))
    );
}

/// Your address needs a new key when none of its keys can sign for good; an
/// expired one is renewed instead.
#[test]
fn a_new_key_is_made_where_none_can_sign() {
    let revoked = |key: &SignedSecretKey| {
        let mut ring = ring(&[key], &[]);
        let why = keys::RevocationReason::Superseded;
        let certificate = keys::revocation_certificate(key, why, "").unwrap();
        ring.import(&certificate, "").unwrap();
        ring
    };
    let good = test_key("Bo <bo@example.se>", "");
    assert!(Keyring::default().needs_own_key(BO));
    assert!(!ring(&[&good], &[]).needs_own_key(BO));
    let lapsed = keys::lapsed_test_key("Bo <bo@example.se>");
    assert!(!ring(&[&lapsed], &[]).needs_own_key(BO));
    let mut given_up = revoked(&good);
    assert!(given_up.needs_own_key(BO));
    given_up
        .create("Bo", BO, None, super::super::KeyVersion::V4)
        .unwrap();
    assert!(!given_up.needs_own_key(BO));
}

/// Of what a lookup serves, a key mail can be encrypted to is taken; one
/// that can't be doesn't replace one that can, unless that came in mail
/// alone, which anyone could have sent.
#[test]
fn a_lookup_doesnt_trade_a_usable_key_for_one_that_isnt() {
    let sign_only = made("Vera <vera@example.org>", signs_only());
    let good = made("Vera <vera@example.org>", with_encryption());
    let bytes = |k: &SignedSecretKey| {
        use pgp::ser::Serialize as _;
        SignedPublicKey::from(k.clone()).to_bytes().unwrap()
    };
    let print = |k: &SignedSecretKey| fingerprint(&SignedPublicKey::from(k.clone()));
    let served = [bytes(&sign_only), bytes(&good)].concat();
    let mut ring = Keyring::default();
    assert!(ring.add_found_from(VERA, &served, Source::Wkd).unwrap());
    assert_eq!(ring.found_fingerprint(VERA), Some(print(&good)));
    assert_eq!(
        super::super::usable_key_for(&served, VERA),
        Some(print(&good))
    );

    assert!(
        !ring
            .add_found_from(VERA, &bytes(&sign_only), Source::Wkd)
            .unwrap()
    );
    assert_eq!(ring.found_fingerprint(VERA), Some(print(&good)));
    // The domain's own word counts for more.
    let signed_dns = Source::Dane {
        dnssec_validated: true,
    };
    assert!(
        ring.add_found_from(VERA, &bytes(&sign_only), signed_dns)
            .unwrap()
    );

    let mut ring = Keyring::default();
    ring.add_autocrypt(VERA, &bytes(&good)).unwrap();
    assert!(
        ring.add_found_from(VERA, &bytes(&sign_only), Source::Wkd)
            .unwrap()
    );
    assert_eq!(ring.found_fingerprint(VERA), Some(print(&sign_only)));
    // Not usable, it doesn't keep a better one from being found.
    assert!(ring.key_for(VERA).is_none());
    assert!(
        ring.add_found_from(VERA, &bytes(&good), Source::Wkd)
            .unwrap()
    );
}

/// A lookup you ask for says when its key replaces another one, and why it
/// isn't used where it isn't.
#[test]
fn a_lookup_says_what_became_of_the_key() {
    use pgp::ser::Serialize as _;
    let bytes = |k: &SignedSecretKey| SignedPublicKey::from(k.clone()).to_bytes().unwrap();
    let first = made("Vera <vera@example.org>", with_encryption());
    let second = made("Vera <vera@example.org>", with_encryption());
    let sign_only = made("Vera <vera@example.org>", signs_only());
    let (on, label) = (Source::Wkd, Source::Wkd.label());
    let found = t!(
        "encryption-found-the-key-for-on",
        email = VERA,
        label = label
    );
    let another = t!(
        "encryption-found-another-key-for-on",
        email = VERA,
        label = label
    );

    let mut ring = Keyring::default();
    ring.add_autocrypt(VERA, &bytes(&first)).unwrap();
    assert_eq!(ring.take_lookup(VERA, &bytes(&first), on).unwrap(), found);
    assert_eq!(
        ring.take_lookup(VERA, &bytes(&second), on).unwrap(),
        another
    );
    assert_eq!(ring.unverified(&[VERA.into()]), [VERA]);

    let refused = |ring: &mut Keyring, key| {
        let error = ring.take_lookup(VERA, &bytes(key), on).unwrap_err();
        error.to_string()
    };
    assert_eq!(
        refused(&mut ring, &sign_only),
        t!("encryption-found-key-is-no-use", email = VERA)
    );
    ring.verify(&fingerprint(&SignedPublicKey::from(second.clone())));
    assert_eq!(
        refused(&mut ring, &first),
        t!("encryption-found-key-isnt-the-checked-one", email = VERA)
    );
    let mut imported = super::tests::ring(&[], &[&first]);
    assert_eq!(
        refused(&mut imported, &second),
        t!("encryption-you-already-have-a-key-for-2", email = VERA)
    );
}

/// A fingerprint that's too short is asked for whole, with the length this
/// key's has.
#[test]
fn a_short_fingerprint_is_asked_for_whole() {
    let mut ring = Keyring::default();
    let made = ring.create("Vera", VERA, None, super::super::KeyVersion::V6);
    let fp = made.unwrap();
    assert_eq!(fp.len(), 64);
    let error = ring.check(&fp, &fp[..40]).unwrap_err().to_string();
    assert!(error.contains("64"), "{error}");
    ring.check(&fp, &fp).unwrap();
}
