//! What a third reading found that made files look better than they are, or
//! worse.
use super::read::Attached;
use super::testing::*;
use super::*;
use crate::manage::smime::testing::{Kind, Party};

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;
const HIDDEN: &str = "/Type/Annot/Subtype/Widget/Rect[0 0 0 0]";

fn people() -> (Party, Party) {
    let party = |name| Party::new(name, None, &Kind::default());
    (party("Ana"), party("Bo"))
}

fn first(file: &[u8]) -> DocumentSignature {
    World::new(&[], &[])
        .ask_of("a.pdf", file, NOW)
        .signatures
        .remove(0)
}

/// Another text for object 4, in a stream of validation data, and a table
/// whose rows are shorter than the format has them: readers that then look
/// for objects themselves, Picacho's preview among them, take the last.
pub(super) fn rebuilt(file: &[u8]) -> Vec<u8> {
    let inner = "4 0 obj<</Length 9>>stream\nBT (b) ET\nendstream endobj\n";
    let mut out = file.to_vec();
    let at = memchr::memmem::rfind(file, b"startxref").unwrap();
    let previous: String = String::from_utf8_lossy(&file[at + 10..])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let mut table = String::from("xref\n");
    for (number, object) in [
        (
            1,
            "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R/DSS<</Certs[50 0 R]>>>>".to_owned(),
        ),
        (
            50,
            format!("<</Length {}>>stream\n{inner}\nendstream", inner.len()),
        ),
    ] {
        table += &format!("{number} 1\n{} 0 n\n", out.len());
        out.extend(format!("{number} 0 obj{object}\nendobj\n").bytes());
    }
    let at = out.len();
    out.extend(
        format!(
            "{table}trailer<</Size 1000/Root 1 0 R/Prev {previous}>>\nstartxref\n{at}\n%%EOF\n"
        )
        .bytes(),
    );
    out
}

/// A changed object 4 in one section, and an exact copy of the first, which
/// stands before it, in the next.
pub(super) fn put_back(file: &[u8]) -> Vec<u8> {
    let text = |t: &str| object(4, &format!("<</Length 9>>stream\nBT ({t}) ET\nendstream"));
    let copy = pdf_more(file, &[text("a")], "");
    let at = memchr::memmem::rfind(&copy, b"4 0 obj").unwrap();
    let changed = pdf_more(&copy, &[text("b")], "");
    let end = memchr::memmem::rfind(&changed, b"startxref").unwrap();
    let previous: String = String::from_utf8_lossy(&changed[end + 10..])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let mut out = changed;
    let start = out.len();
    out.extend(
        format!("xref\n4 1\n{at:010} 00000 n \ntrailer<</Size 1000/Root 1 0 R/Prev {previous}>>\nstartxref\n{start}\n%%EOF\n")
            .bytes(),
    );
    // With data for checking it on top.
    let store = "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R/DSS<</Certs[50 0 R]>>>>";
    let data = "<</Length 1>>stream\nx\nendstream";
    pdf_more(&out, &[object(1, store), object(50, data)], "")
}

/// Whatever is added to a PDF, the signatures before it say so and nothing
/// that would play it down.
#[test]
fn nothing_added_after_a_signature_is_called_harmless() {
    let (ana, bo) = people();
    let file = pdf_agreement(&ana, &[]);
    let mut called = Vec::new();
    for (what, added) in [
        ("another signature", pdf_signed_again(&file, &bo, HIDDEN)),
        ("rebuilt", rebuilt(&file)),
        ("put back", put_back(&file)),
    ] {
        let s = first(&added);
        // The second one's table isn't as the format has it.
        let expected = if what == "rebuilt" {
            Integrity::Unchecked(Unchecked::Ambiguous)
        } else {
            assert_eq!(s.coverage, Coverage::AddedTo);
            Integrity::Intact
        };
        if s.integrity != expected || s.coverage == Coverage::Whole {
            called.push(what);
        }
    }
    assert!(called.is_empty(), "{called:?}");
}

/// Names that look the same with nothing to tell them apart by.
#[test]
fn a_detached_signature_isnt_told_by_what_cant_be_seen() {
    let (ana, _) = people();
    let (forged, genuine) = (b"The rent is 900.".to_vec(), b"The rent is 100.".to_vec());
    let signature = ana.detached(&genuine, false);
    let world = World::new(&[], &[]);
    for name in [
        "Contract\u{200b}.pdf",
        "Contract\u{2060}.pdf",
        "Con\u{ad}tract.pdf",
        "Contr\u{430}ct.pdf",
        "Contract\u{ff0e}pdf",
        "\u{ff23}ontract.pdf",
    ] {
        let of = format!("{name}.p7s");
        let files = [
            Attached::whole(&of, || Some(signature.clone())),
            Attached::whole("Contract.pdf", || Some(forged.clone())),
            Attached::whole(name, || Some(genuine.clone())),
        ];
        let s = world.each(&files, NOW).remove(0).unwrap();
        assert_eq!(
            s.integrity,
            Integrity::Unchecked(Unchecked::OtherFiles),
            "{name:?}: {:?}",
            s.of
        );
    }
}

