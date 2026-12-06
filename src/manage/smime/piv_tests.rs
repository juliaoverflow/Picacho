//! Native PIV against a software card that answers as SP 800-73-4 says:
//! SELECT, GET DATA, VERIFY, GENERAL AUTHENTICATE and YubiKey's GET
//! SERIAL, with command chaining in and `61xx` continuations out.
use super::*;
use crate::manage::smime::token::Known;
use crate::manage::smime::token::tests::{certificate, ec_key, rsa_key};
use openssl::pkey::{PKey, Private};
use std::cell::RefCell;

/// The identities `identities_on` finds on a card, with nothing added yet.
fn found_on(card: &mut FakeCard, pin: &str) -> Vec<TokenIdentity> {
    match identities_on(card, pin, &Known::new()).unwrap() {
        Card::Found(found) => found,
        other => panic!("{other:?}"),
    }
}

/// A PIV card in software.
struct FakeCard {
    /// Keys and certificates by slot.
    keys: Vec<(u8, PKey<Private>, Vec<u8>)>,
    pin: Vec<u8>,
    tries: u8,
    verified: bool,
    selected: bool,
    yubikey: Option<u32>,
    chuid_guid: Option<[u8; 16]>,
    /// Store the certificates gzip-compressed (CertInfo 0x01).
    compressed: bool,
    /// Data sent so far with CLA 0x10.
    chained: Vec<u8>,
    /// What's left of the last answer, for GET RESPONSE.
    pending: Vec<u8>,
    /// How many VERIFY commands came.
    verifies: usize,
}

impl FakeCard {
    fn new() -> Self {
        Self {
            keys: Vec::new(),
            pin: b"123456".to_vec(),
            tries: 3,
            verified: false,
            selected: false,
            yubikey: Some(12_345_678),
            chuid_guid: None,
            compressed: false,
            chained: Vec::new(),
            pending: Vec::new(),
            verifies: 0,
        }
    }
    fn with_key(mut self, slot: u8, email: &str, key: PKey<Private>) -> Self {
        let cert = certificate(email, &key).to_der().unwrap();
        self.keys.push((slot, key, cert));
        self
    }
    /// The first 256 bytes of `data`, the rest kept for GET RESPONSE.
    fn answer(&mut self, mut data: Vec<u8>, sw: u16) -> Vec<u8> {
        if data.len() > 256 {
            self.pending = data.split_off(256);
            let left = self.pending.len().min(256) as u8;
            data.extend_from_slice(&[0x61, left]);
            return data;
        }
        data.extend_from_slice(&sw.to_be_bytes());
        data
    }
    fn status(sw: u16) -> Vec<u8> {
        sw.to_be_bytes().to_vec()
    }
    fn object(&self, tag: &[u8]) -> Option<Vec<u8>> {
        if tag == [0x5F, 0xC1, 0x02] {
            let guid = self.chuid_guid?;
            return Some(ber(&[0x53], &ber(&[0x34], &guid)));
        }
        let slot = slots().find(|(_, object)| object == tag)?.0;
        let (_, _, cert) = self.keys.iter().find(|(s, _, _)| *s == slot)?;
        let (body, info) = if self.compressed {
            use std::io::Write as _;
            let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            gz.write_all(cert).unwrap();
            (gz.finish().unwrap(), 1u8)
        } else {
            (cert.clone(), 0u8)
        };
        let content = [
            ber(&[0x70], &body),
            ber(&[0x71], &[info]),
            ber(&[0xFE], &[]),
        ]
        .concat();
        Some(ber(&[0x53], &content))
    }
    fn authenticate(&mut self, p1: u8, p2: u8, data: &[u8]) -> Vec<u8> {
        if !self.verified {
            return Self::status(0x6982);
        }
        let Some((_, key, _)) = self.keys.iter().find(|(s, _, _)| *s == p2) else {
            return Self::status(0x6A86);
        };
        let Some(template) = find(data, 0x7C) else {
            return Self::status(0x6A80);
        };
        let result = if let Some(challenge) = find(template, 0x81) {
            if let Ok(rsa) = key.rsa() {
                assert!(
                    matches!(p1, 0x06 | 0x07 | 0x05 | 0x16),
                    "RSA algorithm {p1:#x}"
                );
                let mut out = vec![0u8; rsa.size() as usize];
                let n = rsa
                    .private_decrypt(challenge, &mut out, openssl::rsa::Padding::NONE)
                    .unwrap();
                out.truncate(n);
                out
            } else {
                assert!(matches!(p1, 0x11 | 0x14), "EC algorithm {p1:#x}");
                let ec = key.ec_key().unwrap();
                openssl::ecdsa::EcdsaSig::sign(challenge, &ec)
                    .unwrap()
                    .to_der()
                    .unwrap()
            }
        } else if let Some(point) = find(template, 0x85) {
            let ec = key.ec_key().unwrap();
            let mut ctx = openssl::bn::BigNumContext::new().unwrap();
            let peer = openssl::ec::EcPoint::from_bytes(ec.group(), point, &mut ctx).unwrap();
            let peer =
                PKey::from_ec_key(openssl::ec::EcKey::from_public_key(ec.group(), &peer).unwrap())
                    .unwrap();
            let mut deriver = openssl::derive::Deriver::new(key).unwrap();
            deriver.set_peer(&peer).unwrap();
            deriver.derive_to_vec().unwrap()
        } else {
            return Self::status(0x6A80);
        };
        let body = [ber(&[0x82], &result)].concat();
        self.answer(ber(&[0x7C], &body), 0x9000)
    }
}

