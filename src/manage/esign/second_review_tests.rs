//! What a second reading found that made files look better than they are.
use super::read::Attached;
use super::testing::*;
use super::*;
use crate::manage::smime::testing::{DAY, Kind, Party, TIMESTAMPING};

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;
const LISTED: &str = "http://crl.example.org/listed.crl";

fn people() -> (Party, Party) {
    let party = |name| Party::new(name, None, &Kind::default());
    (party("Ana"), party("Bo"))
}

/// What came after the first signature of `file`.
fn later(file: &[u8]) -> Later {
    let s = World::new(&[], &[])
        .ask_of("a.pdf", file, NOW)
        .signatures
        .remove(0);
    assert_eq!((s.integrity, s.signer.as_str()), (Integrity::Intact, "Ana"));
    match s.coverage {
        Coverage::AddedTo(later) => later,
        other => panic!("{other:?}"),
    }
}

const HIDDEN: &str = "/Type/Annot/Subtype/Widget/Rect[0 0 0 0]";

#[test]
fn a_signature_that_shows_nothing_is_harmless() {
    let (ana, bo) = people();
    let file = pdf_signed_again(&pdf_agreement(&ana, &[]), &bo, HIDDEN);
    let later = later(&file);
    assert!(later.harmless() && later.signatures, "{later:?}");
}

/// A field for a signature laid over the page, with a look of its own or
/// not, signed or never.
#[test]
fn a_signature_field_that_shows_something_isnt_harmless() {
    let (ana, bo) = people();
    let file = pdf_agreement(&ana, &[]);
    let over = "/Type/Annot/Subtype/Widget/Rect[0 0 200 100]";
    for field in [
        over.to_owned(),
        format!("{over}/AP<</N 22 0 R>>"),
        format!("{HIDDEN}/AP<</N 4 0 R>>"),
        format!("{HIDDEN}/MK<</CA(Paid)>>"),
        "/Type/Annot/Subtype/Widget/Rect[0 0 0 1]".into(),
        "/Type/Annot/Subtype/Widget/Rect[0 0 0 0 5]".into(),
        "/Type/Annot/Subtype/Widget/Rect 4 0 R".into(),
        format!("{HIDDEN}/AA<</E<</S/JavaScript/JS(app.alert(1))>>>>"),
    ] {
        let later = later(&pdf_signed_again(&file, &bo, &field));
        assert!(!later.harmless(), "{field}: {later:?}");
    }
    // Never signed, and with a signature that doesn't match.
    let empty = pdf_more(
        &file,
        &[
            object(5, "<</Fields[6 0 R 20 0 R]/SigFlags 3>>"),
            object(20, "<</FT/Sig/T(Bo)/Rect[0 0 0 0]>>"),
        ],
        "",
    );
    assert!(!later(&empty).harmless());
    let mut other = pdf_signed_again(&file, &bo, HIDDEN);
    let at = memchr::memmem::rfind(&other, b"/T(Bo)").unwrap();
    other[at + 3] = b'C';
    assert!(!later(&other).harmless());
}

/// The document as signed refers to an object that isn't there. Put there
/// later, it is part of the page, wherever else it is listed.
#[test]
fn what_the_signed_document_refers_to_isnt_validation_data() {
    let (ana, _) = people();
    let page =
        "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents[4 0 R 50 0 R]/Annots[6 0 R]>>";
    let file = pdf_agreement(&ana, &[(3, page)]);
    let catalog = "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R/DSS<</Certs[50 0 R]>>>>";
    let shadow = pdf_more(
        &file,
        &[
            object(1, catalog),
            object(50, "<</Length 9>>stream\nBT (b) ET\nendstream"),
        ],
        "",
    );
    let found = later(&shadow);
    assert!(!found.harmless(), "{found:?}");
    // The same where nothing refers to it is validation data.
    let plain = pdf_more(
        &pdf_agreement(&ana, &[]),
        &[
            object(1, catalog),
            object(50, "<</Length 9>>stream\nBT (b) ET\nendstream"),
        ],
        "",
    );
    let found = later(&plain);
    assert!(found.harmless() && found.validation, "{found:?}");
}

