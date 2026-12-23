//! LibrePGP's version 5 keys (draft-koch-librepgp), which GnuPG makes for
//! X448, Ed448 and Kyber and few other apps read. Mail to them opens and
//! their signatures are checked as any key's are; what differs is here.
//!
//! Mail is encrypted to such a key, or to a version 5 subkey of another key,
//! only where its owner has nothing every app reads: as other mail is, but
//! for the session key's packet. A version 5 key of yours doesn't sign, as
//! only GnuPG could check it, and none is published or sent by Autocrypt.
use super::{
    Keyring, encryption_subkey, fingerprint,
    usable::{encrypts, takes_mail},
};
use anyhow::{Result, ensure};
use pgp::composed::{SignedPublicKey, SignedPublicSubKey};
use pgp::crypto::{ecc_curve::ecc_curve_from_oid, public_key::PublicKeyAlgorithm};
use pgp::packet::{PacketHeader, Signature};
use pgp::types::{
    EcdhPublicParamsCurve, EcdsaPublicParams, EddsaLegacyPublicParams, KeyDetails, KeyVersion,
    PublicParams, Tag,
};
use std::borrow::Borrow;

/// What `key` is made with, if pgp can't use it.
fn unsupported(key: &impl KeyDetails) -> Option<String> {
    use pgp::ser::Serialize as _;
    let over = |name: &str, curve: &str| Some(format!("{name} ({curve})"));
    match key.public_params() {
        PublicParams::Kyber(kyber) if !kyber.is_supported() => {
            let params = kyber.to_bytes().ok()?;
            let (len, rest) = params.split_first()?;
            let curve = ecc_curve_from_oid(rest.get(..usize::from(*len))?)?;
            over("Kyber", curve.name())
        }
        PublicParams::ECDH(ecdh) => match &ecdh.curve_params {
            EcdhPublicParamsCurve::Brainpool512 { .. }
            | EcdhPublicParamsCurve::Unsupported { .. } => {
                over("ECDH", ecdh.curve_params.curve().name())
            }
            _ => None,
        },
        PublicParams::ECDSA(EcdsaPublicParams::Unsupported { curve, .. }) => {
            over("ECDSA", curve.name())
        }
        PublicParams::EdDSALegacy(EddsaLegacyPublicParams::Unsupported { curve, .. }) => {
            over("EdDSA", curve.name())
        }
        // Its keys sign, but pgp doesn't encrypt to them.
        PublicParams::Elgamal(_) => Some("Elgamal".to_owned()),
        PublicParams::Unknown { .. } => {
            Some(format!("OpenPGP algorithm {}", u8::from(key.algorithm())))
        }
        _ => None,
    }
}

/// Whether pgp encrypts to a key packet, as far as its algorithm goes: not
/// to Elgamal, nor over curves it doesn't have.
pub(super) fn algorithm_encrypts(key: &impl KeyDetails) -> bool {
    let algorithm = key.algorithm();
    (algorithm.can_encrypt() || algorithm == PublicKeyAlgorithm::Kyber)
        && unsupported(key).is_none()
}

/// Of a certificate's usable encryption subkeys, the one to encrypt to: a
/// version 5 one only without another (else as `pqc::preferred`).
pub(super) fn preferred<'a>(
    usable: impl Iterator<Item = &'a SignedPublicSubKey> + Clone,
) -> Option<&'a SignedPublicSubKey> {
    let is_v5 = |s: &&SignedPublicSubKey| s.key.version() == KeyVersion::V5;
    super::pqc::preferred(usable.clone().filter(|s| !is_v5(s)))
        .or_else(|| super::pqc::preferred(usable.filter(is_v5)))
}

/// What keeps mail from being encrypted to `key`: the algorithm of its
/// encryption subkey, where it has none that can be used.
pub(super) fn unsupported_encryption(key: &SignedPublicKey) -> Option<String> {
    let named = key.public_subkeys.iter().find_map(|s| {
        let meant = s
            .signatures
            .iter()
            .any(|b| b.key_flags().encrypt_comms() || b.key_flags().encrypt_storage());
        unsupported(&s.key).filter(|_| meant)
    })?;
    encrypts(key).is_none().then_some(named)
}

/// How far down the choice among a person's keys `key` is: 0 for one every
/// app reads, 1 where mail takes LibrePGP, 2 where it can't be encrypted.
pub(super) fn rank(key: &SignedPublicKey) -> u8 {
    if !takes_mail(key) {
        return 2;
    }
    let to_v5 = || encryption_subkey(key).is_some_and(|s| s.key.version() == KeyVersion::V5);
    u8::from(key.primary_key.version() == KeyVersion::V5 || to_v5())
}

/// Of a person's keys the first every app reads, else the best there is.
pub(super) fn best<K: Borrow<SignedPublicKey>>(keys: impl Iterator<Item = K>) -> Option<K> {
    let mut best: Option<(u8, K)> = None;
    for key in keys {
        let rank = rank(key.borrow());
        if rank == 0 {
            return Some(key);
        }
        if best.as_ref().is_none_or(|(other, _)| rank < *other) {
            best = Some((rank, key));
        }
    }
    best.map(|(_, key)| key)
}

