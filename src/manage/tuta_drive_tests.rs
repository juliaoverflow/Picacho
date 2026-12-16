use super::*;
use crate::manage::composing::{CloudKind, CloudStorage};
use zeroize::Zeroizing;

fn storage(link_password: bool) -> CloudStorage {
    CloudStorage {
        kind: CloudKind::TutaDrive,
        account: "tuta-1".into(),
        link_password,
        ..Default::default()
    }
}

#[test]
fn links_get_the_kept_password_only_when_asked() {
    let kept = || Some(Zeroizing::new("open sesame".to_owned()));
    assert!(link_password(&storage(false), kept()).unwrap().is_none());
    assert_eq!(
        link_password(&storage(true), kept())
            .unwrap()
            .as_deref()
            .map(String::as_str),
        Some("open sesame")
    );
}

#[test]
fn links_asked_to_need_a_password_never_go_without_one() {
    assert!(link_password(&storage(true), None).is_err());
    assert!(link_password(&storage(true), Some(Zeroizing::new("  ".into()))).is_err());
    assert!(link_password(&storage(true), Some(Zeroizing::new("a\nb".into()))).is_err());
}

#[test]
fn files_over_the_limit_are_refused_before_reading() {
    assert!(check_size(MAX_FILE).is_ok());
    assert!(check_size(MAX_FILE + 1).is_err());
}

#[test]
fn tuta_drive_is_an_accounts_own_storage() {
    assert!(CloudKind::TutaDrive.uses_account());
    assert!(!CloudKind::TutaDrive.uses_password());
    assert_eq!(CloudKind::TutaDrive.service_name(), Some("Tuta Drive"));
    assert!(storage(false).configured());
    assert!(
        !CloudStorage {
            account: String::new(),
            ..storage(false)
        }
        .configured()
    );
    let saved = serde_json::to_string(&storage(true)).unwrap();
    assert!(saved.contains("\"tuta_drive\""));
    assert!(saved.contains("\"link_password\":true"));
    // Settings saved before Tuta Drive read as they were.
    let old: CloudStorage = serde_json::from_str(r#"{"kind":"proton_drive"}"#).unwrap();
    assert!(!old.link_password);
}

#[test]
fn a_tuta_drive_file_is_read_whole() {
    let path = std::env::temp_dir().join(format!("picacho-tuta-drive-{}", uuid::Uuid::new_v4()));
    std::fs::write(&path, b"hello").unwrap();
    let read = read_upload(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(read.unwrap(), b"hello");
}
