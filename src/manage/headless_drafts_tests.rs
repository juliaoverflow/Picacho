//! Drafts started without a window: as the window's Reply starts them,
//! quoted, signed and addressed as Settings → Composing says.
use super::*;
use crate::manage::model::{Identity, Provider};

fn backend() -> (Backend, std::path::PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-headless-{}", uuid::Uuid::new_v4()));
    let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let store = Arc::new(Store::open_with_keys(&dir, keys).unwrap());
    (Backend::new(store), dir)
}

fn account(email: &str) -> Account {
    let mut a = Account::new(Provider::Imap);
    a.email = email.into();
    a.name = "Ana".into();
    a
}

#[test]
fn addresses_are_added_once() {
    assert_eq!(
        with_addresses("Bo <bo@example.org>", &["BO@example.org".into()]),
        "Bo <bo@example.org>"
    );
    assert_eq!(
        with_addresses("", &[" cy@example.org ".into(), "".into()]),
        "cy@example.org"
    );
    assert_eq!(
        with_addresses(
            "\"Doe, Jo\" <jo@example.org>",
            &["Cy <cy@example.org>".into(), "cy@example.org".into()]
        ),
        "\"Doe, Jo\" <jo@example.org>, Cy <cy@example.org>"
    );
}

#[test]
fn quotes_are_bounded_and_nest_compactly() {
    let long = "line\n".repeat(MAX_QUOTE / 5 + 10);
    let cut = bounded_quote(&long);
    assert!(cut.len() <= MAX_QUOTE + 8, "{}", cut.len());
    assert!(cut.ends_with("\n[…]"));
    assert_eq!(bounded_quote("short"), "short");
    let quoted = quoted("Hi\n\n> before", 1_700_000_000, "Bo");
    let lines: Vec<&str> = quoted.lines().collect();
    assert!(lines[0].contains("Bo"), "{quoted}");
    assert_eq!(&lines[1..], ["> Hi", ">", ">> before"]);
}

