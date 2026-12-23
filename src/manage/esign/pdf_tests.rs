use super::{Kind, PdfSignature, is_pdf, pdf_date};
use crate::manage::smime::budget::Budget;

fn signatures(file: &[u8]) -> Vec<PdfSignature> {
    super::signatures(file, &Budget::new())
}

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../../../tests/fixtures/esign/pdf/", $name)).as_slice()
    };
}

/// A file with one signature dictionary: `entries` with its ByteRange
/// (`{r}`), then `after`. The range frames `<30030201ff00>`.
fn made(entries: &str, after: &str) -> Vec<u8> {
    let head = "%PDF-1.7\n7 0 obj\n<<";
    let text = format!("{head}{entries}>>\nendobj\n{after}");
    let start = text.find('<').map(|_| text.find("<30").unwrap()).unwrap();
    let end = text[start..].find('>').unwrap() + start + 1;
    // The numbers are written in a fixed width, so the places stay.
    let range = format!("[0 {start:06} {end:06} {:06}]", text.len() - end);
    text.replace("[0 000000 000000 000000]", &range)
        .into_bytes()
}

const RANGE: &str = "[0 000000 000000 000000]";

fn only(file: &[u8]) -> PdfSignature {
    let mut found = signatures(file);
    assert_eq!(found.len(), 1);
    found.pop().unwrap()
}

#[test]
fn signatures_are_found_with_what_they_cover() {
    assert!(is_pdf(fixture!("unsigned.pdf")));
    assert!(signatures(fixture!("unsigned.pdf")).is_empty());
    let file = fixture!("pades.pdf");
    let s = only(file);
    assert_eq!(s.kind, Kind::Cms);
    assert!(s.to_the_end(file) && s.claimed.is_some());
    let (start, resume, end) = s.range.unwrap();
    assert_eq!(
        (file[start], file[resume - 1], end),
        (b'<', b'>', file.len())
    );
    assert_eq!(s.signed(file).unwrap().len(), file.len() - (resume - start));

    // The second signature is added after the first.
    let file = fixture!("two-signers.pdf");
    let found = signatures(file);
    let whole: Vec<bool> = found.iter().map(|s| s.to_the_end(file)).collect();
    assert_eq!(whole, [false, true]);
    let file = fixture!("document-timestamp.pdf");
    let kinds: Vec<Kind> = signatures(file).iter().map(|s| s.kind).collect();
    assert_eq!(kinds, [Kind::Cms, Kind::Timestamp]);
}

#[test]
fn a_dictionary_is_read_however_it_is_written() {
    for entries in [
        format!(
            "/Type/Sig/Filter/Adobe.PPKLite/SubFilter/ETSI.CAdES.detached/ByteRange{RANGE}/Contents<30030201ff00>"
        ),
        format!(
            "/Contents <30030201ff00> % obj <<\n /ByteRange {RANGE} /SubFilter /ETSI.CAdES.d#65tached /Reason (a \\) ( 3 0 obj ) /ByteRange) /Prop_Build << /App << /Name /X >> >> /Ref 12 0 R /R 2.5"
        ),
        // Inside its field rather than an object of its own.
        format!(
            "/FT/Sig/T(x)/V<</SubFilter/adbe.pkcs7.detached/ByteRange{RANGE}/Contents<3003 0201\nff00>>>/Rect[0 0 0 0]"
        ),
    ] {
        let file = made(&entries, "");
        let found: Vec<_> = signatures(&file)
            .into_iter()
            .filter(|s| s.range.is_some())
            .collect();
        assert_eq!(found.len(), 1, "{entries}");
        assert_eq!(found[0].kind, Kind::Cms);
        assert_eq!(found[0].contents, [0x30, 3, 2, 1, 0xff, 0]);
        assert!(found[0].to_the_end(&file));
    }
}

