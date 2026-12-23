//! What a XAdES signature carries beside itself (ETSI EN 319 132-1 §5.3 to
//! §5.5): signature and archive timestamps, certificates, lists and OCSP
//! answers, and which of them each archive timestamp is of.
use super::c14n::{self, Kept, Method};
use super::xml::{self, DSIG};
use super::xmldsig::{self, INCLUSIVE, Signing, XADES};
use crate::manage::smime::budget::Budget;
use crate::manage::smime::document::{self, Timestamp};
use crate::manage::smime::evidence::{Answer, Evidence, Stamps};
use openssl::x509::X509;
use roxmltree::Node;

const XADES141: &str = "http://uri.etsi.org/01903/v1.4.1#";
/// The most archive timestamps read: what each is of is written out whole.
const MAX_ARCHIVE: usize = 8;
/// The most unsigned properties looked at.
const MAX_PROPERTIES: usize = 128;
/// The most an archive timestamp's data may come to.
const MAX_IMPRINT: usize = 64 << 20;
/// The most a SignatureValue may.
const MAX_VALUE: usize = 1 << 20;

/// An ArchiveTimeStamp: which of the unsigned properties it is of, by their
/// place, and its tokens.
struct Archive {
    of: Vec<usize>,
    tokens: Vec<Option<Timestamp>>,
}

/// The evidence in `signing`'s signature, which matches; `certificates` are
/// its KeyInfo's.
pub(super) fn evidence(
    signing: &Signing<'_, '_>,
    certificates: &[X509],
    budget: &Budget,
) -> Evidence {
    let mut out = Evidence::default();
    let properties: Vec<Node> = xmldsig::qualifying(signing.signature)
        .and_then(|q| xml::child(q, XADES, "UnsignedProperties"))
        .and_then(|u| xml::child(u, XADES, "UnsignedSignatureProperties"))
        .into_iter()
        .flat_map(|u| u.children().filter(Node::is_element))
        .take(MAX_PROPERTIES)
        .collect();
    let archives: Vec<Archive> = properties
        .iter()
        .enumerate()
        .filter(|(_, p)| p.has_tag_name((XADES141, "ArchiveTimeStamp")))
        .take(MAX_ARCHIVE)
        .map(|(at, stamp)| archive(signing, &properties, at, *stamp, budget))
        .collect();
    // The archive timestamps come first, so each one's bit is its place.
    let mut places = Vec::new();
    let mut next = 0;
    for archive in &archives {
        for token in &archive.tokens {
            places.push((next, archive, token.is_some()));
            next += 1;
        }
    }
    let over = |at: Option<usize>| -> Stamps {
        places
            .iter()
            .filter(|(_, archive, read)| *read && at.is_none_or(|at| archive.of.contains(&at)))
            .filter(|(bit, ..)| *bit < 64)
            .map(|(bit, ..)| 1 << bit)
            .sum()
    };
    let all = over(None);
    out.signature = all;
    let mut each = archives.iter();
    for (at, _) in properties
        .iter()
        .enumerate()
        .filter(|(_, p)| p.has_tag_name((XADES141, "ArchiveTimeStamp")))
        .take(MAX_ARCHIVE)
    {
        for token in each.next().into_iter().flat_map(|a| &a.tokens) {
            out.stamp(token.clone(), over(Some(at)));
        }
    }

    for certificate in certificates {
        out.certificate(certificate.clone(), all);
    }
    for (at, property) in properties.iter().enumerate() {
        let within = over(Some(at));
        let name = property.tag_name();
        match (name.namespace(), name.name()) {
            (Some(XADES), "SignatureTimeStamp") => {
                let of = method(*property)
                    .and_then(|m| c14n::bytes(signing.value, &m, MAX_VALUE, budget).ok());
                for token in tokens(*property) {
                    let read = token
                        .zip(of.as_deref())
                        .and_then(|(token, of)| document::timestamp(&token, of, budget));
                    out.signature |= out.stamp(read, within);
                }
            }
            // The one of older versions, whose imprint isn't computed here.
            (Some(XADES), "ArchiveTimeStamp") => {
                out.stamp(None, 0);
            }
            (Some(XADES), "CertificateValues" | "RevocationValues") => {
                values(*property, within, &mut out, budget);
            }
            (Some(XADES141), "TimeStampValidationData" | "AnyValidationData") => {
                for inner in property.children().filter(Node::is_element) {
                    values(inner, within, &mut out, budget);
                }
            }
            _ => {}
        }
    }
    out
}

