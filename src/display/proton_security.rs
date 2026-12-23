//! A Proton account's security in its Settings (Settings → the account →
//! Proton security): Proton Sentinel, what the sign-in log keeps and its
//! latest entries, the sessions signed in (each signed out, or all others),
//! Key Transparency (Proton's `KT` setting and the self-audit), and each
//! address's keys (made, made primary, marked compromised or obsolete,
//! deleted, imported from a file, their public keys copied), and turning
//! on post-quantum keys.
//!
//! Changes Proton keeps for a recently confirmed password take the
//! password (and authenticator code) typed in the panel's own fields; they
//! are used for that one change and cleared, never kept.
use super::*;
use crate::manage::backend::proton_security::{KeyMark, Reauth, SecurityPanel};

/// The most sign-in log entries and sessions shown.
const SHOWN_LOG: usize = 30;
const SHOWN_SESSIONS: usize = 50;

#[derive(Default)]
pub(super) struct Panel {
    pub panel: Option<Result<SecurityPanel, String>>,
    pub loading: bool,
    pub busy: bool,
}

pub(super) struct SecurityUi {
    pub panels: HashMap<String, Panel>,
    pub password: LazyInput,
    pub code: LazyInput,
    pub passphrase: LazyInput,
}

impl Default for SecurityUi {
    fn default() -> Self {
        Self {
            panels: HashMap::new(),
            password: LazyInput::new(|| t!("proton-security-password").to_string(), true),
            code: LazyInput::new(|| t!("proton-security-code").to_string(), false),
            passphrase: LazyInput::new(|| t!("proton-security-passphrase").to_string(), true),
        }
    }
}

