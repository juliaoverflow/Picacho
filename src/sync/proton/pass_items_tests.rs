use super::*;

#[test]
fn one_time_codes_follow_rfc_6238() {
    // RFC 6238's SHA-1 test vectors, 8 digits: the secret is the ASCII
    // "12345678901234567890".
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let uri = format!("otpauth://totp/Example:alice?secret={secret}&digits=8&period=30");
    for (time, code) in [
        (59, "94287082"),
        (1_111_111_109, "07081804"),
        (1_234_567_890, "89005924"),
        (2_000_000_000, "69279037"),
    ] {
        assert_eq!(totp_code(&uri, time).unwrap().0, code, "at {time}");
    }
    // A bare secret: 6 digits, 30 seconds.
    let (code, left) = totp_code(secret, 59).unwrap();
    assert_eq!(code, "287082");
    assert_eq!(left, 1);
    assert_eq!(
        totp_code("otpauth://totp/x?secret=GEZDGNBV&algorithm=SHA256", 59),
        None
    );
    assert_eq!(
        totp_code("otpauth://totp/x?secret=GEZDGNBV&digits=12", 59),
        None
    );
    assert_eq!(totp_code("not base32 !", 59), None);
}

#[test]
fn web_addresses_get_a_scheme_and_only_the_webs() {
    assert_eq!(
        web_address("proton.me").as_deref(),
        Some("https://proton.me")
    );
    assert_eq!(
        web_address(" http://example.org/login ").as_deref(),
        Some("http://example.org/login")
    );
    assert_eq!(web_address("javascript:alert(1)"), None);
    assert_eq!(web_address("ftp://example.org"), None);
    assert_eq!(web_address(""), None);
}

