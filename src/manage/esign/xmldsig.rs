//! Signatures in XML files: XML Signature (XMLDSig) and, on top of it,
//! XAdES (ETSI EN 319 132-1), enveloped in the document they sign or
//! enveloping it.
//!
//! What a signature covers is worked out from the elements its digests were
//! taken of, never from where the signature stands: moving a signed element
//! elsewhere and putting another in its place (signature wrapping) leaves a
//! signature that matches but covers part of the file, and is said so.
//! An id two elements share names neither.
use super::c14n::{self, Method};
use super::xml::{self, DSIG};
use super::{Coverage, Integrity, Unchecked};
use openssl::hash::{Hasher, MessageDigest};
use openssl::pkey::{Id, PKey, Public};
use openssl::x509::X509;
use roxmltree::{Document, Node, NodeId};

const XADES: &str = "http://uri.etsi.org/01903/v1.3.2#";
const FILTER2: &str = "http://www.w3.org/2002/06/xmldsig-filter2";
const EXCLUSIVE: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const INCLUSIVE: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";

/// The most signatures of one file checked, each over all of it perhaps;
/// and the most references, transforms and certificates one may have.
pub(super) const MAX_SIGNATURES: usize = 16;
const MAX_REFERENCES: usize = 32;
const MAX_TRANSFORMS: usize = 8;
const MAX_CERTIFICATES: usize = 32;
/// The longest SignedInfo: it is written out before anything shows that
/// someone signed it.
const MAX_SIGNED_INFO: usize = 512 << 10;
/// The most done for a file's signatures together: what their references go
/// over, and what is written of it (`c14n::write`).
const MAX_WORK: usize = 512 << 20;

pub(super) struct XmlSignature {
    pub integrity: Integrity,
    pub coverage: Coverage,
    pub certificate: Option<X509>,
    pub carried: Vec<X509>,
    /// XAdES' SigningTime, where it is signed: what the signer said.
    pub claimed: Option<i64>,
    /// Its signature timestamps (RFC 3161 tokens), each with what it is of.
    pub timestamps: Vec<(Vec<u8>, Vec<u8>)>,
}

/// Whether `text` may hold a signature, before it is parsed.
pub(super) fn may_be_signed(text: &str) -> bool {
    text.contains(DSIG) && text.contains("SignatureValue")
}

/// The signatures of `doc` in its order, `MAX_SIGNATURES` at most. Those
/// inside another (countersignatures) say nothing of the document.
pub(super) fn signatures(doc: &Document<'_>) -> Vec<XmlSignature> {
    signatures_within(doc, &mut { MAX_WORK })
}

/// `signatures`, with no more done for them than is left of `work`.
pub(super) fn signatures_within(doc: &Document<'_>, work: &mut usize) -> Vec<XmlSignature> {
    doc.descendants()
        .filter(|n| n.has_tag_name((DSIG, "Signature")))
        .filter(|n| !within_signature(*n))
        .take(MAX_SIGNATURES)
        .map(|n| check(doc, n, work))
        .collect()
}

fn within_signature(node: Node<'_, '_>) -> bool {
    node.ancestors()
        .skip(1)
        .any(|a| a.has_tag_name((DSIG, "Signature")))
}

fn check(doc: &Document<'_>, signature: Node<'_, '_>, work: &mut usize) -> XmlSignature {
    let carried = certificates(signature);
    let mut out = XmlSignature {
        integrity: Integrity::Unchecked(Unchecked::Damaged),
        coverage: Coverage::Unknown,
        certificate: None,
        carried,
        claimed: None,
        timestamps: Vec::new(),
    };
    out.integrity = match verify(doc, signature, work, &mut out) {
        Ok(()) => Integrity::Intact,
        Err(why) => why,
    };
    out
}

const DAMAGED: Integrity = Integrity::Unchecked(Unchecked::Damaged);
const UNSUPPORTED: Integrity = Integrity::Unchecked(Unchecked::Unsupported);

