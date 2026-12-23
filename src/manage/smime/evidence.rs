//! Revocation data signed files carry with them: certificate revocation
//! lists (RFC 5280) and OCSP answers (RFC 6960), read for what they say of
//! one certificate and when they said it. What is made of it, and whether
//! it is known to be from before a key could be misused, is
//! `manage::esign::proof`'s to say.
use super::budget::Budget;
use super::der::{self, Tlv};
use super::revocation::{self, RevocationFetcher, Scope};
use openssl::hash::MessageDigest;
use openssl::x509::{CrlStatus, X509, X509Crl, X509Ref};
use std::cell::RefCell;
use std::sync::Arc;

/// Clock difference allowed for when something was said.
pub(crate) const SLACK: i64 = 5 * 60;
/// How long an OCSP answer counts, whatever it says, as for one just asked
/// for (`revocation::ocsp_status`).
const OCSP_MAX_AGE: i64 = 7 * 86_400;
/// The most of a file's certificates tried as an OCSP answer's signer, and
/// certificates one answer is about.
const MAX_RESPONDERS: usize = 64;
const MAX_SINGLES: usize = 64;

/// 1.3.6.1.5.5.7.48.1.1: id-pkix-ocsp-basic.
const OCSP_BASIC: &[u8] = &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x30, 0x01, 0x01];
/// 1.3.6.1.5.5.7.48.1.6: id-pkix-ocsp-archive-cutoff.
const ARCHIVE_CUTOFF: &[u8] = &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x30, 0x01, 0x06];

/// A list or an answer as it came, not checked.
#[derive(Clone)]
pub(crate) enum Answer {
    /// With its size.
    List(Arc<X509Crl>, usize),
    /// An OCSPResponse's DER.
    Ocsp(Arc<[u8]>),
}

/// Where an answer is from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    /// Its issuer's address, just asked, or asked before and kept.
    Issuer,
    /// A stranger's file or mail: one signed with SHA-1 could be made by
    /// anyone with the means.
    File,
}

/// What an answer says of a certificate, once it is known to be from its
/// issuer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Word {
    /// When it was so (thisUpdate).
    pub issued: i64,
    /// When it no longer counts as current (EN 319 102-1 §5.2.5).
    pub until: i64,
    /// When the certificate was revoked, where it was.
    pub revoked: Option<i64>,
    /// When the certificate of who said it ends: after it, only an answer
    /// known to be older counts.
    pub signer_ends: i64,
}

