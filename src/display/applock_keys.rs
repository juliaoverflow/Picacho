//! Security keys (their hmac-secret, `fido_secret`) on the lock screen and
//! in Settings → Privacy: unlocking the app lock with one, setting keys up
//! for it, and keeping the local database's key wrapped by them
//! (`vault_keys`).
//!
//! One key's work runs at a time, on a thread of its own; what it waits
//! for (plug in, touch) is followed while it runs, and a key that asks for
//! its PIN gets a field for it, then the same work again with it. On a
//! computer the lock screen starts looking for a key as it appears, so
//! plugging one in and touching it unlocks; a search that finds no key
//! ends quietly. Unlocking with the passcode, or locking, stops it.
use super::*;
use crate::manage::vault_keys;
use crate::sync::fido::{NeedsPin, Prompt as KeyWait};
use crate::sync::fido_secret::{self, Session};

/// What a security key is being asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KeyPurpose {
    /// Unlocking the app lock.
    Unlock,
    /// Setting up a key that unlocks the app lock.
    AddLockKey,
    /// Setting up a key that keeps the database's key.
    AddDatabaseKey,
}

/// A key's work under way.
struct KeyTask {
    purpose: KeyPurpose,
    session: Session,
    /// What it waited for when last looked at.
    shown: KeyWait,
    /// Started by the lock screen appearing, not asked for.
    auto: bool,
    /// A key was found (it got past waiting for one).
    found: bool,
}

/// How often what a key waits for is looked at while it works.
const FOLLOW: Duration = Duration::from_millis(120);

pub(super) struct KeyUi {
    task: Option<KeyTask>,
    /// Counts the work started, so an earlier one's answer changes nothing.
    turn: u64,
    /// The key's PIN, when it asked for it.
    pub(super) pin: Entity<InputState>,
    /// Which work the key asked its PIN for: the field is shown for it.
    pin_for: Option<KeyPurpose>,
    error: Option<(KeyPurpose, String)>,
    /// The security keys set up for the database, as last read.
    database: Vec<vault_keys::KeyInfo>,
    /// Removing a database key is being written.
    saving: bool,
    /// Whether this system can reach a security key for this.
    available: bool,
    /// The key being named: in the database's list (true) or the lock's,
    /// and its id.
    renaming: Option<(bool, String)>,
    /// Its name, as typed.
    pub(super) rename: Entity<InputState>,
}

impl KeyUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            task: None,
            turn: 0,
            pin: input(t!("applock-keys-security-key-pin"), true, window, cx),
            pin_for: None,
            error: None,
            database: Vec::new(),
            saving: false,
            available: fido_secret::available(),
            renaming: None,
            rename: input(t!("applock-keys-name"), false, window, cx),
        }
    }

    /// Stops the work under way (its answer, arriving after, changes
    /// nothing).
    fn end(&mut self) {
        self.turn += 1;
        if let Some(task) = self.task.take() {
            task.session.cancel();
        }
    }

    fn running(&self, purpose: KeyPurpose) -> bool {
        self.task.as_ref().is_some_and(|t| t.purpose == purpose)
    }

    fn error_for(&self, purpose: KeyPurpose) -> Option<&str> {
        self.error
            .as_ref()
            .filter(|(p, _)| *p == purpose)
            .map(|(_, e)| e.as_str())
    }
}

/// What a key waits for, said.
pub(in super::super) fn wait_text(wait: &KeyWait) -> &'static str {
    match wait {
        KeyWait::Touch => t!("proton-login-touch-your-security-key"),
        KeyWait::Insert if cfg!(target_os = "android") => {
            t!("proton-login-hold-your-security-key-against-the")
        }
        KeyWait::Insert if cfg!(target_os = "ios") => {
            t!("proton-login-hold-your-security-key-near-the")
        }
        KeyWait::Insert => t!("proton-login-plug-in-your-security-key"),
        KeyWait::Phone(status) => status,
        KeyWait::Working | KeyWait::Idle | KeyWait::Qr(_) => {
            t!("proton-login-waiting-for-your-key")
        }
    }
}

