//! Files judged years after they were signed, by what they carry
//! (`tests/fixtures/esign/later`, made by `make_later.py`), and files that
//! hold what was signed or stand beside it.
use super::read::{Attached, held};
use super::testing::{World, service};
use super::*;

const SIGNERS: &str = "http://crl.example.org/signers.crl";
const STAMPS: &str = "http://crl.example.org/stamps.crl";
/// 1 June 2021, when they were signed, and 1 June 2026.
const SIGNED: i64 = 1_622_548_800;
const NOW: i64 = 1_780_315_200;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/esign/later/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// The two authorities on the list, and what their servers answer now.
fn world() -> World {
    let cert = |name: &str| X509::from_pem(&fixture(name)).unwrap();
    World::new(
        &[
            service("CA/QC", &cert("ca.pem")),
            service("TSA/QTST", &cert("tsa-ca.pem")),
        ],
        &[
            (SIGNERS, fixture("signers-now.crl")),
            (STAMPS, fixture("stamps-now.crl")),
        ],
    )
}

fn ask(name: &str) -> DocumentSignature {
    let mut report = world().ask_of(name, &fixture(name), NOW);
    assert_eq!(report.signatures.len(), 1, "{name}");
    report.signatures.remove(0)
}

/// Ana's certificate ended in 2022 and the timestamp's in 2023. An archive
/// timestamp from between shows that both, and the lists and answers that
/// say they were good, are from before.
#[test]
fn a_long_term_signature_outlives_its_certificate() {
    for name in [
        "pades-lta.pdf",
        "xades-lta.xml",
        "cades-lta.txt.p7m",
        "extended-xades-lta.asice",
        "extended-cades-lta.asice",
    ] {
        let s = ask(name);
        assert_eq!(s.integrity, Integrity::Intact, "{name}");
        assert_eq!(s.signer, "Ana");
        let stamp = s.stamp.unwrap();
        assert_eq!((stamp.at, stamp.proven), (SIGNED, true), "{name}");
        assert!(!s.bad_stamp, "{name}");
        assert_eq!(s.fault, None, "{name}");
        assert_eq!(s.revocation, Revocation::GoodThen, "{name}");
        assert_eq!(s.qualified, Qualified::Signature, "{name}");
    }
}

/// Without the archive timestamp nothing shows when the rest is from: the
/// timestamp's own certificate has ended since.
#[test]
fn validation_data_alone_isnt_proof_of_when_it_is_from() {
    for name in ["pades-lt.pdf", "xades-lt.xml", "cades-lt.txt.p7m"] {
        let s = ask(name);
        assert_eq!(s.integrity, Integrity::Intact, "{name}");
        assert!(!s.stamp.unwrap().proven, "{name}");
        assert!(matches!(s.fault, Some(Fault::Ended(_))), "{name}");
        assert!(!s.revocation.settled(), "{name}");
        assert_eq!(s.qualified, Qualified::Unknown(Doubt::Certificate));
    }
    // Asked in time, it was enough: the timestamp's certificate was good,
    // and the signer's had been when it was made.
    let then = SIGNED + 20 * 86_400;
    let s = world()
        .ask_of("pades-lt.pdf", &fixture("pades-lt.pdf"), then)
        .signatures
        .remove(0);
    assert!(s.stamp.unwrap().proven && s.revocation.settled());
    assert_eq!(s.qualified, Qualified::Signature);
}

/// Revoked after the signature is shown to have been there, and before.
#[test]
fn when_a_certificate_was_revoked_is_held_against_when_it_signed() {
    let later = ask("pades-revoked-later.pdf");
    assert_eq!(later.revocation, Revocation::RevokedLater(SIGNED + 302_400));
    assert_eq!(later.qualified, Qualified::Signature);
    let before = ask("pades-revoked-before.pdf");
    assert_eq!(before.revocation, Revocation::Revoked);
    assert_eq!(before.qualified, Qualified::Unknown(Doubt::Revocation));
}

