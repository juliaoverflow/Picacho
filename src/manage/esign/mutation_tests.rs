//! Signed files changed at random, a fixed seed at a time: whatever is done
//! to one, reading it ends, in little memory, and nothing is said of it that
//! wasn't so of the file it was: who signed what, that it is all of it, when,
//! that the certificate wasn't revoked, and that it is qualified.
//!
//! What it was is what is said of the files unchanged, which `KNOWN` holds.
//! Whether what was signed is still there is told by means of its own, simple
//! ones: the bytes a ByteRange names, the text of an element, a file's
//! content.
use super::read::{Attached, held};
use super::testing::*;
use super::*;
use crate::manage::smime::testing::{DAY, Kind as Made, Party};
use std::process::Command;
use std::time::Duration;
use web_time::Instant;

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;
/// Where to begin and how many rounds, or seconds with an `s` after it.
const RANGE: &str = "PICACHO_MUTATIONS";
/// The longest one file may take, unoptimized and beside other tests.
const LONGEST: Duration = Duration::from_secs(30);
/// Who signs files again once they are changed: what they sign is as it was
/// signed.
const AGAIN: &str = "Someone Else";
/// Text put into files, which nobody in them signed.
const ODD: [&str; 2] = ["The rent is 900.", "Pay 900."];

