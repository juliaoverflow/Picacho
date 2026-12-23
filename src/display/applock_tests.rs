//! The app lock: its screen covers Picacho until the passcode unlocks it,
//! Settings → Privacy turns it on, changes and off, and coming back after
//! being away locks again.
use super::applock::{LockAction, LockForm};
use super::tests::{act, frame, open, store, two_accounts};
use super::*;
use crate::manage::applock::{Failures, LockSettings, PasscodeHash};
use std::prelude::v1::test;

fn locked_store(after: u64) -> Arc<Store> {
    let store = store();
    LockSettings {
        passcode: Some(PasscodeHash::new("2468").unwrap()),
        biometrics: false,
        biometry: None,
        after,
        ..LockSettings::default()
    }
    .save(&store)
    .unwrap();
    store
}

fn type_in(
    view: &Entity<MailApp>,
    field: fn(&MailApp) -> &Entity<InputState>,
    text: &str,
    cx: &mut VisualTestContext,
) {
    view.update_in(cx, |this, w, cx| {
        let state = field(this).clone();
        MailApp::set(&state, text.to_owned(), w, cx);
    });
}

#[gpui::test]
fn picacho_opens_locked_and_only_its_passcode_unlocks_it(cx: &mut TestAppContext) {
    let (view, cx) = open(locked_store(60), cx);
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.lock.locked);
        assert!(applock::covered(cx), "other windows are covered too");
    });
    assert!(cx.debug_bounds("lock-screen").is_some());
    assert!(cx.debug_bounds("settings-nav").is_none());

    type_in(&view, |this| &this.lock.passcode, "1111", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.lock.locked, "a wrong passcode keeps it locked");
        assert_eq!(
            MailApp::value(&this.lock.passcode, cx),
            "",
            "and is cleared"
        );
        assert_eq!(Failures::load(&this.backend.store).count, 1);
    });
    assert!(cx.debug_bounds("lock-error").is_some());

    type_in(&view, |this| &this.lock.passcode, "2468", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.lock.locked);
        assert!(!applock::covered(cx));
        assert_eq!(
            Failures::load(&this.backend.store).count,
            0,
            "wrong tries are forgotten"
        );
    });
}

#[gpui::test]
fn many_wrong_passcodes_make_the_next_try_wait(cx: &mut TestAppContext) {
    let store = locked_store(60);
    let now = chrono::Utc::now().timestamp();
    for _ in 0..5 {
        Failures::record(&store, now);
    }
    let (view, cx) = open(store, cx);
    // Even the right passcode waits.
    type_in(&view, |this| &this.lock.passcode, "2468", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked);
        assert!(
            this.lock_error()
                .is_some_and(|e| e.starts_with("Too many wrong passcodes")),
            "{:?}",
            this.lock_error()
        );
    });
}

