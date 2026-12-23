//! Signatures in XML files: XML Signature (XMLDSig) and, on top of it,
//! XAdES (ETSI EN 319 132-1), enveloped in the document they sign,
//! enveloping it, or beside the files they sign (`Files`).
//!
//! What a signature covers is worked out from the elements its digests were
//! taken of, never from where the signature stands: moving a signed element
//! elsewhere and putting another in its place (signature wrapping) leaves a
//! signature that matches but covers part of the file, and is said so.
//! An id two elements share names neither.
use super::c14n::{self, Method};
use super::xml::{self, DSIG};
use super::{Coverage, Integrity, Unchecked, xades};
use crate::manage::smime::budget::Budget;
use crate::manage::smime::evidence::Evidence;
use openssl::hash::{Hasher, MessageDigest};
use openssl::pkey::{Id, PKey, Public};
use openssl::x509::X509;
use roxmltree::{Document, Node, NodeId};

pub(super) const XADES: &str = "http://uri.etsi.org/01903/v1.3.2#";
const FILTER2: &str = "http://www.w3.org/2002/06/xmldsig-filter2";
const EXCLUSIVE: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
pub(super) const INCLUSIVE: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";

/// The most signatures of one file checked, each over all of it perhaps;
/// and the most references, transforms and certificates one may have.
pub(super) const MAX_SIGNATURES: usize = 16;
const MAX_REFERENCES: usize = 256;
const MAX_TRANSFORMS: usize = 8;
const MAX_CERTIFICATES: usize = 32;
/// The longest SignedInfo: it is written out before anything shows that
/// someone signed it.
const MAX_SIGNED_INFO: usize = 512 << 10;
/// The longest its canonical form may be.
const MAX_CANONICAL_INFO: usize = 4 << 20;

/// Files a signature may be of beside the one it is in.
pub(super) trait Files {
    /// The file a Reference's URI names, and the number the caller has for
    /// it; for one without a URI, the only file there is.
    fn named(&self, uri: Option<&str>) -> Option<(usize, &[u8])>;
}

/// There are none.
pub(super) struct NoFiles;

impl Files for NoFiles {
    fn named(&self, _: Option<&str>) -> Option<(usize, &[u8])> {
        None
    }
}

pub(super) struct XmlSignature {
    pub integrity: Integrity,
    pub coverage: Coverage,
    pub certificate: Option<X509>,
    /// The files beside it that it is of, by `Files`' numbers.
    pub files: Vec<usize>,
    /// XAdES' SigningTime, where it is signed: what the signer said.
    pub claimed: Option<i64>,
    /// What it carries to be checked with later.
    pub evidence: Evidence,
}

/// Whether `text` may hold a signature, before it is parsed.
pub(super) fn may_be_signed(text: &str) -> bool {
    text.contains(DSIG) && text.contains("SignatureValue")
}

/// The signatures of `doc` in its order, `MAX_SIGNATURES` at most. Those
/// inside another (countersignatures) say nothing of the document.
pub(super) fn signatures(
    doc: &Document<'_>,
    files: &dyn Files,
    budget: &Budget,
) -> Vec<XmlSignature> {
    budget
        .each(doc.descendants())
        .filter(|n| n.has_tag_name((DSIG, "Signature")))
        .filter(|n| !within_signature(*n))
        .take(MAX_SIGNATURES)
        .map(|n| check(doc, n, files, budget))
        .collect()
}

fn within_signature(node: Node<'_, '_>) -> bool {
    node.ancestors()
        .skip(1)
        .any(|a| a.has_tag_name((DSIG, "Signature")))
}

fn check(
    doc: &Document<'_>,
    signature: Node<'_, '_>,
    files: &dyn Files,
    budget: &Budget,
) -> XmlSignature {
    let mut out = XmlSignature {
        integrity: Integrity::Unchecked(Unchecked::Damaged),
        coverage: Coverage::Unknown,
        certificate: None,
        files: Vec::new(),
        claimed: None,
        evidence: Evidence::default(),
    };
    out.integrity = match verify(doc, signature, files, budget, &mut out) {
        Ok(()) => Integrity::Intact,
        Err(why) => why,
    };
    out
}