impl Apdu for FakeCard {
    fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>> {
        let (cla, ins, p1, p2) = (apdu[0], apdu[1], apdu[2], apdu[3]);
        // Data: Lc then that many bytes (short APDUs only); Le may follow.
        let data = if apdu.len() > 5 {
            let lc = usize::from(apdu[4]);
            assert!(apdu.len() == 5 + lc || apdu.len() == 6 + lc, "a short APDU");
            apdu[5..5 + lc].to_vec()
        } else {
            Vec::new()
        };
        if ins == 0xC0 {
            let take = self.pending.len().min(256);
            let chunk: Vec<u8> = self.pending.drain(..take).collect();
            let mut out = chunk;
            if self.pending.is_empty() {
                out.extend_from_slice(&[0x90, 0x00]);
            } else {
                out.extend_from_slice(&[0x61, self.pending.len().min(256) as u8]);
            }
            return Ok(out);
        }
        if cla & 0x10 != 0 {
            self.chained.extend_from_slice(&data);
            return Ok(Self::status(0x9000));
        }
        let data = [std::mem::take(&mut self.chained), data].concat();
        if ins == 0xA4 {
            self.selected = data.starts_with(AID);
            return Ok(Self::status(if self.selected { 0x9000 } else { 0x6A82 }));
        }
        if !self.selected {
            return Ok(Self::status(0x6D00));
        }
        Ok(match ins {
            0xF8 => match self.yubikey {
                Some(serial) => self.answer(serial.to_be_bytes().to_vec(), 0x9000),
                None => Self::status(0x6D00),
            },
            0xCB => {
                let tag = find(&data, 0x5C).unwrap_or_default().to_vec();
                match self.object(&tag) {
                    Some(object) => self.answer(object, 0x9000),
                    None => Self::status(0x6A82),
                }
            }
            0x20 => {
                self.verifies += 1;
                assert_eq!(data.len(), 8, "the PIN is padded to eight bytes");
                if self.tries == 0 {
                    return Ok(Self::status(0x6983));
                }
                let given: Vec<u8> = data.iter().copied().take_while(|b| *b != 0xFF).collect();
                if given == self.pin {
                    self.tries = 3;
                    self.verified = true;
                    Self::status(0x9000)
                } else {
                    self.tries -= 1;
                    self.verified = false;
                    Self::status(0x63C0 | u16::from(self.tries))
                }
            }
            0x87 => self.authenticate(p1, p2, &data),
            _ => Self::status(0x6D00),
        })
    }
}

/// A card's key as `PrivateOps`, for the CMS code in token.rs.
struct OnCard<'a> {
    card: RefCell<&'a mut FakeCard>,
    key: Key,
}
impl PrivateOps for OnCard<'_> {
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>> {
        sign_on(*self.card.borrow_mut(), &self.key, data)
    }
    fn rsa_decrypt(&self, encrypted: &[u8], oaep: Option<Hash>) -> Result<Vec<u8>> {
        rsa_decrypt_on(*self.card.borrow_mut(), &self.key, encrypted, oaep)
    }
    fn ecdh(&self, point: &[u8]) -> Result<Vec<u8>> {
        ecdh_on(*self.card.borrow_mut(), &self.key, point)
    }
}

#[test]
fn identities_are_found_on_the_card_and_the_pin_checked_once() {
    let mut card = FakeCard::new()
        .with_key(0x9A, "ana@example.org", ec_key())
        .with_key(0x9D, "ana@example.org", rsa_key());
    let found = found_on(&mut card, "123456");
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|i| i.module == MODULE && i.serial == "12345678")
    );
    assert_eq!(found[0].key_id, "9a");
    assert_eq!(found[1].key_id, "9d");
    assert_eq!(found[0].addresses(), ["ana@example.org"]);
    assert_eq!(found[0].pin_id(), "pkcs11:pcsc:piv#12345678");
    assert_eq!(card.verifies, 1);
    assert_eq!(key_of(&found[1]).unwrap().algorithm, 0x07);
    assert_eq!(key_of(&found[0]).unwrap().algorithm, 0x11);
}

