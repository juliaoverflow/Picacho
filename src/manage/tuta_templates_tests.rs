use super::*;
use crate::sync::tuta::templates::Entry;

fn backend() -> Backend {
    let path =
        std::env::temp_dir().join(format!("picacho-tuta-templates-{}", uuid::Uuid::new_v4()));
    let keys = std::sync::Arc::new(crate::manage::vault::MemoryKeys::default());
    Backend::new(std::sync::Arc::new(
        Store::open_with_keys(&path, keys).expect("a store"),
    ))
}

fn template(contents: &[(&str, &str)]) -> Template {
    Template {
        id: "TL/t1".into(),
        title: "Thanks".into(),
        contents: contents
            .iter()
            .map(|(c, t)| (c.to_string(), t.to_string()))
            .collect(),
        ..Default::default()
    }
}

#[test]
fn templates_are_written_in_the_language_shown() {
    let t = template(&[("de", "Danke"), ("en", "Thanks"), ("pt-br", "Obrigado")]);
    assert_eq!(text_in(&t, "de"), Some("Danke"));
    assert_eq!(text_in(&t, "de-AT"), Some("Danke"), "its base language");
    assert_eq!(text_in(&t, "pt"), Some("Obrigado"), "a regional one");
    assert_eq!(text_in(&t, "pt_BR"), Some("Obrigado"));
    assert_eq!(text_in(&t, "ja"), Some("Thanks"), "else English");
    let t = template(&[("fr", "Merci"), ("es", "Gracias")]);
    assert_eq!(text_in(&t, "ja"), Some("Merci"), "else the first");
    assert_eq!(text_in(&template(&[]), "en"), None);
}

#[test]
fn kept_templates_are_read_again_only_when_they_change() {
    let b = backend();
    assert_eq!(*b.tuta_templates("t1"), Kept::default(), "never read");
    let kept = Kept {
        read: 1,
        groups: vec![Group {
            group: "G".into(),
            name: "Support".into(),
            writable: true,
            owned: true,
            templates: vec![template(&[("en", "<p>Thanks</p>")])],
            entries: vec![Entry {
                id: "KL/e1".into(),
                title: "VPN".into(),
                description: "<b>How to</b>".into(),
                keywords: vec!["vpn".into()],
            }],
        }],
    };
    b.store
        .set_preference(&key("t1"), &serde_json::to_string(&kept).unwrap())
        .unwrap();
    let first = b.tuta_templates("t1");
    assert_eq!(*first, kept);
    b.store.set_preference("unrelated", "x").unwrap();
    assert!(
        Arc::ptr_eq(&first, &b.tuta_templates("t1")),
        "not parsed again for another preference"
    );
    assert_eq!(*b.tuta_templates("t2"), Kept::default(), "by account");
    b.forget_tuta_templates("t1");
    assert_eq!(*b.tuta_templates("t1"), Kept::default());
}

#[test]
fn changes_heard_are_forgotten_with_the_account() {
    note_changed("acc");
    assert!(PUSHED.lock().unwrap().contains("acc"));
    backend().forget_tuta_templates("acc");
    assert!(!PUSHED.lock().unwrap().contains("acc"));
}