/// A signature being checked, with its parts.
pub(super) struct Signing<'a, 'i> {
    pub doc: &'a Document<'i>,
    pub signature: Node<'a, 'i>,
    pub info: Node<'a, 'i>,
    pub value: Node<'a, 'i>,
    files: &'a dyn Files,
}

const DAMAGED: Integrity = Integrity::Unchecked(Unchecked::Damaged);
const UNSUPPORTED: Integrity = Integrity::Unchecked(Unchecked::Unsupported);

fn verify(
    doc: &Document<'_>,
    signature: Node<'_, '_>,
    files: &dyn Files,
    budget: &Budget,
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
    let signed = c14n::bytes(info, &method, MAX_CANONICAL_INFO, budget).map_err(|_| UNSUPPORTED)?;
    let signature_value = xml::base64(value).ok_or(DAMAGED)?;
    let carried = certificates(signature, budget);
    if carried.is_empty() {
        return Err(Integrity::Unchecked(Unchecked::NoCertificate));
    }
    let certificate = carried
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
    let signing = Signing {
        doc,
        signature,
        info,
        value,
        files,
    };
    let mut covered = Vec::new();
    for reference in references {
        let checked = signing.digest_matches(reference, budget);
        if checked.is_err() {
            // Which file it is of, though it doesn't match.
            out.files = signing.file_of(reference).into_iter().collect();
        }
        covered.push(checked?);
    }
    // What a signed manifest lists is signed too (EN 319 162-1 §4.4.3.2):
    // each digest in it must match as well. One nobody signed says nothing.
    for manifest in budget
        .each(signature.descendants())
        .filter(|n| n.has_tag_name((DSIG, "Manifest")))
    {
        if !covered.iter().any(|c| c.holds(manifest, signature)) {
            return Err(Integrity::Unchecked(Unchecked::OtherFiles));
        }
        for reference in xml::children(manifest, DSIG, "Reference") {
            if covered.len() >= MAX_REFERENCES {
                return Err(UNSUPPORTED);
            }
            covered.push(signing.digest_matches(reference, budget)?);
        }
    }

    let properties = signed_properties(&signing, &covered, budget)?;
    if let Some(properties) = properties
        && let Some(signed) = xml::child(properties, XADES, "SignedSignatureProperties")
    {
        // EN 319 132-1 §5.2.2: the certificate is itself signed, so one
        // swapped for another of the same key isn't taken for it.
        if !names(signed, &certificate) {
            return Err(DAMAGED);
        }
        out.claimed = xml::child(signed, XADES, "SigningTime")
            .and_then(xml::text)
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t.trim()).ok())
            .map(|t| t.timestamp());
        out.evidence = xades::evidence(&signing, &carried, budget);
    } else {
        for certificate in carried {
            out.evidence.certificate(certificate, 0);
        }
    }
    out.files = covered.iter().filter_map(Covered::file).collect();
    out.coverage = coverage(doc, signature, properties, &covered, budget).ok_or(DAMAGED)?;
    out.certificate = Some(certificate);
    Ok(())
}

pub(super) fn canonicalization(node: Node<'_, '_>) -> Option<Method> {
    let list =
        xml::child(node, EXCLUSIVE, "InclusiveNamespaces").and_then(|n| n.attribute("PrefixList"));
    Method::of(node.attribute("Algorithm")?, list)
}

/// The certificates of a signature's KeyInfo.
fn certificates(signature: Node<'_, '_>, budget: &Budget) -> Vec<X509> {
    let Some(info) = xml::child(signature, DSIG, "KeyInfo") else {
        return Vec::new();
    };
    xml::children(info, DSIG, "X509Data")
        .flat_map(|data| xml::children(data, DSIG, "X509Certificate"))
        .take(MAX_CERTIFICATES)
        .filter_map(|n| {
            let der = xml::base64(n)?;
            budget.parse(der.len())?;
            X509::from_der(&der).ok()
        })
        .collect()
}

