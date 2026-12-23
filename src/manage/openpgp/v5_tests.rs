//! Version 5 keys and Kyber, with what GnuPG 2.4.9 (Vera) and 2.5.25 made for
//! these tests (`librepgp/`): Kai's key is version 4 with a Kyber subkey
//! (password "1234"), Lea's Ed448 and X448, Mio's version 4 with a Kyber and
//! an X25519 subkey, and Ned's version 4 with Kyber over Brainpool P-512,
//! which pgp doesn't have. That GnuPG reads the replies is in
//! docs/VERIFICATION.md.
use super::super::librepgp::{
    OCB_SIGNED_BY_V5, PLAIN, TO_V5, V5_SIGNATURE, VERA_V5_PUBLIC, VERA_V5_SECRET, binary, lenas,
    mail,
};
use super::super::{
    Keyring, Protect, Signature, encryption_subkey, fingerprint, open, protect, test_key,
};
use super::*;
use crate::manage::compose_rules::KeyState;
use pgp::composed::{ArmorOptions, Deserializable as _, SignedSecretKey};
use pgp::packet::{Packet, PacketParser, PacketTrait as _, PublicKeyEncryptedSessionKey};
use pgp::types::PkeskVersion;

const KAI: &str = include_str!("librepgp/kai-secret.asc");
const LEA: &str = include_str!("librepgp/lea-secret.asc");
const MIO: &str = include_str!("librepgp/mio-public.asc");
const NED: &str = include_str!("librepgp/ned-public.asc");
/// A version 4 key that signs over Brainpool P-512.
const PIM: &str = include_str!("librepgp/pim-public.asc");
/// Signed by Vera and encrypted to Kai.
const TO_KAI: &str = include_str!("librepgp/to-kai.asc");
/// The same, to Lea and Kai.
const TO_LEA: &str = include_str!("librepgp/to-lea.asc");
const CLEARTEXT: &str = include_str!("librepgp/v5-cleartext.asc");
const VERA: &str = "Vera <vera@example.org>";

fn ring(keys: &[&str]) -> Keyring {
    let mut ring = Keyring::default();
    for key in keys {
        assert_eq!(ring.import(key, "1234").unwrap(), 1);
    }
    ring
}

fn public(secret: &str) -> String {
    let mut own = ring(&[secret]);
    let key = SignedPublicKey::from(own.secret_keys().remove(0));
    own.secret.clear();
    key.to_armored_string(ArmorOptions::default()).unwrap()
}

/// A version 4 key as other apps make them, secret, armored.
fn v4(uid: &str) -> String {
    test_key(uid, "")
        .to_armored_string(ArmorOptions::default())
        .unwrap()
}

#[test]
fn version_5_keys_are_imported_and_kept_as_they_are() {
    for (secret, bits) in [(VERA_V5_SECRET, 256), (LEA, 448), (KAI, 256)] {
        let own = ring(&[secret]);
        let [listed]: [_; 1] = own.list().try_into().unwrap();
        assert!(listed.secret && listed.unsupported.is_none());
        let v5 = secret != KAI;
        assert_eq!(listed.fingerprint.len(), if v5 { 64 } else { 40 }, "{bits}");
        assert_eq!(listed.post_quantum, !v5);
        // As kept, read again and written again, it's the same.
        let (key, _) = SignedSecretKey::from_string(&own.secret[0]).unwrap();
        key.verify_bindings().unwrap();
        let again = key.to_armored_string(ArmorOptions::default()).unwrap();
        assert_eq!(again, own.secret[0]);
        // The public key is another person's elsewhere.
        let others = ring(&[&public(secret)]);
        assert_eq!(others.list()[0].fingerprint, listed.fingerprint);
        assert!(!others.list()[0].secret);
    }
    let vera = ring(&[VERA_V5_PUBLIC]);
    assert!(vera.list()[0].fingerprint.starts_with("3ACB4502EDFA3F5C"));

    let mut locked = Keyring::default();
    let error = locked.import(KAI, "").unwrap_err().to_string();
    assert!(error.contains("passphrase"), "{error}");
    assert!(locked.import(KAI, "wrong").is_err());
}

