//! The app lock's screen, Settings → Privacy (the app lock, the
//! encrypted database and what programs may ask, `programs`), and when
//! Picacho locks.
//!
//! Locked, the main window shows only the lock screen, and Picacho's other
//! windows (messages, composers, Settings, the desktop widget) a cover
//! (`cover`), until the passcode, the device's biometrics or a security
//! key (`keys`) unlock it.
//! Picacho locks as it opens, from Lock Now (the Picacho menu, Settings),
//! and once it has been away (no window of it in front, or in the
//! background on a phone) for the chosen time; "Immediately" locks as soon
//! as it is left. Mail is still checked and announced meanwhile.
use super::*;
use crate::display::biometric::{self, Biometry, Failure};
use crate::manage::applock::{self, Failures, LockSettings, PasscodeHash};
use web_time::Instant;

/// Security keys: unlocking with one, and setting them up.
#[path = "applock_keys.rs"]
pub(super) mod keys;

/// What programs on this computer may ask Picacho (its command line).
#[path = "applock_programs.rs"]
pub(super) mod programs;

/// What the lock's settings form is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LockForm {
    /// Choosing a passcode, to turn the lock on.
    Enable,
    /// The current passcode, then a new one.
    Change,
    /// The current passcode, to turn the lock off.
    Disable,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum LockAction {
    /// Unlock with the passcode typed on the lock screen.
    Unlock,
    /// Unlock with Touch ID, Face ID, the phone's biometrics, Windows
    /// Hello, a fingerprint or the computer's sign-in.
    UseBiometrics,
    LockNow,
    /// Opens (or, with `None`, closes) a settings form.
    Form(Option<LockForm>),
    SubmitForm,
    SetBiometrics(bool),
    /// Seconds away before locking.
    SetAfter(u64),
    /// Asks to confirm encrypting (true) or decrypting (false) the
    /// database; `None` takes the question back.
    AskEncrypt(Option<bool>),
    SetEncrypted(bool),
    /// Keeps senders, subjects and previews out of notifications and widgets.
    SetHideContents(bool),
    /// Puts mail in Spotlight or Windows Search, or takes it out.
    SetSystemSearch(bool),
    /// Windows: opens Indexing Options, to add Picacho's folder by hand.
    OpenIndexingOptions,
    /// Shows what mail says in widgets though the database is encrypted.
    SetWidgetDetailsWhenEncrypted(bool),
    /// Linux: answers the desktop's search though the database is encrypted.
    SetSearchWhenEncrypted(bool),
    /// Programs on This Computer: what the command line may ask.
    Programs(programs::ProgramsAction),
    /// Unlock with a security key (its hmac-secret).
    UseSecurityKey,
    /// Sets up a security key that unlocks the app lock.
    AddSecurityKey,
    /// Stops the security key with this id unlocking the app lock.
    RemoveSecurityKey(String),
    /// Sets up a security key that keeps the database's key (the first
    /// takes it out of the keychain).
    AddDatabaseKey,
    /// Stops the security key with this id keeping the database's key.
    RemoveDatabaseKey(String),
    /// Tries the security key's work again with the PIN typed.
    SubmitKeyPin,
    /// Stops waiting for a security key.
    CancelSecurityKey,
    /// Names a security key: one keeping the database's key (`database`),
    /// or one unlocking the lock.
    RenameSecurityKey {
        database: bool,
        id: String,
    },
    /// Keeps the name typed for the key being named.
    SaveKeyName,
    /// Leaves the key's name as it was.
    CancelKeyName,
    /// Turns the lock on with the passcode chosen on the screen the
    /// organization's policy shows until there is one.
    SubmitRequired,
}

/// Whether Picacho's windows are covered by the lock.
#[derive(Default)]
pub(super) struct Covered(bool);
impl Global for Covered {}

/// Whether the lock covers Picacho's windows now.
pub(super) fn covered(cx: &App) -> bool {
    cx.try_global::<Covered>().is_some_and(|c| c.0)
}

/// The window with the lock screen (the main one), which Picacho's other
/// windows bring forward while it is locked.
pub(super) struct LockOwner(pub(super) AnyWindowHandle);
impl Global for LockOwner {}

/// What a window other than the main one shows while Picacho is locked.
/// Its title goes too: window lists, and an iPad's App Exposé and Stage
/// Manager, show it (a message's subject). Clicking or tapping it brings
/// the main window forward, to unlock there.
pub(super) fn cover(c: Colors, window: &mut Window) -> AnyElement {
    super::window::set_title(window, "Picacho");
    div()
        .id("lock-cover")
        .debug_selector(|| "lock-cover".into())
        .map(|d| super::window::window_frame(d, c, window))
        .map(|d| super::window::detached_insets(d, window))
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .bg(rgb(c.bg))
        .text_color(rgb(c.muted))
        .font_family(theme::ui_font())
        .text_size(c.ts(13.))
        .cursor_pointer()
        .child(icon_el("lock", 28., c.muted))
        .child(t!("applock-picacho-is-locked"))
        .child(
            div()
                .text_size(c.ts(12.))
                .child(t!("applock-unlock-in-the-mail-window")),
        )
        .on_click(|_, _, cx| {
            if let Some(owner) = cx.try_global::<LockOwner>().map(|o| o.0) {
                let _ = owner.update(cx, |_, w, _| w.activate_window());
            }
        })
        .into_any_element()
}

/// How long a prompt that just ended keeps the window's coming back to the
/// front from asking again: on phones the prompt itself sends the app to
/// the background and back.
const PROMPT_SETTLE: Duration = Duration::from_millis(1500);
/// How long after a window leaves the front Picacho counts as away, if no
/// other window of it came forward meanwhile.
const AWAY_CHECK: Duration = Duration::from_millis(400);

pub(super) struct LockUi {
    pub(super) settings: LockSettings,
    pub(super) locked: bool,
    /// Since when Picacho has been away (no window in front), while unlocked.
    away_since: Option<Instant>,
    /// Counts departures, so a check for one that ended does nothing.
    away_turn: u64,
    /// A biometric prompt is up.
    authenticating: bool,
    /// Takes the prompt that is up away (dropped: the passcode unlocked,
    /// or an in-app prompt's window left the front).
    prompt: Option<biometric::Cancel>,
    /// Counts prompts, so an earlier one's answer or status, arriving
    /// late, changes nothing.
    prompt_turn: u64,
    /// The kind the prompt that is up asks with.
    prompt_kind: Option<Biometry>,
    /// What an in-app prompt (fprintd's) says meanwhile.
    prompt_status: Option<String>,
    /// When the last biometric prompt ended.
    prompt_ended: Option<Instant>,
    /// Counts looks for biometrics, so only the latest is kept.
    probe_turn: u64,
    /// Fingerprints not recognized in a row, as last saved.
    saved_misses: u32,
    /// A passcode is being checked.
    checking: bool,
    error: Option<String>,
    /// The biometrics this device has, as found when the window opened or
    /// Settings → Privacy was last opened (where finding them waits on
    /// other processes, `biometric::QUICK` is false: found off the UI
    /// thread, a moment after).
    pub(super) biometry: Option<Biometry>,
    pub(super) passcode: Entity<InputState>,
    pub(super) current: Entity<InputState>,
    pub(super) new_code: Entity<InputState>,
    pub(super) confirm: Entity<InputState>,
    form: Option<LockForm>,
    form_error: Option<String>,
    saving: bool,
    /// Encrypting (true) or decrypting (false) waits for a confirmation.
    confirm_encrypt: Option<bool>,
    encrypting: bool,
    /// Notifications and widgets leave out what mail says.
    hide_contents: bool,
    /// Mail is in Spotlight or Windows Search (`system_search`).
    system_search: bool,
    /// Widgets show what mail says though the database is encrypted.
    widget_details_encrypted: bool,
    /// Linux: the desktop's search is answered though it is encrypted.
    search_when_encrypted: bool,
    /// What programs may ask through the command line.
    pub(super) programs: programs::ProgramsUi,
    /// A phone's screen is covered while Picacho isn't in front, so the
    /// app switcher's picture of it shows no mail.
    pub(super) obscured: bool,
    encrypted: bool,
    encryption_error: Option<String>,
    /// Notifications tapped, and their buttons pressed, while locked: acted
    /// on once unlocked, not behind the lock screen (a reply's composer
    /// is a window of its own; Archive and Delete change mail).
    pub(super) deferred: Vec<Deferred>,
    /// Security keys' work, and the database's keys (`keys`).
    keys: keys::KeyUi,
}

