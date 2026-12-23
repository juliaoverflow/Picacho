//! S/MIME's checks put to documents (`manage::esign`): a CMS signature over
//! a file (PAdES, ETSI EN 319 142-1 §4.1), a timestamp (RFC 3161), and a
//! certificate's chain at a given time. Each says one thing and leaves what
//! it adds up to to the caller: a signature that matches says nothing of
//! its certificate, nor a chain of revocation.
use super::der::{self, Reader, Tlv};
use super::{oids, profile, signatures};
use openssl::cms::{CMSOptions, CmsContentInfo};
use openssl::stack::Stack;
use openssl::x509::verify::{X509VerifyFlags, X509VerifyParam};
use openssl::x509::{X509, X509Ref, store::X509StoreBuilder};

/// 1.2.840.113549.1.9.16.1.4: id-ct-TSTInfo.
const TST_INFO: &[u8] = &[
    0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x01, 0x04,
];
/// 1.2.840.113549.1.9.16.2.14: id-aa-signatureTimeStampToken.
const TIMESTAMP_TOKEN: &[u8] = &[
    0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x02, 0x0e,
];
/// The most certificates and timestamps of one signature read.
const MAX_CERTIFICATES: usize = 64;
const MAX_TIMESTAMPS: usize = 4;

/// What a CMS signature over some bytes comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Matches,
    /// It is a signature of something else, or was changed itself.
    Differs,
    /// Its digest is MD5 or SHA-1, which another document can be made for.
    Weak,
    /// Made in a way that isn't read here.
    Unsupported,
    Damaged,
    /// It doesn't carry its signer's certificate.
    NoCertificate,
}

pub(crate) struct Signed {
    pub outcome: Outcome,
    /// Its signer's certificate, once the signature matches.
    pub certificate: Option<X509>,
    pub carried: Vec<X509>,
    /// The signing-time attribute: what the signer's computer said.
    pub claimed: Option<i64>,
    /// Timestamps (RFC 3161 tokens) of the signature, and what they are of.
    pub timestamps: Vec<(Vec<u8>, Vec<u8>)>,
}

/// Checks `contents`, a CMS SignedData with one signer (EN 319 142-1 §4.1),
/// as a detached signature of `signed`.
pub(crate) fn check(contents: &[u8], signed: &[u8]) -> Signed {
    let mut out = Signed {
        outcome: Outcome::Damaged,
        certificate: None,
        carried: Vec::new(),
        claimed: None,
        timestamps: Vec::new(),
    };
    out.outcome = read(contents, Some(signed), oids::DATA, &mut out).unwrap_or(Outcome::Damaged);
    out
}

/// The signature in `contents`, over `detached` or the content inside,
/// which is of the type `kind`. `None` where it can't be read.
fn read(
    contents: &[u8],
    detached: Option<&[u8]>,
    kind: &[u8],
    out: &mut Signed,
) -> Option<Outcome> {
    // BER made DER, and the zeros after it (a PDF's) dropped.
    let encoded = CmsContentInfo::from_der(contents).ok()?.to_der().ok()?;
    let cms = der::SignedData::parse(&encoded).ok()?;
    let [signer] = cms.signer_infos.as_slice() else {
        return None;
    };
    if cms.content_type().ok()? != kind || cms.content().ok()?.is_some() == detached.is_some() {
        return None;
    }
    out.carried = cms
        .certificates()
        .ok()?
        .into_iter()
        .take(MAX_CERTIFICATES)
        .filter_map(|c| X509::from_der(c).ok())
        .collect();
    let info = signatures::info(signer)?;
    if super::weak_digest(&cms) {
        return Some(Outcome::Weak);
    }
    if signatures::digest(info.digest.0, b"").is_none() || !known(info.signature_algorithm.0) {
        return Some(Outcome::Unsupported);
    }
    let candidates: Vec<_> = out.carried.iter().map(|c| (c, c.to_der().ok())).collect();
    let Some(certificate) = super::signer_certificate(signer, &candidates) else {
        return Some(Outcome::NoCertificate);
    };
    // RFC 5652 §11.1: what the signer says they signed is this kind of thing.
    if let Some(attributes) = &info.attributes {
        let named = signatures::value(attributes, oids::CONTENT_TYPE).ok()??;
        if (named.tag, named.value) != (der::OID, kind) {
            return None;
        }
    }
    let matches = signatures::matches(&cms, detached, &certificate)
        .unwrap_or_else(|| verified(&encoded, detached, &certificate));
    if !matches {
        return Some(Outcome::Differs);
    }
    out.claimed = info
        .attributes
        .as_ref()
        .and_then(|a| signatures::value(a, oids::SIGNING_TIME).ok()?)
        .and_then(|t| time(&t));
    out.timestamps = timestamps(signer)
        .unwrap_or_default()
        .into_iter()
        .map(|token| (token.to_vec(), info.signature.to_vec()))
        .collect();
    out.certificate = Some(certificate);
    Some(Outcome::Matches)
}

