//! What a fourth reading found: names that pass for others, and time that
//! wasn't looked at.
use super::read::{self, Attached};
use super::testing::*;
use super::*;
use crate::manage::smime::budget::Budget;
use crate::manage::smime::testing::{Kind, Party};
use std::time::Instant;

/// 1 June 2026.
const NOW: i64 = 1_780_315_200;

/// Letters and marks drawn as others, which a reader can't tell apart.
#[test]
fn a_detached_signature_isnt_of_a_file_whose_name_passes_for_anothers() {
    let ana = Party::new("Ana", None, &Kind::default());
    let (forged, genuine) = (b"The rent is 900.".to_vec(), b"The rent is 100.".to_vec());
    let signature = ana.detached(&genuine, false);
    let world = World::new(&[], &[]);
    let mut passed = Vec::new();
    for (shown, name) in [
        ("Invoice.pdf", "lnvoice.pdf"),
        ("Bill.pdf", "Bi11.pdf"),
        ("Bill.pdf", "Bi||.pdf"),
        ("Contract-1.pdf", "Contract\u{2011}1.pdf"),
        ("Contract-1.pdf", "Contract\u{2013}1.pdf"),
        ("Contract-1.pdf", "Contract\u{2212}1.pdf"),
        ("Contract-1.pdf", "Contract\u{2010}l.pdf"),
    ] {
        let of = format!("{name}.p7s");
        let files = [
            Attached::whole(&of, || Some(signature.clone())),
            Attached::whole(shown, || Some(forged.clone())),
            Attached::whole(name, || Some(genuine.clone())),
        ];
        let s = world.each(&files, NOW).remove(0).unwrap();
        if s.integrity != Integrity::Unchecked(Unchecked::OtherFiles) {
            passed.push(name);
        }
    }
    assert!(passed.is_empty(), "{passed:?}");
}

/// The clock is looked at for each signature, though nothing else spends.
#[test]
fn judging_ends_with_its_time() {
    let ana = Party::new("Ana", None, &Kind::default());
    let file = agreement(&ana, &[&ana.certificate]).into_bytes();
    let files = [Attached::whole("a.xml", || Some(file.clone()))];
    let found = read::read(&files, 0, &Budget::new()).found;
    let world = World::new(&[], &[]);
    let report = world.judged(found, NOW, Budget::until(Instant::now()));
    assert_eq!(
        report.signatures[0].integrity,
        Integrity::Unchecked(Unchecked::TooMuch)
    );
}

/// XML that says it is signed and is too large to read isn't unsigned.
#[test]
fn a_file_too_large_to_read_isnt_called_unsigned() {
    let ana = Party::new("Ana", None, &Kind::default());
    let mut file = agreement(&ana, &[&ana.certificate]);
    file.push_str(&" ".repeat(33 << 20));
    let report = World::new(&[], &[]).look("a.xml", file.as_bytes(), NOW);
    assert_eq!(
        report.unwrap().signatures[0].integrity,
        Integrity::Unchecked(Unchecked::Unsupported)
    );
}
