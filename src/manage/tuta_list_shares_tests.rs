use super::*;

fn tuta_contacts(b: &Backend) -> Account {
    let mut a = Account::new(crate::manage::model::Provider::Tuta);
    a.email = "ana@tuta.com".into();
    b.store.save_account(&a).unwrap();
    b.set_card_pref(
        SERVER,
        &serde_json::to_string(&carddav::Server {
            url: "https://app.tuta.com".into(),
            tuta_account: a.id.clone(),
            ..Default::default()
        })
        .unwrap(),
    )
    .unwrap();
    a
}

/// Tuta's contact lists are shared, its contacts never: Share is offered
/// on a list alone, with the invite capability among the access offered.
#[test]
fn lists_are_shared_not_contacts() {
    use crate::sync::dav::Access;
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-lists-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&p).unwrap()));
    tuta_contacts(&b);
    assert!(b.shares_address_books());
    assert!(b.address_book_shares("tuta:contacts").is_err());
    assert!(
        b.share_address_book("tuta:contacts", "mailto:bo@tuta.com", None)
            .is_err()
    );
    assert!(Backend::tuta_list_of("tuta-list:../x").is_err());
    assert_eq!(
        b.address_book_access(),
        [Access::Read, Access::ReadWrite, Access::Share]
    );
    let refused = Backend::tuta_list_of("tuta:contacts").unwrap_err();
    assert_eq!(
        refused.to_string(),
        "Tuta shares contact lists, not your contacts. Share a contact list instead."
    );
    assert_eq!(Backend::tuta_list_of("tuta-list:grp1").unwrap(), "grp1");
    let _ = crate::sys::fs::remove_dir_all(&p);
}

/// Invitations are kept as Settings lists them, without their keys, and
/// an unknown one can't be answered.
#[test]
fn list_invitations_are_kept_for_settings() {
    use crate::sync::dav::Access;
    let p = crate::sys::temp_dir().join(format!("picacho-tuta-list-inv-{}", uuid::Uuid::new_v4()));
    let b = Backend::new(Arc::new(Store::open(&p).unwrap()));
    tuta_contacts(&b);
    assert!(b.tuta_list_invitations().is_empty());
    let kept = vec![CalendarInvitation {
        id: "list/inv1".into(),
        name: "Team".into(),
        from: "Bo".into(),
        address: "bo@tuta.com".into(),
        access: Access::ReadWrite,
    }];
    b.set_card_pref(LIST_INVITATIONS, &serde_json::to_string(&kept).unwrap())
        .unwrap();
    assert_eq!(b.tuta_list_invitations(), kept);
    assert!(b.answer_tuta_list_invitation("not an id", true).is_err());
    assert_eq!(b.tuta_list_invitations(), kept, "nothing answered");
    let _ = crate::sys::fs::remove_dir_all(&p);
}