#[gpui::test]
fn settings_turn_the_lock_on_change_its_passcode_and_turn_it_off(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.lock.locked && !this.lock.settings.enabled())
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    frame(cx);
    assert!(cx.debug_bounds("app-lock").is_some());
    assert!(cx.debug_bounds("encrypt-database").is_some());

    act(
        &view,
        Action::Lock(LockAction::Form(Some(LockForm::Enable))),
        cx,
    );
    type_in(&view, |this| &this.lock.new_code, "1357", cx);
    type_in(&view, |this| &this.lock.confirm, "1358", cx);
    act(&view, Action::Lock(LockAction::SubmitForm), cx);
    view.read_with(cx, |this, _| {
        assert!(
            !this.lock.settings.enabled(),
            "two different passcodes are refused"
        );
        assert!(this.lock_form_error().is_some());
    });
    type_in(&view, |this| &this.lock.new_code, "12", cx);
    type_in(&view, |this| &this.lock.confirm, "12", cx);
    act(&view, Action::Lock(LockAction::SubmitForm), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.lock.settings.enabled(), "too short")
    });
    type_in(&view, |this| &this.lock.new_code, "1357", cx);
    type_in(&view, |this| &this.lock.confirm, "1357", cx);
    act(&view, Action::Lock(LockAction::SubmitForm), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.settings.enabled());
        assert!(!this.lock.locked, "turning it on doesn't lock at once");
        let saved = LockSettings::load(&this.backend.store);
        assert!(saved.verify("1357"));
        assert!(
            crate::manage::applock::hides_contents(&this.backend.store),
            "turning the lock on keeps mail out of notifications and widgets"
        );
    });

    act(&view, Action::Lock(LockAction::SetHideContents(false)), cx);
    view.read_with(cx, |this, _| {
        assert!(!crate::manage::applock::hides_contents(&this.backend.store))
    });
    act(&view, Action::Lock(LockAction::SetAfter(300)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(LockSettings::load(&this.backend.store).after, 300)
    });

    // Changing needs the current passcode.
    act(
        &view,
        Action::Lock(LockAction::Form(Some(LockForm::Change))),
        cx,
    );
    type_in(&view, |this| &this.lock.current, "0000", cx);
    type_in(&view, |this| &this.lock.new_code, "9753", cx);
    type_in(&view, |this| &this.lock.confirm, "9753", cx);
    act(&view, Action::Lock(LockAction::SubmitForm), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.settings.verify("1357"), "unchanged");
        assert!(this.lock_form_error().is_some());
    });
    type_in(&view, |this| &this.lock.current, "1357", cx);
    act(&view, Action::Lock(LockAction::SubmitForm), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.settings.verify("9753"));
        assert_eq!(this.lock.settings.after, 300, "kept");
    });

    // Lock Now, then unlock with the new passcode.
    act(&view, Action::Lock(LockAction::LockNow), cx);
    frame(cx);
    assert!(cx.debug_bounds("lock-screen").is_some());
    type_in(&view, |this| &this.lock.passcode, "9753", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    view.read_with(cx, |this, _| assert!(!this.lock.locked));

    act(
        &view,
        Action::Lock(LockAction::Form(Some(LockForm::Disable))),
        cx,
    );
    type_in(&view, |this| &this.lock.current, "9753", cx);
    act(&view, Action::Lock(LockAction::SubmitForm), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.lock.settings.enabled());
        assert!(!LockSettings::load(&this.backend.store).enabled());
    });
    // Off, Lock Now does nothing.
    act(&view, Action::Lock(LockAction::LockNow), cx);
    view.read_with(cx, |this, _| assert!(!this.lock.locked));
}

#[gpui::test]
fn coming_back_after_the_chosen_time_locks_again(cx: &mut TestAppContext) {
    let (view, cx) = open(locked_store(60), cx);
    type_in(&view, |this| &this.lock.passcode, "2468", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    // Away for less than a minute: still open.
    view.update_in(cx, |this, w, cx| {
        this.lock_away_for(Duration::from_secs(20));
        this.lock_activation(true, w, cx);
        assert!(!this.lock.locked);
    });
    // Away for longer: locked.
    view.update_in(cx, |this, w, cx| {
        this.lock_away_for(Duration::from_secs(90));
        this.lock_activation(true, w, cx);
        assert!(this.lock.locked);
        assert!(applock::covered(cx));
    });
}

/// A database whose key is gone opens the recovery window: trying again
/// can't help, Start Over asks once more, then moves it aside and starts
/// Picacho on a new one.
#[gpui::test]
fn a_database_without_its_key_can_be_started_over(cx: &mut TestAppContext) {
    use crate::manage::vault::{self, KeyStore, MemoryKeys};
    cx.update(gpui_component::init);
    let dir = crate::sys::temp_dir().join(format!("mail-recovery-{}", uuid::Uuid::new_v4()));
    let keys: Arc<MemoryKeys> = Arc::default();
    let store = Store::open_with_keys(&dir, keys.clone()).unwrap();
    store.set_preference("old", "yes").unwrap();
    store.set_encrypted(true).unwrap();
    drop(store);
    let name = crate::sys::fs::read_to_string(dir.join(vault::KEY_NAME_FILE)).unwrap();
    keys.delete(&name).unwrap();
    let error = Store::open_with_keys(&dir, keys.clone()).err().unwrap();
    assert_eq!(vault::key_problem(&error), Some(vault::KeyProblem::Missing));

    let started = Rc::new(Cell::new(false));
    let (d, k, s) = (dir.clone(), keys.clone(), started.clone());
    let opener: super::recovery::Opener = Box::new(move || {
        let store = Store::open_with_keys(&d, k.clone())?;
        let s = s.clone();
        Ok(Box::new(move |_: &mut App| {
            assert_eq!(store.preference("old"), None, "a new, empty database");
            s.set(true);
        }) as super::recovery::Start)
    });
    let opened = cx.update(|cx| super::recovery::open(dir.clone(), error, opener, cx));
    cx.run_until_parked();
    futures::executor::block_on(opened).unwrap();
    let window = cx.update(|cx| cx.windows()[0]);
    let cx = VisualTestContext::from_window(window, cx).into_mut();
    let click = |cx: &mut VisualTestContext, selector: &'static str| {
        frame(cx);
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} was not rendered"))
            .center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    };
    click(cx, "recovery-try-again");
    assert!(!started.get(), "still no key");
    click(cx, "recovery-start-over");
    assert!(!started.get(), "asks to be sure first");
    click(cx, "recovery-start-over");
    assert!(started.get());
    let aside = crate::sys::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .any(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("mail.sqlite3.unreadable-")
        });
    assert!(aside, "the old database is kept, aside");
    crate::sys::fs::remove_dir_all(dir).unwrap();
}