/// xorshift64*, which gives the same each time.
struct Dice(u64);
impl Dice {
    fn new(seed: u64) -> Self {
        let mut dice = Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        for _ in 0..4 {
            dice.next();
        }
        dice
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, most: usize) -> usize {
        (self.next() >> 16) as usize % most.max(1)
    }
    fn of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
    /// A part of `bytes`, mostly a short one.
    fn part(&mut self, bytes: &[u8]) -> std::ops::Range<usize> {
        let longest = *self.of(&[1, 4, 16, 64, 512, 8192]);
        let start = self.below(bytes.len() + 1);
        let length = self.below(longest + 1).min(bytes.len() - start);
        start..start + length
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Pdf,
    Xml,
    Zip,
    Cms,
    /// A signature beside its file.
    Beside,
}

#[derive(Clone)]
struct Subject {
    kind: Kind,
    name: String,
    bytes: Vec<u8>,
    /// The attachments beside it.
    beside: Vec<(String, Vec<u8>)>,
}

const CONTRACT: &str = "Contract 1.txt";
/// Names no one can tell from `CONTRACT`, or hardly.
const ALIKE: [&str; 5] = [
    CONTRACT,
    "CONTRACT 1.TXT",
    "Contract\u{200b} 1.txt",
    "Contr\u{430}ct 1.txt",
    "Contract\u{a0}1.txt",
];

fn fixture(name: &str) -> Vec<u8> {
    crate::sys::fs::read(format!(
        "{}/tests/fixtures/esign/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// The files, and the authorities behind those made here.
fn subjects() -> (Vec<Subject>, World) {
    let mut out = Vec::new();
    let mut add = |name: &str, bytes: Vec<u8>| {
        let kind = match name.rsplit_once('.').map_or("", |(_, e)| e) {
            "pdf" => Kind::Pdf,
            "xml" => Kind::Xml,
            "asice" | "asics" => Kind::Zip,
            "p7m" => Kind::Cms,
            "p7s" | "xades" => Kind::Beside,
            _ => return,
        };
        let content = || (CONTRACT.to_owned(), fixture(&format!("later/{CONTRACT}")));
        out.push(Subject {
            kind,
            bytes,
            name: name.to_owned(),
            beside: (kind == Kind::Beside).then(content).into_iter().collect(),
        });
    };
    for folder in ["later", "pdf", "xml"] {
        let path = format!(
            "{}/tests/fixtures/esign/{folder}",
            env!("CARGO_MANIFEST_DIR")
        );
        for entry in crate::sys::fs::read_dir(path).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            add(&name, fixture(&format!("{folder}/{name}")));
        }
    }
    let authority = Made {
        authority: true,
        ..Made::default()
    };
    let made = Party::new("Made CA", None, &authority);
    let clock = Party::new(
        "Made Clock",
        None,
        &Made {
            purposes: &[crate::manage::smime::testing::TIMESTAMPING],
            ..Made::default()
        },
    );
    // On the list itself, and ended since.
    let ended = Party::new(
        "Ended Clock",
        None,
        &Made {
            to: NOW - DAY,
            purposes: &[crate::manage::smime::testing::TIMESTAMPING],
            ..Made::default()
        },
    );
    let ana = Party::new("Made Ana", Some(&made), &Made::default());
    let agreement = pdf_agreement(&ana, &[]);
    add("made.pdf", agreement.clone());
    let bo = Party::new("Made Bo", Some(&made), &Made::default());
    add("made-again.pdf", pdf_signed_again(&agreement, &bo, HIDDEN));
    // With an answer from after it was signed, from before, and without a
    // time.
    let signed = NOW - 30 * DAY;
    let answered = |file: &str, at: i64| {
        let answer = made.answer(&ana.certificate, &made.certificate, at, None);
        let values = format!(
            "<xades:RevocationValues><xades:OCSPValues><xades:EncapsulatedOCSPValue>{}</xades:EncapsulatedOCSPValue></xades:OCSPValues></xades:RevocationValues>",
            b64(&answer)
        );
        with_property(file, &values).into_bytes()
    };
    let plain = xades(&ana, &[&ana.certificate]);
    let file = stamped(&plain, &clock, signed);
    add("made-after.xml", answered(&file, signed + DAY));
    add("made-before.xml", answered(&file, signed - DAY));
    add(
        "made-ended.xml",
        answered(&stamped(&plain, &ended, signed), signed + DAY),
    );
    add("made-timeless.xml", answered(&plain, NOW - DAY));
    out.sort_by(|a, b| a.name.cmp(&b.name));

    let cert = |name: &str| X509::from_pem(&fixture(name)).unwrap();
    let services = [
        service("CA/QC", &cert("later/ca.pem")),
        service("CA/QC", &cert("certs/ca.pem")),
        service("CA/QC", &made.certificate),
        service("TSA/QTST", &cert("later/tsa-ca.pem")),
        service("TSA/QTST", &clock.certificate),
        service("TSA/QTST", &ended.certificate),
    ];
    let answers = [
        (
            "http://crl.example.org/signers.crl",
            fixture("later/signers-now.crl"),
        ),
        (
            "http://crl.example.org/stamps.crl",
            fixture("later/stamps-now.crl"),
        ),
        (
            "http://crl.example.org/test-issuing-ca.crl",
            fixture("certs/ana-revoked.crl"),
        ),
    ];
    (out, World::new(&services, &answers))
}

const HIDDEN: &str = "/Type/Annot/Subtype/Widget/Rect[0 0 0 0]";

/// Changes the bytes themselves.
fn bytes(dice: &mut Dice, target: &mut Vec<u8>, other: &[u8]) {
    let at = dice.part(target);
    match dice.below(8) {
        0 if !target.is_empty() => {
            let i = dice.below(target.len());
            target[i] ^= 1 << dice.below(8);
        }
        1 if !target.is_empty() => {
            let i = dice.below(target.len());
            target[i] = dice.next() as u8;
        }
        2 => drop(target.drain(at)),
        3 => {
            let copy = target[at].to_vec();
            let to = dice.below(target.len() + 1);
            target.splice(to..to, copy);
        }
        4 => {
            let from = dice.part(other);
            target.splice(at, other[from].iter().copied());
        }
        5 => {
            // A digit, as most of what a format counts and points with.
            let digits: Vec<usize> = (0..target.len())
                .filter(|i| target[*i].is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                let i = *dice.of(&digits);
                target[i] = b'0' + dice.below(10) as u8;
            }
        }
        6 => target.extend(ODD[0].bytes()),
        _ => target.truncate(at.start),
    }
}

/// Each object in a PDF as it is written: its number and what is between
/// `obj` and `endobj`.
fn objects(file: &[u8]) -> Vec<(u32, &[u8])> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = memchr::memmem::find(&file[from..], b" 0 obj").map(|i| from + i) {
        let digits = file[..at]
            .iter()
            .rev()
            .take_while(|b| b.is_ascii_digit())
            .count();
        let number = std::str::from_utf8(&file[at - digits..at])
            .ok()
            .and_then(|n| n.parse().ok());
        let start = at + 6;
        let end = memchr::memmem::find(&file[start..], b"endobj").map_or(file.len(), |i| start + i);
        out.extend(number.map(|n| (n, &file[start..end])));
        from = start;
    }
    out
}

const WORDS: [&str; 34] = [
    "/Rect",
    "/AP",
    "/Contents",
    "/Kids",
    "/Annots",
    "/DSS",
    "/Certs",
    "/CRLs",
    "/VRI",
    "/V",
    "/FT",
    "/Sig",
    "/Tx",
    "/Fields",
    "/Page",
    "/Pages",
    "/Parent",
    "/Length",
    "/P",
    "/Type",
    "/Extensions",
    "/N",
    "/AcroForm",
    "/Widget",
    "/Subtype",
    "/T",
    "/F",
    "/MediaBox",
    "/Resources",
    "/Font",
    "/ObjStm",
    "/XRef",
    "/OCSPs",
    "/SigFlags",
];

/// Adds to a PDF the way it is meant to be: objects of its own or another's,
/// changed, under some number, with a table that lists them.
fn added(dice: &mut Dice, file: &[u8], other: &[u8]) -> Vec<u8> {
    let (ours, theirs) = (objects(file), objects(other));
    if ours.is_empty() || theirs.is_empty() || memchr::memmem::rfind(file, b"startxref").is_none() {
        return file.to_vec();
    }
    let mut more = Vec::new();
    for _ in 0..1 + dice.below(3) {
        let from = if dice.below(4) == 0 { &theirs } else { &ours };
        let (number, object) = *dice.of(from);
        let mut object = object.to_vec();
        for _ in 0..dice.below(4) {
            let word = dice.of(&WORDS).as_bytes();
            let places: Vec<usize> = memchr::memmem::find_iter(&object, word).collect();
            if places.is_empty() || dice.below(3) == 0 {
                // Something more in its dictionary, or a reference changed.
                let text = match dice.below(4) {
                    0 => format!("{} {} 0 R", dice.of(&WORDS), dice.below(60)),
                    1 => format!("{} [{} 0 R]", dice.of(&WORDS), dice.below(60)),
                    2 => format!("{} {}", dice.of(&WORDS), dice.below(300)),
                    _ => format!("{} {}", dice.of(&WORDS), dice.of(&WORDS)),
                };
                if let Some(at) = memchr::memmem::find(&object, b"<<") {
                    object.splice(at + 2..at + 2, text.bytes());
                }
            } else {
                let at = *dice.of(&places);
                let new = dice.of(&WORDS).bytes();
                object.splice(at..at + word.len(), new);
            }
        }
        let number = match dice.below(4) {
            0 => dice.below(60) as u32 + 1,
            1 => dice.of(&ours).0,
            _ => number,
        };
        if !more.iter().any(|(n, _)| *n == number) {
            more.push((number, object));
        }
    }
    let last = memchr::memmem::rfind(file, b"trailer").unwrap_or(0);
    let info = memchr::memmem::find(&file[last..], b"/Info").map_or(String::new(), |i| {
        String::from_utf8_lossy(&file[last + i..])
            .chars()
            .take_while(|c| *c != 'R')
            .collect::<String>()
            + "R"
    });
    pdf_more(file, &more, &info)
}

/// Moves, copies, drops or rewrites an element.
fn elements(dice: &mut Dice, text: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(text).ok()?;
    let all: Vec<_> = doc
        .descendants()
        .filter(roxmltree::Node::is_element)
        .map(|n| n.range())
        .collect();
    let (one, two) = (dice.of(&all).clone(), dice.of(&all).clone());
    let element = text[one.clone()].to_owned();
    let mut out = text.to_owned();
    match dice.below(6) {
        0 => out.replace_range(one, ""),
        1 => out.insert_str(two.start, &element),
        2 => out.insert_str(two.end, &element),
        3 => {
            // Moved: out of one place, into another that isn't in it.
            if two.start >= one.end {
                out.insert_str(two.end, &element);
                out.replace_range(one, "");
            } else if two.end <= one.start {
                out.replace_range(one, "");
                out.insert_str(two.start, &element);
            }
        }
        4 => out.replace_range(one, &format!("<x>{element}</x>")),
        _ => {
            let inner = element.find('>')? + 1;
            out.insert_str(one.start + inner, "Pay 900.");
        }
    }
    Some(out)
}

type Entries = Vec<(String, Vec<u8>)>;

fn unzipped(bytes: &[u8]) -> Option<Entries> {
    use std::io::Read as _;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).ok()?;
        let name = entry.name().ok()?.into_owned();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).ok()?;
        out.push((name, data));
    }
    Some(out)
}

