use super::*;
use crate::manage::model::MessagePassword;
use crate::sync::tuta;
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
fn folders() -> Vec<tuta::Folder> {
    vec![
        folder("in", "", MailSetKind::Inbox),
        folder("dr", "", MailSetKind::Drafts),
        folder("sc", "", MailSetKind::Scheduled),
        folder("w", "Work", MailSetKind::Custom),
    ]
}
fn sets(ids: &[&str]) -> Vec<IdTuple> {
    ids.iter().map(|i| IdTuple::new("sets", *i)).collect()
}

#[test]
fn scheduled_mail_is_in_tutas_scheduled_folder() {
    let f = folders();
    assert_eq!(
        super::super::tuta::location(&sets(&["sc"]), &f),
        (Folder::Other, SCHEDULED.to_owned())
    );
    let by = |id: &str| f.iter().find(|x| x.id.element_id == id).unwrap();
    assert_eq!(
        super::super::tuta::mailbox_of(by("sc")),
        Some(Mailbox::Remote(SCHEDULED.into()))
    );
    // Listed as a folder that holds none, after the account's own.
    let listed = super::super::tuta::remote_folders(&f);
    let names: Vec<&str> = listed.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Work", SCHEDULED]);
    assert!(!listed[1].nestable);
    // Read as a folder, but nothing is moved there.
    let scheduled = Mailbox::Remote(SCHEDULED.into());
    assert_eq!(
        super::super::tuta::listed_folder_for(&f, &scheduled)
            .unwrap()
            .element_id,
        "sc"
    );
    assert!(super::super::tuta::folder_for(&f, &scheduled).is_err());
}

#[test]
fn a_folder_of_ones_own_named_scheduled_keeps_its_name() {
    let mut f = folders();
    f.push(folder("mine", "Scheduled", MailSetKind::Custom));
    let listed = super::super::tuta::remote_folders(&f);
    assert_eq!(
        listed.iter().filter(|r| r.name == SCHEDULED).count(),
        1,
        "{listed:?}"
    );
    assert_eq!(
        super::super::tuta::listed_folder_for(&f, &Mailbox::Remote(SCHEDULED.into()))
            .unwrap()
            .element_id,
        "mine"
    );
    // Tuta's own is then where it would be without a name of its own.
    assert_eq!(
        super::super::tuta::location(&sets(&["sc"]), &f).0,
        Folder::Archive
    );
}

#[test]
fn a_shared_mailboxs_scheduled_folder_isnt_listed() {
    let mut f = folders();
    f.retain(|x| x.kind != Some(MailSetKind::Scheduled));
    let mut shared = folder("ssc", "Team/Scheduled", MailSetKind::Scheduled);
    shared.shared = Some("team-group".into());
    f.push(shared.clone());
    assert_eq!(super::super::tuta::mailbox_of(&shared), None);
    assert!(
        super::super::tuta::remote_folders(&f)
            .iter()
            .all(|r| r.name != SCHEDULED)
    );
}

#[test]
fn rows_in_scheduled_offer_taking_back_for_tuta_only() {
    let mut tuta = Account::new(Provider::Tuta);
    tuta.id = "t".into();
    let mut proton = Account::new(Provider::Proton);
    proton.id = "p".into();
    let mut m = Mail {
        folder: Folder::Other,
        remote_folder: SCHEDULED.into(),
        ..Default::default()
    };
    assert!(is_scheduled_row(&tuta, &m));
    assert!(!is_scheduled_row(&proton, &m));
    m.remote_folder = "Work".into();
    assert!(!is_scheduled_row(&tuta, &m));
}

#[test]
fn how_a_draft_goes_through_tuta() {
    let mut d = Draft {
        id: "tuta-how".into(),
        ..Default::default()
    };
    // Now, without an undo or a password.
    let how = send_how(&d, None, false);
    assert!(how.send_at.is_none() && !how.allow_undo && how.password.is_none());
    // Held for an undo while the composer waits.
    d.server_undo = 10;
    assert!(send_how(&d, None, false).allow_undo);
    // Scheduled: Tuta holds it until then, with no undo.
    let later = send_how(&d, Some(1_900_000_000), true);
    assert_eq!(later.send_at, Some(1_900_000_000));
    assert!(!later.allow_undo && later.contact_passwords);
    // The password typed, else the one kept while it waited.
    d.message_password = MessagePassword::new("typed password");
    assert_eq!(
        send_how(&d, None, false)
            .password
            .as_deref()
            .map(String::as_str),
        Some("typed password")
    );
    let mut kept = d.clone();
    kept.message_password = MessagePassword::new("kept password");
    super::super::proton_extras::keep_message_password(&kept);
    d.message_password = MessagePassword::default();
    assert_eq!(
        send_how(&d, None, false)
            .password
            .as_deref()
            .map(String::as_str),
        Some("kept password")
    );
    super::super::proton_extras::forget_message_password(&d.id);
    assert!(send_how(&d, None, false).password.is_none());
}

#[test]
fn messages_held_for_an_undo_are_remembered_by_their_draft() {
    let sent = |n: &str| Sent {
        mail: IdTuple::new("sent", n),
        send_job: Some(IdTuple::new("jobs", n)),
    };
    note_held("undo-draft", "acct", sent("1"));
    assert!(held("undo-draft"));
    // Sent again from the same draft: the newer one counts.
    note_held("undo-draft", "acct", sent("2"));
    assert_eq!(held_from("undo-draft").unwrap().sent, sent("2"));
    forget_held("undo-draft");
    assert!(!held("undo-draft"));
    // Bounded: the oldest go first.
    for i in 0..MAX_HELD + 5 {
        note_held(&format!("many-{i}"), "acct", sent(&i.to_string()));
    }
    assert!(!held("many-0"));
    assert!(held(&format!("many-{}", MAX_HELD + 4)));
    assert!(HELD.lock().unwrap().len() <= MAX_HELD);
}

#[test]
fn taking_back_needs_a_held_message() {
    let path = crate::sys::temp_dir().join(format!("picacho-tuta-send-{}", uuid::Uuid::new_v4()));
    let keys = std::sync::Arc::new(crate::manage::vault::MemoryKeys::default());
    let backend = Backend::new(std::sync::Arc::new(
        Store::open_with_keys(&path, keys).expect("a store"),
    ));
    assert!(backend.tuta_undo_send("nothing-held").is_err());
    // Held for an account that isn't here (or isn't Tuta's): not taken back.
    note_held(
        "held-elsewhere",
        "gone",
        Sent {
            mail: IdTuple::new("sent", "x"),
            send_job: None,
        },
    );
    assert!(backend.tuta_undo_send("held-elsewhere").is_err());
    forget_held("held-elsewhere");
    let _ = crate::sys::fs::remove_dir_all(&path);
}
