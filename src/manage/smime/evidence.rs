//! What certificate revocation lists (RFC 5280) and OCSP answers (RFC 6960)
//! say of one certificate, and when they said it.
use super::der::{self, Tlv};
use super::revocation;
use openssl::hash::MessageDigest;
use openssl::x509::{X509, X509Ref};

/// Clock difference allowed for when something was said.
pub(crate) const SLACK: i64 = 5 * 60;
/// The most of a file's certificates tried as an OCSP answer's signer.
const MAX_RESPONDERS: usize = 64;

/// 1.3.6.1.5.5.7.48.1.1: id-pkix-ocsp-basic.
const OCSP_BASIC: &[u8] = &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x30, 0x01, 0x01];
/// 1.3.6.1.5.5.7.48.1.6: id-pkix-ocsp-archive-cutoff.
const ARCHIVE_CUTOFF: &[u8] = &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x30, 0x01, 0x06];

/// What an answer says of a certificate, once it is known to be from its
/// issuer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Word {
    /// When the certificate was revoked, where it was.
    pub revoked: Option<i64>,
}

const ENUMERATED: u8 = 0x0a;

fn unix(time: &openssl::asn1::Asn1TimeRef) -> Option<i64> {
    super::document::unix(time)
}

fn dates(cert: &X509Ref) -> Option<(i64, i64)> {
    Some((unix(cert.not_before())?, unix(cert.not_after())?))
}

/// MD5 and SHA-1 with RSA, ECDSA or DSA, by their OIDs' content octets: an
/// answer kept in a stranger's file isn't taken on one of these.
fn weak_signature(algorithm: &[u8]) -> bool {
    const PKCS1: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01];
    matches!(algorithm.strip_prefix(PKCS1), Some([2..=5]))
        || algorithm == [0x2a, 0x86, 0x48, 0xce, 0x3d, 4, 1]
        || algorithm == [0x2a, 0x86, 0x48, 0xce, 0x38, 4, 3]
        || algorithm == [0x2b, 0x0e, 0x03, 0x02, 0x1d]
}

/// The signatureAlgorithm of a certificate, a list or a BasicOCSPResponse:
/// each is a SEQUENCE of what is signed, the algorithm and the signature.
fn signed_with<'a>(signed: &Tlv<'a>) -> Option<&'a [u8]> {
    let mut fields = signed.children().ok()?;
    fields.read_tag(der::SEQUENCE).ok()?;
    let mut algorithm = fields.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    Some(algorithm.read_tag(der::OID).ok()?.value)
}

/// Whether what `list` leaves out says anything of `cert`: not where it is
/// from after `cert` ended and doesn't say it goes back that far.
pub(super) fn list_reaches(cert: &X509Ref, list: &openssl::x509::X509CrlRef) -> bool {
    let reaches = || {
        let ended = unix(cert.not_after())?;
        let after = unix(list.last_update())? > ended;
        Some(!after || keeps_expired(&list.to_der().ok()?)? <= ended)
    };
    reaches().unwrap_or(false)
}

/// The same for an OCSP answer that says `cert` is good.
pub(super) fn answer_reaches(cert: &X509Ref, issuer: &X509Ref, answer: &[u8]) -> bool {
    of_ocsp(&cert.to_owned(), &issuer.to_owned(), answer, &[])
        .is_some_and(|words| words.iter().any(|w| w.revoked.is_none()))
}

/// A list's expiredCertsOnCRL (2.5.29.60): it still names certificates
/// revoked that ended since then.
fn keeps_expired(list: &[u8]) -> Option<i64> {
    let (_, parsed) = x509_parser::parse_x509_crl(list).ok()?;
    let extension = parsed
        .extensions()
        .iter()
        .find(|e| e.oid.to_id_string() == "2.5.29.60")?;
    super::document::time(&der::single(extension.value).ok()?)
}

fn key_hash(certificate: &X509Ref, digest: MessageDigest) -> Option<Vec<u8>> {
    let encoded = certificate.to_der().ok()?;
    let bits = der::subject_key_bits(&encoded).ok()?;
    Some(openssl::hash::hash(digest, bits).ok()?.to_vec())
}

/// A SingleResponse's certID (RFC 6960 §4.1.1) names `cert`.
fn names(id: &Tlv<'_>, cert: &X509Ref, issuer: &X509Ref) -> Option<bool> {
    let mut id = id.children().ok()?;
    let mut algorithm = id.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    let digest = match algorithm.read_tag(der::OID).ok()?.value {
        // SHA-1, which only tells one issuer from another here.
        [0x2b, 0x0e, 0x03, 0x02, 0x1a] => MessageDigest::sha1(),
        [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 1] => MessageDigest::sha256(),
        [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 2] => MessageDigest::sha384(),
        [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 3] => MessageDigest::sha512(),
        _ => return None,
    };
    let name = id.read_tag(der::OCTET_STRING).ok()?.value;
    let key = id.read_tag(der::OCTET_STRING).ok()?.value;
    let serial = id.read_tag(der::INTEGER).ok()?.value;
    let encoded = cert.to_der().ok()?;
    let subject = issuer.subject_name().to_der().ok()?;
    Some(
        der::issuer_and_serial(&encoded).ok()?.1 == serial
            && *openssl::hash::hash(digest, &subject).ok()? == *name
            && key_hash(issuer, digest).as_deref() == Some(key),
    )
}

