use super::*;
use safe_email_bridge::ids::IdTuple;

#[test]
fn templates_are_checked_before_saving() {
    let t = checked_template(
        " Thanks ",
        "ty",
        &[
            ("EN".into(), "<p>Thank you</p>".into()),
            ("de".into(), "".into()),
        ],
    )
    .unwrap();
    assert_eq!(t.title, "Thanks");
    assert_eq!(
        t.contents,
        [("en".to_owned(), "<p>Thank you</p>".to_owned())],
        "blank languages are dropped"
    );
    assert!(checked_template("", "x", &[("en".into(), "x".into())]).is_err());
    assert!(checked_template("T", "two words", &[("en".into(), "x".into())]).is_err());
    assert!(
        checked_template("T", "", &[("en".into(), " ".into())]).is_err(),
        "no text"
    );
    assert!(checked_template("T", "", &[("e n".into(), "x".into())]).is_err());
    assert!(
        checked_template(
            "T",
            "",
            &[("en".into(), "x".into()), ("EN".into(), "y".into())]
        )
        .is_err(),
        "a language once"
    );
    assert!(checked_template("T", "", &[("en".into(), "x".repeat(MAX_TEXT + 1))]).is_err());
    assert!(
        checked_template(&"t".repeat(MAX_TITLE + 1), "", &[("en".into(), "x".into())]).is_err()
    );
}

#[test]
fn entries_are_checked_before_saving() {
    let e = checked_entry(
        "VPN",
        "<b>How to</b>",
        &["network".into(), " ".into(), "Network".into(), "vpn".into()],
    )
    .unwrap();
    assert_eq!(e.keywords, ["network", "vpn"]);
    assert!(checked_entry("VPN", " ", &[]).is_err());
    assert!(checked_entry("", "x", &[]).is_err());
    let many: Vec<String> = (0..=MAX_KEYWORDS).map(|i| format!("k{i}")).collect();
    assert!(checked_entry("VPN", "x", &many).is_err());
}

#[test]
fn reading_keeps_within_bounds() {
    let id = IdTuple::new("TL", "t1");
    let t = EmailTemplate {
        title: "Hi\u{202E}\n".into(),
        tag: "hi".into(),
        contents: vec![
            ("en".into(), "Hello".into()),
            ("bad code".into(), "x".into()),
            ("de".into(), "x".repeat(MAX_TEXT + 1)),
        ],
    };
    let mut budget = MAX_TOTAL;
    let read = read_template(&id, &t, &mut budget).unwrap();
    assert_eq!(read.id, "TL/t1");
    assert_eq!(read.title, "Hi");
    assert_eq!(read.contents, [("en".to_owned(), "Hello".to_owned())]);
    assert_eq!(
        budget,
        MAX_TOTAL - "Hi".len() - "hi".len() - "en".len() - "Hello".len()
    );
    let mut small = 3;
    assert!(
        read_template(&id, &t, &mut small).is_none(),
        "past the budget"
    );
    let e = KnowledgeBaseEntry {
        title: "VPN".into(),
        description: "x".repeat(MAX_TEXT + 1),
        keywords: (0..100).map(|i| format!("k{i}")).collect(),
    };
    let read = read_entry(&IdTuple::new("KL", "e1"), &e, &mut budget).unwrap();
    assert!(read.description.is_empty());
    assert_eq!(read.keywords.len(), MAX_KEYWORDS);
}

#[test]
fn languages_are_codes() {
    assert_eq!(language(" pt-BR ").as_deref(), Some("pt-br"));
    assert_eq!(language("zh_Hant").as_deref(), Some("zh_hant"));
    for bad in ["", "e n", "x".repeat(17).as_str(), "en;"] {
        assert_eq!(language(bad), None, "{bad:?}");
    }
}