#[gpui::test]
fn biometrics_are_turned_on_for_one_kind(cx: &mut TestAppContext) {
    use crate::display::biometric::Biometry;
    let (view, cx) = open(locked_store(60), cx);
    frame(cx);
    view.update_in(cx, |this, _, cx| {
        this.lock.biometry = Some(Biometry::Fingerprint);
        cx.notify();
    });
    act(&view, Action::Lock(LockAction::SetBiometrics(true)), cx);
    view.read_with(cx, |this, _| {
        let saved = LockSettings::load(&this.backend.store);
        assert!(saved.biometrics);
        assert_eq!(saved.biometry.as_deref(), Some("fingerprint"));
        assert!(
            this.lock
                .settings
                .allows_biometry(Biometry::Fingerprint.id())
        );
    });
    // Fingerprints removed: the computer's sign-in is found instead, and
    // stays off until turned on itself.
    view.update_in(cx, |this, _, cx| {
        this.lock.biometry = Some(Biometry::System);
        cx.notify();
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.lock.settings.allows_biometry(Biometry::System.id()));
    });
    act(&view, Action::Lock(LockAction::UseBiometrics), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked, "no prompt for a kind not turned on");
    });
    act(&view, Action::Lock(LockAction::SetBiometrics(false)), cx);
    view.read_with(cx, |this, _| {
        let saved = LockSettings::load(&this.backend.store);
        assert!(!saved.biometrics && saved.biometry.is_none());
    });
}

#[gpui::test]
fn a_wrong_passcode_is_said_and_nothing_else_while_locked(cx: &mut TestAppContext) {
    use super::announce_tests::live_regions;
    let (view, cx) = open(locked_store(60), cx);
    cx.update(|w, _| w.activate_window());
    cx.simulate_accessibility_activation();
    // What Picacho does behind the lock isn't said.
    view.update(cx, |this, cx| {
        this.notice("Moved 3 messages to Archive", false, cx)
    });
    assert!(live_regions(cx).is_empty());
    assert!(
        cx.update(|_, cx| cx
            .try_global::<announce::Announcer>()
            .is_none_or(announce::Announcer::is_empty)),
        "nothing kept to say after unlocking"
    );
    // A wrong passcode is, at once, where focus stays.
    type_in(&view, |this| &this.lock.passcode, "1111", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    let error = view
        .read_with(cx, |this, _| this.lock_error().map(str::to_owned))
        .expect("a wrong passcode's message");
    assert_eq!(
        live_regions(cx),
        vec![(error, "Assertive".to_owned(), true)]
    );
}

/// An account, so Settings shows rather than onboarding.
fn with_an_account(store: &Store) {
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
}

/// A security key set up in Settings unlocks the lock; another doesn't,
/// and says so.
#[gpui::test]
fn a_security_key_set_up_in_settings_unlocks(cx: &mut TestAppContext) {
    use crate::sync::fido_secret::testing::{SoftKey, plug_in};
    let store = locked_store(60);
    with_an_account(&store);
    let (view, cx) = open(store, cx);
    frame(cx);
    view.read_with(cx, |this, _| assert!(!this.lock_offers_key()));
    type_in(&view, |this| &this.lock.passcode, "2468", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    frame(cx);
    assert!(cx.debug_bounds("app-lock-add-key").is_some());

    plug_in(Some(SoftKey::new(1)));
    act(&view, Action::Lock(LockAction::AddSecurityKey), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.key_error(), None);
        let saved = LockSettings::load(&this.backend.store);
        assert_eq!(saved.security_keys.len(), 1);
        assert!(saved.allows_security_key());
        assert_eq!(this.lock.settings, saved);
    });
    frame(cx);
    assert!(cx.debug_bounds("app-lock-keys").is_some());

    // Another key, held to it while locked: it doesn't unlock.
    plug_in(Some(SoftKey::new(2)));
    view.update_in(cx, |this, w, cx| this.lock_now(w, cx));
    frame(cx);
    assert!(cx.debug_bounds("unlock-security-key").is_some());
    act(&view, Action::Lock(LockAction::UseSecurityKey), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked);
        assert!(this.key_error().is_some(), "says why");
    });
    frame(cx);
    assert!(cx.debug_bounds("security-key-error").is_some());

    // The key set up: unlocked.
    plug_in(Some(SoftKey::new(1)));
    act(&view, Action::Lock(LockAction::UseSecurityKey), cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.lock.locked);
        assert!(!applock::covered(cx));
        assert_eq!(this.key_error(), None);
    });

    // Removed, it no longer does.
    let id = view.read_with(cx, |this, _| this.lock.settings.security_keys[0].id.clone());
    act(&view, Action::Lock(LockAction::RemoveSecurityKey(id)), cx);
    view.update_in(cx, |this, w, cx| this.lock_now(w, cx));
    view.read_with(cx, |this, _| {
        assert!(!this.lock_offers_key());
        assert!(
            LockSettings::load(&this.backend.store)
                .security_keys
                .is_empty()
        );
    });
    act(&view, Action::Lock(LockAction::UseSecurityKey), cx);
    view.read_with(cx, |this, _| assert!(this.lock.locked));
    plug_in(None);
}

