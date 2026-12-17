use super::*;
use crate::manage::model::OutgoingServer;

fn account() -> Account {
    let mut a = Account::new(Provider::Tuta);
    a.email = "ann@tuta.com".into();
    a.name = "ann@tuta.com".into();
    a
}

fn address(email: &str, enabled: bool, name: &str) -> Address {
    Address {
        address: email.into(),
        primary: false,
        enabled,
        sender_name: name.into(),
    }
}

#[test]
fn signing_in_copies_aliases_with_their_sender_names() {
    let mut a = account();
    let mut found = signed_in_addresses(&[
        "ann@tuta.com".into(),
        "ann.work@tuta.io".into(),
        "hi@ann.example".into(),
    ]);
    found[0].sender_name = "Ann".into();
    found[1].sender_name = "Ann at Work".into();
    assert!(found[0].primary && !found[1].primary);
    assert!(merge_identities(&mut a, &found));
    assert_eq!(a.name, "Ann");
    let got: Vec<(&str, &str)> = a
        .identities
        .iter()
        .map(|i| (i.email.as_str(), i.name.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![("ann.work@tuta.io", "Ann at Work"), ("hi@ann.example", "")]
    );
    assert!(a.identities.iter().all(|i| i.delegation == Delegation::Own));
    // Again: nothing changes.
    assert!(!merge_identities(&mut a, &found));
    assert_eq!(a.identities.len(), 2);
}

#[test]
fn names_given_here_are_kept() {
    let mut a = account();
    a.name = "Ann B.".into();
    a.identities.push(Identity {
        id: "1".into(),
        email: "Ann.Work@tuta.io".into(),
        name: "Mine".into(),
        ..Default::default()
    });
    let found = [
        address("ann@tuta.com", true, "Ann"),
        address("ann.work@tuta.io", true, "Ann at Work"),
    ];
    assert!(!merge_identities(&mut a, &found));
    assert_eq!(a.name, "Ann B.");
    assert_eq!(a.identities[0].name, "Mine");
}

#[test]
fn aliases_turned_off_stop_sending() {
    let mut a = account();
    a.identities = vec![
        Identity {
            id: "off".into(),
            email: "old@tuta.io".into(),
            ..Default::default()
        },
        // Its own server: not Tuta's to remove.
        Identity {
            id: "smtp".into(),
            email: "relay@tuta.io".into(),
            smtp: Some(OutgoingServer {
                host: "smtp.example.org".into(),
                port: 465,
                ..Default::default()
            }),
            ..Default::default()
        },
        // A shared mailbox's address, which Tuta doesn't list here.
        Identity {
            id: "team".into(),
            email: "team@tuta.io".into(),
            ..Default::default()
        },
    ];
    let found = [
        address("old@tuta.io", false, ""),
        address("relay@tuta.io", false, ""),
        address("gone@tuta.io", false, ""),
    ];
    assert!(merge_identities(&mut a, &found));
    let ids: Vec<&str> = a.identities.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, vec!["smtp", "team"]);
}

#[test]
fn invalid_addresses_are_not_added() {
    let mut a = account();
    assert!(!merge_identities(
        &mut a,
        &[address("not an address", true, ""), address(" ", true, "")]
    ));
    assert!(a.identities.is_empty());
}

#[test]
fn sender_names_set_here_go_to_the_account_or_identity() {
    let mut a = account();
    name_address(&mut a, "ANN@tuta.com", "Ann\nB");
    assert_eq!(a.name, "Ann B");
    // An empty name doesn't empty the account's.
    name_address(&mut a, "ann@tuta.com", "");
    assert_eq!(a.name, "Ann B");
    name_address(&mut a, "work@tuta.io", "Work");
    assert_eq!(a.identities.len(), 1);
    assert_eq!(
        (
            a.identities[0].email.as_str(),
            a.identities[0].name.as_str()
        ),
        ("work@tuta.io", "Work")
    );
    name_address(&mut a, "WORK@tuta.io", "");
    assert_eq!(a.identities.len(), 1);
    assert_eq!(a.identities[0].name, "");
}

#[test]
fn refused_domains_say_why() {
    let record = "t-verify=abc";
    assert!(domain_refused("x.org", 5, record).contains(record));
    assert!(domain_refused("x.org", 0, record).contains(record));
    for result in 1..=4 {
        let why = domain_refused("x.org", result, record);
        assert!(why.contains("x.org") && !why.contains(record), "{why}");
    }
}

fn properties(default_sender: Option<&str>, plaintext_only: bool) -> ta::Properties {
    ta::Properties {
        default_sender: default_sender.map(String::from),
        plaintext_only,
        automatic_contacts: true,
    }
}

#[test]
fn tutas_default_sender_and_plain_text_go_on_the_account() {
    let mut a = account();
    let found = [
        address("ann@tuta.com", true, ""),
        address("work@tuta.io", true, "Work"),
    ];
    assert!(merge_state(
        &mut a,
        &found,
        Some(&properties(Some("work@tuta.io"), true))
    ));
    assert_eq!(a.default_sender, "work@tuta.io");
    assert!(a.plain_text_only);
    assert!(!merge_state(
        &mut a,
        &found,
        Some(&properties(Some("work@tuta.io"), true))
    ));
    // The account's own address, or one it doesn't send as: none.
    assert!(apply_properties(
        &mut a,
        &properties(Some("ANN@tuta.com"), false)
    ));
    assert_eq!(a.default_sender, "");
    assert!(!a.plain_text_only);
    apply_properties(&mut a, &properties(Some("nobody@tuta.io"), false));
    assert_eq!(a.default_sender, "");
}

#[test]
fn a_default_sender_turned_off_goes_with_its_identity() {
    let mut a = account();
    merge_state(
        &mut a,
        &[address("work@tuta.io", true, "")],
        Some(&properties(Some("work@tuta.io"), false)),
    );
    assert_eq!(a.default_sender, "work@tuta.io");
    // Without the properties (a sign-in that couldn't read them).
    assert!(merge_state(
        &mut a,
        &[address("work@tuta.io", false, "")],
        None
    ));
    assert!(a.identities.is_empty());
    assert_eq!(a.default_sender, "");
}

#[test]
fn moved_addresses_reopen_the_session() {
    let opened = ["ann@tuta.com".to_owned(), "work@tuta.io".to_owned()];
    let same = [
        address("Ann@tuta.com", true, ""),
        address("work@tuta.io", true, "x"),
        address("old@tuta.io", false, ""),
    ];
    assert!(!addresses_moved(&opened, &same));
    let added = [
        address("ann@tuta.com", true, ""),
        address("work@tuta.io", true, ""),
        address("new@tuta.io", true, ""),
    ];
    assert!(addresses_moved(&opened, &added));
    let off = [
        address("ann@tuta.com", true, ""),
        address("work@tuta.io", false, ""),
    ];
    assert!(addresses_moved(&opened, &off));
}
