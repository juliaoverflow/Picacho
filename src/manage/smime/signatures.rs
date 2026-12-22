//! Ed25519 (RFC 8419) and ML-DSA (RFC 9882) in SignedData: the algorithms
//! a SignerInfo names, and checking one. Both sign whole messages (their
//! pure modes) with no context.
//!
//! OpenSSL does the signatures; what they are over is put together here.
//! Its CMS_verify can't check Ed25519 in 3.0, needs to know the digest that
//! ML-DSA has it ignore, and lets algorithm identifiers these RFCs forbid
//! pass.
use super::keys::Algorithm;
use super::{constraints, der, oids, profile};
use anyhow::Result;
use openssl::hash::MessageDigest;
use openssl::pkey::{HasPrivate, HasPublic, PKeyRef};
use openssl::x509::X509;
use openssl::x509::store::X509StoreRef;

/// RFC 5754 §2.4: id-sha512.
pub(super) const SHA512: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03];
/// RFC 6211 §2: id-aa-CMSAlgorithmProtection, 1.2.840.113549.1.9.52.
pub(super) const ALGORITHM_PROTECTION: &[u8] =
    &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x34];

const NULL: &[u8] = &[der::NULL, 0];

/// The algorithms a signature by a certificate's key is made with.
pub(super) struct Scheme {
    pub digest: MessageDigest,
    /// DER AlgorithmIdentifiers.
    pub digest_algorithm: Vec<u8>,
    pub signature_algorithm: Vec<u8>,
    /// RFC 8551 §3.5.3.2.
    pub micalg: &'static str,
    /// The CMSAlgorithmProtection attribute's value, where it is sent.
    pub protection: Option<Vec<u8>>,
}

/// SHA-256 for RSA and ECDSA. SHA-512 for Ed25519 (RFC 8419 §3.1: MUST) and
/// ML-DSA, for which it is the one digest every implementation has and is
/// long enough for each parameter set (RFC 9882 §3.3).
pub(super) fn scheme(cert: &X509) -> Result<Scheme> {
    let algorithm = Algorithm::of(cert);
    if algorithm.signs_purely() {
        // Neither has parameters: they MUST be absent.
        let digest_algorithm = der::encode(der::SEQUENCE, &[&der::oid(SHA512)]);
        let signature_algorithm = der::encode(der::SEQUENCE, &[&der::oid(algorithm.oid())]);
        // RFC 9882 §4: against algorithm substitution. RFC 6211 §2: the
        // signatureAlgorithm is [1] IMPLICIT.
        let protection = algorithm.ml_dsa().then(|| {
            let signature = der::encode(der::CONTEXT_1, &[&der::oid(algorithm.oid())]);
            der::encode(der::SEQUENCE, &[&digest_algorithm, &signature])
        });
        return Ok(Scheme {
            digest: MessageDigest::sha512(),
            digest_algorithm,
            signature_algorithm,
            micalg: "sha-512",
            protection,
        });
    }
    // RFC 3370 §3.2: rsaEncryption with NULL; RFC 5758 §3.2:
    // ecdsa-with-SHA256 with its parameters absent.
    let signature_algorithm = if cert.public_key()?.rsa().is_ok() {
        der::encode(der::SEQUENCE, &[&der::oid(oids::RSA_ENCRYPTION), NULL])
    } else {
        der::encode(der::SEQUENCE, &[&der::oid(oids::ECDSA_SHA256)])
    };
    Ok(Scheme {
        digest: MessageDigest::sha256(),
        digest_algorithm: der::encode(der::SEQUENCE, &[&der::oid(oids::SHA256), NULL]),
        signature_algorithm,
        micalg: "sha-256",
        protection: None,
    })
}

/// An Ed25519 or ML-DSA signature over `data`. ML-DSA's is hedged (RFC 9882
/// §4) and its context empty (§3.2), OpenSSL's defaults.
pub(super) fn sign_pure<T: HasPrivate>(key: &PKeyRef<T>, data: &[u8]) -> Result<Vec<u8>> {
    Ok(openssl::sign::Signer::new_without_digest(key)?.sign_oneshot_to_vec(data)?)
}

