use super::*;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::MailSetKind;

fn folder(id: &str, path: &str, kind: MailSetKind, shared: bool) -> tuta::Folder {
    tuta::Folder {
        id: IdTuple::new("sets", id),
        path: path.into(),
        depth: path.matches('/').count(),
        kind: Some(kind),
        entries: format!("entries-{id}"),
        shared: shared.then(|| "group".to_owned()),
        system: false,
    }
}

/// Each mailbox's own label named Starred (in any case) is its star; a
/// folder of that name, or another mailbox's label, isn't.
#[test]
fn each_mailbox_has_its_starred_label() {
    let folders = vec![
        folder("f", "Starred", MailSetKind::Custom, false),
        folder("s", "Team/Starred", MailSetKind::Label, true),
        folder("x", "Team/Old/Starred", MailSetKind::Label, true),
        folder("l", "starred", MailSetKind::Label, false),
    ];
    let own = starred_label(&folders, None).unwrap();
    assert_eq!(own.id.element_id, "l");
    let team = starred_label(&folders, Some("group")).unwrap();
    assert_eq!(team.id.element_id, "s");
    assert!(starred_label(&folders, Some("other")).is_none());
    assert!(is_star(Some(own), &IdTuple::new("other", "l")));
    assert!(!is_star(Some(own), &IdTuple::new("sets", "f")));
    assert!(!is_star(None, &IdTuple::new("sets", "l")));
    assert!(starred_label(&folders[..1], None).is_none());
    assert_eq!(groups(&folders), [None, Some("group".to_owned())]);
}

/// Mail is in the mailbox its folder is in.
#[test]
fn mail_is_in_its_folders_mailbox() {
    let folders = vec![
        folder("w", "Work", MailSetKind::Custom, false),
        folder("t", "Team/Inbox", MailSetKind::Custom, true),
    ];
    let mail = |folder: Folder, remote: &str| Mail {
        folder,
        remote_folder: remote.into(),
        ..Mail::default()
    };
    assert_eq!(mailbox_of(&folders, &mail(Folder::Inbox, "")), None);
    assert_eq!(mailbox_of(&folders, &mail(Folder::Other, "Work")), None);
    assert_eq!(
        mailbox_of(&folders, &mail(Folder::Other, "Team/Inbox")),
        Some("group".to_owned())
    );
    assert_eq!(mailbox_of(&folders, &mail(Folder::Other, "Gone")), None);
}

/// Stars come from a mailbox's label only once this device handed it its
/// own, mailbox by mailbox.
#[test]
fn stars_are_tutas_once_handed_over() {
    let path = crate::sys::temp_dir().join(format!("picacho-tuta-stars-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&path).unwrap()));
    let mut a = Account::new(Provider::Tuta);
    a.id = format!("stars-{}", uuid::Uuid::new_v4());
    let with = vec![
        folder("l", "Starred", MailSetKind::Label, false),
        folder("s", "Team/Starred", MailSetKind::Label, true),
    ];
    assert!(!b.stars_at_tuta(&a, &[], None));
    assert!(!b.stars_at_tuta(&a, &with, None));
    b.store
        .set_preference(&migrated_key(&a.id, None), "1")
        .unwrap();
    assert!(b.stars_at_tuta(&a, &with, None));
    assert!(!b.stars_at_tuta(&a, &with, Some("group")), "apart");
    b.store
        .set_preference(&migrated_key(&a.id, Some("group")), "1")
        .unwrap();
    assert!(b.stars_at_tuta(&a, &with, Some("group")));
    // Without the label (renamed or removed at Tuta), stars are as kept.
    assert!(!b.stars_at_tuta(&a, &[], None));
    // Pins are Picacho's, shared through the account's Picacho folder.
    assert!(!crate::manage::pins::server_keeps(&a));
    assert!(Backend::shares_pins(&a));
    let _ = crate::sys::fs::remove_dir_all(&path);
}
