//! Settings → Backup & Sync: its groups, profiles, Maildir storage and
//! accounts found in other apps set up through the usual form.
use super::migration::{MailTarget, MigrationAction as M};
use super::tests::{act, frame, two_accounts};
use super::*;
use crate::manage::backend::importers::{App as OtherApp, FoundAccount, FoundProfile};
use crate::manage::profiles::Registry;
use std::prelude::v1::test;

/// Scrolls Settings to `selector` and clicks it, returning where it was.
fn click_in_settings(
    view: &Entity<MailApp>,
    selector: &'static str,
    cx: &mut VisualTestContext,
) -> Bounds<Pixels> {
    frame(cx);
    let b = cx.debug_bounds(selector).expect(selector);
    view.update(cx, |this, _| {
        let page = this.settings_scroll.bounds();
        let offset = this.settings_scroll.offset();
        let by = b.top() - page.top() - px(40.);
        this.settings_scroll
            .set_offset(point(offset.x, offset.y - by));
    });
    frame(cx);
    let b = cx.debug_bounds(selector).expect(selector);
    cx.simulate_click(b.center(), Modifiers::none());
    frame(cx);
    b
}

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
        "migration-sync-account",
        "migration-maildir",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    // Tests keep away from this computer's own profiles.
    assert!(cx.debug_bounds("migration-new-profile").is_none());
}

/// Full archives and scheduled backups have their rows; the schedule is
/// saved as chosen, and stays out of backups.
#[gpui::test]
fn archives_and_scheduled_backups_are_offered(cx: &mut TestAppContext) {
    use crate::manage::backend::backup::schedule::{Destination, Frequency, Schedule, What};
    let (view, cx, store) = two_accounts(cx);
    open_page(&view, cx);
    for s in [
        "migration-export-archive",
        "migration-open-archive",
        "migration-schedule-frequency-0",
        "migration-schedule-contents-1",
        "migration-schedule-destination-0",
        "migration-schedule-keep-0",
        "migration-schedule-passphrase",
        "migration-schedule-status",
        "migration-back-up-now",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    act(
        &view,
        Action::Migration(M::ScheduleFrequency(Frequency::Weekly)),
        cx,
    );
    act(
        &view,
        Action::Migration(M::ScheduleContents(What::Everything)),
        cx,
    );
    act(
        &view,
        Action::Migration(M::ScheduleDestination(Destination::Cloud)),
        cx,
    );
    act(&view, Action::Migration(M::ScheduleKeep(14)), cx);
    let saved = Schedule::load(&store);
    assert_eq!(saved.frequency, Frequency::Weekly);
    assert_eq!(saved.contents, What::Everything);
    assert_eq!(saved.destination, Destination::Cloud);
    assert_eq!(saved.keep, 14);
    assert!(
        !saved.themes.is_empty(),
        "where the themes are, for the background"
    );
    // Without cloud storage set up, it says where to set it up.
    frame(cx);
    assert!(
        cx.debug_bounds("migration-schedule-choose-folder")
            .is_none()
    );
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
        calendars: Vec::new(),
        filters: Vec::new(),
        keys: None,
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

/// Mail found in another app can go into Local Folders rather than an
/// account's server: offered beside the accounts, chosen, and imported
/// into `Imported` there, with the other app's tree.
#[gpui::test]
fn found_mail_imports_into_local_folders(cx: &mut TestAppContext) {
    use crate::manage::backend::importers::{FoundMailbox, MailSource};
    use crate::manage::backend::local_folders::FolderPath;
    let (view, cx, store) = two_accounts(cx);
    let mbox = store.path.join("Archive.mbox");
    crate::sys::fs::write(
        &mbox,
        "From a@x Mon Jan  1 00:00:00 2024\nFrom: a@x\nSubject: Old\nMessage-ID: <old@x>\n\nkept\n",
    )
    .unwrap();
    let found = FoundProfile {
        app: OtherApp::Thunderbird,
        name: "default".into(),
        path: "/nowhere".into(),
        accounts: Vec::new(),
        mailboxes: vec![FoundMailbox {
            path: vec!["Local Folders".into(), "Archive".into()],
            source: MailSource::Mbox(mbox),
            messages: 0,
            bytes: 0,
        }],
        address_books: Vec::new(),
        calendars: Vec::new(),
        filters: Vec::new(),
        keys: None,
        note: None,
    };
    view.update(cx, |this, _| this.migration_found_for_test(vec![found]));
    open_page(&view, cx);
    // A dropdown of the two accounts, then Local Folders; none chosen yet.
    assert!(cx.debug_bounds("migration-target-0").is_some());
    click_in_settings(&view, "migration-target-0", cx);
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("its menu");
        assert_eq!(menu.entries.len(), 3);
        assert!(
            menu.entries
                .iter()
                .all(|e| matches!(e, Entry::Item { checked: false, .. }))
        );
    });
    view.update(cx, |this, _| this.menu = None);
    act(&view, Action::Migration(M::ImportMail(0)), cx);
    view.read_with(cx, |this, _| {
        let (ok, text) = this.migration_status_for_test().expect("said");
        assert!(!ok);
        assert_eq!(text, t!("migration-choose-account"));
    });
    act(
        &view,
        Action::Migration(M::Target(MailTarget::LocalFolders)),
        cx,
    );
    act(&view, Action::Migration(M::ImportMail(0)), cx);
    view.read_with(cx, |this, _| {
        let (ok, text) = this.migration_status_for_test().expect("said");
        assert!(ok, "{text}");
        let folder = FolderPath::new(&["Imported", "Local Folders", "Archive"]).unwrap();
        let listed = this.backend.local_messages(&folder).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].summary.subject, "Old");
    });
    // Nothing went to either account's server.
    assert!(store.accounts().unwrap().iter().all(|a| {
        store
            .folders(&a.id)
            .iter()
            .all(|f| !f.label.eq_ignore_ascii_case("Imported"))
    }));
}