/// Whether a SignerInfo's signature algorithm is one OpenSSL is asked about:
/// for another its answer would be that the document was changed.
fn known(oid: &[u8]) -> bool {
    /// 1.2.840.113549.1.1: PKCS#1's, and 1.2.840.10045: ANSI X9.62's.
    const PKCS1: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01];
    const ECDSA: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d];
    match (oid.strip_prefix(PKCS1), oid.strip_prefix(ECDSA)) {
        // rsaEncryption, RSASSA-PSS, and RSA with SHA-2.
        (Some([1 | 10 | 11 | 12 | 13]), _) => true,
        // ecPublicKey, which some signers write, and ECDSA with SHA-2.
        (_, Some([2, 1] | [4, 3, 2..=4])) => true,
        // Ed25519 and ML-DSA, checked by `signatures::matches`.
        _ => {
            oid == [0x2b, 0x65, 0x70]
                || matches!(
                    oid,
                    [0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x03, 17..=19]
                )
        }
    }
}

/// Whether OpenSSL finds the one signature made by `certificate`'s key,
/// asked nothing about the certificate.
fn verified(encoded: &[u8], detached: Option<&[u8]>, certificate: &X509) -> bool {
    let attempt = || -> Result<(), openssl::error::ErrorStack> {
        let mut cms = CmsContentInfo::from_der(encoded)?;
        let mut only = Stack::new()?;
        only.push(certificate.clone())?;
        cms.verify(
            Some(&only),
            None,
            detached,
            None,
            CMSOptions::BINARY | CMSOptions::NOVERIFY,
        )
    };
    attempt().is_ok()
}

/// The unsigned attributes' timestamp tokens (RFC 3161 Appendix A).
fn timestamps<'a>(signer: &Tlv<'a>) -> Option<Vec<&'a [u8]>> {
    let mut fields = signer.children().ok()?;
    while fields.peek_tag().is_some_and(|t| t != der::OCTET_STRING) {
        fields.read().ok()?;
    }
    fields.read_tag(der::OCTET_STRING).ok()?;
    let mut attributes = fields.optional(der::CONTEXT_1).ok()??.children().ok()?;
    let mut out = Vec::new();
    while !attributes.is_empty() {
        let mut attribute = attributes.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        if attribute.read_tag(der::OID).ok()?.value != TIMESTAMP_TOKEN {
            continue;
        }
        let mut values = attribute.read_tag(der::SET).ok()?.children().ok()?;
        while !values.is_empty() && out.len() < MAX_TIMESTAMPS {
            out.push(values.read().ok()?.raw);
        }
    }
    Some(out)
}

/// A UTCTime or GeneralizedTime (RFC 5652 §11.3, RFC 3161 §2.4.2).
pub(super) fn time(value: &Tlv<'_>) -> Option<i64> {
    let text = std::str::from_utf8(value.value).ok()?.strip_suffix('Z')?;
    let (text, format) = match value.tag {
        // RFC 5280 §4.1.2.5.1: 50 and later are the 1900s.
        der::UTC_TIME => {
            let century = if text.get(..2)?.parse::<u8>().ok()? >= 50 {
                "19"
            } else {
                "20"
            };
            (format!("{century}{text}"), "%Y%m%d%H%M%S")
        }
        der::GENERALIZED_TIME => (
            text.split('.').next().unwrap_or_default().to_owned(),
            "%Y%m%d%H%M%S",
        ),
        _ => return None,
    };
    (text.len() == 14)
        .then(|| chrono::NaiveDateTime::parse_from_str(&text, format).ok())
        .flatten()
        .map(|t| t.and_utc().timestamp())
}

/// A timestamp whose signature matches and that is of the bytes asked about.
#[derive(Clone)]
pub(crate) struct Timestamp {
    pub at: i64,
    /// The authority's certificate, for making timestamps (RFC 3161 §2.3).
    /// Whether anyone vouches for it isn't said here.
    pub certificate: X509,
    pub carried: Vec<X509>,
}