/// A file that can't be loaded wasn't changed.
#[test]
fn a_signature_of_a_file_that_cant_be_loaded_isnt_told_to_be_changed() {
    let (ana, _) = people();
    let signature = ana.detached(b"The rent is 100.", false);
    let files = [
        Attached::whole("Contract.pdf.p7s", || Some(signature.clone())),
        Attached::whole("Contract.pdf", || None),
    ];
    let s = World::new(&[], &[]).each(&files, NOW).remove(0).unwrap();
    assert_eq!(s.integrity, Integrity::Unchecked(Unchecked::OtherFiles));
}

/// Files with the names a container keeps for itself, with something else
/// in them.
#[test]
fn metadata_that_isnt_any_is_named() {
    use std::io::Write as _;
    let (ana, _) = people();
    let contract = b"The rent is 100.";
    let signature = ana.detached(contract, false);
    let ask = |more: &[(&str, &str)]| {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let mut files: Vec<(&str, &[u8])> = vec![
            ("mimetype", b"application/vnd.etsi.asic-s+zip"),
            ("Contract.txt", contract),
            ("META-INF/signature.p7s", &signature),
        ];
        files.extend(more.iter().map(|(n, d)| (*n, d.as_bytes())));
        for (name, data) in files {
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file(name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        World::new(&[], &[])
            .ask_of("a.asics", &bytes, NOW)
            .signatures
    };
    let told = |more: &[(&str, &str)]| {
        let found = ask(more);
        found
            .iter()
            .all(|s| s.integrity != Integrity::Intact || !s.leaves.is_empty())
            || found.iter().any(|s| s.integrity != Integrity::Intact)
    };
    assert!(!told(&[]));
    let terms = "<Terms>The rent is 900.</Terms>";
    for name in [
        "META-INF/signatures-2.xml",
        "META-INF/container.xml",
        "META-INF/manifest.xml",
        "META-INF/timestamp-2.tst",
        "META-INF/evidencerecord.ers",
        "META-INF/ASiCArchiveManifest2.xml",
        "META-INF/ASiCEvidenceRecordManifest1.xml",
    ] {
        assert!(told(&[(name, terms)]), "{name}");
    }
    // Another's signatures, which don't match, with text of their own.
    let theirs = agreement(&ana, &[&ana.certificate]).replace("Agreed.", "The rent is 900.");
    assert!(told(&[("META-INF/signatures-3.xml", &theirs)]));
    let ours = ask(&[("META-INF/signatures-3.xml", &theirs)]);
    let whole = |s: &DocumentSignature| s.coverage == Coverage::Whole;
    assert!(!ours.iter().any(whole));
    // The list of files other zips have, as most signing programs write it.
    const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
    let list = |kind: &str, path: &str| {
        format!(
            "<manifest:manifest xmlns:manifest=\"{MANIFEST}\"><manifest:file-entry manifest:media-type=\"application/vnd.etsi.asic-s+zip\" manifest:full-path=\"/\"/><manifest:file-entry manifest:media-type=\"{kind}\" manifest:full-path=\"{path}\"/></manifest:manifest>"
        )
    };
    let name = "META-INF/manifest.xml";
    assert!(!told(&[(name, &list("text/plain", "Contract.txt"))]));
    assert!(told(&[(name, &list("The rent is 900.", "Contract.txt"))]));
    assert!(told(&[(name, &list("text/plain", "The rent is 900."))]));
}

/// Many people sign a large file whose objects are in one object stream.
#[test]
fn a_large_file_with_many_signers_is_read_through() {
    use super::hostile_tests::{listed, stream};
    let (ana, bo) = people();
    // Pages by the hundred, and text that hardly gets smaller.
    let mut state = 1u64;
    let filler: String = (0..500_000)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            format!("{:08x}", state >> 32)
        })
        .collect();
    let kids: String = (200..1000).map(|i| format!("{i} 0 R ")).collect();
    let mut objects = vec![
        (1, "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R>>".to_owned()),
        (2, format!("<</Type/Pages/Kids[{kids}]/Count 800>>")),
        (5, "<</Fields[]/SigFlags 3>>".to_owned()),
    ];
    for i in 200..1000 {
        objects.push((i, "<</Type/Page/Parent 2 0 R/MediaBox[0 0 9 9]>>".into()));
    }
    objects.push((1000, format!("({filler})")));
    let (mut index, mut data) = (String::new(), String::new());
    for (number, object) in &objects {
        index += &format!("{number} {} ", data.len());
        data += &format!("{object}\n");
    }
    let entries = format!("/Type/ObjStm/N {}/First {}", objects.len(), index.len());
    let held = stream(&entries, format!("{index}{data}").as_bytes());
    let head = b"%PDF-1.7\n";
    let mut rows = Vec::new();
    let mut ranges = String::new();
    for (i, (number, _)) in objects.iter().enumerate() {
        ranges += &format!("{number} 1 ");
        rows.push(2);
        rows.extend(98u32.to_be_bytes());
        rows.extend((i as u16).to_be_bytes());
    }
    rows.push(1);
    rows.extend((head.len() as u32).to_be_bytes());
    rows.extend([0, 0]);
    let mut file = listed(
        head,
        &[(98, held)],
        &format!("/W[1 4 2]/Index[{ranges}98 1]/Size 2000"),
        &rows,
    );
    for i in 0..25u32 {
        let (field, signature) = (1100 + 2 * i, 1101 + 2 * i);
        let entries = format!("<<{HIDDEN}/FT/Sig/T(S{i})/V {signature} 0 R>>");
        let made = unsigned(&[(field, &entries), (signature, "<<{signature}>>")]);
        let who = if i == 0 { &ana } else { &bo };
        file = pdf_signed(pdf_more(&file, &made, ""), who);
    }
    assert!(file.len() > 2_000_000);
    let report = World::new(&[], &[]).ask_of("a.pdf", &file, NOW);
    assert_eq!(report.signatures.len(), 25);
    for s in &report.signatures {
        assert_eq!(s.integrity, Integrity::Intact);
    }
    assert_eq!(report.signatures[24].coverage, Coverage::Whole);
}