#[test]
fn a_reply_answers_from_the_address_it_came_to_and_signs_as_set() {
    let (b, dir) = backend();
    let mut a = account("ana@work.example");
    a.identities.push(Identity {
        id: "sales".into(),
        email: "sales@work.example".into(),
        ..Identity::default()
    });
    b.store.save_account(&a).unwrap();
    let options = composing::ComposeOptions {
        signature: "Ana".into(),
        quote_original: false,
        ..composing::ComposeOptions::default()
    };
    b.store
        .set_preference(
            composing::PREFERENCE,
            &serde_json::to_string(&options).unwrap(),
        )
        .unwrap();
    let m = Mail {
        id: "m1".into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "bo@example.org".into(),
        sender: "Bo".into(),
        to: "sales@work.example".into(),
        subject: "Re: Prices".into(),
        message_id: "<m1@example.org>".into(),
        ..Mail::default()
    };
    let d = b
        .write_draft(
            &a,
            Some(Answering {
                mail: &m,
                all: false,
                quote: Some("Their text".into()),
            }),
            DraftText {
                body: "Thanks!".into(),
                ..DraftText::default()
            },
        )
        .unwrap();
    // Not "Re: Re:", from the address it was sent to, to Bo.
    assert_eq!(d.subject, "Re: Prices");
    assert_eq!(d.identity, "sales");
    assert_eq!(d.to, "Bo <bo@example.org>");
    // Settings quote nothing here; the signature goes below the text.
    assert!(!d.body.contains("Their text"), "{}", d.body);
    assert!(d.body.starts_with("Thanks!"), "{}", d.body);
    assert!(d.body.contains("Ana"), "{}", d.body);
    assert_eq!(d.signature, "Ana");
    assert!(d.send_at.is_none() && d.outbox.is_none() && !d.formatted);
    // A new message: the account's own address, and the subject given.
    let d = b
        .write_draft(
            &a,
            None,
            DraftText {
                subject: Some("Hello".into()),
                to: vec!["cy@example.org".into()],
                ..DraftText::default()
            },
        )
        .unwrap();
    assert_eq!(
        (d.subject.as_str(), d.to.as_str()),
        ("Hello", "cy@example.org")
    );
    assert!(d.identity.is_empty() && d.original.is_empty() && d.reply_id.is_empty());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn a_mailbox_kept_to_its_aliases_answers_as_one_to_the_contact_behind_its_reverse_alias() {
    use crate::manage::forwarding::{Alias, ForwardingAccount, ForwardingService};
    let (b, dir) = backend();
    let a = account("ana@work.example");
    b.store.save_account(&a).unwrap();
    forwarding::save(
        &b.store,
        &[ForwardingAccount {
            id: "sl".into(),
            service: ForwardingService::SimpleLogin,
            deliver_to: Some(a.id.clone()),
            aliases_only: true,
            aliases: vec![Alias {
                id: "1".into(),
                email: "shop@sl.example".into(),
                enabled: true,
                ..Alias::default()
            }],
            ..ForwardingAccount::default()
        }],
    )
    .unwrap();
    forwarding::remember_contacts(
        &b.store,
        [(
            "ra.bo@reply.sl.example".to_owned(),
            "bo@example.org".to_owned(),
        )],
    )
    .unwrap();
    let m = Mail {
        id: "m1".into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "ra.bo@reply.sl.example".into(),
        sender: "Bo".into(),
        to: "shop@sl.example".into(),
        subject: "Order".into(),
        ..Mail::default()
    };
    let d = b
        .write_draft(
            &a,
            Some(Answering {
                mail: &m,
                all: false,
                quote: Some("Write to ana@work.example".into()),
            }),
            DraftText::default(),
        )
        .unwrap();
    assert_eq!(d.send_as, "shop@sl.example");
    assert!(d.to.contains("bo@example.org"), "{}", d.to);
    assert!(!d.to.contains("reply.sl.example"), "{}", d.to);
    // Nothing quoted names the mailbox behind the alias.
    assert!(!d.body.contains("ana@work.example"), "{}", d.body);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn files_are_copied_among_the_drafts_own_and_sealed_while_the_database_is_encrypted() {
    let (b, dir) = backend();
    let outside = crate::sys::temp_dir().join(format!("picacho-attach-{}", uuid::Uuid::new_v4()));
    crate::sys::fs::create_dir_all(&outside).unwrap();
    let report = outside.join("report.pdf");
    crate::sys::fs::write(&report, b"%PDF report").unwrap();
    crate::sys::fs::create_dir_all(outside.join("older")).unwrap();
    let older = outside.join("older/report.pdf");
    crate::sys::fs::write(&older, b"%PDF older").unwrap();
    let kept = b
        .keep_draft_files("d1", &[report.clone(), report.clone(), older.clone()])
        .unwrap();
    assert_eq!(kept.len(), 2, "each file once");
    assert!(kept.iter().all(|k| k.starts_with(&b.store.path)));
    assert_ne!(kept[0], kept[1], "names kept distinct");
    assert_eq!(crate::sys::fs::read(&kept[1]).unwrap(), b"%PDF older");
    // The copies outlast the file the program wrote.
    crate::sys::fs::remove_file(&report).unwrap();
    assert_eq!(crate::sys::fs::read(&kept[0]).unwrap(), b"%PDF report");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = crate::sys::fs::metadata(&kept[0])
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    // A file that's gone: nothing kept of the request.
    let missing = outside.join("missing.pdf");
    assert!(
        b.keep_draft_files("d2", &[kept[0].clone(), missing])
            .is_err()
    );
    assert!(
        crate::sys::fs::read_dir(b.store.path.join("draft-files").join("d2"))
            .map(|e| e.count() == 0)
            .unwrap_or(true)
    );
    // Sealed while the database is encrypted, and read back whole.
    crate::sys::fs::write(&report, b"secret").unwrap();
    crate::manage::sealed_files::set_key(&b.store.path, Some(zeroize::Zeroizing::new([7u8; 32])));
    let sealed = b
        .keep_draft_files("d3", std::slice::from_ref(&report))
        .unwrap();
    let on_disk = crate::sys::fs::read(&sealed[0]).unwrap();
    assert!(!on_disk.windows(6).any(|w| w == b"secret"));
    assert_eq!(
        crate::manage::sealed_files::read(&sealed[0]).unwrap(),
        b"secret"
    );
    assert_eq!(crate::manage::sealed_files::len(&sealed[0]).unwrap(), 6);
    crate::manage::sealed_files::set_key(&b.store.path, None);
    // Only what programs may attach: nothing hidden, no links, nothing of
    // the store's own.
    let hidden = outside.join(".ssh");
    crate::sys::fs::create_dir_all(&hidden).unwrap();
    crate::sys::fs::write(hidden.join("id_ed25519"), b"key").unwrap();
    let error = b
        .keep_draft_files("d4", &[hidden.join("id_ed25519")])
        .unwrap_err();
    assert!(
        format!("{error:#}").starts_with("path_refused: hidden: "),
        "{error:#}"
    );
    let error = b.keep_draft_files("d4", &[sealed[0].clone()]).unwrap_err();
    assert!(format!("{error:#}").contains("protected: "), "{error:#}");
    #[cfg(unix)]
    {
        let link = outside.join("link.pdf");
        std::os::unix::fs::symlink(&report, &link).unwrap();
        assert!(b.keep_draft_files("d4", &[link]).is_err());
    }
    assert!(
        !b.store.path.join("draft-files").join("d4").exists() || {
            crate::sys::fs::read_dir(b.store.path.join("draft-files").join("d4"))
                .map(|e| e.count() == 0)
                .unwrap_or(true)
        }
    );
    // A hidden folder the person lets programs use.
    let mut settings = crate::manage::automation::AutomationSettings::load(&b.store);
    settings.set_allowed_folder(&crate::sys::fs::canonicalize(&hidden).unwrap(), true);
    settings.save(&b.store).unwrap();
    assert_eq!(
        b.keep_draft_files("d4", &[hidden.join("id_ed25519")])
            .unwrap()
            .len(),
        1
    );
    // Unsaved drafts' copies are pruned whole.
    b.prune_draft_files("d1");
    assert!(!b.store.path.join("draft-files").join("d1").exists());
    let _ = crate::sys::fs::remove_dir_all(&dir);
    let _ = crate::sys::fs::remove_dir_all(&outside);
}
