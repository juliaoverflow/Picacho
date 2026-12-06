use super::*;

fn piece(change: Change, text: &str) -> Piece {
    Piece {
        change,
        text: text.to_owned(),
    }
}

#[test]
fn a_correction_is_struck_and_written_in() {
    let pieces = diff("I has teh report.", "I have the report.");
    assert_eq!(
        pieces,
        [
            piece(Change::Same, "I "),
            piece(Change::Removed, "has teh"),
            piece(Change::Added, "have the"),
            piece(Change::Same, " report."),
        ]
    );
    assert_eq!(changes(&pieces), 1);
}

#[test]
fn the_texts_come_back_whole() {
    let cases = [
        ("", ""),
        ("", "new text"),
        ("old text", ""),
        ("same", "same"),
        ("a b c d e", "a x c y e"),
        ("Hi  there,\n\nthanks", "Hi there,\nthanks!"),
        ("one two three", "zero one two three four"),
        ("日本語 の 文", "日本語 が 文"),
    ];
    for (a, b) in cases {
        let pieces = diff(a, b);
        assert_eq!(before(&pieces), a, "{a:?} → {b:?}");
        assert_eq!(after(&pieces), b, "{a:?} → {b:?}");
    }
    assert!(diff("", "").is_empty());
    assert_eq!(changes(&diff("same", "same")), 0);
    assert_eq!(changes(&diff("a b c d e", "a x c y e")), 2);
}

#[test]
fn only_added_or_only_removed_keeps_its_spaces() {
    let pieces = diff("one three", "one two three");
    assert_eq!(after(&pieces), "one two three");
    assert_eq!(before(&pieces), "one three");
    assert!(pieces.iter().all(|p| p.change != Change::Removed));
}

#[test]
fn a_huge_middle_shows_as_one_change() {
    let a: String = (0..3000).map(|i| format!("a{i} ")).collect();
    let b: String = (0..3000).map(|i| format!("b{i} ")).collect();
    let (a, b) = (format!("start {a}end"), format!("start {b}end"));
    let pieces = diff(&a, &b);
    assert_eq!(before(&pieces), a);
    assert_eq!(after(&pieces), b);
    assert_eq!(changes(&pieces), 1);
}

#[test]
fn word_by_word_each_word_is_its_own_change() {
    let pieces = fine("I has teh report.", "I have the report.");
    assert_eq!(
        pieces,
        [
            piece(Change::Same, "I "),
            piece(Change::Removed, "has"),
            piece(Change::Added, "have"),
            piece(Change::Same, " "),
            piece(Change::Removed, "teh"),
            piece(Change::Added, "the"),
            piece(Change::Same, " report."),
        ]
    );
    for (a, b) in [
        ("", "x y"),
        ("a b c", "a c"),
        ("one\ntwo", "one two\nthree"),
    ] {
        let pieces = fine(a, b);
        assert_eq!(
            (before(&pieces), after(&pieces)),
            (a.to_owned(), b.to_owned())
        );
    }
}
