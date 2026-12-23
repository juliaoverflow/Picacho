//! What a CMS signature carries beside itself (CAdES, ETSI EN 319 122-1
//! §5.3 to §5.5 and annex A): timestamps, certificates and revocation data,
//! and which of them its archive timestamps (archive-time-stamp-v3) are of.
use super::budget::Budget;
use super::der::{self, SignedData, Tlv};
use super::document::{self, Timestamp};
use super::evidence::{Answer, Evidence, Stamps};
use super::signatures::{self, Info};
use std::collections::HashSet;

/// 1.2.840.113549.1.9.16.2: id-aa, PKCS#9's attributes for S/MIME.
const AA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x09, 0x10, 0x02];
/// Under it: signature-time-stamp, certificate-values, revocation-values
/// and the archive-time-stamp of older versions, whose imprint isn't
/// computed here.
const SIGNATURE_STAMP: u8 = 14;
const CERTIFICATE_VALUES: u8 = 23;
const REVOCATION_VALUES: u8 = 24;
const OLD_ARCHIVE_STAMP: u8 = 48;
/// 0.4.0.1733.2.4: id-aa-ets-archiveTimestampV3.
const ARCHIVE_STAMP: &[u8] = &[0x04, 0x00, 0x8d, 0x45, 0x02, 0x04];
/// 0.4.0.19122.1.5: id-aa-ATSHashIndex-v3.
const HASH_INDEX: &[u8] = &[0x04, 0x00, 0x81, 0x95, 0x32, 0x01, 0x05];
/// 0.4.0.1733.2.5: id-aa-ATSHashIndex, as it was before (ETSI TS 101 733
/// V2.2.1 §6.4.2).
const OLD_HASH_INDEX: &[u8] = &[0x04, 0x00, 0x8d, 0x45, 0x02, 0x05];
/// 2.16.840.1.101.3.4.2.1: id-sha256, its algorithm where it names none.
const SHA256: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];
/// 1.2.840.113583.1.1.8: adbe-revocationInfoArchival (ISO 32000-1
/// §12.8.3.3.2).
const ADOBE_REVOCATION: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x2f, 0x01, 0x01, 0x08];
/// 1.3.6.1.5.5.7.16.2: id-ri-ocsp-response (RFC 5940), and
/// 1.3.6.1.5.5.7.48.1.1: id-pkix-ocsp-basic.
const OCSP_RESPONSE: &[u8] = &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x10, 0x02];
const OCSP_BASIC: &[u8] = &[0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x30, 0x01, 0x01];
/// The most unsigned attribute values and archive timestamps read.
const MAX_ATTRIBUTES: usize = 64;
const MAX_ARCHIVE: usize = 16;
/// The most hashes in one archive timestamp's index.
const MAX_INDEXED: usize = 4096;

/// One value of an unsigned attribute.
struct Attribute<'a> {
    /// Its type: the OID's content octets, and its whole encoding.
    kind: &'a [u8],
    kind_raw: &'a [u8],
    value: Tlv<'a>,
    /// The whole attribute, all its values.
    raw: &'a [u8],
}

impl Attribute<'_> {
    /// The octets a hash index has a hash of (§5.5.2).
    fn indexed(&self, old: bool) -> Vec<u8> {
        if old {
            self.raw.to_vec()
        } else {
            [self.kind_raw, self.value.raw].concat()
        }
    }
    fn is(&self, last: u8) -> bool {
        self.kind.strip_prefix(AA) == Some(&[last])
    }
}

fn unsigned<'a>(signer: &Tlv<'a>) -> Option<Vec<Attribute<'a>>> {
    let mut fields = signer.children().ok()?;
    while fields.peek_tag().is_some_and(|t| t != der::OCTET_STRING) {
        fields.read().ok()?;
    }
    fields.read_tag(der::OCTET_STRING).ok()?;
    let mut attributes = fields.optional(der::CONTEXT_1).ok()??.children().ok()?;
    let mut out = Vec::new();
    while !attributes.is_empty() {
        let whole = attributes.read_tag(der::SEQUENCE).ok()?;
        let mut attribute = whole.children().ok()?;
        let kind = attribute.read_tag(der::OID).ok()?;
        let mut values = attribute.read_tag(der::SET).ok()?.children().ok()?;
        while !values.is_empty() && out.len() < MAX_ATTRIBUTES {
            out.push(Attribute {
                kind: kind.value,
                kind_raw: kind.raw,
                value: values.read().ok()?,
                raw: whole.raw,
            });
        }
    }
    Some(out)
}

/// An ATSHashIndexV3 (§5.5.2), or the one before it: the hashes of what an archive timestamp is
/// of beside the signature and what is signed.
struct Index {
    old: bool,
    algorithm: Vec<u8>,
    certificates: Hashes,
    revocation: Hashes,
    attributes: Hashes,
}