/// A key with a PIN asks for it on the lock screen, then unlocks with it.
#[gpui::test]
fn a_security_keys_pin_is_asked_for_then_used(cx: &mut TestAppContext) {
    use crate::sync::fido_secret::testing::{SoftKey, plug_in};
    let mut key = SoftKey::new(5);
    key.pin = Some("8642".into());
    let store = locked_store(60);
    let settings = LockSettings::load(&store);
    let salt = settings.salt_for_new_key();
    let enrolled = key.enroll(&salt, Some("8642")).unwrap();
    settings
        .with_key(&salt, "Key", &enrolled, 1)
        .unwrap()
        .save(&store)
        .unwrap();
    let (view, cx) = open(store, cx);
    frame(cx);
    plug_in(Some(key));
    act(&view, Action::Lock(LockAction::UseSecurityKey), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked);
        assert!(this.key_pin_asked());
    });
    frame(cx);
    assert!(cx.debug_bounds("security-key-pin").is_some());
    view.update_in(cx, |this, w, cx| {
        let pin = this.key_pin_field().clone();
        MailApp::set(&pin, "1111", w, cx);
    });
    act(&view, Action::Lock(LockAction::SubmitKeyPin), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked, "a wrong PIN doesn't unlock");
        assert!(this.key_pin_asked(), "and asks again");
    });
    view.update_in(cx, |this, w, cx| {
        let pin = this.key_pin_field().clone();
        MailApp::set(&pin, "8642", w, cx);
    });
    act(&view, Action::Lock(LockAction::SubmitKeyPin), cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.lock.locked);
        assert!(!this.key_pin_asked());
        assert_eq!(MailApp::value(this.key_pin_field(), cx), "", "forgotten");
    });
    plug_in(None);
}

