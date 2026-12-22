//! Keeping correspondents' certificates from the signed mail they send:
//! the signer's, and the one they want mail encrypted to (RFC 8551 §2.5.3's
//! SMIMEEncryptionKeyPreference, or where the signer's key can't encrypt,
//! their other certificate the message carries), so you can write back to
//! them encrypted.
use super::{
    Certificates, Signature, Signer, SignerResult, Verdict, X509, address_key, constraints, der,
    emails, fingerprint, profile, profile::Purpose,
};
use anyhow::{Result, bail};
use openssl::x509::store::X509StoreRef;

/// RFC 8551 §2.5.3 SMIMEEncryptionKeyPreference (IMPLICIT tags): the
/// certificate named.
#[derive(Debug, PartialEq, Eq)]
enum Preference<'a> {
    IssuerAndSerial { issuer: &'a [u8], serial: &'a [u8] },
    KeyId(&'a [u8]),
}

/// The SMIMEEncryptionKeyPreference among a SignerInfo's signed
/// attributes, where it has one that can be read.
fn preference<'a>(signer_info: &der::Tlv<'a>) -> Option<Preference<'a>> {
    let mut fields = signer_info.children().ok()?;
    fields.read_tag(der::INTEGER).ok()?;
    fields.read().ok()?;
    fields.read_tag(der::SEQUENCE).ok()?;
    let mut attributes = fields.optional(der::CONTEXT_0).ok()??.children().ok()?;
    while !attributes.is_empty() {
        let mut attribute = attributes.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        if attribute.read_tag(der::OID).ok()?.value != super::oids::ENCRYPTION_KEY_PREFERENCE {
            continue;
        }
        let mut values = attribute.read_tag(der::SET).ok()?.children().ok()?;
        let choice = values.read().ok()?;
        return match choice.tag {
            // [0] IssuerAndSerialNumber
            0xa0 => {
                let mut fields = choice.children().ok()?;
                let issuer = fields.read_tag(der::SEQUENCE).ok()?.raw;
                let serial = fields.read_tag(der::INTEGER).ok()?.value;
                Some(Preference::IssuerAndSerial { issuer, serial })
            }
            // [1] RecipientKeyIdentifier: its subjectKeyIdentifier first.
            0xa1 => {
                let mut fields = choice.children().ok()?;
                Some(Preference::KeyId(
                    fields.read_tag(der::OCTET_STRING).ok()?.value,
                ))
            }
            // [2] SubjectKeyIdentifier
            0x82 => Some(Preference::KeyId(choice.value)),
            _ => None,
        };
    }
    None
}

fn names(preference: &Preference<'_>, cert: &X509) -> bool {
    match preference {
        Preference::IssuerAndSerial { issuer, serial } => cert
            .to_der()
            .is_ok_and(|d| der::issuer_and_serial(&d).ok() == Some((issuer, serial))),
        Preference::KeyId(id) => cert.subject_key_id().is_some_and(|k| k.as_slice() == *id),
    }
}

/// The certificate `signer` wants mail encrypted to, where it isn't its
/// own: the one its SMIMEEncryptionKeyPreference names among `message`
/// and `known`; without that attribute, or where the one named has a key
/// this OpenSSL can't encrypt to (ML-KEM's), and the signer's own can't
/// encrypt, one `message` carries for the same subject, from the same
/// issuer, that can (RFC 8551 §2.5.3 lets a receiver look for one), an
/// ML-KEM one first. It must be meant for encrypting mail, within its dates,
/// and name an address; for a `vouched` signer, its own chain must verify for
/// encrypting (RFC 8550 §4.2) without a key too short to trust.
fn encryption_choice(
    signer_info: &der::Tlv<'_>,
    signer: &X509,
    vouched: bool,
    message: &[X509],
    known: &[X509],
    store: &X509StoreRef,
) -> Option<X509> {
    let signer_der = signer.to_der().ok()?;
    let other = |c: &&X509| c.to_der().ok().is_some_and(|d| d != signer_der);
    let named = preference(signer_info)
        .and_then(|preferred| message.iter().chain(known).find(|c| names(&preferred, c)));
    let unusable = |c: &X509| profile::for_encrypting(c) && !profile::encrypts(c);
    let candidate = match named {
        Some(named) if !unusable(named) => Some(named).filter(other)?,
        None if preference(signer_info).is_some() => return None,
        _ if !profile::encrypts(signer) => {
            let same = |a: &openssl::x509::X509NameRef, b: &openssl::x509::X509NameRef| {
                a.to_der().ok().is_some_and(|a| b.to_der().ok() == Some(a))
            };
            let theirs = emails(signer);
            message
                .iter()
                .filter(other)
                .filter(|c| {
                    same(c.subject_name(), signer.subject_name())
                        && same(c.issuer_name(), signer.issuer_name())
                        && profile::encrypts(c)
                        && emails(c).iter().any(|e| theirs.contains(e))
                })
                .min_by_key(|c| profile::purpose(c) != Purpose::EncryptingPostQuantum)?
        }
        _ => return None,
    };
    let usable = profile::encrypts(candidate)
        && !emails(candidate).is_empty()
        && openssl::asn1::Asn1Time::days_from_now(0)
            .is_ok_and(|now| candidate.not_before() <= now && candidate.not_after() >= now);
    if !usable {
        return None;
    }
    if vouched {
        let chain =
            constraints::verified_chain(store, candidate, message, constraints::Purpose::Encrypt)?;
        if profile::weak_chain(candidate, &chain) {
            return None;
        }
    }
    Some(candidate.clone())
}