#[test]
fn mail_to_version_5_and_kyber_keys_opens() {
    let good = Signature::Good(VERA.into());
    for (secret, armored) in [(KAI, TO_KAI), (LEA, TO_LEA), (KAI, TO_LEA)] {
        let ring = ring(&[secret, VERA_V5_PUBLIC]);
        let (readable, verdict) = open(&mail(VERA, armored), &ring).unwrap();
        assert!(verdict.decrypted);
        assert_eq!(verdict.signature, good);
        assert!(readable.ends_with(b"Meet at noon.\r\n"));
        // Inline, too.
        let inline = format!("From: {VERA}\r\nContent-Type: text/plain\r\n\r\n{armored}");
        assert!(open(inline.as_bytes(), &ring).unwrap().1.decrypted);
    }
    let vera = ring(&[VERA_V5_SECRET]);
    assert!(open(&mail(VERA, TO_V5), &vera).unwrap().1.decrypted);
    // Not with another's key, of any version.
    for (secret, armored) in [(LEA, TO_KAI), (VERA_V5_SECRET, TO_LEA), (KAI, TO_V5)] {
        assert!(open(&mail(VERA, armored), &ring(&[secret])).is_none());
    }
    assert!(open(&mail(VERA, TO_KAI), &lenas()).is_none());
}

#[test]
fn version_5_signatures_are_checked() {
    let good = Signature::Good(VERA.into());
    let mut knows = lenas();
    knows.import(VERA_V5_PUBLIC, "").unwrap();
    let (_, verdict) = open(&mail(VERA, OCB_SIGNED_BY_V5), &knows).unwrap();
    assert_eq!(verdict.signature, good);

    let signature = V5_SIGNATURE.replace('\n', "\r\n");
    let signed = |from: &str, body: &str| {
        format!(
            "From: {from}\r\nSubject: Plans\r\nContent-Type: multipart/signed; protocol=\"application/pgp-signature\"; micalg=pgp-sha512; boundary=\"b\"\r\n\r\n--b\r\n{body}\r\n\r\n--b\r\nContent-Type: application/pgp-signature\r\n\r\n{signature}\r\n--b--\r\n"
        )
        .into_bytes()
    };
    let check = |mail: &[u8], ring: &Keyring| open(mail, ring).unwrap().1.signature;
    let changed = PLAIN.replace("noon", "dusk");
    assert_eq!(check(&signed(VERA, PLAIN), &knows), good);
    assert_eq!(check(&signed(VERA, &changed), &knows), Signature::Bad);
    assert_eq!(
        check(&signed("Mallory <mallory@example.org>", PLAIN), &knows),
        Signature::OtherSender(VERA.into())
    );

    let clear =
        |text: &str| format!("From: {VERA}\r\nContent-Type: text/plain\r\n\r\n{text}").into_bytes();
    assert_eq!(check(&clear(CLEARTEXT), &knows), good);
    let changed = CLEARTEXT.replace("noon", "dusk");
    assert_eq!(check(&clear(&changed), &knows), Signature::Bad);
    assert_eq!(check(&clear(CLEARTEXT), &lenas()), Signature::UnknownKey);
}

const REPLY: &[u8] = b"From: Lena <lena@example.org>\r\nTo: Vera <vera@example.org>\r\nSubject: Re: Plans\r\nContent-Type: text/plain\r\n\r\nFine.\r\n";

fn encrypted(to: &[&str], ring: &Keyring) -> Result<Vec<u8>> {
    let how = Protect {
        sign: true,
        encrypt: true,
        ..Default::default()
    };
    let to: Vec<String> = to.iter().map(|t| format!("{t}@example.org")).collect();
    protect(REPLY, "lena@example.org", &to, how, ring)
}

/// The PKESK packets of `sent`, whose data is in a SEIPD packet.
fn session_keys(sent: &[u8]) -> Vec<PublicKeyEncryptedSessionKey> {
    let (armored, _) = crate::manage::crypto::encrypted_part(sent).unwrap();
    let packets = PacketParser::new(std::io::Cursor::new(binary(&armored)));
    let mut keys = Vec::new();
    for packet in packets {
        match packet.unwrap() {
            Packet::PublicKeyEncryptedSessionKey(k) => keys.push(k),
            packet => assert_eq!(packet.tag(), Tag::SymEncryptedProtectedData),
        }
    }
    keys
}

