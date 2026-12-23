//! Which key is chosen where someone, or you, have a version 5 key beside
//! others. Made with GnuPG 2.5.25 (`librepgp/`): Ola's version 5 key and
//! Eli's version 4 one have X448 subkeys that ended, Rae's RSA key one for
//! Kyber over Brainpool P-512, which pgp doesn't have, Una's signing subkey
//! is over that curve too, and Sol's key only certifies, with an Ed448
//! signing subkey.
use super::super::librepgp::{VERA_V5_PUBLIC, VERA_V5_SECRET};
use super::super::{
    Keyring, Protect, Signature, Signer, card::CardKey, fingerprint, open, protect, test_key,
};
use crate::manage::compose_rules::KeyState;
use crate::sync::keys::Source;
use pgp::composed::{ArmorOptions, SignedPublicKey, SignedSecretKey};
use pgp::types::KeyDetails as _;

const OLA: &str = include_str!("librepgp/ola-public.asc");
const ELI: &str = include_str!("librepgp/eli-public.asc");
const RAE: &str = include_str!("librepgp/rae-public.asc");
const UNA: &str = include_str!("librepgp/una-public.asc");
const SOL: &str = include_str!("librepgp/sol-secret.asc");
const NED: &str = include_str!("librepgp/ned-public.asc");
const VERA: &str = "vera@example.org";
const BO: &str = "bo@example.se";
const PLANS: &[u8] = b"From: Bo <bo@example.se>\r\nTo: You <you@example.org>\r\nSubject: Plans\r\nContent-Type: text/plain\r\n\r\nMeet at noon.\r\n";

fn public(key: &SignedSecretKey) -> String {
    SignedPublicKey::from(key.clone())
        .to_armored_string(ArmorOptions::default())
        .unwrap()
}
fn secret(key: &SignedSecretKey) -> String {
    key.to_armored_string(ArmorOptions::default()).unwrap()
}
fn print(key: &SignedSecretKey) -> String {
    fingerprint(&SignedPublicKey::from(key.clone()))
}
/// Bo's keyring, with these keys of others.
fn bos(others: &[&str]) -> Keyring {
    let mut ring = Keyring::default();
    ring.import(&secret(&test_key("Bo <bo@example.se>", "")), "")
        .unwrap();
    for key in others {
        ring.import(key, "").unwrap();
    }
    ring
}
fn encrypt(ring: &Keyring, to: &str) -> anyhow::Result<Vec<u8>> {
    let how = Protect {
        encrypt: true,
        ..Default::default()
    };
    protect(PLANS, BO, &[to.into()], how, ring)
}
fn sign(ring: &Keyring, from: &str) -> anyhow::Result<Vec<u8>> {
    let how = Protect {
        sign: true,
        ..Default::default()
    };
    let message = String::from_utf8(PLANS.to_vec()).unwrap().replace(BO, from);
    protect(message.as_bytes(), from, &[], how, ring)
}

/// An older version 4 key that ended, was revoked or only signs doesn't come
/// before a version 5 key that works.
#[test]
fn a_version_5_key_that_works_beats_one_that_doesnt() {
    use super::super::keys::{RevocationReason, lapsed_test_key, revocation_certificate};
    let uid = "Vera <vera@example.org>";
    let revoked = revocation_certificate(&test_key(uid, ""), RevocationReason::Retired, "");
    let sign_only = {
        let mut key = test_key(uid, "");
        key.secret_subkeys.truncate(1);
        public(&key)
    };
    let mut vera = Keyring::default();
    vera.import(VERA_V5_SECRET, "").unwrap();
    for other in [public(&lapsed_test_key(uid)), revoked.unwrap(), sign_only] {
        for keys in [[VERA_V5_PUBLIC, &other], [&other, VERA_V5_PUBLIC]] {
            let ring = bos(&keys);
            assert!(ring.encryption_state(VERA).usable());
            let sent = encrypt(&ring, VERA).unwrap();
            assert!(open(&sent, &vera).unwrap().1.decrypted);
        }
    }
}

