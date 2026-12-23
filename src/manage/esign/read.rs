//! The signatures of a message's attachments, by the kind of file each is:
//! a PDF, an XML file, a container (`asic`), a CMS file with what it signs
//! inside (`.p7m`), or a signature on its own (`.p7s`, XAdES) of another of
//! the attachments.
use super::xmldsig::{self, Files, XmlSignature};
use super::{Coverage, Found, Integrity, Later, Unchecked, asic, pdf, pdf_changes, pdf_file, xml};
use crate::manage::smime::document::{self, Outcome};
use crate::manage::smime::evidence::{Answer, Evidence, Stamps};
use openssl::x509::X509;
use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};

/// The largest file looked at.
pub(super) const MAX_FILE: usize = 100 << 20;
/// The most bytes a PDF's signatures are checked over together, each being
/// over nearly the whole file, or a detached signature is tried on.
const MAX_WORK: usize = 1 << 30;
/// How many CMS files may be in each other (`.pdf.p7m.p7m`).
const MAX_NESTED: usize = 4;

/// An attachment, read when it is first needed.
pub(super) struct Attached<'a> {
    pub name: &'a str,
    pub mime: &'a str,
    load: Box<dyn Fn() -> Option<Vec<u8>> + 'a>,
    bytes: OnceCell<Vec<u8>>,
}

impl<'a> Attached<'a> {
    pub fn new(name: &'a str, mime: &'a str, load: impl Fn() -> Option<Vec<u8>> + 'a) -> Self {
        Self {
            name,
            mime,
            load: Box::new(load),
            bytes: OnceCell::new(),
        }
    }
    /// Its content; nothing where it can't be read or is too large.
    fn bytes(&self) -> &[u8] {
        self.bytes.get_or_init(|| {
            (self.load)()
                .filter(|b| b.len() <= MAX_FILE)
                .unwrap_or_default()
        })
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

/// Reads and checks the signatures of the attachment at `at`; none for one
/// without.
pub(super) fn read(files: &[Attached<'_>], at: usize) -> Read {
    let file = &files[at];
    match kind(file.mime, file.name) {
        None => Read::default(),
        Some(Kind::Container) if file.bytes().is_empty() => Read::default(),
        Some(Kind::Container) => asic::signatures(file.bytes()),
        Some(Kind::Cms) => cms(files, at),
        Some(Kind::Document) if pdf::is_pdf(file.bytes()) => pdf(file.bytes()).into(),
        Some(Kind::Document) => xml(files, at).into(),
    }
}

fn xml(files: &[Attached<'_>], at: usize) -> Vec<Found> {
    let Some(text) = xml::text_of(files[at].bytes(), xml::ATTACHMENT) else {
        return Vec::new();
    };
    if !xmldsig::may_be_signed(&text) {
        return Vec::new();
    }
    let Some(doc) = xml::parse(&text, xml::ATTACHMENT) else {
        // It says it is signed, and can't be read safely (a DTD, or past the
        // limits).
        return vec![Found::unchecked(Unchecked::Unsupported)];
    };
    let beside = Beside { files, at };
    xmldsig::signatures(&doc, &beside)
        .into_iter()
        .map(|s| {
            let of = s
                .files
                .iter()
                .map(|i| crate::sync::apart::clean_name(files[*i].name))
                .collect();
            Found {
                of,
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
            of: Vec::new(),
            leaves: Vec::new(),
        }
    }
}

/// The attachments beside the one at `at`, by the names a signature may
/// have for them.
struct Beside<'a> {
    files: &'a [Attached<'a>],
    at: usize,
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
                self.others()
                    .find(|i| [&*decoded, name].contains(&self.files[*i].name))?
            }
            None => {
                let mut others = self.others();
                let named = signed_name(self.files[self.at].name);
                match self.others().find(|i| named == Some(self.files[*i].name)) {
                    Some(named) => named,
                    None => others.next().filter(|_| others.next().is_none())?,
                }
            }
        };
        Some((file, self.files[file].bytes()))
    }
}

