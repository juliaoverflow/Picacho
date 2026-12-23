//! Searching the address book: every word of a search somewhere in a card,
//! numbers by their digits, cards by name.
use super::*;

fn card(uid: &str, name: &str) -> Card {
    Card {
        uid: uid.into(),
        name: name.into(),
        ..Card::default()
    }
}

#[test]
fn every_word_is_found_somewhere_in_a_card() {
    let bo = Card {
        emails: vec!["Bo.Lee@Example.org".into()],
        phones: vec!["+49 (30) 1234-567".into()],
        nicknames: vec!["Bobby".into()],
        org: "Acme".into(),
        title: "Engineer".into(),
        ..card("bo", "Bo Lee")
    };
    let matches = |query: &str| card_matches(&bo, &search_words(query));
    assert!(matches(""));
    assert!(matches("lee"));
    assert!(matches("BOBBY acme"));
    assert!(matches("engineer example.org"));
    assert!(matches("301234"));
    assert!(matches("+4930"));
    assert!(matches("(30) 1234-567"));
    assert!(!matches("lee ana"));
    assert!(matches("+49 30"));
    // Two digits are too few to find by number; words aren't numbers.
    assert!(!matches("30"));
    assert!(!matches("12ab34"));
    // A long search is read for its first words alone.
    assert_eq!(search_words(&"w ".repeat(100)).len(), 16);
}

#[test]
fn cards_go_by_name_then_address() {
    let nameless = Card {
        emails: vec!["Zed@example.org".into()],
        ..card("z", " ")
    };
    assert_eq!(sort_name(&nameless), "zed@example.org");
    assert_eq!(sort_name(&card("a", "Ana")), "ana");
    assert_eq!(sort_name(&Card::default()), "");
}

#[test]
fn found_cards_leave_their_photo_and_source_out() {
    let dir = crate::sys::temp_dir().join(format!("picacho-find-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let b = Backend::new(Arc::new(Store::open_with_keys(&dir, keys).unwrap()));
    let cards = vec![
        Card {
            photo: format!("data:image/png;base64,{}", "A".repeat(10_000)),
            vcard: "BEGIN:VCARD\r\nEND:VCARD\r\n".into(),
            ..card("b", "Bo")
        },
        card("a", "ana"),
    ];
    b.store
        .set_preference("contacts", &serde_json::to_string(&cards).unwrap())
        .unwrap();
    let found = b.find_contacts("", |_| true);
    let names: Vec<&str> = found.iter().map(|(_, c)| c.name.as_str()).collect();
    assert_eq!(names, ["ana", "Bo"]);
    assert_eq!(found[1].1.photo, PHOTO_LEFT_OUT);
    assert!(found[1].1.vcard.is_empty() && found[0].1.photo.is_empty());
    assert!(b.find_contacts("", |id| !id.is_empty()).is_empty());
    assert_eq!(b.contact_in("b", |_| true).unwrap().1.photo, cards[0].photo);
    assert!(b.contact_in("", |_| true).is_none());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(dir);
}