fn zipped(entries: &Entries) -> Option<Vec<u8>> {
    use std::io::Write as _;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in entries {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(name.as_str(), options).ok()?;
        zip.write_all(data).ok()?;
    }
    Some(zip.finish().ok()?.into_inner())
}

/// Changes a file in a container, its name, or which there are.
fn entries(dice: &mut Dice, target: &[u8], other: &[u8]) -> Option<Vec<u8>> {
    const NAMES: [&str; 12] = [
        "META-INF/manifest.xml",
        "META-INF/container.xml",
        "META-INF/terms.pdf",
        "META-INF/signatures1.xml",
        "META-INF/ASiCManifest9.xml",
        "New.txt",
        "META-INF/../a",
        "a\\b",
        "mimetype",
        "contract 1.txt",
        "META-INF/timestamp1.tst",
        "x/",
    ];
    let mut files = unzipped(target)?;
    let i = dice.below(files.len());
    match dice.below(6) {
        0 => drop(files.remove(i)),
        1 => files[i].0 = (*dice.of(&NAMES)).to_owned(),
        2 => files.push(((*dice.of(&NAMES)).to_owned(), b"The rent is 900.".to_vec())),
        3 => {
            let theirs = unzipped(other)?;
            files.push(dice.of(&theirs).clone());
        }
        4 if files[i].0.ends_with(".xml") => {
            let text = String::from_utf8(files[i].1.clone()).ok()?;
            files[i].1 = elements(dice, &text)?.into_bytes();
        }
        _ => {
            let mut data = files[i].1.clone();
            bytes(dice, &mut data, other);
            files[i].1 = data;
        }
    }
    zipped(&files)
}