fn hidden(name: &str, value: &str) -> ExtraField {
    ExtraField {
        field_name: name.into(),
        value: ExtraValue::Hidden(TextField {
            content: value.into(),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn open(item: Item) -> OpenItem {
    OpenItem {
        revision: protected_email_bridge::pass::items::ItemRevision {
            content_format_version: 1,
            ..Default::default()
        },
        key: protected_email_bridge::pass::crypto::SymKey::generate(),
        content: item,
    }
}

fn edit(title: &str, fields: &[(&str, &str)]) -> Edit {
    Edit {
        title: title.into(),
        note: Zeroizing::new(String::new()),
        fields: fields
            .iter()
            .map(|(k, v)| ((*k).to_owned(), Zeroizing::new((*v).to_owned())))
            .collect(),
        urls: None,
    }
}

#[test]
fn edits_keep_what_they_dont_touch() {
    let mut original = Item::new(
        "Old",
        "old note",
        ItemContent::Login(Login {
            totp_uri: "otpauth://totp/x?secret=GEZDGNBV".into(),
            ..Default::default()
        }),
    );
    original.extra_fields.push(hidden("PIN", "1234"));
    let mut change = edit(
        " New ",
        &[("login.username", "ana"), ("login.password", "s3cret")],
    );
    change.note = Zeroizing::new("new note".into());
    change.urls = Some(vec!["proton.me".into(), "javascript:x".into()]);
    let changed = applied(original.clone(), &change).unwrap();
    assert_eq!(changed.name(), "New");
    let ItemContent::Login(l) = changed.kind() else {
        panic!("still a login")
    };
    assert_eq!(
        (l.username.as_str(), l.password.as_str()),
        ("ana", "s3cret")
    );
    assert_eq!(l.totp_uri, "otpauth://totp/x?secret=GEZDGNBV", "kept");
    assert_eq!(l.effective_urls().len(), 1);
    assert_eq!(changed.extra_fields, original.extra_fields, "kept");
    assert!(applied(original.clone(), &edit("  ", &[])).is_err());
    assert!(
        applied(original, &edit("x", &[("card.number", "1")])).is_err(),
        "a field the item hasn't"
    );
}

#[test]
fn every_kind_writes_its_fields_back_where_they_were_read() {
    use protected_email_bridge::pass::content::{CreditCard, Identity, SshKey, Wifi};
    let mut identity = Identity {
        full_name: "Ana".into(),
        ..Default::default()
    };
    identity.extra_work_details.push(hidden("Badge", "42"));
    identity.extra_sections.push(CustomSection {
        section_name: "More".into(),
        fields: vec![hidden("Locker", "7")],
        ..Default::default()
    });
    let mut custom = Item::new(
        "Custom",
        "",
        ItemContent::Custom(protected_email_bridge::pass::content::Custom {
            sections: vec![CustomSection {
                section_name: "S".into(),
                fields: vec![ExtraField {
                    field_name: "Since".into(),
                    value: ExtraValue::Timestamp(TimestampField::default()),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }),
    );
    custom.extra_fields.push(hidden("Extra", "x"));
    for item in [
        Item::new("Card", "", ItemContent::CreditCard(CreditCard::default())),
        Item::new("Me", "", ItemContent::Identity(identity)),
        Item::new("Key", "", ItemContent::SshKey(SshKey::default())),
        Item::new("Net", "", ItemContent::Wifi(Wifi::default())),
        custom,
    ] {
        let read = opened("v", &open(item.clone()));
        assert!(read.editable, "{}", item.name());
        // Every keyed field written, and read back with what was written.
        let fields: Vec<(String, String)> = read
            .fields
            .iter()
            .filter_map(|f| f.key.clone())
            .map(|k| {
                let v = if k.starts_with("section.") && item.name() == "Custom" {
                    "2026-01-02".to_owned()
                } else {
                    format!("v-{k}")
                };
                (k, v)
            })
            .collect();
        assert!(!fields.is_empty(), "{}", item.name());
        let pairs: Vec<(&str, &str)> = fields
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let changed = applied(item.clone(), &edit("T", &pairs)).unwrap();
        let again = opened("v", &open(changed));
        for (k, v) in &fields {
            let got = again
                .fields
                .iter()
                .find(|f| f.key.as_deref() == Some(k.as_str()))
                .map(|f| f.value.to_string())
                .unwrap();
            assert_eq!(&got, v, "{} {k}", item.name());
        }
    }
}

#[test]
fn bad_dates_and_one_time_secrets_are_refused() {
    let item = Item::new(
        "C",
        "",
        ItemContent::Custom(protected_email_bridge::pass::content::Custom {
            sections: vec![CustomSection {
                fields: vec![ExtraField {
                    field_name: "Since".into(),
                    value: ExtraValue::Timestamp(TimestampField::default()),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }),
    );
    assert!(applied(item, &edit("C", &[("section.0.0", "soon")])).is_err());
    assert!(check_totp(&edit("L", &[("login.totp", "not base32!")])).is_err());
    assert!(check_totp(&edit("L", &[("login.totp", "GEZDGNBV")])).is_ok());
}

#[test]
fn items_show_their_fields_by_kind_with_secrets_marked() {
    let item = Item::new(
        "Bank",
        "",
        ItemContent::CreditCard(protected_email_bridge::pass::content::CreditCard {
            cardholder_name: "Ana".into(),
            number: "4111111111111111".into(),
            ..Default::default()
        }),
    );
    let read = opened("v", &open(item));
    let shown: Vec<(String, bool)> = read
        .shown()
        .map(|(_, f)| (f.value.to_string(), f.secret))
        .collect();
    assert_eq!(
        shown,
        [
            ("Ana".to_owned(), false),
            ("4111111111111111".to_owned(), true)
        ]
    );
    assert_eq!(
        read.fields.len(),
        5,
        "empty card fields are there to fill in"
    );
    let printed = format!("{:?}", keyed("Password", "hunter2", true, None).unwrap());
    assert!(!printed.contains("hunter2"));
}