/// A CertificateValues or RevocationValues (§5.4.2, §5.4.3).
fn values(node: Node<'_, '_>, within: Stamps, out: &mut Evidence, budget: &Budget) {
    for certificate in budget
        .each(xml::children(node, XADES, "EncapsulatedX509Certificate"))
        .filter_map(xml::base64)
    {
        out.encoded(&certificate, within, budget);
    }
    let inner = |set: &'static str, value: &'static str| {
        let each =
            xml::children(node, XADES, set).flat_map(move |s| xml::children(s, XADES, value));
        budget.each(each).filter_map(xml::base64)
    };
    for list in inner("CRLValues", "EncapsulatedCRLValue") {
        out.answer(Answer::list(&list, budget), within);
    }
    for answer in inner("OCSPValues", "EncapsulatedOCSPValue") {
        out.answer(Answer::ocsp(&answer, budget), within);
    }
}

/// How a timestamp's own data is canonicalized (§4.5).
fn method(stamp: Node<'_, '_>) -> Option<Method> {
    match xml::child(stamp, DSIG, "CanonicalizationMethod") {
        Some(node) => xmldsig::canonicalization(node),
        None => Method::of(INCLUSIVE, None),
    }
}

/// A timestamp container's RFC 3161 tokens, `None` for one unreadable.
fn tokens(stamp: Node<'_, '_>) -> Vec<Option<Vec<u8>>> {
    xml::children(stamp, XADES, "EncapsulatedTimeStamp")
        .take(4)
        .map(xml::base64)
        .collect()
}

fn archive(
    signing: &Signing<'_, '_>,
    properties: &[Node<'_, '_>],
    at: usize,
    stamp: Node<'_, '_>,
    budget: &Budget,
) -> Archive {
    // Each is looked for in the whole document.
    let includes: Vec<Node> = xml::children(stamp, XADES, "Include")
        .take(MAX_PROPERTIES + 1)
        .collect();
    // §5.5.2.3: those before it, or §5.5.2.4: those it names.
    let of: Option<Vec<usize>> = if includes.is_empty() {
        Some((0..at).collect())
    } else if includes.len() > MAX_PROPERTIES {
        None
    } else {
        includes
            .iter()
            .map(|include| {
                let id = include.attribute("URI")?.strip_prefix('#')?;
                let node = xmldsig::by_id(signing.doc, id, budget)?;
                properties.iter().position(|p| *p == node && p != &stamp)
            })
            .collect()
    };
    let known = of.is_some();
    let of = of.unwrap_or_default();
    let over = method(stamp).filter(|_| known).and_then(|mut m| {
        budget.read(signing.doc.input_text().len())?;
        m.comments &= includes.is_empty();
        imprint(signing, properties, &of, &m, budget)
    });
    let tokens = tokens(stamp)
        .into_iter()
        .map(|token| document::timestamp(&token?, over.as_deref()?, budget))
        .collect();
    // Gone before the next is written.
    budget.release(over.map_or(0, |o| 2 * o.len()));
    Archive { of, tokens }
}

/// What an archive timestamp is of (§5.5.2.3 steps 2 to 6).
fn imprint(
    signing: &Signing<'_, '_>,
    properties: &[Node<'_, '_>],
    of: &[usize],
    method: &Method,
    budget: &Budget,
) -> Option<Vec<u8>> {
    // Held to its size while it is written.
    let mut out = Kept::new(MAX_IMPRINT, budget);
    for reference in xml::children(signing.info, DSIG, "Reference") {
        signing.write(reference, method, &mut out, budget).ok()?;
    }
    let mut add = |node: Node<'_, '_>| -> Option<()> {
        c14n::write(node, method, &|_| false, &mut out, budget).ok()
    };
    add(signing.info)?;
    add(signing.value)?;
    for key in xml::children(signing.signature, DSIG, "KeyInfo") {
        add(key)?;
    }
    for at in of {
        add(*properties.get(*at)?)?;
    }
    for object in xml::children(signing.signature, DSIG, "Object") {
        if xml::children(object, XADES, "QualifyingProperties")
            .next()
            .is_none()
        {
            add(object)?;
        }
    }
    Some(out.bytes)
}
