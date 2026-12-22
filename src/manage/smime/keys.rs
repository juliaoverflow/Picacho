//! The algorithm a certificate's key is for, by its OID, and what follows
//! from it: whether it signs or takes message keys, and whether the
//! OpenSSL linked can do so. X25519 and ML-KEM keys can't sign; Ed25519
//! and ML-DSA ones can't be encrypted to.
//!
//! The OID, not OpenSSL's key type, as an OpenSSL without ML-KEM or ML-DSA
//! (before 3.5) can't read such a key at all.
use super::{der, x25519};
use openssl::cms::{CMSOptions, CmsContentInfo};
use openssl::pkey::PKey;
use openssl::stack::Stack;
use openssl::symm::Cipher;
use openssl::x509::X509Ref;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Algorithm {
    Rsa,
    RsaPss,
    Ec,
    X25519,
    X448,
    Ed25519,
    MlDsa44,
    MlDsa65,
    MlDsa87,
    MlKem512,
    MlKem768,
    MlKem1024,
    Other,
}
use Algorithm::*;

/// Every algorithm named, with its OID's content octets and its name (RFC
/// 8410 §8 and FIPS 203 and 204 as they write them).
const NAMED: [(Algorithm, &[u8], &str); 12] = [
    (Rsa, super::oids::RSA_ENCRYPTION, "RSA"),
    // RFC 4055 §1.2: id-RSASSA-PSS.
    (
        RsaPss,
        &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0a],
        "RSA-PSS",
    ),
    // RFC 5480 §2.1.1: id-ecPublicKey.
    (Ec, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01], "EC"),
    // RFC 8410 §3: 1.3.101.110 to 112.
    (X25519, &[0x2b, 0x65, 0x6e], "X25519"),
    (X448, &[0x2b, 0x65, 0x6f], "X448"),
    (Ed25519, &[0x2b, 0x65, 0x70], "Ed25519"),
    // RFC 9881 §2: 2.16.840.1.101.3.4.3.17 to 19.
    (MlDsa44, &nist(3, 17), "ML-DSA-44"),
    (MlDsa65, &nist(3, 18), "ML-DSA-65"),
    (MlDsa87, &nist(3, 19), "ML-DSA-87"),
    // RFC 9935 §3: 2.16.840.1.101.3.4.4.1 to 3.
    (MlKem512, &nist(4, 1), "ML-KEM-512"),
    (MlKem768, &nist(4, 2), "ML-KEM-768"),
    (MlKem1024, &nist(4, 3), "ML-KEM-1024"),
];

/// 2.16.840.1.101.3.4 (nistAlgorithms), `kind` and `number`.
const fn nist(kind: u8, number: u8) -> [u8; 9] {
    [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, kind, number]
}

impl Algorithm {
    pub fn of(cert: &X509Ref) -> Self {
        let Ok(encoded) = cert.to_der() else {
            return Other;
        };
        let Ok(oid) = der::subject_key_algorithm(&encoded) else {
            return Other;
        };
        NAMED
            .iter()
            .find(|(_, known, _)| *known == oid)
            .map_or(Other, |(algorithm, _, _)| *algorithm)
    }
    /// Its OID's content octets: the same for the key and, for Ed25519 and
    /// ML-DSA, its signatures (RFC 8419 §2.2, RFC 9882 §2).
    pub fn oid(self) -> &'static [u8] {
        NAMED
            .iter()
            .find(|(algorithm, _, _)| *algorithm == self)
            .map_or(&[], |(_, oid, _)| oid)
    }
    pub fn name(self) -> Option<&'static str> {
        NAMED
            .iter()
            .find(|(algorithm, _, _)| *algorithm == self)
            .map(|(_, _, name)| *name)
    }
    pub fn ml_kem(self) -> bool {
        matches!(self, MlKem512 | MlKem768 | MlKem1024)
    }
    pub fn ml_dsa(self) -> bool {
        matches!(self, MlDsa44 | MlDsa65 | MlDsa87)
    }
    pub fn post_quantum(self) -> bool {
        self.ml_kem() || self.ml_dsa()
    }
    /// X25519 and X448, whose key agreement `x25519` does.
    pub fn montgomery(self) -> bool {
        matches!(self, X25519 | X448)
    }
    /// Whether it signs whole messages with no digest of its own to choose
    /// (PureEdDSA, RFC 8419 §2; ML-DSA's pure mode, RFC 9882 §3.1).
    pub fn signs_purely(self) -> bool {
        self == Ed25519 || self.ml_dsa()
    }
    /// Whether such a key can sign at all.
    pub fn signs(self) -> bool {
        !self.montgomery() && !self.ml_kem()
    }
    /// Whether such a key can take a message key at all: by key transport
    /// (RSA), agreement (EC, X25519, X448) or encapsulation (ML-KEM).
    pub fn takes_message_keys(self) -> bool {
        matches!(self, Rsa | Ec) || self.montgomery() || self.ml_kem()
    }
    /// Whether a key of this kind on a PKCS#11 token or PIV card is used:
    /// `token` signs and decrypts with RSA and EC ones.
    pub fn on_tokens(self) -> bool {
        matches!(self, Rsa | Ec)
    }
    /// Whether the OpenSSL linked does what this key is for.
    pub fn supported(self) -> bool {
        static KEM: OnceLock<bool> = OnceLock::new();
        static DSA: OnceLock<bool> = OnceLock::new();
        if self.ml_kem() {
            *KEM.get_or_init(|| kem_recipients_work() == Some(true))
        } else if self.ml_dsa() {
            *DSA.get_or_init(|| ml_dsa_works() == Some(true))
        } else {
            true
        }
    }
}

