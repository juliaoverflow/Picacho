//! Settings → Backup & Sync: its groups, profiles, Maildir storage and
//! accounts found in other apps set up through the usual form.
use super::migration::MigrationAction as M;
use super::tests::{act, frame, two_accounts};
use super::*;
use crate::manage::backend::importers::{App as OtherApp, FoundAccount, FoundProfile};
use crate::manage::profiles::Registry;
use std::prelude::v1::test;

fn open_page(view: &Entity<MailApp>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1440.), px(1200.)));
    act(view, Action::Settings, cx);
    act(view, Action::SettingsPage(Page::Backup), cx);
    frame(cx);
}

#[gpui::test]
fn the_page_shows_backup_import_sync_and_storage(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    open_page(&view, cx);
    for s in [
        "migration-passphrase",
        "migration-export-backup",
        "migration-import-backup",
        "migration-scan",
        "migration-scan-path",
        "migration-sync-account-0",
        "migration-maildir",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    // Tests keep away from this computer's own profiles.
    assert!(cx.debug_bounds("migration-new-profile").is_none());
}

#[gpui::test]
fn maildir_storage_turns_on_and_off(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    open_page(&view, cx);
    act(&view, Action::Migration(M::Maildir(true)), cx);
    assert!(store.maildir_on());
    view.read_with(cx, |this, _| {
        let (ok, _) = this.migration_status_for_test().expect("said");
        assert!(ok);
    });
    act(&view, Action::Migration(M::Maildir(false)), cx);
    assert!(!store.maildir_on());
}

#[gpui::test]
fn an_account_found_in_another_app_fills_the_setup_form(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let found = FoundProfile {
        app: OtherApp::Thunderbird,
        name: "default".into(),
        path: "/nowhere".into(),
        accounts: vec![FoundAccount {
            email: "ana@example.org".into(),
            name: "Ana".into(),
            pop3: false,
            incoming_host: "imap.example.org".into(),
            incoming_port: 143,
            incoming_starttls: true,
            smtp_host: "smtp.example.org".into(),
            smtp_port: 587,
            smtp_tls: Some(false),
            username: "ana".into(),
            oauth: false,
            signature: String::new(),
        }],
        mailboxes: Vec::new(),
        address_books: Vec::new(),
        note: None,
    };
    view.update(cx, |this, _| this.migration_found_for_test(vec![found]));
    open_page(&view, cx);
    assert!(cx.debug_bounds("migration-set-up-0-0").is_some());
    act(&view, Action::Migration(M::SetUp(0, 0)), cx);
    view.read_with(cx, |this, cx| {
        assert!(this.step == Step::Credentials);
        assert!(this.manual);
        assert_eq!(MailApp::value(&this.form[EMAIL], cx), "ana@example.org");
        assert_eq!(
            MailApp::value(&this.form[IMAP_HOST], cx),
            "imap.example.org"
        );
        assert_eq!(MailApp::value(&this.form[IMAP_PORT], cx), "143");
        assert_eq!(
            MailApp::value(&this.form[SMTP_HOST], cx),
            "smtp.example.org"
        );
        assert_eq!(MailApp::value(&this.form[LOGIN], cx), "ana");
        assert!(this.incoming_starttls);
        assert_eq!(this.smtp_tls, Some(false));
    });
}

#[gpui::test]
fn profiles_are_made_and_removed_from_settings(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let dir = std::env::temp_dir().join(format!("picacho-ui-profiles-{}", uuid::Uuid::new_v4()));
    let registry = Registry::load_from(
        &dir.join("profiles.json"),
        store.path.clone(),
        Some(dir.join("profiles")),
    );
    view.update(cx, |this, _| this.migration_registry_for_test(registry));
    open_page(&view, cx);
    assert!(cx.debug_bounds("profile-rename-default").is_some());
    // This profile can't be opened again or removed from here.
    assert!(cx.debug_bounds("profile-open-default").is_none());
    assert!(cx.debug_bounds("profile-remove-default-false").is_none());

    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.migration_name_for_test(), "Work", w, cx)
    });
    act(&view, Action::Migration(M::NewProfile), cx);
    let work = view.read_with(cx, |this, _| {
        let list = this.migration_profiles_for_test();
        assert_eq!(list.len(), 2);
        list[1].clone()
    });
    assert_eq!(work.name, "Work");
    assert!(work.path.is_dir());
    frame(cx);
    let open: &'static str = Box::leak(format!("profile-open-{}", work.id).into_boxed_str());
    assert!(cx.debug_bounds(open).is_some());
    // Remove asks first.
    let remove = Action::Migration(M::RemoveProfile(work.id.clone(), true));
    act(&view, remove.clone(), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.migration_profiles_for_test().len(), 2)
    });
    act(&view, remove, cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.migration_profiles_for_test().len(), 1)
    });
    assert!(!work.path.exists());
    let _ = std::fs::remove_dir_all(dir);
}
