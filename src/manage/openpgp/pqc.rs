//! Post-quantum OpenPGP (RFC 9980): keys whose signatures combine ML-DSA
//! with EdDSA and whose encryption combines ML-KEM with ECDH, so mail stays
//! confidential and signatures hold even against a quantum computer as
//! long as either half does.
//!
//! Picacho makes ML-DSA-65+Ed25519 and ML-KEM-768+X25519 keys, the pair
//! every conforming app must read (§2), as v6 keys (§5.3.2: ML-DSA is v6
//! only). It reads and encrypts to the larger ML-DSA-87+Ed448 and
//! ML-KEM-1024+X448 and the SLH-DSA signatures too. A certificate with a
//! post-quantum encryption subkey beside an older one is encrypted to the
//! post-quantum one: its owner's app reads both, and only that one keeps
//! the message safe from a quantum computer (§3.1).
use anyhow::{Context, Result};
use pgp::composed::{SignedPublicKey, SignedPublicSubKey};
use pgp::crypto::{aead::AeadAlgorithm, sym::SymmetricKeyAlgorithm};
use pgp::types::KeyDetails as _;

/// A version 6 post-quantum key for `uid`: an ML-DSA-65+Ed25519 certifying
/// primary key, an ML-DSA-65+Ed25519 signing subkey and an
/// ML-KEM-768+X25519 encryption subkey. As §7.1 asks, its preferences name
/// AES-256 first for SEIPD v1 and AES-256 with OCB first for SEIPD v2, with
/// the AES-128 fallbacks after.
pub(super) fn key_params(uid: String) -> Result<pgp::composed::SecretKeyParams> {
    use pgp::composed::{EncryptionCaps, KeyType, SecretKeyParamsBuilder, SubkeyParamsBuilder};
    use pgp::types::KeyVersion::V6;
    let failed = || t!("manage-openpgp-the-key-couldnt-be-made");
    let mut sign = SubkeyParamsBuilder::default();
    sign.version(V6)
        .key_type(KeyType::MlDsa65Ed25519)
        .can_sign(true)
        .can_encrypt(EncryptionCaps::None);
    let mut encrypt = SubkeyParamsBuilder::default();
    encrypt
        .version(V6)
        .key_type(KeyType::MlKem768X25519)
        .can_sign(false)
        .can_encrypt(EncryptionCaps::All);
    let mut params = SecretKeyParamsBuilder::default();
    params
        .version(V6)
        .key_type(KeyType::MlDsa65Ed25519)
        .can_certify(true)
        .can_sign(false)
        .can_encrypt(EncryptionCaps::None)
        .primary_user_id(uid)
        .preferred_symmetric_algorithms(
            vec![SymmetricKeyAlgorithm::AES256, SymmetricKeyAlgorithm::AES128].into(),
        )
        .preferred_aead_algorithms(
            vec![
                (SymmetricKeyAlgorithm::AES256, AeadAlgorithm::Ocb),
                (SymmetricKeyAlgorithm::AES128, AeadAlgorithm::Ocb),
            ]
            .into(),
        )
        .feature_seipd_v1(true)
        .feature_seipd_v2(true)
        .subkeys(vec![
            sign.build().with_context(failed)?,
            encrypt.build().with_context(failed)?,
        ]);
    params.build().with_context(failed)
}

/// Whether a certificate holds post-quantum key material (§1.3's PQ(/T)
/// keys): its primary key or any subkey. Bindings aren't checked here; it
/// only widens what the certificate is taken to read (see `reads_aes256`).
pub(super) fn has_pq_key(key: &SignedPublicKey) -> bool {
    key.primary_key.algorithm().is_pqc()
        || key
            .public_subkeys
            .iter()
            .any(|s| s.key.algorithm().is_pqc())
}

/// Whether a certificate's encryption is post-quantum: the subkey mail to
/// it is encrypted to (`super::encryption_subkey`) is ML-KEM.
pub fn encrypts_post_quantum(key: &SignedPublicKey) -> bool {
    super::encryption_subkey(key).is_some_and(|s| s.key.algorithm().is_pqc())
}

/// Of a certificate's usable encryption subkeys, the one to encrypt to: the
/// first post-quantum one, else the first.
pub(super) fn preferred<'a>(
    usable: impl Iterator<Item = &'a SignedPublicSubKey>,
) -> Option<&'a SignedPublicSubKey> {
    let mut first = None;
    for s in usable {
        if s.key.algorithm().is_pqc() {
            return Some(s);
        }
        first.get_or_insert(s);
    }
    first
}

/// §7.1: a certificate with a post-quantum key reads AES-256 (and AES-256
/// with OCB), listed or not, as every implementation of RFC 9980 must.
pub(super) fn reads_aes256(key: &SignedPublicKey) -> bool {
    has_pq_key(key)
}

#[cfg(test)]
#[path = "pqc_tests.rs"]
mod tests;
