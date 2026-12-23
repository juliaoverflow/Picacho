//! The signatures of a message's attachments, by the kind of file each is:
//! a PDF, an XML file, a container (`asic`), a CMS file with what it signs
//! inside (`.p7m`), or a signature on its own (`.p7s`, XAdES) of another of
//! the attachments.
use super::names::FileNames;
use super::xmldsig::{self, Files, XmlSignature};
use super::{Coverage, Found, Integrity, Unchecked, asic, pdf, pdf_file, xml};
use crate::manage::impersonation;
use crate::manage::smime::budget::Budget;
use crate::manage::smime::document::{self, Outcome};
use crate::manage::smime::evidence::{Answer, Evidence, Stamps};
use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::Arc;

/// How many CMS files may be in each other (`.pdf.p7m.p7m`).
const MAX_NESTED: usize = 4;

/// An attachment, read when it is first needed.
pub(super) struct Attached<'a> {
    pub name: &'a str,
    pub mime: &'a str,
    load: Box<dyn Fn() -> Option<Vec<u8>> + 'a>,
    bytes: OnceCell<Option<Vec<u8>>>,
}

impl<'a> Attached<'a> {
    /// `load` gives nothing for one that isn't here, or is too large.
    pub fn new(name: &'a str, mime: &'a str, load: impl Fn() -> Option<Vec<u8>> + 'a) -> Self {
        Self {
            name,
            mime,
            load: Box::new(load),
            bytes: OnceCell::new(),
        }
    }
    #[cfg(test)]
    pub fn whole(name: &'a str, load: impl Fn() -> Option<Vec<u8>> + 'a) -> Self {
        Self::new(name, "", load)
    }
    /// Its bytes, where they are had.
    pub fn bytes(&self) -> Option<&[u8]> {
        self.bytes.get_or_init(&self.load).as_deref()
    }
}

/// What was read of one attachment.
#[derive(Default)]
pub(super) struct Read {
    pub found: Vec<Found>,
    /// The name of the file inside a CMS one, which can be opened.
    pub holds: Option<String>,
}

impl Read {
    pub fn unchecked(why: Unchecked) -> Self {
        vec![Found::unchecked(why)].into()
    }
}