/// Settings → Privacy → Local database: a security key takes the
/// database's key out of the keychain; removing it puts the key back.
#[gpui::test]
fn the_database_key_is_kept_by_security_keys(cx: &mut TestAppContext) {
    use crate::manage::vault::{self, KeyStore, MemoryKeys};
    use crate::manage::vault_keys;
    use crate::sync::fido_secret::testing::{SoftKey, plug_in};
    let dir = crate::sys::temp_dir().join(format!("mail-db-keys-{}", uuid::Uuid::new_v4()));
    let keys: Arc<MemoryKeys> = Arc::default();
    let store = Arc::new(Store::open_with_keys(&dir, keys.clone()).unwrap());
    store.set_encrypted(true).unwrap();
    with_an_account(&store);
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    frame(cx);
    assert!(cx.debug_bounds("database-add-key").is_some());
    let name = crate::sys::fs::read_to_string(dir.join(vault::KEY_NAME_FILE)).unwrap();
    assert!(keys.load(&name).unwrap().is_some());

    plug_in(Some(SoftKey::new(7)));
    act(&view, Action::Lock(LockAction::AddDatabaseKey), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.key_error(), None);
        assert_eq!(this.database_keys().len(), 1);
    });
    assert!(vault_keys::is_on(&dir));
    assert!(keys.load(&name).unwrap().is_none(), "out of the keychain");
    // Named as it is added.
    type_in(&view, |this| this.key_rename_field(), "Spare", cx);
    act(&view, Action::Lock(LockAction::SaveKeyName), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.database_keys()[0].name, "Spare")
    });
    assert_eq!(vault_keys::list(&dir).unwrap()[0].name, "Spare");
    frame(cx);
    assert!(cx.debug_bounds("database-keys").is_some());
    // The same key isn't set up twice.
    act(&view, Action::Lock(LockAction::AddDatabaseKey), cx);
    view.read_with(cx, |this, _| {
        assert!(this.key_error().is_some());
        assert_eq!(this.database_keys().len(), 1);
    });

    let id = view.read_with(cx, |this, _| this.database_keys()[0].id.clone());
    act(&view, Action::Lock(LockAction::RemoveDatabaseKey(id)), cx);
    view.read_with(cx, |this, _| assert!(this.database_keys().is_empty()));
    assert!(!vault_keys::is_on(&dir));
    assert!(keys.load(&name).unwrap().is_some(), "back in the keychain");
    plug_in(None);
    vault::forget_unlocked(&dir);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

/// A database whose key security keys keep opens the recovery window, which
/// looks for a key at once: the key set up opens Picacho, and the app lock
/// doesn't ask for the same touch again.
#[gpui::test]
fn a_security_key_opens_a_database_it_keeps(cx: &mut TestAppContext) {
    use crate::manage::vault::{self, MemoryKeys};
    use crate::manage::vault_keys;
    use crate::sync::fido_secret::testing::{SoftKey, plug_in};
    cx.update(gpui_component::init);
    let dir = crate::sys::temp_dir().join(format!("mail-db-unlock-{}", uuid::Uuid::new_v4()));
    let keys: Arc<MemoryKeys> = Arc::default();
    let store = Store::open_with_keys(&dir, keys.clone()).unwrap();
    store.set_preference("kept", "yes").unwrap();
    store.set_encrypted(true).unwrap();
    let key = SoftKey::new(9);
    let salt = vault_keys::salt_for_new_key(&dir).unwrap();
    let enrolled = key.enroll(&salt, None).unwrap();
    let db_key = store.database_key().unwrap();
    vault_keys::add(&dir, &*keys, &db_key, &salt, &enrolled, "Key").unwrap();
    drop(store);
    // Another process: nothing unwrapped yet.
    vault::forget_unlocked(&dir);
    let error = Store::open_with_keys(&dir, keys.clone()).err().unwrap();
    assert!(vault::security_key_needed(&error));

    let started = Rc::new(Cell::new(false));
    let (d, k, s) = (dir.clone(), keys.clone(), started.clone());
    let opener: super::recovery::Opener = Box::new(move || {
        let store = Store::open_with_keys(&d, k.clone())?;
        let s = s.clone();
        Ok(Box::new(move |_: &mut App| {
            assert_eq!(store.preference("kept").as_deref(), Some("yes"));
            s.set(true);
        }) as super::recovery::Start)
    });
    // A key not set up first: it says so, and nothing opens.
    plug_in(Some(SoftKey::new(3)));
    let opened = cx.update(|cx| super::recovery::open(dir.clone(), error, opener, cx));
    cx.run_until_parked();
    futures::executor::block_on(opened).unwrap();
    assert!(!started.get());
    let window = cx.update(|cx| cx.windows()[0]);
    let cx = VisualTestContext::from_window(window, cx).into_mut();
    frame(cx);
    assert!(
        cx.debug_bounds("recovery-start-over").is_some(),
        "keys lost: start over"
    );
    // The key set up.
    plug_in(Some(key));
    frame(cx);
    let at = cx
        .debug_bounds("recovery-use-key")
        .expect("Use Security Key")
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert!(started.get());
    assert!(vault::take_fresh_unlock(&dir), "counted for the app lock");
    plug_in(None);
    vault::forget_unlocked(&dir);
    let _ = crate::sys::fs::remove_dir_all(dir);
}

