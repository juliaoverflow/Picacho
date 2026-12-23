use super::super::super::attachment_preview_tests::seeded_with;
use super::super::super::tests::{act, frame};
use super::*;
use std::prelude::v1::test;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/esign/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// A signature with nothing against it.
fn good() -> DocumentSignature {
    let mut s = Report::staged(true).signatures.remove(0);
    s.coverage = Coverage::Whole;
    s
}

fn says(s: &DocumentSignature, id: &str) -> bool {
    lines(s).iter().any(|(_, text)| text == id)
}

/// The headline never gives more than what was checked: a name alone only
/// where an authority vouches for it, green only with nothing left out.
#[test]
fn the_headline_claims_only_what_was_checked() {
    assert_eq!(headline(&good()).0, Tone::Good);
    assert_eq!(headline(&good()).1, "Signed by Ana Kask");
    let doubts: [fn(&mut DocumentSignature); 7] = [
        |s| s.coverage = Coverage::AddedTo,
        |s| s.revocation = Revocation::RevokedLater(0),
        |s| s.coverage = Coverage::Part,
        |s| s.revocation = Revocation::NotAsked,
        |s| s.revocation = Revocation::NotPublished,
        |s| s.revocation = Revocation::Unknown("offline".into()),
        |s| s.voucher = Voucher::Nobody,
    ];
    for doubt in doubts {
        let mut s = good();
        doubt(&mut s);
        assert_ne!(headline(&s).0, Tone::Good, "{s:?}");
    }
    let mut s = good();
    s.voucher = Voucher::Nobody;
    assert_eq!(
        headline(&s).1,
        "Signed in the name of Ana Kask, not confirmed"
    );
    let mut s = good();
    s.fault = Some(Fault::Ended(0));
    assert_eq!(headline(&s).0, Tone::Doubt);
    s.revocation = Revocation::Revoked;
    assert_eq!(headline(&s).0, Tone::Bad);
    // The file being only partly signed shows closed too.
    let mut s = good();
    s.coverage = Coverage::Part;
    assert!(shortfall(&s).is_some());
}

/// Something added after a signature is never played down, however well the
/// signature itself stands.
#[test]
fn what_was_added_later_is_said_first() {
    const ADDED: &str =
        "Something was added after this signature. What's shown may not be what was signed.";
    let mut s = good();
    s.coverage = Coverage::AddedTo;
    assert_eq!(headline(&s).0, Tone::Plain);
    assert_eq!(shortfall(&s).as_deref(), Some(ADDED));
    assert!(says(&s, ADDED) && !says(&s, "It covers the whole file."));
}

/// The files a signature is of, where they aren't the attachment itself.
#[test]
fn files_signed_and_not_are_named() {
    let mut s = good();
    s.of = vec!["Contract.txt".into(), "Annex.txt".into()];
    assert!(says(&s, "It covers Contract.txt, Annex.txt."));
    assert!(!says(&s, "It covers the whole file."));
    // Closed too: the name says which of two files it is.
    assert!(covered_files(&s).is_some());
    s.leaves = vec!["Note.txt".into()];
    s.coverage = Coverage::Part;
    assert_eq!(shortfall(&s).as_deref(), Some("It doesn't cover Note.txt."));
    assert_ne!(headline(&s).0, Tone::Good);
    s.integrity = Integrity::Altered;
    assert!(covered_files(&s).is_none());
    assert!(says(
        &s,
        "The signature doesn't match Contract.txt, Annex.txt."
    ));
}

#[test]
fn a_countrys_list_is_named_by_the_country() {
    assert!(says(
        &good(),
        "Certificate from Example Trust Services, on the EU trusted list (Estonia)."
    ));
}

#[test]
fn nothing_is_said_of_a_signature_that_doesnt_match() {
    for integrity in [
        Integrity::Altered,
        Integrity::Unchecked(Unchecked::Weak),
        Integrity::Unchecked(Unchecked::Unsupported),
        Integrity::Unchecked(Unchecked::Ambiguous),
        Integrity::Unchecked(Unchecked::NotYet),
    ] {
        let mut s = good();
        s.integrity = integrity;
        assert_eq!(lines(&s).len(), 1);
        assert_ne!(headline(&s).0, Tone::Good);
        assert!(!headline(&s).1.contains("Ana"));
    }
}

#[test]
fn what_isnt_known_is_said_to_be() {
    let s = good();
    assert!(says(&s, "Qualified electronic signature (eIDAS)."));
    let mut s = Report::staged(false).signatures.remove(0);
    assert!(says(
        &s,
        "Not checked: whether it is a qualified signature (eIDAS)."
    ));
    assert!(says(
        &s,
        "Not checked: whether the certificate was revoked."
    ));
    s.qualified = Qualified::Unknown(Doubt::Revocation);
    s.revocation = Revocation::Unknown(String::new());
    assert!(says(&s, "Unknown: whether the certificate was revoked."));
    assert!(says(
        &s,
        "Unknown: whether it is a qualified signature (eIDAS). It isn't known that the certificate is still good."
    ));
}

