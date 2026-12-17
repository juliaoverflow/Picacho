use super::*;

fn alias(address: &str, enabled: bool) -> Entity {
    let mut e = Entity::new().with(ALIAS_ADDRESS, address);
    e.set_bool(ALIAS_ENABLED, enabled);
    e
}

fn group_info() -> Entity {
    let mut info = Entity::new().with(PRIMARY, "ann@tuta.com");
    info.set_aggregates(
        ALIASES,
        vec![
            alias("ann.work@tuta.io", true),
            alias("old@keemail.me", false),
            // The primary address again, and an empty one: skipped.
            alias("ANN@tuta.com", true),
            alias(" ", true),
        ],
    );
    info
}

#[test]
fn addresses_come_with_their_state_and_sender_names() {
    let names = vec![
        ("ann.work@tuta.io".to_owned(), "Ann at\r\nWork ".to_owned()),
        ("ANN@TUTA.COM".to_owned(), "Ann".to_owned()),
    ];
    let got = addresses_of(&group_info(), &names);
    assert_eq!(
        got,
        vec![
            Address {
                address: "ann@tuta.com".into(),
                primary: true,
                enabled: true,
                sender_name: "Ann".into(),
            },
            Address {
                address: "ann.work@tuta.io".into(),
                primary: false,
                enabled: true,
                // One line, as it goes in From.
                sender_name: "Ann at  Work".into(),
            },
            Address {
                address: "old@keemail.me".into(),
                primary: false,
                enabled: false,
                sender_name: String::new(),
            },
        ]
    );
}

#[test]
fn sender_names_are_bounded() {
    assert_eq!(clean_name(&"a".repeat(1000)).chars().count(), MAX_NAME);
    assert_eq!(clean_name("\u{7}Bell\t"), "Bell");
}

#[test]
fn domains_carry_their_catch_all_and_verification_record() {
    let mut a = Entity::new().with(DOMAIN_NAME, "Example.ORG");
    a.set_refs(CATCH_ALL, &["mail-group".to_owned()]);
    let b = Entity::new().with(DOMAIN_NAME, "another.net");
    let mut info = Entity::new();
    info.set_aggregates(DOMAIN_INFOS, vec![a, b, Entity::new()]);
    let got = domains_of(&info, "customer");
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].name, "another.net");
    assert_eq!(got[0].catch_all, None);
    assert_eq!(got[1].name, "example.org");
    assert_eq!(got[1].catch_all.as_deref(), Some("mail-group"));
    assert_eq!(
        got[1].verification,
        safe_email_bridge::manage::domain_verification_record("example.org", "customer")
    );
    assert!(got[1].verification.starts_with("t-verify="));
}