/// An issuer asked now that still signs its answers with SHA-1 has said
/// what it said; one kept in a file is anybody's.
#[test]
fn an_answer_asked_for_now_may_be_signed_with_sha_1() {
    use crate::manage::smime::revocation::{FakeFetcher, Status, ocsp_status};
    let authority = Kind {
        authority: true,
        ..Kind::default()
    };
    let ca = Party::new("CA", None, &authority);
    let ana = Party::new("Ana", Some(&ca), &Kind::default());
    let url = "http://ocsp.example.org/";
    let now = chrono::Utc::now().timestamp();
    let answer = ca.answer_sha1(&ana.certificate, &ca.certificate, now - 60);
    let fake = FakeFetcher::with(&[(url, answer)]);
    assert_eq!(
        ocsp_status(&ana.certificate, &ca.certificate, url, &fake),
        Status::Good
    );
}

/// A manifest whose signature doesn't match says what nobody signed, so
/// another signature in the container names it as not covered.
#[test]
fn a_manifest_changed_after_signing_isnt_covered_by_another_signature() {
    let read =
        |name: &str| crate::sys::fs::read(format!("tests/fixtures/esign/later/{name}")).unwrap();
    let mut from =
        zip::ZipArchive::new(std::io::Cursor::new(read("extended-cades.asice"))).unwrap();
    let mut other =
        zip::ZipArchive::new(std::io::Cursor::new(read("extended-xades.asice"))).unwrap();
    let ask = |from: &mut zip::ZipArchive<_>, other: &mut zip::ZipArchive<_>, changed: bool| {
        use std::io::{Read as _, Write as _};
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let mut put = |name: &str, data: &[u8]| {
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file(name, options).unwrap();
            zip.write_all(data).unwrap();
        };
        for i in 0..from.len() {
            let mut file = from.by_index(i).unwrap();
            let name = file.name().unwrap().into_owned();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            if changed && name.ends_with("ASiCManifest001.xml") {
                let text = String::from_utf8(data).unwrap();
                let pay = text.replacen("<ds:DigestMethod", "Pay 900.<ds:DigestMethod", 1);
                assert_ne!(pay, text);
                data = pay.into_bytes();
            }
            put(&name, &data);
        }
        let mut data = Vec::new();
        let mut file = other.by_name("META-INF/signatures0.xml").unwrap();
        file.read_to_end(&mut data).unwrap();
        put("META-INF/signatures0.xml", &data);
        let bytes = zip.finish().unwrap().into_inner();
        World::new(&[], &[])
            .ask_of("a.asice", &bytes, NOW)
            .signatures
    };
    let as_signed = ask(&mut from, &mut other, false);
    assert_eq!(as_signed.len(), 2);
    assert!(
        as_signed.iter().all(|s| s.coverage == Coverage::Whole),
        "{as_signed:?}"
    );
    let changed = ask(&mut from, &mut other, true);
    assert!(
        !changed.iter().any(|s| s.coverage == Coverage::Whole),
        "{changed:?}"
    );
}
