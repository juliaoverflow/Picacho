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
    let doubts: [fn(&mut DocumentSignature); 6] = [
        |s| s.coverage = Coverage::AddedTo,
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

#[test]
fn nothing_is_said_of_a_signature_that_doesnt_match() {
    for integrity in [
        Integrity::Altered,
        Integrity::Unchecked(Unchecked::Weak),
        Integrity::Unchecked(Unchecked::Unsupported),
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