/// An organization's policy requiring the app lock: a new window shows only
/// the screen that chooses a passcode, which opens it; the lock then can't
/// be turned off, and the time away offered is the policy's at most.
#[gpui::test]
fn an_organizations_policy_requires_the_lock_before_anything(cx: &mut TestAppContext) {
    use crate::manage::policy::{Policy, testing};
    let _policy = testing::set(Policy {
        app_lock_required: true,
        app_lock_max_after: Some(5 * 60),
        ..Policy::default()
    });
    let store = store();
    with_an_account(&store);
    let (view, cx) = open(store, cx);
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.lock.locked && this.lock.setup_required());
        assert!(applock::covered(cx), "other windows are covered meanwhile");
    });
    assert!(cx.debug_bounds("lock-setup").is_some());
    assert!(cx.debug_bounds("lock-screen").is_none());
    assert!(cx.debug_bounds("settings-nav").is_none());

    // Two passcodes that differ are refused.
    type_in(&view, |this| &this.lock.new_code, "2468", cx);
    type_in(&view, |this| &this.lock.confirm, "2469", cx);
    act(&view, Action::Lock(LockAction::SubmitRequired), cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked && this.lock_form_error().is_some())
    });
    type_in(&view, |this| &this.lock.confirm, "2468", cx);
    act(&view, Action::Lock(LockAction::SubmitRequired), cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.lock.locked, "the window opens");
        assert!(!applock::covered(cx));
        assert!(this.lock.settings.enabled());
        assert!(LockSettings::load(&this.backend.store).verify("2468"));
    });
    frame(cx);
    assert!(cx.debug_bounds("lock-setup").is_none());

    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    frame(cx);
    assert!(cx.debug_bounds("policy-summary").is_some());
    // Turning it off isn't offered.
    act(
        &view,
        Action::Lock(LockAction::Form(Some(LockForm::Disable))),
        cx,
    );
    view.read_with(cx, |this, _| assert_eq!(this.lock_form_open(), None));
    // An hour away is cut to the policy's five minutes.
    act(&view, Action::Lock(LockAction::SetAfter(60 * 60)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.lock.settings.after, 5 * 60);
        assert!(this.lock.settings.enabled());
    });
}

/// An organization's policy requiring an encrypted database: a plain one is
/// encrypted as the window opens, and decrypting is refused.
#[gpui::test]
fn an_organizations_policy_encrypts_the_database(cx: &mut TestAppContext) {
    use crate::manage::policy::{Policy, testing};
    let _policy = testing::set(Policy {
        require_database_encryption: true,
        ..Policy::default()
    });
    let store = store();
    assert!(!store.encrypted());
    let (view, cx) = open(store.clone(), cx);
    // Encrypting runs on a thread of its own.
    for _ in 0..500 {
        cx.run_until_parked();
        if view.read_with(cx, |this, _| this.database_encryption().0) {
            break;
        }
        crate::sys::thread::sleep(Duration::from_millis(10));
    }
    view.read_with(cx, |this, _| {
        let (encrypted, encrypting, _, error) = this.database_encryption();
        assert!(encrypted, "{error:?}");
        assert!(!encrypting);
    });
    assert!(store.encrypted());
    act(&view, Action::Lock(LockAction::AskEncrypt(Some(false))), cx);
    view.read_with(cx, |this, _| assert_eq!(this.database_encryption().2, None));
    act(&view, Action::Lock(LockAction::SetEncrypted(false)), cx);
    for _ in 0..20 {
        cx.run_until_parked();
        crate::sys::thread::sleep(Duration::from_millis(5));
    }
    assert!(store.encrypted(), "still encrypted");
}