#[test]
fn a_card_with_nothing_to_add_costs_no_pin_try() {
    // No certificates: the PIN isn't sent at all.
    let mut empty = FakeCard::new();
    assert!(matches!(
        identities_on(&mut empty, "000000", &Known::new()).unwrap(),
        Card::Nothing
    ));
    assert_eq!(empty.verifies, 0);
    // A card without PIV.
    struct NotPiv;
    impl Apdu for NotPiv {
        fn transmit(&mut self, _: &[u8]) -> Result<Vec<u8>> {
            Ok(vec![0x6A, 0x82])
        }
    }
    assert!(matches!(
        identities_on(&mut NotPiv, "123456", &Known::new()).unwrap(),
        Card::NotPiv
    ));
}

#[test]
fn wrong_pins_say_how_many_tries_are_left_and_stop() {
    let mut card = FakeCard::new().with_key(0x9C, "ana@example.org", ec_key());
    let e = identities_on(&mut card, "654321", &Known::new()).unwrap_err();
    assert!(e.downcast_ref::<PinRefused>().is_some(), "{e:#}");
    assert_eq!(
        e.to_string(),
        t!("security-keys-wrong-pin", tries = 2_i64).to_string()
    );
    card.tries = 0;
    let e = identities_on(&mut card, "123456", &Known::new()).unwrap_err();
    assert_eq!(e.to_string(), t!("security-keys-the-pin-is-blocked"));
    // A PIN PIV can't have is never sent.
    let before = card.verifies;
    assert!(verify(&mut card, "12345").is_err());
    assert!(verify(&mut card, "123456789").is_err());
    assert!(verify(&mut card, "  ").is_err());
    assert_eq!(card.verifies, before);
}

#[test]
fn compressed_certificates_and_cards_without_yubikey_serials_read() {
    let mut card = FakeCard::new().with_key(0x9E, "bo@example.org", rsa_key());
    card.compressed = true;
    card.yubikey = None;
    card.chuid_guid = Some([0xAB; 16]);
    let found = found_on(&mut card, "123456");
    assert_eq!(found[0].addresses(), ["bo@example.org"]);
    assert_eq!(found[0].serial, "ab".repeat(16));
    assert_eq!(found[0].key_id, "9e");
    // Without a CHUID either, the first certificate names the card.
    card.chuid_guid = None;
    let (serial, yubikey) = serial(&mut card).unwrap();
    assert!(serial.starts_with("cert-") && !yubikey, "{serial}");
    assert_eq!(
        serial,
        super::serial(&mut card).unwrap().0,
        "the same each time"
    );
}

#[test]
fn rsa_and_ec_keys_sign_on_the_card() {
    for (slot, key) in [(0x9C, rsa_key()), (0x9A, ec_key())] {
        let mut card = FakeCard::new().with_key(slot, "ana@example.org", key.clone());
        let cert = certificate("ana@example.org", &key);
        let k = Key::of(slot, &cert).unwrap();
        assert!(select(&mut card).unwrap());
        verify(&mut card, "123456").unwrap();
        let data = b"signed attributes";
        let signature = sign_on(&mut card, &k, data).unwrap();
        let mut verifier =
            openssl::sign::Verifier::new(openssl::hash::MessageDigest::sha256(), &key).unwrap();
        verifier.update(data).unwrap();
        assert!(verifier.verify(&signature).unwrap(), "slot {slot:#x}");
    }
}

#[test]
fn mail_encrypted_to_the_card_decrypts_through_cms() {
    let content = b"Content-Type: text/plain\r\n\r\nFor the PIV card.\r\n";
    for (slot, key) in [(0x9D, rsa_key()), (0x9D, ec_key())] {
        let cert = certificate("ana@example.org", &key);
        let mut card = FakeCard::new().with_key(slot, "ana@example.org", key.clone());
        assert!(select(&mut card).unwrap());
        verify(&mut card, "123456").unwrap();
        let mut stack = openssl::stack::Stack::new().unwrap();
        stack.push(cert.clone()).unwrap();
        for cipher in [
            openssl::symm::Cipher::aes_256_cbc(),
            openssl::symm::Cipher::aes_256_gcm(),
        ] {
            let der = openssl::cms::CmsContentInfo::encrypt(
                &stack,
                content,
                cipher,
                openssl::cms::CMSOptions::BINARY,
            )
            .unwrap()
            .to_der()
            .unwrap();
            let ops = OnCard {
                card: RefCell::new(&mut card),
                key: Key::of(slot, &cert).unwrap(),
            };
            let opened = crate::manage::smime::token::decrypt(&der, &cert, &ops).unwrap();
            assert_eq!(opened, content);
        }
    }
}