/// Signature wrapping and forged ranges: a gap larger than the signature,
/// one elsewhere, a start past the beginning, numbers that overflow, and
/// entries given twice.
#[test]
fn a_range_that_doesnt_frame_its_signature_isnt_one() {
    let good = made(
        &format!(
            "/SubFilter/ETSI.CAdES.detached/ByteRange{RANGE}/Contents<30030201ff00>/M(D:20260601140000+02'00')"
        ),
        "",
    );
    assert_eq!(only(&good).claimed, Some(1_780_315_200));
    let text = String::from_utf8(good).unwrap();
    let (_, _, end) = only(text.as_bytes()).range.unwrap();
    let at = text.find("[0 ").unwrap();
    let old = &text[at..at + RANGE.len()];
    let numbers: Vec<usize> = old[1..old.len() - 1]
        .split(' ')
        .map(|n| n.parse().unwrap())
        .collect();
    let [_, before, resume, after] = numbers[..] else {
        panic!()
    };
    for range in [
        format!("[0 {before:06} {:06} {:06}]", resume + 9, after - 9),
        format!("[0 {:06} {resume:06} {after:06}]", before - 9),
        format!("[1 {before:06} {resume:06} {after:06}]"),
        format!("[0 {before:06} {resume:06} {:06}]", after + 1),
        format!("[0 {before} {resume} 18446744073709551615]"),
        format!("[0 {before} {resume}]"),
        "[]".into(),
        "(text)".into(),
        "5 0 R".into(),
    ] {
        let forged = text.replacen(old, &range, 1);
        let s = only(forged.as_bytes());
        assert!(s.range.is_none(), "{range}");
        assert!(s.signed(forged.as_bytes()).is_none() && !s.to_the_end(forged.as_bytes()));
    }
    let twice = text.replacen("/Contents<", "/Contents<00>/Contents<", 1);
    assert!(signatures(twice.as_bytes()).is_empty());
    // Added to afterwards.
    let more = format!("{text}8 0 obj<</Type/Annot>>endobj\n");
    let s = only(more.as_bytes());
    assert_eq!(s.range.unwrap().2, end);
    assert!(!s.to_the_end(more.as_bytes()));
    assert!(only(format!("{text}\r\n").as_bytes()).to_the_end(format!("{text}\r\n").as_bytes()));
}

#[test]
fn what_isnt_a_signature_here_is_passed_over() {
    // Ready to be signed, and a word in a page's text.
    let empty = made(
        &format!("/SubFilter/ETSI.CAdES.detached/ByteRange{RANGE}/Contents<30>"),
        "",
    );
    let empty = String::from_utf8(empty).unwrap().replace("<30>", "<00>");
    assert!(signatures(empty.as_bytes()).is_empty());
    assert!(signatures(b"%PDF-1.7\n1 0 obj(/ByteRange [0 1 2 3])endobj").is_empty());
    assert!(signatures(b"/ByteRange").is_empty());
    // A signed PDF attached inside another, stored as it is.
    let mut outer = b"%PDF-1.7\n9 0 obj<</Length 9999>>stream\n".to_vec();
    outer.extend_from_slice(fixture!("pades.pdf"));
    outer.extend_from_slice(b"\nendstream endobj\n%%EOF\n");
    assert!(signatures(&outer).is_empty());
}

#[test]
fn damaged_files_are_read_without_harm() {
    let file = fixture!("pades-timestamp.pdf");
    let at = memchr::memmem::find(file, b"/ByteRange").unwrap();
    for cut in at.saturating_sub(200)..at + 200 {
        signatures(&file[..cut]);
    }
    let deep = format!("%PDF-1.7\n1 0 obj{}/ByteRange", "<</A".repeat(100_000));
    assert!(signatures(deep.as_bytes()).is_empty());
    let many = format!(
        "%PDF-1.7\n1 0 obj<<{}>>",
        "/ByteRange[0 1 2 3]".repeat(50_000)
    );
    assert!(signatures(many.as_bytes()).is_empty());
}

#[test]
fn dates_are_read_only_where_they_name_a_moment() {
    assert_eq!(pdf_date(b"D:20260601120000Z"), Some(1_780_315_200));
    assert_eq!(pdf_date(b"D:20260601070000-05'00"), Some(1_780_315_200));
    for bad in [
        &b"D:20260601"[..],
        b"D:20260601120000",
        b"D:20261301120000Z",
        b"\xff\xfe",
        b"",
    ] {
        assert_eq!(pdf_date(bad), None);
    }
}
