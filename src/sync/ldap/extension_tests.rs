//! Sorting (RFC 2891), "Who am I?" (RFC 4532) and changing the password
//! (RFC 3062) against the fake directory, answering well, badly or not.
use super::fake::{Identity, PasswordChange, Sorting, Syncing};
use super::*;

/// People whose names are in no order in the directory.
fn unsorted(n: usize) -> Vec<fake::Person> {
    (0..n)
        .map(|i| {
            let i = (i * 7) % n;
            person(&format!("Person {i:03}"), &format!("p{i}@example.org"))
        })
        .collect()
}

fn names(cards: &[Card]) -> Vec<&str> {
    cards.iter().map(|c| c.name.as_str()).collect()
}

/// A directory kept to `offline` people.
fn dir(offline: u32) -> Directory {
    Directory {
        base: BASE.into(),
        offline,
        ..Default::default()
    }
}

#[test]
fn a_limit_keeps_the_first_people_by_name() {
    let f = start(Protection::None, unsorted(600), "pw", false);
    f.be(|t| t.sorting = Sorting::Works);
    let login = login(READER, "pw");
    let kept = people(&f.url(), &dir(300), &login, &tls()).unwrap();
    assert_eq!(kept.len(), 300);
    assert_eq!(
        (names(&kept)[0], names(&kept)[299]),
        ("Person 000", "Person 299")
    );
    // The same control with each page, naming the rule `cn` lacks.
    let rule = Some("2.5.13.3".to_owned());
    assert_eq!(f.seen().sorts, [rule.clone(), rule]);
    // Searching and suggesting too.
    let found = search(&f.url(), &dir(300), &login, &tls(), "person", 3).unwrap();
    assert_eq!(names(&found), ["Person 000", "Person 001", "Person 002"]);
    let found = suggest(&f.url(), &dir(300), &login, &tls(), "person", 2).unwrap();
    assert_eq!(names(&found), ["Person 000", "Person 001"]);
    assert_eq!(f.seen().sorts.len(), 4);
}

#[test]
fn a_server_that_ignores_sorting_answers_as_before() {
    let f = start(Protection::None, unsorted(20), "pw", false);
    let login = login(READER, "pw");
    let found = search(&f.url(), &dir(10), &login, &tls(), "person", 50).unwrap();
    // In order here all the same.
    assert_eq!(found.len(), 20);
    assert_eq!(names(&found)[..2], ["Person 000", "Person 001"]);
    // One search, once.
    assert_eq!(f.seen().searches.len(), 1);
    // One whose root DSE lists its controls, sorting not among them, isn't
    // asked again.
    f.be(|t| t.syncing = Syncing::Fails(53));
    people(&f.url(), &dir(10), &login, &tls()).unwrap();
    let sorts = f.seen().sorts.len();
    assert_eq!(sorts, 1);
    search(&f.url(), &dir(10), &login, &tls(), "person", 50).unwrap();
    assert_eq!(f.seen().sorts.len(), sorts);
}

#[test]
fn a_server_failing_at_sorting_is_asked_without_it_from_then_on() {
    for how in [
        Sorting::Fails(53),
        Sorting::Fails(12),
        Sorting::Fails(51),
        Sorting::Fails(50),
        Sorting::Exhausts(3),
        Sorting::Exhausts(11),
        Sorting::HangsUp,
    ] {
        let f = start(Protection::None, unsorted(300), "pw", false);
        f.be(|t| t.sorting = how);
        let login = login(READER, "pw");
        let kept = people(&f.url(), &dir(1000), &login, &tls()).unwrap();
        assert_eq!(kept.len(), 300, "{how:?}");
        assert_eq!(names(&kept)[0], "Person 000");
        assert_eq!(f.seen().sorts.len(), 1, "{how:?}");
        // A connection broken off is opened again.
        let binds = if how == Sorting::HangsUp { 2 } else { 1 };
        assert_eq!(f.seen().binds.len(), binds, "{how:?}");
        // No second try, and so no slower than ever.
        let searches = f.seen().searches.len();
        let found = search(&f.url(), &dir(1000), &login, &tls(), "person", 50).unwrap();
        assert_eq!(found.len(), 50);
        assert_eq!(f.seen().searches.len(), searches + 1, "{how:?}");
        assert_eq!(f.seen().sorts.len(), 1, "{how:?}");
    }
}

