use super::*;
use crate::sync::tuta::templates::{Entry, Group, Template};
use std::prelude::v1::test;

fn kept() -> Kept {
    Kept {
        read: 1,
        invitations: Vec::new(),
        groups: vec![Group {
            group: "G".into(),
            name: "Support".into(),
            writable: true,
            owned: true,
            shares: true,
            templates: vec![
                Template {
                    id: "TL/1".into(),
                    title: "Thanks".into(),
                    tag: "ty".into(),
                    contents: vec![
                        ("en".into(), "<p>Thank you</p>".into()),
                        ("de".into(), "<p>Danke</p>".into()),
                    ],
                },
                Template {
                    id: "TL/2".into(),
                    title: "Empty".into(),
                    tag: String::new(),
                    contents: vec![("en".into(), "  ".into())],
                },
            ],
            entries: vec![Entry {
                id: "KL/1".into(),
                title: "VPN".into(),
                description: "<b>How to</b>".into(),
                keywords: vec!["network".into(), "vpn".into()],
            }],
        }],
    }
}

#[test]
fn templates_come_before_entries_in_the_language_shown() {
    let texts = tuta_texts(&kept(), "de");
    assert_eq!(texts.len(), 2, "a template without text is left out");
    assert_eq!(texts[0].label, "Thanks");
    assert_eq!(texts[0].detail, "#ty");
    assert_eq!(texts[0].html, "<p>Danke</p>");
    assert!(!texts[0].entry);
    assert_eq!(texts[1].label, "VPN");
    assert_eq!(texts[1].detail, "network, vpn");
    assert!(texts[1].entry);
    assert!(texts[1].words.contains("vpn"));
    assert_eq!(tuta_texts(&kept(), "ja")[0].html, "<p>Thank you</p>");
    assert!(tuta_texts(&Kept::default(), "en").is_empty());
}