impl Answer {
    pub fn list(der: &[u8], budget: &Budget) -> Option<Self> {
        budget.parse(der.len())?;
        Some(Self::List(
            Arc::new(X509Crl::from_der(der).ok()?),
            der.len(),
        ))
    }
    pub fn of(list: X509Crl) -> Self {
        let size = list.to_der().map_or(0, |d| d.len());
        Self::List(Arc::new(list), size)
    }
    /// An OCSPResponse, or the BasicOCSPResponse in one, as older files
    /// keep them.
    pub fn ocsp(bytes: &[u8], budget: &Budget) -> Option<Self> {
        budget.parse(bytes.len())?;
        let response = der::single(bytes).ok()?;
        let whole = response.children().ok()?.peek_tag() == Some(ENUMERATED);
        if whole {
            return Some(Self::Ocsp(bytes.into()));
        }
        let basic = der::encode(der::OCTET_STRING, &[bytes]);
        let kind = der::oid(OCSP_BASIC);
        let inner = der::encode(der::SEQUENCE, &[&kind, &basic]);
        let successful = der::encode(ENUMERATED, &[&[0]]);
        let explicit = der::encode(der::CONTEXT_0, &[&inner]);
        Some(Self::Ocsp(
            der::encode(der::SEQUENCE, &[&successful, &explicit]).into(),
        ))
    }
    /// Whether it says it is by `issuer`; an OCSP answer may be by anyone.
    pub fn may_be_by(&self, issuer: &X509Ref) -> bool {
        match self {
            Self::List(list, _) => {
                list.issuer_name().to_der().ok() == issuer.subject_name().to_der().ok()
            }
            Self::Ocsp(_) => true,
        }
    }
    /// How many bytes it is.
    pub fn size(&self) -> usize {
        match self {
            Self::List(_, size) => *size,
            Self::Ocsp(answer) => answer.len(),
        }
    }
    /// What it says of `cert`, `issuer`'s; nothing where it isn't signed
    /// by who may, isn't about `cert`, or can't be told to be. `carried`
    /// may have the certificate of who signed it.
    pub fn words(&self, cert: &X509, issuer: &X509, carried: &[X509], from: Origin) -> Vec<Word> {
        match self {
            Self::List(list, _) => of_list(cert, issuer, list, from).into_iter().collect(),
            Self::Ocsp(answer) => of_ocsp(cert, issuer, answer, carried, from).unwrap_or_default(),
        }
    }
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

fn of_list(cert: &X509, issuer: &X509, list: &X509Crl, from: Origin) -> Option<Word> {
    let der = list.to_der().ok()?;
    if (from == Origin::File && weak_signature(signed_with(&der::single(&der).ok()?)?))
        || !revocation::issued_by(list, issuer)
    {
        return None;
    }
    let complete = match revocation::scope(cert, list, "") {
        Scope::Complete => true,
        Scope::Partial => false,
        Scope::Unrelated(_) => return None,
    };
    let issued = unix(list.last_update())?;
    let (from, to) = dates(issuer)?;
    // EN 319 102-1 §5.2.6.4 (4): made while its signer's certificate was
    // valid.
    if !(from..=to).contains(&issued) {
        return None;
    }
    let revoked = match list.get_by_cert(cert) {
        CrlStatus::Revoked(entry) => Some(unix(entry.revocation_date())?),
        _ if !complete => return None,
        _ => None,
    };
    // §5.6.2.2.4, note 3: a list from after the certificate ended may have
    // dropped it, unless it says it keeps those (X.509 §9.5.2.8).
    if revoked.is_none() && !list_reaches(cert, list) {
        return None;
    }
    Some(Word {
        issued,
        until: list.next_update().and_then(unix).unwrap_or(issued),
        revoked,
        signer_ends: to,
    })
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
    of_ocsp(
        &cert.to_owned(),
        &issuer.to_owned(),
        answer,
        &[],
        Origin::Issuer,
    )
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

fn of_ocsp(
    cert: &X509,
    issuer: &X509,
    answer: &[u8],
    carried: &[X509],
    from: Origin,
) -> Option<Vec<Word>> {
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
    if from == Origin::File && weak_signature(signed_with(&basic)?) {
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
    let (_, signer_ends) = dates(signer).filter(|(from, to)| (*from..=*to).contains(&produced))?;
    if !signed_for(answer, issuer, &signers, produced) {
        return None;
    }

    let ended = unix(cert.not_after())?;
    let mut out = Vec::new();
    for _ in 0..MAX_SINGLES {
        if singles.is_empty() {
            break;
        }
        let mut single = singles.read_tag(der::SEQUENCE).ok()?.children().ok()?;
        let id = single.read_tag(der::SEQUENCE).ok()?;
        let status = single.read().ok()?;
        let issued = super::document::time(&single.read_tag(der::GENERALIZED_TIME).ok()?)?;
        let next = match single.optional(der::CONTEXT_0).ok()? {
            Some(next) => Some(super::document::time(&der::single(next.value).ok()?)?),
            None => None,
        };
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
        let longest = issued + OCSP_MAX_AGE;
        out.push(Word {
            issued,
            until: next.map_or(longest, |n| n.min(longest)),
            revoked,
            signer_ends,
        });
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

/// Asks through `inner`, and keeps the lists and answers that came: a
/// status says whether a certificate was revoked, they also say when.
pub(crate) struct Recorder<'a> {
    inner: &'a dyn RevocationFetcher,
    heard: RefCell<Vec<Answer>>,
}

impl<'a> Recorder<'a> {
    pub fn new(inner: &'a dyn RevocationFetcher) -> Self {
        Self {
            inner,
            heard: RefCell::default(),
        }
    }
    pub fn heard(self) -> Vec<Answer> {
        self.heard.into_inner()
    }
}

impl RevocationFetcher for Recorder<'_> {
    fn get(&self, url: &str) -> anyhow::Result<Vec<u8>> {
        let bytes = self.inner.get(url)?;
        let list = X509Crl::from_der(&bytes).or_else(|_| X509Crl::from_pem(&bytes));
        self.heard.borrow_mut().extend(list.ok().map(Answer::of));
        Ok(bytes)
    }
    fn post_ocsp(&self, url: &str, der: &[u8]) -> anyhow::Result<Vec<u8>> {
        let bytes = self.inner.post_ocsp(url, der)?;
        self.heard
            .borrow_mut()
            .extend(Answer::ocsp(&bytes, &Budget::new()));
        Ok(bytes)
    }
}

/// The timestamps over something, by their place in `Evidence::stamps`: a
/// bit for each.
pub(crate) type Stamps = u64;
/// The most timestamps of one signature read, `Stamps`' bits.
pub(crate) const MAX_STAMPS: usize = 64;
/// The most lists and answers, and certificates, one signature's file may
/// carry.
const MAX_ANSWERS: usize = 256;
const MAX_CERTIFICATES: usize = 128;

/// What a signature carries to be checked with later: timestamps, and the
/// certificates, lists and answers they show were there.
#[derive(Clone, Default)]
pub(crate) struct Evidence {
    pub stamps: Vec<Stamp>,
    /// Those over the signature itself.
    pub signature: Stamps,
    pub certificates: Vec<(X509, Stamps)>,
    pub answers: Vec<(Answer, Stamps)>,
}

/// A timestamp in a file.
#[derive(Clone)]
pub(crate) struct Stamp {
    /// `None` where it can't be read or isn't of what it is kept with.
    pub read: Option<super::document::Timestamp>,
    /// The timestamps over this one.
    pub within: Stamps,
}

impl Evidence {
    /// Adds a timestamp, with what it carries, and gives its bit; none past
    /// `MAX_STAMPS`.
    pub fn stamp(&mut self, read: Option<super::document::Timestamp>, within: Stamps) -> Stamps {
        if self.stamps.len() >= MAX_STAMPS {
            return 0;
        }
        // Only what matches shows anything.
        let bit = match &read {
            Some(read) => {
                for certificate in &read.carried {
                    self.certificate(certificate.clone(), within);
                }
                for answer in &read.answers {
                    self.answer(Some(answer.clone()), within);
                }
                1 << self.stamps.len()
            }
            None => 0,
        };
        self.stamps.push(Stamp { read, within });
        bit
    }
    pub fn certificate(&mut self, certificate: X509, within: Stamps) {
        if self.certificates.len() < MAX_CERTIFICATES {
            self.certificates.push((certificate, within));
        }
    }
    /// `certificate`, from its DER.
    pub fn encoded(&mut self, der: &[u8], within: Stamps, budget: &Budget) {
        if self.certificates.len() < MAX_CERTIFICATES
            && budget.parse(der.len()).is_some()
            && let Ok(certificate) = X509::from_der(der)
        {
            self.certificates.push((certificate, within));
        }
    }
    pub fn answer(&mut self, answer: Option<Answer>, within: Stamps) {
        if self.answers.len() < MAX_ANSWERS {
            self.answers.extend(answer.map(|a| (a, within)));
        }
    }
    /// Adds what `inner` has, all of it under `within` too.
    pub fn absorb(&mut self, inner: Self, within: Stamps) {
        let by = self.stamps.len();
        let moved = |stamps: Stamps| stamps.checked_shl(by as u32).unwrap_or(0) | within;
        // What each carries is among `inner`'s already.
        for stamp in inner.stamps.into_iter().take(MAX_STAMPS - by) {
            self.stamps.push(Stamp {
                read: stamp.read,
                within: moved(stamp.within),
            });
        }
        self.signature |= moved(inner.signature);
        for (certificate, stamps) in inner.certificates {
            self.certificate(certificate, moved(stamps));
        }
        for (answer, stamps) in inner.answers {
            self.answer(Some(answer), moved(stamps));
        }
    }
    /// All of the certificates, those in the timestamps too.
    pub fn pool(&self) -> Vec<X509> {
        self.certificates.iter().map(|(c, _)| c.clone()).collect()
    }
}
