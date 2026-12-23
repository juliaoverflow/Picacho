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
fn link_edits_become_changes() {
    let kept = || Some(Zeroizing::new("open sesame".to_owned()));
    let change = link_change(LinkEdit::Expire(30), None).unwrap();
    assert_eq!(change.expire_days, Some(30));
    assert!(matches!(change.password, LinkPassword::Keep));
    let change = link_change(LinkEdit::UsePassword, kept()).unwrap();
    assert_eq!(change.expire_days, None);
    assert!(matches!(&change.password, LinkPassword::Set(p) if p.as_str() == "open sesame"));
    assert!(matches!(
        link_change(LinkEdit::NoPassword, kept()).unwrap().password,
        LinkPassword::Remove
    ));
    // Asked to use the kept password with none kept: refused, not opened.
    assert!(link_change(LinkEdit::UsePassword, None).is_err());
}

#[test]
fn links_are_managed_only_for_a_tuta_drive_set_up() {
    let dir = crate::sys::temp_dir().join(format!("picacho-tuta-links-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let backend = Backend::new(Arc::new(Store::open_with_keys(&dir, keys).unwrap()));
    let proton = CloudStorage {
        kind: CloudKind::ProtonDrive,
        account: "x".into(),
        ..Default::default()
    };
    assert!(backend.tuta_drive_links(&proton).is_err());
    // A Tuta Drive whose account is gone.
    assert!(backend.tuta_drive_links(&storage(false)).is_err());
    drop(backend);
    let _ = crate::sys::fs::remove_dir_all(&dir);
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
fn a_tuta_drive_file_is_opened_to_be_read_as_it_goes() {
    use safe_email_bridge::blob::UploadSource;
    let path = crate::sys::temp_dir().join(format!("picacho-tuta-drive-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::write(&path, b"hello").unwrap();
    let opened = source(&path);
    let _ = crate::sys::fs::remove_file(&path);
    assert_eq!(opened.unwrap().len(), 5);
}