/// A key left with nothing to encrypt to isn't usable, whatever its version;
/// sending says so in words.
#[test]
fn keys_whose_encryption_ended_or_isnt_supported_arent_usable() {
    let expired = |s: KeyState| matches!(s, KeyState::Expired { at: Some(_) });
    let unsupported = |s: KeyState| s == KeyState::Unsupported;
    type Is<'a> = &'a dyn Fn(KeyState) -> bool;
    let cases: [(&str, &str, Is); 4] = [
        ("ola", OLA, &expired),
        ("eli", ELI, &expired),
        ("rae", RAE, &unsupported),
        ("ned", NED, &unsupported),
    ];
    let mut wrong = Vec::new();
    for (name, key, is) in cases {
        let ring = bos(&[key]);
        let address = format!("{name}@example.org");
        let state = ring.encryption_state(&address);
        // No key for it, so a lookup before sending asks for another.
        let error = encrypt(&ring, &address).map_or_else(|e| format!("{e:#}"), |_| "sent".into());
        if !is(state)
            || ring.key_for(&address).is_some()
            || !error.contains(&address)
            || error.contains("only used for")
        {
            wrong.push(format!("{name}: {state:?}, {error}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    let rae = bos(&[RAE]).list().into_iter().find(|k| !k.secret).unwrap();
    assert_eq!(rae.unsupported.as_deref(), Some("Kyber (brainpoolP512r1)"));
}

/// A key found where one that can't be used was found before takes its place.
#[test]
fn an_unsupported_key_gives_way_to_one_found_later() {
    let mut ring = bos(&[]);
    let ned = "ned@example.org";
    assert!(
        ring.add_found_from(ned, NED.as_bytes(), Source::Wkd)
            .unwrap()
    );
    let better = test_key("Ned <ned@example.org>", "");
    assert!(
        ring.add_found_from(ned, public(&better).as_bytes(), Source::Wkd)
            .unwrap()
    );
    assert!(ring.encryption_state(ned).usable());
}

/// Anyone can send mail as Vera with a key of theirs in its Autocrypt
/// header: it doesn't keep out her version 5 key, which a lookup finds. One a
/// lookup found, which every app reads, does, but not for signed DNS.
#[test]
fn a_key_from_mail_alone_doesnt_keep_out_one_from_a_lookup() {
    let v5 = VERA_V5_PUBLIC.as_bytes();
    let forged = public(&test_key("Vera <vera@example.org>", ""));
    let is_v5 = |ring: &Keyring| ring.key_for(VERA).unwrap().fingerprint().as_bytes().len() == 32;
    let signed_dns = Source::Dane {
        dnssec_validated: true,
    };
    for source in [Source::Wkd, Source::KeysOpenpgpOrg, signed_dns] {
        let mut ring = bos(&[]);
        ring.add_autocrypt(VERA, forged.as_bytes()).unwrap();
        let said = ring.take_lookup(VERA, v5, source).unwrap();
        assert!(said.contains("replaces"), "{source:?}: {said}");
        assert!(is_v5(&ring));
        assert_eq!(
            ring.unverified(&[VERA.into()]).is_empty(),
            source.domain_vouched()
        );
        // Nor does another one from mail take its place.
        assert!(!ring.add_autocrypt(VERA, forged.as_bytes()).unwrap());
    }
    let mut ring = bos(&[]);
    ring.add_found_from(VERA, forged.as_bytes(), Source::Wkd)
        .unwrap();
    let error = ring.take_lookup(VERA, v5, Source::Wkd).unwrap_err();
    assert!(error.to_string().contains("GnuPG"), "{error}");
    assert!(ring.add_found_from(VERA, v5, signed_dns).unwrap());
    assert!(is_v5(&ring));
}

fn with_version_5() -> Keyring {
    let mut own = Keyring::default();
    own.import(VERA_V5_SECRET, "").unwrap();
    own
}

/// A version 5 key of yours, which only opens mail, doesn't keep you from
/// making another, which then signs.
#[test]
fn a_key_that_signs_can_be_made_beside_a_version_5_key() {
    let mut own = with_version_5();
    assert!(own.needs_own_key(VERA));
    own.create("Vera", VERA, None, super::super::KeyVersion::V4)
        .unwrap();
    assert!(!own.needs_own_key(VERA));
    let sent = sign(&own, VERA).unwrap();
    let (_, verdict) = open(&sent, &own).unwrap();
    assert!(matches!(verdict.signature, Signature::Good(_)));
}

/// Nor does it hide the key on your card.
#[test]
fn a_card_signs_before_a_version_5_key() {
    let on_card = test_key("Vera <vera@example.org>", "");
    let mut own = with_version_5();
    let certificate = SignedPublicKey::from(on_card.clone());
    own.add_card(CardKey {
        ident: "0006:00000001".into(),
        public: public(&on_card),
        signing: Some(fingerprint(&certificate.public_subkeys[0].key)),
        ..Default::default()
    });
    assert!(matches!(own.signer(VERA), Some(Signer::Card(_))));
    let shown = own.own_public(VERA).map(|k| fingerprint(&k));
    assert_eq!(shown, Some(print(&on_card)));
    assert!(own.sends_autocrypt(VERA));
}

/// Encrypted replies are asked for in the Autocrypt header, which mail from
/// an address with only a version 5 key doesn't have.
#[test]
fn replies_arent_asked_for_with_a_version_5_key() {
    assert!(!with_version_5().sends_autocrypt(VERA));
}

/// Sol's primary key only certifies: it doesn't sign in place of the version
/// 5 subkey that would.
#[test]
fn a_primary_key_doesnt_stand_in_for_a_version_5_signing_subkey() {
    let mut own = Keyring::default();
    own.import(SOL, "").unwrap();
    let error = sign(&own, "sol@example.org").unwrap_err().to_string();
    assert!(error.contains("version 5"), "{error}");
    assert!(own.needs_own_key("sol@example.org"));
}

/// A signing subkey whose signature can't be checked, as pgp doesn't have its
/// curve, isn't said to be a bad key.
#[test]
fn an_unsupported_signing_subkey_is_named() {
    let error = Keyring::default().import(UNA, "").unwrap_err().to_string();
    assert!(error.contains("ECDSA (brainpoolP512r1)"), "{error}");
    // One that was changed is.
    let (mut una, _) = {
        use pgp::composed::Deserializable as _;
        SignedPublicKey::from_string(UNA).unwrap()
    };
    let bo = SignedPublicKey::from(test_key("Bo <bo@example.se>", ""));
    una.details.users = bo.details.users;
    let changed = una.to_armored_string(ArmorOptions::default()).unwrap();
    let error = Keyring::default().import(&changed, "").unwrap_err();
    assert!(!error.to_string().contains("ECDSA"), "{error}");
}

/// `gpg --fingerprint` shows the first 50 digits of a version 5 key's
/// fingerprint, in fives; `gpg -k` all 64.
#[test]
fn a_fingerprint_as_gnupg_shows_it_is_checked() {
    const SHOWN: &str = "3ACB4 502ED FA3F5 CAEF6 E4BFC 7BF4D A91BB 7451E E1739 C7357";
    let ring = bos(&[VERA_V5_PUBLIC]);
    let fp = fingerprint(&ring.key_for(VERA).unwrap());
    let check = |given: &str| ring.clone().check(&fp, given);
    check(SHOWN).unwrap();
    check(&fp).unwrap();
    let mut checked = ring.clone();
    checked.check(&fp, SHOWN).unwrap();
    assert!(checked.verified.contains(&fp));

    let error = |given: &str| check(given).unwrap_err().to_string();
    assert!(error(&SHOWN.replace("C7357", "C7356")).contains("doesn't match"));
    assert!(error(&SHOWN.replace("3ACB4", "3ACB5")).contains("doesn't match"));
    assert!(error(&fp[..40]).contains("64"));
    // Another length isn't what GnuPG shows.
    check(&format!("{SHOWN} 00000")).unwrap_err();
    check(&fp[..49]).unwrap_err();

    // Version 6 fingerprints, as long, aren't cut short by anyone.
    let mut own = Keyring::default();
    let v6 = own
        .create("Vera", VERA, None, super::super::KeyVersion::V6)
        .unwrap();
    assert!(own.check(&v6, &v6[..50]).is_err());
}