/// No object has the number 0, and nothing stands in a comment.
#[test]
fn an_object_where_there_can_be_none_is_a_change() {
    let (ana, bo) = people();
    let page =
        "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents[4 0 R 0 0 R]/Annots[6 0 R]>>";
    let file = pdf_agreement(&ana, &[(3, page)]);
    let zero = pdf_more(
        &file,
        &[object(0, "<</Length 9>>stream\nBT (b) ET\nendstream")],
        "",
    );
    assert!(later(&zero).changed);
    let again = pdf_signed_again(&pdf_agreement(&ana, &[]), &bo, HIDDEN);
    let said = |comment: &str| later(&[&*again, comment.as_bytes()].concat());
    for comment in ["% 4 0 obj 5 endobj\n", "% trailer<</Root 9 0 R>>\n"] {
        assert!(said(comment).changed, "{comment}");
    }
}

/// A field the signed document lists among its validation data is a field.
#[test]
fn a_field_among_validation_data_is_still_a_field() {
    let (ana, _) = people();
    let catalog = "<</Type/Catalog/Pages 2 0 R/AcroForm 5 0 R/DSS<</Certs[30 0 R]>>>>";
    let page =
        "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Annots[6 0 R 30 0 R]>>";
    let field = "<</Type/Annot/Subtype/Widget/FT/Tx/T(sum)/Rect[0 0 100 20]/V(100)>>";
    let file = pdf_agreement(
        &ana,
        &[
            (1, catalog),
            (3, page),
            (5, "<</Fields[6 0 R 30 0 R]/SigFlags 3>>"),
            (30, field),
        ],
    );
    let changed = pdf_more(&file, &[object(30, &field.replace("100)", "900)"))], "");
    let found = later(&changed);
    assert!(!found.harmless(), "{found:?}");
}

fn ocsp_values(answer: &[u8]) -> String {
    format!(
        "<xades:RevocationValues><xades:OCSPValues><xades:EncapsulatedOCSPValue>{}</xades:EncapsulatedOCSPValue></xades:OCSPValues></xades:RevocationValues>",
        b64(answer)
    )
}

/// The one who signs chooses what the file carries: an answer from before
/// the certificate was revoked says nothing of when it signed.
#[test]
fn an_answer_from_before_the_signature_doesnt_clear_its_certificate() {
    let authority = Kind {
        authority: true,
        ..Kind::default()
    };
    let listed = Party::new("Listed CA", None, &authority);
    let stamping = Kind {
        purposes: &[TIMESTAMPING],
        ..Kind::default()
    };
    let clock = Party::new("Clock", None, &stamping);
    let signed = NOW - 300 * DAY;
    let ana = Party::new(
        "Ana",
        Some(&listed),
        &Kind {
            to: NOW - 200 * DAY,
            lists: &[LISTED],
            ..Kind::default()
        },
    );
    let services = [
        service("CA/QC", &listed.certificate),
        service("TSA/QTST", &clock.certificate),
    ];
    // The issuer's list has dropped her by now.
    let world = World::new(&services, &[(LISTED, listed.list(NOW - DAY, &[], &[]))]);
    let file = stamped(&xades(&ana, &[&ana.certificate]), &clock, signed);
    let revocation = |at: i64| {
        let answer = listed.answer(&ana.certificate, &listed.certificate, at, None);
        let s = world
            .ask(&with_property(&file, &ocsp_values(&answer)), NOW)
            .signatures
            .remove(0);
        assert!(s.stamp.unwrap().proven);
        s.revocation
    };
    let before = revocation(signed - 3 * DAY);
    assert!(!before.settled(), "{before:?}");
    assert_eq!(revocation(signed + DAY), Revocation::GoodThen);
}

/// The same without a timestamp: what the file carries says nothing of now.
#[test]
fn an_answer_in_a_file_without_a_timestamp_says_nothing_of_now() {
    let authority = Kind {
        authority: true,
        ..Kind::default()
    };
    let listed = Party::new("Listed CA", None, &authority);
    let ana = Party::new("Ana", Some(&listed), &Kind::default());
    let world = World::new(&[service("CA/QC", &listed.certificate)], &[]);
    let answer = listed.answer(&ana.certificate, &listed.certificate, NOW - 3 * DAY, None);
    let file = with_property(&xades(&ana, &[&ana.certificate]), &ocsp_values(&answer));
    let s = world.ask(&file, NOW).signatures.remove(0);
    assert!(!s.revocation.settled(), "{:?}", s.revocation);
}