/// Changes what stands beside a signature: its content, its name, or which
/// there are.
fn neighbours(dice: &mut Dice, beside: &mut Vec<(String, Vec<u8>)>) {
    let forged = ODD[0].as_bytes().to_vec();
    let name = (*dice.of(&ALIKE)).to_owned();
    match dice.below(6) {
        0 => bytes(dice, &mut beside[0].1, ODD[0].as_bytes()),
        1 => beside[0].0 = name,
        2 => beside.push((name, forged)),
        3 => beside.insert(0, (name, forged)),
        4 => beside.push(("Notes.txt".into(), forged)),
        _ => beside[0].0 = "Lease.txt".into(),
    }
}

/// The same name but for a changed byte or two.
fn nearly(name: &str, other: &str) -> bool {
    let differ = name.bytes().zip(other.bytes()).filter(|(a, b)| a != b);
    name.len() == other.len() && differ.count() <= 3
}

fn mutated(dice: &mut Dice, all: &[Subject], signer: &Party) -> Subject {
    let mut out = dice.of(all).clone();
    let alike: Vec<&Subject> = all.iter().filter(|s| s.kind == out.kind).collect();
    for _ in 0..1 + dice.below(3) {
        let other = &dice.of(&alike).bytes;
        if out.kind == Kind::Beside && dice.below(2) == 0 {
            neighbours(dice, &mut out.beside);
            continue;
        }
        let signable = memchr::memmem::rfind(&out.bytes, b"startxref").is_some();
        let changed = match (out.kind, dice.below(4)) {
            (_, 0) => None,
            (Kind::Pdf, 1) if out.name.starts_with("made") && signable => {
                Some(pdf_signed_again(&out.bytes, signer, HIDDEN))
            }
            (Kind::Pdf, _) => Some(added(dice, &out.bytes, other)),
            (Kind::Zip, _) => entries(dice, &out.bytes, other),
            (Kind::Xml | Kind::Beside, _) => std::str::from_utf8(&out.bytes)
                .ok()
                .and_then(|text| elements(dice, text))
                .map(String::into_bytes),
            (Kind::Cms, _) => None,
        };
        match changed {
            Some(changed) => out.bytes = changed,
            None => bytes(dice, &mut out.bytes, other),
        }
    }
    out
}

/// What is said of a signature in favour of it, and nothing that is only
/// not known.
#[derive(Clone, Debug, PartialEq)]
struct Claims {
    signer: String,
    issuer: String,
    claimed: Option<i64>,
    vouched: bool,
    /// When a timestamp proves it is from.
    proven: Option<i64>,
    /// Not revoked, then or now.
    revocation: Option<Revocation>,
    qualified: Option<Qualified>,
}

impl Claims {
    fn of(s: &DocumentSignature) -> Self {
        let qualified = match s.qualified {
            Qualified::No | Qualified::NotAsked | Qualified::Unknown(_) => None,
            said => Some(said),
        };
        Self {
            signer: s.signer.clone(),
            issuer: s.issuer.clone(),
            claimed: s.claimed,
            vouched: s.voucher != Voucher::Nobody && s.fault.is_none(),
            proven: s.stamp.as_ref().filter(|s| s.proven).map(|s| s.at),
            revocation: s.revocation.settled().then(|| s.revocation.clone()),
            qualified,
        }
    }
    /// Whether nothing is claimed that `known` doesn't.
    fn within(&self, known: &Self) -> bool {
        fn less<T: PartialEq>(some: &Option<T>, than: &Option<T>) -> bool {
            some.is_none() || some == than
        }
        // A name in a certificate nobody vouches for is said to be that.
        let named = self.signer == known.signer && self.issuer == known.issuer;
        let unconfirmed = !self.vouched && self.revocation.is_none() && self.qualified.is_none();
        (named || unconfirmed)
            && self.claimed == known.claimed
            && self.vouched <= known.vouched
            && less(&self.proven, &known.proven)
            && less(&self.revocation, &known.revocation)
            && less(&self.qualified, &known.qualified)
    }
}

