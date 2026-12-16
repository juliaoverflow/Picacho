use super::*;

fn person(uid: &str, emails: &[&str]) -> Card {
    Card {
        uid: uid.into(),
        emails: emails.iter().map(|e| e.to_string()).collect(),
        ..Default::default()
    }
}

#[test]
fn members_become_addresses() {
    let contacts = [
        person("ana", &["ana@example.org", "ana@work.example"]),
        person("bo", &[]),
        Card {
            uid: "team".into(),
            group: true,
            emails: vec!["team@example.org".into()],
            ..Default::default()
        },
    ];
    let members = [
        "MAILTO:cy@example.org".to_owned(),
        "ana".to_owned(),
        "bo".to_owned(),
        "team".to_owned(),
        "gone".to_owned(),
        "mailto:Ana@Example.org".to_owned(),
        "mailto:".to_owned(),
    ];
    assert_eq!(
        member_addresses(&members, &contacts),
        ["cy@example.org", "ana@example.org"],
        "a contact by its first address, once; none without one"
    );
}

#[test]
fn lists_are_told_by_group_or_href() {
    assert!(is_tuta_list(&Card {
        group: true,
        ..Default::default()
    }));
    assert!(is_tuta_list(&Card {
        href: "tuta-list:grp".into(),
        ..Default::default()
    }));
    assert!(!is_tuta_list(&Card {
        href: "tuta:CL/c1".into(),
        ..Default::default()
    }));
}
