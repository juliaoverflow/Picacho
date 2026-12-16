use super::*;
use safe_email_bridge::crypto::AesKey;
use safe_email_bridge::drive::{ShareLink, create_share_secrets, share_fragment, share_link};

#[test]
fn names_are_kept_apart_from_files_there() {
    let taken = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    assert_eq!(available_name("a.pdf", &taken(&[])), "a.pdf");
    assert_eq!(available_name("a.pdf", &taken(&["a.pdf"])), "a (2).pdf");
    assert_eq!(
        available_name("a.pdf", &taken(&["a.pdf", "a (2).pdf"])),
        "a (3).pdf"
    );
    assert_eq!(available_name("notes", &taken(&["notes"])), "notes (2)");
    assert_eq!(available_name(".env", &taken(&[".env"])), ".env (2)");
    assert_eq!(
        available_name("x.tar.gz", &taken(&["x.tar.gz"])),
        "x.tar (2).gz"
    );
}

#[test]
fn links_end_after_the_days_chosen_or_never() {
    let now = 1_767_258_000_000;
    assert_eq!(expiry_ms(now, 0), None);
    assert_eq!(expiry_ms(now, 7), Some(now + 7 * 86_400_000));
    assert_eq!(
        expiry_ms(now, u32::MAX),
        Some(now + i64::from(MAX_LINK_DAYS) * 86_400_000)
    );
}

#[test]
fn link_passwords_are_checked() {
    assert!(check_link_password("correct horse").is_ok());
    assert!(check_link_password("").is_err());
    assert!(check_link_password("   ").is_err());
    assert!(check_link_password("tab\there").is_err());
    assert!(check_link_password(&"x".repeat(MAX_LINK_PASSWORD + 1)).is_err());
    assert!(check_link_password(&"x".repeat(MAX_LINK_PASSWORD)).is_ok());
}

#[test]
fn only_plain_ids_go_in_links() {
    assert_eq!(link_part("Mx-3_a.b~"), Some("Mx-3_a.b~"));
    for bad in ["", "a b", "a#b", "a?b", "a&b", "a/b", "ä"] {
        assert_eq!(link_part(bad), None, "{bad:?}");
    }
    assert_eq!(link_part(&"a".repeat(MAX_LINK_PART + 1)), None);
}

#[test]
fn links_are_opened_at_the_deployments_web_app() {
    let base = share_base();
    assert!(base.starts_with("https://"));
    assert!(base.ends_with("/drive/share"));
}

/// The link made for a file opens it with the password, and only with it;
/// without a password the key after the `#` opens it alone.
#[test]
fn a_link_carries_its_key_after_the_hash() {
    let group_key = AesKey::generate();
    let file_key = AesKey::generate();
    let open = create_share_secrets(&group_key, &file_key, None).unwrap();
    let url = share_link(&share_base(), "S1", "TOKEN", &share_fragment(&open));
    let (before, fragment) = url.split_once('#').unwrap();
    assert!(before.ends_with("/drive/share/S1?fileShareAccessToken=TOKEN"));
    assert!(fragment.starts_with("shareKey="));
    let parsed = ShareLink::parse(&url).unwrap();
    assert!(parsed.salt.is_none());
    assert!(parsed.share_key(None).is_ok());

    let protected = create_share_secrets(&group_key, &file_key, Some("pw 1")).unwrap();
    let url = share_link(&share_base(), "S2", "T", &share_fragment(&protected));
    let parsed = ShareLink::parse(&url).unwrap();
    assert!(parsed.salt.is_some());
    assert!(parsed.share_key(None).is_err());
    assert!(parsed.share_key(Some("wrong")).is_err());
    let (key, verifier) = parsed.share_key(Some("pw 1")).unwrap();
    assert_eq!(key, protected.share_key);
    assert!(verifier.is_some());
}