pub(super) fn verify_pure<T: HasPublic>(key: &PKeyRef<T>, signature: &[u8], data: &[u8]) -> bool {
    openssl::sign::Verifier::new_without_digest(key)
        .and_then(|mut v| v.verify_oneshot(signature, data))
        .unwrap_or(false)
}

/// An AlgorithmIdentifier's OID and its parameters' encoding.
fn algorithm_identifier<'a>(mut fields: der::Reader<'a>) -> Option<(&'a [u8], Option<&'a [u8]>)> {
    let oid = fields.read_tag(der::OID).ok()?.value;
    let parameters = match fields.is_empty() {
        true => None,
        false => Some(fields.read().ok()?.raw),
    };
    fields.finish().ok()?;
    Some((oid, parameters))
}

/// A SignerInfo's fields (RFC 5652 §5.3) after its sid.
pub(super) struct Info<'a> {
    pub digest: (&'a [u8], Option<&'a [u8]>),
    pub attributes: Option<der::Tlv<'a>>,
    pub signature_algorithm: (&'a [u8], Option<&'a [u8]>),
    pub signature: &'a [u8],
}

pub(super) fn info<'a>(signer_info: &der::Tlv<'a>) -> Option<Info<'a>> {
    let mut fields = signer_info.children().ok()?;
    fields.read_tag(der::INTEGER).ok()?;
    fields.read().ok()?;
    let digest = fields.read_tag(der::SEQUENCE).ok()?;
    let attributes = fields.optional(der::CONTEXT_0).ok()?;
    let signature_algorithm = fields.read_tag(der::SEQUENCE).ok()?;
    Some(Info {
        digest: algorithm_identifier(digest.children().ok()?)?,
        attributes,
        signature_algorithm: algorithm_identifier(signature_algorithm.children().ok()?)?,
        signature: fields.read_tag(der::OCTET_STRING).ok()?.value,
    })
}

/// The one value of the attribute `kind` among signed `attributes`: `None`
/// where there is none, `Err` where the attribute or its value isn't alone
/// (RFC 5652 §11.1, §11.2 and RFC 6211 §2 each allow one of both).
pub(super) fn value<'a>(
    attributes: &der::Tlv<'a>,
    kind: &[u8],
) -> Result<Option<der::Tlv<'a>>, der::Error> {
    let mut each = attributes.children()?;
    let mut found = None;
    while !each.is_empty() {
        let mut attribute = each.read_tag(der::SEQUENCE)?.children()?;
        if attribute.read_tag(der::OID)?.value != kind {
            continue;
        }
        let mut values = attribute.read_tag(der::SET)?.children()?;
        if found.replace(values.read()?).is_some() {
            return Err(der::Error::Trailing);
        }
        values.finish()?;
    }
    Ok(found)
}

/// RFC 6211 §3.1: whether a CMSAlgorithmProtection names the algorithms the
/// SignerInfo does. A NULL parameter counts as an absent one (§3).
fn protects(protection: &der::Tlv<'_>, info: &Info<'_>) -> Option<bool> {
    let same = |a: (&[u8], Option<&[u8]>), b: (&[u8], Option<&[u8]>)| {
        a.0 == b.0 && a.1.filter(|p| *p != NULL) == b.1.filter(|p| *p != NULL)
    };
    let mut fields = protection.children().ok()?;
    let digest = fields.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    let signature = fields.read_tag(der::CONTEXT_1).ok()?.children().ok()?;
    Some(
        same(algorithm_identifier(digest)?, info.digest)
            && same(algorithm_identifier(signature)?, info.signature_algorithm),
    )
}

/// The digest of `content` by the algorithm with this OID, of those RFC 9882
/// Table 1 lists: 2.16.840.1.101.3.4.2 and a number. SHAKE128 gives 256 bits
/// and SHAKE256 512 (RFC 8702 §3.1). MD5, SHA-1 and the 224-bit ones aren't
/// among them.
pub(super) fn digest(oid: &[u8], content: &[u8]) -> Option<Vec<u8>> {
    let (number, family) = oid.split_last()?;
    if family != &SHA512[..8] {
        return None;
    }
    let xof = |digest: MessageDigest, len: usize| {
        let mut out = vec![0; len];
        openssl::hash::hash_xof(digest, content, &mut out).ok()?;
        Some(out)
    };
    let digest = match number {
        1 => MessageDigest::sha256(),
        2 => MessageDigest::sha384(),
        3 => MessageDigest::sha512(),
        8 => MessageDigest::sha3_256(),
        9 => MessageDigest::sha3_384(),
        10 => MessageDigest::sha3_512(),
        11 => return xof(MessageDigest::shake_128(), 32),
        12 => return xof(MessageDigest::shake_256(), 64),
        _ => return None,
    };
    Some(openssl::hash::hash(digest, content).ok()?.to_vec())
}