/// Whether the lock screen looks for a key without being asked: on a
/// computer, where a key is only plugged in; not where looking puts up a
/// system sheet or dialog (a phone's NFC, Windows Hello's).
fn searches_unasked() -> bool {
    #[cfg(windows)]
    {
        !crate::display::windows::has_windows_hello()
    }
    #[cfg(not(windows))]
    {
        cfg!(not(any(target_os = "android", target_os = "ios")))
    }
}

impl MailApp {
    /// Whether the lock screen offers a security key.
    pub(in super::super) fn lock_offers_key(&self) -> bool {
        self.lock.keys.available && self.lock.settings.allows_security_key()
    }

    /// The lock screen came to the front: on a computer, starts looking
    /// for a security key, so plugging one in and touching it unlocks.
    pub(super) fn auto_key_unlock(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let keys = &self.lock.keys;
        if !searches_unasked()
            || !self.lock_offers_key()
            || keys.task.is_some()
            || keys.pin_for.is_some()
        {
            return;
        }
        self.start_key(KeyPurpose::Unlock, true, w, cx);
    }

    /// Stops any key's work, and forgets its PIN: unlocked, or locked.
    pub(super) fn end_key_work(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let keys = &mut self.lock.keys;
        keys.end();
        keys.pin_for = None;
        keys.error = None;
        let pin = keys.pin.clone();
        Self::set(&pin, "", w, cx);
    }

