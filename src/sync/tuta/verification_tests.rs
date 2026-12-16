use super::*;
use std::collections::BTreeSet;

#[test]
fn addresses_are_keyed_trimmed_and_lower_case() {
    assert_eq!(
        normalized(" Ana@Tuta.com ").as_deref(),
        Some("ana@tuta.com")
    );
    for bad in [
        "",
        "ana",
        "@tuta.com",
        "ana@tuta",
        "ana@.tuta.com",
        "ana@tuta.com.",
        "a b@tuta.com",
        "ana@x@tuta.com",
        "ana\u{0}@tuta.com",
    ] {
        assert_eq!(normalized(bad), None, "{bad:?}");
    }
    let long = format!("{}@tuta.com", "a".repeat(250));
    assert_eq!(normalized(&long), None);
}

#[test]
fn fingerprints_are_typed_with_or_without_groups() {
    let hex = "0123456789abcdef".repeat(4);
    let grouped = shown_fingerprint(&hex);
    assert_eq!(grouped.lines().count(), 2);
    assert!(grouped.starts_with("0123 4567 89ab cdef "));
    assert_eq!(typed_fingerprint(&grouped).as_deref(), Some(hex.as_str()));
    assert_eq!(
        typed_fingerprint(&hex.to_uppercase()).as_deref(),
        Some(hex.as_str())
    );
    assert_eq!(typed_fingerprint(&hex[..60]), None);
    assert_eq!(typed_fingerprint(&format!("{}zz", &hex[..62])), None);
}

#[test]
fn trusted_contacts_list_changed_keys_first() {
    let b64 = |n: u8| safe_email_bridge::encoding::b64([n; 32]);
    // As the account's session saves it.
    let mut db: TrustDatabase = serde_json::from_value(serde_json::json!({
        "entries": {
            "cy@tuta.com": { "identity_key": b64(3), "version": 1, "state": "TrustOnFirstUse" },
            "bo@tuta.com": { "identity_key": b64(2), "version": 0, "state": "TrustOnFirstUse" }
        }
    }))
    .unwrap();
    db.verify_manually("Ana@Tuta.com", &[1; 32], 0);

    let changed: BTreeSet<String> = ["cy@tuta.com".to_owned()].into();
    let listed = trusted_contacts(&db, &changed);
    let order: Vec<&str> = listed.iter().map(|c| c.address.as_str()).collect();
    assert_eq!(order, ["cy@tuta.com", "ana@tuta.com", "bo@tuta.com"]);
    assert!(listed[0].changed && listed[0].trust == Trust::FirstUse);
    assert_eq!(listed[1].trust, Trust::Verified);
    assert!(!listed[1].changed);
    assert_eq!(
        listed[1].fingerprint,
        Fingerprint::of(0, &[1; 32]).unwrap().hex
    );
    assert_eq!(
        listed[0].fingerprint,
        Fingerprint::of(1, &[3; 32]).unwrap().hex,
        "the version is part of it"
    );
    assert!(trusted_contacts(&TrustDatabase::default(), &changed).is_empty());
}

#[test]
fn a_contact_key_changed_when_tutas_isnt_the_one_trusted() {
    let mut k = ContactKey {
        address: "ana@tuta.com".into(),
        current: Some("aa".into()),
        trusted: Some(("aa".into(), Trust::FirstUse)),
    };
    assert!(!k.changed());
    k.current = Some("bb".into());
    assert!(k.changed());
    k.trusted = None;
    assert!(!k.changed(), "nothing trusted yet");
    k.current = None;
    k.trusted = Some(("aa".into(), Trust::Verified));
    assert!(!k.changed(), "no key at Tuta to compare");
}