/// Reads `token` as a timestamp of `over`; `None` where it isn't one.
pub(crate) fn timestamp(token: &[u8], over: &[u8]) -> Option<Timestamp> {
    let mut signed = Signed {
        outcome: Outcome::Damaged,
        certificate: None,
        carried: Vec::new(),
        claimed: None,
        timestamps: Vec::new(),
    };
    if read(token, None, TST_INFO, &mut signed)? != Outcome::Matches {
        return None;
    }
    let certificate = signed.certificate?;
    if !makes_timestamps(&certificate) {
        return None;
    }
    let encoded = CmsContentInfo::from_der(token).ok()?.to_der().ok()?;
    let cms = der::SignedData::parse(&encoded).ok()?;
    // §2.4.2: TSTInfo's version, policy, messageImprint, serial and genTime.
    let mut info = der::single(cms.content().ok()??).ok()?.children().ok()?;
    info.read_tag(der::INTEGER).ok()?;
    info.read_tag(der::OID).ok()?;
    let mut imprint = info.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    let mut algorithm = imprint.read_tag(der::SEQUENCE).ok()?.children().ok()?;
    let digest = signatures::digest(algorithm.read_tag(der::OID).ok()?.value, over)?;
    if imprint.read_tag(der::OCTET_STRING).ok()?.value != digest {
        return None;
    }
    info.read_tag(der::INTEGER).ok()?;
    let at = time(&info.read_tag(der::GENERALIZED_TIME).ok()?)?;
    valid_at(&certificate, at).then_some(Timestamp {
        at,
        certificate,
        carried: signed.carried,
    })
}

/// RFC 3161 §2.3: the key is for timestamps alone, and says so critically.
fn makes_timestamps(certificate: &X509Ref) -> bool {
    let Ok(der) = certificate.to_der() else {
        return false;
    };
    let Ok((_, parsed)) = x509_parser::parse_x509_certificate(&der) else {
        return false;
    };
    matches!(parsed.extended_key_usage(), Ok(Some(eku))
        if eku.critical
            && eku.value.time_stamping
            && !eku.value.any
            && !eku.value.email_protection
            && !eku.value.client_auth
            && !eku.value.server_auth
            && !eku.value.code_signing
            && !eku.value.ocsp_signing
            && eku.value.other.is_empty())
}

/// A certificate's time, as seconds since 1970.
pub(crate) fn unix(time: &openssl::asn1::Asn1TimeRef) -> Option<i64> {
    let since = openssl::asn1::Asn1Time::from_unix(0)
        .ok()?
        .diff(time)
        .ok()?;
    Some(i64::from(since.days) * 86_400 + i64::from(since.secs))
}

/// Whether `at` is within the certificate's dates.
pub(crate) fn valid_at(certificate: &X509Ref, at: i64) -> bool {
    unix(certificate.not_before()).is_some_and(|from| from <= at)
        && unix(certificate.not_after()).is_some_and(|to| at <= to)
}

/// Purposes (RFC 5280 §4.2.1.12) signing documents is one of: email,
/// documents (RFC 9336, and Microsoft's and Adobe's from before it).
const SIGNING: [&str; 4] = [
    "1.3.6.1.5.5.7.3.4",
    "1.3.6.1.5.5.7.3.36",
    "1.3.6.1.4.1.311.10.3.12",
    "1.2.840.113583.1.1.5",
];

/// Whether a certificate is for signing documents: where it says what its
/// key is for, digitalSignature or nonRepudiation (EN 319 412-2 §4.3.2),
/// and where it names purposes, one of `SIGNING` or any. Some signature
/// cards name client authentication alone, beside nonRepudiation, which
/// is for nothing but signing; a website's or a program's key isn't.
pub(crate) fn signs_documents(certificate: &X509Ref) -> bool {
    let Ok(der) = certificate.to_der() else {
        return false;
    };
    let Ok((_, parsed)) = x509_parser::parse_x509_certificate(&der) else {
        return false;
    };
    let (signs, commits) = match parsed.key_usage() {
        Ok(Some(usage)) => (
            usage.value.digital_signature() || usage.value.non_repudiation(),
            usage.value.non_repudiation(),
        ),
        Ok(None) => (true, false),
        Err(_) => return false,
    };
    let purpose = match parsed.extended_key_usage() {
        Ok(None) => true,
        Ok(Some(purposes)) => {
            let p = purposes.value;
            p.any
                || p.email_protection
                || p.other
                    .iter()
                    .any(|o| SIGNING.contains(&o.to_id_string().as_str()))
                || (commits && p.client_auth && !p.server_auth && !p.code_signing)
        }
        Err(_) => false,
    };
    signs && purpose
}

/// Whether lists the person added (`crls`) say it was revoked.
pub(crate) fn revoked_by(certificate: &X509, pool: &[X509], crls: &super::CrlCheck) -> bool {
    crls.cached_store()
        .is_ok_and(|store| super::revoked(certificate, pool, &store))
}

