//! What Picacho's own preview (hayro) shows of PDFs that were added to in
//! ways meant to show one thing to it and another to who checks them.
use super::testing::*;
use super::third_review_tests::{put_back, rebuilt};
use super::*;
use crate::manage::smime::testing::{Kind, Party};

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;

/// The first page's content, as the preview reads it.
fn shown(file: &[u8]) -> String {
    let pdf = hayro::hayro_syntax::Pdf::new(file.to_vec()).unwrap();
    let content = pdf.pages()[0].page_stream().unwrap().to_vec();
    String::from_utf8_lossy(&content).into_owned()
}

#[test]
fn a_page_the_preview_shows_otherwise_is_never_said_to_be_as_signed() {
    let ana = Party::new("Ana", None, &Kind::default());
    let file = pdf_agreement(&ana, &[]);
    let said = |file: &[u8]| {
        let s = World::new(&[], &[])
            .ask_of("a.pdf", file, NOW)
            .signatures
            .remove(0);
        (s.integrity, s.coverage)
    };
    assert!(shown(&file).contains("(a)"));
    assert_eq!(said(&file), (Integrity::Intact, Coverage::Whole));
    // It takes the last object it finds.
    let rebuilt = rebuilt(&file);
    assert!(shown(&rebuilt).contains("(b)"));
    assert_eq!(
        said(&rebuilt),
        (
            Integrity::Unchecked(Unchecked::Ambiguous),
            Coverage::Unknown
        )
    );
    // By its sections nothing changed; they aren't gone by here.
    let put_back = put_back(&file);
    assert!(shown(&put_back).contains("(a)"));
    assert_eq!(said(&put_back), (Integrity::Intact, Coverage::AddedTo));
}