/// `key` as other people's apps get it: without version 5 subkeys, which most
/// can't read and some would refuse the key for. `None` where nothing to
/// encrypt to is left, and for a version 5 key.
pub fn without_v5(mut key: SignedPublicKey) -> Option<SignedPublicKey> {
    if key.primary_key.version() == KeyVersion::V5 {
        return None;
    }
    let before = key.public_subkeys.len();
    key.public_subkeys
        .retain(|s| s.key.version() != KeyVersion::V5);
    (key.public_subkeys.len() == before || encrypts(&key).is_some()).then_some(key)
}

/// Fails for a version 5 key of yours, which Picacho doesn't sign with.
pub(super) fn ensure_signs(key: &impl KeyDetails) -> Result<()> {
    ensure!(
        key.version() != KeyVersion::V5,
        t!("manage-openpgp-v5-keys-dont-sign")
    );
    Ok(())
}

/// Fails for a version 5 key of yours, whose expiry and revocation take
/// signatures by it.
pub(super) fn ensure_changes(key: &impl KeyDetails) -> Result<()> {
    ensure!(
        key.version() != KeyVersion::V5,
        t!("manage-openpgp-v5-keys-arent-changed")
    );
    Ok(())
}

/// How many digits of a version 5 key's fingerprint `gpg --fingerprint`
/// shows, of 64 (`format_hexfingerprint` in GnuPG's `g10/keyid.c`).
const SHOWN_BY_GNUPG: usize = 50;

impl Keyring {
    /// The part of `fp`, a key's fingerprint, that `given` is compared with:
    /// all of it, but for a version 5 key what GnuPG shows, where `given` is
    /// as long.
    pub(super) fn compared<'f>(&self, fp: &'f str, given: &str) -> &'f str {
        let is_v5 =
            |k: &SignedPublicKey| k.primary_key.version() == KeyVersion::V5 && fingerprint(k) == fp;
        if given.len() == SHOWN_BY_GNUPG && self.each_public().any(|k| is_v5(&k)) {
            &fp[..SHOWN_BY_GNUPG]
        } else {
            fp
        }
    }
    /// Whether mail from your address `email` carries an Autocrypt header,
    /// which is what asks for encrypted replies.
    pub fn sends_autocrypt(&self, email: &str) -> bool {
        self.own_public_bytes(email).is_some()
    }
    /// Your public keys as key directories get them (see `without_v5`).
    pub fn publishable_keys(&self) -> Result<Vec<SignedPublicKey>> {
        let own = self.own_public_keys();
        let none = own.is_empty();
        let keys: Vec<_> = own.into_iter().filter_map(without_v5).collect();
        ensure!(
            none || !keys.is_empty(),
            t!("manage-openpgp-v5-keys-arent-published")
        );
        Ok(keys)
    }
}

/// Why a key's signatures can't be checked: its own algorithm, or a signing
/// subkey's, whose signature on the binding (RFC 9580 §5.2.1.9) can't be.
/// `None` where one of them is wrong.
pub(super) fn unsupported_reason(key: &SignedPublicKey) -> Option<String> {
    let primary = &key.primary_key;
    let algorithm = unsupported(primary).or_else(|| {
        let mut rest = key.clone();
        let mut named = None;
        rest.public_subkeys.retain(|sub| {
            let bound = |s: &Signature| s.verify_subkey_binding(primary, &sub.key).is_ok();
            let found = unsupported(&sub.key)
                .filter(|_| sub.signatures.iter().any(|s| s.key_flags().sign()))
                .filter(|_| sub.signatures.iter().all(bound));
            let keep = found.is_none();
            named = named.take().or(found);
            keep
        });
        named.filter(|_| rest.verify_bindings().is_ok())
    })?;
    Some(t!(
        "manage-openpgp-key-algorithm-unsupported",
        algorithm = algorithm
    ))
}

/// Why the first key in `armored` can't be read: its version, or its
/// algorithm. `None` where there's no key, or something else is wrong.
pub(super) fn unreadable_reason(armored: &str) -> Option<String> {
    use std::io::Read as _;
    let start = armored.find("-----BEGIN PGP ")?;
    let mut data = Vec::new();
    let mut armor = pgp::armor::Dearmor::new(&armored.as_bytes()[start..]);
    // What comes before a broken end is enough.
    let _ = armor.by_ref().take(1 << 20).read_to_end(&mut data);
    let mut rest = &data[..];
    while !rest.is_empty() {
        let header = PacketHeader::try_from_reader(&mut rest).ok()?;
        let len = usize::try_from(header.packet_length().maybe_len()?).ok()?;
        let (body, after) = rest.split_at_checked(len)?;
        if matches!(header.tag(), Tag::PublicKey | Tag::SecretKey) {
            // Version, creation time (four octets), algorithm.
            let (version, algorithm) = (*body.first()?, *body.get(5)?);
            if !(4..=6).contains(&version) {
                return Some(t!(
                    "manage-openpgp-key-version-unsupported",
                    version = version.to_string()
                ));
            }
            let known = !matches!(
                PublicKeyAlgorithm::from(algorithm),
                PublicKeyAlgorithm::Unknown(_)
            );
            return (!known).then(|| {
                t!(
                    "manage-openpgp-key-algorithm-unsupported",
                    algorithm = format!("OpenPGP algorithm {algorithm}")
                )
            });
        }
        rest = after;
    }
    None
}

#[cfg(test)]
#[path = "v5_choice_tests.rs"]
mod choice_tests;
#[cfg(test)]
#[path = "v5_tests.rs"]
mod tests;