/// A reply to these people is what everyone gets, but for how the session key
/// is encrypted to them; others get nothing LibrePGP has.
#[test]
fn replies_to_version_5_and_kyber_keys_open() {
    let mut own = lenas();
    for key in [VERA_V5_PUBLIC, &public(LEA), &public(KAI), MIO] {
        own.import(key, "").unwrap();
    }
    for (name, secret) in [("vera", VERA_V5_SECRET), ("lea", LEA), ("kai", KAI)] {
        assert!(
            own.encryption_state(&format!("{name}@example.org"))
                .usable()
        );
        let sent = encrypted(&[name], &own).unwrap();
        let keys = session_keys(&sent);
        assert!(keys.iter().all(|k| k.version() == PkeskVersion::V3));
        let theirs = ring(&[secret, &public_of(&own, "lena@example.org")]);
        let (readable, verdict) = open(&sent, &theirs).unwrap();
        assert_eq!(
            verdict.signature,
            Signature::Good("Lena <lena@example.org>".into())
        );
        assert!(readable.ends_with(b"Fine."));
        assert!(open(&sent, &own).unwrap().1.decrypted, "Lena's own copy");
    }
    // Mio's X25519 subkey, version 4, before the Kyber one; the same message.
    let sent = encrypted(&["olga", "mio", "kai"], &own).unwrap();
    let algorithms: Vec<_> = session_keys(&sent)
        .iter()
        .map(|k| k.algorithm().unwrap())
        .collect();
    use PublicKeyAlgorithm::{ECDH, Kyber};
    assert_eq!(algorithms, [ECDH, ECDH, Kyber, ECDH]);
    let mio = own.key_for("mio@example.org").unwrap();
    assert_eq!(mio.public_subkeys.len(), 2);
    let subkey = encryption_subkey(&mio).unwrap();
    assert_eq!(subkey.key.version(), KeyVersion::V4);
}

fn public_of(ring: &Keyring, email: &str) -> String {
    SignedPublicKey::from(ring.own_key(email).unwrap())
        .to_armored_string(ArmorOptions::default())
        .unwrap()
}

/// Where someone has a key every app reads as well, that one is taken, in
/// either order, and a version 5 key found for them doesn't replace it.
#[test]
fn other_keys_are_preferred() {
    let other = v4(VERA);
    let (key, _) = SignedSecretKey::from_string(&other).unwrap();
    let v4_public = SignedPublicKey::from(key);
    let v4_armored = v4_public
        .to_armored_string(ArmorOptions::default())
        .unwrap();
    let wanted = fingerprint(&v4_public);
    for keys in [[VERA_V5_PUBLIC, &v4_armored], [&v4_armored, VERA_V5_PUBLIC]] {
        let ring = ring(&keys);
        let key = ring.key_for("vera@example.org").unwrap();
        assert_eq!(fingerprint(&key), wanted);
    }
    let own = ring(&[VERA_V5_SECRET, &other]);
    let key = SignedPublicKey::from(own.own_key("vera@example.org").unwrap());
    assert_eq!(fingerprint(&key), wanted);

    let mut found = Keyring::default();
    let v5 = VERA_V5_PUBLIC.as_bytes();
    assert!(found.add_found("vera@example.org", v5).unwrap());
    assert!(
        found
            .add_found("vera@example.org", v4_armored.as_bytes())
            .unwrap()
    );
    assert!(!found.add_found("vera@example.org", v5).unwrap());
    assert_eq!(found.list().len(), 1);
    assert_eq!(found.list()[0].fingerprint, wanted);
}

/// Autocrypt headers, gossip and what key directories get have no version 5
/// key or subkey.
#[test]
fn version_5_keys_arent_sent_to_others() {
    let vera = ring(&[VERA_V5_SECRET]);
    assert!(vera.own_public("vera@example.org").is_some());
    assert_eq!(vera.autocrypt_header_line("vera@example.org"), None);
    let error = vera.publishable_keys().unwrap_err().to_string();
    assert!(error.contains("Version 5"), "{error}");
    // Nothing to encrypt to would be left of Kai's.
    let kai = ring(&[KAI]);
    assert_eq!(kai.autocrypt_header_line("kai@example.org"), None);
    assert!(kai.publishable_keys().is_err());

    let mio = without_v5(ring(&[MIO]).public_keys().remove(0)).unwrap();
    mio.verify_bindings().unwrap();
    assert_eq!(mio.public_subkeys.len(), 1);
    assert_eq!(mio.public_subkeys[0].key.version(), KeyVersion::V4);
    let lena = lenas().public_keys().remove(0);
    assert_eq!(without_v5(lena.clone()), Some(lena));
    assert_eq!(Keyring::default().publishable_keys().unwrap(), []);

    // Gossip is inside the encrypted part, for whom the message shows.
    let mut own = lenas();
    own.import(VERA_V5_PUBLIC, "").unwrap();
    let both = "Vera <vera@example.org>, Olga <olga@example.org>";
    let message = String::from_utf8(REPLY.to_vec())
        .unwrap()
        .replace(VERA, both);
    let to = ["vera@example.org".to_owned(), "olga@example.org".into()];
    let how = Protect {
        encrypt: true,
        ..Default::default()
    };
    let sent = protect(message.as_bytes(), "lena@example.org", &to, how, &own).unwrap();
    let secrets = own.secrets();
    let (armored, _) = crate::manage::crypto::encrypted_part(&sent).unwrap();
    let (opened, _) = pgp::composed::Message::from_string(&armored).unwrap();
    let mut opened = super::super::nested::unwrap_message(opened, &secrets, &mut 0).unwrap();
    let inner = opened.as_data_string().unwrap();
    assert!(inner.contains("Autocrypt-Gossip: addr=olga@example.org"));
    assert!(!inner.contains("addr=vera@example.org"));
}