impl From<Vec<Found>> for Read {
    fn from(found: Vec<Found>) -> Self {
        Self { found, holds: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A PDF or an XML file, whatever it is called.
    Document,
    Container,
    /// A CMS file, with what it signs inside or beside it.
    Cms,
}

/// The kind of signed document an attachment of this type and name may be.
fn kind(mime: &str, name: &str) -> Option<Kind> {
    let mime = mime.to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    // A signed message's own, where it wasn't opened as one.
    if matches!(name.as_str(), "smime.p7s" | "smime.p7m") {
        return None;
    }
    let extension = name.rsplit_once('.').map_or("", |(_, e)| e);
    match extension {
        "pdf" | "xml" | "xades" | "xsig" => return Some(Kind::Document),
        // The last three are ASiC under Estonia's, Latvia's and Lithuania's
        // names.
        "asice" | "sce" | "asics" | "scs" | "bdoc" | "edoc" | "adoc" => {
            return Some(Kind::Container);
        }
        "p7m" | "p7s" => return Some(Kind::Cms),
        _ => {}
    }
    match mime.as_str() {
        "application/pdf" | "application/x-pdf" | "application/xml" | "text/xml" => {
            Some(Kind::Document)
        }
        "application/vnd.etsi.asic-e+zip" | "application/vnd.etsi.asic-s+zip" => {
            Some(Kind::Container)
        }
        "application/pkcs7-signature" | "application/x-pkcs7-signature" => Some(Kind::Cms),
        _ => mime.ends_with("+xml").then_some(Kind::Document),
    }
}

/// Whether an attachment of this type and name may be a signed document of
/// a kind read here.
pub(super) fn may_be_signed(mime: &str, name: &str) -> bool {
    kind(mime, name).is_some()
}

/// Whether an attachment seems to be signed, by its name or by a word its
/// `bytes` must have somewhere: a look anyone's file may be given unasked,
/// as nothing in it is followed. Reading it (`read`) says whether it is.
pub(super) fn seems_signed(
    mime: &str,
    name: &str,
    bytes: impl FnOnce() -> Option<Vec<u8>>,
) -> bool {
    match kind(mime, name) {
        None => false,
        Some(Kind::Container | Kind::Cms) => true,
        Some(Kind::Document) => bytes().is_some_and(|bytes| {
            let has = |word: &[u8]| memchr::memmem::find(&bytes, word).is_some();
            // UTF-16 has a byte of nothing beside each letter.
            let wide: Vec<u8> = VALUE.iter().flat_map(|b| [*b, 0]).collect();
            has(pdf::KEY) || has(VALUE) || has(&wide[..wide.len() - 1])
        }),
    }
}

/// The element every XML signature has.
const VALUE: &[u8] = b"SignatureValue";

/// Reads and checks the signatures of the attachment at `at`; none for one
/// without. One that takes more than `budget` isn't checked at all.
pub(super) fn read(files: &[Attached<'_>], at: usize, budget: &Budget) -> Read {
    let file = &files[at];
    let Some(kind) = kind(file.mime, file.name) else {
        return Read::default();
    };
    let Some(bytes) = file.bytes() else {
        return Read::default();
    };
    let read = match kind {
        Kind::Container if bytes.is_empty() => Read::default(),
        Kind::Container => asic::signatures(bytes, budget),
        Kind::Cms => cms(files, at, bytes, budget),
        Kind::Document if pdf::is_pdf(bytes) => pdf(bytes, budget).into(),
        Kind::Document => xml(files, at, bytes, budget).into(),
    };
    if budget.spent() {
        return Read::unchecked(Unchecked::TooMuch);
    }
    read
}

fn xml(files: &[Attached<'_>], at: usize, bytes: &[u8], budget: &Budget) -> Vec<Found> {
    let Some(text) = xml::text_of(bytes, xml::ATTACHMENT) else {
        // Too large, or not in the encoding it names.
        return vec![Found::unchecked(Unchecked::Unsupported)];
    };
    if !xmldsig::may_be_signed(&text) {
        return Vec::new();
    }
    let Some(doc) = xml::parse(&text, xml::ATTACHMENT, budget) else {
        // It says it is signed, and can't be read safely (a DTD, or past the
        // limits).
        return vec![Found::unchecked(Unchecked::Unsupported)];
    };
    let beside = Beside::new(files, at);
    let names: Arc<[String]> = files
        .iter()
        .map(|f| crate::sync::apart::clean_name(f.name))
        .collect();
    xmldsig::signatures(&doc, &beside, budget)
        .into_iter()
        .map(|mut s| {
            let of = std::mem::take(&mut s.files);
            Found {
                of: FileNames::of(&names, of),
                ..Found::from(s)
            }
        })
        .collect()
}

impl From<XmlSignature> for Found {
    fn from(s: XmlSignature) -> Self {
        Self {
            integrity: s.integrity,
            coverage: s.coverage,
            certificate: s.certificate,
            claimed: s.claimed,
            evidence: s.evidence,
            of: FileNames::default(),
            leaves: FileNames::default(),
        }
    }
}

/// The attachments beside the one at `at`, by the names a signature may
/// have for them.
struct Beside<'a> {
    files: &'a [Attached<'a>],
    at: usize,
    /// What each looks like, with which it is and how its name reads;
    /// `None` where two look the same.
    looks: HashMap<String, Option<(usize, String)>>,
}

impl Files for Beside<'_> {
    fn named(&self, uri: Option<&str>) -> Option<(usize, &[u8])> {
        let file = match uri {
            // A name, wherever the signer kept it: the digest says whether
            // it is the same file.
            Some(uri) => {
                let name = uri.rsplit(['/', '\\']).next()?;
                let decoded = percent_encoding::percent_decode_str(name)
                    .decode_utf8()
                    .ok()?;
                self.only(&decoded).or_else(|| self.only(name))?
            }
            None => self.only(signed_name(self.files[self.at].name)?)?,
        };
        Some((file, self.files[file].bytes()?))
    }
}

impl<'a> Beside<'a> {
    fn new(files: &'a [Attached<'a>], at: usize) -> Self {
        let mut looks = HashMap::new();
        for (i, file) in files.iter().enumerate().filter(|(i, _)| *i != at) {
            let name = impersonation::file_name(file.name);
            looks
                .entry(name.look)
                .and_modify(|one| *one = None)
                .or_insert(Some((i, name.text)));
        }
        Self { files, at, looks }
    }
    /// The one attachment beside it called `name`, whatever can't be seen of
    /// either name. With another that looks the same, who reads that a
    /// signature is of `name` can't tell which it is. No other is tried, as
    /// what it is of would then not be what it says it is of.
    fn only(&self, name: &str) -> Option<usize> {
        let name = impersonation::file_name(name);
        let (file, text) = self.looks.get(&name.look)?.as_ref()?;
        (*text == name.text).then_some(*file)
    }
}