fn verify(
    doc: &Document<'_>,
    signature: Node<'_, '_>,
    work: &mut usize,
    out: &mut XmlSignature,
) -> Result<(), Integrity> {
    let info = xml::child(signature, DSIG, "SignedInfo").ok_or(DAMAGED)?;
    let value = xml::child(signature, DSIG, "SignatureValue").ok_or(DAMAGED)?;
    let method = xml::child(info, DSIG, "CanonicalizationMethod")
        .and_then(canonicalization)
        .ok_or(UNSUPPORTED)?;
    let scheme = xml::child(info, DSIG, "SignatureMethod")
        .and_then(|n| n.attribute("Algorithm"))
        .map(Scheme::of)
        .ok_or(DAMAGED)??;

    // What the signature is over first: a digest in a SignedInfo nobody
    // signed means nothing.
    if info.range().len() > MAX_SIGNED_INFO {
        return Err(UNSUPPORTED);
    }
    let signed = c14n::bytes(info, &method, work).map_err(|_| UNSUPPORTED)?;
    let signature_value = xml::base64(value).ok_or(DAMAGED)?;
    if out.carried.is_empty() {
        return Err(Integrity::Unchecked(Unchecked::NoCertificate));
    }
    let certificate = out
        .carried
        .iter()
        .find(|c| {
            c.public_key()
                .is_ok_and(|key| scheme.matches(&key, &signed, &signature_value))
        })
        .cloned()
        .ok_or(Integrity::Altered)?;

    let references: Vec<Node> = xml::children(info, DSIG, "Reference")
        .take(MAX_REFERENCES + 1)
        .collect();
    if references.is_empty() {
        return Err(DAMAGED);
    }
    if references.len() > MAX_REFERENCES {
        return Err(UNSUPPORTED);
    }
    let mut covered = Vec::new();
    for reference in references {
        *work = work
            .checked_sub(doc.input_text().len())
            .ok_or(UNSUPPORTED)?;
        covered.push(digest_matches(doc, signature, reference, work)?);
    }

    let properties = signed_properties(doc, signature, &covered)?;
    if let Some(properties) = properties
        && let Some(signing) = xml::child(properties, XADES, "SignedSignatureProperties")
    {
        // EN 319 132-1 §5.2.2: the certificate is itself signed, so one
        // swapped for another of the same key isn't taken for it.
        if !names(signing, &certificate) {
            return Err(DAMAGED);
        }
        out.claimed = xml::child(signing, XADES, "SigningTime")
            .and_then(xml::text)
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t.trim()).ok())
            .map(|t| t.timestamp());
        out.timestamps = timestamps(signature, value, work);
    }
    // A manifest's own references aren't followed: what it lists may have
    // changed.
    if signature
        .descendants()
        .any(|n| n.has_tag_name((DSIG, "Manifest")))
    {
        return Err(Integrity::Unchecked(Unchecked::OtherFiles));
    }
    out.coverage = coverage(doc, signature, properties, &covered).ok_or(DAMAGED)?;
    out.certificate = Some(certificate);
    Ok(())
}

fn canonicalization(node: Node<'_, '_>) -> Option<Method> {
    let list =
        xml::child(node, EXCLUSIVE, "InclusiveNamespaces").and_then(|n| n.attribute("PrefixList"));
    Method::of(node.attribute("Algorithm")?, list)
}

/// The certificates of a signature's KeyInfo.
fn certificates(signature: Node<'_, '_>) -> Vec<X509> {
    let Some(info) = xml::child(signature, DSIG, "KeyInfo") else {
        return Vec::new();
    };
    xml::children(info, DSIG, "X509Data")
        .flat_map(|data| xml::children(data, DSIG, "X509Certificate"))
        .take(MAX_CERTIFICATES)
        .filter_map(|n| X509::from_der(&xml::base64(n)?).ok())
        .collect()
}