/// A version 5 key of yours opens mail, and that is all it does.
#[test]
fn version_5_keys_of_yours_dont_sign() {
    let mut own = ring(&[VERA_V5_SECRET]);
    let how = Protect {
        sign: true,
        ..Default::default()
    };
    let message = String::from_utf8(REPLY.to_vec())
        .unwrap()
        .replace("lena@", "vera@");
    let sign = |ring: &Keyring| protect(message.as_bytes(), "vera@example.org", &[], how, ring);
    let error = sign(&own).unwrap_err().to_string();
    assert!(error.contains("version 5"), "{error}");
    let fp = own.list()[0].fingerprint.clone();
    let error = own.renew(&fp, None).unwrap_err().to_string();
    assert!(error.contains("version 5"), "{error}");
    let reason = super::super::keys::RevocationReason::Retired;
    let error = own.revocation_certificate(&fp, reason, "").unwrap_err();
    assert!(error.to_string().contains("version 5"), "{error}");

    // Another one does, beside it or as its owner's primary key.
    own.import(&v4(VERA), "").unwrap();
    let sent = sign(&own).unwrap();
    assert_eq!(
        open(&sent, &own).unwrap().1.signature,
        Signature::Good(VERA.into())
    );
    let kai = ring(&[KAI]);
    let message = message.replace("vera@", "kai@");
    protect(message.as_bytes(), "kai@example.org", &[], how, &kai).unwrap();
}

/// A key mail can't be encrypted to is kept, for its signatures, and says why;
/// what can't be read at all says why, too.
#[test]
fn keys_that_cant_be_used_say_why() {
    let mut own = lenas();
    assert_eq!(own.import(NED, "").unwrap(), 1);
    let listed = own.list();
    let ned = listed.iter().find(|k| k.users[0].starts_with("Ned"));
    let reason = ned.unwrap().unsupported.as_deref();
    assert_eq!(reason, Some("Kyber (brainpoolP512r1)"));
    assert!(listed.iter().filter(|k| k.unsupported.is_some()).count() == 1);
    assert_eq!(
        own.encryption_state("ned@example.org"),
        KeyState::Unsupported
    );
    let error = encrypted(&["ned"], &own).unwrap_err().to_string();
    assert!(error.contains("ned@example.org"), "{error}");

    let armor = |body: &[u8]| {
        let mut packet = vec![0x98, body.len() as u8];
        packet.extend(body);
        let encoded = {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.encode(packet)
        };
        format!(
            "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\n{encoded}\n-----END PGP PUBLIC KEY BLOCK-----\n"
        )
    };
    let mut import = |armored: &str| own.import(armored, "").unwrap_err().to_string();
    let pim = import(PIM);
    assert!(pim.contains("ECDSA (brainpoolP512r1)"), "{pim}");
    let v7 = import(&armor(&[7, 0, 0, 0, 0, 27, 0, 0, 0, 1, 0]));
    assert!(v7.contains("version 7"), "{v7}");
    let unknown = import(&armor(&[4, 0, 0, 0, 0, 77, 1, 2, 3]));
    assert!(unknown.contains("77"), "{unknown}");
    let none = import("-----BEGIN PGP PUBLIC KEY BLOCK-----\n\n-----END PGP PUBLIC KEY BLOCK-----");
    assert!(none.contains("No OpenPGP keys"), "{none}");
    for cut in (0..NED.len()).step_by(41) {
        let _ = unreadable_reason(&NED[..cut]);
        assert!(own_import_fails(&NED[..cut]), "{cut}");
    }
}

fn own_import_fails(armored: &str) -> bool {
    Keyring::default().import(armored, "").is_err()
}