/// What an archive timestamp is of, changed: it is no proof any more, and
/// with it goes what it showed.
#[test]
fn an_archive_timestamp_is_of_every_byte_it_says() {
    let changed = |name: &str, from: &str, to: &str| {
        let mut file = fixture(name);
        let at = memchr::memmem::rfind(&file, from.as_bytes()).unwrap();
        file.splice(at..at + from.len(), to.bytes());
        let s = world().ask_of(name, &file, NOW).signatures.remove(0);
        assert_eq!(s.integrity, Integrity::Intact, "{name}");
        assert!(!s.stamp.is_some_and(|s| s.proven), "{name}");
        assert_ne!(s.qualified, Qualified::Signature, "{name}");
    };
    changed("pades-lta.pdf", "/DSS", "/DSX");
    let property = "<x141:TimeStampValidationData>";
    changed(
        "xades-lta.xml",
        property,
        &property.replace('>', " Id=\"a\">"),
    );
}

/// Revocation data by another authority, or about another certificate, says
/// nothing, wherever it is from.
#[test]
fn evidence_speaks_only_for_its_own() {
    use crate::manage::smime::evidence::Answer;
    let cert = |name: &str| X509::from_pem(&fixture(name)).unwrap();
    let (ca, other) = (cert("ca.pem"), cert("tsa-ca.pem"));
    let (ana, bo) = (cert("ana.pem"), cert("bo.pem"));
    let answer = Answer::ocsp(&fixture("answer.ocsp")).unwrap();
    let said = answer.words(&ana, &ca, &[]);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].revoked, None);
    assert!(answer.words(&bo, &ca, &[]).is_empty());
    assert!(answer.words(&ana, &other, &[]).is_empty());
    let mut bytes = fixture("answer.ocsp");
    let last = bytes.len() - 400;
    bytes[last] ^= 1;
    let changed = Answer::ocsp(&bytes);
    assert!(changed.is_none_or(|a| a.words(&ana, &ca, &[]).is_empty()));
    // A list now, long after Ana's certificate ended, doesn't clear her.
    let list = Answer::list(&fixture("signers-now.crl")).unwrap();
    assert!(list.words(&ana, &ca, &[]).is_empty());
    assert_eq!(list.words(&bo, &ca, &[]).len(), 1);
    assert!(list.words(&bo, &other, &[]).is_empty());
    for cut in (0..bytes.len()).step_by(11) {
        if let Some(answer) = Answer::ocsp(&fixture("answer.ocsp")[..cut]) {
            assert!(answer.words(&ana, &ca, &[]).is_empty());
        }
    }
}

/// An answer by a responder that an authority, itself not a root, gave the
/// task to (RFC 6960 §4.2.2.2).
#[test]
fn a_responder_of_an_authority_below_a_root_is_taken() {
    use crate::manage::smime::revocation::{FakeFetcher, Status, ocsp_status};
    use crate::manage::smime::testing::{Kind, OCSP_SIGNING, Party};
    let ca_kind = Kind {
        authority: true,
        ..Kind::default()
    };
    let root = Party::new("Root", None, &ca_kind);
    let ca = Party::new("CA", Some(&root), &ca_kind);
    let ana = Party::new("Ana", Some(&ca), &Kind::default());
    let responder = |by: &Party, purposes: &[&str]| {
        let kind = Kind {
            purposes,
            ..Kind::default()
        };
        Party::new("Responder", Some(by), &kind)
    };
    let now = chrono::Utc::now().timestamp();
    let url = "http://ocsp.example.org/";
    let status = |answer: Vec<u8>| {
        let fake = FakeFetcher::with(&[(url, answer)]);
        assert!(fake.get(url).is_ok());
        ocsp_status(&ana.certificate, &ca.certificate, url, &fake)
    };
    let good = responder(&ca, &[OCSP_SIGNING]);
    let answer = |by: &Party| by.answer(&ana.certificate, &ca.certificate, now - 60, None);
    assert_eq!(status(answer(&good)), Status::Good);
    assert_eq!(status(answer(&ca)), Status::Good);
    let revoked = good.answer(&ana.certificate, &ca.certificate, now - 60, Some(now - 600));
    assert_eq!(status(revoked), Status::Revoked);
    // Not for answering, and not this authority's.
    for by in [responder(&ca, &[]), responder(&root, &[OCSP_SIGNING])] {
        assert!(matches!(status(answer(&by)), Status::Unknown(_)));
    }
}

