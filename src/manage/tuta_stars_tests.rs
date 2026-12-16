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

/// The account's own label named Starred (in any case) is the star; a
/// folder of that name, or a shared mailbox's label, isn't.
#[test]
fn the_starred_label_is_the_accounts_own() {
    let folders = vec![
        folder("f", "Starred", MailSetKind::Custom, false),
        folder("s", "Team/Starred", MailSetKind::Label, true),
        folder("l", "starred", MailSetKind::Label, false),
    ];
    let label = starred_label(&folders).unwrap();
    assert_eq!(label.id.element_id, "l");
    assert!(is_star(Some(label), &IdTuple::new("other", "l")));
    assert!(!is_star(Some(label), &IdTuple::new("sets", "f")));
    assert!(!is_star(None, &IdTuple::new("sets", "l")));
    assert!(starred_label(&folders[..2]).is_none());
}

/// Mail in a mailbox shared with the account keeps its star here.
#[test]
fn shared_mailboxes_keep_stars_here() {
    let folders = vec![
        folder("w", "Work", MailSetKind::Custom, false),
        folder("t", "Team/Inbox", MailSetKind::Custom, true),
    ];
    let mail = |folder: Folder, remote: &str| Mail {
        folder,
        remote_folder: remote.into(),
        ..Mail::default()
    };
    assert!(in_own_mailbox(&folders, &mail(Folder::Inbox, "")));
    assert!(in_own_mailbox(&folders, &mail(Folder::Other, "Work")));
    assert!(!in_own_mailbox(
        &folders,
        &mail(Folder::Other, "Team/Inbox")
    ));
    // A folder not listed (gone meanwhile) is taken as the account's.
    assert!(in_own_mailbox(&folders, &mail(Folder::Other, "Gone")));
}

/// Stars come from the label only once this device handed it its own.
#[test]
fn stars_are_tutas_once_handed_over() {
    let path = std::env::temp_dir().join(format!("picacho-tuta-stars-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&path).unwrap()));
    let mut a = Account::new(Provider::Tuta);
    a.id = format!("stars-{}", uuid::Uuid::new_v4());
    let with = vec![folder("l", "Starred", MailSetKind::Label, false)];
    assert!(!b.stars_at_tuta(&a, &[]));
    assert!(!b.stars_at_tuta(&a, &with));
    b.store.set_preference(&migrated_key(&a.id), "1").unwrap();
    assert!(b.stars_at_tuta(&a, &with));
    // Without the label (renamed or removed at Tuta), stars are as kept.
    assert!(!b.stars_at_tuta(&a, &[]));
    // Pins are Picacho's, shared through the account's Picacho folder.
    assert!(!crate::manage::pins::server_keeps(&a));
    assert!(Backend::shares_pins(&a));
    let _ = std::fs::remove_dir_all(&path);
}