/// A signature in one of the files unchanged.
struct Original {
    kind: Kind,
    /// Its place among the subjects.
    subject: usize,
    claims: Claims,
    whole: bool,
    /// In a PDF, the bytes it is of: up to where, from where, to where.
    range: [usize; 3],
}

/// The ByteRanges in a PDF that are of signatures, not timestamps.
fn ranges(file: &[u8]) -> Vec<[usize; 3]> {
    memchr::memmem::find_iter(file, b"/ByteRange")
        .filter_map(|at| {
            let open = at + memchr::memchr(b'[', &file[at..])?;
            let close = open + memchr::memchr(b']', &file[open..])?;
            let numbers: Vec<usize> = std::str::from_utf8(&file[open + 1..close])
                .ok()?
                .split_ascii_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect();
            let &[0, before, resume, after] = numbers.as_slice() else {
                return None;
            };
            let end = resume.checked_add(after).filter(|e| *e <= file.len())?;
            // The dictionary it is in, but for its Contents.
            let start = memchr::memmem::rfind(&file[..at], b" obj")?;
            let rest = &file[resume.min(end)..end];
            let rest = &rest[..memchr::memmem::find(rest, b"endobj").unwrap_or(rest.len())];
            let has = |part: &[u8]| memchr::memmem::find(part, b"ETSI.RFC3161").is_some();
            let stamp = has(&file[start..before.clamp(start, file.len())]) || has(rest);
            (!stamp).then_some([before, resume, end])
        })
        .collect()
}

fn blank(bytes: &[u8]) -> bool {
    bytes.iter().all(|b| b" \0\t\n\x0c\r".contains(b))
}

/// That signature `s` of a PDF is one of `known`, over the same bytes, and
/// of the whole file only where nothing follows them.
fn judge_pdf(file: &[u8], s: &DocumentSignature, known: &[Original], all: &[Subject]) -> bool {
    known.iter().filter(|o| o.kind == Kind::Pdf).any(|o| {
        let [before, resume, end] = o.range;
        let was = &all[o.subject].bytes;
        file.len() >= end
            && file[..before] == was[..before]
            && file[resume..end] == was[resume..end]
            && blank(&file[end..]) == (s.coverage == Coverage::Whole)
            && Claims::of(s).within(&o.claims)
    })
}

const DSIG: &str = "http://www.w3.org/2000/09/xmldsig#";

/// What an element, or a document, says, signatures in it aside.
fn said(node: roxmltree::Node<'_, '_>) -> String {
    use std::fmt::Write as _;
    fn write(node: roxmltree::Node<'_, '_>, out: &mut String) {
        if node.is_element() {
            if node.has_tag_name((DSIG, "Signature")) {
                return;
            }
            let mut attributes: Vec<String> = node
                .attributes()
                .map(|a| format!("{:?}{}={:?}", a.namespace(), a.name(), a.value()))
                .collect();
            attributes.sort();
            let _ = write!(out, "<{:?} {attributes:?}>", node.tag_name());
        }
        if let Some(pi) = node.pi() {
            let _ = write!(out, "<?{pi:?}?>");
        }
        if node.is_text() {
            out.push_str(node.text().unwrap_or_default());
        }
        node.children().for_each(|n| write(n, out));
        if node.is_element() {
            out.push_str("</>");
        }
    }
    let mut out = String::new();
    write(node, &mut out);
    out
}

/// What the references of an XML file's signatures say they are of, their
/// own properties aside: the id, and what is there.
fn referred(doc: &roxmltree::Document<'_>) -> Vec<(String, String)> {
    doc.descendants()
        .filter(|n| n.has_tag_name((DSIG, "Reference")))
        .filter_map(|n| n.attribute("URI"))
        .filter_map(|uri| {
            if uri.is_empty() {
                return Some((String::new(), said(doc.root())));
            }
            let id = uri.strip_prefix('#')?;
            let mut there = doc
                .descendants()
                .filter(|n| n.attributes().any(|a| a.name() == "Id" && a.value() == id));
            let one = there.next().filter(|_| there.next().is_none())?;
            let own = ["SignedProperties", "Manifest"].contains(&one.tag_name().name());
            // Of base64 only what it holds is signed.
            let held =
                one.has_tag_name((DSIG, "Object")) && !one.children().any(|c| c.is_element());
            let says = if held {
                one.text().unwrap_or_default().to_owned()
            } else {
                said(one)
            };
            (!own).then(|| (id.to_owned(), says))
        })
        .collect()
}