/// The digest an algorithm's URI names. SHA-1 and MD5 are refused as weak:
/// another document can be made with the same.
pub(super) fn digest_of(uri: &str) -> Result<MessageDigest, Integrity> {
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
pub(super) enum Without {
    Nothing,
    /// The one being checked (`enveloped-signature`).
    This,
    All,
}

/// What one matching digest was taken of.
#[derive(Clone, Copy)]
pub(super) enum Covered {
    Node {
        node: NodeId,
        without: Without,
        /// Only the base64 in it was digested, and it has more: elements,
        /// or attributes that say something.
        loose: bool,
    },
    File(usize),
}

impl Covered {
    fn node(&self) -> Option<NodeId> {
        match self {
            Self::Node { node, .. } => Some(*node),
            Self::File(_) => None,
        }
    }
    /// Whether what `signature` covers here has `node` in it: signatures
    /// left out aren't, though the element they are in is covered.
    fn holds(&self, node: Node<'_, '_>, signature: Node<'_, '_>) -> bool {
        let Self::Node {
            node: top,
            without,
            loose: false,
        } = self
        else {
            return false;
        };
        for above in node.ancestors() {
            // What is left out is below the top.
            if above.id() == *top {
                return true;
            }
            let left_out = match without {
                Without::Nothing => false,
                Without::This => above == signature,
                Without::All => above.has_tag_name((DSIG, "Signature")),
            };
            if left_out {
                return false;
            }
        }
        false
    }
    fn file(&self) -> Option<usize> {
        match self {
            Self::Node { .. } => None,
            Self::File(file) => Some(*file),
        }
    }
}

impl Signing<'_, '_> {
    /// The file beside this one a Reference is to.
    fn file_of(&self, reference: Node<'_, '_>) -> Option<usize> {
        let uri = reference.attribute("URI");
        let within = uri.is_some_and(|u| u.is_empty() || u.starts_with('#'));
        (!within)
            .then(|| self.files.named(uri))?
            .map(|(file, _)| file)
    }

    /// Checks one Reference's digest: what it was taken of, where it
    /// matches.
    fn digest_matches(
        &self,
        reference: Node<'_, '_>,
        budget: &Budget,
    ) -> Result<Covered, Integrity> {
        let digest = xml::child(reference, DSIG, "DigestMethod")
            .and_then(|n| n.attribute("Algorithm"))
            .ok_or(DAMAGED)?;
        let expected = xml::child(reference, DSIG, "DigestValue")
            .and_then(xml::base64)
            .ok_or(DAMAGED)?;
        let digest = digest_of(digest)?;
        let size = match reference.attribute("URI") {
            Some(uri) if uri.is_empty() || uri.starts_with('#') => self.doc.input_text().len(),
            uri => self.files.named(uri).map_or(0, |(_, bytes)| bytes.len()),
        };
        budget.read(size).ok_or(UNSUPPORTED)?;
        // §4.4.3.2: nodes digested as they are go through Canonical XML 1.0.
        let method = Method::of(INCLUSIVE, None).ok_or(UNSUPPORTED)?;
        let mut hasher = Hasher::new(digest).map_err(|_| UNSUPPORTED)?;
        let covered = self.write(reference, &method, &mut hasher, budget)?;
        let found = hasher.finish().map_err(|_| UNSUPPORTED)?;
        if *found != *expected {
            return Err(Integrity::Altered);
        }
        Ok(covered)
    }

    /// Writes what a Reference is to, through its transforms, to `out`:
    /// nodes no transform makes bytes of are canonicalized by `method`.
    pub(super) fn write(
        &self,
        reference: Node<'_, '_>,
        method: &Method,
        out: &mut dyn std::io::Write,
        budget: &Budget,
    ) -> Result<Covered, Integrity> {
        let transforms: Vec<Node> = match xml::children(reference, DSIG, "Transforms").next() {
            Some(transforms) => xml::children(transforms, DSIG, "Transform")
                .take(MAX_TRANSFORMS + 1)
                .collect(),
            None => Vec::new(),
        };
        if transforms.len() > MAX_TRANSFORMS {
            return Err(UNSUPPORTED);
        }
        let node = match reference.attribute("URI") {
            Some("") => self.doc.root(),
            Some(uri) if uri.starts_with('#') => {
                if uri.contains('(') {
                    return Err(UNSUPPORTED);
                }
                by_id(self.doc, &uri[1..], budget).ok_or(DAMAGED)?
            }
            uri => {
                let (file, bytes) = self.files.named(uri).ok_or(match uri {
                    Some(_) => Integrity::Unchecked(Unchecked::OtherFiles),
                    None => UNSUPPORTED,
                })?;
                write_file(bytes, &transforms, out, budget)?;
                return Ok(Covered::File(file));
            }
        };
        self.write_node(node, &transforms, method, out, budget)
    }

    fn write_node(
        &self,
        node: Node<'_, '_>,
        transforms: &[Node<'_, '_>],
        fallback: &Method,
        out: &mut dyn std::io::Write,
        budget: &Budget,
    ) -> Result<Covered, Integrity> {
        let mut without = Without::Nothing;
        let mut method = None;
        let mut decoded = None;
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
                BASE64 if node.is_element() => {
                    decoded = Some(base64_of(node).ok_or(DAMAGED)?);
                }
                "http://www.w3.org/TR/1999/REC-xpath-19991116" => {
                    let path = xml::child(*transform, DSIG, "XPath").ok_or(UNSUPPORTED)?;
                    if !leaves_out_signatures(path, "not(ancestor-or-self::", ":Signature)") {
                        return Err(UNSUPPORTED);
                    }
                    without = Without::All;
                }
                FILTER2 => {
                    let path = xml::child(*transform, FILTER2, "XPath").ok_or(UNSUPPORTED)?;
                    if path.attribute("Filter") != Some("subtract")
                        || !leaves_out_signatures(path, "/descendant::", ":Signature")
                    {
                        return Err(UNSUPPORTED);
                    }
                    without = Without::All;
                }
                _ => method = Some(canonicalization(*transform).ok_or(UNSUPPORTED)?),
            }
        }
        let loose = decoded.is_some() && beside_base64(node);
        if let Some(bytes) = decoded {
            out.write_all(&bytes).map_err(|_| UNSUPPORTED)?;
        } else {
            // A reference within the document has no comments (§4.4.3.3).
            let mut method = method.unwrap_or_else(|| fallback.clone());
            method.comments = false;
            let this = self.signature.id();
            let skip = |n: Node<'_, '_>| match without {
                Without::Nothing => false,
                Without::This => n.id() == this,
                Without::All => n.has_tag_name((DSIG, "Signature")),
            };
            if node.is_element() && skip(node) {
                return Err(DAMAGED);
            }
            c14n::write(node, &method, &skip, out, budget).map_err(|_| UNSUPPORTED)?;
        }
        Ok(Covered::Node {
            node: node.id(),
            without,
            loose,
        })
    }
}