/// XAdES' signed properties taken out of their signature: they still match,
/// and no longer say which certificate it is by.
#[test]
fn signed_properties_beside_their_signature_arent_passed_over() {
    let (ana, _) = people();
    let file = xades(&ana, &[&ana.certificate]);
    let doc = |text: &str| World::new(&[], &[]).ask(text, NOW).signatures.remove(0);
    assert_eq!(doc(&file).integrity, Integrity::Intact);
    let from = file.find("<xades:SignedProperties").unwrap();
    let end = "</xades:SignedProperties>";
    let to = file.find(end).unwrap() + end.len();
    let properties = file[from..to].to_owned();
    let mut moved = file.clone();
    moved.replace_range(from..to, "");
    for around in [
        properties.clone(),
        format!("<x>{properties}</x>"),
        format!(
            "<xades:QualifyingProperties xmlns:xades=\"http://uri.etsi.org/01903/v1.3.2#\">{properties}</xades:QualifyingProperties>"
        ),
        format!(
            "<ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:Object>{properties}</ds:Object></ds:Signature>"
        ),
    ] {
        // Where the whole document isn't what is signed.
        let outside = moved.replacen("<ds:Signature ", &format!("{around}<ds:Signature "), 1);
        let s = doc(&outside);
        assert_ne!(s.integrity, Integrity::Intact, "{around}");
    }
    // Part of a document is signed, and the rest is free.
    let text = "<Agreement><Text Id=\"text\">Agreed.</Text>{}</Agreement>";
    let part = xades_of(text, "text", &ana, &[&ana.certificate]);
    assert_eq!(doc(&part).integrity, Integrity::Intact);
    let from = part.find("<xades:SignedProperties").unwrap();
    let to = part.find(end).unwrap() + end.len();
    let properties = part[from..to].to_owned();
    let mut moved = part.clone();
    moved.replace_range(from..to, "");
    let outside = moved.replacen("</Agreement>", &format!("{properties}</Agreement>"), 1);
    assert_eq!(
        doc(&outside).integrity,
        Integrity::Unchecked(Unchecked::Damaged)
    );
}

/// What stands around signed content, and what says how to read it, aren't
/// signed with it. (The mutation test found both.)
#[test]
fn what_is_around_signed_content_isnt_covered() {
    let coverage = |file: &str| {
        let s = World::new(&[], &[]).ask(file, NOW).signatures.remove(0);
        assert_eq!(s.integrity, Integrity::Intact);
        s.coverage
    };
    let fixture = |name: &str| {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/esign/xml/");
        std::fs::read_to_string(format!("{folder}{name}")).unwrap()
    };
    let file = fixture("enveloping.xml");
    assert_eq!(coverage(&file), Coverage::Whole);
    let object = "<ds:Object Id=\"payload\">";
    let from = file.find(object).unwrap();
    let to = from + file[from..].find("</ds:Object>").unwrap() + "</ds:Object>".len();
    let mut around = file.clone();
    around.replace_range(
        from..to,
        &format!("<x note=\"Void\">{}</x>", &file[from..to]),
    );
    assert_eq!(coverage(&around), Coverage::Part);
    let file = fixture("enveloping-base64.xml");
    assert_eq!(coverage(&file), Coverage::Whole);
    let read_as = file.replacen("Id=\"payload\"", "Id=\"payload\" MimeType=\"text/html\"", 1);
    assert_ne!(read_as, file);
    assert_eq!(coverage(&read_as), Coverage::Part);
}

/// A list of files put in someone's signature, which leaves itself out of
/// what it signs: nobody signed the list.
#[test]
fn a_manifest_in_a_signature_that_leaves_itself_out_isnt_signed() {
    let (ana, _) = people();
    let file = testing::agreement(&ana, &[&ana.certificate]);
    let other = b"The rent is 900.".to_vec();
    let digest = b64(&crate::manage::smime::testing::sha256(&other));
    let list = format!(
        "<ds:Object><ds:Manifest><ds:Reference URI=\"Terms.txt\"><ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/><ds:DigestValue>{digest}</ds:DigestValue></ds:Reference></ds:Manifest></ds:Object></ds:Signature>"
    );
    let listed = file.replacen("</ds:Signature>", &list, 1).into_bytes();
    let files = [
        Attached::new("Contract.xml", "", || Some(listed.clone())),
        Attached::new("Terms.txt", "", || Some(other.clone())),
    ];
    let s = World::new(&[], &[]).each(&files, NOW).remove(0).unwrap();
    assert_ne!(s.integrity, Integrity::Intact, "{:?}", s.of);
    assert!(s.of.is_empty());
}