impl SecurityUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 3] {
        [&self.password, &self.code, &self.passphrase]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum SecurityAction {
    Load(String),
    Sentinel(String, bool),
    LogAuth(String, i64),
    ClearLog(String),
    Revoke(String, String),
    RevokeOthers(String),
    Kt(String, bool),
    Audit(String),
    /// A new key for an address (account, address id).
    NewKey(String, String),
    /// (account, address, key)
    Primary(String, String, String),
    Mark(String, String, String, KeyMark),
    DeleteKey(String, String, String),
    /// Copies a key's public key (account, address, key).
    CopyKey(String, String, String),
    /// Imports a private key from a file, for an address (account, address).
    ImportKey(String, String),
    PostQuantum(String),
}

impl MailApp {
    fn load_security(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.security_ui.panels.entry(a.id.clone()).or_default();
        if panel.loading {
            return;
        }
        panel.loading = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| b.proton_security(&a),
            move |this, result, cx| {
                let panel = this.security_ui.panels.entry(key).or_default();
                panel.loading = false;
                panel.panel = Some(result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }

    /// The password and code typed, taken (and cleared) for one change.
    fn take_reauth(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Reauth {
        let password = Self::value(&self.security_ui.password, cx);
        let code = Self::value(&self.security_ui.code, cx);
        Self::set(&self.security_ui.password, "", w, cx);
        Self::set(&self.security_ui.code, "", w, cx);
        Reauth {
            password: zeroize::Zeroizing::new(password),
            code,
        }
    }

    /// Runs `job` for the account, then reads its security again.
    fn security_job(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<()> + Send + 'static,
        done: &'static str,
    ) {
        self.security_job_said(id, cx, move |b, a| {
            job(b, a).map(|()| (done.to_owned(), false))
        });
    }

    /// `security_job` whose notice (and whether it's a warning) comes from
    /// the job.
    fn security_job_said(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<(String, bool)> + Send + 'static,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.security_ui.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.security_ui.panels.entry(key.clone()).or_default().busy = false;
                match result {
                    Ok((done, warn)) => {
                        if !done.is_empty() {
                            this.notice(done, warn, cx);
                        }
                        this.load_security(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    pub(super) fn security_action(
        &mut self,
        action: SecurityAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use SecurityAction as S;
        match action {
            S::Load(id) => self.load_security(&id, cx),
            S::Sentinel(id, on) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job(
                    &id,
                    cx,
                    move |b, a| b.proton_set_sentinel(&a, on, reauth),
                    if on {
                        t!("proton-security-sentinel-on")
                    } else {
                        t!("proton-security-sentinel-off")
                    },
                );
            }
            S::LogAuth(id, level) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job(
                    &id,
                    cx,
                    move |b, a| b.proton_set_log_auth(&a, level, reauth),
                    "",
                );
            }
            S::ClearLog(id) => self.security_job(
                &id,
                cx,
                |b, a| b.proton_clear_sign_in_log(&a),
                t!("proton-security-log-cleared"),
            ),
            S::Revoke(id, uid) => self.security_job(
                &id,
                cx,
                move |b, a| b.proton_revoke_session(&a, &uid),
                t!("proton-security-signed-out"),
            ),
            S::RevokeOthers(id) => self.security_job(
                &id,
                cx,
                |b, a| b.proton_revoke_other_sessions(&a),
                t!("proton-security-others-signed-out"),
            ),
            S::Kt(id, on) => self.security_job(&id, cx, move |b, a| b.proton_set_kt(&a, on), ""),
            S::Audit(id) => self.security_job(
                &id,
                cx,
                |b, a| b.proton_audit(&a).map(|_| ()),
                t!("proton-security-audit-done"),
            ),
            S::NewKey(id, address) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job(
                    &id,
                    cx,
                    move |b, a| b.proton_new_key(&a, &address, reauth),
                    t!("proton-security-key-made"),
                );
            }
            S::Primary(id, address, key) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job(
                    &id,
                    cx,
                    move |b, a| b.proton_primary_key(&a, &address, &key, reauth),
                    t!("proton-security-key-saved"),
                );
            }
            S::Mark(id, address, key, mark) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job(
                    &id,
                    cx,
                    move |b, a| b.proton_mark_key(&a, &address, &key, mark, reauth),
                    t!("proton-security-key-saved"),
                );
            }
            S::DeleteKey(id, address, key) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job(
                    &id,
                    cx,
                    move |b, a| b.proton_delete_key(&a, &address, &key, reauth),
                    t!("proton-security-key-deleted"),
                );
            }
            S::PostQuantum(id) => {
                let reauth = self.take_reauth(w, cx);
                self.security_job_said(&id, cx, move |b, a| {
                    let done = b.proton_enable_post_quantum(&a, reauth)?;
                    let mut said = vec![if done.failed == 0 {
                        t!("proton-security-pq-done").to_owned()
                    } else {
                        t!("proton-security-pq-failed", count = done.failed)
                    }];
                    if done.phrase_outdated {
                        said.push(t!("proton-security-pq-phrase").to_owned());
                    }
                    Ok((said.join(" "), done.failed > 0 || done.phrase_outdated))
                });
            }
            S::CopyKey(id, address, key) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.proton_export_key(&a, &address, &key),
                    |this, result, cx| match result {
                        Ok(armored) => {
                            cx.write_to_clipboard(ClipboardItem::new_string(armored));
                            this.notice(t!("proton-security-key-copied"), false, cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            S::ImportKey(id, address) => {
                let passphrase = Self::value(&self.security_ui.passphrase, cx);
                Self::set(&self.security_ui.passphrase, "", w, cx);
                let reauth = self.take_reauth(w, cx);
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: false,
                    prompt: Some(t!("proton-security-import-key").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await
                        && let Some(path) = paths.into_iter().next()
                    {
                        let _ = this.update(cx, |this, cx| {
                            let passphrase = zeroize::Zeroizing::new(passphrase);
                            this.security_job(
                                &id,
                                cx,
                                move |b, a| {
                                    let armored = read_key_file(&path)?;
                                    b.proton_import_key(&a, &address, &armored, &passphrase, reauth)
                                },
                                t!("proton-security-key-imported"),
                            );
                        });
                    }
                })
                .detach();
            }
        }
    }

    /// Settings → the account → Proton security.
    pub(super) fn proton_security_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if a.provider != Provider::Proton {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = |s: SecurityAction| Action::ProtonSecurity(s);
        let panel = self.security_ui.panels.get(&a.id);
        let busy = panel.is_some_and(|p| p.busy || p.loading);
        let reload = self
            .button(
                format!("proton-security-load-{id}"),
                if panel.is_some_and(|p| p.loading) {
                    t!("settings-looking")
                } else if panel.and_then(|p| p.panel.as_ref()).is_some() {
                    t!("proton-extras-refresh")
                } else {
                    t!("proton-extras-show")
                },
                "refresh",
                act(SecurityAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let loaded = match panel.and_then(|p| p.panel.as_ref()) {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("proton-security-title"),
                    t!("proton-security-caption"),
                    reload,
                ));
            }
            Some(Err(e)) => {
                return Rows::new().row(self.setting_row(t!("proton-security-title"), e, reload));
            }
            Some(Ok(p)) => p,
        };
        let s = &loaded.shown;
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = Rows::new().row(self.setting_row(
            t!("proton-security-title"),
            t!("proton-security-caption"),
            reload,
        ));
        // The password (and code) for changes Proton wants it for.
        rows = rows.row(
            self.setting(
                t!("proton-security-confirm"),
                t!("proton-security-confirm-caption"),
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(div().w(px(200.)).child(field(
                        Input::new(self.security_ui.password.shown(cx)),
                        c,
                        busy,
                    )))
                    .when(s.two_factor, |d| {
                        d.child(div().w(px(140.)).child(field(
                            Input::new(self.security_ui.code.shown(cx)),
                            c,
                            busy,
                        )))
                    }),
            ),
        );
        if let Some(on) = s.sentinel {
            rows = rows.row(self.switch_setting(
                t!("proton-security-sentinel"),
                t!("proton-security-sentinel-caption"),
                format!("proton-sentinel-{id}"),
                on,
                act(SecurityAction::Sentinel(id.clone(), !on)),
                cx,
            ));
        }
        // Key Transparency.
        let (taken, current) = loaded.kt_data;
        let kt_caption = if !current {
            t!("proton-security-kt-old", date = date_full(taken))
        } else {
            match &loaded.audit {
                None => t!("proton-security-kt-caption").to_owned(),
                Some((at, sum)) if sum.failures.is_empty() => t!(
                    "proton-security-kt-audited",
                    when = date_full(*at),
                    verified = sum.verified,
                    pending = sum.pending
                ),
                Some((at, sum)) => t!(
                    "proton-security-kt-failed",
                    when = date_full(*at),
                    failures = sum.failures.join("; ")
                ),
            }
        };
        rows = rows.row(self.switch_setting(
            t!("proton-security-kt"),
            &kt_caption,
            format!("proton-kt-{id}"),
            s.kt && current,
            act(SecurityAction::Kt(id.clone(), !s.kt)),
            cx,
        ));
        if s.kt && current {
            rows = rows.row(self.setting_row(
                t!("proton-security-kt-check"),
                "",
                self.button(
                    format!("proton-kt-audit-{id}"),
                    t!("proton-security-kt-check-now"),
                    "check",
                    act(SecurityAction::Audit(id.clone())),
                    false,
                    cx,
                ),
            ));
        }
        rows = rows.row(self.post_quantum_row(a, &s.post_quantum, cx));
        // Sessions.
        let mut sessions = div().flex().flex_col().gap_1();
        for (i, session) in s.sessions.iter().take(SHOWN_SESSIONS).enumerate() {
            let mut line = div()
                .id(SharedString::from(format!("proton-session-{i}")))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(session.client.clone()),
                )
                .child(muted(date_full(session.created)));
            if session.current {
                line = line.child(muted(t!("proton-security-this-session").to_owned()));
            } else if session.revocable {
                line = line.child(self.button(
                    format!("proton-revoke-{i}"),
                    t!("proton-security-sign-out"),
                    "",
                    act(SecurityAction::Revoke(id.clone(), session.uid.clone())),
                    false,
                    cx,
                ));
            }
            sessions = sessions.child(line);
        }
        if s.sessions.iter().any(|x| !x.current && x.revocable) {
            sessions = sessions.child(div().flex().child(self.button(
                format!("proton-revoke-others-{id}"),
                t!("proton-security-sign-out-others"),
                "",
                Self::ask(
                    t!("proton-security-sign-out-others"),
                    t!("proton-security-sign-out-others-body").to_owned(),
                    t!("proton-security-sign-out"),
                    act(SecurityAction::RevokeOthers(id.clone())),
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
        // The sign-in log.
        let mut log = div().flex().flex_col().gap_1().child(
            self.segmented(
                &format!("proton-log-auth-{id}"),
                [
                    (t!("proton-security-log-off"), 0),
                    (t!("proton-security-log-basic"), 1),
                    (t!("proton-security-log-advanced"), 2),
                ]
                .into_iter()
                .map(|(label, level)| {
                    (
                        label.to_owned(),
                        act(SecurityAction::LogAuth(id.clone(), level)),
                        s.log_auth == level,
                    )
                })
                .collect(),
                cx,
            ),
        );
        if s.log.is_empty() {
            log = log.child(muted(t!("proton-security-log-empty").to_owned()));
        }
        for (i, e) in s.log.iter().take(SHOWN_LOG).enumerate() {
            let place = [
                e.device.as_str(),
                e.ip.as_str(),
                e.location.as_str(),
                e.app.as_str(),
            ]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
            log = log.child(
                div()
                    .id(SharedString::from(format!("proton-log-{i}")))
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(muted(date_full(e.time)))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .when(e.failed, |d| d.text_color(rgb(c.danger)))
                            .child(e.what),
                    )
                    .child(muted(place))
                    .when(!e.protection.is_empty(), |d| {
                        d.child(muted(e.protection.clone()))
                    }),
            );
        }
        if !s.log.is_empty() {
            log = log.child(div().flex().child(self.button(
                format!("proton-log-clear-{id}"),
                t!("proton-security-log-clear"),
                "trash",
                act(SecurityAction::ClearLog(id.clone())),
                false,
                cx,
            )));
        }
        rows = rows.row(self.setting(
            t!("proton-security-log"),
            t!("proton-security-log-caption"),
            log,
        ));
        // Address keys.
        let mut keys = div().flex().flex_col().gap_3();
        for (i, address) in s.keys.iter().enumerate() {
            let mut block = div()
                .id(SharedString::from(format!("proton-keys-{i}")))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(address.email.clone()),
                        )
                        .child(self.button(
                            format!("proton-key-new-{i}"),
                            t!("proton-security-new-key"),
                            "plus",
                            act(SecurityAction::NewKey(id.clone(), address.id.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("proton-key-import-{i}"),
                            t!("proton-security-import-key"),
                            "upload",
                            act(SecurityAction::ImportKey(id.clone(), address.id.clone())),
                            false,
                            cx,
                        )),
                );
            for (j, key) in address.keys.iter().enumerate() {
                let mut marks = vec![format!("v{}", key.version)];
                if key.primary {
                    marks.push(t!("proton-security-primary").to_owned());
                }
                if !key.active {
                    marks.push(t!("proton-security-inactive").to_owned());
                }
                if key.compromised {
                    marks.push(t!("proton-security-compromised").to_owned());
                }
                if key.obsolete {
                    marks.push(t!("proton-security-obsolete").to_owned());
                }
                if !key.encrypts {
                    marks.push(t!("proton-security-no-encryption").to_owned());
                }
                let fp = grouped(&key.fingerprint);
                let keyed = |a: fn(String, String, String) -> SecurityAction| {
                    act(a(id.clone(), address.id.clone(), key.id.clone()))
                };
                let mut line = div()
                    .id(SharedString::from(format!("proton-key-{i}-{j}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(
                        div()
                            .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                            .child(fp),
                    )
                    .child(muted(marks.join(" · ")))
                    .child(self.button(
                        format!("proton-key-copy-{i}-{j}"),
                        t!("proton-security-copy-public-key"),
                        "",
                        keyed(SecurityAction::CopyKey),
                        false,
                        cx,
                    ));
                if key.active && !key.primary {
                    if !key.compromised {
                        line = line.child(self.button(
                            format!("proton-key-primary-{i}-{j}"),
                            t!("proton-security-make-primary"),
                            "",
                            keyed(SecurityAction::Primary),
                            false,
                            cx,
                        ));
                    }
                    line = line
                        .child(self.button(
                            format!("proton-key-compromised-{i}-{j}"),
                            if key.compromised {
                                t!("proton-security-not-compromised")
                            } else {
                                t!("proton-security-mark-compromised")
                            },
                            "",
                            act(SecurityAction::Mark(
                                id.clone(),
                                address.id.clone(),
                                key.id.clone(),
                                KeyMark::Compromised(!key.compromised),
                            )),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("proton-key-obsolete-{i}-{j}"),
                            if key.obsolete {
                                t!("proton-security-not-obsolete")
                            } else {
                                t!("proton-security-mark-obsolete")
                            },
                            "",
                            act(SecurityAction::Mark(
                                id.clone(),
                                address.id.clone(),
                                key.id.clone(),
                                KeyMark::Obsolete(!key.obsolete),
                            )),
                            false,
                            cx,
                        ));
                }
                if !key.primary {
                    line = line.child(
                        self.button(
                            format!("proton-key-delete-{i}-{j}"),
                            t!("proton-extras-remove"),
                            "trash",
                            Self::ask(
                                t!("proton-security-delete-key-title"),
                                t!(
                                    "proton-security-delete-key-body",
                                    fingerprint = grouped(&key.fingerprint)
                                ),
                                t!("proton-extras-remove"),
                                keyed(SecurityAction::DeleteKey),
                            ),
                            false,
                            cx,
                        )
                        .text_color(rgb(c.danger)),
                    );
                }
                block = block.child(line);
            }
            keys = keys.child(block);
        }
        keys = keys.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(muted(t!("proton-security-passphrase-caption").to_owned()))
                .child(div().w(px(200.)).child(field(
                    Input::new(self.security_ui.passphrase.shown(cx)),
                    c,
                    busy,
                ))),
        );
        rows.row(self.setting(
            t!("proton-security-keys"),
            t!("proton-security-keys-caption"),
            keys,
        ))
    }
}

impl MailApp {
    fn post_quantum_row(
        &self,
        a: &Account,
        pq: &crate::sync::proton::security::PostQuantum,
        cx: &Context<Self>,
    ) -> Div {
        let id = a.id.clone();
        if pq.on && pq.missing == 0 {
            return self.setting_row(t!("proton-security-pq"), t!("proton-security-pq-on"), div());
        }
        let mut body = t!("proton-security-pq-confirm-body").to_owned();
        if !pq.forwardings.is_empty() {
            body.push_str("\n\n");
            body.push_str(&t!(
                "proton-security-pq-forwardings",
                addresses = pq.forwardings.join(", ")
            ));
        }
        let (caption, label) = if pq.on {
            (
                t!("proton-security-pq-missing", count = pq.missing),
                t!("proton-security-pq-retry"),
            )
        } else {
            (
                t!("proton-security-pq-caption").to_owned(),
                t!("proton-security-pq-turn-on"),
            )
        };
        self.setting_row(
            t!("proton-security-pq"),
            &caption,
            self.button(
                format!("proton-pq-{id}"),
                label,
                "",
                Self::ask(
                    t!("proton-security-pq-confirm-title"),
                    body,
                    label,
                    Action::ProtonSecurity(SecurityAction::PostQuantum(id.clone())),
                ),
                false,
                cx,
            ),
        )
    }
}

/// A fingerprint in groups of four, as people compare them.
fn grouped(fingerprint: &str) -> String {
    fingerprint
        .chars()
        .collect::<Vec<_>>()
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A private key file's armor, read at most to the size Proton imports.
fn read_key_file(path: &std::path::Path) -> anyhow::Result<String> {
    use std::io::Read as _;
    const MOST: u64 = 256 * 1024;
    let mut text = String::new();
    crate::sys::fs::File::open(path)?
        .take(MOST + 1)
        .read_to_string(&mut text)
        .map_err(|_| anyhow::anyhow!(t!("sync-proton-security-not-a-private-key")))?;
    anyhow::ensure!(
        text.len() as u64 <= MOST,
        t!("sync-proton-security-not-a-private-key")
    );
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn fingerprints_are_grouped_for_reading() {
        assert_eq!(grouped("ABCDEF0123"), "ABCD EF01 23");
        assert_eq!(grouped(""), "");
    }

    #[test]
    fn key_files_are_read_within_bounds() {
        let dir = crate::sys::temp_dir().join(format!("picacho-keyfile-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let small = dir.join("k.asc");
        crate::sys::fs::write(&small, "-----BEGIN PGP PRIVATE KEY BLOCK-----\n").unwrap();
        assert!(read_key_file(&small).is_ok());
        let big = dir.join("big.asc");
        crate::sys::fs::write(&big, vec![b'a'; 256 * 1024 + 1]).unwrap();
        assert!(read_key_file(&big).is_err());
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