/// What a notification asked for while Picacho was locked.
pub(super) enum Deferred {
    Open(crate::display::notify::Target),
    Quick(crate::display::notify::Target, String),
}

impl LockUi {
    pub(super) fn new(store: &Store, window: &mut Window, cx: &mut App) -> Self {
        let settings = LockSettings::load(store);
        // A security key that opened the database just now (`vault_keys`)
        // counts: its touch isn't asked for again.
        let locked = settings.enabled() && !crate::manage::vault::take_fresh_unlock(&store.path);
        // The organization's policy wants the lock on and it has no
        // passcode yet: the window shows only the screen that sets one
        // (`lock_setup_screen`), as locked.
        let locked =
            locked || (!settings.enabled() && crate::manage::policy::current().app_lock_required);
        // Restarting doesn't give the fingerprint reader more tries. Only
        // ever raised here: another window opening in the same process
        // (or a test's) doesn't take back misses counted since.
        let saved_misses = applock::biometric_misses(store);
        if saved_misses > biometric::misses() {
            biometric::restore_misses(saved_misses);
        }
        crate::manage::applock::set_locked(locked);
        cx.set_global(Covered(locked));
        cx.set_global(LockOwner(window.window_handle()));
        Self {
            settings,
            locked,
            away_since: None,
            away_turn: 0,
            authenticating: false,
            prompt: None,
            prompt_turn: 0,
            prompt_kind: None,
            prompt_status: None,
            prompt_ended: None,
            probe_turn: 0,
            saved_misses,
            checking: false,
            error: None,
            biometry: if biometric::QUICK {
                biometric::available()
            } else {
                None
            },
            passcode: input(t!("applock-passcode"), true, window, cx),
            current: input(t!("applock-current-passcode"), true, window, cx),
            new_code: input(t!("applock-new-passcode"), true, window, cx),
            confirm: input(t!("applock-new-passcode-again"), true, window, cx),
            form: None,
            form_error: None,
            saving: false,
            confirm_encrypt: None,
            encrypting: false,
            encrypted: store.encrypted(),
            encryption_error: None,
            hide_contents: applock::hides_contents(store),
            system_search: crate::manage::system_search::enabled(store),
            widget_details_encrypted: crate::manage::widgets::details_when_encrypted(store),
            search_when_encrypted: crate::manage::system_search::when_encrypted(store),
            programs: programs::ProgramsUi::new(store),
            obscured: false,
            deferred: Vec::new(),
            keys: keys::KeyUi::new(window, cx),
        }
    }

    /// Enter in the lock's fields: unlocks, or submits the settings form.
    pub(super) fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<MailApp>,
    ) -> Vec<Subscription> {
        let mut out = vec![
            cx.subscribe_in(&self.passcode, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.lock_action(LockAction::Unlock, w, cx);
                }
            }),
        ];
        for state in [&self.current, &self.new_code, &self.confirm] {
            out.push(cx.subscribe_in(state, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let action = if this.lock.setup_required() {
                        LockAction::SubmitRequired
                    } else {
                        LockAction::SubmitForm
                    };
                    this.lock_action(action, w, cx);
                }
            }));
        }
        out.push(
            cx.subscribe_in(&self.keys.pin, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.lock_action(LockAction::SubmitKeyPin, w, cx);
                }
            }),
        );
        out.push(
            cx.subscribe_in(&self.keys.rename, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.lock_action(LockAction::SaveKeyName, w, cx);
                }
            }),
        );
        out
    }

    /// The lock's text fields, for the phone's keyboard.
    pub(super) fn fields(&self) -> [&Entity<InputState>; 6] {
        [
            &self.passcode,
            &self.current,
            &self.new_code,
            &self.confirm,
            &self.keys.pin,
            &self.keys.rename,
        ]
    }

    /// Whether the organization's policy wants the lock on and it isn't
    /// yet: the window asks for a passcode before anything else.
    pub(super) fn setup_required(&self) -> bool {
        !self.settings.enabled() && crate::manage::policy::current().app_lock_required
    }

    /// Biometrics unlock: on, for the kind this device has now.
    fn biometrics(&self) -> Option<Biometry> {
        self.biometry
            .filter(|b| self.settings.allows_biometry(b.id()))
    }

    /// Takes away the prompt that is up, if any (its answer, arriving
    /// after, changes nothing).
    fn end_prompt(&mut self) {
        self.prompt_turn += 1;
        self.prompt = None;
        self.prompt_kind = None;
        self.prompt_status = None;
        self.authenticating = false;
    }
}