/// Opening a message with a signed PDF and an unsigned one shows whose the
/// first is, and nothing about the other.
#[gpui::test]
fn a_signed_attachment_says_who_signed_it(cx: &mut TestAppContext) {
    let (view, cx, _) = seeded_with(
        cx,
        &[
            ("signed.pdf", "application/pdf", fixture("pdf/pades.pdf")),
            ("plain.pdf", "application/pdf", fixture("pdf/unsigned.pdf")),
            ("invoice.xml", "text/xml", fixture("xml/enveloped.xml")),
        ],
    );
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    let of = |view: &Entity<MailApp>, cx: &mut VisualTestContext, name: &str| {
        view.read_with(cx, |this, _| {
            let m = this.selected_ref().unwrap();
            let i = m.attachments().iter().position(|a| a.name == name).unwrap();
            (i, this.document_signature_lines(m, i))
        })
    };
    for name in ["signed.pdf", "invoice.xml"] {
        let (_, lines) = of(&view, cx, name);
        assert_eq!(lines.len(), 1, "{name}");
        assert!(lines[0].0.contains("Ana") && lines[0].0.contains("not confirmed"));
    }
    let (plain, lines) = of(&view, cx, "plain.pdf");
    assert!(lines.is_empty());
    assert!(
        cx.debug_bounds(Box::leak(
            format!("document-signatures-{plain}").into_boxed_str()
        ))
        .is_none()
    );
    let (i, _) = of(&view, cx, "signed.pdf");
    let selector: &'static str = Box::leak(format!("document-signatures-{i}").into_boxed_str());
    let closed = cx.debug_bounds(selector).expect("shown under its row");
    act(&view, Action::Document(DocumentAction::Details(i)), cx);
    frame(cx);
    let open = cx.debug_bounds(selector).unwrap();
    assert!(open.size.height > closed.size.height);
}

/// A large file, and a signature of one, wait until the person opens the
/// details. A large one without a signature shows nothing.
#[gpui::test]
fn large_files_are_checked_when_asked(cx: &mut TestAppContext) {
    let large = vec![b'x'; 11 << 20];
    let mut plain = fixture("pdf/unsigned.pdf");
    plain.extend(&large);
    let (view, cx, _) = seeded_with(
        cx,
        &[
            ("Contract 1.txt", "text/plain", large),
            (
                "Contract 1.txt.p7s",
                "application/pkcs7-signature",
                fixture("later/Contract 1.txt.p7s"),
            ),
            ("plain.pdf", "application/pdf", plain),
        ],
    );
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    let integrity = |view: &Entity<MailApp>, cx: &mut VisualTestContext, i: usize| {
        view.read_with(cx, |this, _| {
            let m = this.selected_ref().unwrap();
            let (_, report) = this.report_on(m, i)?;
            Some(report.signatures[0].integrity)
        })
    };
    assert_eq!(integrity(&view, cx, 0), None);
    assert_eq!(integrity(&view, cx, 2), None);
    assert_eq!(
        integrity(&view, cx, 1),
        Some(Integrity::Unchecked(Unchecked::NotYet))
    );
    act(&view, Action::Document(DocumentAction::Details(1)), cx);
    cx.run_until_parked();
    // It is of another file by that name.
    assert_eq!(integrity(&view, cx, 1), Some(Integrity::Altered));
}

/// A `.p7m` offers the file in it, and a signature on its own names the
/// attachment it is of.
#[gpui::test]
fn a_signed_file_can_be_opened_from_its_signature(cx: &mut TestAppContext) {
    let (view, cx, _) = seeded_with(
        cx,
        &[
            (
                "Contract.txt.p7m",
                "application/pkcs7-mime",
                fixture("later/Contract.txt.p7m"),
            ),
            (
                "Contract 1.txt",
                "text/plain",
                fixture("later/Contract 1.txt"),
            ),
            (
                "Contract 1.txt.p7s",
                "application/pkcs7-signature",
                fixture("later/Contract 1.txt.p7s"),
            ),
        ],
    );
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    let place = |view: &Entity<MailApp>, cx: &mut VisualTestContext, name: &str| {
        view.read_with(cx, |this, _| {
            let m = this.selected_ref().unwrap();
            m.attachments().iter().position(|a| a.name == name).unwrap()
        })
    };
    let holder = place(&view, cx, "Contract.txt.p7m");
    let signature = place(&view, cx, "Contract 1.txt.p7s");
    let (holds, of) = view.read_with(cx, |this, _| {
        let m = this.selected_ref().unwrap();
        let holds = |i| this.report_on(m, i).unwrap().1.holds.clone();
        let of = this.report_on(m, signature).unwrap().1.signatures[0]
            .of
            .clone();
        ((holds(holder), holds(signature)), of)
    });
    assert_eq!(holds, (Some("Contract.txt".to_owned()), None));
    assert_eq!(of, ["Contract 1.txt"]);
    let (account, m, part) = view.read_with(cx, |this, _| {
        let m = this.selected_ref().unwrap().clone();
        let part = m.attachments()[holder].part;
        (this.account_of(&m).unwrap(), m, part)
    });
    let backend = view.read_with(cx, |this, _| this.backend.clone());
    let path = backend.signed_content(&account, &m, part).unwrap();
    assert_eq!(path.file_name().unwrap(), "Contract.txt");
    assert_eq!(
        std::fs::read(path).unwrap(),
        fixture("later/Contract 1.txt")
    );
}

/// A container of a thousand files names a few.
#[test]
fn only_a_few_files_are_named() {
    let files: Vec<String> = (0..1000).map(|i| format!("{i}.txt")).collect();
    assert_eq!(names(&files[..2]), "0.txt, 1.txt");
    let many = names(&files);
    assert!(many.ends_with("9.txt, …"), "{many}");
}
