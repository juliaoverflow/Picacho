use super::super::super::attachment_preview_tests::seeded_with;
use super::super::super::tests::{act, frame};
use super::*;
use std::prelude::v1::test;

fn fixture(name: &str) -> Vec<u8> {
    crate::sys::fs::read(format!(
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
    assert!(!shortfall(&s).is_empty());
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
    assert_eq!(shortfall(&s), [(Tone::Doubt, ADDED.to_owned())]);
    assert!(says(&s, ADDED) && !says(&s, "It covers the whole file."));
}

/// The files a signature is of, where they aren't the attachment itself.
#[test]
fn files_signed_and_not_are_named() {
    let mut s = good();
    // Where one name could be read as two, each has a line of its own.
    s.of = FileNames::from_iter(["Annex.pdf, Contract.pdf", "Note.txt"]);
    let named = [
        (Tone::Good, "It covers:".to_owned()),
        (Tone::File, "Annex.pdf, Contract.pdf".to_owned()),
        (Tone::File, "Note.txt".to_owned()),
    ];
    assert_eq!(covered_files(&s), named);
    assert!(lines(&s).windows(3).any(|w| w == named));
    assert!(!says(&s, "It covers the whole file."));
    s.leaves = FileNames::from_iter(["Other.txt"]);
    s.coverage = Coverage::Part;
    let unsigned = [
        (Tone::Doubt, "It doesn't cover:".to_owned()),
        (Tone::File, "Other.txt".to_owned()),
    ];
    assert_eq!(shortfall(&s), unsigned);
    assert_ne!(headline(&s).0, Tone::Good);
    s.integrity = Integrity::Altered;
    assert!(covered_files(&s).is_empty());
    let all = lines(&s);
    assert_eq!(
        all[0],
        (Tone::Bad, "The signature doesn't match:".to_owned())
    );
    assert_eq!(all.len(), 3);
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

fn place(view: &Entity<MailApp>, cx: &mut VisualTestContext, name: &str) -> usize {
    view.read_with(cx, |this, _| {
        let files = this.selected_ref().unwrap().attachments();
        files.iter().position(|a| a.name == name).unwrap()
    })
}

/// What a message's own window says of attachment `i`.
fn said(view: &Entity<MailApp>, cx: &mut VisualTestContext, i: usize) -> Vec<String> {
    view.read_with(cx, |this, _| {
        let lines = this.document_signature_lines(this.selected_ref().unwrap(), i);
        lines.into_iter().map(|(text, _)| text).collect()
    })
}

fn settled(cx: &mut VisualTestContext) {
    frame(cx);
    cx.run_until_parked();
    frame(cx);
}

/// Opening a message only says which files seem to be signed, and nothing
/// of who signed them until one is checked.
#[gpui::test]
fn a_signed_attachment_says_who_signed_it_once_checked(cx: &mut TestAppContext) {
    let mut word = fixture("pdf/unsigned.pdf");
    word.extend(b"% /ByteRange");
    let (view, cx, _) = seeded_with(
        cx,
        &[
            ("signed.pdf", "application/pdf", fixture("pdf/pades.pdf")),
            ("plain.pdf", "application/pdf", fixture("pdf/unsigned.pdf")),
            ("invoice.xml", "text/xml", fixture("xml/enveloped.xml")),
            ("word.pdf", "application/pdf", word),
        ],
    );
    settled(cx);
    let plain = place(&view, cx, "plain.pdf");
    assert!(said(&view, cx, plain).is_empty());
    let row = |i: usize| -> &'static str {
        Box::leak(format!("document-signatures-{i}").into_boxed_str())
    };
    assert!(cx.debug_bounds(row(plain)).is_none());
    for name in ["signed.pdf", "invoice.xml"] {
        let i = place(&view, cx, name);
        assert_eq!(said(&view, cx, i), ["Seems to be signed"]);
        let unchecked = cx.debug_bounds(row(i)).expect("shown under its row");
        act(&view, Action::Document(DocumentAction::Check(i)), cx);
        settled(cx);
        let lines = said(&view, cx, i);
        assert_eq!(lines.len(), 1, "{name}");
        assert!(lines[0].contains("Ana") && lines[0].contains("not confirmed"));
        let open = cx.debug_bounds(row(i)).unwrap();
        assert!(open.size.height > unchecked.size.height);
        act(&view, Action::Document(DocumentAction::Details(i)), cx);
        frame(cx);
        assert!(cx.debug_bounds(row(i)).unwrap().size.height < open.size.height);
    }
    // One that only looked it.
    let i = place(&view, cx, "word.pdf");
    assert_eq!(said(&view, cx, i), ["Seems to be signed"]);
    act(&view, Action::Document(DocumentAction::Check(i)), cx);
    settled(cx);
    assert_eq!(said(&view, cx, i), ["No signature found"]);
}

/// A check that is stopped, by Cancel or by leaving the message, says
/// nothing, and can be started again.
#[gpui::test]
fn a_check_can_be_stopped(cx: &mut TestAppContext) {
    let (view, cx, _) = seeded_with(
        cx,
        &[("signed.pdf", "application/pdf", fixture("pdf/pades.pdf"))],
    );
    settled(cx);
    // As `act` does, but without waiting for what it starts.
    let ask = |view: &Entity<MailApp>, cx: &mut VisualTestContext, action| {
        view.update(cx, |this, cx| {
            this.document_action(action, cx);
            let running = this.signed_documents.running.iter();
            running
                .map(|(.., cancel)| cancel.clone())
                .collect::<Vec<_>>()
        })
    };
    ask(&view, cx, DocumentAction::Check(0));
    // Asked for twice, it runs once.
    let running = ask(&view, cx, DocumentAction::Check(0));
    assert_eq!(running.len(), 1);
    assert!(ask(&view, cx, DocumentAction::Cancel(0)).is_empty());
    assert!(running[0].cancelled());
    settled(cx);
    assert_eq!(said(&view, cx, 0), ["Seems to be signed"]);

    let running = ask(&view, cx, DocumentAction::Check(0));
    view.update(cx, |this, _| {
        this.signed_documents.left(this.selected.as_deref());
        assert!(!running[0].cancelled());
        this.signed_documents.left(None);
    });
    assert!(running[0].cancelled());
    settled(cx);
    assert_eq!(said(&view, cx, 0), ["Seems to be signed"]);

    ask(&view, cx, DocumentAction::Check(0));
    settled(cx);
    assert!(said(&view, cx, 0)[0].contains("Ana"));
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
    settled(cx);
    let holder = place(&view, cx, "Contract.txt.p7m");
    let signature = place(&view, cx, "Contract 1.txt.p7s");
    for i in [holder, signature] {
        act(&view, Action::Document(DocumentAction::Check(i)), cx);
        settled(cx);
    }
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
        crate::sys::fs::read(path).unwrap(),
        fixture("later/Contract 1.txt")
    );
}

/// A container of a thousand files names a few.
#[test]
fn only_a_few_files_are_named() {
    let files = |n: usize| (0..n).map(|i| format!("{i}.txt")).collect::<FileNames>();
    assert_eq!(about(Tone::Plain, "", &files(2)).len(), 3);
    let many = about(Tone::Plain, "", &files(1000));
    assert_eq!(many.len(), 12);
    assert_eq!(many.last().unwrap().1, "…");
}
