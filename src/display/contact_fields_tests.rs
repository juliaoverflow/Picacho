use super::*;
use std::prelude::v1::test;

#[test]
fn labels_before_a_value_are_read() {
    assert_eq!(
        read_typed("work, pref: ana@example.com"),
        Some(("pref,work".into(), "ana@example.com".into()))
    );
    assert_eq!(
        read_typed("Cell: +46 70 123"),
        Some(("cell".into(), "+46 70 123".into()))
    );
    // A URI's scheme, or a colon without a space, isn't a label.
    assert_eq!(
        read_typed("tel:+46701234567"),
        Some((String::new(), "tel:+46701234567".into()))
    );
    // A street with a colon in it whose start isn't a label stays whole.
    assert_eq!(
        read_typed("Unit 5: Main St. 1, Lund"),
        Some((String::new(), "Unit 5: Main St. 1, Lund".into()))
    );
    assert_eq!(
        read_typed("Main St. (rear): 1, Lund"),
        Some((String::new(), "Main St. (rear): 1, Lund".into()))
    );
    assert_eq!(read_typed("   "), None);
    assert_eq!(write_labelled("pref,work", "a@b.c"), "pref, work: a@b.c");
    assert_eq!(write_labelled("", "a@b.c"), "a@b.c");
    let (values, types) = read_typed_rows(vec![
        "home: a@b.c".into(),
        "d@e.f".into(),
        "cell, pref: +1 2".into(),
    ]);
    assert_eq!(values, ["a@b.c", "d@e.f", "+1 2"]);
    assert_eq!(
        types,
        [
            ("a@b.c".to_owned(), "home".to_owned()),
            ("+1 2".to_owned(), "cell,pref".to_owned())
        ]
    );
}

#[test]
fn levels_names_and_genders_are_read() {
    assert_eq!(
        read_leveled("EXPERTISE", "Expert: Rust"),
        Some(("expert".into(), "Rust".into()))
    );
    assert_eq!(
        read_leveled("HOBBY", "Rust: async"),
        Some((String::new(), "Rust: async".into()))
    );
    assert_eq!(
        read_alt_name("sv: Ana Ek"),
        Some(Ok(("sv".into(), "Ana Ek".into())))
    );
    assert_eq!(read_alt_name("Ana Ek"), Some(Err("Ana Ek".into())));
    assert_eq!(read_gender("f"), ("F".into(), String::new()));
    assert_eq!(
        read_gender("O; nonbinary"),
        ("O".into(), "nonbinary".into())
    );
    assert_eq!(read_gender("; agender"), (String::new(), "agender".into()));
    assert_eq!(read_gender("woman"), (String::new(), "woman".into()));
    assert_eq!(write_gender("O", "nonbinary"), "O; nonbinary");
    assert_eq!(write_gender("", "agender"), "; agender");
    for (sex, identity) in [("F", ""), ("O", "nonbinary"), ("", "agender")] {
        assert_eq!(
            read_gender(&write_gender(sex, identity)),
            (sex.to_owned(), identity.to_owned())
        );
    }
}

#[test]
fn held_keys_and_media_are_shown_by_what_they_are() {
    let key = "data:application/pgp-keys;base64,AAAA".to_owned();
    let cert = "data:application/pkix-cert;base64,MIIB".to_owned();
    let link = "https://example.com/ana.asc".to_owned();
    let label = key_label(&key);
    assert!(
        label.starts_with('[') && label.contains("OpenPGP"),
        "{label}"
    );
    let cert_label = key_label(&cert);
    assert!(cert_label.contains("S/MIME"), "{cert_label}");
    assert_ne!(label, cert_label);
    assert_eq!(key_label(&link), link);
    let held = [key.clone(), cert.clone(), link.clone()];
    // Each shown as named reads back as what the card held.
    for k in &held {
        assert_eq!(read_media(&key_label(k), &held, key_label).as_ref(), Ok(k));
    }
    assert_eq!(
        read_media("https://example.com/new.asc", &held, key_label),
        Ok("https://example.com/new.asc".into())
    );
    assert_eq!(
        read_media("not a key", &held, key_label),
        Err("not a key".into())
    );
    let logo = "data:image/png;base64,iVBORw0KGgo=".to_owned();
    let shown = media_label(&logo, false);
    assert!(shown.starts_with('['));
    assert_eq!(
        read_media(&shown, [&logo], |u| media_label(u, false)),
        Ok(logo)
    );
    assert!(uri_like("mailto:a@b.c"));
    assert!(!uri_like("a b:c"));
    assert!(!uri_like("1http:x"));
}

#[test]
fn an_openpgp_key_is_named_by_its_fingerprint() {
    use base64::Engine as _;
    let key = crate::manage::openpgp::test_key("Ana <ana@example.org>", "");
    let public = pgp::composed::SignedPublicKey::from(key)
        .to_armored_string(Default::default())
        .unwrap();
    let fp = crate::manage::openpgp::key_fingerprint(public.as_bytes()).unwrap();
    let uri = format!(
        "data:application/pgp-keys;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(public)
    );
    let label = key_label(&uri);
    let tail = fp.replace(' ', "").to_ascii_uppercase();
    let tail = &tail[tail.len() - 4..];
    assert!(label.contains(tail), "{label} names {fp}");
}