#[test]
fn oaep_and_pkcs1_padding_come_off_and_bad_padding_is_refused() {
    let key = rsa_key();
    let rsa = key.rsa().unwrap();
    let secret = [7u8; 32];
    for hash in [Hash::Sha1, Hash::Sha256, Hash::Sha384, Hash::Sha512] {
        let mut e = openssl::encrypt::Encrypter::new(&key).unwrap();
        e.set_rsa_padding(openssl::rsa::Padding::PKCS1_OAEP)
            .unwrap();
        e.set_rsa_oaep_md(hash.digest()).unwrap();
        e.set_rsa_mgf1_md(hash.digest()).unwrap();
        let mut encrypted = vec![0; e.encrypt_len(&secret).unwrap()];
        let n = e.encrypt(&secret, &mut encrypted).unwrap();
        encrypted.truncate(n);
        let mut em = vec![0u8; rsa.size() as usize];
        rsa.private_decrypt(&encrypted, &mut em, openssl::rsa::Padding::NONE)
            .unwrap();
        assert_eq!(oaep_unpad(&em, hash).unwrap(), secret, "{hash:?}");
        let mut tampered = em.clone();
        tampered[40] ^= 1;
        assert!(oaep_unpad(&tampered, hash).is_err());
        // The wrong hash finds the wrong label.
        let other = if hash == Hash::Sha1 {
            Hash::Sha256
        } else {
            Hash::Sha1
        };
        assert!(oaep_unpad(&em, other).is_err());
    }
    let mut encrypted = vec![0u8; rsa.size() as usize];
    let n = rsa
        .public_encrypt(&secret, &mut encrypted, openssl::rsa::Padding::PKCS1)
        .unwrap();
    encrypted.truncate(n);
    let mut em = vec![0u8; rsa.size() as usize];
    rsa.private_decrypt(&encrypted, &mut em, openssl::rsa::Padding::NONE)
        .unwrap();
    assert_eq!(pkcs1_unpad(&em).unwrap(), secret);
    assert!(pkcs1_unpad(&[0, 2, 1, 0, 5]).is_err(), "too short");
    assert!(
        pkcs1_unpad(&[[0u8, 1].as_slice(), &[1; 20]].concat()).is_err(),
        "type 1"
    );
    let short_padding = [[0u8, 2, 1, 1, 1, 0].as_slice(), &[9; 20]].concat();
    assert!(
        pkcs1_unpad(&short_padding).is_err(),
        "fewer than 8 padding bytes"
    );
    assert!(oaep_unpad(&[0u8; 10], Hash::Sha256).is_err());
}

#[test]
fn signature_blocks_are_pkcs1_v1_5() {
    let digest = [0x11u8; 32];
    let block = pkcs1_signature_block(&digest, 256).unwrap();
    assert_eq!(block.len(), 256);
    assert_eq!(&block[..2], &[0, 1]);
    assert!(block[2..256 - 52].iter().all(|b| *b == 0xFF));
    assert_eq!(block[256 - 52], 0);
    assert!(block.ends_with(&digest));
    assert!(pkcs1_signature_block(&digest, 40).is_err());
}

#[test]
fn tlvs_from_the_card_are_bounds_checked() {
    assert_eq!(
        tlv(&[0x53, 0x02, 1, 2, 9]),
        Some((0x53, &[1u8, 2][..], &[9u8][..]))
    );
    // Multi-byte tags, and long lengths.
    let long = ber(&[0x5F, 0xC1, 0x05], &[0xAA; 300]);
    let (tag, value, rest) = tlv(&long).unwrap();
    assert_eq!((tag, value.len(), rest.len()), (0x5FC105, 300, 0));
    assert_eq!(ber(&[0x70], &[0; 200])[..3], [0x70, 0x81, 200]);
    // Truncated values, lengths and tags.
    assert_eq!(tlv(&[0x53, 0x05, 1, 2]), None);
    assert_eq!(tlv(&[0x53, 0x82, 0x01]), None);
    assert_eq!(tlv(&[0x5F]), None);
    assert_eq!(tlv(&[0x53]), None);
    // Lengths of a form PIV doesn't use, and tags longer than three bytes.
    assert_eq!(tlv(&[0x53, 0x83, 0, 0, 1, 0]), None);
    assert_eq!(tlv(&[0x53, 0x80]), None);
    assert_eq!(tlv(&[0x5F, 0x81, 0x81, 0x01, 0x00]), None);
    assert_eq!(
        find(&[0x53, 0x01, 7, 0x70, 0x01, 8], 0x70),
        Some(&[8u8][..])
    );
    assert_eq!(find(&[0x53, 0x09, 7], 0x70), None);
    assert!(certificate_in(&[0x70, 0x03, 1, 2, 3]).is_none());
}