#[test]
fn errors_that_arent_sortings_are_told_and_nothing_is_forgotten() {
    let f = start(Protection::None, unsorted(3), "pw", false);
    f.be(|t| t.sorting = Sorting::Works);
    let elsewhere = Directory {
        base: "dc=gone".into(),
        ..dir(10)
    };
    let login = login(READER, "pw");
    let missing = search(&f.url(), &elsewhere, &login, &tls(), "person", 5).unwrap_err();
    assert!(missing.to_string().contains("dc=gone"), "{missing}");
    assert_eq!(f.seen().searches.len(), 1);
    search(&f.url(), &dir(10), &login, &tls(), "person", 5).unwrap();
    assert_eq!(f.seen().sorts.len(), 2);
}

#[test]
fn active_directory_is_asked_to_sort_by_its_own_rules() {
    let login = login(READER, "pw");
    // Known from its root DSE, read with its people.
    let f = start(Protection::None, unsorted(30), "pw", false);
    f.be(|t| {
        t.sorting = Sorting::OwnRules;
        t.active_directory = true;
    });
    let kept = people(&f.url(), &dir(10), &login, &tls()).unwrap();
    assert_eq!(names(&kept)[9], "Person 009");
    assert_eq!(f.seen().sorts, [None]);
    // Never offered synchronization, nor asked for it.
    assert!(f.seen().syncs.is_empty());
    // Or learned from its answer: the entries unsorted, once.
    let f = start(Protection::None, unsorted(30), "pw", false);
    f.be(|t| t.sorting = Sorting::OwnRules);
    let some = search(&f.url(), &dir(10), &login, &tls(), "person", 5).unwrap();
    assert_eq!(some.len(), 5);
    let some = search(&f.url(), &dir(10), &login, &tls(), "person", 5).unwrap();
    assert_eq!(names(&some)[4], "Person 004");
    assert_eq!(f.seen().sorts, [Some("2.5.13.3".to_owned()), None]);
}

#[test]
fn setup_asks_who_is_signed_in() {
    let f = start(Protection::None, vec![], "pw", false);
    let identity = |who: Identity| {
        f.be(|t| t.identity = who);
        connect(&f.url(), &login(READER, "pw"), &tls())
            .unwrap()
            .identity
    };
    // Not offered: not asked.
    assert_eq!(identity(Identity::Unknown), None);
    assert_eq!(f.seen().who_am_i, 0);
    let says = |s: &str| Identity::Says(s.as_bytes().to_vec());
    assert_eq!(
        identity(says("dn:uid=ana,dc=example,dc=org")).as_deref(),
        Some("uid=ana,dc=example,dc=org")
    );
    assert_eq!(
        identity(says("u:ana@EXAMPLE")).as_deref(),
        Some("ana@EXAMPLE")
    );
    // Anonymous.
    assert_eq!(identity(says("")).as_deref(), Some(""));
    // A stranger's text, cut and cleaned.
    assert_eq!(identity(says("u:a\u{202e}b")).as_deref(), Some("a b"));
    let long = identity(says(&"x".repeat(4000))).unwrap();
    assert_eq!(long.len(), 300);
    // Whatever goes wrong, the sign-in stands.
    for bad in [
        says(&"x".repeat(5000)),
        Identity::Nothing,
        Identity::Fails(1),
        Identity::HangsUp,
    ] {
        assert_eq!(identity(bad), None);
    }
}

#[test]
fn settings_saved_before_still_read() {
    let old = r#"{"base":"dc=x","scope":"sub","offline":1000}"#;
    let dir: Directory = serde_json::from_str(old).unwrap();
    assert_eq!(
        (dir.identity.as_deref(), dir.changes_passwords),
        (None, false)
    );
    assert_eq!(serde_json::to_string(&dir).unwrap(), old);
    let anonymous = Directory {
        identity: Some(String::new()),
        ..dir
    };
    let json = serde_json::to_string(&anonymous).unwrap();
    assert_eq!(serde_json::from_str::<Directory>(&json).unwrap(), anonymous);
}

#[test]
fn the_password_is_changed_with_the_old_one() {
    let f = start(Protection::None, vec![], "old", false);
    f.be(|t| t.passwords = PasswordChange::Works);
    assert!(
        connect(&f.url(), &login(READER, "old"), &tls())
            .unwrap()
            .changes_passwords
    );
    let changed = change_password(&f.url(), &login(READER, "old"), &tls(), "néw").unwrap();
    assert!(changed.is_none());
    assert_eq!(f.password(), "néw");
    // No user named: it's the one signed in.
    assert_eq!(
        f.seen().password_changes,
        [(None, "old".to_owned(), "néw".to_owned())]
    );
    // The current password wrong: refused at the sign-in, nothing sent.
    let wrong = change_password(&f.url(), &login(READER, "old"), &tls(), "x").unwrap_err();
    assert_eq!(
        wrong.to_string(),
        t!("sync-ldap-the-current-password-is-wrong")
    );
    assert_eq!(f.seen().password_changes.len(), 1);
    assert_eq!(f.password(), "néw");
    // Never as no one.
    assert!(change_password(&f.url(), &login("", ""), &tls(), "x").is_err());
    assert_eq!(f.seen().password_changes.len(), 1);
}