    pub(super) fn lock_key_action(
        &mut self,
        action: LockAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            LockAction::UseSecurityKey => {
                if self.lock.locked && self.lock_offers_key() {
                    self.start_key(KeyPurpose::Unlock, false, w, cx);
                }
            }
            LockAction::AddSecurityKey => {
                if self.lock.locked || !self.lock.settings.enabled() {
                    return;
                }
                self.start_key(KeyPurpose::AddLockKey, false, w, cx);
            }
            LockAction::RemoveSecurityKey(id) => {
                let settings = self.lock.settings.without_key(&id);
                self.save_lock_settings(settings, cx);
            }
            LockAction::AddDatabaseKey => self.add_database_key(w, cx),
            LockAction::RemoveDatabaseKey(id) => self.remove_database_key(id, cx),
            LockAction::SubmitKeyPin => {
                if let Some(purpose) = self.lock.keys.pin_for {
                    if Self::value(&self.lock.keys.pin, cx).is_empty() {
                        return;
                    }
                    self.start_key(purpose, false, w, cx);
                }
            }
            LockAction::CancelSecurityKey => self.end_key_work(w, cx),
            LockAction::RenameSecurityKey { database, id } => {
                let name = if database {
                    self.lock
                        .keys
                        .database
                        .iter()
                        .find(|k| k.id == id)
                        .map(|k| k.name.clone())
                } else {
                    self.lock
                        .settings
                        .security_keys
                        .iter()
                        .find(|k| k.id == id)
                        .map(|k| k.name.clone())
                };
                if let Some(name) = name {
                    self.begin_rename(database, id, name, w, cx);
                }
            }
            LockAction::SaveKeyName => self.save_key_name(cx),
            LockAction::CancelKeyName => self.lock.keys.renaming = None,
            _ => {}
        }
        cx.notify();
    }

    /// Starts `purpose`'s work with the key (stopping any other), with the
    /// PIN typed if the key asked for one.
    fn start_key(
        &mut self,
        purpose: KeyPurpose,
        auto: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keys = &mut self.lock.keys;
        // Already looking: asked for now, it says how it ends.
        if let Some(task) = keys.task.as_mut().filter(|t| t.purpose == purpose) {
            task.auto &= auto;
            return;
        }
        let pin = (keys.pin_for == Some(purpose))
            .then(|| zeroize::Zeroizing::new(Self::value(&keys.pin, cx)))
            .filter(|p| !p.is_empty());
        keys.end();
        keys.error = None;
        let turn = keys.turn;
        let pin = pin.map(|p| p.as_str().to_owned());
        // The PIN goes with this try: not kept in the field after it.
        let field = keys.pin.clone();
        Self::set(&field, "", w, cx);
        match purpose {
            KeyPurpose::Unlock => {
                let settings = &self.lock.settings;
                let Some(salt) = settings.key_salt() else {
                    return;
                };
                let (session, answer) =
                    fido_secret::start_derive(salt, settings.key_candidates(), pin);
                self.key_started(purpose, auto, session, cx);
                cx.spawn_in(w, async move |this, cx| {
                    let derived = answer.await.unwrap_or_else(|_| Err(stopped()));
                    let _ = this.update_in(cx, |this, w, cx| {
                        let Some(task) = this.key_answered(turn) else {
                            return;
                        };
                        match derived {
                            Ok(derived) if !this.lock.locked => drop(derived),
                            Ok(derived) if this.lock.settings.verify_key(&derived) => {
                                this.unlocked(w, cx);
                            }
                            Ok(_) => this.key_failed(
                                task,
                                anyhow::anyhow!(t!("applock-keys-that-key-doesnt-unlock")),
                                w,
                                cx,
                            ),
                            Err(e) => this.key_failed(task, e, w, cx),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            KeyPurpose::AddLockKey => {
                let salt = self.lock.settings.salt_for_new_key();
                let (session, answer) = fido_secret::start_enroll(salt, pin);
                self.key_started(purpose, auto, session, cx);
                cx.spawn_in(w, async move |this, cx| {
                    let enrolled = answer.await.unwrap_or_else(|_| Err(stopped()));
                    let _ = this.update_in(cx, |this, w, cx| {
                        let Some(task) = this.key_answered(turn) else {
                            return;
                        };
                        let name = t!(
                            "applock-keys-security-key-n",
                            n = this.lock.settings.security_keys.len() + 1
                        );
                        let next = enrolled.and_then(|e| {
                            this.lock.settings.with_key(
                                &salt,
                                &name,
                                &e,
                                chrono::Utc::now().timestamp(),
                            )
                        });
                        match next {
                            Ok(settings) => {
                                // Named as it is added, starting from its number.
                                let added = settings
                                    .security_keys
                                    .last()
                                    .map(|k| (k.id.clone(), k.name.clone()));
                                this.save_lock_settings(settings, cx);
                                this.notice(t!("applock-keys-the-key-unlocks-picacho"), false, cx);
                                if let Some((id, name)) = added {
                                    this.begin_rename(false, id, name, w, cx);
                                }
                            }
                            Err(e) => this.key_failed(task, e, w, cx),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            KeyPurpose::AddDatabaseKey => {
                // The file's salt, read off this thread, then the key.
                let store = self.backend.store.clone();
                let read =
                    cx.background_spawn(async move { vault_keys::salt_for_new_key(&store.path) });
                self.key_started(purpose, auto, Session::new(), cx);
                cx.spawn_in(w, async move |this, cx| {
                    let salt = read.await;
                    let _ = this.update_in(cx, |this, w, cx| {
                        if this.lock.keys.turn != turn || !this.lock.keys.running(purpose) {
                            return;
                        }
                        match salt {
                            Ok(salt) => this.enroll_database_key(salt, pin, turn, w, cx),
                            Err(e) => {
                                if let Some(task) = this.key_answered(turn) {
                                    this.key_failed(task, e, w, cx);
                                }
                            }
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
        cx.notify();
    }

    /// Sets a key up for the database, whose file's salt is `salt`.
    fn enroll_database_key(
        &mut self,
        salt: [u8; 32],
        pin: Option<String>,
        turn: u64,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (session, answer) = fido_secret::start_enroll(salt, pin);
        if let Some(task) = self.lock.keys.task.as_mut() {
            task.session = session;
        }
        let store = self.backend.store.clone();
        cx.spawn_in(w, async move |this, cx| {
            let enrolled = match answer.await.unwrap_or_else(|_| Err(stopped())) {
                Ok(enrolled) => enrolled,
                Err(e) => {
                    let _ = this.update_in(cx, |this, w, cx| {
                        if let Some(task) = this.key_answered(turn) {
                            this.key_failed(task, e, w, cx);
                        }
                        cx.notify();
                    });
                    return;
                }
            };
            let Ok(name) = this.update(cx, |this, _| {
                t!(
                    "applock-keys-security-key-n",
                    n = this.lock.keys.database.len() + 1
                )
            }) else {
                return;
            };
            // Wrapped, written, read back, and the keychain's copy removed:
            // off this thread.
            let saved = cx
                .background_spawn(async move {
                    let key = store
                        .database_key()
                        .ok_or_else(|| anyhow::anyhow!(t!("manage-vault-keys-encrypt-first")))?;
                    vault_keys::add(
                        &store.path,
                        store.key_store(),
                        &key,
                        &salt,
                        &enrolled,
                        &name,
                    )
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                let Some(task) = this.key_answered(turn) else {
                    return;
                };
                match saved {
                    Ok(list) => {
                        let added = list.last().map(|k| (k.id.clone(), k.name.clone()));
                        this.lock.keys.database = list;
                        this.notice(t!("applock-keys-the-key-opens-the-database"), false, cx);
                        if let Some((id, name)) = added {
                            this.begin_rename(true, id, name, w, cx);
                        }
                    }
                    Err(e) => this.key_failed(task, e, w, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn add_database_key(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.lock.encrypted || self.lock.encrypting || self.lock.locked {
            return;
        }
        self.start_key(KeyPurpose::AddDatabaseKey, false, w, cx);
    }

    fn remove_database_key(&mut self, id: String, cx: &mut Context<Self>) {
        if self.lock.keys.saving {
            return;
        }
        self.lock.keys.saving = true;
        let store = self.backend.store.clone();
        let work = cx.background_spawn(async move {
            let key = store
                .database_key()
                .ok_or_else(|| anyhow::anyhow!(t!("manage-vault-keys-encrypt-first")))?;
            vault_keys::remove(&store.path, store.key_store(), &key, &id)
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                this.lock.keys.saving = false;
                match result {
                    Ok(list) => {
                        let off = list.is_empty();
                        this.lock.keys.database = list;
                        if off {
                            this.notice(
                                t!("applock-keys-the-keychain-keeps-the-key-again"),
                                false,
                                cx,
                            );
                        }
                    }
                    Err(e) => {
                        this.lock.keys.error = Some((KeyPurpose::AddDatabaseKey, format!("{e:#}")));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Reads which security keys keep the database's key, off this thread.
    pub(in super::super) fn refresh_database_keys(&mut self, cx: &mut Context<Self>) {
        let dir = self.backend.store.path.clone();
        let read = cx.background_spawn(async move { vault_keys::list(&dir) });
        cx.spawn(async move |this, cx| {
            let list = read.await;
            let _ = this.update(cx, |this, cx| {
                match list {
                    Ok(list) => this.lock.keys.database = list,
                    Err(e) => {
                        this.lock.keys.error = Some((KeyPurpose::AddDatabaseKey, format!("{e:#}")))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn key_started(
        &mut self,
        purpose: KeyPurpose,
        auto: bool,
        session: Session,
        cx: &mut Context<Self>,
    ) {
        let keys = &mut self.lock.keys;
        keys.task = Some(KeyTask {
            purpose,
            shown: session.prompt(),
            session,
            auto,
            found: false,
        });
        let turn = keys.turn;
        self.follow_key(turn, cx);
    }

    /// Follows what the key waits for while work `turn` runs.
    fn follow_key(&self, turn: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FOLLOW).await;
                let going = this.update(cx, |this, cx| {
                    let keys = &mut this.lock.keys;
                    if keys.turn != turn {
                        return false;
                    }
                    let Some(task) = keys.task.as_mut() else {
                        return false;
                    };
                    let now = task.session.prompt();
                    if now != task.shown {
                        task.found |= !matches!(now, KeyWait::Insert | KeyWait::Idle);
                        task.shown = now;
                        cx.notify();
                    }
                    true
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// The work `turn` answered: taken, if it is still the one under way.
    fn key_answered(&mut self, turn: u64) -> Option<KeyTask> {
        let keys = &mut self.lock.keys;
        if keys.turn != turn {
            return None;
        }
        let task = keys.task.take()?;
        keys.pin_for = None;
        Some(task)
    }

    /// The key's work failed: a PIN it needs is asked for; a search the
    /// lock screen started that found no key ends quietly.
    fn key_failed(
        &mut self,
        task: KeyTask,
        e: anyhow::Error,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keys = &mut self.lock.keys;
        if e.downcast_ref::<NeedsPin>().is_some() {
            keys.pin_for = Some(task.purpose);
            keys.error = Some((task.purpose, e.to_string()));
            let pin = keys.pin.clone();
            Self::set(&pin, "", w, cx);
            pin.read(cx).focus_handle(cx).focus(w, cx);
            return;
        }
        let found = task.found || !matches!(task.session.prompt(), KeyWait::Insert | KeyWait::Idle);
        if task.auto && !found {
            return;
        }
        keys.error = Some((task.purpose, format!("{e:#}")));
        if task.purpose == KeyPurpose::Unlock {
            self.lock.passcode.read(cx).focus_handle(cx).focus(w, cx);
        }
    }

    /// What a key's work says: what it waits for, its PIN's field and its
    /// error, under the button that started it.
    fn key_status(&self, purpose: KeyPurpose, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let keys = &self.lock.keys;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .when_some(
                keys.task.as_ref().filter(|t| t.purpose == purpose),
                |d, task| {
                    d.child(
                        div()
                            .id("security-key-status")
                            .debug_selector(|| "security-key-status".into())
                            .role(Role::Status)
                            .aria_live(Live::Polite)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(13.))
                            .text_color(rgb(c.text))
                            .child(icon_el("shield", 16., c.accent))
                            .child(wait_text(&task.shown))
                            .child(
                                self.button(
                                    "security-key-cancel",
                                    t!("applock-cancel"),
                                    "",
                                    Action::Lock(LockAction::CancelSecurityKey),
                                    false,
                                    cx,
                                )
                                .ml_auto(),
                            ),
                    )
                },
            )
            .when(keys.pin_for == Some(purpose), |d| {
                d.child(
                    div()
                        .id("security-key-pin")
                        .debug_selector(|| "security-key-pin".into())
                        .w_full()
                        .flex()
                        .gap_2()
                        .child(div().flex_1().child(field(Input::new(&keys.pin), c, false)))
                        .child(self.button(
                            "security-key-pin-submit",
                            t!("applock-keys-continue"),
                            "",
                            Action::Lock(LockAction::SubmitKeyPin),
                            true,
                            cx,
                        )),
                )
            })
            .when_some(keys.error_for(purpose).map(str::to_owned), |d, e| {
                d.child(
                    div()
                        .id("security-key-error")
                        .debug_selector(|| "security-key-error".into())
                        .role(Role::Label)
                        .aria_value(e.clone())
                        .aria_live(Live::Assertive)
                        .aria_atomic(true)
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e),
                )
            })
    }

    /// The lock screen's security key: its button, and what it says.
    pub(super) fn lock_screen_key(&self, column: Div, cx: &Context<Self>) -> Div {
        if !self.lock_offers_key() {
            return column;
        }
        let c = self.colors();
        column
            .child(
                self.button(
                    "unlock-security-key",
                    t!("applock-keys-use-security-key"),
                    "shield",
                    Action::Lock(LockAction::UseSecurityKey),
                    false,
                    cx,
                )
                .w_full()
                .border_1()
                .border_color(rgb(c.border))
                .when(self.lock.keys.running(KeyPurpose::Unlock), |d| {
                    d.opacity(0.6)
                }),
            )
            .child(self.key_status(KeyPurpose::Unlock, cx))
    }

    /// Starts naming the key `id` (in the database's list, or the lock's),
    /// its field holding `name`.
    fn begin_rename(
        &mut self,
        database: bool,
        id: String,
        name: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.lock.keys.renaming = Some((database, id));
        let field = self.lock.keys.rename.clone();
        Self::set(&field, name, w, cx);
        field.read(cx).focus_handle(cx).focus(w, cx);
        cx.notify();
    }

    /// Keeps the name typed for the key being named.
    fn save_key_name(&mut self, cx: &mut Context<Self>) {
        let Some((database, id)) = self.lock.keys.renaming.clone() else {
            return;
        };
        let typed = Self::value(&self.lock.keys.rename, cx);
        let purpose = if database {
            KeyPurpose::AddDatabaseKey
        } else {
            KeyPurpose::AddLockKey
        };
        if vault_keys::clean_name(&typed).is_none() {
            self.lock.keys.error = Some((purpose, t!("applock-keys-name-it").to_owned()));
            return;
        }
        self.lock.keys.renaming = None;
        self.lock.keys.error = None;
        if !database {
            match self.lock.settings.with_key_name(&id, &typed) {
                Ok(settings) => self.save_lock_settings(settings, cx),
                Err(e) => self.lock.keys.error = Some((purpose, format!("{e:#}"))),
            }
            return;
        }
        let dir = self.backend.store.path.clone();
        let work = cx.background_spawn(async move { vault_keys::rename(&dir, &id, &typed) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(list) => this.lock.keys.database = list,
                    Err(e) => this.lock.keys.error = Some((purpose, format!("{e:#}"))),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// A list of security keys set up (in the database's list, or the
    /// lock's), each with its Rename and Remove buttons; the one being
    /// named shows its field.
    fn key_list(
        &self,
        id: &'static str,
        database: bool,
        keys: Vec<(String, String)>,
        remove: fn(String) -> LockAction,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let renaming = self.lock.keys.renaming.as_ref();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .flex()
            .flex_col()
            .gap_2()
            .children(keys.into_iter().enumerate().map(|(i, (key, name))| {
                let row = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("shield", 14., c.muted));
                if renaming.is_some_and(|(d, k)| *d == database && *k == key) {
                    return row
                        .child(
                            div()
                                .id(SharedString::from(format!("{id}-name-{i}")))
                                .debug_selector(move || format!("{id}-name"))
                                .flex_1()
                                .min_w_0()
                                .child(field(Input::new(&self.lock.keys.rename), c, false)),
                        )
                        .child(self.button(
                            SharedString::from(format!("{id}-save-{i}")),
                            t!("applock-keys-save"),
                            "",
                            Action::Lock(LockAction::SaveKeyName),
                            true,
                            cx,
                        ))
                        .child(self.button(
                            SharedString::from(format!("{id}-cancel-{i}")),
                            t!("applock-cancel"),
                            "",
                            Action::Lock(LockAction::CancelKeyName),
                            false,
                            cx,
                        ));
                }
                row.child(div().flex_1().min_w_0().text_size(c.ts(13.)).child(name))
                    .child(
                        self.button(
                            SharedString::from(format!("{id}-rename-{i}")),
                            t!("applock-keys-rename"),
                            "",
                            Action::Lock(LockAction::RenameSecurityKey {
                                database,
                                id: key.clone(),
                            }),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.border)),
                    )
                    .child(
                        self.button(
                            SharedString::from(format!("{id}-remove-{i}")),
                            t!("applock-keys-remove"),
                            "",
                            Action::Lock(remove(key)),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.border)),
                    )
            }))
    }

    /// Settings → Privacy → App Lock: the security keys that unlock it.
    pub(super) fn app_lock_key_rows(&self, rows: Rows, cx: &Context<Self>) -> Rows {
        // Within the app lock's rows (`privacy_page`), while it's on.
        if !self.lock.keys.available {
            return rows;
        }
        let c = self.colors();
        let keys: Vec<(String, String)> = self
            .lock
            .settings
            .security_keys
            .iter()
            .map(|k| (k.id.clone(), k.name.clone()))
            .collect();
        let full = keys.len() >= crate::manage::applock::MOST_KEYS;
        let busy = self.lock.keys.running(KeyPurpose::AddLockKey);
        rows.row(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(self.setting_label(
                    t!("applock-keys-unlock-with-a-security-key"),
                    t!("applock-keys-unlock-caption"),
                ))
                .when(!keys.is_empty(), |d| {
                    d.child(self.key_list(
                        "app-lock-keys",
                        false,
                        keys,
                        LockAction::RemoveSecurityKey,
                        cx,
                    ))
                })
                .when(!full, |d| {
                    d.child(
                        div().flex().child(
                            self.button(
                                "app-lock-add-key",
                                t!("applock-keys-add-security-key"),
                                "plus",
                                Action::Lock(LockAction::AddSecurityKey),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border))
                            .when(busy, |d| d.opacity(0.6)),
                        ),
                    )
                })
                .child(self.key_status(KeyPurpose::AddLockKey, cx)),
        )
    }

    /// Settings → Privacy → Local database: the security keys that keep
    /// its key, while it is encrypted.
    pub(super) fn database_key_rows(&self, rows: Rows, cx: &Context<Self>) -> Rows {
        if !self.lock.keys.available {
            return rows;
        }
        self.shown_with(
            rows,
            self.lock.encrypted,
            t!("applock-encrypt-the-local-database"),
            |rows| self.database_key_row(rows, cx),
        )
    }

    fn database_key_row(&self, rows: Rows, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let keys: Vec<(String, String)> = self
            .lock
            .keys
            .database
            .iter()
            .map(|k| (k.id.clone(), k.name.clone()))
            .collect();
        let on = !keys.is_empty();
        let full = keys.len() >= vault_keys::MOST_KEYS;
        let busy = self.lock.keys.running(KeyPurpose::AddDatabaseKey) || self.lock.keys.saving;
        rows.row(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(self.setting_label(
                    t!("applock-keys-require-a-security-key-to-open"),
                    if on {
                        t!("applock-keys-database-on-caption")
                    } else {
                        t!("applock-keys-database-off-caption")
                    },
                ))
                .when(on, |d| {
                    d.child(self.key_list(
                        "database-keys",
                        true,
                        keys,
                        LockAction::RemoveDatabaseKey,
                        cx,
                    ))
                })
                .when(!full, |d| {
                    d.child(
                        div().flex().child(
                            self.button(
                                "database-add-key",
                                if on {
                                    t!("applock-keys-add-another-key")
                                } else {
                                    t!("applock-keys-add-security-key")
                                },
                                "plus",
                                Action::Lock(LockAction::AddDatabaseKey),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border))
                            .when(busy, |d| d.opacity(0.6)),
                        ),
                    )
                })
                .child(self.key_status(KeyPurpose::AddDatabaseKey, cx)),
        )
    }
}

/// The key's work ended without an answer (its thread stopped).
fn stopped() -> anyhow::Error {
    anyhow::anyhow!(t!("fido-secret-the-security-key-didnt-answer"))
}

#[cfg(test)]
impl MailApp {
    pub(in super::super) fn key_error(&self) -> Option<&str> {
        self.lock.keys.error.as_ref().map(|(_, e)| e.as_str())
    }
    pub(in super::super) fn key_pin_asked(&self) -> bool {
        self.lock.keys.pin_for.is_some()
    }
    pub(in super::super) fn key_pin_field(&self) -> &Entity<InputState> {
        &self.lock.keys.pin
    }
    pub(in super::super) fn key_rename_field(&self) -> &Entity<InputState> {
        &self.lock.keys.rename
    }
    pub(in super::super) fn database_keys(&self) -> &[vault_keys::KeyInfo] {
        &self.lock.keys.database
    }
}