/// RFC 9881 §6 and RFC 9935 §6: a PKCS#8 private key of only a seed (all
/// zeros), to try the algorithm with.
pub(super) fn seed_key(algorithm: Algorithm, seed: &[u8]) -> Option<PKey<openssl::pkey::Private>> {
    let pkcs8 = der::encode(
        der::SEQUENCE,
        &[
            &der::unsigned_integer(&[0]),
            &der::encode(der::SEQUENCE, &[&der::oid(algorithm.oid())]),
            &der::encode(der::OCTET_STRING, &[&der::encode(0x80, &[seed])]),
        ],
    );
    PKey::private_key_from_der(&pkcs8).ok()
}

/// Whether OpenSSL writes and reads KEMRecipientInfo (RFC 9629): asked by
/// doing it, as ML-KEM keys came to OpenSSL before CMS could use them.
fn kem_recipients_work() -> Option<bool> {
    let key = seed_key(MlKem512, &[0; 64])?;
    let signer = x25519::ephemeral_ec().ok()?;
    let cert = x25519::throwaway_certificate(&key, &signer).ok()?;
    let mut recipients = Stack::new().ok()?;
    recipients.push(cert.clone()).ok()?;
    let encrypted = CmsContentInfo::encrypt(
        &recipients,
        b"probe",
        Cipher::aes_256_cbc(),
        CMSOptions::BINARY,
    )
    .ok()?
    .to_der()
    .ok()?;
    let opened = CmsContentInfo::from_der(&encrypted)
        .ok()?
        .decrypt(&key, &cert)
        .ok()?;
    Some(opened == b"probe")
}

fn ml_dsa_works() -> Option<bool> {
    let key = seed_key(MlDsa44, &[0; 32])?;
    let signature = super::signatures::sign_pure(&key, b"probe").ok()?;
    Some(super::signatures::verify_pure(&key, &signature, b"probe"))
}

/// The key's algorithm as Settings names it, with its size where the
/// algorithm doesn't fix it: "RSA 3072", "EC P-256", "ML-KEM-768".
pub(super) fn description(cert: &X509Ref) -> String {
    let algorithm = Algorithm::of(cert);
    let Some(name) = algorithm.name() else {
        return String::new();
    };
    let detail = match algorithm {
        Rsa | RsaPss => cert.public_key().ok().map(|k| k.bits().to_string()),
        Ec => cert
            .public_key()
            .and_then(|k| k.ec_key())
            .ok()
            .and_then(|k| k.group().curve_name())
            .and_then(|curve| {
                use openssl::nid::Nid;
                Some(match curve {
                    Nid::X9_62_PRIME256V1 => "P-256".to_owned(),
                    Nid::SECP384R1 => "P-384".to_owned(),
                    Nid::SECP521R1 => "P-521".to_owned(),
                    other => other.short_name().ok()?.to_owned(),
                })
            }),
        _ => None,
    };
    detail.map_or_else(|| name.to_owned(), |detail| format!("{name} {detail}"))
}
