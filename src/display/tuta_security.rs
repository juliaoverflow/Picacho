//! A Tuta account's security in its Settings (Settings → the account →
//! Tuta security, `manage/tuta_security.rs`): the sessions signed in (each
//! ended, or all others), second factors (an authenticator app added with
//! a QR code and a code from it, any removed), the recovery code (shown, or
//! made new), the key rotations Tuta scheduled, and key verification: the
//! account's identity key (its fingerprint and QR code), contacts' keys
//! (looked up and compared, verified from a QR code's text, changed ones
//! accepted or forgotten), and the reader's warning for mail whose sender
//! TutaCrypt couldn't prove.
//!
//! The password typed in the panel is used for the one request that needs
//! it and cleared. A recovery code shown stays only until it is hidden or
//! the panel is read again; a new authenticator's secret until it is added
//! or cancelled.
use super::*;
use crate::manage::backend::tuta_security::{
    ContactKey, Enrolment, FactorKind, OwnKey, Scanned, Security, Trust, TrustedContact,
    shown_fingerprint, shown_recovery_code,
};
use crate::manage::model::EncryptionAuth;
use safe_email_bridge::ids::IdTuple;
use zeroize::Zeroizing;

/// The most sessions and second factors shown.
const SHOWN: usize = 50;

#[derive(Default)]
pub(super) struct Panel {
    pub security: Option<Result<Security, String>>,
    pub loading: bool,
    pub busy: bool,
    /// The account's identity key: `Ok(None)` where it has none yet.
    pub own_key: Option<Result<Option<OwnKey>, String>>,
    /// Its QR code, made when first shown; shown while `Some`.
    pub own_qr: Option<Option<super::proton_login::QrModules>>,
    pub contacts: Option<Result<Vec<TrustedContact>, String>>,
    /// A contact's key looked up, to be compared.
    pub looked_up: Option<ContactKey>,
    pub keys_busy: bool,
}

pub(super) struct TutaSecurityUi {
    pub panels: HashMap<String, Panel>,
    pub password: LazyInput,
    pub code: LazyInput,
    pub factor_name: LazyInput,
    /// The address whose key is looked up.
    pub contact: LazyInput,
    /// A contact's key QR code, as a QR reader read it.
    pub scanned: LazyInput,
    /// An authenticator app being added: (account, its secret).
    pub enrolling: Option<(String, Enrolment)>,
    /// The recovery code shown: (account, the code as shown).
    pub recovery: Option<(String, Zeroizing<String>)>,
}

impl Default for TutaSecurityUi {
    fn default() -> Self {
        Self {
            panels: HashMap::new(),
            password: LazyInput::new(|| t!("tuta-security-password").to_string(), true),
            code: LazyInput::new(|| t!("tuta-security-code").to_string(), false),
            factor_name: LazyInput::new(|| t!("tuta-security-factor-name").to_string(), false),
            contact: LazyInput::new(|| t!("tuta-keys-address").to_string(), false),
            scanned: LazyInput::new(|| t!("tuta-keys-scanned").to_string(), false),
            enrolling: None,
            recovery: None,
        }
    }
}