/// A signature is of the file it is named after, whatever else it matches.
#[test]
fn a_detached_signature_goes_by_its_name() {
    let (ana, _) = people();
    let (forged, genuine) = (b"The rent is 900.".to_vec(), b"The rent is 100.".to_vec());
    let signature = ana.detached(&genuine, false);
    let world = World::new(&[], &[]);
    let ask = |files: &[(&str, &Vec<u8>)]| {
        let mut attached = vec![Attached::new("Contract.pdf.p7s", "", || {
            Some(signature.clone())
        })];
        attached.extend(
            files
                .iter()
                .map(|(name, bytes)| Attached::new(name, "", || Some((*bytes).clone()))),
        );
        world.each(&attached, NOW).remove(0).unwrap().integrity
    };
    assert_eq!(ask(&[("Contract.pdf", &genuine)]), Integrity::Intact);
    assert_eq!(
        ask(&[("Contract.pdf", &forged), ("Contract (1).pdf", &genuine)]),
        Integrity::Altered
    );
    let unknown = Integrity::Unchecked(Unchecked::OtherFiles);
    // Two that show the same name, in either order.
    for other in ["Contract.pdf", "contract.PDF", "Contract.pdf\u{200e}"] {
        assert_eq!(
            ask(&[("Contract.pdf", &genuine), (other, &forged)]),
            unknown,
            "{other:?}"
        );
        assert_eq!(
            ask(&[(other, &forged), ("Contract.pdf", &genuine)]),
            unknown,
            "{other:?}"
        );
    }
    // Named after none of them.
    assert_eq!(ask(&[("Other.pdf", &genuine)]), unknown);
}

fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write as _;
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, data) in files {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(*name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

/// Files a container's signature isn't of, under names that hide them.
#[test]
fn a_file_hidden_in_a_container_is_named_or_refused() {
    let (ana, _) = people();
    let contract = b"The rent is 100.";
    let signature = ana.detached(contract, false);
    let ask = |more: &[(&str, &[u8])]| {
        let mut files: Vec<(&str, &[u8])> = vec![
            ("mimetype", b"application/vnd.etsi.asic-s+zip"),
            ("Contract.txt", contract),
            ("META-INF/signature.p7s", &signature),
        ];
        files.extend(more);
        World::new(&[], &[])
            .ask_of("a.asics", &zipped(&files), NOW)
            .signatures
            .remove(0)
    };
    let plain = ask(&[]);
    assert_eq!(
        (plain.integrity, plain.coverage),
        (Integrity::Intact, Coverage::Whole)
    );
    for name in [
        "META-INF/new-terms.pdf",
        "META-INF/../Contract.txt",
        "META-INF/a/signatures.xml",
        "Contract.txt\\",
        "..\\Contract.txt",
        "/Contract.txt",
        "a/../Contract.txt",
        "./Contract.txt",
        "a//Contract.txt",
        "CONTRACT.TXT",
        "Contract.txt\u{200e}",
        "C:Contract.txt",
        // An empty folder.
        "The rent is 900/",
    ] {
        let content: &[u8] = if name.ends_with('/') {
            b""
        } else {
            b"The rent is 900."
        };
        let s = ask(&[(name, content)]);
        assert!(
            s.integrity != Integrity::Intact
                || (s.coverage != Coverage::Whole && !s.leaves.is_empty()),
            "{name:?}: {:?} {:?} {:?}",
            s.integrity,
            s.coverage,
            s.leaves
        );
    }
    // A folder with something in it, which the writer above won't make.
    let mut folder = zipped(&[
        ("Contract.txt", contract),
        ("META-INF/signature.p7s", &signature),
        ("New-terms.pdf_", b"The rent is 900."),
    ]);
    while let Some(at) = memchr::memmem::find(&folder, b"terms.pdf_") {
        folder[at + 9] = b'/';
    }
    let s = World::new(&[], &[])
        .ask_of("a.asics", &folder, NOW)
        .signatures
        .remove(0);
    assert!(s.integrity != Integrity::Intact || s.coverage != Coverage::Whole);
    // The type it says it is, but more than that.
    let long = zipped(&[
        (
            "mimetype",
            b"The rent is 900 from June, whatever the contract says.",
        ),
        ("Contract.txt", contract),
        ("META-INF/signature.p7s", &signature),
    ]);
    let s = World::new(&[], &[])
        .ask_of("a.asics", &long, NOW)
        .signatures
        .remove(0);
    assert_ne!(s.coverage, Coverage::Whole);
}