fn coverage(name: &str) -> (Integrity, Coverage) {
    let s = ask(name);
    (s.integrity, s.coverage)
}

/// What came after a signature, by pyHanko.
#[test]
fn what_was_added_to_a_pdf_is_told() {
    let none = Later::default();
    let filled = Later {
        filled: true,
        ..none
    };
    let comments = Later {
        comments: true,
        ..none
    };
    let validation = Later {
        validation: true,
        ..none
    };
    let forbidden = |later: Later| Later {
        forbidden: true,
        ..later
    };
    let pages = Later {
        pages: true,
        ..none
    };
    let other = Later {
        other: true,
        ..none
    };
    assert_eq!(coverage("form.pdf"), (Integrity::Intact, Coverage::Whole));
    for (name, later) in [
        ("form-filled.pdf", filled),
        ("form-commented.pdf", comments),
        ("form-rewritten.pdf", pages),
        // The page isn't touched; the font it is written in is.
        ("form-redefined.pdf", pages),
        // A comment that runs something is no comment.
        ("form-script.pdf", other),
        // What the signer allowed (§12.8.2.2).
        ("certified-1-filled.pdf", forbidden(filled)),
        ("certified-2-filled.pdf", filled),
        ("certified-3-filled.pdf", filled),
        ("certified-1-commented.pdf", forbidden(comments)),
        ("certified-2-commented.pdf", forbidden(comments)),
        ("certified-3-commented.pdf", comments),
        // EN 319 142-1 §5.4.2.3 and §5.4.3: always allowed.
        ("certified-1-stamped.pdf", validation),
        ("certified-3-stamped.pdf", validation),
        ("locked-filled.pdf", forbidden(filled)),
        ("pades-lta.pdf", validation),
    ] {
        let found = coverage(name);
        assert_eq!(
            found,
            (Integrity::Intact, Coverage::AddedTo(later)),
            "{name}"
        );
    }
    let name = "form-signed-filled.pdf";
    let report = world().ask_of(name, &fixture(name), NOW);
    let coverages: Vec<Coverage> = report.signatures.iter().map(|s| s.coverage).collect();
    let both = Later {
        signatures: true,
        filled: true,
        ..none
    };
    assert_eq!(
        coverages,
        [Coverage::AddedTo(both), Coverage::AddedTo(filled)]
    );
}