fn of_ocsp(cert: &X509, issuer: &X509, answer: &[u8], carried: &[X509]) -> Option<Vec<Word>> {
    let mut response = der::single(answer).ok()?.children().ok()?;
    if response.read_tag(ENUMERATED).ok()?.value != [0] {
        return None;
    }
    let mut bytes = response.read_tag(der::CONTEXT_0).ok()?.children().ok()?;
    let mut bytes = bytes.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    if bytes.read_tag(der::OID).ok()?.value != OCSP_BASIC {
        return None;
    }
    let basic = der::single(bytes.read_tag(der::OCTET_STRING).ok()?.value).ok()?;
    if weak_signature(signed_with(&basic)?) {
        return None;
    }
    // §4.2.1: ResponseData.
    let mut fields = basic.children().ok()?;
    let mut data = fields.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    data.optional(der::CONTEXT_0).ok()?;
    let responder = data.read().ok()?;
    let produced = super::document::time(&data.read_tag(der::GENERALIZED_TIME).ok()?)?;
    let mut singles = data.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    fields.read_tag(der::SEQUENCE).ok()?;
    fields.read_tag(der::BIT_STRING).ok()?;
    let mut signers = vec![issuer.clone()];
    if let Some(certificates) = fields.optional(der::CONTEXT_0).ok()? {
        let mut each = certificates.children().ok()?;
        let mut each = each.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        while !each.is_empty() && signers.len() < MAX_RESPONDERS {
            signers.extend(X509::from_der(each.read().ok()?.raw));
        }
    }
    signers.extend(carried.iter().take(MAX_RESPONDERS).cloned());
    let signer = signers.iter().find(|c| is_responder(&responder, c))?;
    dates(signer).filter(|(from, to)| (*from..=*to).contains(&produced))?;
    if !signed_for(answer, issuer, &signers, produced) {
        return None;
    }

    let ended = unix(cert.not_after())?;
    let mut out = Vec::new();
    while !singles.is_empty() {
        let mut single = singles.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        let id = single.read_tag(der::SEQUENCE).ok()?;
        let status = single.read().ok()?;
        let issued = super::document::time(&single.read_tag(der::GENERALIZED_TIME).ok()?)?;
        single.optional(der::CONTEXT_0).ok()?;
        let cutoff = single.optional(der::CONTEXT_1).ok()?.and_then(cutoff);
        if names(&id, cert, issuer) != Some(true) || issued > produced + SLACK {
            continue;
        }
        let revoked = match status.tag {
            // good, revoked and unknown (§4.2.1's CertStatus).
            0x80 => None,
            0xa1 => {
                let mut info = status.children().ok()?;
                Some(super::document::time(
                    &info.read_tag(der::GENERALIZED_TIME).ok()?,
                )?)
            }
            _ => continue,
        };
        // As for a list: §4.4.4's archive cutoff says how far back it goes.
        if revoked.is_none() && issued > ended && cutoff.is_none_or(|from| from > ended) {
            continue;
        }
        out.push(Word { revoked });
    }
    Some(out)
}

/// Whether a ResponderID (RFC 6960 §4.2.1) is this certificate's.
fn is_responder(id: &Tlv<'_>, certificate: &X509Ref) -> bool {
    let Ok(value) = der::single(id.value) else {
        return false;
    };
    match id.tag {
        0xa1 => certificate
            .subject_name()
            .to_der()
            .is_ok_and(|name| name == value.raw),
        0xa2 => key_hash(certificate, MessageDigest::sha1()).as_deref() == Some(value.value),
        _ => false,
    }
}

/// singleExtensions' archive cutoff.
fn cutoff(extensions: Tlv<'_>) -> Option<i64> {
    let mut each = der::single(extensions.value).ok()?.children().ok()?;
    while !each.is_empty() {
        let mut extension = each.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        if extension.read_tag(der::OID).ok()?.value != ARCHIVE_CUTOFF {
            continue;
        }
        extension.optional(0x01).ok()?;
        let value = extension.read_tag(der::OCTET_STRING).ok()?.value;
        return super::document::time(&der::single(value).ok()?);
    }
    None
}

/// RFC 6960 §4.2.2.2: signed by `issuer` or by one it delegated answering
/// to, their certificates judged when it was made.
fn signed_for(answer: &[u8], issuer: &X509, signers: &[X509], at: i64) -> bool {
    use openssl::ocsp::{OcspFlag, OcspResponse};
    let attempt = || -> Result<(), openssl::error::ErrorStack> {
        let store = revocation::issuer_store(issuer, Some(at))?;
        let mut certs = openssl::stack::Stack::new()?;
        for c in signers {
            certs.push(c.clone())?;
        }
        OcspResponse::from_der(answer)?
            .basic()?
            .verify(&certs, &store, OcspFlag::empty())
    };
    attempt().is_ok()
}