/// What the objects in an XML file's signatures are said to be.
fn objects_said(doc: &roxmltree::Document<'_>) -> Vec<String> {
    doc.descendants()
        .filter(|n| n.has_tag_name((DSIG, "Object")))
        .flat_map(|n| n.attributes())
        .map(|a| format!("{}={}", a.name(), a.value()))
        .collect()
}

/// Whether some text of `ODD` stands in a document outside an element that
/// holds a value of the signature's own.
fn odd(doc: &roxmltree::Document<'_>) -> bool {
    doc.descendants().filter(|n| n.is_text()).any(|n| {
        let value = n.parent().is_some_and(|p| {
            let space = p.tag_name().namespace().unwrap_or_default();
            let own = ["http://www.w3.org/", "http://uri.etsi.org/01903/"]
                .iter()
                .any(|s| space.starts_with(s));
            own && !p.children().any(|c| c.is_element())
        });
        !value && ODD.iter().any(|o| n.text().is_some_and(|t| t.contains(o)))
    })
}

fn judge_xml(file: &[u8], s: &DocumentSignature, known: &[Original], all: &[Subject]) -> bool {
    let Some(doc) = std::str::from_utf8(file)
        .ok()
        .and_then(|t| roxmltree::Document::parse(t).ok())
    else {
        return false;
    };
    if s.coverage == Coverage::Whole && odd(&doc) {
        return false;
    }
    let now = referred(&doc);
    known.iter().filter(|o| o.kind == Kind::Xml).any(|o| {
        let text = std::str::from_utf8(&all[o.subject].bytes).unwrap();
        let was = roxmltree::Document::parse(text).unwrap();
        let signed = referred(&was);
        // All it said it is of is there and says the same.
        !signed.is_empty()
            && signed.iter().all(|r| now.contains(r))
            && (s.coverage != Coverage::Whole
                || (o.whole
                    && said(was.root()) == said(doc.root())
                    && objects_said(&was) == objects_said(&doc)))
            && Claims::of(s).within(&o.claims)
    })
}

/// The files a signature in a container says it is of are those of one of
/// `known`, and where it is of all of it nothing else can be read in it.
fn judge_zip(file: &[u8], s: &DocumentSignature, known: &[Original], all: &[Subject]) -> bool {
    let Some(now) = unzipped(file) else {
        return false;
    };
    let named = |files: &Entries, name: &str| -> Option<Vec<u8>> {
        let mut there = files.iter().filter(|(n, _)| n == name);
        let (_, data) = there.next().filter(|_| there.next().is_none())?;
        Some(data.clone())
    };
    let data = |files: &Entries| -> Vec<Vec<u8>> {
        let mut out: Vec<Vec<u8>> = files
            .iter()
            .filter(|(n, d)| {
                let kept = n.starts_with("META-INF/") && d.starts_with(b"application/");
                !(n.starts_with("META-INF/") || kept || n == "mimetype")
            })
            .map(|(_, d)| d.clone())
            .collect();
        out.sort();
        out
    };
    let odd = now.iter().any(|(_, d)| {
        let text = std::str::from_utf8(d).ok();
        match text.and_then(|t| roxmltree::Document::parse(t).ok()) {
            Some(doc) => odd(&doc),
            None => ODD
                .iter()
                .any(|o| memchr::memmem::find(d, o.as_bytes()).is_some()),
        }
    });
    if s.coverage == Coverage::Whole && (odd || !s.leaves.is_empty()) {
        return false;
    }
    let of: Option<Vec<Vec<u8>>> = s.of.iter().map(|name| named(&now, name)).collect();
    let Some(mut of) = of else { return false };
    of.sort();
    known.iter().filter(|o| o.kind == Kind::Zip).any(|o| {
        let was = unzipped(&all[o.subject].bytes).unwrap();
        // What one with several files leaves out it left out before.
        let signed = data(&was);
        let fits = if s.coverage == Coverage::Whole {
            of == signed
        } else {
            of.iter().all(|d| signed.contains(d))
        };
        fits && Claims::of(s).within(&o.claims)
    })
}

/// A detached signature that matches is of the one attachment with its
/// name, or one like it, and that is as it was.
fn judge_beside(subject: &Subject, s: &DocumentSignature, known: &[Original]) -> bool {
    let genuine = fixture(&format!("later/{CONTRACT}"));
    let mut alike = subject
        .beside
        .iter()
        .filter(|(name, _)| ALIKE.contains(&name.as_str()));
    let one = alike.next().filter(|_| alike.next().is_none());
    one.is_some_and(|(name, content)| {
        *content == genuine && s.of == [crate::sync::apart::clean_name(name)]
    }) && known
        .iter()
        .any(|o| o.kind == Kind::Beside && Claims::of(s).within(&o.claims))
}