/// Notes, in `verdict.encryption`, the certificate each signer of `der` (a
/// SignedData, `signers` its signers' results in order) whose signature
/// matched wants mail encrypted to, where it isn't the signer's own.
pub(super) fn note_encryption(
    verdict: &mut Verdict,
    der: &[u8],
    signers: &[(Signer, Option<X509>)],
    store: &X509StoreRef,
    known: &[X509],
) {
    let Ok(signed) = der::SignedData::parse(der) else {
        return;
    };
    let message: Vec<X509> = signed
        .certificates()
        .unwrap_or_default()
        .into_iter()
        .take(super::MAX_CERTIFICATES)
        .filter_map(|c| X509::from_der(c).ok())
        .collect();
    for (signer_info, (signer, cert)) in signed.signer_infos.iter().zip(signers) {
        let vouched = match signer.result {
            SignerResult::Good => true,
            SignerResult::Untrusted => false,
            _ => continue,
        };
        let Some(cert) = cert else {
            continue;
        };
        if let Some(chosen) = encryption_choice(signer_info, cert, vouched, &message, known, store)
            && let (Ok(signer_der), Ok(chosen_der)) = (cert.to_der(), chosen.to_der())
            && !verdict.encryption.iter().any(|(s, _)| *s == signer_der)
        {
            verdict.encryption.push((signer_der, chosen_der));
        }
    }
}

/// Whether `signature` lets its signer's certificates be kept, and whether
/// a trusted authority vouches for them.
fn vouched(signature: &Signature) -> Option<bool> {
    match signature {
        Signature::Good(_) | Signature::OnBehalf { vouched: true, .. } => Some(true),
        Signature::Untrusted(_)
        | Signature::OtherSender(_)
        | Signature::OnBehalf { vouched: false, .. } => Some(false),
        Signature::Bad
        | Signature::None
        | Signature::Unverified
        | Signature::Revoked(_)
        | Signature::Weak(_) => None,
    }
}

/// Keeps the signer's certificate from a signed message, so you can write
/// back to them encrypted. Returns whether it was new.
///
/// Only a certificate for the address the message is from (`from`) is
/// kept: anyone can sign with a certificate naming someone else's address,
/// and mail encrypted to that person would then be readable only by them.
/// One no trusted authority vouches for is kept only while there is no
/// certificate yet for its addresses, so a stranger's can never replace
/// one already kept; one an authority vouches for replaces what was kept.
pub fn learn(
    certs: &mut Certificates,
    signer: &X509,
    verdict: &Signature,
    from: &str,
) -> Result<bool> {
    let Some(vouched) = vouched(verdict) else {
        return Ok(false);
    };
    if emails(signer).is_empty() {
        bail!(t!("manage-smime-the-signers-certificate-names-no-address"));
    }
    keep(certs, signer, vouched, from)
}

