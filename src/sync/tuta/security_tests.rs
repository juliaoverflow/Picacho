use super::*;
use safe_email_bridge::manage::SessionInfo;

fn info(id: &str, state: u64, last: i64) -> SessionInfo {
    SessionInfo {
        id: IdTuple::new("sessions", id),
        client_identifier: format!("Client {id}\n"),
        login_ms: 1,
        login_ip: Some("192.0.2.1".into()),
        last_access_ms: last,
        state,
    }
}

#[test]
fn sessions_listed_are_those_signed_in_this_one_first() {
    let own = IdTuple::new("sessions", "mine");
    let shown = shown_sessions(
        vec![
            info("old", ACTIVE, 10),
            info("expired", 1, 50),
            info("mine", ACTIVE, 5),
            info("new", ACTIVE, 40),
            info("pending", 3, 60),
        ],
        Some(&own),
    );
    let ids: Vec<&str> = shown.iter().map(|s| s.id.element_id.as_str()).collect();
    assert_eq!(ids, ["mine", "new", "old"]);
    assert!(shown[0].this_one);
    assert!(!shown[1].this_one);
    // What another app wrote is one line.
    assert_eq!(shown[1].client, "Client new");
}

#[test]
fn sessions_listed_are_bounded() {
    let many = (0..MAX_LISTED + 20)
        .map(|i| info(&i.to_string(), ACTIVE, i as i64))
        .collect();
    assert_eq!(shown_sessions(many, None).len(), MAX_LISTED);
}

#[test]
fn authenticator_codes_are_six_digits() {
    assert_eq!(totp_code(" 123 456 ").unwrap(), "123456");
    for bad in ["", "12345", "1234567", "12a456", "１２３４５６"] {
        assert!(totp_code(bad).is_err(), "{bad}");
    }
}

#[test]
fn factor_names_are_one_bounded_line() {
    assert_eq!(factor_name("  "), "Picacho");
    assert_eq!(factor_name("My\nphone"), "My phone");
    assert_eq!(
        factor_name(&"x".repeat(MAX_FACTOR_NAME * 2))
            .chars()
            .count(),
        MAX_FACTOR_NAME
    );
}

#[test]
fn keys_are_grouped_for_typing() {
    // RFC 4648 §10: "foobar" is MZXW6YTBOI.
    assert_eq!(grouped_key(b"foobar"), "MZXW 6YTB OI");
    let secret = [0u8; 16];
    let key = grouped_key(&secret);
    assert_eq!(key.replace(' ', "").len(), 26);
    assert!(key.split(' ').all(|g| g.len() <= 4));
}

#[test]
fn verifiers_compare_whole() {
    assert!(same(b"abcd", b"abcd"));
    assert!(!same(b"abcd", b"abce"));
    assert!(!same(b"abcd", b"abc"));
    assert!(!same(b"", b"a"));
}

#[test]
fn rotation_reports_say_what_waits() {
    let report = RotationReport {
        rotated: vec!["g1".into(), "g2".into()],
        skipped: vec![("g3".into(), "no admin key".into())],
        waiting_for_admins: false,
        published_distribution_key: false,
        aborted: false,
    };
    let r = Rotated::from(&report);
    assert_eq!(r.rotated, 2);
    assert_eq!(r.skipped, ["g3: no admin key"]);
    assert!(!r.waiting);
    let aborted = RotationReport {
        aborted: true,
        ..Default::default()
    };
    assert!(Rotated::from(&aborted).waiting);
}