/// The digest an algorithm's URI names. SHA-1 and MD5 are refused as weak:
/// another document can be made with the same.
fn digest_of(uri: &str) -> Result<MessageDigest, Integrity> {
    Ok(match uri {
        "http://www.w3.org/2001/04/xmlenc#sha256" => MessageDigest::sha256(),
        "http://www.w3.org/2001/04/xmldsig-more#sha384" => MessageDigest::sha384(),
        "http://www.w3.org/2001/04/xmlenc#sha512" => MessageDigest::sha512(),
        "http://www.w3.org/2007/05/xmldsig-more#sha3-256" => MessageDigest::sha3_256(),
        "http://www.w3.org/2007/05/xmldsig-more#sha3-384" => MessageDigest::sha3_384(),
        "http://www.w3.org/2007/05/xmldsig-more#sha3-512" => MessageDigest::sha3_512(),
        "http://www.w3.org/2000/09/xmldsig#sha1" | "http://www.w3.org/2001/04/xmldsig-more#md5" => {
            return Err(Integrity::Unchecked(Unchecked::Weak));
        }
        _ => return Err(UNSUPPORTED),
    })
}

/// How a SignatureValue is made.
struct Scheme {
    key: Id,
    digest: Option<MessageDigest>,
    pss: bool,
}

impl Scheme {
    fn of(uri: &str) -> Result<Self, Integrity> {
        let (key, digest, pss) = match uri {
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256" => (Id::RSA, 256, false),
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha384" => (Id::RSA, 384, false),
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha512" => (Id::RSA, 512, false),
            "http://www.w3.org/2007/05/xmldsig-more#sha256-rsa-MGF1" => (Id::RSA, 256, true),
            "http://www.w3.org/2007/05/xmldsig-more#sha384-rsa-MGF1" => (Id::RSA, 384, true),
            "http://www.w3.org/2007/05/xmldsig-more#sha512-rsa-MGF1" => (Id::RSA, 512, true),
            "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256" => (Id::EC, 256, false),
            "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha384" => (Id::EC, 384, false),
            "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha512" => (Id::EC, 512, false),
            "http://www.w3.org/2021/04/xmldsig-more#eddsa-ed25519" => (Id::ED25519, 0, false),
            "http://www.w3.org/2000/09/xmldsig#rsa-sha1"
            | "http://www.w3.org/2000/09/xmldsig#dsa-sha1"
            | "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha1" => {
                return Err(Integrity::Unchecked(Unchecked::Weak));
            }
            _ => return Err(UNSUPPORTED),
        };
        let digest = match digest {
            256 => Some(MessageDigest::sha256()),
            384 => Some(MessageDigest::sha384()),
            512 => Some(MessageDigest::sha512()),
            _ => None,
        };
        Ok(Self { key, digest, pss })
    }
    fn matches(&self, key: &PKey<Public>, signed: &[u8], signature: &[u8]) -> bool {
        // A key for RSA-PSS alone signs with nothing else.
        let kind = key.id() == self.key || (self.pss && key.id() == Id::RSA_PSS);
        kind && self.verify(key, signed, signature).unwrap_or(false)
    }
    fn verify(
        &self,
        key: &PKey<Public>,
        signed: &[u8],
        signature: &[u8],
    ) -> Result<bool, openssl::error::ErrorStack> {
        use openssl::sign::{RsaPssSaltlen, Verifier};
        let Some(digest) = self.digest else {
            return Verifier::new_without_digest(key)?.verify_oneshot(signature, signed);
        };
        let mut verifier = Verifier::new(digest, key)?;
        if self.pss {
            // RFC 9231 §2.3.10: MGF1 with the same digest, its length of salt.
            verifier.set_rsa_padding(openssl::rsa::Padding::PKCS1_PSS)?;
            verifier.set_rsa_mgf1_md(digest)?;
            verifier.set_rsa_pss_saltlen(RsaPssSaltlen::DIGEST_LENGTH)?;
        }
        verifier.update(signed)?;
        if self.key != Id::EC {
            return verifier.verify(signature);
        }
        // XMLDSig §6.4.3: r and s side by side, each as long as the curve's
        // order, not the DER OpenSSL takes.
        let mut order = openssl::bn::BigNum::new()?;
        let mut context = openssl::bn::BigNumContext::new()?;
        key.ec_key()?.group().order(&mut order, &mut context)?;
        let size = order.num_bytes() as usize;
        if signature.len() != 2 * size {
            return Ok(false);
        }
        let (r, s) = signature.split_at(size);
        let signature = openssl::ecdsa::EcdsaSig::from_private_components(
            openssl::bn::BigNum::from_slice(r)?,
            openssl::bn::BigNum::from_slice(s)?,
        )?;
        verifier.verify(&signature.to_der()?)
    }
}