#[test]
fn answers_are_limited_and_continuations_gathered() {
    /// A card that answers `61 FF` forever.
    struct Endless;
    impl Apdu for Endless {
        fn transmit(&mut self, _: &[u8]) -> Result<Vec<u8>> {
            let mut out = vec![0u8; 255];
            out.extend_from_slice(&[0x61, 0xFF]);
            Ok(out)
        }
    }
    assert!(command(&mut Endless, 0xCB, 0x3F, 0xFF, &[], true).is_err());
    /// A card that answers nothing at all.
    struct Mute;
    impl Apdu for Mute {
        fn transmit(&mut self, _: &[u8]) -> Result<Vec<u8>> {
            Ok(vec![0x90])
        }
    }
    assert!(command(&mut Mute, 0xA4, 0x04, 0x00, AID, true).is_err());
    // An object the card doesn't have.
    let mut card = FakeCard::new();
    card.selected = true;
    let answer = command(
        &mut card,
        0xCB,
        0x3F,
        0xFF,
        &ber(&[0x5C], &[0x5F, 0xC1, 0x02]),
        true,
    )
    .unwrap();
    assert_eq!(answer.sw, 0x6A82);
    // A 2048-bit RSA challenge (over 255 bytes) goes chained, and its
    // answer (over 256) comes back whole from its continuations.
    let mut card = FakeCard::new().with_key(0x9D, "ana@example.org", rsa_key());
    assert!(select(&mut card).unwrap());
    verify(&mut card, "123456").unwrap();
    let key = Key {
        slot: 0x9D,
        algorithm: 0x07,
        size: 256,
        rsa: true,
    };
    let raw = authenticate(&mut card, &key, 0x81, &[0x01; 256]).unwrap();
    assert_eq!(raw.len(), 256);
    assert!(card.chained.is_empty() && card.pending.is_empty());
}

#[test]
fn unsupported_keys_and_slots_are_refused() {
    let key = rsa_key();
    let cert = certificate("ana@example.org", &key);
    let identity = TokenIdentity {
        module: MODULE.into(),
        serial: "1".into(),
        label: "PIV".into(),
        key_id: "01".into(),
        chain: String::from_utf8(cert.to_pem().unwrap()).unwrap(),
    };
    assert!(key_of(&identity).is_err(), "01 isn't a PIV key slot");
    let retired = TokenIdentity {
        key_id: "95".into(),
        ..identity.clone()
    };
    assert_eq!(key_of(&retired).unwrap().slot, 0x95);
    assert_eq!(slots().count(), 24);
    assert_eq!(
        slots().find(|(s, _)| *s == 0x95).unwrap().1,
        [0x5F, 0xC1, 0x20]
    );
    let group = openssl::ec::EcGroup::from_curve_name(openssl::nid::Nid::SECP521R1).unwrap();
    let p521 = PKey::from_ec_key(openssl::ec::EcKey::generate(&group).unwrap()).unwrap();
    assert!(Key::of(0x9A, &certificate("ana@example.org", &p521)).is_err());
}

#[test]
fn cards_holding_only_added_identities_are_never_sent_the_pin() {
    let mut card = FakeCard::new()
        .with_key(0x9A, "ana@example.org", ec_key())
        .with_key(0x9D, "ana@example.org", rsa_key());
    let added: Known = card
        .keys
        .iter()
        .map(|(_, _, der)| crate::manage::smime::fingerprint(&X509::from_der(der).unwrap()))
        .collect();
    // Even with a wrong PIN, nothing is sent: everything is added already.
    assert!(matches!(
        identities_on(&mut card, "000000", &added).unwrap(),
        Card::Known
    ));
    assert_eq!(card.verifies, 0);
    // One of its certificates new: the card is asked, once.
    let one: Known = added.iter().take(1).cloned().collect();
    assert!(matches!(
        identities_on(&mut card, "123456", &one).unwrap(),
        Card::Found(f) if f.len() == 2
    ));
    assert_eq!(card.verifies, 1);
}