type Hashes = HashSet<Vec<u8>>;

impl Index {
    fn read(value: &Tlv<'_>, old: bool) -> Option<Self> {
        let mut fields = value.children().ok()?;
        let first = value.children().ok()?.read().ok()?;
        let given = first.children().ok()?.read_tag(der::OID);
        let algorithm = match given {
            Ok(algorithm) => {
                fields.read().ok()?;
                algorithm.value
            }
            Err(_) if old => SHA256,
            Err(_) => return None,
        }
        .to_vec();
        let mut hashes = || -> Option<Hashes> {
            let mut each = fields.read_tag(der::SEQUENCE).ok()?.children().ok()?;
            let mut out = Hashes::new();
            while !each.is_empty() {
                out.insert(each.read_tag(der::OCTET_STRING).ok()?.value.to_vec());
                if out.len() > MAX_INDEXED {
                    return None;
                }
            }
            Some(out)
        };
        let (certificates, revocation, attributes) = (hashes()?, hashes()?, hashes()?);
        fields.finish().ok()?;
        Some(Self {
            old,
            algorithm,
            certificates,
            revocation,
            attributes,
        })
    }
    fn hash(&self, item: &[u8], budget: &Budget) -> Option<Vec<u8>> {
        budget.step()?;
        budget.read(item.len())?;
        signatures::digest(&self.algorithm, item)
    }
    fn has(&self, among: &Hashes, item: &[u8], budget: &Budget) -> bool {
        self.hash(item, budget)
            .is_some_and(|hash| among.contains(&hash))
    }
    fn has_attribute(&self, attribute: &Attribute<'_>, budget: &Budget) -> bool {
        self.has(&self.attributes, &attribute.indexed(self.old), budget)
    }
    /// §5.5.2: one naming what isn't there is invalid.
    fn whole(
        &self,
        certificates: &[Tlv<'_>],
        revocation: &[Tlv<'_>],
        attributes: &[Attribute<'_>],
        budget: &Budget,
    ) -> bool {
        let there = |items: &[Tlv<'_>]| -> Hashes {
            let hashes = items.iter().filter_map(|i| self.hash(i.raw, budget));
            hashes.collect()
        };
        let attributes: Hashes = attributes
            .iter()
            .filter_map(|a| self.hash(&a.indexed(self.old), budget))
            .collect();
        self.certificates.is_subset(&there(certificates))
            && self.revocation.is_subset(&there(revocation))
            && self.attributes.is_subset(&attributes)
    }
}

/// The archive timestamp in `token`, and its index (§5.5.3).
fn archive(
    token: &[u8],
    cms: &SignedData<'_>,
    signer: &Tlv<'_>,
    content: &[u8],
    budget: &Budget,
) -> Option<(Vec<u8>, Index)> {
    der::affordable(token, budget)?;
    let signed = SignedData::parse(token).ok()?;
    let [stamper] = signed.signer_infos.as_slice() else {
        return None;
    };
    let mut indexes = unsigned(stamper)?
        .into_iter()
        .filter(|a| a.kind == HASH_INDEX || a.kind == OLD_HASH_INDEX);
    let only = indexes.next().filter(|_| indexes.next().is_none())?;
    let value = only.value;
    let index = Index::read(&value, only.kind == OLD_HASH_INDEX)?;
    let mut over = cms.content_type_raw().ok()?.to_vec();
    over.extend(index.hash(content, budget)?);
    // version, sid, digestAlgorithm, signedAttrs, signatureAlgorithm and
    // signature: all but the unsigned attributes.
    let mut fields = signer.children().ok()?;
    while !fields.is_empty() {
        let field = fields.read().ok()?;
        over.extend_from_slice(field.raw);
        if field.tag == der::OCTET_STRING {
            break;
        }
    }
    over.extend_from_slice(value.raw);
    Some((over, index))
}

/// What a signature over `content`, which matches, carries with it.
pub(super) fn evidence(
    cms: &SignedData<'_>,
    signer: &Tlv<'_>,
    info: &Info<'_>,
    content: &[u8],
    budget: &Budget,
) -> Evidence {
    let mut out = Evidence::default();
    let (certificates, revocation) = cms.choices().unwrap_or_default();
    let attributes = unsigned(signer).unwrap_or_default();

    let mut archives: Vec<(usize, Option<(Timestamp, Index)>)> = Vec::new();
    for (i, attribute) in attributes.iter().enumerate() {
        if attribute.kind == ARCHIVE_STAMP && archives.len() < MAX_ARCHIVE {
            let read = archive(attribute.value.raw, cms, signer, content, budget)
                .filter(|(_, index)| index.whole(&certificates, &revocation, &attributes, budget))
                .and_then(|(over, index)| {
                    let read = document::timestamp(attribute.value.raw, &over, budget)?;
                    Some((read, index))
                });
            archives.push((i, read));
        }
    }
    // The archive timestamps come first, so each one's bit is its place.
    let over = |named: &dyn Fn(&Index) -> bool| -> Stamps {
        archives
            .iter()
            .enumerate()
            .filter(|(_, (_, read))| read.as_ref().is_some_and(|(_, index)| named(index)))
            .map(|(bit, _)| 1 << bit)
            .sum()
    };
    let over_attribute = |i: usize| over(&|index| index.has_attribute(&attributes[i], budget));
    let all = over(&|_| true);
    for (i, read) in &archives {
        out.stamp(read.as_ref().map(|(t, _)| t.clone()), over_attribute(*i));
    }
    out.signature = all;

    for certificate in &certificates {
        let within = over(&|index| index.has(&index.certificates, certificate.raw, budget));
        out.encoded(certificate.raw, within, budget);
    }
    for choice in &revocation {
        let within = over(&|index| index.has(&index.revocation, choice.raw, budget));
        out.answer(answer(choice, budget), within);
    }
    for (i, attribute) in attributes.iter().enumerate() {
        if attribute.is(SIGNATURE_STAMP) {
            let read = document::timestamp(attribute.value.raw, info.signature, budget);
            out.signature |= out.stamp(read, over_attribute(i));
        } else if attribute.is(OLD_ARCHIVE_STAMP) {
            out.stamp(None, 0);
        } else {
            values(attribute, over_attribute(i), &mut out, budget);
        }
    }
    let adobe = info
        .attributes
        .as_ref()
        .and_then(|a| signatures::value(a, ADOBE_REVOCATION).ok()?);
    if let Some(adobe) = adobe {
        revocation_values(&adobe, all, &mut out, budget);
    }
    out
}

/// The certificates and revocation data in a timestamp token.
pub(super) fn material(cms: &SignedData<'_>, signer: &Tlv<'_>, budget: &Budget) -> Evidence {
    let mut out = Evidence::default();
    let (certificates, revocation) = cms.choices().unwrap_or_default();
    for certificate in certificates {
        out.encoded(certificate.raw, 0, budget);
    }
    for choice in &revocation {
        out.answer(answer(choice, budget), 0);
    }
    for attribute in unsigned(signer).unwrap_or_default() {
        values(&attribute, 0, &mut out, budget);
    }
    out
}

/// A RevocationInfoChoice (RFC 5652 §10.2.1): a list, or an OCSP answer in
/// `other`.
fn answer(choice: &Tlv<'_>, budget: &Budget) -> Option<Answer> {
    if choice.tag == der::SEQUENCE {
        return Answer::list(choice.raw, budget);
    }
    let mut other = choice.children().ok()?;
    let kind = other.read_tag(der::OID).ok()?.value;
    let value = other.read().ok()?.raw;
    (kind == OCSP_RESPONSE || kind == OCSP_BASIC)
        .then(|| Answer::ocsp(value, budget))
        .flatten()
}

/// certificate-values and revocation-values (annex A.1).
fn values(attribute: &Attribute<'_>, within: Stamps, out: &mut Evidence, budget: &Budget) {
    if attribute.is(CERTIFICATE_VALUES) {
        for certificate in items(&attribute.value, budget) {
            out.encoded(certificate.raw, within, budget);
        }
    } else if attribute.is(REVOCATION_VALUES) {
        revocation_values(&attribute.value, within, out, budget);
    }
}

/// A RevocationValues or Adobe's RevocationInfoArchival: lists in `[0]`,
/// OCSP answers in `[1]`.
fn revocation_values(value: &Tlv<'_>, within: Stamps, out: &mut Evidence, budget: &Budget) {
    for field in items(value, budget) {
        let Ok(inner) = der::single(field.value) else {
            continue;
        };
        for item in items(&inner, budget) {
            match field.tag {
                der::CONTEXT_0 => out.answer(Answer::list(item.raw, budget), within),
                der::CONTEXT_1 => out.answer(Answer::ocsp(item.raw, budget), within),
                _ => {}
            }
        }
    }
    // otherRevVals: OCSPResponses by their OID.
    let other = items(value, budget).into_iter().find(|f| f.tag == 0xa2);
    if let Some(other) = other.and_then(|o| der::single(o.value).ok()) {
        let fields = items(&other, budget);
        if let [kind, answers] = fields.as_slice()
            && kind.value == OCSP_RESPONSE
        {
            for answer in items(answers, budget) {
                out.answer(Answer::ocsp(answer.raw, budget), within);
            }
        }
    }
}

/// The values in a constructed one, up to the first that can't be read.
fn items<'a>(value: &Tlv<'a>, budget: &Budget) -> Vec<Tlv<'a>> {
    let mut out = Vec::new();
    if let Ok(mut each) = value.children() {
        while !each.is_empty() && budget.step().is_some() {
            let Ok(item) = each.read() else { break };
            out.push(item);
        }
    }
    out
}