/// Which signatures a digest left out of what it covers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Without {
    Nothing,
    /// The one being checked (`enveloped-signature`).
    This,
    All,
}

/// What one matching digest was taken of.
struct Covered {
    node: NodeId,
    without: Without,
    /// Only the base64 in it was digested, and it has more: elements, or
    /// attributes that say something.
    loose: bool,
}

/// Checks one Reference's digest: what it was taken of, where it matches.
fn digest_matches(
    doc: &Document<'_>,
    signature: Node<'_, '_>,
    reference: Node<'_, '_>,
    work: &mut usize,
) -> Result<Covered, Integrity> {
    let node = match reference.attribute("URI") {
        Some("") => doc.root(),
        Some(uri) => match uri.strip_prefix('#') {
            Some(id) if !id.contains('(') => by_id(doc, id).ok_or(DAMAGED)?,
            Some(_) => return Err(UNSUPPORTED),
            None => return Err(Integrity::Unchecked(Unchecked::OtherFiles)),
        },
        None => return Err(UNSUPPORTED),
    };
    let mut without = Without::Nothing;
    let mut method = None;
    let mut decoded = None;
    if let Some(transforms) = xml::children(reference, DSIG, "Transforms").next() {
        let transforms: Vec<Node> = xml::children(transforms, DSIG, "Transform")
            .take(MAX_TRANSFORMS + 1)
            .collect();
        if transforms.len() > MAX_TRANSFORMS {
            return Err(UNSUPPORTED);
        }
        for transform in transforms {
            // Bytes already: only XML that is parsed again goes on.
            if method.is_some() || decoded.is_some() {
                return Err(UNSUPPORTED);
            }
            match transform.attribute("Algorithm").unwrap_or_default() {
                "http://www.w3.org/2000/09/xmldsig#enveloped-signature" => {
                    if without == Without::Nothing {
                        without = Without::This;
                    }
                }
                "http://www.w3.org/2000/09/xmldsig#base64" if node.is_element() => {
                    decoded = Some(base64_of(node).ok_or(DAMAGED)?);
                }
                "http://www.w3.org/TR/1999/REC-xpath-19991116" => {
                    let path = xml::child(transform, DSIG, "XPath").ok_or(UNSUPPORTED)?;
                    if !leaves_out_signatures(path, "not(ancestor-or-self::", ":Signature)") {
                        return Err(UNSUPPORTED);
                    }
                    without = Without::All;
                }
                FILTER2 => {
                    let path = xml::child(transform, FILTER2, "XPath").ok_or(UNSUPPORTED)?;
                    if path.attribute("Filter") != Some("subtract")
                        || !leaves_out_signatures(path, "/descendant::", ":Signature")
                    {
                        return Err(UNSUPPORTED);
                    }
                    without = Without::All;
                }
                _ => method = Some(canonicalization(transform).ok_or(UNSUPPORTED)?),
            }
        }
    }
    let digest = xml::child(reference, DSIG, "DigestMethod")
        .and_then(|n| n.attribute("Algorithm"))
        .ok_or(DAMAGED)?;
    let expected = xml::child(reference, DSIG, "DigestValue")
        .and_then(xml::base64)
        .ok_or(DAMAGED)?;
    let mut hasher = Hasher::new(digest_of(digest)?).map_err(|_| UNSUPPORTED)?;
    let loose = decoded.is_some() && beside_base64(node);
    if let Some(bytes) = decoded {
        hasher.update(&bytes).map_err(|_| UNSUPPORTED)?;
    } else {
        // §4.4.3.2: nodes digested as they are go through Canonical XML 1.0,
        // and a reference within the document has no comments (§4.4.3.3).
        let mut method = method
            .or_else(|| Method::of(INCLUSIVE, None))
            .ok_or(UNSUPPORTED)?;
        method.comments = false;
        let this = signature.id();
        let skip = |n: Node<'_, '_>| match without {
            Without::Nothing => false,
            Without::This => n.id() == this,
            Without::All => n.has_tag_name((DSIG, "Signature")),
        };
        if node.is_element() && skip(node) {
            return Err(DAMAGED);
        }
        c14n::write(node, &method, &skip, &mut hasher, work).map_err(|_| UNSUPPORTED)?;
    }
    let found = hasher.finish().map_err(|_| UNSUPPORTED)?;
    if *found != *expected {
        return Err(Integrity::Altered);
    }
    Ok(Covered {
        node: node.id(),
        without,
        loose,
    })
}