/// Whether its key, or one above it in `pool`, is too short to trust.
pub(crate) fn weak(certificate: &X509, pool: &[X509]) -> bool {
    profile::weak_chain(certificate, pool)
}

/// The certificate's chain at `at` to an authority this device trusts, or
/// the person added (Settings → Network → Certificates), itself first.
pub(crate) fn trusted_chain(certificate: &X509, carried: &[X509], at: i64) -> Option<Vec<X509>> {
    chain_in(
        super::trusted_builder().ok()?,
        false,
        certificate,
        carried,
        at,
    )
}

/// The certificate's chain at `at` to `authority`, taken as trusted whether
/// or not it is a root (ETSI TS 119 615 PRO-4.3.4-03), itself first; `None`
/// where it wasn't issued under it.
pub(crate) fn chain_under(
    authority: &X509,
    certificate: &X509,
    carried: &[X509],
    at: i64,
) -> Option<Vec<X509>> {
    let builder = || {
        let mut builder = X509StoreBuilder::new().ok()?;
        builder.add_cert(authority.clone()).ok()?;
        Some(builder)
    };
    builder()
        .and_then(|b| chain_in(b, true, certificate, carried, at))
        .filter(|chain| chain.len() > 1)
}

fn chain_in(
    mut builder: X509StoreBuilder,
    partial: bool,
    certificate: &X509,
    carried: &[X509],
    at: i64,
) -> Option<Vec<X509>> {
    let mut param = X509VerifyParam::new().ok()?;
    param.set_time(at as _);
    if partial {
        param.set_flags(X509VerifyFlags::PARTIAL_CHAIN).ok()?;
    }
    builder.set_param(&param).ok()?;
    let store = builder.build();
    let chain: Vec<X509> =
        super::constraints::verify_with(&store, certificate, carried, None, |context| {
            let ok = context.verify_cert()?;
            Ok(ok.then(|| {
                context
                    .chain()
                    .map(|s| s.iter().map(|c| c.to_owned()).collect())
                    .unwrap_or_default()
            }))
        })??;
    // RFC 9608 §3, for all but the authority trusted at its end.
    let below = &chain[..chain.len().saturating_sub(1)];
    (!below.iter().any(|c| super::no_rev_avail::invalid(c))).then_some(chain)
}

/// What a certificate says of itself in its QCStatements (ETSI EN 319
/// 412-5 §4.2). Only a claim: a trusted list says whether it is so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct QcStatements {
    /// QcCompliance: an EU qualified certificate.
    pub qualified: bool,
    /// QcSSCD: its key is in a qualified signature creation device.
    pub device: bool,
    /// QcType: for signatures, seals, websites.
    pub signatures: bool,
    pub seals: bool,
    pub websites: bool,
    /// QcCClegislation: qualified under another country's law, not the EU's.
    pub elsewhere: bool,
}

impl QcStatements {
    /// `None` where they can't be read.
    pub fn of(certificate: &X509Ref) -> Option<Self> {
        let der = certificate.to_der().ok()?;
        let (_, parsed) = x509_parser::parse_x509_certificate(&der).ok()?;
        let mut found = parsed
            .extensions()
            .iter()
            .filter(|e| e.oid.to_id_string() == "1.3.6.1.5.5.7.1.3");
        let Some(extension) = found.next() else {
            return Some(Self::default());
        };
        if found.next().is_some() {
            return None;
        }
        Self::read(extension.value).ok()
    }
    fn read(value: &[u8]) -> Result<Self, der::Error> {
        /// 0.4.0.1862.1: id-etsi-qcs.
        const QCS: &[u8] = &[0x04, 0x00, 0x8e, 0x46, 0x01];
        let mut out = Self::default();
        let mut statements = der::single(value)?.children()?;
        while !statements.is_empty() {
            let mut statement = statements.read_tag(der::SEQUENCE)?.children()?;
            match statement.read_tag(der::OID)?.value.strip_prefix(QCS) {
                Some([1]) => out.qualified = true,
                Some([4]) => out.device = true,
                Some([6]) => {
                    let mut kinds: Reader = statement.read_tag(der::SEQUENCE)?.children()?;
                    while !kinds.is_empty() {
                        match kinds.read_tag(der::OID)?.value.strip_prefix(QCS) {
                            Some([6, 1]) => out.signatures = true,
                            Some([6, 2]) => out.seals = true,
                            Some([6, 3]) => out.websites = true,
                            _ => {}
                        }
                    }
                }
                Some([7]) => out.elsewhere = true,
                _ => {}
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;