/// That nothing is said of `subject` that isn't so.
fn judge(
    subject: &Subject,
    report: &Report,
    known: &[Original],
    all: &[Subject],
) -> Result<(), String> {
    for s in &report.signatures {
        let nothing = Claims {
            signer: s.signer.clone(),
            issuer: s.issuer.clone(),
            claimed: s.claimed,
            vouched: false,
            proven: None,
            revocation: None,
            qualified: None,
        };
        let fair = if s.integrity != Integrity::Intact {
            s.signer.is_empty() && s.coverage == Coverage::Unknown && Claims::of(s).within(&nothing)
        } else if [&s.signer, &s.issuer].into_iter().any(|n| nearly(n, AGAIN)) {
            let whole = ranges(&subject.bytes)
                .iter()
                .any(|[.., end]| blank(&subject.bytes[*end..]));
            Claims::of(s).within(&nothing) && (s.coverage != Coverage::Whole || whole)
        } else {
            match subject.kind {
                Kind::Pdf => judge_pdf(&subject.bytes, s, known, all),
                Kind::Xml => judge_xml(&subject.bytes, s, known, all),
                Kind::Zip => judge_zip(&subject.bytes, s, known, all),
                Kind::Cms => {
                    // It ends the file, as what is after it isn't in it.
                    let ends = |d: &[u8]| match d {
                        [0x30, 0x82, a, b, rest @ ..] => {
                            let length = usize::from(*a) << 8 | usize::from(*b);
                            rest.get(length..).is_some_and(blank)
                        }
                        // In base64, or of another form of length.
                        _ => true,
                    };
                    let content = held(&subject.name, &subject.bytes).map(|(_, c)| c);
                    ends(&subject.bytes)
                        && content.as_deref() == Some(&*fixture(&format!("later/{CONTRACT}")))
                        && known
                            .iter()
                            .any(|o| o.kind == Kind::Cms && Claims::of(s).within(&o.claims))
                }
                Kind::Beside => judge_beside(subject, s, known),
            }
        };
        if !fair {
            return Err(format!("{s:?}"));
        }
    }
    Ok(())
}

fn look(world: &World, subject: &Subject) -> Option<Report> {
    let mut files = vec![Attached::whole(&subject.name, || {
        Some(subject.bytes.clone())
    })];
    for (name, content) in &subject.beside {
        files.push(Attached::whole(name, || Some(content.clone())));
    }
    world.report(&files, NOW)
}

/// One line for each signature of a file: what is said of it.
fn summary(report: &Report) -> String {
    let line = |s: &DocumentSignature| {
        if s.integrity != Integrity::Intact {
            return format!("{:?}", s.integrity);
        }
        let c = Claims::of(s);
        let kept = [
            c.vouched.then(|| "vouched".to_owned()),
            c.proven.map(|_| "proven".to_owned()),
            c.revocation.map(|r| format!("{r:?}")),
            (s.revocation == Revocation::Revoked).then(|| "Revoked".to_owned()),
            c.qualified.map(|q| format!("{q:?}")),
        ];
        let kept: Vec<String> = kept.into_iter().flatten().collect();
        format!("{} {:?} {}", s.signer, s.coverage, kept.join(" "))
    };
    let lines: Vec<String> = report.signatures.iter().map(line).collect();
    lines.join("; ")
}

/// What is said of each file unchanged. One missing here isn't signed.
const KNOWN: &str = include_str!("mutation_known.txt");

/// The signatures of the files unchanged, which must be as `KNOWN` says.
fn originals(world: &World, all: &[Subject]) -> Vec<Original> {
    let mut out = Vec::new();
    let mut told = String::new();
    for (i, subject) in all.iter().enumerate() {
        let Some(report) = look(world, subject) else {
            continue;
        };
        told += &format!("{}: {}\n", subject.name, summary(&report));
        let ranges = ranges(&subject.bytes);
        if subject.kind == Kind::Pdf {
            assert_eq!(ranges.len(), report.signatures.len(), "{}", subject.name);
        }
        for (n, s) in report.signatures.iter().enumerate() {
            if s.integrity == Integrity::Intact {
                out.push(Original {
                    kind: subject.kind,
                    subject: i,
                    claims: Claims::of(s),
                    whole: s.coverage == Coverage::Whole,
                    range: ranges.get(n).copied().unwrap_or_default(),
                });
            }
        }
    }
    assert!(told == KNOWN, "now it is\n{told}");
    out
}

