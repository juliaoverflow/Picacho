use super::*;
use safe_email_bridge::blob::UploadSource;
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

/// Tuta's own apps open links at `<origin>/drivefile` (its
/// `driveFileShareBaseUrl`).
#[test]
fn links_are_opened_at_the_deployments_web_app() {
    assert_eq!(share_base(), format!("{}/drivefile", api_origin()));
    assert!(share_base().starts_with("https://"));
}

#[test]
fn names_fit_what_tuta_takes() {
    assert_eq!(fitting_name("report.pdf"), "report.pdf");
    let long = format!("{}.pdf", "é".repeat(4000));
    let cut = fitting_name(&long);
    assert!(cut.len() <= MAX_NAME_BYTES - 64, "room left for a number");
    assert!(cut.ends_with(".pdf"));
    assert!(cut.starts_with("é"));
}

#[test]
fn only_messages_folders_hold_links() {
    assert!(is_message_folder("2026-12-16-0a1b2c3d"));
    for other in [
        "Backups",
        "Tasks",
        "Notes",
        "2026-12-16",
        "2026-12-16-0a1b2c3x",
        "2026-12-16-0a1b2c3d4",
    ] {
        assert!(!is_message_folder(other), "{other}");
    }
    let made = crate::manage::cloud::message_folder("");
    assert!(is_message_folder(made.last().unwrap()));
}

/// A file is read a piece at a time, off the runtime's threads, and no
/// more than its length.
#[test]
fn files_are_read_as_they_are_uploaded() {
    let mut source = FileSource::new(crate::manage::cloud::Upload::from_bytes(
        b"abcdefg".to_vec(),
    ));
    assert_eq!(source.len(), 7);
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        assert_eq!(source.next_chunk(3).await.unwrap(), b"abc");
        assert_eq!(source.next_chunk(10).await.unwrap(), b"defg");
        assert!(source.next_chunk(10).await.unwrap().is_empty());
    });
}

/// The link made for a file opens it with the password, and only with it;
/// without a password the key after the `#` opens it alone.
#[test]
fn a_link_carries_its_key_after_the_hash() {
    let group_key = AesKey::generate();
    let file_key = AesKey::generate();
    let open = create_share_secrets(&group_key, &file_key, None).unwrap();
    let url = share_link(&share_base(), "S1", "TO+KEN=", &share_fragment(&open));
    let (before, fragment) = url.split_once('#').unwrap();
    assert!(before.ends_with("/drivefile/S1?fileShareAccessToken=TO%2BKEN%3D"));
    assert!(fragment.starts_with("shareKey=") && !fragment.contains('+'));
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