/// `learn`'s rules for one certificate. A certificate for signing only, one
/// for encrypting and an ML-KEM one are kept side by side: each replaces
/// only those for the same purpose (`profile::purpose`).
fn keep(certs: &mut Certificates, cert: &X509, vouched: bool, from: &str) -> Result<bool> {
    let addresses = emails(cert);
    let from = address_key(from);
    if from.is_empty() || !addresses.contains(&from) {
        return Ok(false);
    }
    let shares_address = |c: &X509| emails(c).iter().any(|e| addresses.contains(e));
    if vouched {
        let fp = fingerprint(cert);
        if certs.others().iter().any(|c| fingerprint(c) == fp) {
            return Ok(false);
        }
        // Vouched for: it takes the place of any kept for its addresses.
        certs.others.retain(|pem| {
            X509::from_pem(pem.as_bytes()).map_or(true, |c| {
                !(profile::purpose(&c) == profile::purpose(cert) && shares_address(&c))
            })
        });
        certs.others.push(String::from_utf8(cert.to_pem()?)?);
        return Ok(true);
    }
    // Unvouched, it speaks only for the address that sent it: one also
    // naming another address (victim@ beside attacker@) would have mail to
    // that other person encrypted to the sender.
    if addresses.iter().any(|a| *a != from) {
        return Ok(false);
    }
    // Any kept for encrypting holds back any other, of whatever kind: a
    // stranger's ML-KEM certificate for the address would be written to
    // before the one kept (`Certificates::cert_for`).
    let encrypts = profile::for_encrypting(cert);
    let known = certs
        .identities()
        .into_iter()
        .map(|(c, _, _)| c)
        .chain(certs.others())
        .any(|c| profile::for_encrypting(&c) == encrypts && shares_address(&c));
    if known {
        return Ok(false);
    }
    certs.add_other(cert)
}

/// Mail goes to an ML-KEM certificate kept for an address before any other,
/// so one its holder no longer uses has to go: where a vouched-for signer
/// wants mail encrypted to `chosen`, one of another kind, in a message
/// written after the ML-KEM one was made and after they last asked for it.
/// Not on an older message's word: opening one, or being sent one again,
/// would take mail back to a weaker key.
fn drop_given_up(
    certs: &mut Certificates,
    signer: &X509,
    chosen: &X509,
    verdict: &Verdict,
) -> bool {
    if profile::purpose(chosen) != Purpose::Encrypting {
        return false;
    }
    let signer = fingerprint(signer);
    let Some(written) = verdict
        .capabilities
        .iter()
        .find(|c| c.fingerprint == signer)
        .map(|c| c.signing_time)
        .filter(|t| *t <= chrono::Utc::now().timestamp() + super::capabilities::MAX_CLOCK_SKEW)
    else {
        return false;
    };
    let addresses = emails(chosen);
    let given_up: Vec<String> = certs
        .others()
        .iter()
        .filter(|c| {
            let fp = fingerprint(c);
            let asked_for = certs
                .capabilities
                .iter()
                .find(|k| k.fingerprint == fp)
                .map_or(0, |k| k.signing_time);
            profile::purpose(c) == Purpose::EncryptingPostQuantum
                && emails(c).iter().any(|e| addresses.contains(e))
                && written > asked_for.max(super::unix(c.not_before()))
        })
        .map(fingerprint)
        .collect();
    // Not `Certificates::remove`, which would take an identity of yours with
    // the same certificate, key and all, on reading your own mail.
    certs.others.retain(|pem| {
        X509::from_pem(pem.as_bytes()).map_or(true, |c| !given_up.contains(&fingerprint(&c)))
    });
    certs
        .capabilities
        .retain(|c| !given_up.contains(&c.fingerprint));
    certs.forget_unused_issuers();
    !given_up.is_empty()
}

/// Keeps what a signed message tells of its signer (`signer`, the
/// certificate `open` gave): their certificate (`learn`), the one they
/// want mail encrypted to, the issuer of the one mail to them now uses
/// (for revocation checks before writing, `Backend::smime_revocation`),
/// and what they can decrypt (RFC 8551 §2.7.1). `from` is the message's
/// From; one signed for it by its Sender (RFC 8550 §3) is kept for the
/// Sender. Whether anything changed.
pub fn learn_from_message(
    certs: &mut Certificates,
    signer: &X509,
    verdict: &Verdict,
    from: &str,
) -> bool {
    let address = match &verdict.signature {
        Signature::OnBehalf { who, .. } => who.as_str(),
        _ => from,
    };
    let mut changed = learn(certs, signer, &verdict.signature, address).unwrap_or(false);
    let chosen = signer.to_der().ok().and_then(|own| {
        verdict
            .encryption
            .iter()
            .find(|(s, _)| *s == own)
            .and_then(|(_, chosen)| X509::from_der(chosen).ok())
    });
    if let (Some(chosen), Some(vouched)) = (chosen, vouched(&verdict.signature)) {
        changed |= keep(certs, &chosen, vouched, address).unwrap_or(false);
        if vouched {
            changed |= drop_given_up(certs, signer, &chosen, verdict);
        }
    }
    if let Some(cert) = certs.encryption_certificate(address) {
        changed |= certs.learn_issuer(&cert, &verdict.carried);
    }
    super::learn_capabilities(certs, verdict) || changed
}