/// Bytes nothing accounts for, sections that don't add up, and objects
/// where the sections don't say: changed.
#[test]
fn what_isnt_recognized_counts_as_changed() {
    let form = fixture("form.pdf");
    let after = |more: &[u8]| {
        let file = [&*form, more].concat();
        let s = world().ask_of("a.pdf", &file, NOW).signatures.remove(0);
        assert_eq!(s.integrity, Integrity::Intact);
        match s.coverage {
            Coverage::AddedTo(later) => later,
            other => panic!("{other:?}"),
        }
    };
    let at = memchr::memmem::rfind(&form, b"startxref").unwrap();
    let previous: String = String::from_utf8_lossy(&form[at + 10..])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let base = form.len();
    let section = |objects: &str, entries: &str, extra: &str| {
        let xref = base + 1 + objects.len();
        format!(
            "\n{objects}xref\n{entries}trailer<</Size 90/Root 1 0 R/Prev {previous}{extra}>>\nstartxref\n{xref}\n%%EOF\n"
        )
    };
    let note = "80 0 obj<</Type/Font>>endobj\n";
    let entry = format!("80 1\n{:010} 00000 n \n", base + 1);
    // One nothing leads to is nothing.
    assert_eq!(
        after(section(note, &entry, "").as_bytes()),
        Later::default()
    );
    let odd = |more: String| assert!(after(more.as_bytes()).other, "{more}");
    odd("8 0 obj<</Type/Annot>>endobj\n".into());
    odd("trailing words".into());
    // Not listed, listed elsewhere, listed and not there.
    let moved = format!("80 1\n{:010} 00000 n \n", base + 2);
    odd(section(&format!("{note}81 0 obj 5 endobj\n"), &entry, ""));
    odd(section(note, &moved, ""));
    odd(section("", &entry, ""));
    // Words between, an object in a comment, one freed.
    odd(section(&format!("{note}words\n"), &entry, ""));
    odd(section(&format!("{note}% 81 0 obj 5 endobj\n"), &entry, ""));
    odd(section("", "4 1\n0000000000 00001 f \n", ""));
    // Encrypted since, and older than what was signed.
    odd(section(note, &entry, "/Encrypt<<>>"));
    odd(section(note, &entry, "").replace(&format!("/Prev {previous}"), "/Prev 9"));
}

#[test]
fn a_container_names_the_files_signed_and_the_others() {
    let both = ["Contract 1.txt", "annex/heat.txt"];
    for (name, of) in [
        ("simple-cades.asics", &both[..1]),
        ("simple-xades.asics", &both[..1]),
        ("extended-xades.asice", &both),
        ("extended-cades.asice", &both),
    ] {
        let s = ask(name);
        assert_eq!(
            (s.integrity, s.coverage),
            (Integrity::Intact, Coverage::Whole),
            "{name}"
        );
        assert_eq!(s.of, of, "{name}");
        assert!(s.leaves.is_empty());
    }
    let more = ask("extended-more.asice");
    assert_eq!(more.coverage, Coverage::Part);
    assert_eq!(
        (&more.of[..], &more.leaves[..]),
        (&both.map(str::to_owned)[..], &["note.txt".to_owned()][..])
    );
    let changed = ask("extended-changed.asice");
    assert_eq!(changed.integrity, Integrity::Altered);
    assert!(changed.signer.is_empty());
}