/// Settings → Privacy → Programs on This Computer: the tier, the accounts
/// programs see and the folders kept from them are saved as chosen, and
/// the policy's tiers are the only ones offered.
#[gpui::test]
fn programs_get_the_tier_accounts_and_folders_chosen(cx: &mut TestAppContext) {
    use super::applock::programs::ProgramsAction;
    use crate::manage::automation::{AutomationSettings, Scope};
    let (view, cx, store) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    frame(cx);
    // Unchosen: programs get nothing, and only the tiers are offered.
    assert_eq!(AutomationSettings::load(&store).chosen(), Scope::Off);
    assert!(cx.debug_bounds("programs-scope-0").is_some());
    assert!(cx.debug_bounds("programs-account-0").is_none());
    let programs = |a: ProgramsAction| Action::Lock(LockAction::Programs(a));
    act(
        &view,
        programs(ProgramsAction::SetScope(Scope::ReadMetadata)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("programs-account-0").is_some());
    assert_eq!(
        AutomationSettings::load(&store).scope,
        Some(Scope::ReadMetadata)
    );
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    act(
        &view,
        programs(ProgramsAction::SetAccount(home.clone(), false)),
        cx,
    );
    act(
        &view,
        programs(ProgramsAction::ShowFolders(Some(work.clone()))),
        cx,
    );
    frame(cx);
    assert!(
        cx.debug_bounds("programs-folder-0-0").is_some(),
        "the inbox"
    );
    act(
        &view,
        programs(ProgramsAction::SetFolder(
            work.clone(),
            "remote:INBOX/Receipts".into(),
            false,
        )),
        cx,
    );
    act(&view, programs(ProgramsAction::SetRedactCodes(false)), cx);
    let saved = AutomationSettings::load(&store);
    assert_eq!(saved.accounts, Some(vec![work.clone()]));
    assert!(saved.excludes_mailbox(&work, "remote:INBOX/Receipts"));
    assert!(!saved.redact_codes && saved.redact_secrets);
    // The organization's tiers bound what's offered and chosen.
    let _policy = crate::manage::policy::testing::set(crate::manage::policy::Policy {
        allowed_automation_scopes: Some(vec![Scope::ReadMetadata]),
        ..Default::default()
    });
    act(
        &view,
        programs(ProgramsAction::SetScope(Scope::PimWrite)),
        cx,
    );
    assert_eq!(
        AutomationSettings::load(&store).scope,
        Some(Scope::ReadMetadata)
    );
    frame(cx);
    assert!(cx.debug_bounds("programs-scope-1").is_some());
    assert!(
        cx.debug_bounds("programs-scope-2").is_none(),
        "off and read_metadata alone"
    );
}

/// Settings → Privacy → Programs on This Computer: hidden folders the
/// person lets programs use are kept as where they lead and listed with
/// Remove; the system's and Picacho's own can't be.
#[gpui::test]
fn programs_get_the_hidden_folders_allowed(cx: &mut TestAppContext) {
    use super::applock::programs::ProgramsAction;
    use crate::manage::automation::{AutomationSettings, Scope};
    let (view, cx, store) = two_accounts(cx);
    let programs = |a: ProgramsAction| Action::Lock(LockAction::Programs(a));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    act(
        &view,
        programs(ProgramsAction::SetScope(Scope::TriageAndDrafts)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("programs-add-allowed-folder").is_some());
    let dir = crate::sys::temp_dir().join(format!("picacho-allowed-{}", uuid::Uuid::new_v4()));
    let work = dir.join(".local/work");
    crate::sys::fs::create_dir_all(&work).unwrap();
    let work = crate::sys::fs::canonicalize(&work).unwrap();
    act(
        &view,
        programs(ProgramsAction::AllowFolder(work.clone())),
        cx,
    );
    assert_eq!(
        AutomationSettings::load(&store).allowed_folders,
        vec![work.clone()]
    );
    frame(cx);
    assert!(cx.debug_bounds("programs-allowed-folder-0").is_some());
    // Picacho's own folder: refused, nothing saved.
    act(
        &view,
        programs(ProgramsAction::AllowFolder(store.path.clone())),
        cx,
    );
    assert_eq!(AutomationSettings::load(&store).allowed_folders.len(), 1);
    act(
        &view,
        programs(ProgramsAction::RemoveAllowedFolder(work.clone())),
        cx,
    );
    assert!(AutomationSettings::load(&store).allowed_folders.is_empty());
    frame(cx);
    assert!(cx.debug_bounds("programs-allowed-folder-0").is_none());
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

/// Settings → Privacy: Pause Agent Access refuses programs at once, and
/// Agent Activity shows what they asked, read off the window's thread,
/// and forgets it on Clear Log.
#[gpui::test]
fn pause_agent_access_and_agent_activity(cx: &mut TestAppContext) {
    use super::applock::programs::ProgramsAction;
    use crate::manage::automation::{
        self, AuditEntry, AutomationSettings, Client, Failure, Reply, Scope,
    };
    let (view, cx, store) = two_accounts(cx);
    let programs = |a: ProgramsAction| Action::Lock(LockAction::Programs(a));
    // A program asked before the page opened.
    store
        .record_audit(&[AuditEntry {
            at: 1_700_000_000,
            profile: "Work".into(),
            profile_id: String::new(),
            client: Client::Mcp,
            command: "search".into(),
            account: "work@example.com".into(),
            status: "ok".into(),
        }])
        .unwrap();
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("programs-pause").is_some());
    assert!(cx.debug_bounds("agent-activity-0").is_some());
    assert!(cx.debug_bounds("agent-activity-empty").is_none());

    act(
        &view,
        programs(ProgramsAction::SetScope(Scope::ReadBody)),
        cx,
    );
    act(&view, programs(ProgramsAction::SetPaused(true)), cx);
    let saved = AutomationSettings::load(&store);
    assert!(saved.paused);
    assert_eq!(saved.scope, Some(Scope::ReadBody), "the tier is kept");
    // Programs are refused from now on, and that's recorded.
    let gate = automation::Gate::load(&store, Client::Cli);
    assert_eq!(
        gate.admit(Scope::ReadMetadata),
        Err(Reply::failed(Failure::Paused, ""))
    );
    automation::record_answer(
        &store,
        Client::Cli,
        "unread",
        None,
        &Reply::failed(Failure::Paused, ""),
    );
    act(&view, programs(ProgramsAction::RefreshActivity), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let statuses: Vec<&str> = this
            .lock
            .programs
            .activity
            .iter()
            .map(|e| e.status.as_str())
            .collect();
        assert_eq!(statuses, ["paused", "ok"]);
    });
    frame(cx);
    assert!(cx.debug_bounds("agent-activity-1").is_some());

    act(&view, programs(ProgramsAction::SetPaused(false)), cx);
    assert!(!AutomationSettings::load(&store).paused);
    act(&view, programs(ProgramsAction::ClearActivity), cx);
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.programs.activity.is_empty())
    });
    assert!(store.audit_entries(10).unwrap().is_empty());
    assert!(cx.debug_bounds("agent-activity-empty").is_some());
}