impl TutaSecurityUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 5] {
        [
            &self.password,
            &self.code,
            &self.factor_name,
            &self.contact,
            &self.scanned,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum TutaSecurityAction {
    Load(String),
    /// Ends another session (account, session).
    CloseSession(String, IdTuple),
    CloseOthers(String),
    /// Starts adding an authenticator app: its secret is made and shown.
    BeginAuthenticator(String),
    CancelAuthenticator,
    /// Adds it with the code typed.
    AddAuthenticator(String),
    RemoveFactor(String, IdTuple),
    /// Shows the recovery code (made if there's none), or a new one.
    ShowRecovery(String),
    RenewRecovery(String),
    HideRecovery,
    CopyRecovery,
    Rotate(String),
    /// Makes the account's identity key.
    CreateOwnKey(String),
    ToggleOwnQr(String),
    CopyFingerprint(String),
    /// Checks every trusted contact's key with Tuta.
    CheckContacts(String),
    /// Looks up the key of the address typed.
    LookUp(String),
    /// Looks up an address's key in the account's Settings (account,
    /// address), as the reader's warning asks.
    LookUpAddress(String, String),
    /// Looks up a trusted contact's key, from its line (account, address).
    Compare(String, String),
    CloseLookUp(String),
    /// Verifies a contact's key (account, address, the fingerprint shown
    /// and compared).
    Verify(String, String, String),
    /// Takes Tuta's new key for an address (account, address).
    Accept(String, String),
    Forget(String, String),
    /// Checks the QR code text pasted.
    Scan(String),
}

impl MailApp {
    fn load_tuta_security(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_security.panels.entry(a.id.clone()).or_default();
        if panel.loading {
            return;
        }
        panel.loading = true;
        if self
            .tuta_security
            .recovery
            .as_ref()
            .is_some_and(|(acc, _)| *acc == a.id)
        {
            self.tuta_security.recovery = None;
        }
        let key = a.id.clone();
        self.load_tuta_keys(&a.id, cx);
        self.task(
            cx,
            move |b| b.tuta_security(&a),
            move |this, result, cx| {
                let panel = this.tuta_security.panels.entry(key).or_default();
                panel.loading = false;
                panel.security = Some(result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }

    /// Reads the account's identity key and the contacts' keys trusted.
    fn load_tuta_keys(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let key = a.id.clone();
        self.task(
            cx,
            move |b| {
                let text = |e: anyhow::Error| format!("{e:#}");
                Ok((
                    b.tuta_own_key(&a).map_err(text),
                    b.tuta_trusted_contacts(&a).map_err(text),
                ))
            },
            move |this, result, cx| {
                let panel = this.tuta_security.panels.entry(key).or_default();
                match result {
                    Ok((own, contacts)) => {
                        // A key made or changed meanwhile: its code too.
                        if panel.own_key.as_ref() != Some(&own) {
                            panel.own_qr = None;
                        }
                        panel.own_key = Some(own);
                        panel.contacts = Some(contacts);
                    }
                    Err(e) => panel.contacts = Some(Err(format!("{e:#}"))),
                }
                cx.notify();
            },
        );
    }

    /// Runs `job` on the account's keys, then reads them again.
    fn tuta_keys_job<T: Send + 'static>(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_security.panels.entry(a.id.clone()).or_default();
        if panel.keys_busy {
            return;
        }
        panel.keys_busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.tuta_security
                    .panels
                    .entry(key.clone())
                    .or_default()
                    .keys_busy = false;
                match result {
                    Ok(value) => {
                        done(this, value, cx);
                        this.load_tuta_keys(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Looks up `address`'s key at Tuta, to be compared.
    fn tuta_look_up(&mut self, id: &str, address: String, cx: &mut Context<Self>) {
        if crate::sync::tuta::verification::normalized(&address).is_none() {
            self.notice(t!("sync-tuta-not-an-address"), true, cx);
            return;
        }
        let key = id.to_owned();
        self.tuta_keys_job(
            id,
            cx,
            move |b, a| b.tuta_contact_key(&a, &address),
            move |this, found, _| {
                this.tuta_security.panels.entry(key).or_default().looked_up = Some(found);
            },
        );
    }

    /// The password typed, taken (and cleared) for one request.
    fn take_tuta_password(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Zeroizing<String> {
        let password = Zeroizing::new(Self::value(&self.tuta_security.password, cx));
        Self::set(&self.tuta_security.password, "", w, cx);
        password
    }

    /// Runs `job` for the account, then reads its security again.
    fn tuta_security_job<T: Send + 'static>(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_security.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.tuta_security
                    .panels
                    .entry(key.clone())
                    .or_default()
                    .busy = false;
                match result {
                    Ok(value) => {
                        done(this, value, cx);
                        this.load_tuta_security(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    pub(super) fn tuta_security_action(
        &mut self,
        action: TutaSecurityAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use TutaSecurityAction as S;
        match action {
            S::Load(id) => self.load_tuta_security(&id, cx),
            S::CloseSession(id, session) => self.tuta_security_job(
                &id,
                cx,
                move |b, a| b.tuta_close_session(&a, &session),
                |this, (), cx| this.notice(t!("proton-security-signed-out"), false, cx),
            ),
            S::CloseOthers(id) => self.tuta_security_job(
                &id,
                cx,
                |b, a| b.tuta_close_other_sessions(&a),
                |this, _, cx| this.notice(t!("proton-security-others-signed-out"), false, cx),
            ),
            S::BeginAuthenticator(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                Self::set(&self.tuta_security.code, "", w, cx);
                Self::set(&self.tuta_security.factor_name, "", w, cx);
                self.task(
                    cx,
                    move |b| b.tuta_begin_authenticator(&a),
                    move |this, result, cx| {
                        match result {
                            Ok(enrolment) => this.tuta_security.enrolling = Some((id, enrolment)),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        cx.notify();
                    },
                );
            }
            S::CancelAuthenticator => {
                self.tuta_security.enrolling = None;
                super::proton_login::forget_qr_code();
                Self::set(&self.tuta_security.code, "", w, cx);
                cx.notify();
            }
            S::AddAuthenticator(id) => {
                let Some(enrolment) = self
                    .tuta_security
                    .enrolling
                    .as_ref()
                    .filter(|(acc, _)| *acc == id)
                    .map(|(_, e)| e.clone())
                else {
                    return;
                };
                let code = Self::value(&self.tuta_security.code, cx);
                let name = Self::value(&self.tuta_security.factor_name, cx);
                Self::set(&self.tuta_security.code, "", w, cx);
                self.tuta_security_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_add_authenticator(&a, &name, &enrolment, &code),
                    |this, (), cx| {
                        this.tuta_security.enrolling = None;
                        super::proton_login::forget_qr_code();
                        this.notice(t!("tuta-security-authenticator-added"), false, cx);
                    },
                );
            }
            S::RemoveFactor(id, factor) => {
                let password = self.take_tuta_password(w, cx);
                self.tuta_security_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_remove_factor(&a, &factor, &password),
                    |this, (), cx| this.notice(t!("tuta-security-factor-removed"), false, cx),
                );
            }
            S::ShowRecovery(id) => self.tuta_recovery(id, false, w, cx),
            S::RenewRecovery(id) => self.tuta_recovery(id, true, w, cx),
            S::HideRecovery => {
                self.tuta_security.recovery = None;
                cx.notify();
            }
            S::CopyRecovery => {
                if let Some((_, code)) = &self.tuta_security.recovery {
                    let digits: String = code.chars().filter(|c| c.is_ascii_hexdigit()).collect();
                    cx.write_to_clipboard(ClipboardItem::new_string(digits));
                    self.notice(t!("tuta-security-recovery-copied"), false, cx);
                }
            }
            S::Rotate(id) => self.tuta_security_job(
                &id,
                cx,
                |b, a| b.tuta_rotate_keys(&a),
                |this, rotated, cx| {
                    let text = if rotated.waiting {
                        t!("tuta-security-rotation-waiting", rotated = rotated.rotated)
                    } else if rotated.skipped.is_empty() {
                        t!("tuta-security-rotation-done", rotated = rotated.rotated)
                    } else {
                        t!(
                            "tuta-security-rotation-skipped",
                            rotated = rotated.rotated,
                            skipped = rotated.skipped.join("; ")
                        )
                    };
                    this.notice(text, !rotated.skipped.is_empty(), cx);
                },
            ),
            S::CreateOwnKey(id) => self.tuta_keys_job(
                &id,
                cx,
                |b, a| b.tuta_create_own_key(&a),
                |this, _, cx| this.notice(t!("tuta-keys-made"), false, cx),
            ),
            S::ToggleOwnQr(id) => {
                let panel = self.tuta_security.panels.entry(id).or_default();
                panel.own_qr = match (&panel.own_qr, &panel.own_key) {
                    (None, Some(Ok(Some(k)))) => Some(super::proton_login::qr_modules(&k.qr)),
                    _ => None,
                };
                cx.notify();
            }
            S::CopyFingerprint(id) => {
                let own = self
                    .tuta_security
                    .panels
                    .get(&id)
                    .and_then(|p| p.own_key.as_ref());
                if let Some(Ok(Some(k))) = own {
                    cx.write_to_clipboard(ClipboardItem::new_string(k.fingerprint.clone()));
                    self.notice(t!("tuta-keys-copied"), false, cx);
                }
            }
            S::CheckContacts(id) => self.tuta_keys_job(
                &id,
                cx,
                |b, a| b.tuta_check_contacts(&a),
                |this, listed, cx| {
                    let changed = listed.iter().filter(|c| c.changed).count();
                    let text = if changed == 0 {
                        t!("tuta-keys-none-changed").to_owned()
                    } else {
                        t!("tuta-keys-some-changed", count = changed)
                    };
                    this.notice(text, changed > 0, cx);
                },
            ),
            S::LookUp(id) => {
                let address = Self::value(&self.tuta_security.contact, cx);
                self.tuta_look_up(&id, address, cx);
            }
            S::LookUpAddress(id, address) => {
                self.handle(Action::Settings, w, cx);
                self.handle(Action::SettingsPage(Page::Account(id.clone())), w, cx);
                if self
                    .tuta_security
                    .panels
                    .get(&id)
                    .is_none_or(|p| p.security.is_none())
                {
                    self.load_tuta_security(&id, cx);
                }
                self.tuta_look_up(&id, address, cx);
            }
            S::Compare(id, address) => self.tuta_look_up(&id, address, cx),
            S::CloseLookUp(id) => {
                if let Some(p) = self.tuta_security.panels.get_mut(&id) {
                    p.looked_up = None;
                }
                cx.notify();
            }
            S::Verify(id, address, fingerprint) => {
                let key = id.clone();
                self.tuta_keys_job(
                    &id,
                    cx,
                    {
                        let address = address.clone();
                        move |b, a| b.tuta_verify_contact(&a, &address, &fingerprint)
                    },
                    move |this, (), cx| {
                        this.tuta_security.panels.entry(key).or_default().looked_up = None;
                        this.notice(t!("tuta-keys-verified", address = address), false, cx);
                    },
                );
            }
            S::Accept(id, address) => {
                let key = id.clone();
                self.tuta_keys_job(
                    &id,
                    cx,
                    {
                        let address = address.clone();
                        move |b, a| b.tuta_accept_keys(&a, &[address])
                    },
                    move |this, (), cx| {
                        this.tuta_security.panels.entry(key).or_default().looked_up = None;
                        this.notice(t!("tuta-keys-accepted", address = address), false, cx);
                    },
                );
            }
            S::Forget(id, address) => self.tuta_keys_job(
                &id,
                cx,
                move |b, a| b.tuta_forget_contact_key(&a, &address),
                |this, (), cx| this.notice(t!("tuta-keys-forgotten"), false, cx),
            ),
            S::Scan(id) => {
                let text = Self::value(&self.tuta_security.scanned, cx);
                Self::set(&self.tuta_security.scanned, "", w, cx);
                self.tuta_keys_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_scan_key_code(&a, &text),
                    |this, scanned, cx| {
                        let (text, error) = scanned_notice(&scanned);
                        this.notice(text, error, cx);
                    },
                );
            }
        }
    }

    /// Shows the recovery code, or (`renew`) a new one, once the password
    /// typed checks out.
    fn tuta_recovery(&mut self, id: String, renew: bool, w: &mut Window, cx: &mut Context<Self>) {
        let password = self.take_tuta_password(w, cx);
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_security.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        self.task(
            cx,
            move |b| b.tuta_recovery_code(&a, &password, renew),
            move |this, result, cx| {
                this.tuta_security
                    .panels
                    .entry(id.clone())
                    .or_default()
                    .busy = false;
                match result {
                    Ok(code) => {
                        this.tuta_security.recovery =
                            Some((id.clone(), shown_recovery_code(&code)));
                        if renew {
                            this.notice(t!("tuta-security-recovery-renewed"), false, cx);
                        }
                        if let Some(Ok(s)) = this
                            .tuta_security
                            .panels
                            .get_mut(&id)
                            .and_then(|p| p.security.as_mut())
                        {
                            s.recovery_code = true;
                        }
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Settings → the account → Tuta security.
    pub(super) fn tuta_security_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if !a.tuta() {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = |s: TutaSecurityAction| Action::TutaSecurity(s);
        let panel = self.tuta_security.panels.get(&a.id);
        let busy = panel.is_some_and(|p| p.busy || p.loading);
        let reload = self
            .button(
                format!("tuta-security-load-{id}"),
                if panel.is_some_and(|p| p.loading) {
                    t!("settings-looking")
                } else if panel.and_then(|p| p.security.as_ref()).is_some() {
                    t!("proton-extras-refresh")
                } else {
                    t!("proton-extras-show")
                },
                "refresh",
                act(TutaSecurityAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let s = match panel.and_then(|p| p.security.as_ref()) {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("proton-security-title"),
                    t!("tuta-security-caption"),
                    reload,
                ));
            }
            Some(Err(e)) => {
                return Rows::new().row(self.setting_row(t!("proton-security-title"), e, reload));
            }
            Some(Ok(s)) => s,
        };
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let line = |key: String| {
            div()
                .id(SharedString::from(key))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
        };
        let mut rows = Rows::new()
            .row(self.setting_row(
                t!("proton-security-title"),
                t!("tuta-security-caption"),
                reload,
            ))
            .row(self.setting(
                t!("tuta-security-confirm"),
                t!("tuta-security-confirm-caption"),
                div().w(px(220.)).child(field(
                    Input::new(self.tuta_security.password.shown(cx)),
                    c,
                    busy,
                )),
            ));

        // Sessions.
        let mut sessions = div().flex().flex_col().gap_1();
        for (i, session) in s.sessions.iter().take(SHOWN).enumerate() {
            let mut l = line(format!("tuta-session-{i}"))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(session.client.clone()),
                )
                .child(muted(date_full(session.last_access_ms / 1000)));
            if let Some(ip) = &session.ip {
                l = l.child(muted(ip.clone()));
            }
            l = if session.this_one {
                l.child(muted(t!("proton-security-this-session").to_owned()))
            } else {
                l.child(self.button(
                    format!("tuta-close-session-{i}"),
                    t!("proton-security-sign-out"),
                    "",
                    act(TutaSecurityAction::CloseSession(
                        id.clone(),
                        session.id.clone(),
                    )),
                    false,
                    cx,
                ))
            };
            sessions = sessions.child(l);
        }
        if s.sessions.iter().any(|x| !x.this_one) {
            sessions = sessions.child(div().flex().child(self.button(
                format!("tuta-close-others-{id}"),
                t!("proton-security-sign-out-others"),
                "",
                Self::ask(
                    t!("proton-security-sign-out-others"),
                    t!("proton-security-sign-out-others-body").to_owned(),
                    t!("proton-security-sign-out"),
                    act(TutaSecurityAction::CloseOthers(id.clone())),
                ),
                false,
                cx,
            )));
        }
        rows = rows.row(self.setting(
            t!("proton-security-sessions"),
            t!("proton-security-sessions-caption"),
            sessions,
        ));

        // Second factors.
        let mut factors = div().flex().flex_col().gap_2();
        if s.factors.is_empty() {
            factors = factors.child(muted(t!("tuta-security-no-factors").to_owned()));
        }
        for (i, f) in s.factors.iter().take(SHOWN).enumerate() {
            let kind = match f.kind {
                FactorKind::Authenticator => t!("tuta-security-authenticator"),
                FactorKind::SecurityKey => t!("tuta-security-security-key"),
            };
            factors = factors.child(
                line(format!("tuta-factor-{i}"))
                    .child(div().font_weight(FontWeight::MEDIUM).child(f.name.clone()))
                    .child(muted(kind.to_owned()))
                    .child(self.button(
                        format!("tuta-remove-factor-{i}"),
                        t!("proton-extras-remove"),
                        "trash",
                        Self::ask(
                            t!("tuta-security-remove-factor-title"),
                            t!("tuta-security-remove-factor-body", name = f.name.clone()),
                            t!("proton-extras-remove"),
                            act(TutaSecurityAction::RemoveFactor(id.clone(), f.id.clone())),
                        ),
                        false,
                        cx,
                    )),
            );
        }
        let enrolling = self
            .tuta_security
            .enrolling
            .as_ref()
            .filter(|(acc, _)| *acc == id)
            .map(|(_, e)| e);
        match enrolling {
            None => {
                factors = factors.child(div().flex().child(self.button(
                    format!("tuta-add-authenticator-{id}"),
                    t!("tuta-security-add-authenticator"),
                    "plus",
                    act(TutaSecurityAction::BeginAuthenticator(id.clone())),
                    false,
                    cx,
                )));
            }
            Some(e) => {
                factors = factors.child(
                    div()
                        .id(SharedString::from(format!("tuta-enrolling-{id}")))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .pl_4()
                        .border_l_2()
                        .border_color(rgb(c.border))
                        .child(muted(t!("tuta-security-scan").to_owned()))
                        .child(
                            div()
                                .bg(rgb(0xffffff))
                                .p_2()
                                .rounded_md()
                                .w(px(176.))
                                .child(super::proton_login::qr_code(&e.uri, 160.)),
                        )
                        .child(muted(t!("tuta-security-or-type").to_owned()))
                        .child(
                            div()
                                .font_family(
                                    theme::mono_font().unwrap_or_else(|| "monospace".into()),
                                )
                                .text_size(c.ts(13.))
                                .child(e.key.to_string()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(div().w(px(180.)).child(field(
                                    Input::new(self.tuta_security.factor_name.shown(cx)),
                                    c,
                                    busy,
                                )))
                                .child(div().w(px(140.)).child(field(
                                    Input::new(self.tuta_security.code.shown(cx)),
                                    c,
                                    busy,
                                )))
                                .child(self.button(
                                    format!("tuta-confirm-authenticator-{id}"),
                                    t!("tuta-security-add"),
                                    "check",
                                    act(TutaSecurityAction::AddAuthenticator(id.clone())),
                                    true,
                                    cx,
                                ))
                                .child(self.button(
                                    format!("tuta-cancel-authenticator-{id}"),
                                    t!("proton-extras-cancel"),
                                    "",
                                    act(TutaSecurityAction::CancelAuthenticator),
                                    false,
                                    cx,
                                )),
                        ),
                );
            }
        }
        rows = rows.row(self.setting(
            t!("tuta-security-factors"),
            t!("tuta-security-factors-caption"),
            factors,
        ));

        // The recovery code.
        let shown = self
            .tuta_security
            .recovery
            .as_ref()
            .filter(|(acc, _)| *acc == id)
            .map(|(_, code)| code);
        let mut recovery = div().flex().flex_col().gap_2();
        match shown {
            Some(code) => {
                recovery = recovery
                    .child(
                        div()
                            .id(SharedString::from(format!("tuta-recovery-code-{id}")))
                            .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                            .text_size(c.ts(13.))
                            .whitespace_normal()
                            .child(code.to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                format!("tuta-copy-recovery-{id}"),
                                t!("tuta-security-copy"),
                                "copy",
                                act(TutaSecurityAction::CopyRecovery),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                format!("tuta-hide-recovery-{id}"),
                                t!("tuta-security-hide"),
                                "",
                                act(TutaSecurityAction::HideRecovery),
                                false,
                                cx,
                            )),
                    );
            }
            None => {
                let mut buttons = div().flex().flex_wrap().gap_2().child(self.button(
                    format!("tuta-show-recovery-{id}"),
                    if s.recovery_code {
                        t!("tuta-security-show-recovery")
                    } else {
                        t!("tuta-security-make-recovery")
                    },
                    "key",
                    act(TutaSecurityAction::ShowRecovery(id.clone())),
                    false,
                    cx,
                ));
                if s.recovery_code {
                    buttons = buttons.child(self.button(
                        format!("tuta-renew-recovery-{id}"),
                        t!("tuta-security-renew-recovery"),
                        "refresh",
                        Self::ask(
                            t!("tuta-security-renew-recovery-title"),
                            t!("tuta-security-renew-recovery-body").to_owned(),
                            t!("tuta-security-renew-recovery"),
                            act(TutaSecurityAction::RenewRecovery(id.clone())),
                        ),
                        false,
                        cx,
                    ));
                }
                recovery = recovery.child(buttons);
            }
        }
        rows = rows.row(self.setting(
            t!("tuta-security-recovery"),
            if s.recovery_code {
                t!("tuta-security-recovery-caption")
            } else {
                t!("tuta-security-recovery-none")
            },
            recovery,
        ));

        // Key rotation.
        let rows = rows.row(self.setting_row(
            t!("tuta-security-rotation"),
            &if s.pending_rotations == 0 {
                t!("tuta-security-rotation-none").to_owned()
            } else {
                t!(
                    "tuta-security-rotation-pending",
                    count = s.pending_rotations
                )
            },
            self.button(
                format!("tuta-rotate-{id}"),
                t!("tuta-security-rotate"),
                "refresh",
                act(TutaSecurityAction::Rotate(id.clone())),
                false,
                cx,
            ),
        ));
        self.tuta_key_rows(a, panel, rows, cx)
    }

    /// Key verification's rows: the account's identity key, contacts'
    /// keys, and a key code read by a QR reader.
    fn tuta_key_rows(
        &self,
        a: &Account,
        panel: Option<&Panel>,
        mut rows: Rows,
        cx: &Context<Self>,
    ) -> Rows {
        let c = self.colors();
        let id = a.id.clone();
        let act = |s: TutaSecurityAction| Action::TutaSecurity(s);
        let busy = panel.is_some_and(|p| p.keys_busy);
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mono = |key: String, text: String| {
            div()
                .id(SharedString::from(key))
                .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                .text_size(c.ts(13.))
                .whitespace_normal()
                .child(text)
        };

        // The account's own key.
        let mut own = div().flex().flex_col().gap_2();
        match panel.and_then(|p| p.own_key.as_ref()) {
            None => own = own.child(muted(t!("settings-looking").to_owned())),
            Some(Err(e)) => own = own.child(muted(e.clone())),
            Some(Ok(None)) => {
                own = own
                    .child(muted(t!("tuta-keys-no-own-key").to_owned()))
                    .child(div().flex().child(self.button(
                        format!("tuta-make-own-key-{id}"),
                        t!("tuta-keys-make-own-key"),
                        "key",
                        act(TutaSecurityAction::CreateOwnKey(id.clone())),
                        false,
                        cx,
                    )));
            }
            Some(Ok(Some(k))) => {
                let qr = panel.and_then(|p| p.own_qr.clone());
                own = own
                    .child(mono(
                        format!("tuta-own-fingerprint-{id}"),
                        shown_fingerprint(&k.fingerprint),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(self.button(
                                format!("tuta-copy-fingerprint-{id}"),
                                t!("tuta-security-copy"),
                                "copy",
                                act(TutaSecurityAction::CopyFingerprint(id.clone())),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                format!("tuta-own-qr-{id}"),
                                if qr.is_some() {
                                    t!("tuta-keys-hide-qr")
                                } else {
                                    t!("tuta-keys-show-qr")
                                },
                                "",
                                act(TutaSecurityAction::ToggleOwnQr(id.clone())),
                                false,
                                cx,
                            )),
                    );
                if let Some(modules) = qr {
                    own = own
                        .child(muted(t!(
                            "tuta-keys-qr-caption",
                            address = k.address.clone()
                        )))
                        .child(
                            div()
                                .id(SharedString::from(format!("tuta-own-qr-code-{id}")))
                                .debug_selector({
                                    let id = id.clone();
                                    move || format!("tuta-own-qr-code-{id}")
                                })
                                .bg(rgb(0xffffff))
                                .p_2()
                                .rounded_md()
                                .w(px(176.))
                                .child(super::proton_login::qr_canvas(modules, 160.)),
                        );
                }
            }
        }
        rows = rows.row(self.setting(t!("tuta-keys-own"), t!("tuta-keys-own-caption"), own));

        // A contact's key, looked up to be compared.
        let mut contacts = div().flex().flex_col().gap_2().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().w(px(240.)).child(field(
                    Input::new(self.tuta_security.contact.shown(cx)),
                    c,
                    busy,
                )))
                .child(self.button(
                    format!("tuta-look-up-{id}"),
                    t!("tuta-keys-look-up"),
                    "search",
                    act(TutaSecurityAction::LookUp(id.clone())),
                    false,
                    cx,
                )),
        );
        if let Some(k) = panel.and_then(|p| p.looked_up.as_ref()) {
            contacts = contacts.child(self.tuta_looked_up(&id, k, cx));
        }

        // The contacts' keys trusted here.
        match panel.and_then(|p| p.contacts.as_ref()) {
            None => {}
            Some(Err(e)) => contacts = contacts.child(muted(e.clone())),
            Some(Ok(list)) if list.is_empty() => {
                contacts = contacts.child(muted(t!("tuta-keys-no-contacts").to_owned()));
            }
            Some(Ok(list)) => {
                for (i, k) in list.iter().take(SHOWN).enumerate() {
                    contacts = contacts.child(self.tuta_trusted_line(&id, i, k, cx));
                }
                if list.len() > SHOWN {
                    contacts =
                        contacts.child(muted(t!("tuta-keys-more", count = list.len() - SHOWN)));
                }
                contacts = contacts.child(div().flex().child(self.button(
                    format!("tuta-check-contacts-{id}"),
                    t!("tuta-keys-check"),
                    "refresh",
                    act(TutaSecurityAction::CheckContacts(id.clone())),
                    false,
                    cx,
                )));
            }
        }
        rows = rows.row(self.setting(
            t!("tuta-keys-contacts"),
            t!("tuta-keys-contacts-caption"),
            contacts,
        ));

        // A contact's key code, read by a QR reader.
        rows.row(
            self.setting(
                t!("tuta-keys-scan"),
                t!("tuta-keys-scan-caption"),
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().w(px(320.)).child(field(
                        Input::new(self.tuta_security.scanned.shown(cx)),
                        c,
                        busy,
                    )))
                    .child(self.button(
                        format!("tuta-scan-{id}"),
                        t!("tuta-keys-check-code"),
                        "check",
                        act(TutaSecurityAction::Scan(id.clone())),
                        false,
                        cx,
                    )),
            ),
        )
    }

    /// A contact's key looked up: Tuta's and the one trusted here, to be
    /// compared with what the contact's app shows.
    fn tuta_looked_up(&self, id: &str, k: &ContactKey, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let act = |s: TutaSecurityAction| Action::TutaSecurity(s);
        let mono = |text: String| {
            div()
                .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                .text_size(c.ts(13.))
                .whitespace_normal()
                .child(text)
        };
        let label = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let mut shown = div()
            .id(SharedString::from(format!("tuta-looked-up-{id}")))
            .debug_selector(|| "tuta-looked-up".into())
            .flex()
            .flex_col()
            .gap_2()
            .pl_4()
            .border_l_2()
            .border_color(rgb(c.border))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(c.ts(13.))
                    .child(k.address.clone()),
            );
        let mut buttons = div().flex().flex_wrap().gap_2();
        match &k.current {
            None => shown = shown.child(label(t!("tuta-keys-no-key"))),
            Some(current) => {
                shown = shown
                    .child(label(t!("tuta-keys-compare")))
                    .child(mono(shown_fingerprint(current)));
                let verified = matches!(&k.trusted, Some((t, Trust::Verified)) if t == current);
                if verified {
                    shown = shown.child(label(t!("tuta-keys-already-verified")));
                } else {
                    buttons = buttons.child(self.button(
                        "tuta-verify-contact",
                        t!("tuta-keys-verify"),
                        "check",
                        act(TutaSecurityAction::Verify(
                            id.to_owned(),
                            k.address.clone(),
                            current.clone(),
                        )),
                        true,
                        cx,
                    ));
                }
            }
        }
        if k.changed() {
            if let Some((trusted, _)) = &k.trusted {
                shown = shown
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(icon_el("warning", 13., c.danger))
                            .child(t!("tuta-keys-changed-since")),
                    )
                    .child(mono(shown_fingerprint(trusted)));
            }
            buttons = buttons.child(self.button(
                "tuta-accept-looked-up",
                t!("tuta-keys-accept"),
                "",
                Self::ask(
                    t!("tuta-keys-accept-title"),
                    t!("tuta-keys-accept-body", address = k.address.clone()),
                    t!("tuta-keys-accept"),
                    act(TutaSecurityAction::Accept(id.to_owned(), k.address.clone())),
                ),
                false,
                cx,
            ));
        }
        buttons = buttons.child(self.button(
            "tuta-close-looked-up",
            t!("tuta-security-hide"),
            "",
            act(TutaSecurityAction::CloseLookUp(id.to_owned())),
            false,
            cx,
        ));
        shown.child(buttons)
    }

    /// A contact's key trusted here: how, and what can be done with it.
    fn tuta_trusted_line(
        &self,
        id: &str,
        i: usize,
        k: &TrustedContact,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let act = |s: TutaSecurityAction| Action::TutaSecurity(s);
        let (state, color) = match (k.changed, k.trust) {
            (true, _) => (t!("tuta-keys-state-changed"), c.danger),
            (false, Trust::Verified) => (t!("tuta-keys-state-verified"), 0x1e8e3e),
            (false, Trust::FirstUse) => (t!("tuta-keys-state-first-use"), c.muted),
        };
        let mut line = div()
            .id(SharedString::from(format!("tuta-trusted-{i}")))
            .debug_selector(move || format!("tuta-trusted-{i}"))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_size(c.ts(12.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(k.address.clone()),
            )
            .child(div().text_color(rgb(color)).child(state))
            .child(self.button(
                format!("tuta-compare-{i}"),
                t!("tuta-keys-compare-button"),
                "",
                act(TutaSecurityAction::Compare(
                    id.to_owned(),
                    k.address.clone(),
                )),
                false,
                cx,
            ));
        if k.changed {
            line = line.child(self.button(
                format!("tuta-accept-{i}"),
                t!("tuta-keys-accept"),
                "",
                Self::ask(
                    t!("tuta-keys-accept-title"),
                    t!("tuta-keys-accept-body", address = k.address.clone()),
                    t!("tuta-keys-accept"),
                    act(TutaSecurityAction::Accept(id.to_owned(), k.address.clone())),
                ),
                false,
                cx,
            ));
        }
        line.child(self.button(
            format!("tuta-forget-{i}"),
            t!("tuta-keys-forget"),
            "trash",
            Self::ask(
                t!("tuta-keys-forget-title"),
                t!("tuta-keys-forget-body", address = k.address.clone()),
                t!("tuta-keys-forget"),
                act(TutaSecurityAction::Forget(id.to_owned(), k.address.clone())),
            ),
            false,
            cx,
        ))
    }

    /// Above a Tuta message whose sender TutaCrypt couldn't prove: its
    /// encryption names a sender whose key didn't encrypt it, or it came
    /// with older encryption than the account's keys ask for.
    pub(super) fn tuta_auth_banner(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let (text, hue) = match m.encryption_auth()? {
            EncryptionAuth::Verified => return None,
            EncryptionAuth::Failed => (t!("tuta-keys-sender-failed"), Hue::Red),
            EncryptionAuth::Downgraded => (t!("tuta-keys-sender-downgraded"), Hue::Amber),
        };
        let a = self
            .accounts
            .iter()
            .find(|a| a.id == *m.account && a.tuta())?;
        let from = m
            .from
            .rsplit_once('<')
            .map_or(&*m.from, |(_, r)| r.trim_end_matches('>'));
        let check = self.button(
            "tuta-auth-check",
            t!("tuta-keys-check-sender"),
            "key",
            Action::TutaSecurity(TutaSecurityAction::LookUpAddress(
                a.id.clone(),
                from.trim().to_owned(),
            )),
            false,
            cx,
        );
        Some(
            self.banner(
                "tuta-auth-banner",
                "warning",
                BannerStyle::Hued(hue),
                text,
                [check.into_any_element()],
            )
            .into_any_element(),
        )
    }
}

/// What checking a key's QR code says, and whether it's a problem.
pub(super) fn scanned_notice(scanned: &Scanned) -> (String, bool) {
    match scanned {
        Scanned::Verified(address) => (t!("tuta-keys-verified", address = address.clone()), false),
        Scanned::Malformed => (t!("tuta-keys-not-a-key-code").to_owned(), true),
        Scanned::NoKey(address) => (
            t!("sync-tuta-no-identity-key", address = address.clone()),
            true,
        ),
        Scanned::Mismatch(address) => (
            t!("tuta-keys-code-mismatch", address = address.clone()),
            true,
        ),
    }
}

#[cfg(test)]
#[path = "tuta_security_tests.rs"]
mod tests;
