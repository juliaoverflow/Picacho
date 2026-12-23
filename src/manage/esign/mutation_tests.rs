//! Signed files changed at random, a fixed seed at a time: whatever is done
//! to one, reading it ends, in little memory, and it is never said to be as
//! it was signed, nor qualified, where what was signed differs.
//!
//! Whether it differs is told by means of its own, simple ones, not by what
//! is tested: the bytes, words and text of the file before and after.
use super::read::{Attached, held};
use super::testing::*;
use super::*;
use crate::manage::smime::testing::Party;
use std::process::Command;
use std::time::{Duration, Instant};

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;
/// Where to begin and how many rounds, or seconds with an `s` after it.
const RANGE: &str = "PICACHO_MUTATIONS";
/// The longest one file may take, unoptimized and beside other tests.
const LONGEST: Duration = Duration::from_secs(30);

/// Who signs files again once they are changed: what they sign is as it was
/// signed.
const AGAIN: &str = "Someone Else";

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
    /// The file it is of, where that is another.
    content: Option<(String, Vec<u8>)>,
}

const CONTRACT: &str = "Contract 1.txt";

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/esign/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn subjects() -> Vec<Subject> {
    let mut out = Vec::new();
    for folder in ["later", "pdf", "xml"] {
        let path = format!(
            "{}/tests/fixtures/esign/{folder}",
            env!("CARGO_MANIFEST_DIR")
        );
        for entry in std::fs::read_dir(path).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            let kind = match name.rsplit_once('.').map_or("", |(_, e)| e) {
                "pdf" => Kind::Pdf,
                "xml" => Kind::Xml,
                "asice" | "asics" => Kind::Zip,
                "p7m" => Kind::Cms,
                "p7s" | "xades" => Kind::Beside,
                _ => continue,
            };
            let content = (kind == Kind::Beside)
                .then(|| (CONTRACT.to_owned(), fixture(&format!("later/{CONTRACT}"))));
            out.push(Subject {
                kind,
                bytes: fixture(&format!("{folder}/{name}")),
                name,
                content,
            });
        }
    }
    // Added to by something that changes nothing else, too.
    let party = |name| Party::new(name, None, &Default::default());
    let agreement = pdf_agreement(&party("Ana"), &[]);
    let hidden = "/Type/Annot/Subtype/Widget/Rect[0 0 0 0]";
    for (name, bytes) in [
        ("made.pdf", agreement.clone()),
        // It refers to an object that isn't there.
        (
            "made-short.pdf",
            pdf_agreement(
                &party("Ana"),
                &[(
                    3,
                    "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents[4 0 R 50 0 R]/Annots[6 0 R]>>",
                )],
            ),
        ),
        (
            "again.pdf",
            pdf_signed_again(&agreement, &party("Bo"), hidden),
        ),
    ] {
        out.push(Subject {
            kind: Kind::Pdf,
            name: name.into(),
            bytes,
            content: None,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(out.len() > 40);
    out
}

/// Changes the bytes themselves.
fn bytes(dice: &mut Dice, target: &mut Vec<u8>, other: &[u8]) {
    let at = dice.part(target);
    match dice.below(7) {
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

/// Adds what may be added to a file by `pdf_agreement`, or nearly: another
/// signature in a field like this, or validation data of these objects.
fn almost(dice: &mut Dice, file: &[u8], signer: &Party) -> Vec<u8> {
    if memchr::memmem::rfind(file, b"startxref").is_none() {
        return file.to_vec();
    }
    if dice.below(2) == 0 {
        let zero = |dice: &mut Dice| {
            if dice.below(6) == 0 {
                dice.below(200)
            } else {
                0
            }
        };
        let sides: Vec<String> = (0..4).map(|_| zero(dice).to_string()).collect();
        let mut field = format!("/Type/Annot/Subtype/Widget/Rect[{}]", sides.join(" "));
        const MORE: [&str; 6] = [
            "/AP<</N 4 0 R>>",
            "/MK<</CA(Paid)>>",
            "/F 4",
            "/Kids[4 0 R]",
            "/AA<<>>",
            "/Contents(x)",
        ];
        for _ in 0..dice.below(6).saturating_sub(3) {
            field += *dice.of(&MORE);
        }
        return pdf_signed_again(file, signer, &field);
    }
    let number = *dice.of(&[4, 6, 7, 30, 31, 50, 50]);
    let content = format!("BT ({}) ET", dice.below(1000));
    let length = match dice.below(6) {
        0 => "32 0 R".to_owned(),
        1 => format!("{number} 0 R"),
        _ => content.len().to_string(),
    };
    let form = if dice.below(6) == 0 { 7 } else { 5 };
    let mut more = vec![
        object(
            1,
            &format!(
                "<</Type/Catalog/Pages 2 0 R/AcroForm {form} 0 R/DSS<</Certs[{number} 0 R]>>>>"
            ),
        ),
        object(
            number,
            &format!("<</Length {length}>>stream\n{content}\nendstream"),
        ),
    ];
    if length.starts_with("32 ") {
        more.push(object(32, &content.len().to_string()));
    }
    pdf_more(file, &more, "")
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
    const NAMES: [&str; 10] = [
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

fn mutated(dice: &mut Dice, all: &[Subject], signer: &Party) -> Subject {
    let mut out = dice.of(all).clone();
    let alike: Vec<&Subject> = all.iter().filter(|s| s.kind == out.kind).collect();
    for _ in 0..1 + dice.below(3) {
        let other = &dice.of(&alike).bytes;
        let whole = dice.below(3) > 0;
        let changed = match out.kind {
            Kind::Pdf if whole && out.name.starts_with("made") => {
                Some(almost(dice, &out.bytes, signer))
            }
            Kind::Pdf if whole => Some(added(dice, &out.bytes, other)),
            Kind::Zip if whole => entries(dice, &out.bytes, other),
            Kind::Xml | Kind::Beside if whole => std::str::from_utf8(&out.bytes)
                .ok()
                .and_then(|text| elements(dice, text))
                .map(String::into_bytes),
            _ => None,
        };
        match changed {
            Some(changed) => out.bytes = changed,
            None => bytes(dice, &mut out.bytes, other),
        }
        if let Some((_, content)) = &mut out.content
            && dice.below(3) == 0
        {
            bytes(dice, content, b"The rent is 900.");
        }
    }
    out
}

/// The bytes a PDF's signatures say they are over: up to where, from where
/// and where they end.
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
            (resume + after <= file.len()).then_some([before, resume, resume + after])
        })
        .collect()
}

/// Where the first signature of one of `all` that `file` still has, byte
/// for byte, ends.
fn still_signed(file: &[u8], all: &[Subject]) -> Option<usize> {
    let mut ends: Vec<usize> = Vec::new();
    for s in all.iter().filter(|s| s.kind == Kind::Pdf) {
        for [before, resume, end] in ranges(&s.bytes) {
            if file.len() >= end
                && file[..before] == s.bytes[..before]
                && file[resume..end] == s.bytes[resume..end]
            {
                ends.push(end);
            }
        }
    }
    ends.into_iter().min()
}

/// That what follows `end` in a PDF gives nothing it had another content
/// or look, by the words in it.
fn shows_the_same(file: &[u8], end: usize) -> Result<(), String> {
    // The last of each number is what it is.
    let was = objects(&file[..end]);
    let now: std::collections::BTreeMap<_, _> = objects(&file[end..]).into_iter().collect();
    let text = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let signed = text(&file[..end]);
    for (number, object) in &now {
        let new = text(object);
        let widget = new.contains("/Widget") || new.contains("/Rect");
        match was.iter().rev().find(|(n, _)| n == number) {
            Some((_, old)) => {
                let old = text(old);
                let stream = old.contains("stream") && !new.contains("/XRef");
                if stream && old != new {
                    return Err(format!("stream {number} changed"));
                }
                if old.contains("/Widget") && old != new {
                    return Err(format!("field {number} changed"));
                }
                for word in ["/Contents", "/Resources", "/MediaBox", "/Kids"] {
                    let of = |t: &str| {
                        t.find(word)
                            .map(|i| t[i..].chars().take(24).collect::<String>())
                    };
                    if of(&old) != of(&new) {
                        return Err(format!("{word} of {number} changed"));
                    }
                }
            }
            None if signed.contains(&format!(" {number} 0 R"))
                || signed.contains(&format!("[{number} 0 R")) =>
            {
                return Err(format!("{number} was referred to"));
            }
            None if widget
                && (new.contains("/AP")
                    || !(new.contains("[ 0 0 0 0 ]")
                        || new.contains("[0 0 0 0]")
                        || !new.contains("/Rect"))) =>
            {
                return Err(format!("field {number} shows: {new}"));
            }
            None => {}
        }
    }
    Ok(())
}

/// What an XML document says, its signatures aside, or what is in its
/// signature where that is all there is.
fn said(bytes: &[u8]) -> Option<String> {
    use std::fmt::Write as _;
    const DSIG: &str = "http://www.w3.org/2000/09/xmldsig#";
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
    let text = std::str::from_utf8(bytes).ok()?;
    let doc = roxmltree::Document::parse(text).ok()?;
    let mut out = String::new();
    let root = doc.root_element();
    if root.has_tag_name((DSIG, "Signature")) {
        let content = root.children().filter(|n| {
            n.has_tag_name((DSIG, "Object"))
                && !n
                    .children()
                    .any(|c| c.tag_name().name() == "QualifyingProperties")
        });
        content.for_each(|n| write(n, &mut out));
    } else {
        doc.root().children().for_each(|n| write(n, &mut out));
    }
    Some(out)
}

/// The files in a container but for its signatures and what lists them.
fn contained(bytes: &[u8]) -> Option<Entries> {
    let own = [
        "signature",
        "asicmanifest",
        "asicarchivemanifest",
        "timestamp",
    ];
    let mut files = unzipped(bytes)?;
    files.retain(|(name, data)| {
        let lower = name.to_lowercase();
        let metadata = lower
            .strip_prefix("meta-inf/")
            .is_some_and(|n| own.iter().any(|o| n.contains(o)) && !n.contains('/'));
        !metadata && !(name == "mimetype" && data.starts_with(b"application/"))
    });
    files.sort();
    Some(files)
}

/// That a file said to be as it was signed is.
fn judge(subject: &Subject, report: &Report, all: &[Subject]) -> Result<(), String> {
    for s in &report.signatures {
        let qualified = matches!(
            s.qualified,
            Qualified::Signature
                | Qualified::Seal
                | Qualified::CertificateOnly
                | Qualified::Former
                | Qualified::FormerCertificate
        );
        if s.integrity != Integrity::Intact {
            if qualified || !s.signer.is_empty() {
                return Err(format!("told of one that isn't intact: {s:?}"));
            }
            continue;
        }
        if s.signer == AGAIN {
            continue;
        }
        let harmless = matches!(s.coverage, Coverage::AddedTo(later) if later.harmless());
        let whole = s.coverage == Coverage::Whole;
        let differs = match subject.kind {
            Kind::Pdf => {
                let Some(end) = still_signed(&subject.bytes, all) else {
                    return Err("intact, and no signed bytes are as they were".into());
                };
                let blank = |bytes: &[u8]| bytes.iter().all(|b| b" \0\t\n\x0c\r".contains(b));
                // One of several, not the last, isn't of the whole file.
                let ends = ranges(&subject.bytes);
                let last = ends.iter().map(|[.., end]| *end).max().unwrap_or(0);
                if whole && !blank(&subject.bytes[last.max(end)..]) {
                    return Err("whole, and more follows".into());
                }
                if harmless {
                    shows_the_same(&subject.bytes, end)?;
                }
                false
            }
            _ if !whole && !harmless && !qualified => false,
            Kind::Xml if whole => {
                let now = said(&subject.bytes);
                !all.iter()
                    .filter(|o| o.kind == Kind::Xml)
                    .any(|o| said(&o.bytes) == now)
            }
            // What part of it is signed is said, and matches.
            Kind::Xml => false,
            Kind::Zip if whole => {
                // One with one file doesn't say what it is called.
                let same = |a: &Entries, b: &Entries| match (a.as_slice(), b.as_slice()) {
                    ([a], [b]) => a.1 == b.1,
                    _ => a == b,
                };
                let now = contained(&subject.bytes).ok_or("not a zip")?;
                !all.iter()
                    .filter(|o| o.kind == Kind::Zip)
                    .filter_map(|o| contained(&o.bytes))
                    .any(|was| same(&was, &now))
            }
            // The files it says it is of are as they were.
            Kind::Zip => {
                let now = contained(&subject.bytes).ok_or("not a zip")?;
                let known: Vec<Vec<u8>> = all
                    .iter()
                    .filter(|o| o.kind == Kind::Zip)
                    .filter_map(|o| contained(&o.bytes))
                    .flatten()
                    .map(|(_, data)| data)
                    .collect();
                now.iter()
                    .filter(|(name, _)| s.of.contains(name))
                    .any(|(_, data)| !known.contains(data))
            }
            Kind::Cms => {
                let content = held(&subject.name, &subject.bytes).map(|(_, c)| c);
                content.as_deref() != Some(&*fixture(&format!("later/{CONTRACT}")))
            }
            Kind::Beside => {
                let content = subject.content.as_ref().map(|(_, c)| c);
                content != Some(&fixture(&format!("later/{CONTRACT}"))) || s.of != [CONTRACT]
            }
        };
        if differs {
            return Err(format!("said to be as signed: {s:?}"));
        }
    }
    Ok(())
}

fn world() -> World {
    let cert = |name: &str| X509::from_pem(&fixture(name)).unwrap();
    World::new(
        &[
            service("CA/QC", &cert("later/ca.pem")),
            service("CA/QC", &cert("certs/ca.pem")),
            service("TSA/QTST", &cert("later/tsa-ca.pem")),
        ],
        &[
            (
                "http://crl.example.org/signers.crl",
                fixture("later/signers-now.crl"),
            ),
            (
                "http://crl.example.org/stamps.crl",
                fixture("later/stamps-now.crl"),
            ),
        ],
    )
}

fn look(world: &World, subject: &Subject) -> Option<Report> {
    let mut files = vec![Attached::new(&subject.name, "", || {
        Some(subject.bytes.clone())
    })];
    if let Some((name, content)) = &subject.content {
        files.push(Attached::new(name, "", || Some(content.clone())));
    }
    world.report(&files, NOW)
}

/// Goes through the rounds `RANGE` says; does nothing unless
/// `whatever_is_done_to_a_file_it_isnt_said_to_be_as_signed` started it.
#[test]
#[ignore = "run by whatever_is_done_to_a_file_it_isnt_said_to_be_as_signed"]
fn rounds() {
    let Ok(range) = std::env::var(RANGE) else {
        return;
    };
    let (first, count) = range.split_once(',').unwrap();
    let first: u64 = first.parse().unwrap();
    let seconds = count.strip_suffix('s').map(|s| s.parse::<u64>().unwrap());
    let count: u64 = count.parse().unwrap_or(u64::MAX - first);
    let (all, world) = (subjects(), world());
    let signer = Party::new(AGAIN, None, &Default::default());
    // Told of as they are, before any is changed.
    for subject in &all {
        if let Some(report) = look(&world, subject) {
            judge(subject, &report, &all).unwrap();
        }
    }
    let started = Instant::now();
    let (mut done, mut good, mut intact) = (0u64, 0u64, 0u64);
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
            let is = |s: &DocumentSignature| s.integrity == Integrity::Intact;
            intact += u64::from(report.signatures.iter().any(is));
            good += u64::from(report.signatures.iter().any(|s| {
                is(s)
                    && (s.coverage == Coverage::Whole
                        || matches!(s.coverage, Coverage::AddedTo(l) if l.harmless()))
            }));
            if let Err(why) = judge(&subject, &report, &all) {
                let kept = std::env::temp_dir().join(format!("picacho-round-{seed}"));
                std::fs::write(&kept, &subject.bytes).unwrap();
                panic!("round {seed} ({}, kept as {kept:?}): {why}", subject.name);
            }
        }
        done += 1;
    }
    println!("{done} rounds: {intact} still intact, {good} as signed; slowest {slowest:?}");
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
fn whatever_is_done_to_a_file_it_isnt_said_to_be_as_signed() {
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
            std::thread::spawn(move || run(&format!("{first},{seconds}s")))
        })
        .collect();
    let failed = jobs.into_iter().filter_map(|j| j.join().err()).count();
    assert_eq!(failed, 0);
}