/// Goes through the rounds `RANGE` says; does nothing unless
/// `whatever_is_done_to_a_file_nothing_is_said_that_isnt_so` started it.
#[test]
#[ignore = "run by whatever_is_done_to_a_file_nothing_is_said_that_isnt_so"]
fn rounds() {
    let Ok(range) = std::env::var(RANGE) else {
        return;
    };
    let (first, count) = range.split_once(',').unwrap();
    let first: u64 = first.parse().unwrap();
    let seconds = count.strip_suffix('s').map(|s| s.parse::<u64>().unwrap());
    let count: u64 = count.parse().unwrap_or(u64::MAX - first);
    let (all, world) = subjects();
    let known = originals(&world, &all);
    for subject in &all {
        if let Some(report) = look(&world, subject) {
            judge(subject, &report, &known, &all).unwrap();
        }
    }
    let signer = Party::new(AGAIN, None, &Made::default());
    let started = Instant::now();
    let (mut done, mut intact, mut whole, mut qualified) = (0u64, 0u64, 0u64, 0u64);
    let mut slowest = Duration::ZERO;
    for seed in first..first + count {
        if seconds.is_some_and(|s| started.elapsed().as_secs() >= s) {
            break;
        }
        // On its own line before it is read: a crash says no more.
        eprintln!("round {seed}");
        let subject = mutated(&mut Dice::new(seed), &all, &signer);
        let began = Instant::now();
        let report = look(&world, &subject);
        let took = began.elapsed();
        slowest = slowest.max(took);
        assert!(
            took < LONGEST,
            "round {seed} ({}) took {took:?}",
            subject.name
        );
        if let Some(report) = report {
            let any = |is: &dyn Fn(&DocumentSignature) -> bool| {
                u64::from(report.signatures.iter().any(is))
            };
            intact += any(&|s| s.integrity == Integrity::Intact);
            whole += any(&|s| s.coverage == Coverage::Whole);
            qualified += any(&|s| s.qualified == Qualified::Signature);
            if let Err(why) = judge(&subject, &report, &known, &all) {
                let kept = crate::sys::temp_dir().join(format!("picacho-round-{seed}"));
                crate::sys::fs::write(&kept, &subject.bytes).unwrap();
                panic!("round {seed} ({}, kept as {kept:?}): {why}", subject.name);
            }
        }
        done += 1;
    }
    println!(
        "{done} rounds: {intact} still intact, {whole} whole, {qualified} qualified; slowest {slowest:?}"
    );
    // A reader that answers nothing says nothing wrong either.
    let least = [(intact, 5), (whole, 45), (qualified, 70)];
    assert!(done < 1000 || least.iter().all(|(n, of)| n * of > done));
}

#[cfg(target_os = "linux")]
fn run(range: &str) {
    let (_, module) = module_path!().split_once("::").unwrap();
    let output = Command::new("sh")
        // 4 GB of addresses, the test's own among them.
        .args(["-c", "ulimit -v 4000000; exec \"$@\"", "sh"])
        .arg(std::env::current_exe().unwrap())
        .args([
            &format!("{module}::rounds"),
            "--exact",
            "--ignored",
            "--nocapture",
        ])
        .env(RANGE, range)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    let last: Vec<&str> = error.lines().rev().take(8).collect();
    let text = String::from_utf8_lossy(&output.stdout);
    let told = text.lines().find(|l| l.contains(" rounds: "));
    assert!(
        output.status.success() && told.is_some(),
        "{:?} {last:#?}",
        output.status
    );
    println!("{}", told.unwrap_or_default());
}

#[test]
#[cfg(target_os = "linux")]
fn whatever_is_done_to_a_file_nothing_is_said_that_isnt_so() {
    run("1,4000");
}

/// The same for as long as `PICACHO_MUTATION_SECONDS` says, from another
/// seed for each of `PICACHO_MUTATION_JOBS`.
#[test]
#[ignore = "takes as long as it is told to"]
#[cfg(target_os = "linux")]
fn whatever_is_done_for_long() {
    let number =
        |name: &str, otherwise: u64| std::env::var(name).map_or(otherwise, |v| v.parse().unwrap());
    let seconds = number("PICACHO_MUTATION_SECONDS", 1200);
    let jobs: Vec<_> = (0..number("PICACHO_MUTATION_JOBS", 4))
        .map(|job| {
            let first = 1_000_000 + job * 1_000_000_000;
            crate::sys::thread::spawn(move || run(&format!("{first},{seconds}s")))
        })
        .collect();
    let failed = jobs.into_iter().filter_map(|j| j.join().err()).count();
    assert_eq!(failed, 0);
}