#[gpui::test]
fn profiles_are_made_and_removed_from_settings(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let dir = crate::sys::temp_dir().join(format!("picacho-ui-profiles-{}", uuid::Uuid::new_v4()));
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
    let _ = crate::sys::fs::remove_dir_all(dir);
}

/// Sync Settings Through is a dropdown of the accounts: a long address is
/// cut to fit its button, and its menu stays in the window, whatever the
/// window's width.
#[gpui::test]
fn long_addresses_stay_inside_sync_settings_through(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let long = format!("{}@{}.example.com", "a".repeat(70), "b".repeat(40));
    let mut accounts = store.accounts().unwrap();
    for (i, a) in accounts.iter_mut().enumerate() {
        a.email = format!("{i}{long}");
        a.incoming_host = "imap.example.com".into();
        store.save_account(a).unwrap();
    }
    view.update(cx, |this, _| this.accounts = accounts.clone());
    for width in [1440., 900., 700.] {
        cx.simulate_resize(size(px(width), px(1200.)));
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Backup), cx);
        frame(cx);
        let page = cx.debug_bounds("settings-page").expect("the page");
        let b = cx
            .debug_bounds("migration-sync-account")
            .expect("the dropdown");
        assert!(
            b.left() >= page.left() && b.right() <= page.right(),
            "{width}: {b:?} in {page:?}"
        );
        let label = cx
            .debug_bounds("migration-sync-account-label")
            .expect("its label");
        assert!(
            label.left() >= b.left() && label.right() <= b.right(),
            "{width}: {label:?} in {b:?}"
        );
        // Off, then each account.
        let b = click_in_settings(&view, "migration-sync-account", cx);
        view.read_with(cx, |this, _| {
            let menu = this.menu.as_ref().expect("its menu");
            assert_eq!(menu.entries.len(), 3, "{width}");
        });
        let panel = cx.debug_bounds("menu-panel").expect("the menu");
        assert!(
            panel.left() >= px(0.) && panel.right() <= px(width),
            "{width}: {panel:?}"
        );
        // Under the button, from its leading edge, not where it was
        // clicked.
        assert!(
            panel.top() > b.center().y && panel.left() < b.center().x,
            "{width}: {panel:?} under {b:?}"
        );
        view.update(cx, |this, _| this.menu = None);
    }
}