/// The one element with this id; `None` where there are several.
fn by_id<'a, 'i>(doc: &'a Document<'i>, id: &str) -> Option<Node<'a, 'i>> {
    let mut found = doc.descendants().filter(|n| {
        n.attributes().any(|a| {
            a.value() == id
                && match a.namespace() {
                    None => a.name().eq_ignore_ascii_case("id"),
                    Some(space) => {
                        space == "http://www.w3.org/XML/1998/namespace" && a.name() == "id"
                    }
                }
        })
    });
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// XMLDSig §6.6.2: the base64 in an element's text, that of the elements in
/// it too.
fn base64_of(node: Node<'_, '_>) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let text: String = node
        .descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .flat_map(str::chars)
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    base64::engine::general_purpose::STANDARD.decode(text).ok()
}

/// Whether an element digested as base64 has anything its text doesn't:
/// elements, or attributes but what an Object has to say what it holds
/// (§4.5).
fn beside_base64(node: Node<'_, '_>) -> bool {
    node.children().any(|n| !n.is_text())
        || node
            .attributes()
            .any(|a| !matches!(a.name(), "Id" | "MimeType" | "Encoding"))
}

/// Whether an XPath leaves the document's signatures out and nothing else:
/// written as `before`, a prefix for XMLDSig's namespace, and `after`, as
/// signing software writes it. XPath in general isn't evaluated.
fn leaves_out_signatures(path: Node<'_, '_>, before: &str, after: &str) -> bool {
    let Some(text) = xml::text(path) else {
        return false;
    };
    text.trim()
        .strip_prefix(before)
        .and_then(|t| t.strip_suffix(after))
        .is_some_and(|prefix| path.lookup_namespace_uri(Some(prefix)) == Some(DSIG))
}

/// This signature's XAdES SignedProperties, where one of the digests was
/// taken of them: only then did the signer sign them. An error where they
/// were, and aren't the only ones where they belong: what they say would
/// otherwise go unread.
fn signed_properties<'a, 'i>(
    doc: &'a Document<'i>,
    signature: Node<'a, 'i>,
    covered: &[Covered],
) -> Result<Option<Node<'a, 'i>>, Integrity> {
    let signed: Vec<Node> = covered
        .iter()
        .filter(|c| c.without == Without::Nothing && !c.loose)
        .filter_map(|c| doc.get_node(c.node))
        .flat_map(|n| n.descendants())
        .filter(|n| n.has_tag_name((XADES, "SignedProperties")))
        .filter(|n| n.ancestors().any(|a| a == signature))
        .collect();
    let Some(first) = signed.first() else {
        return Ok(None);
    };
    let mut all = xml::children(signature, DSIG, "Object")
        .flat_map(|o| xml::children(o, XADES, "QualifyingProperties"));
    let only = all
        .next()
        .filter(|_| all.next().is_none())
        .and_then(|q| xml::child(q, XADES, "SignedProperties"))
        .filter(|only| signed.iter().all(|n| n == only));
    (only == Some(*first)).then_some(only).ok_or(DAMAGED)
}