const BASE64: &str = "http://www.w3.org/2000/09/xmldsig#base64";

/// Writes a file beside the signature as it is, or, where the transforms
/// say so, as canonical XML.
fn write_file(
    bytes: &[u8],
    transforms: &[Node<'_, '_>],
    out: &mut dyn std::io::Write,
    budget: &Budget,
) -> Result<(), Integrity> {
    budget.read(bytes.len()).ok_or(UNSUPPORTED)?;
    let Some((first, rest)) = transforms.split_first() else {
        return out.write_all(bytes).map_err(|_| UNSUPPORTED);
    };
    let method = canonicalization(*first).ok_or(UNSUPPORTED)?;
    if !rest.is_empty() {
        return Err(UNSUPPORTED);
    }
    let text = xml::text_of(bytes, xml::ATTACHMENT).ok_or(UNSUPPORTED)?;
    let doc = xml::parse(&text, xml::ATTACHMENT, budget).ok_or(UNSUPPORTED)?;
    c14n::write(doc.root(), &method, &|_| false, out, budget).map_err(|_| UNSUPPORTED)
}

/// The one element with this id; `None` where there are several.
pub(super) fn by_id<'a, 'i>(
    doc: &'a Document<'i>,
    id: &str,
    budget: &Budget,
) -> Option<Node<'a, 'i>> {
    let mut found = budget.each(doc.descendants()).filter(|n| {
        budget.each(n.attributes()).any(|a| {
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
    (found.next().is_none() && !budget.spent()).then_some(first)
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
/// elements, or attributes, which could say to read it as something else.
fn beside_base64(node: Node<'_, '_>) -> bool {
    node.children().any(|n| !n.is_text())
        || node
            .attributes()
            .any(|a| a.name() != "Id" && (a.name(), a.value()) != ("Encoding", BASE64))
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
/// taken of them: only then did the signer sign them. An error where some
/// were signed and aren't the ones in their place in this signature: what
/// they say, which certificate it is by among it, would go unread.
fn signed_properties<'a, 'i>(
    signing: &Signing<'a, 'i>,
    covered: &[Covered],
    budget: &Budget,
) -> Result<Option<Node<'a, 'i>>, Integrity> {
    let signature = signing.signature;
    let own = qualifying(signature).and_then(|q| xml::child(q, XADES, "SignedProperties"));
    let mut signed = None;
    for c in covered {
        let Some(top) = c.node().and_then(|n| signing.doc.get_node(n)) else {
            continue;
        };
        for properties in budget
            .each(top.descendants())
            .filter(|n| n.has_tag_name((XADES, "SignedProperties")))
        {
            if Some(properties) == own {
                if c.holds(properties, signature) {
                    signed = own;
                }
                continue;
            }
            // Another signature's, signed with all of that one.
            let theirs = properties
                .ancestors()
                .take_while(|a| *a != top)
                .chain([top])
                .any(|a| a != signature && a.has_tag_name((DSIG, "Signature")));
            if !theirs {
                return Err(DAMAGED);
            }
        }
    }
    // The signer said they signed some, perhaps of an older XAdES.
    let said = xml::children(signing.info, DSIG, "Reference").any(|r| {
        r.attribute("Type")
            .is_some_and(|t| t.ends_with("#SignedProperties"))
    });
    match signed {
        None if said => Err(UNSUPPORTED),
        signed => Ok(signed),
    }
}

/// Its QualifyingProperties, which must be there once.
pub(super) fn qualifying<'a, 'i>(signature: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
    let mut all = xml::children(signature, DSIG, "Object")
        .flat_map(|o| xml::children(o, XADES, "QualifyingProperties"));
    let first = all.next()?;
    all.next().is_none().then_some(first)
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
    budget: &Budget,
) -> Option<Coverage> {
    let root = doc.root_element();
    // Its own properties, key and manifests say nothing of the file's
    // content.
    let content = covered.iter().any(|c| {
        let node = c.node().and_then(|node| doc.get_node(node));
        node.is_some_and(|n| {
            Some(n) != properties
                && !n.has_tag_name((DSIG, "Manifest"))
                && !holds_manifest(n)
                && (!n.ancestors().any(|a| a == signature)
                    || n.ancestors().any(|a| a.has_tag_name((DSIG, "Object"))))
        })
    });
    // An instruction outside the root (a stylesheet) says how what is in it
    // shows.
    let instructed = doc.root().children().any(|n| n.is_pi());
    if !content {
        // It is of other files: all there is to say of this one is whether
        // it holds anything but signatures.
        // ASiC's element around them, and OpenDocument's.
        let around = ["XAdESSignatures", "document-signatures"];
        let only_signatures = !instructed
            && (signature == root
                || (around.contains(&root.tag_name().name())
                    && root.attributes().all(|a| a.name() == "Id")
                    && root
                        .children()
                        .filter(|n| !blank(*n))
                        .all(|n| n.has_tag_name((DSIG, "Signature")))));
        return covered.iter().any(|c| c.file().is_some()).then_some(
            if only_signatures && carries(signature, covered, budget) != Carries::Loose {
                Coverage::Whole
            } else {
                Coverage::Part
            },
        );
    }
    let carried = carries(signature, covered, budget);
    if signature == root {
        // It is all there is: what it signs is what it carries.
        return match carried {
            Carries::Signed if !instructed => Some(Coverage::Whole),
            Carries::Signed | Carries::Loose => Some(Coverage::Part),
            Carries::Nothing => None,
        };
    }
    let whole = covered.iter().any(|c| {
        let Covered::Node {
            node,
            without,
            loose: false,
        } = *c
        else {
            return false;
        };
        (node == doc.root().id() || (node == root.id() && !instructed))
            // Other signatures left out may carry something of their own.
            && (without != Without::All
                || budget
                    .each(doc.descendants())
                    .filter(|n| n.has_tag_name((DSIG, "Signature")) && *n != signature)
                    .all(|n| within_signature(n) || carries(n, &[], budget) == Carries::Nothing))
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

fn carries(signature: Node<'_, '_>, covered: &[Covered], budget: &Budget) -> Carries {
    let covers = |n: Node<'_, '_>| {
        budget
            .each(covered)
            .any(|c| matches!(c, Covered::Node { node, loose: false, .. } if *node == n.id()))
    };
    let mut out = Carries::Nothing;
    for part in signature.children().filter(|n| !blank(*n)) {
        if ["SignedInfo", "SignatureValue"]
            .iter()
            .any(|name| part.has_tag_name((DSIG, *name)))
        {
            // Signed itself, but for one that is only left out.
            if covered.is_empty() && strange(part) && !part.has_tag_name((DSIG, "SignatureValue")) {
                return Carries::Loose;
            }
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
        // Signed itself, or an Object that says nothing around what is.
        let plain =
            part.has_tag_name((DSIG, "Object")) && part.attributes().all(|a| a.name() == "Id");
        if !covers(part) && !(plain && only.is_some_and(covers)) {
            return Carries::Loose;
        }
        if holds_manifest(part) {
            continue;
        }
        out = Carries::Signed;
    }
    out
}

/// Whether it is an Object with a Manifest in it and nothing else.
fn holds_manifest(node: Node<'_, '_>) -> bool {
    let mut content = node.children().filter(|n| !blank(*n));
    node.has_tag_name((DSIG, "Object"))
        && content
            .next()
            .is_some_and(|n| n.has_tag_name((DSIG, "Manifest")))
        && content.next().is_none()
}

/// The namespaces of what a signature says of itself, XML Signature's and
/// XAdES' in their versions.
const OWN: [&str; 6] = [
    DSIG,
    EXCLUSIVE,
    FILTER2,
    "http://www.w3.org/2009/xmldsig11#",
    XADES,
    "http://uri.etsi.org/01903/v1.4.1#",
];

/// The attributes their elements have.
const OWN_ATTRIBUTES: [&str; 12] = [
    "Algorithm",
    "Encoding",
    "Filter",
    "Id",
    "MimeType",
    "ObjectReference",
    "Qualifier",
    "Target",
    "Type",
    "URI",
    "PrefixList",
    "referencedData",
];

/// Whether an element has anything in it but a signature's own: other
/// elements or attributes, or text that isn't the value of one.
fn strange(node: Node<'_, '_>) -> bool {
    let known = |n: Node<'_, '_>| {
        n.tag_name().namespace().is_some_and(|s| OWN.contains(&s))
            && n.attributes().all(|a| OWN_ATTRIBUTES.contains(&a.name()))
    };
    // Asked of what holds the text, once, not of each piece of it.
    let loose = |n: Node<'_, '_>| {
        (n == node || n.children().any(|c| c.is_element()))
            && n.children().any(|c| c.is_text() && !blank(c))
    };
    node.descendants()
        .any(|n| n.is_pi() || (n.is_element() && (!known(n) || loose(n))))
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

#[cfg(test)]
#[path = "xmldsig_tests.rs"]
mod tests;
