//! RFC 8550 §4.3 and §4.4: what a certificate's key may be used for in
//! mail, and keys too short to trust.
use super::keys::Algorithm;
use openssl::pkey::Id;
use openssl::x509::{X509, X509Ref};

/// The parsed certificate's key usage and extended key usage, where it
/// says: `None` for one it doesn't list, `Err` where unreadable or listed
/// twice. A certificate RFC 9608 §3 makes invalid has none.
type Usage = (Result<Option<KeyUsage>, ()>, Result<Option<bool>, ()>);

#[derive(Clone, Copy)]
struct KeyUsage {
    signs: bool,
    key_encipherment: bool,
    key_agreement: bool,
}

fn usage(cert: &X509Ref) -> Option<Usage> {
    let der = cert.to_der().ok()?;
    let (_, parsed) = x509_parser::parse_x509_certificate(&der).ok()?;
    if super::no_rev_avail::contradicts_itself(&parsed) {
        return None;
    }
    // From the certificate's own extensions (DER): OpenSSL's printed text
    // put the subject's fields first, where a name written to look like
    // those lines was taken for them.
    let key_usage = match parsed.key_usage() {
        Ok(Some(u)) => Ok(Some(KeyUsage {
            signs: u.value.digital_signature() || u.value.non_repudiation(),
            key_encipherment: u.value.key_encipherment(),
            key_agreement: u.value.key_agreement(),
        })),
        Ok(None) => Ok(None),
        Err(_) => Err(()),
    };
    // §4.4.4: emailProtection, or any purpose.
    let mail = match parsed.extended_key_usage() {
        Ok(Some(eku)) => Ok(Some(eku.value.email_protection || eku.value.any)),
        Ok(None) => Ok(None),
        Err(_) => Err(()),
    };
    Some((key_usage, mail))
}

fn within_dates(cert: &X509Ref) -> bool {
    openssl::asn1::Asn1Time::days_from_now(0)
        .is_ok_and(|now| cert.not_before() <= now && cert.not_after() >= now)
}

/// Whether `cert` may sign mail now: within its dates, and, where it lists
/// what its key is for, for signing (§4.4.2: digitalSignature or
/// nonRepudiation; none listed counts as both) and for email (§4.4.4).
pub(super) fn signs_mail(cert: &X509Ref) -> bool {
    within_dates(cert) && signs(cert)
}

/// `signs_mail`, whatever the date. An X25519 or ML-KEM key can't sign,
/// whatever its certificate says or leaves out.
pub(super) fn signs(cert: &X509Ref) -> bool {
    if !Algorithm::of(cert).signs() {
        return false;
    }
    let Some((key_usage, mail)) = usage(cert) else {
        return false;
    };
    let signs = match key_usage {
        Ok(Some(u)) => u.signs,
        Ok(None) => true,
        Err(()) => false,
    };
    signs && !matches!(mail, Ok(Some(false)) | Err(()))
}

/// Whether mail can be encrypted to `cert` here: it is for that
/// (`for_encrypting`), and the OpenSSL linked knows its algorithm.
pub(super) fn encrypts(cert: &X509Ref) -> bool {
    for_encrypting(cert) && Algorithm::of(cert).supported() && cert.public_key().is_ok()
}

/// What a certificate is kept for: one replaces another of the same
/// addresses only where both are for the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    Signing,
    Encrypting,
    /// Encrypting to an ML-KEM key.
    EncryptingPostQuantum,
}

pub(super) fn purpose(cert: &X509Ref) -> Purpose {
    if !for_encrypting(cert) {
        Purpose::Signing
    } else if Algorithm::of(cert).post_quantum() {
        Purpose::EncryptingPostQuantum
    } else {
        Purpose::Encrypting
    }
}

/// Whether `cert` is for encrypting mail to (§4.4.2, §4.4.4: the purposes
/// are those both extensions allow): where it lists key usage, an RSA or
/// ML-KEM key for keyEncipherment (RFC 9629 §3) and an elliptic-curve one
/// for keyAgreement (RFC 5753's ECDH, RFC 8410 §5), and where it lists
/// extended key usage, email. A key only for signing (RSA-PSS, Ed25519,
/// ML-DSA) can't take a message key at all.
pub(super) fn for_encrypting(cert: &X509Ref) -> bool {
    let algorithm = Algorithm::of(cert);
    if !algorithm.takes_message_keys() {
        return false;
    }
    let Some((key_usage, mail)) = usage(cert) else {
        return false;
    };
    let allowed = match key_usage {
        Ok(Some(u)) if algorithm == Algorithm::Rsa || algorithm.ml_kem() => u.key_encipherment,
        Ok(Some(u)) => u.key_agreement,
        Ok(None) => true,
        Err(()) => false,
    };
    allowed && !matches!(mail, Ok(Some(false)) | Err(()))
}

/// The shortest RSA or DSA key §4.3 trusts: shorter ones SHOULD NOT be
/// accepted, and §6 says the user MUST be warned where they are.
const MIN_RSA_BITS: u32 = 2048;

/// Whether `cert`'s key is an RSA or DSA key shorter than 2048 bits. The
/// others' sizes are fixed by their curve or parameter set, Ed25519's 256
/// bits included, and none is too short.
fn weak_key(cert: &X509Ref) -> bool {
    cert.public_key()
        .is_ok_and(|k| matches!(k.id(), Id::RSA | Id::DSA) && k.bits() < MIN_RSA_BITS)
}

/// How far up a chain `weak_chain` looks.
const MAX_DEPTH: usize = 8;

/// RFC 8550 §6: whether `cert`'s key, or that of an authority above it
/// (found in `pool` by its key having signed the one below), is an RSA or
/// DSA key under 2048 bits: what it signed can have been forged.
pub(super) fn weak_chain(cert: &X509, pool: &[X509]) -> bool {
    let mut current = cert.clone();
    for _ in 0..MAX_DEPTH {
        if weak_key(&current) {
            return true;
        }
        let issuer = super::revocation::issuer_in(&current, pool);
        match issuer {
            Some(issuer) => current = issuer.clone(),
            None => return false,
        }
    }
    false
}