/// RFC 5652 §5.4 and §5.6: what a signature with these signed attributes is
/// over, where they are for `content`, of the type `content_type`.
fn signed_attributes(
    info: &Info<'_>,
    attributes: &der::Tlv<'_>,
    content_type: &[u8],
    content: &[u8],
) -> Option<Vec<u8>> {
    let kind = value(attributes, oids::CONTENT_TYPE).ok()??;
    let expected = value(attributes, oids::MESSAGE_DIGEST).ok()??;
    let protected = match value(attributes, ALGORITHM_PROTECTION).ok()? {
        Some(protection) => protects(&protection, info)?,
        None => true,
    };
    let holds = protected
        && (kind.tag, kind.value) == (der::OID, content_type)
        && expected.tag == der::OCTET_STRING
        && digest(info.digest.0, content)?.as_slice() == expected.value;
    // Signed as a SET OF, sent as [0] IMPLICIT.
    let mut signed = attributes.raw.to_vec();
    *signed.first_mut()? = der::SET;
    holds.then_some(signed)
}

/// Whether the signature of `signed`'s one signer, whose certificate is
/// `cert`, matches the content inside or `detached`, and is made as its RFC
/// says; `None` where the key isn't Ed25519 or ML-DSA, for OpenSSL to check.
///
/// - The signature algorithm is the key's, with no parameters (RFC 8419
///   §2.4, RFC 9882 §3.3).
/// - Ed25519's digest is SHA-512 (RFC 8419 §3.1, §3.2), its parameters
///   absent or, as RFC 5754 §2 has receivers accept, NULL.
/// - Without signed attributes the signature is over the content itself,
///   and ML-DSA's digestAlgorithm is ignored whatever it says (RFC 9882
///   §3.3).
///
/// ML-DSA with a digest shorter than its parameter set calls for is taken,
/// as RFC 9882 §3.3 allows: SHA-256 under ML-DSA-87 is as strong as SHA-256
/// is under RSA, and calling the message changed or forged would be wrong.
pub(super) fn matches(
    signed: &der::SignedData<'_>,
    detached: Option<&[u8]>,
    cert: &X509,
) -> Option<bool> {
    let algorithm = Algorithm::of(cert);
    if !algorithm.signs_purely() {
        return None;
    }
    let check = || -> Option<bool> {
        let [signer_info] = signed.signer_infos.as_slice() else {
            return None;
        };
        let info = info(signer_info)?;
        if info.signature_algorithm != (algorithm.oid(), None) {
            return None;
        }
        let sha512 = info.digest.0 == SHA512 && info.digest.1.is_none_or(|p| p == NULL);
        if algorithm == Algorithm::Ed25519 && !sha512 {
            return None;
        }
        let content = match detached {
            Some(content) => content,
            None => signed.content().ok()??,
        };
        let key = cert.public_key().ok()?;
        Some(match &info.attributes {
            Some(attributes) => {
                let kind = signed.content_type().ok()?;
                let over = signed_attributes(&info, attributes, kind, content)?;
                verify_pure(&key, info.signature, &over)
            }
            None => verify_pure(&key, info.signature, content),
        })
    };
    Some(check().unwrap_or(false))
}

/// A matching signature's result, by its certificate alone.
pub(super) fn trusted(
    cert: &X509,
    store: &X509StoreRef,
    untrusted: &[X509],
) -> super::SignerResult {
    use super::SignerResult;
    if !profile::signs_mail(cert) {
        SignerResult::Bad
    } else if constraints::verified_chain(store, cert, untrusted, constraints::Purpose::Sign)
        .is_some()
    {
        SignerResult::Good
    } else {
        SignerResult::Untrusted
    }
}