/// Zips two programs could read differently, or that grow without end.
#[test]
fn a_container_that_cant_be_read_one_way_isnt_checked() {
    use std::io::Write as _;
    let build = |files: &[(&str, &[u8])]| {
        let mut out = std::io::Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut out);
        for (name, data) in files {
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file(*name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
        out.into_inner()
    };
    let of = |bytes: &[u8]| {
        let report = world().ask_of("a.asice", bytes, NOW);
        report.signatures[0].integrity
    };
    let damaged = Integrity::Unchecked(Unchecked::Damaged);
    // A file under another name in one place than in the other.
    let mut renamed = fixture("extended-xades.asice");
    let at = memchr::memmem::find(&renamed, b"annex/heat.txt").unwrap();
    renamed[at] = b'b';
    assert_eq!(of(&renamed), damaged);
    // Two of one name.
    let mut twice = build(&[("Contract.txt", b"1"), ("Contrac2.txt", b"2")]);
    while let Some(at) = memchr::memmem::find(&twice, b"Contrac2") {
        twice[at + 7] = b't';
    }
    assert_eq!(of(&twice), damaged);
    assert_eq!(of(b"PK\x03\x04 and no more"), damaged);
    let huge = vec![0; 101 << 20];
    let bomb = build(&[("a", &huge), ("META-INF/signatures.xml", b"<a/>")]);
    assert_eq!(of(&bomb), Integrity::Unchecked(Unchecked::Unsupported));
}

/// The reports on several attachments together.
fn beside(files: &[(&str, Vec<u8>)]) -> Vec<Option<DocumentSignature>> {
    let attached: Vec<Attached> = files
        .iter()
        .map(|(name, bytes)| Attached::new(name, "", || Some(bytes.clone())))
        .collect();
    world().each(&attached, NOW)
}

#[test]
fn a_signature_on_its_own_finds_its_file() {
    let contract = ("Contract 1.txt", fixture("Contract 1.txt"));
    let decoy = ("Notes.txt", b"Nothing here.\n".to_vec());
    for name in ["Contract 1.txt.p7s", "Contract 1.txt.xades"] {
        let signature = fixture(name);
        let found = beside(&[decoy.clone(), (name, signature.clone()), contract.clone()]);
        assert!(found[0].is_none() && found[2].is_none());
        let s = found[1].clone().unwrap();
        assert_eq!(
            (s.integrity, s.coverage),
            (Integrity::Intact, Coverage::Whole),
            "{name}"
        );
        assert_eq!(
            (s.signer.as_str(), &s.of[..]),
            ("Bo", &["Contract 1.txt".to_owned()][..])
        );
        // Changed since, and not there.
        let changed = ("Contract 1.txt", b"The rent is 900 a month.\n".to_vec());
        let s = beside(&[(name, signature.clone()), changed])[0]
            .clone()
            .unwrap();
        assert_eq!(s.integrity, Integrity::Altered, "{name}");
        assert_eq!(s.of, ["Contract 1.txt"]);
        let s = beside(&[(name, signature), decoy.clone()])[0]
            .clone()
            .unwrap();
        assert_eq!(
            s.integrity,
            Integrity::Unchecked(Unchecked::OtherFiles),
            "{name}"
        );
    }
    // Under another name it is still told by what is in it.
    let renamed = beside(&[
        ("signature.p7s", fixture("Contract 1.txt.p7s")),
        ("Lease.txt", contract.1.clone()),
    ]);
    let s = renamed[0].clone().unwrap();
    assert_eq!(
        (s.integrity, &s.of[..]),
        (Integrity::Intact, &["Lease.txt".to_owned()][..])
    );
    // A signed message's own isn't a document's.
    assert!(beside(&[("smime.p7s", fixture("Contract 1.txt.p7s"))])[0].is_none());
}

#[test]
fn a_file_inside_its_signature_is_checked_and_taken_out() {
    let name = "Contract.txt.p7m";
    let report = world().ask_of(name, &fixture(name), NOW);
    let signers: Vec<&str> = report
        .signatures
        .iter()
        .map(|s| s.signer.as_str())
        .collect();
    assert_eq!(signers.len(), 2);
    assert!(signers.contains(&"Ana") && signers.contains(&"Bo"));
    for s in &report.signatures {
        assert_eq!(
            (s.integrity, s.coverage),
            (Integrity::Intact, Coverage::Whole)
        );
    }
    assert_eq!(report.holds.as_deref(), Some("Contract.txt"));
    let contract = fixture("Contract 1.txt");
    let (name, content) = held(name, &fixture(name)).unwrap();
    assert_eq!((name.as_str(), &content), ("Contract.txt", &contract));
    // Signed twice over, and as text.
    let name = "Contract.txt.p7m.p7m";
    let report = world().ask_of(name, &fixture(name), NOW);
    assert_eq!(report.signatures.len(), 3);
    let (name, content) = held(name, &fixture(name)).unwrap();
    assert_eq!((name.as_str(), &content), ("Contract.txt", &contract));
    // Changed inside.
    let mut changed = fixture("Contract.txt.p7m");
    let at = memchr::memmem::find(&changed, b"rent is 100").unwrap();
    changed[at + 8] = b'9';
    let report = world().ask_of("Contract.txt.p7m", &changed, NOW);
    assert!(
        report
            .signatures
            .iter()
            .all(|s| s.integrity == Integrity::Altered)
    );
    assert!(held("a.p7m", b"nothing").is_none());
}