/// Whether SigningCertificateV2 (or its older form) names `certificate`, its
/// first being the signer's; true where there is neither.
fn names(signing: Node<'_, '_>, certificate: &X509) -> bool {
    let Some(named) = ["SigningCertificateV2", "SigningCertificate"]
        .iter()
        .find_map(|name| xml::children(signing, XADES, name).next())
    else {
        return true;
    };
    let matches = || {
        let digest = xml::children(named, XADES, "Cert")
            .next()
            .and_then(|cert| xml::child(cert, XADES, "CertDigest"))?;
        let method = xml::child(digest, DSIG, "DigestMethod")?.attribute("Algorithm")?;
        // The certificate's own signature vouches for it; this only tells
        // it from another, for which SHA-1 is enough (as ESSCertID has it).
        let method = match method {
            "http://www.w3.org/2000/09/xmldsig#sha1" => MessageDigest::sha1(),
            other => digest_of(other).ok()?,
        };
        let value = xml::base64(xml::child(digest, DSIG, "DigestValue")?)?;
        Some(*certificate.digest(method).ok()? == *value)
    };
    matches().unwrap_or(false)
}

/// What the signature covers of the file; `None` where it covers none of
/// its content.
fn coverage(
    doc: &Document<'_>,
    signature: Node<'_, '_>,
    properties: Option<Node<'_, '_>>,
    covered: &[Covered],
) -> Option<Coverage> {
    let root = doc.root_element();
    // Its own properties and key say nothing of the file's content.
    let content = covered.iter().any(|c| {
        let node = doc.get_node(c.node);
        node.is_some_and(|n| {
            Some(n) != properties
                && (!n.ancestors().any(|a| a == signature)
                    || n.ancestors().any(|a| a.has_tag_name((DSIG, "Object"))))
        })
    });
    if !content {
        return None;
    }
    let carried = carries(signature, covered);
    if signature == root {
        // It is all there is: what it signs is what it carries.
        return match carried {
            Carries::Signed => Some(Coverage::Whole),
            Carries::Loose => Some(Coverage::Part),
            Carries::Nothing => None,
        };
    }
    // One outside the root (a stylesheet) says how what is in it shows.
    let instructed = doc.root().children().any(|n| n.is_pi());
    let whole = covered.iter().any(|c| {
        (c.node == doc.root().id() || (c.node == root.id() && !instructed))
            && !c.loose
            // Other signatures left out may carry something of their own.
            && (c.without != Without::All
                || doc
                    .descendants()
                    .filter(|n| n.has_tag_name((DSIG, "Signature")) && *n != signature)
                    .all(|n| within_signature(n) || carries(n, &[]) == Carries::Nothing))
    });
    Some(if whole && carried != Carries::Loose {
        Coverage::Whole
    } else {
        Coverage::Part
    })
}

/// What a signature element holds besides the signature and its XAdES
/// properties.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Carries {
    Nothing,
    /// Objects the digests were taken of.
    Signed,
    /// Something they weren't.
    Loose,
}

fn carries(signature: Node<'_, '_>, covered: &[Covered]) -> Carries {
    let covers = |n: Node<'_, '_>| covered.iter().any(|c| c.node == n.id() && !c.loose);
    let mut out = Carries::Nothing;
    for part in signature.children().filter(|n| !blank(*n)) {
        if ["SignedInfo", "SignatureValue"]
            .iter()
            .any(|name| part.has_tag_name((DSIG, *name)))
        {
            continue;
        }
        if part.has_tag_name((DSIG, "KeyInfo")) {
            if strange(part) {
                return Carries::Loose;
            }
            continue;
        }
        let mut content = part.children().filter(|n| !blank(*n));
        let only = content.next().filter(|_| content.next().is_none());
        if part.has_tag_name((DSIG, "Object"))
            && let Some(qualifying) = only
            && qualifying.has_tag_name((XADES, "QualifyingProperties"))
        {
            let known = qualifying.children().filter(|n| !blank(*n)).all(|n| {
                covers(part)
                    || covers(qualifying)
                    || covers(n)
                    || (n.has_tag_name((XADES, "UnsignedProperties")) && !unsigned_strange(n))
                    // Another signature's, which are its own to cover.
                    || (covered.is_empty()
                        && n.has_tag_name((XADES, "SignedProperties"))
                        && !strange(n))
            });
            if !known {
                return Carries::Loose;
            }
            continue;
        }
        if !covers(part) && !only.is_some_and(covers) {
            return Carries::Loose;
        }
        out = Carries::Signed;
    }
    out
}

