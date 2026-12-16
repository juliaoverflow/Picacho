use super::*;
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::MailSetKind;

fn folder(id: &str, path: &str, kind: MailSetKind) -> tuta::Folder {
    tuta::Folder {
        id: IdTuple::new("sets", id),
        path: path.into(),
        depth: path.matches('/').count(),
        kind: Some(kind),
        entries: format!("entries-{id}"),
        shared: None,
        system: false,
    }
}

#[test]
fn moved_folders_follow_their_ids() {
    let before = vec![
        folder("in", "", MailSetKind::Inbox),
        folder("w", "Work", MailSetKind::Custom),
        folder("c", "Work/Clients", MailSetKind::Custom),
        folder("h", "Home", MailSetKind::Custom),
        folder("l", "Later", MailSetKind::Label),
    ];
    let after = vec![
        folder("in", "", MailSetKind::Inbox),
        folder("w", "Home/Work", MailSetKind::Custom),
        folder("c", "Home/Work/Clients", MailSetKind::Custom),
        folder("h", "Home", MailSetKind::Custom),
        folder("l", "Soon", MailSetKind::Label),
    ];
    assert_eq!(
        moved_folders(&before, &after),
        [
            ("Work".to_owned(), "Home/Work".to_owned()),
            ("Work/Clients".to_owned(), "Home/Work/Clients".to_owned()),
        ]
    );
    // Gone meanwhile: nothing to follow.
    assert!(moved_folders(&before, &[]).is_empty());
}

#[test]
fn labels_are_found_and_renamed_by_path() {
    let labels = vec![
        Label {
            id: IdTuple::new("sets", "l1"),
            path: "Receipts".into(),
            color: None,
        },
        Label {
            id: IdTuple::new("sets", "l2"),
            path: "Team/Receipts".into(),
            color: Some(0xff0000),
        },
    ];
    assert_eq!(
        label_at(&labels, "Team/Receipts").unwrap().id.element_id,
        "l2"
    );
    assert!(label_at(&labels, "receipts").is_err(), "the path as listed");
    assert_eq!(renamed_path("Receipts", "Bills"), "Bills");
    assert_eq!(renamed_path("Team/Receipts", "Bills"), "Team/Bills");
}