/// The name of the file `name` is the signature of: `a.pdf` for
/// `a.pdf.p7s`.
fn signed_name(name: &str) -> Option<&str> {
    let (stem, extension) = name.rsplit_once('.')?;
    let known = ["p7s", "p7m", "xades", "xsig", "xml"];
    (known.iter().any(|k| extension.eq_ignore_ascii_case(k)) && !stem.is_empty()).then_some(stem)
}

/// A CMS file as it came: DER, or its base64, with PEM's lines or not.
fn cms_bytes(bytes: &[u8]) -> Cow<'_, [u8]> {
    use base64::Engine as _;
    let text = || -> Option<Vec<u8>> {
        if bytes.first() == Some(&0x30) {
            return None;
        }
        let text: String = std::str::from_utf8(bytes)
            .ok()?
            .lines()
            .filter(|line| !line.starts_with("-----"))
            .flat_map(str::chars)
            .filter(|c| !c.is_ascii_whitespace())
            .collect();
        base64::engine::general_purpose::STANDARD.decode(text).ok()
    };
    text().map_or(Cow::Borrowed(bytes), Cow::Owned)
}

/// CAdES (EN 319 122-1): with what it signs inside, perhaps itself signed
/// the same way, or beside it.
fn cms(files: &[Attached<'_>], at: usize, bytes: &[u8], budget: &Budget) -> Read {
    let bytes = cms_bytes(bytes);
    match document::holds_content(&bytes, budget) {
        // Encrypted, or something else.
        None => Read::default(),
        Some(false) => detached(files, at, &bytes, budget).into(),
        Some(true) => {
            let mut found = Vec::new();
            unwrapped(&bytes, budget, &mut |signed| {
                let signers = document::signers(signed, None, budget).unwrap_or_default();
                found.extend(
                    signers
                        .into_iter()
                        .map(|s| Found::of_cms(s, Evidence::default(), 0)),
                );
            });
            Read {
                found,
                holds: Some(held_name(files[at].name)),
            }
        }
    }
}

/// What a CMS file has inside, through those in it that are CMS files
/// themselves; `each` is given every one.
fn unwrapped(bytes: &[u8], budget: &Budget, each: &mut dyn FnMut(&[u8])) -> Option<Vec<u8>> {
    let mut held: Option<Vec<u8>> = None;
    for _ in 0..MAX_NESTED {
        let current = held.as_deref().unwrap_or(bytes);
        let current = cms_bytes(current);
        if document::holds_content(&current, budget) != Some(true) {
            break;
        }
        each(&current);
        let next = document::content(&current, budget)?;
        held = Some(next);
    }
    held
}

/// The file in a CMS one, for opening it, and its name.
pub(super) fn held(name: &str, bytes: &[u8]) -> Option<(String, Vec<u8>)> {
    let content = unwrapped(&cms_bytes(bytes), &Budget::new(), &mut |_| {})?;
    Some((held_name(name), content))
}

/// `a.pdf` for `a.pdf.p7m.p7m`.
fn held_name(name: &str) -> String {
    let mut held = name;
    while let Some((stem, extension)) = held.rsplit_once('.')
        && !stem.is_empty()
        && ["p7m", "p7s"]
            .iter()
            .any(|k| extension.eq_ignore_ascii_case(k))
    {
        held = stem;
    }
    let clean = crate::sync::apart::clean_name(held);
    if held == name {
        // Not the attachment's own name, which it is kept beside.
        format!("content-{clean}")
    } else {
        clean
    }
}

/// A CMS signature on its own: of the attachment it is named after.
fn detached(files: &[Attached<'_>], at: usize, bytes: &[u8], budget: &Budget) -> Vec<Found> {
    let beside = Beside::new(files, at);
    let Some((file, content)) = beside.named(None) else {
        return vec![Found::unchecked(Unchecked::OtherFiles)];
    };
    let name = crate::sync::apart::clean_name(files[file].name);
    document::signers(bytes, Some(content), budget)
        .unwrap_or_default()
        .into_iter()
        .map(|s| Found {
            of: FileNames::from_iter([name.as_str()]),
            ..Found::of_cms(s, Evidence::default(), 0)
        })
        .collect()
}

fn pdf(file: &[u8], budget: &Budget) -> Vec<Found> {
    let signatures = pdf::signatures(file, budget);
    // Most PDFs: nothing else of them is read.
    if signatures.iter().all(|s| s.kind == pdf::Kind::Timestamp) {
        return Vec::new();
    }
    let signed = |s: &pdf::PdfSignature| {
        budget.read(file.len())?;
        s.signed(file)
    };
    let checked: Vec<Option<document::Signed>> = signatures
        .iter()
        .map(|s| match s.kind {
            pdf::Kind::Cms => Some(document::check(&s.contents, &signed(s)?, budget)),
            _ => None,
        })
        .collect();
    let any = checked
        .iter()
        .flatten()
        .any(|s| s.outcome == Outcome::Matches);
    let mut shared = Evidence::default();
    // Document timestamps: each over the file as it was, earlier signatures,
    // timestamps and validation data and all.
    let mut over: Vec<(usize, Stamps)> = Vec::new();
    // Nothing is looked for about one that doesn't match.
    let read = any.then(|| pdf_file::Pdf::open(file, budget)).flatten();
    if let Some(read) = &read {
        for s in signatures.iter().rev() {
            let (pdf::Kind::Timestamp, Some((_, _, end))) = (s.kind, s.range) else {
                continue;
            };
            let stamp =
                signed(s).and_then(|signed| document::timestamp(&s.contents, &signed, budget));
            let bit = shared.stamp(stamp, within(&over, s.place));
            over.push((end, bit));
        }
        for (kind, place, bytes) in read.security_store() {
            let within = within(&over, place);
            match kind {
                pdf_file::Kept::Certificate => shared.encoded(&bytes, within, budget),
                pdf_file::Kept::List => shared.answer(Answer::list(&bytes, budget), within),
                pdf_file::Kept::Answer => shared.answer(Answer::ocsp(&bytes, budget), within),
            }
        }
    }
    signatures
        .iter()
        .zip(checked)
        .filter(|(s, _)| s.kind != pdf::Kind::Timestamp)
        .map(|(s, cms)| {
            let Some(cms) = cms else {
                return Found::unchecked(match s.kind {
                    pdf::Kind::Other => Unchecked::Unsupported,
                    _ => Unchecked::Damaged,
                });
            };
            if cms.outcome == Outcome::Matches && read.is_none() {
                return Found::unchecked(Unchecked::Ambiguous);
            }
            let mut found = Found::of_cms(cms, shared.clone(), within(&over, s.place));
            found.claimed = found.claimed.or(s.claimed);
            if found.integrity == Integrity::Intact && !s.to_the_end(file) {
                found.coverage = Coverage::AddedTo;
            }
            found
        })
        .collect()
}

/// The document timestamps, each with where what it is of ends, that are
/// over what ends at `place`.
fn within(over: &[(usize, Stamps)], place: usize) -> Stamps {
    over.iter()
        .filter(|(end, _)| place <= *end)
        .map(|(_, bit)| bit)
        .sum()
}

pub(super) fn integrity(outcome: Outcome) -> Integrity {
    match outcome {
        Outcome::Matches => Integrity::Intact,
        Outcome::Differs => Integrity::Altered,
        Outcome::Weak => Integrity::Unchecked(Unchecked::Weak),
        Outcome::Unsupported => Integrity::Unchecked(Unchecked::Unsupported),
        Outcome::Damaged => Integrity::Unchecked(Unchecked::Damaged),
        Outcome::NoCertificate => Integrity::Unchecked(Unchecked::NoCertificate),
    }
}

impl Found {
    pub(super) fn unchecked(why: Unchecked) -> Self {
        Self {
            integrity: Integrity::Unchecked(why),
            coverage: Coverage::Unknown,
            certificate: None,
            claimed: None,
            evidence: Evidence::default(),
            of: FileNames::default(),
            leaves: FileNames::default(),
        }
    }
}