/// A key just set up is named at once; Rename names it again, and a name
/// left empty is refused.
#[gpui::test]
fn security_keys_are_named(cx: &mut TestAppContext) {
    use crate::sync::fido_secret::testing::{SoftKey, plug_in};
    let store = locked_store(60);
    with_an_account(&store);
    let (view, cx) = open(store, cx);
    type_in(&view, |this| &this.lock.passcode, "2468", cx);
    act(&view, Action::Lock(LockAction::Unlock), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Privacy), cx);
    plug_in(Some(SoftKey::new(4)));
    act(&view, Action::Lock(LockAction::AddSecurityKey), cx);
    plug_in(None);
    frame(cx);
    assert!(
        cx.debug_bounds("app-lock-keys-name").is_some(),
        "named as it is added"
    );
    type_in(&view, |this| this.key_rename_field(), "  ", cx);
    act(&view, Action::Lock(LockAction::SaveKeyName), cx);
    view.read_with(cx, |this, _| assert!(this.key_error().is_some()));
    type_in(&view, |this| this.key_rename_field(), "Desk key", cx);
    act(&view, Action::Lock(LockAction::SaveKeyName), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.key_error(), None);
        let saved = LockSettings::load(&this.backend.store);
        assert_eq!(saved.security_keys[0].name, "Desk key");
    });
    frame(cx);
    assert!(cx.debug_bounds("app-lock-keys-name").is_none());
    let id = view.read_with(cx, |this, _| this.lock.settings.security_keys[0].id.clone());
    act(
        &view,
        Action::Lock(LockAction::RenameSecurityKey {
            database: false,
            id,
        }),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(this.key_rename_field(), cx), "Desk key")
    });
    act(&view, Action::Lock(LockAction::CancelKeyName), cx);
    frame(cx);
    assert!(cx.debug_bounds("app-lock-keys-name").is_none());
}
