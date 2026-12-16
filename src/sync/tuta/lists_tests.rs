use super::*;

#[test]
fn lists_are_group_cards_of_addresses() {
    let card = list_card(
        "grp_1",
        "Team",
        &["a@example.org".into(), "b@example.org".into()],
    );
    assert!(card.group);
    assert_eq!(card.uid, "tuta-list-grp_1");
    assert_eq!(card.href, "tuta-list:grp_1");
    assert_eq!(
        card.members,
        ["mailto:a@example.org", "mailto:b@example.org"]
    );
    assert_eq!(list_group(&card.href), Some("grp_1"));
    let renamed = list_card(
        "grp_1",
        "Team 2",
        &["a@example.org".into(), "b@example.org".into()],
    );
    assert_ne!(card.etag, renamed.etag, "a new name is a new version");
}

#[test]
fn only_list_hrefs_name_a_group() {
    assert_eq!(list_group("tuta-list:"), None);
    assert_eq!(list_group("tuta:abc/def"), None);
    assert_eq!(list_group("tuta-list:../x"), None);
    assert_eq!(list_group(&format!("tuta-list:{}", "a".repeat(65))), None);
}

#[test]
fn addresses_are_checked_and_kept_once() {
    assert_eq!(
        clean_address(" MAILTO:ana@example.org ").as_deref(),
        Some("ana@example.org")
    );
    for bad in [
        "",
        "ana",
        "@example.org",
        "ana@",
        "a@b@c",
        "ana @example.org",
        "a\u{7}@b.c",
        "<a@b.c>",
        "a@b.c,d@e.f",
    ] {
        assert_eq!(clean_address(bad), None, "{bad:?}");
    }
    assert_eq!(
        clean_address(&format!("{}@example.org", "a".repeat(250))),
        None
    );
    let wanted = wanted_addresses(&[
        "a@example.org".into(),
        " ".into(),
        "A@Example.org".into(),
        "b@example.org".into(),
    ])
    .unwrap();
    assert_eq!(wanted, ["a@example.org", "b@example.org"]);
    assert!(wanted_addresses(&["not an address".into()]).is_err());
    let many: Vec<String> = (0..=MAX_ENTRIES)
        .map(|i| format!("p{i}@example.org"))
        .collect();
    assert!(wanted_addresses(&many).is_err());
}

#[test]
fn entries_change_by_what_was_added_and_removed() {
    let id = |e: &str| IdTuple::new("L", e);
    let existing = vec![
        (id("1"), "a@example.org".to_owned()),
        (id("2"), "b@example.org".to_owned()),
        (id("3"), "A@example.org".to_owned()),
    ];
    let (remove, add) = entry_changes(&existing, &["a@example.org".into(), "c@example.org".into()]);
    assert_eq!(
        remove,
        [id("2"), id("3")],
        "b went; a's second entry goes too"
    );
    assert_eq!(add, ["c@example.org"]);
    let (remove, add) = entry_changes(&existing[..1], &["A@EXAMPLE.ORG".into()]);
    assert!(remove.is_empty() && add.is_empty(), "case doesn't matter");
}

#[test]
fn shared_lists_read_only_are_not_writable() {
    let m = |capability| Membership {
        group: "G".into(),
        symmetric_enc_group_key: Vec::new(),
        group_key_version: 0,
        symmetric_key_version: 0,
        admin: false,
        group_type: Some(GroupType::ContactList),
        capability,
        group_info: None,
    };
    assert!(writable(&m(None)), "the user's own");
    assert!(!writable(&m(Some(0))));
    assert!(writable(&m(Some(1))));
    assert!(writable(&m(Some(2))));
    assert!(!writable(&m(Some(99))), "unknown reads as read-only");
    // Shared on by the user: their own, or with the invite capability.
    assert!(shares(&m(None)));
    assert!(!shares(&m(Some(0))));
    assert!(!shares(&m(Some(1))));
    assert!(shares(&m(Some(2))));
    assert!(!shares(&m(Some(99))));
}