impl MailApp {
    pub(super) fn lock_action(
        &mut self,
        action: LockAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            LockAction::Unlock => self.unlock_with_passcode(w, cx),
            LockAction::UseBiometrics => self.unlock_with_biometrics(w, cx),
            LockAction::LockNow if !self.lock.settings.enabled() => {
                self.notice(t!("applock-turn-on-the-app-lock-in"), false, cx)
            }
            LockAction::LockNow => self.lock_now(w, cx),
            // The organization's policy keeps the lock on.
            LockAction::Form(Some(LockForm::Disable))
                if crate::manage::policy::current().app_lock_required =>
            {
                self.notice(t!("applock-required-by-organization"), true, cx)
            }
            LockAction::Form(form) => {
                self.lock.form = form;
                self.lock.form_error = None;
                for state in [&self.lock.current, &self.lock.new_code, &self.lock.confirm] {
                    Self::set(state, "", w, cx);
                }
                let first = match form {
                    Some(LockForm::Enable) => Some(&self.lock.new_code),
                    Some(_) => Some(&self.lock.current),
                    None => None,
                };
                if let Some(first) = first {
                    first.read(cx).focus_handle(cx).focus(w, cx);
                }
                // Biometrics may have been set up since the window opened.
                self.refresh_biometry(w, cx);
            }
            LockAction::SubmitForm => self.submit_lock_form(w, cx),
            LockAction::SetBiometrics(on) => {
                let mut settings = self.lock.settings.clone();
                let kind = self.lock.biometry.filter(|_| on);
                settings.biometrics = kind.is_some();
                // For this kind only: another found later stays off.
                settings.biometry = kind.map(|b| b.id().to_owned());
                self.save_lock_settings(settings, cx);
            }
            LockAction::SetAfter(after) => {
                let mut settings = self.lock.settings.clone();
                // Never longer than the organization allows.
                settings.after = crate::manage::policy::current().lock_after(after);
                self.save_lock_settings(settings, cx);
            }
            // The organization's policy keeps the database encrypted.
            LockAction::AskEncrypt(Some(false)) | LockAction::SetEncrypted(false)
                if crate::manage::policy::current().require_database_encryption =>
            {
                self.lock.confirm_encrypt = None;
                self.notice(t!("applock-encryption-required-by-organization"), true, cx)
            }
            LockAction::AskEncrypt(on) => {
                self.lock.confirm_encrypt = on;
                self.lock.encryption_error = None;
            }
            LockAction::SetEncrypted(on) => self.set_database_encrypted(on, cx),
            LockAction::SubmitRequired => {
                self.lock.form = Some(LockForm::Enable);
                self.submit_lock_form(w, cx);
            }
            LockAction::SetHideContents(on) => self.set_hide_contents(on, cx),
            LockAction::SetSystemSearch(on) => self.set_system_search(on, cx),
            LockAction::SetWidgetDetailsWhenEncrypted(on) => {
                let store = self.backend.store.clone();
                if let Err(e) = crate::manage::widgets::set_details_when_encrypted(&store, on) {
                    self.notice(
                        t!("applock-couldnt-save-the-setting", e = format!("{:#}", e)),
                        true,
                        cx,
                    );
                    return;
                }
                self.lock.widget_details_encrypted = on;
                // Widgets show the change now, not at the next new mail.
                cx.background_spawn(async move {
                    crate::manage::widgets::publish_force(&store);
                })
                .detach();
                cx.notify();
            }
            LockAction::SetSearchWhenEncrypted(on) => {
                if let Err(e) =
                    crate::manage::system_search::set_when_encrypted(&self.backend.store, on)
                {
                    self.notice(
                        t!("applock-couldnt-save-the-setting", e = format!("{:#}", e)),
                        true,
                        cx,
                    );
                    return;
                }
                self.lock.search_when_encrypted = on;
                cx.notify();
            }
            LockAction::Programs(action) => self.programs_action(action, cx),
            LockAction::UseSecurityKey
            | LockAction::AddSecurityKey
            | LockAction::RemoveSecurityKey(_)
            | LockAction::AddDatabaseKey
            | LockAction::RemoveDatabaseKey(_)
            | LockAction::SubmitKeyPin
            | LockAction::CancelSecurityKey
            | LockAction::RenameSecurityKey { .. }
            | LockAction::SaveKeyName
            | LockAction::CancelKeyName => self.lock_key_action(action, w, cx),
            LockAction::OpenIndexingOptions => {
                #[cfg(windows)]
                if let Err(e) = std::process::Command::new("control.exe")
                    .arg("srchadmin.dll")
                    .spawn()
                {
                    self.notice(format!("{e}"), true, cx);
                }
            }
        }
        cx.notify();
    }

    fn save_lock_settings(&mut self, settings: LockSettings, cx: &mut Context<Self>) {
        let saved = settings.clone();
        self.write_in_order(
            cx,
            move |b| saved.save(&b.store),
            move |this, result, cx| match result {
                Ok(()) => this.lock.settings = settings,
                Err(e) => this.notice(
                    t!(
                        "applock-couldnt-save-the-app-locks-settings",
                        e = format!("{:#}", e)
                    ),
                    true,
                    cx,
                ),
            },
        );
    }

    /// Locks Picacho now (when the lock is on).
    pub(super) fn lock_now(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.lock.settings.enabled() {
            return;
        }
        self.lock.locked = true;
        crate::manage::applock::set_locked(true);
        // Security keys' PINs go with the lock: unlocking Picacho doesn't
        // unlock them again.
        crate::manage::hardware::forget_pins();
        // Nor are private keys kept parsed in memory behind it.
        crate::manage::openpgp::forget_parsed_secrets();
        // Nor are on-device models (translation, summaries, search: a few
        // hundred MB each) kept loaded.
        crate::manage::local_ai::unload_all();
        // Nor is mail read out from behind it.
        self.stop_reading_aloud(cx);
        self.voice_note = None;
        self.lock.away_since = None;
        self.lock.error = None;
        self.lock.checking = false;
        self.lock.form = None;
        // A key being set up stops; the lock screen looks for one anew.
        self.end_key_work(w, cx);
        self.menu = None;
        Self::set(&self.lock.passcode, "", w, cx);
        cx.set_global(Covered(true));
        cx.refresh_windows();
        if self.in_front(w) {
            self.lock_appeared(w, cx);
        }
        cx.notify();
    }

    /// Whether Picacho is in front: its main window is active, or on iOS
    /// one of its scenes is (an iPad shows several of its windows).
    pub(super) fn in_front(&self, w: &Window) -> bool {
        #[cfg(target_os = "ios")]
        {
            let _ = w;
            crate::ios::scenes::app_active()
        }
        #[cfg(not(target_os = "ios"))]
        {
            w.is_window_active()
        }
    }

    /// The lock screen is in front: asks for biometrics when they're on,
    /// otherwise (or on a computer, as well) puts the cursor in the
    /// passcode field.
    pub(super) fn lock_appeared(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.lock.locked {
            return;
        }
        if self.lock.setup_required() {
            self.lock.new_code.read(cx).focus_handle(cx).focus(w, cx);
            return;
        }
        // A system prompt takes the front while it is up, and gives it
        // back as it ends: not a reason to ask again. An in-app prompt
        // (fprintd's) ends when the window leaves, so asks again on return.
        let settling = self.lock.biometrics().is_some_and(Biometry::draws_prompt)
            && self
                .lock
                .prompt_ended
                .is_some_and(|t| t.elapsed() < PROMPT_SETTLE);
        if self.lock.biometrics().is_some() && !self.lock.authenticating && !settling {
            self.unlock_with_biometrics(w, cx);
        }
        self.auto_key_unlock(w, cx);
        // A phone's keyboard would cover the screen the prompt is asking over.
        if !self.mobile.on || self.lock.biometrics().is_none() {
            self.lock.passcode.read(cx).focus_handle(cx).focus(w, cx);
        }
    }

    fn unlocked(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // A fingerprint prompt still up releases the reader; a security
        // key still looked for is no longer.
        self.lock.end_prompt();
        self.end_key_work(w, cx);
        self.lock.locked = false;
        crate::manage::applock::set_locked(false);
        self.lock.error = None;
        self.lock.away_since = None;
        Self::set(&self.lock.passcode, "", w, cx);
        Failures::clear(&self.backend.store);
        cx.set_global(Covered(false));
        cx.refresh_windows();
        self.focus.focus(w, cx);
        // What notifications asked for meanwhile; what Picacho was opened
        // with is taken as it draws again (`take_launch_requests`).
        for deferred in std::mem::take(&mut self.lock.deferred) {
            match deferred {
                Deferred::Open(target) => self.open_notified(target, w, cx),
                Deferred::Quick(target, action) => self.quick_action(target, &action, w, cx),
            }
        }
        cx.notify();
    }

    fn unlock_with_passcode(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.lock.locked || self.lock.checking {
            return;
        }
        let typed = zeroize::Zeroizing::new(Self::value(&self.lock.passcode, cx));
        if typed.is_empty() {
            return;
        }
        let now = chrono::Utc::now().timestamp();
        if let Some(until) = Failures::load(&self.backend.store).wait_until()
            && until > now
        {
            self.lock.error = Some(wait_message(until - now));
            self.retry_later(until - now, cx);
            return;
        }
        self.lock.checking = true;
        self.lock.error = None;
        let settings = self.lock.settings.clone();
        let check = cx.background_spawn(async move { settings.verify(&typed) });
        cx.spawn_in(w, async move |this, cx| {
            let right = check.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.lock.checking = false;
                if right {
                    biometric::passcode_used();
                    this.save_biometric_misses();
                    this.unlocked(w, cx);
                    return;
                }
                let now = chrono::Utc::now().timestamp();
                let failures = Failures::record(&this.backend.store, now);
                this.lock.error = Some(match failures.wait_until() {
                    Some(until) if until > now => {
                        this.retry_later(until - now, cx);
                        wait_message(until - now)
                    }
                    _ => t!("applock-that-isnt-the-passcode").into(),
                });
                Self::set(&this.lock.passcode, "", w, cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Clears the wait's message once it is over.
    fn retry_later(&self, seconds: i64, cx: &mut Context<Self>) {
        let wait = Duration::from_secs(seconds.max(0) as u64 + 1);
        // The message `wait_message(seconds)` set just before (compared
        // whole: its words are the reader's language).
        let shown = wait_message(seconds);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| {
                if this.lock.error.as_deref().is_some_and(|e| *e == shown) {
                    this.lock.error = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn unlock_with_biometrics(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.lock.locked || self.lock.authenticating {
            return;
        }
        let Some(kind) = self.lock.biometrics() else {
            return;
        };
        self.lock.end_prompt();
        self.lock.authenticating = true;
        self.lock.prompt_kind = Some(kind);
        self.lock.error = None;
        let turn = self.lock.prompt_turn;
        let biometric::Prompt {
            answer,
            mut status,
            cancel,
        } = biometric::authenticate(
            kind,
            t!("applock-unlock-your-mail"),
            biometric::Parent::of(w),
        );
        self.lock.prompt = Some(cancel);
        // What an in-app prompt says, while it is this one.
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(message) = status.next().await {
                let current = this.update(cx, |this, cx| {
                    if this.lock.prompt_turn != turn || !this.lock.authenticating {
                        return false;
                    }
                    this.lock.prompt_status = Some(message);
                    cx.notify();
                    true
                });
                if !matches!(current, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.spawn_in(w, async move |this, cx| {
            let answer = answer.await.unwrap_or(Err(Failure::Cancelled));
            let _ = this.update_in(cx, |this, w, cx| {
                // Fingers it didn't recognize count, however it ended.
                this.save_biometric_misses();
                // Taken away meanwhile (the passcode unlocked, the window
                // left), or a later prompt's: nothing more to do.
                if this.lock.prompt_turn != turn {
                    return;
                }
                this.lock.end_prompt();
                this.lock.prompt_ended = Some(Instant::now());
                if !this.lock.locked {
                    cx.notify();
                    return;
                }
                match answer {
                    // Still allowed: the lock's settings may have changed
                    // while the prompt was up.
                    Ok(()) if this.lock.settings.allows_biometry(kind.id()) => this.unlocked(w, cx),
                    Ok(()) | Err(Failure::Cancelled) => {
                        this.lock.passcode.read(cx).focus_handle(cx).focus(w, cx);
                    }
                    Err(Failure::Failed(why)) => {
                        this.lock.error = Some(why);
                        this.lock.passcode.read(cx).focus_handle(cx).focus(w, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Keeps the count of fingerprints not recognized in a row, when it
    /// changed.
    fn save_biometric_misses(&mut self) {
        let misses = biometric::misses();
        if misses == self.lock.saved_misses {
            return;
        }
        match applock::set_biometric_misses(&self.backend.store, misses) {
            Ok(()) => self.lock.saved_misses = misses,
            Err(e) => eprintln!("Picacho: couldn't keep the fingerprint tries: {e:#}"),
        }
    }

    /// Looks again for this device's biometrics, off the UI thread where
    /// that waits on other processes; asks with them at once if the lock
    /// screen is up and they're newly found.
    pub(super) fn refresh_biometry(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if biometric::QUICK {
            self.lock.biometry = biometric::available();
            return;
        }
        self.lock.probe_turn += 1;
        let turn = self.lock.probe_turn;
        let probe = cx.background_spawn(async move { biometric::available() });
        cx.spawn_in(w, async move |this, cx| {
            let found = probe.await;
            let _ = this.update_in(cx, |this, w, cx| {
                if this.lock.probe_turn != turn {
                    return;
                }
                let before = this.lock.biometrics();
                this.lock.biometry = found;
                if before.is_none()
                    && this.lock.biometrics().is_some()
                    && this.lock.locked
                    && this.in_front(w)
                {
                    this.lock_appeared(w, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_hide_contents(&mut self, on: bool, cx: &mut Context<Self>) {
        let store = self.backend.store.clone();
        if let Err(e) = applock::set_hides_contents(&store, on) {
            self.notice(
                t!("applock-couldnt-save-the-setting", e = format!("{:#}", e)),
                true,
                cx,
            );
            return;
        }
        self.lock.hide_contents = on;
        // Hidden outside Picacho means out of the system's search too.
        if on && self.lock.system_search {
            self.set_system_search(false, cx);
        }
        // Widgets show the change now, not at the next new mail.
        cx.background_spawn(async move {
            crate::manage::widgets::publish_force(&store);
        })
        .detach();
        cx.notify();
    }

    /// Puts mail in the system's search (every message queued, off this
    /// thread: a large cache takes a moment) or takes it out.
    fn set_system_search(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::system_search;
        if on && !system_search::allowed(&self.backend.store) {
            self.notice(t!("manage-system-search-isnt-allowed"), true, cx);
            return;
        }
        self.lock.system_search = on;
        self.write_in_order(
            cx,
            move |b| system_search::set_enabled(&b.store, on),
            move |this, result, cx| match result {
                Ok(()) if on => this.follow_system_search(cx),
                Ok(()) => {}
                Err(e) => {
                    this.lock.system_search = system_search::enabled(&this.backend.store);
                    this.notice(
                        t!("applock-couldnt-save-the-setting", e = format!("{:#}", e)),
                        true,
                        cx,
                    );
                }
            },
        );
        cx.notify();
    }

    /// Settings → Privacy shows how many messages are still being added,
    /// and anything that went wrong, while they are.
    fn follow_system_search(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            // At most an hour: a very large cache, or a system that
            // doesn't answer, is shown as it stands by then.
            for _ in 0..1800 {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                let Ok(going) = this.update(cx, |this, cx| {
                    if this.retired || !this.lock.system_search {
                        return false;
                    }
                    cx.notify();
                    crate::manage::system_search::status().waiting > 0
                }) else {
                    return;
                };
                if !going {
                    break;
                }
            }
        })
        .detach();
    }

    /// Tells the system what it may show of Picacho outside it: on Android
    /// 13 and later, no picture of it in Recents while the lock is on.
    pub(super) fn sync_platform_privacy(&self) {
        #[cfg(target_os = "android")]
        crate::android::set_recents_private(self.lock.settings.enabled());
        // iOS: the window is covered natively as Picacho leaves the screen.
        #[cfg(target_os = "ios")]
        crate::ios::set_privacy_cover(self.lock.settings.enabled());
    }

    /// Picacho came to the front (`active`) or left it: its main window, or
    /// on iOS any of its scenes.
    pub(super) fn lock_activation(&mut self, active: bool, w: &mut Window, cx: &mut Context<Self>) {
        // A phone in the background is the first app its system ends for
        // memory: on-device models (a few hundred MB each) go as it leaves.
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if !active {
            crate::manage::local_ai::unload_all();
        }
        // A phone's app switcher pictures the screen as Picacho leaves it.
        if self.mobile.on && cfg!(any(target_os = "android", target_os = "ios")) {
            let obscured = !active && self.lock.settings.enabled();
            if obscured != self.lock.obscured {
                self.lock.obscured = obscured;
                cx.notify();
            }
        }
        // An in-app prompt (fprintd's) gives the reader back as Picacho
        // leaves the front; a system prompt is what took the front.
        if !active
            && self.lock.authenticating
            && self.lock.prompt_kind.is_some_and(|b| !b.draws_prompt())
        {
            self.lock.end_prompt();
            cx.notify();
        }
        if !self.lock.settings.enabled() || self.lock.authenticating {
            return;
        }
        if active {
            if let Some(since) = self.lock.away_since.take()
                && self.lock.settings.locks_after(since.elapsed())
            {
                self.lock_now(w, cx);
            } else if self.lock.locked {
                self.lock_appeared(w, cx);
            }
            return;
        }
        if self.lock.locked || self.lock.away_since.is_some() {
            return;
        }
        self.lock.away_turn += 1;
        let turn = self.lock.away_turn;
        // A phone goes by Picacho itself being in front (on an iPad, any of
        // its scenes: `in_front`). On a computer, focus may have gone to
        // another of Picacho's windows: away only if none is in front.
        let check = if cfg!(any(target_os = "android", target_os = "ios")) {
            Duration::ZERO
        } else {
            AWAY_CHECK
        };
        cx.spawn_in(w, async move |this, cx| {
            cx.background_executor().timer(check).await;
            let _ = this.update_in(cx, |this, w, cx| {
                let phone = cfg!(any(target_os = "android", target_os = "ios"));
                if this.lock.away_turn != turn
                    || this.lock.locked
                    || this.in_front(w)
                    || (!phone && cx.active_window().is_some())
                {
                    return;
                }
                if this.lock.settings.effective_after() == 0 {
                    this.lock_now(w, cx);
                    return;
                }
                let since = Instant::now();
                this.lock.away_since = Some(since);
                // Locks while still away once the time is up, whichever
                // window comes back first (a phone's timers wait while it
                // sleeps; coming back checks too).
                let after = Duration::from_secs(this.lock.settings.effective_after());
                cx.spawn_in(w, async move |this, cx| {
                    cx.background_executor().timer(after).await;
                    let _ = this.update_in(cx, |this, w, cx| {
                        if this.lock.away_since == Some(since) && !this.in_front(w) {
                            this.lock_now(w, cx);
                        }
                    });
                })
                .detach();
            });
        })
        .detach();
    }

    fn submit_lock_form(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.lock.form else {
            return;
        };
        if self.lock.saving {
            return;
        }
        if form == LockForm::Disable && crate::manage::policy::current().app_lock_required {
            self.lock.form_error = Some(t!("applock-required-by-organization").into());
            return;
        }
        let current = zeroize::Zeroizing::new(Self::value(&self.lock.current, cx));
        let new_code = zeroize::Zeroizing::new(Self::value(&self.lock.new_code, cx));
        let confirm = zeroize::Zeroizing::new(Self::value(&self.lock.confirm, cx));
        if form != LockForm::Disable {
            if let Err(e) = applock::check_passcode(&new_code) {
                self.lock.form_error = Some(e.to_string());
                return;
            }
            if *new_code != *confirm {
                self.lock.form_error = Some(t!("applock-the-two-new-passcodes-arent-the").into());
                return;
            }
        }
        if form != LockForm::Enable && current.is_empty() {
            self.lock.form_error = Some(t!("applock-enter-the-current-passcode").into());
            return;
        }
        self.lock.saving = true;
        self.lock.form_error = None;
        let before = self.lock.settings.clone();
        // Offered from the start where the device has biometrics; the
        // computer's sign-in (its password) only once turned on.
        let biometry = self
            .lock
            .biometry
            .filter(|b| !matches!(b, Biometry::System));
        let store = self.backend.store.clone();
        let work = cx.background_spawn(async move {
            if form != LockForm::Enable && !before.verify(&current) {
                anyhow::bail!(t!("applock-that-isnt-the-current-passcode"));
            }
            let settings = match form {
                LockForm::Disable => LockSettings {
                    after: before.after,
                    ..LockSettings::default()
                },
                LockForm::Enable => LockSettings {
                    passcode: Some(PasscodeHash::new(&new_code)?),
                    biometrics: biometry.is_some(),
                    biometry: biometry.map(|b| b.id().to_owned()),
                    after: before.after,
                    ..LockSettings::default()
                },
                LockForm::Change => LockSettings {
                    passcode: Some(PasscodeHash::new(&new_code)?),
                    ..before
                },
            };
            // Saved here too, off the UI thread.
            settings.save(&store)?;
            Ok(settings)
        });
        cx.spawn_in(w, async move |this, cx| {
            let result = work.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.lock.saving = false;
                match result {
                    Ok(settings) => {
                        // The passcode the organization's policy asked for:
                        // the window opens.
                        let required = this.lock.setup_required();
                        this.lock.settings = settings;
                        if required && this.lock.locked {
                            for state in [&this.lock.new_code, &this.lock.confirm] {
                                Self::set(state, "", w, cx);
                            }
                            this.unlocked(w, cx);
                        }
                        this.sync_platform_privacy();
                        // A lock that notifications and widgets give away
                        // locks little: they stop showing mail too (one
                        // switch away).
                        if form == LockForm::Enable && !this.lock.hide_contents {
                            this.set_hide_contents(true, cx);
                        }
                        this.lock_action(LockAction::Form(None), w, cx);
                        this.notice(
                            match form {
                                LockForm::Enable => t!("applock-picacho-will-ask-for-its-passcode"),
                                LockForm::Change => t!("applock-the-passcode-was-changed"),
                                LockForm::Disable => t!("applock-the-app-lock-is-off"),
                            },
                            false,
                            cx,
                        );
                    }
                    Err(e) => this.lock.form_error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Encrypts the database where the organization's policy wants it
    /// encrypted and it isn't (as the window opens): it can't be decrypted
    /// meanwhile, and a failure is said, and tried again at the next launch.
    pub(super) fn enforce_database_encryption(&mut self, cx: &mut Context<Self>) {
        if !crate::manage::policy::current().require_database_encryption
            || self.lock.encrypted
            || self.lock.encrypting
            || self.retired
        {
            return;
        }
        self.notice(t!("applock-policy-encrypting"), false, cx);
        self.set_database_encrypted(true, cx);
    }

    fn set_database_encrypted(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.lock.encrypting {
            return;
        }
        self.lock.encrypting = true;
        self.lock.confirm_encrypt = None;
        self.lock.encryption_error = None;
        // Its own thread rather than the executor's: copying a large
        // database takes a while, and holds the cache meanwhile.
        let backend = self.backend.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        let started = crate::sys::thread::Builder::new()
            .name(t!("applock-encrypt-database").into())
            .spawn(move || {
                let result = backend.store.set_encrypted(on);
                // Decrypted copies of opened attachments lie outside the
                // database: gone, written again when opened. Also when the
                // database is encrypted but its draft files haven't all
                // followed yet (an error, retried later).
                if on && backend.store.encrypted() {
                    backend.forget_opened_attachments();
                }
                let _ = tx.send(result);
            });
        if let Err(e) = started {
            self.lock.encrypting = false;
            self.lock.encryption_error = Some(e.to_string());
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!("applock-encrypting-stopped-part-way")))
            });
            let _ = this.update(cx, |this, cx| {
                this.lock.encrypting = false;
                this.lock.encrypted = this.backend.store.encrypted();
                // Decrypting forgets the keys that kept its key.
                this.refresh_database_keys(cx);
                // The widgets' snapshot is a file outside the database.
                if on && this.lock.encrypted && !this.lock.hide_contents {
                    this.set_hide_contents(true, cx);
                }
                match result {
                    Ok(()) => this.notice(
                        if on {
                            t!("applock-the-local-database-is-encrypted")
                        } else {
                            t!("applock-the-local-database-is-no-longer")
                        },
                        false,
                        cx,
                    ),
                    Err(e) => {
                        // Not left for Settings alone to say.
                        if on && crate::manage::policy::current().require_database_encryption {
                            this.notice(
                                t!("applock-policy-encryption-failed", e = format!("{e:#}")),
                                true,
                                cx,
                            );
                        }
                        this.lock.encryption_error = Some(format!("{e:#}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// A phone's screen while Picacho is out of front with the lock on: no
    /// mail for the app switcher's picture.
    pub(super) fn privacy_cover(&self, window: &mut Window) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id("privacy-cover")
            .debug_selector(|| "privacy-cover".into())
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(c.bg))
            .child(icon_el("logo", 44., c.accent))
            .map(|d| super::window::window_frame(d, c, window))
    }

    /// The lock screen, in place of the whole window.
    pub(super) fn lock_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let phone = self.mobile.on;
        let insets = phone.then(|| self.mobile_insets(window));
        let biometrics = self.lock.biometrics();
        let busy = self.lock.checking || self.lock.authenticating;
        let mut column = div()
            .w_full()
            .max_w(px(320.))
            .px_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(icon_el("logo", 44., c.accent))
            .child(
                div()
                    .mt_2()
                    .text_size(c.ts(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.text))
                    .child(t!("applock-picacho-is-locked")),
            )
            .child(
                div()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(match (biometrics, self.lock_offers_key()) {
                        (Some(b), _) => t!("applock-use-or-enter-your-passcode", label = b.label()),
                        (None, true) => t!("applock-keys-use-your-security-key-or").into(),
                        (None, false) => t!("applock-enter-your-passcode").into(),
                    }),
            )
            // What the fingerprint reader wants, while it is reading.
            .when_some(
                self.lock
                    .prompt_status
                    .clone()
                    .filter(|_| self.lock.authenticating),
                |d, status| {
                    d.child(
                        div()
                            .id("lock-biometric-status")
                            .debug_selector(|| "lock-biometric-status".into())
                            .role(Role::Status)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(13.))
                            .text_color(rgb(c.text))
                            .text_center()
                            .child(icon_el("fingerprint", 16., c.accent))
                            .child(status),
                    )
                },
            )
            .child(
                div()
                    .w_full()
                    .mt_2()
                    .child(field(Input::new(&self.lock.passcode), c, false)),
            )
            .when_some(self.lock.error.clone(), |d, error| {
                d.child(
                    div()
                        .id("lock-error")
                        .debug_selector(|| "lock-error".into())
                        // A live region: a wrong passcode is said at once,
                        // as focus stays in the passcode field.
                        .role(Role::Label)
                        .aria_value(error.clone())
                        .aria_live(Live::Assertive)
                        .aria_atomic(true)
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .text_center()
                        .child(error),
                )
            })
            .child(
                self.button(
                    "unlock",
                    if self.lock.checking {
                        t!("applock-checking")
                    } else {
                        t!("applock-unlock")
                    },
                    "",
                    Action::Lock(LockAction::Unlock),
                    true,
                    cx,
                )
                .w_full()
                .when(busy, |d| d.opacity(0.6)),
            );
        column = self.lock_screen_key(column, cx);
        if let Some(b) = biometrics {
            column = column.child(
                self.button(
                    "unlock-biometrics",
                    &t!("applock-use", title = b.title()),
                    b.icon(),
                    Action::Lock(LockAction::UseBiometrics),
                    false,
                    cx,
                )
                .w_full()
                .border_1()
                .border_color(rgb(c.border)),
            );
        }
        div()
            .id("lock-screen")
            .debug_selector(|| "lock-screen".into())
            .key_context("Locked")
            .track_focus(&self.focus)
            .map(|d| super::window::window_frame(d, c, window))
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(rgb(c.bg))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(c.ts(14.))
            .when_some(insets, |d, i| {
                d.pt(px(i.top))
                    .pb(px(i.bottom.max(i.keyboard)))
                    .pl(px(i.left))
                    .pr(px(i.right))
            })
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.quit_app(cx)))
            .on_action(|_: &Minimize, w, _| w.minimize_window())
            .child(column)
    }

    /// The screen the organization's policy shows in place of the window
    /// until the lock has a passcode: choosing one is all it offers.
    pub(super) fn lock_setup_screen(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let insets = self.mobile.on.then(|| self.mobile_insets(window));
        let column = div()
            .w_full()
            .max_w(px(320.))
            .px_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(icon_el("lock", 44., c.accent))
            .child(
                div()
                    .mt_2()
                    .text_size(c.ts(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.text))
                    .text_center()
                    .child(t!("applock-policy-choose-passcode")),
            )
            .child(
                div()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(t!("applock-policy-choose-passcode-caption")),
            )
            .child(
                div()
                    .w_full()
                    .mt_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(field(Input::new(&self.lock.new_code), c, false))
                    .child(field(Input::new(&self.lock.confirm), c, false)),
            )
            .when_some(self.lock.form_error.clone(), |d, error| {
                d.child(
                    div()
                        .id("lock-setup-error")
                        .debug_selector(|| "lock-setup-error".into())
                        .role(Role::Label)
                        .aria_value(error.clone())
                        .aria_live(Live::Assertive)
                        .aria_atomic(true)
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .text_center()
                        .child(error),
                )
            })
            .child(
                self.button(
                    "lock-setup-submit",
                    if self.lock.saving {
                        t!("applock-saving")
                    } else {
                        t!("applock-turn-on")
                    },
                    "lock",
                    Action::Lock(LockAction::SubmitRequired),
                    true,
                    cx,
                )
                .w_full()
                .when(self.lock.saving, |d| d.opacity(0.6)),
            );
        div()
            .id("lock-setup")
            .debug_selector(|| "lock-setup".into())
            .key_context("Locked")
            .track_focus(&self.focus)
            .map(|d| super::window::window_frame(d, c, window))
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(rgb(c.bg))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(c.ts(14.))
            .when_some(insets, |d, i| {
                d.pt(px(i.top))
                    .pb(px(i.bottom.max(i.keyboard)))
                    .pl(px(i.left))
                    .pr(px(i.right))
            })
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.quit_app(cx)))
            .on_action(|_: &Minimize, w, _| w.minimize_window())
            .child(column)
    }

    /// Mail in Spotlight, Windows Search, the phone's search (Android) or
    /// the desktop's search: its switch, and how adding mail is going.
    fn system_search_rows(&self, rows: Rows, cx: &Context<Self>) -> Rows {
        use crate::manage::system_search;
        let c = self.colors();
        let allowed = system_search::allowed(&self.backend.store);
        // Not while it's no longer allowed: the worker takes mail out then.
        let on = self.lock.system_search && allowed;
        let (title, caption) = if cfg!(windows) {
            (
                t!("applock-show-mail-in-windows-search"),
                t!("applock-windows-search-caption"),
            )
        } else if cfg!(target_os = "android") {
            (
                t!("applock-show-mail-in-phone-search"),
                t!("applock-phone-search-caption"),
            )
        } else if system_search::PUSHES {
            (
                t!("applock-show-mail-in-spotlight"),
                t!("applock-spotlight-caption"),
            )
        } else {
            (
                t!("applock-show-mail-in-desktop-search"),
                t!("applock-desktop-search-caption"),
            )
        };
        let caption = if allowed {
            caption
        } else {
            t!("applock-system-search-not-while-hidden")
        };
        let mut rows = rows.row(self.switch_setting(
            title,
            caption,
            "system-search".into(),
            on,
            Action::Lock(LockAction::SetSystemSearch(!on)),
            cx,
        ));
        // Linux, where nothing is copied out of the database: answering
        // while it is encrypted, if asked for (any program on the session
        // bus can ask).
        if !system_search::PUSHES {
            let when = self.lock.search_when_encrypted;
            rows = self.shown_with(
                rows,
                self.lock.encrypted && !self.lock.hide_contents,
                self.encrypted_shows_with(),
                |rows| {
                    rows.row(self.switch_setting(
                        t!("applock-answer-desktop-search-while-encrypted"),
                        t!("applock-answer-desktop-search-while-encrypted-caption"),
                        "search-when-encrypted".into(),
                        when,
                        Action::Lock(LockAction::SetSearchWhenEncrypted(!when)),
                        cx,
                    ))
                },
            );
        }
        self.shown_with(rows, on, title, |mut rows| {
            let status = system_search::status();
            if status.waiting > 0 {
                rows =
                    rows.row(div().text_size(c.ts(12.)).text_color(rgb(c.accent)).child(
                        t!("applock-system-search-adding", count = status.waiting).to_string(),
                    ));
            }
            if let Some(error) = status.error {
                let mut problem = div().flex().flex_col().gap_2().child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(error),
                );
                if cfg!(windows) {
                    problem = problem.child(
                        div().flex().child(
                            self.button(
                                "system-search-indexing-options",
                                t!("applock-open-indexing-options"),
                                "",
                                Action::Lock(LockAction::OpenIndexingOptions),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border)),
                        ),
                    );
                }
                rows = rows.row(problem);
            }
            rows
        })
    }

    /// The setting that shows what's offered only while the database is
    /// encrypted and mail isn't hidden outside Picacho (Settings' search).
    fn encrypted_shows_with(&self) -> &'static str {
        if self.lock.encrypted {
            t!("applock-hide-mail-outside-picacho")
        } else {
            t!("applock-encrypt-the-local-database")
        }
    }

    /// Settings → Privacy.
    pub(super) fn privacy_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let lock = &self.lock;
        let on = lock.settings.enabled();
        let caption = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let unlocks = match lock.biometry {
            Some(b) => t!("applock-your-passcode-or", label = b.label()),
            None => t!("applock-your-passcode").into(),
        };
        let mut app_lock = Rows::new().row(self.switch_setting(
            t!("applock-lock-picacho"),
            &t!("applock-ask-for-when-picacho-opens-and", unlocks = unlocks),
            "app-lock".into(),
            on,
            Action::Lock(LockAction::Form(Some(if on {
                LockForm::Disable
            } else {
                LockForm::Enable
            }))),
            cx,
        ));
        let policy = crate::manage::policy::current();
        if policy.app_lock_required {
            app_lock = app_lock.row(caption(t!("applock-required-by-organization")));
        }
        if matches!(lock.form, Some(LockForm::Enable | LockForm::Disable)) {
            app_lock = app_lock.row(self.lock_form(cx));
        }
        app_lock = self.shown_with(app_lock, on, t!("applock-lock-picacho"), |mut app_lock| {
            if let Some(b) = lock.biometry {
                let allowed = lock.settings.allows_biometry(b.id());
                app_lock = app_lock.row(self.switch_setting(
                    &t!("applock-unlock-with", title = b.title()),
                    match b {
                        Biometry::System => t!("applock-system-authentication-caption"),
                        Biometry::WindowsHello => t!("applock-windows-hello-caption"),
                        _ => "",
                    },
                    "app-lock-biometrics".into(),
                    allowed,
                    Action::Lock(LockAction::SetBiometrics(!allowed)),
                    cx,
                ));
            } else if cfg!(any(
                target_os = "macos",
                target_os = "ios",
                target_os = "android",
                target_os = "linux",
                target_os = "freebsd",
                windows
            )) {
                app_lock = app_lock.row(caption(t!("applock-set-up-touch-id-face-id")));
            }
            app_lock = self.app_lock_key_rows(app_lock, cx);
            // Only the times the organization's policy allows, and its
            // longest where that isn't one of them.
            let effective = lock.settings.effective_after();
            let mut choices: Vec<(String, Action, bool)> = applock::AFTER_CHOICES
                .iter()
                .filter(|(after, _)| policy.app_lock_max_after.is_none_or(|max| *after <= max))
                .map(|(after, label)| {
                    (
                        (*label).to_owned(),
                        Action::Lock(LockAction::SetAfter(*after)),
                        effective == *after,
                    )
                })
                .collect();
            if let Some(max) = policy.app_lock_max_after
                && !applock::AFTER_CHOICES
                    .iter()
                    .any(|(after, _)| *after == max)
            {
                choices.push((
                    t!("applock-minutes", minutes = max / 60),
                    Action::Lock(LockAction::SetAfter(max)),
                    effective == max,
                ));
            }
            app_lock = app_lock
                .row(self.setting(
                    t!("applock-require-the-passcode"),
                    &match policy.app_lock_max_after {
                        Some(max) => t!("applock-policy-lock-after-caption", minutes = max / 60),
                        None => String::new(),
                    },
                    self.segmented("app-lock-after", choices, cx),
                ))
                .row(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(
                            self.button(
                                "app-lock-change",
                                t!("applock-change-passcode"),
                                "",
                                Action::Lock(LockAction::Form(Some(LockForm::Change))),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border)),
                        )
                        .child(
                            self.button(
                                "app-lock-now",
                                t!("applock-lock-now"),
                                "lock",
                                Action::Lock(LockAction::LockNow),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border)),
                        ),
                );
            if lock.form == Some(LockForm::Change) {
                app_lock = app_lock.row(self.lock_form(cx));
            }
            app_lock
        });
        let mut outside = Rows::new().row(self.switch_setting(
            t!("applock-hide-mail-outside-picacho"),
            t!("applock-notifications-and-widgets-say-how-much"),
            "hide-contents".into(),
            lock.hide_contents,
            Action::Lock(LockAction::SetHideContents(!lock.hide_contents)),
            cx,
        ));
        if crate::manage::system_search::available() {
            outside = self.system_search_rows(outside, cx);
        }
        let encrypted = lock.encrypted;
        let mut database = Rows::new().row(self.switch_setting(
            t!("applock-encrypt-the-local-database"),
            t!("applock-mail-drafts-contacts-calendars-and-settings"),
            "encrypt-database".into(),
            encrypted,
            Action::Lock(LockAction::AskEncrypt(Some(!encrypted))),
            cx,
        ));
        if policy.require_database_encryption {
            database = database.row(caption(t!("applock-encryption-required-by-organization")));
        }
        // The widgets' snapshot is a file outside the encrypted database:
        // what mail says stays out of it unless asked for.
        let shown = lock.widget_details_encrypted;
        database = self.shown_with(
            database,
            encrypted && !lock.hide_contents,
            self.encrypted_shows_with(),
            |rows| {
                rows.row(self.switch_setting(
                    t!("applock-show-mail-in-widgets-while-encrypted"),
                    t!("applock-show-mail-in-widgets-while-encrypted-caption"),
                    "widget-details-when-encrypted".into(),
                    shown,
                    Action::Lock(LockAction::SetWidgetDetailsWhenEncrypted(!shown)),
                    cx,
                ))
            },
        );
        database = self.database_key_rows(database, cx);
        if lock.encrypting {
            database = database.row(div().text_size(c.ts(12.)).text_color(rgb(c.accent)).child(
                if encrypted {
                    t!("applock-decrypting-the-local-database")
                } else {
                    t!("applock-encrypting-the-local-database")
                },
            ));
        }
        if let Some(on) = lock.confirm_encrypt {
            let (text, label) = if on {
                (
                    t!("applock-encrypting-copies-the-whole-database-which"),
                    t!("applock-encrypt"),
                )
            } else {
                (
                    t!("applock-the-database-will-be-stored-without"),
                    t!("applock-decrypt"),
                )
            };
            database = database.row(
                div()
                    .id("encrypt-database-confirm")
                    .debug_selector(|| "encrypt-database-confirm".into())
                    .p_3()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.warning))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(caption(text))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(self.button(
                                "encrypt-database-cancel",
                                t!("applock-cancel"),
                                "",
                                Action::Lock(LockAction::AskEncrypt(None)),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                "encrypt-database-go",
                                label,
                                "lock",
                                Action::Lock(LockAction::SetEncrypted(on)),
                                true,
                                cx,
                            )),
                    ),
            );
        }
        if let Some(error) = &lock.encryption_error {
            database = database.row(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(error.clone()),
            );
        }
        // BIMI and the rest of Check sender, as each message opens: off,
        // since the lookups tell senders when their mail was opened.
        let senders = Rows::new().row(self.switch_setting(
            t!("bimi-check-senders-when-messages-open"),
            t!("bimi-check-senders-caption"),
            "bimi-auto".into(),
            self.brand_auto,
            Action::SetBrandAuto(!self.brand_auto),
            cx,
        ));
        let senders = self.sender_picture_rows(senders, cx);
        self.settings_column()
            .children(self.policy_group(&policy, cx))
            .child(self.settings_group(t!("applock-app-lock"), app_lock))
            .child(self.settings_group(t!("applock-notifications-widgets"), outside))
            .child(self.settings_group(t!("bimi-senders"), senders))
            .child(self.settings_group(t!("applock-local-database"), database))
            .children(self.programs_group(&policy, cx))
            .children(self.agent_activity_group(cx))
            .into_any_element()
    }

    /// What the organization's policy sets, where it was read and what was
    /// wrong with it: shown only where there is a policy.
    fn policy_group(
        &self,
        policy: &crate::manage::policy::Policy,
        _cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if !policy.sets_anything() && policy.problems.is_empty() {
            return None;
        }
        let c = self.colors();
        let line = |text: String, color: u32| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(color))
                .child(text)
        };
        let mut rows = Rows::new().row(
            div()
                .id("policy-summary")
                .debug_selector(|| "policy-summary".into())
                .flex()
                .flex_col()
                .gap_1()
                .child(line(t!("applock-policy-explained").to_owned(), c.text))
                .children(
                    policy
                        .summary()
                        .into_iter()
                        .map(|s| line(format!("• {s}"), c.text)),
                ),
        );
        if !policy.sources.is_empty() {
            rows = rows.row(line(
                t!(
                    "applock-policy-read-from",
                    sources = policy.sources.join(", ")
                ),
                c.muted,
            ));
        }
        if !policy.problems.is_empty() {
            rows = rows.row(
                div()
                    .id("policy-problems")
                    .debug_selector(|| "policy-problems".into())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(policy.problems.iter().map(|p| line(p.message(), c.danger))),
            );
        }
        Some(
            self.settings_group(t!("applock-policy-title"), rows)
                .into_any_element(),
        )
    }

    /// The form that turns the lock on or off, or changes its passcode.
    fn lock_form(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let lock = &self.lock;
        let Some(form) = lock.form else {
            return div().id("app-lock-form");
        };
        let (title, submit) = match form {
            LockForm::Enable => (
                t!("applock-choose-a-passcode-of-at-least"),
                t!("applock-turn-on"),
            ),
            LockForm::Change => (
                t!("applock-enter-the-current-passcode-then-the"),
                t!("applock-change-passcode-2"),
            ),
            LockForm::Disable => (
                t!("applock-enter-the-passcode-to-turn-the"),
                t!("applock-turn-off"),
            ),
        };
        div()
            .id("app-lock-form")
            .debug_selector(|| "app-lock-form".into())
            .max_w(px(360.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(title),
            )
            .when(form != LockForm::Enable, |d| {
                d.child(field(Input::new(&lock.current), c, false))
            })
            .when(form != LockForm::Disable, |d| {
                d.child(field(Input::new(&lock.new_code), c, false))
                    .child(field(Input::new(&lock.confirm), c, false))
            })
            .when_some(lock.form_error.clone(), |d, e| {
                d.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(self.button(
                        "app-lock-cancel",
                        t!("applock-cancel"),
                        "",
                        Action::Lock(LockAction::Form(None)),
                        false,
                        cx,
                    ))
                    .child(
                        self.button(
                            "app-lock-submit",
                            if lock.saving {
                                t!("applock-saving")
                            } else {
                                submit
                            },
                            "",
                            Action::Lock(LockAction::SubmitForm),
                            true,
                            cx,
                        )
                        .when(lock.saving, |d| d.opacity(0.6)),
                    ),
            )
    }
}

#[cfg(test)]
impl MailApp {
    pub(super) fn lock_error(&self) -> Option<&str> {
        self.lock.error.as_deref()
    }
    pub(super) fn lock_form_error(&self) -> Option<&str> {
        self.lock.form_error.as_deref()
    }
    pub(super) fn lock_form_open(&self) -> Option<LockForm> {
        self.lock.form
    }
    /// Whether the database is encrypted, whether that's under way, a
    /// question waiting, and the last error.
    pub(super) fn database_encryption(&self) -> (bool, bool, Option<bool>, Option<&str>) {
        (
            self.lock.encrypted,
            self.lock.encrypting,
            self.lock.confirm_encrypt,
            self.lock.encryption_error.as_deref(),
        )
    }
    /// As if Picacho had left the front `away` ago.
    pub(super) fn lock_away_for(&mut self, away: Duration) {
        self.lock.away_since = Instant::now().checked_sub(away);
    }
}

fn wait_message(seconds: i64) -> String {
    let wait = if seconds >= 120 {
        t!("applock-minutes", minutes = (seconds + 59) / 60)
    } else {
        t!("applock-seconds", seconds = seconds)
    };
    t!("applock-too-many-wrong-passcodes-try-again", wait = wait)
}