#[test]
fn domain_names_are_checked() {
    assert_eq!(domain_name(" Example.org. ").unwrap(), "example.org");
    assert_eq!(domain_name("bücher.de").unwrap(), "xn--bcher-kva.de");
    for bad in [
        "",
        "localhost",
        "-a.org",
        "a-.org",
        "a..org",
        "a b.org",
        "a/b.org",
        &format!("{}.org", "a".repeat(64)),
    ] {
        assert!(domain_name(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn aliases_are_checked() {
    assert_eq!(
        alias_address(" Ann.Work ", "Tuta.io").unwrap(),
        "ann.work@tuta.io"
    );
    assert_eq!(alias_address("a_b-c", "x.org").unwrap(), "a_b-c@x.org");
    for bad in [
        "",
        ".ann",
        "ann.",
        "a..b",
        "ann+x",
        "ann@x",
        "a\r\nb",
        &"a".repeat(65),
    ] {
        assert!(alias_address(bad, "tuta.io").is_err(), "{bad:?}");
    }
    assert!(alias_address("ann", "not a domain").is_err());
}

fn settings(for_new: SignatureChoice, for_replies: Option<SignatureChoice>) -> AccountSettings {
    AccountSettings {
        addresses: Vec::new(),
        aliases: None,
        properties: Properties::default(),
        for_new,
        for_replies,
        signatures: vec![Signature {
            id: IdTuple::new("sigs", "work"),
            name: "Work".into(),
            html: "<b>Ann</b><script>alert(1)</script>".into(),
        }],
        company: Some("<i>Ann, CTO</i>".into()),
        domains: None,
        mailboxes: Vec::new(),
        labels: Vec::new(),
        report_moved: Default::default(),
    }
}

#[test]
fn signatures_resolve_as_tutas_apps_choose_them() {
    let work = SignatureChoice::Custom(IdTuple::new("sigs", "work"));
    let s = settings(work.clone(), None);
    // Sanitised, and replies as new mail where they have no choice.
    assert_eq!(s.resolved(false), Resolved::Html("<b>Ann</b>".into()));
    assert_eq!(s.resolved(true), Resolved::Html("<b>Ann</b>".into()));

    let s = settings(SignatureChoice::Default, Some(SignatureChoice::None));
    assert_eq!(s.resolved(false), Resolved::Picacho);
    assert_eq!(s.resolved(true), Resolved::Nothing);

    let s = settings(SignatureChoice::Company, Some(work));
    assert_eq!(s.resolved(false), Resolved::Html("<i>Ann, CTO</i>".into()));
    assert_eq!(s.resolved(true), Resolved::Html("<b>Ann</b>".into()));

    // A signature that's gone, and a company one without a template.
    let mut s = settings(
        SignatureChoice::Custom(IdTuple::new("sigs", "gone")),
        Some(SignatureChoice::Company),
    );
    s.company = None;
    assert_eq!(s.resolved(false), Resolved::Nothing);
    assert_eq!(s.resolved(true), Resolved::Nothing);
}

#[test]
fn aliases_are_offered_tutas_domains_then_the_accounts_own() {
    let mut s = settings(SignatureChoice::Default, None);
    s.addresses = addresses_of(&group_info(), &[]);
    s.domains = Some(vec![Domain {
        name: "ann.example".into(),
        catch_all: None,
        verification: String::new(),
    }]);
    s.addresses.push(Address {
        address: "hi@Ann.Example".into(),
        primary: false,
        enabled: true,
        sender_name: String::new(),
    });
    let got = s.offered_domains();
    assert_eq!(
        &got[..TUTA_DOMAINS.len()],
        &TUTA_DOMAINS.map(String::from)[..]
    );
    assert_eq!(&got[TUTA_DOMAINS.len()..], &["ann.example".to_owned()]);
}

#[test]
fn signature_types_map_both_ways() {
    let id = IdTuple::new("sigs", "x");
    for choice in [
        SignatureChoice::Default,
        SignatureChoice::None,
        SignatureChoice::Company,
        SignatureChoice::Custom(id.clone()),
    ] {
        let (kind, custom) = kind_of(&choice);
        assert_eq!(choice_of(kind, custom), choice);
    }
    // Custom without a signature chosen is none.
    assert_eq!(
        choice_of(SignatureType::Custom, None),
        SignatureChoice::None
    );
}

#[test]
fn signatures_are_checked() {
    assert!(check_signature("Work", "<b>x</b>").is_ok());
    assert!(check_signature(" ", "x").is_err());
    assert!(check_signature(&"n".repeat(MAX_NAME + 1), "x").is_err());
    assert!(check_signature("Work", &"x".repeat(MAX_SIGNATURE + 1)).is_err());
}

#[test]
fn availability_is_read_for_the_address_asked() {
    let mut out = Entity::new();
    let mut taken = Entity::new().with(2028, "ann@tuta.com");
    taken.set_bool(2029, false);
    let mut free = Entity::new().with(2028, "Ann.Work@tuta.io");
    free.set_bool(2029, true);
    out.set_aggregates(2035, vec![taken, free]);
    assert_eq!(availability_of(&out, "ann@tuta.com"), Some(false));
    assert_eq!(availability_of(&out, "ann.work@tuta.io"), Some(true));
    assert_eq!(availability_of(&out, "other@tuta.io"), None);
}

#[test]
fn properties_read_as_picacho_uses_them() {
    let p = safe_email_bridge::mail::settings::MailAccountProperties {
        default_sender: Some(" Work@Tuta.io ".into()),
        default_unconfidential: false,
        send_plaintext_only: true,
        no_automatic_contacts: true,
        signature_type_new: 0,
        signature_type_replies: None,
        notification_language: None,
        inbox_rules: Vec::new(),
        wire: Entity::new(),
    };
    assert_eq!(
        properties_of(&p),
        Properties {
            default_sender: Some("work@tuta.io".into()),
            plaintext_only: true,
            automatic_contacts: false,
        }
    );
    let empty = safe_email_bridge::mail::settings::MailAccountProperties {
        default_sender: Some(" ".into()),
        ..p
    };
    assert_eq!(properties_of(&empty).default_sender, None);
}