#[test]
fn a_refused_password_says_why_and_nothing_changes() {
    let f = start(Protection::None, vec![], "old", false);
    let refused = |how: PasswordChange| {
        f.be(|t| t.passwords = how);
        let e = change_password(&f.url(), &login(READER, "old"), &tls(), "new").unwrap_err();
        assert_eq!(f.password(), "old");
        e.to_string()
    };
    let policy = refused(PasswordChange::Refused(19, "Password is\x07 too short"));
    assert!(policy.contains("Password is  too short"), "{policy}");
    let policy = refused(PasswordChange::Refused(53, "in history"));
    assert!(policy.contains("in history"), "{policy}");
    assert_ne!(refused(PasswordChange::Refused(19, "")), policy);
    assert_eq!(
        refused(PasswordChange::Refused(50, "")),
        t!("sync-ldap-the-directory-doesnt-let-you-change")
    );
    assert_eq!(
        refused(PasswordChange::Refused(13, "")),
        t!("sync-ldap-changing-the-password-needs-encryption")
    );
    assert_eq!(
        refused(PasswordChange::Refused(49, "")),
        t!("sync-ldap-the-current-password-is-wrong")
    );
    assert!(refused(PasswordChange::Refused(80, "odd")).contains("odd"));
    // Not offered: not asked for.
    let asked = f.seen().password_changes.len();
    assert_eq!(
        refused(PasswordChange::Unknown),
        t!("sync-ldap-the-directory-doesnt-change-passwords")
    );
    assert_eq!(f.seen().password_changes.len(), asked);
}

#[test]
fn a_password_the_server_makes_up_is_returned() {
    let f = start(Protection::None, vec![], "old", false);
    f.be(|t| t.passwords = PasswordChange::Generates("m4de-up"));
    let made = change_password(&f.url(), &login(READER, "old"), &tls(), "new").unwrap();
    assert_eq!(made.as_deref().map(String::as_str), Some("m4de-up"));
    // A value that can't be read: changed as asked.
    f.be(|t| t.passwords = PasswordChange::Garbled);
    let made = change_password(&f.url(), &login(READER, "m4de-up"), &tls(), "new").unwrap();
    assert!(made.is_none());
    assert_eq!(f.password(), "new");
}

#[test]
fn an_answer_that_never_comes_is_looked_into() {
    let f = start(Protection::None, vec![], "old", false);
    // Changed, then hung up: the new password signs in.
    f.be(|t| t.passwords = PasswordChange::HangsUp { changed: true });
    assert!(change_password(&f.url(), &login(READER, "old"), &tls(), "new").is_ok());
    assert_eq!(f.seen().binds.last().unwrap().1, "new");
    // Not changed: not taken to be.
    f.be(|t| t.passwords = PasswordChange::HangsUp { changed: false });
    let e = change_password(&f.url(), &login(READER, "new"), &tls(), "newer").unwrap_err();
    assert_eq!(
        e.to_string(),
        t!("sync-ldap-the-directory-didnt-say-whether-the-password")
    );
    assert_eq!(f.password(), "new");
}

#[test]
fn an_expired_password_can_still_be_changed() {
    let f = start(Protection::None, vec![], "old", false);
    f.be(|t| t.passwords = PasswordChange::Expired);
    change_password(&f.url(), &login(READER, "old"), &tls(), "new").unwrap();
    assert_eq!(f.password(), "new");
}

#[test]
fn a_password_isnt_changed_in_the_clear() {
    let f = start(Protection::None, vec![], "old", false);
    f.be(|t| t.passwords = PasswordChange::Works);
    let target = url::parse(&f.url()).unwrap();
    let mut session = Session::open(&target, &tls()).unwrap();
    // As if the server weren't this computer.
    session.host = "ldap.example.com".into();
    let e = session
        .sign_in_to_change(&login(READER, "old"))
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        t!("sync-ldap-changing-the-password-needs-encryption")
    );
    assert!(f.seen().binds.is_empty());
}