impl Beside<'_> {
    fn others(&self) -> impl Iterator<Item = usize> {
        let at = self.at;
        (0..self.files.len()).filter(move |i| *i != at)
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
fn cms(files: &[Attached<'_>], at: usize) -> Read {
    let bytes = cms_bytes(files[at].bytes());
    match document::holds_content(&bytes) {
        // Encrypted, or something else.
        None => Read::default(),
        Some(false) => detached(files, at, &bytes).into(),
        Some(true) => {
            let mut found = Vec::new();
            unwrapped(&bytes, &mut |signed| {
                let signers = document::signers(signed, None).unwrap_or_default();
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
fn unwrapped(bytes: &[u8], each: &mut dyn FnMut(&[u8])) -> Option<Vec<u8>> {
    let mut held: Option<Vec<u8>> = None;
    for _ in 0..MAX_NESTED {
        let current = held.as_deref().unwrap_or(bytes);
        let current = cms_bytes(current);
        if document::holds_content(&current) != Some(true) {
            break;
        }
        each(&current);
        let next = document::content(&current)?;
        held = Some(next);
    }
    held
}

/// The file in a CMS one, for opening it, and its name.
pub(super) fn held(name: &str, bytes: &[u8]) -> Option<(String, Vec<u8>)> {
    let content = unwrapped(&cms_bytes(bytes), &mut |_| {})?;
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

/// A CMS signature on its own: of the attachment it is named after, or
/// whichever it matches.
fn detached(files: &[Attached<'_>], at: usize, bytes: &[u8]) -> Vec<Found> {
    let beside = Beside { files, at };
    let named = signed_name(files[at].name);
    let is_named = |i: usize| named.is_some_and(|n| n.eq_ignore_ascii_case(files[i].name));
    let mut candidates: Vec<usize> = beside.others().collect();
    candidates.sort_by_key(|i| !is_named(*i));
    let mut work = MAX_WORK;
    let mut first: Option<Vec<Found>> = None;
    for i in candidates {
        let content = files[i].bytes();
        let of = |signers: Vec<document::Signed>| -> Vec<Found> {
            let name = crate::sync::apart::clean_name(files[i].name);
            signers
                .into_iter()
                .map(|s| Found {
                    of: vec![name.clone()],
                    ..Found::of_cms(s, Evidence::default(), 0)
                })
                .collect()
        };
        let signers = document::signers(bytes, Some(content)).unwrap_or_default();
        let done = content.len().saturating_mul(signers.len());
        // One that can't be checked can't be of any file sooner than the
        // one it is named after.
        if signers.iter().any(|s| s.outcome == Outcome::Matches) {
            return of(signers);
        }
        if is_named(i) {
            first = Some(of(signers));
        }
        let Some(left) = work.checked_sub(done) else {
            break;
        };
        work = left;
    }
    first.unwrap_or_else(|| vec![Found::unchecked(Unchecked::OtherFiles)])
}

fn pdf(file: &[u8]) -> Vec<Found> {
    let signatures = pdf::signatures(file);
    let mut work = MAX_WORK;
    let mut afford = || match work.checked_sub(file.len()) {
        Some(left) => {
            work = left;
            true
        }
        None => false,
    };
    let mut shared = Evidence::default();
    // Document timestamps: each over the file as it was, earlier signatures,
    // timestamps and validation data and all.
    let mut over: Vec<(usize, Stamps)> = Vec::new();
    for s in signatures
        .iter()
        .rev()
        .filter(|s| s.kind == pdf::Kind::Timestamp)
    {
        let Some((_, _, end)) = s.range.filter(|_| afford()) else {
            continue;
        };
        let read = s
            .signed(file)
            .and_then(|signed| document::timestamp(&s.contents, &signed));
        let bit = shared.stamp(read, within(&over, s.place));
        over.push((end, bit));
    }
    // Validation data as each document timestamp found it, and as it is.
    let mut seen = HashSet::new();
    let started = std::time::Instant::now();
    for end in over
        .iter()
        .map(|(end, _)| *end)
        .chain([file.len()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .rev()
        .take_while(|_| started.elapsed() < pdf_changes::MAX_TIME)
    {
        let Some(pdf) = pdf_file::Pdf::open(&file[..end]) else {
            continue;
        };
        for (kind, place, bytes) in pdf.security_store(&mut seen) {
            let within = within(&over, place);
            match kind {
                pdf_file::Kept::Certificate => {
                    if let Ok(certificate) = X509::from_der(&bytes) {
                        shared.certificate(certificate, within);
                    }
                }
                pdf_file::Kept::List => shared.answer(Answer::list(&bytes), within),
                pdf_file::Kept::Answer => shared.answer(Answer::ocsp(&bytes), within),
            }
        }
    }
    let mut found: Vec<Option<Found>> = signatures
        .iter()
        .map(|s| {
            if s.kind == pdf::Kind::Timestamp {
                return None;
            }
            if s.kind == pdf::Kind::Other || !afford() {
                return Some(Found::unchecked(Unchecked::Unsupported));
            }
            let Some(signed) = s.signed(file) else {
                return Some(Found::unchecked(Unchecked::Damaged));
            };
            let cms = document::check(&s.contents, &signed);
            let mut found = Found::of_cms(cms, shared.clone(), within(&over, s.place));
            found.claimed = found.claimed.or(s.claimed);
            Some(found)
        })
        .collect();
    // What a later signature is of, and what came after an earlier one, is
    // told from the ones that match.
    let sound: Vec<bool> = signatures
        .iter()
        .zip(&found)
        .map(|(s, found)| match found {
            Some(found) => found.integrity == Integrity::Intact,
            None => over
                .iter()
                .any(|(end, bit)| *bit != 0 && s.range.is_some_and(|(_, _, e)| e == *end)),
        })
        .collect();
    let earlier: Vec<usize> = signatures
        .iter()
        .zip(&sound)
        .filter(|(s, sound)| **sound && !s.to_the_end(file))
        .filter_map(|(s, _)| Some(s.range?.2))
        .collect();
    let history = earlier
        .iter()
        .min()
        .and_then(|first| pdf_changes::History::of(file, *first, &signatures, &sound));
    for (s, found) in signatures.iter().zip(&mut found) {
        if let Some(found) = found
            && found.integrity == Integrity::Intact
            && !s.to_the_end(file)
        {
            let later = s
                .range
                .and_then(|(_, _, end)| history.as_ref()?.after(file, s, end));
            found.coverage = Coverage::AddedTo(later.unwrap_or(Later {
                other: true,
                ..Later::default()
            }));
        }
    }
    found.into_iter().flatten().collect()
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
            of: Vec::new(),
            leaves: Vec::new(),
        }
    }
}