/// Encrypted Settings Sync on the page: the passphrase field whenever sync
/// is on, the encrypted groups only once encryption is (they can't be
/// chosen before), and settings another computer brought show in the
/// window at once.
#[gpui::test]
fn encrypted_sync_groups_and_settings_taken_from_elsewhere(cx: &mut TestAppContext) {
    use crate::manage::backend::settings_sync::Group;
    use crate::manage::workspaces::Workspaces;
    let (view, cx, store) = two_accounts(cx);
    let mut accounts = store.accounts().unwrap();
    for a in &mut accounts {
        a.incoming_host = "imap.example.com".into();
        store.save_account(a).unwrap();
    }
    let account = accounts[0].id.clone();
    view.update(cx, |this, _| {
        this.accounts = accounts.clone();
        this.backend
            .set_settings_sync(&account, &Group::PLAIN)
            .unwrap();
    });
    open_page(&view, cx);
    assert!(cx.debug_bounds("migration-sync-passphrase").is_some());
    assert!(cx.debug_bounds("migration-sync-set-passphrase").is_some());
    assert!(cx.debug_bounds("migration-sync-workspaces").is_none());
    assert!(
        cx.debug_bounds("migration-sync-turn-off-encryption")
            .is_none()
    );
    act(
        &view,
        Action::Migration(M::SyncGroup(Group::Workspaces)),
        cx,
    );
    let groups = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| this.backend.settings_sync().groups)
    };
    assert_eq!(groups(&view, cx), Group::PLAIN, "not before encryption");
    // A passphrase too short is refused before anything is derived.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.migration_sync_passphrase_for_test(), "short", w, cx);
    });
    act(&view, Action::Migration(M::SetSyncPassphrase), cx);
    view.read_with(cx, |this, _| {
        let (ok, _) = this.migration_status_for_test().expect("said");
        assert!(!ok);
        assert!(!this.backend.settings_sync().encrypted);
    });

    // Encrypted (as a passphrase sets it): the encrypted groups offered.
    let mut config = view.read_with(cx, |this, _| this.backend.settings_sync());
    config.encrypted = true;
    store
        .set_preference(
            crate::manage::backend::settings_sync::PREFERENCE,
            &serde_json::to_string(&config).unwrap(),
        )
        .unwrap();
    frame(cx);
    for s in [
        "migration-sync-workspaces",
        "migration-sync-cleanup",
        "migration-sync-localai",
        "migration-sync-junk",
        "migration-sync-turn-off-encryption",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    act(
        &view,
        Action::Migration(M::SyncGroup(Group::Workspaces)),
        cx,
    );
    assert!(groups(&view, cx).contains(&Group::Workspaces));

    // Another computer's workspaces, taken by Settings Sync (here or in
    // the background process): the window reads them again.
    let mut theirs = Workspaces::default();
    theirs.add("Elsewhere");
    store
        .set_preference("workspaces", &serde_json::to_string(&theirs).unwrap())
        .unwrap();
    store
        .set_preference("settings_sync_applied", r#"{"Workspaces":1}"#)
        .unwrap();
    view.update(cx, |this, cx| this.adopt_synced_settings(cx));
    view.read_with(cx, |this, _| {
        assert_eq!(this.workspaces.list.len(), 1);
        assert_eq!(this.workspaces.list[0].name, "Elsewhere");
    });
}

/// A profile's calendars, filters and OpenPGP keys are offered beside its
/// mail: filters become rules here at once (for the account of their
/// address), and calendars without a calendar set up say so.
#[gpui::test]
fn found_calendars_filters_and_keys_are_offered(cx: &mut TestAppContext) {
    use crate::manage::backend::importers::{
        CalendarSource, FoundCalendar, FoundFilters, FoundKeys,
    };
    use crate::manage::organize::{Condition, Rule, RuleAction, RuleField};
    let (view, cx, store) = two_accounts(cx);
    let email = store.accounts().unwrap()[0].email.clone();
    let rule = Rule {
        name: "Receipts".into(),
        conditions: vec![Condition::contains(RuleField::Subject, "receipt")],
        actions: vec![RuleAction::Star],
        enabled: true,
        ..Rule::default()
    };
    let found = FoundProfile {
        app: OtherApp::Thunderbird,
        name: "default".into(),
        path: "/nowhere".into(),
        accounts: Vec::new(),
        mailboxes: Vec::new(),
        address_books: Vec::new(),
        calendars: vec![FoundCalendar {
            name: "Home".into(),
            events: 3,
            tasks: 1,
            source: CalendarSource::Thunderbird {
                db: store.path.join("missing.sqlite"),
                id: "home".into(),
            },
        }],
        filters: vec![FoundFilters {
            name: email.clone(),
            emails: vec![email],
            rules: vec![rule],
            left_out: 0,
        }],
        keys: Some(FoundKeys {
            dir: store.path.join("nowhere"),
            public: 2,
            secret: 1,
            protected: true,
        }),
        note: None,
    };
    view.update(cx, |this, _| this.migration_found_for_test(vec![found]));
    open_page(&view, cx);
    for s in [
        "migration-import-calendars-0",
        "migration-calendar-target-0",
        "migration-task-target-0",
        "migration-import-rules-0",
        "migration-import-keys-0",
        "migration-key-password",
    ] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    act(&view, Action::Migration(M::ImportRules(0)), cx);
    view.read_with(cx, |this, _| {
        let (ok, text) = this.migration_status_for_test().expect("said");
        assert!(ok, "{text}");
        assert_eq!(this.org.rules.len(), 1);
        assert_eq!(this.org.rules[0].name, "Receipts");
        assert!(!this.org.rules[0].account.is_empty());
    });
    // Again: nothing twice.
    act(&view, Action::Migration(M::ImportRules(0)), cx);
    view.read_with(cx, |this, _| assert_eq!(this.org.rules.len(), 1));
    act(&view, Action::Migration(M::ImportCalendars(0)), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let (ok, text) = this.migration_status_for_test().expect("said");
        assert!(!ok, "{text}");
        assert!(text.contains("Home"), "{text}");
    });
}