/// The namespaces of what a signature says of itself, XML Signature's and
/// XAdES' in their versions.
const OWN: [&str; 4] = [
    DSIG,
    "http://www.w3.org/2009/xmldsig11#",
    XADES,
    "http://uri.etsi.org/01903/v1.4.1#",
];

/// Whether an element has anything in it but a signature's own.
fn strange(node: Node<'_, '_>) -> bool {
    node.descendants().skip(1).any(|n| {
        n.is_pi() || (n.is_element() && !n.tag_name().namespace().is_some_and(|s| OWN.contains(&s)))
    }) || node.children().any(|n| n.is_text() && !blank(n))
}

/// The unsigned properties there are (EN 319 132-1 §5.2.7 to §5.5, annex
/// A, and those of older versions).
const UNSIGNED: [&str; 24] = [
    "ArchiveTimeStamp",
    "AnyValidationData",
    "AttrAuthoritiesCertValues",
    "AttributeCertificateRefs",
    "AttributeCertificateRefsV2",
    "AttributeRevocationRefs",
    "AttributeRevocationValues",
    "CertificateValues",
    "CompleteCertificateRefs",
    "CompleteCertificateRefsV2",
    "CompleteRevocationRefs",
    "CounterSignature",
    "RefsOnlyTimeStamp",
    "RefsOnlyTimeStampV2",
    "RenewedDigests",
    "RenewedDigestsV2",
    "RevocationValues",
    "SigAndRefsTimeStamp",
    "SigAndRefsTimeStampV2",
    "SignaturePolicyStore",
    "SignatureTimeStamp",
    "TimeStampValidationData",
    "UnsignedDataObjectProperties",
    "UnsignedSignatureProperties",
];

/// Whether UnsignedProperties has anything in it but those.
fn unsigned_strange(unsigned: Node<'_, '_>) -> bool {
    let named = |n: Node<'_, '_>| UNSIGNED.contains(&n.tag_name().name());
    strange(unsigned)
        || unsigned.children().filter(|n| !blank(*n)).any(|set| {
            !named(set)
                || set
                    .children()
                    .filter(|n| !blank(*n))
                    .any(|n| !n.is_element() || !named(n))
        })
}

/// Whether a node is nothing a reader sees: a comment, or white space.
fn blank(node: Node<'_, '_>) -> bool {
    node.is_comment() || (node.is_text() && node.text().is_none_or(|t| t.trim().is_empty()))
}

/// The signature timestamps (EN 319 132-1 §5.3): each token with the
/// SignatureValue canonicalized as it says, which it is a timestamp of.
fn timestamps(
    signature: Node<'_, '_>,
    value: Node<'_, '_>,
    work: &mut usize,
) -> Vec<(Vec<u8>, Vec<u8>)> {
    signature
        .descendants()
        .filter(|n| n.has_tag_name((XADES, "SignatureTimeStamp")))
        // Of this signature, not of a countersignature in it.
        .filter(|n| {
            n.ancestors()
                .find(|a| a.has_tag_name((DSIG, "Signature")))
                .is_some_and(|a| a == signature)
        })
        .take(4)
        .filter_map(|stamp| {
            let method = match xml::child(stamp, DSIG, "CanonicalizationMethod") {
                Some(node) => canonicalization(node)?,
                None => Method::of(INCLUSIVE, None)?,
            };
            let token = xml::base64(xml::child(stamp, XADES, "EncapsulatedTimeStamp")?)?;
            Some((token, c14n::bytes(value, &method, work).ok()?))
        })
        .collect()
}

#[cfg(test)]
#[path = "xmldsig_tests.rs"]
mod tests;
