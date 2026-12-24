//! Settings → Developer. Its Config section: the values builds take from
//! `.env` (sign-in registrations, Pinal's servers, Proton's registrations,
//! the Firebase project for Proton's push, the translation services' keys),
//! set in the app (`sync::app_config`). Each field starts with the value in
//! effect; saving keeps what differs from the default, and Use Default
//! forgets it. Values found changed outside Picacho are shown with a
//! warning, unused until accepted.
use super::*;
use crate::sync::app_config::{self, Change, Group, Key, Source};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ConfigAction {
    Save,
    /// Forgets what's set here for this variable.
    UseDefault(&'static str),
    /// Uses the values found changed outside Picacho.
    AcceptOutside,
    /// Discards them (and everything set here): back to the defaults.
    DiscardOutside,
    /// Reads the keychain again for changes made outside Picacho (on
    /// opening the page).
    Recheck,
}

pub(super) struct ConfigUi {
    /// Each value's field, in `app_config::KEYS`' order.
    fields: Vec<(&'static Key, Entity<InputState>)>,
    saving: bool,
    /// The fields are to show what's in effect again (`reshow_config`).
    reshow: bool,
    /// What the last save found: whether it worked, and what it said.
    status: Option<(bool, String)>,
}

/// The value a field starts with: the one in effect (empty when none).
fn shown(key: &Key) -> String {
    app_config::resolve(key.name).0.unwrap_or_default()
}

impl ConfigUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let fields = app_config::KEYS
            .iter()
            .map(|key| {
                let placeholder = key.fallback.unwrap_or(key.example);
                let state = input(placeholder, key.secret, window, cx);
                let value = shown(key);
                state.update(cx, |s, cx| s.set_text(value, window, cx));
                (key, state)
            })
            .collect();
        Self {
            fields,
            saving: false,
            reshow: false,
            status: None,
        }
    }

    /// Enter in any of the fields saves.
    pub(super) fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<MailApp>,
    ) -> Vec<Subscription> {
        self.fields
            .iter()
            .map(|(_, state)| {
                cx.subscribe_in(state, window, |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.config_action(ConfigAction::Save, w, cx);
                    }
                })
            })
            .collect()
    }

    /// The fields, with whether each is masked (a secret), for the phone's
    /// keyboard.
    pub(super) fn fields(&self) -> impl Iterator<Item = (&Entity<InputState>, bool)> {
        self.fields.iter().map(|(key, state)| (state, key.secret))
    }
}

/// A group's title.
fn group_title(group: Group) -> &'static str {
    match group {
        Group::Google => t!("app-config-group-google"),
        Group::Microsoft => t!("app-config-group-microsoft"),
        Group::Fastmail => t!("app-config-group-fastmail"),
        Group::Dropbox => t!("app-config-group-dropbox"),
        Group::Pinal => t!("app-config-group-pinal"),
        Group::PushRelay => t!("app-config-group-push-relay"),
        Group::Proton => t!("app-config-group-proton"),
        Group::ProtonPush => t!("app-config-group-proton-push"),
        Group::ProtonPass => t!("app-config-group-proton-pass"),
        Group::Tuta => t!("app-config-group-tuta"),
        Group::Firebase => t!("app-config-group-firebase"),
        Group::Translation => t!("app-config-group-translation"),
        Group::LocalAi => t!("app-config-group-local-ai"),
    }
}

/// A value's name, as Settings shows it.
fn label(name: &str) -> &'static str {
    match name {
        "PICACHO_GOOGLE_CLIENT_ID" => t!("app-config-google-client-id"),
        "PICACHO_GOOGLE_CLIENT_SECRET" => t!("app-config-google-client-secret"),
        "PICACHO_MICROSOFT_CLIENT_ID" => t!("app-config-microsoft-client-id"),
        "PICACHO_FASTMAIL_CLIENT_ID" => t!("app-config-fastmail-client-id"),
        "PICACHO_DROPBOX_APP_KEY" => t!("app-config-dropbox-app-key"),
        "PICACHO_PINAL_ACCOUNTS" => t!("app-config-pinal-accounts"),
        "PICACHO_PINAL_CLIENT_ID" => t!("app-config-pinal-client-id"),
        "PICACHO_PINAL_MAIL_DOMAINS" => t!("app-config-pinal-mail-domains"),
        "PICACHO_PINAL_IMAP" => t!("app-config-pinal-imap"),
        "PICACHO_PINAL_SMTP" => t!("app-config-pinal-smtp"),
        "PICACHO_PINAL_MAIL_API" => t!("app-config-pinal-mail-api"),
        "PICACHO_PUSH_RELAY" => t!("app-config-push-relay"),
        "PICACHO_RELAY_FCM_API_KEY" => t!("app-config-fcm-api-key"),
        "PICACHO_RELAY_FCM_APP_ID" => t!("app-config-fcm-app-id"),
        "PICACHO_RELAY_FCM_PROJECT_ID" => t!("app-config-fcm-project-id"),
        "PICACHO_RELAY_FCM_SENDER_ID" => t!("app-config-fcm-sender-id"),
        "PICACHO_RELAY_FCM_PACKAGE" => t!("app-config-fcm-package"),
        "PICACHO_RELAY_FCM_CERT_SHA1" => t!("app-config-fcm-cert-sha1"),
        "PICACHO_PROTON_APP_TOKEN" => t!("app-config-proton-app-token"),
        "PICACHO_PROTON_APP_VERSION" => t!("app-config-proton-app-version"),
        "PICACHO_PROTON_APP_PLATFORM_OVERRIDE" => t!("app-config-proton-app-platform"),
        "PICACHO_PROTON_PUSH_APP_TOKEN" => t!("app-config-proton-push-app-token"),
        "PICACHO_PROTON_PUSH_APP_VERSION" => t!("app-config-proton-push-app-version"),
        "PICACHO_PROTON_PUSH_APP_PLATFORM" => t!("app-config-proton-push-app-platform"),
        "PICACHO_PROTON_PASS_APP_TOKEN" => t!("app-config-proton-pass-app-token"),
        "PICACHO_PROTON_PASS_APP_VERSION" => t!("app-config-proton-pass-app-version"),
        "PICACHO_PROTON_PASS_APP_PLATFORM" => t!("app-config-proton-pass-app-platform"),
        "PICACHO_TUTA_CLIENT_VERSION" => t!("app-config-tuta-client-version"),
        "PICACHO_TUTA_CLIENT_NAME" => t!("app-config-tuta-client-name"),
        "PICACHO_TUTA_PLATFORM_OVERRIDE" => t!("app-config-tuta-platform"),
        "PICACHO_TUTA_API" => t!("app-config-tuta-api"),
        "PICACHO_TUTA_MAIL_NAMESPACE" => t!("app-config-tuta-mail-namespace"),
        "PICACHO_TUTA_SYSTEM_SENDER" => t!("app-config-tuta-system-sender"),
        "PICACHO_PROTON_FCM_API_KEY" => t!("app-config-fcm-api-key"),
        "PICACHO_PROTON_FCM_APP_ID" => t!("app-config-fcm-app-id"),
        "PICACHO_PROTON_FCM_PROJECT_ID" => t!("app-config-fcm-project-id"),
        "PICACHO_PROTON_FCM_SENDER_ID" => t!("app-config-fcm-sender-id"),
        "PICACHO_PROTON_FCM_PACKAGE" => t!("app-config-fcm-package"),
        "PICACHO_PROTON_FCM_CERT_SHA1" => t!("app-config-fcm-cert-sha1"),
        "PICACHO_PROTON_FCM_VAPID_KEY" => t!("app-config-fcm-vapid-key"),
        "PICACHO_DEEPL_API_KEY" => t!("app-config-deepl-api-key"),
        "PICACHO_LIBRETRANSLATE_API_KEY" => t!("app-config-libretranslate-api-key"),
        "PICACHO_LIBRETRANSLATE_URL" => t!("app-config-libretranslate-url"),
        "PICACHO_MODELS_URL" => t!("app-config-models-url"),
        "PICACHO_LOCAL_MODELS" => t!("app-config-local-models"),
        "PICACHO_LOCAL_FONTS" => t!("app-config-local-fonts"),
        _ => "",
    }
}

/// Where a value comes from, under its name.
fn source(key: &Key) -> String {
    let variable = key.name;
    match app_config::resolve(key.name) {
        (Some(_), Source::Settings) => t!("app-config-source-settings", variable = variable),
        (None, Source::Settings) => t!("app-config-source-off", variable = variable),
        (Some(_), Source::Default) => t!("app-config-source-default", variable = variable),
        (None, Source::Default) => match key.fallback {
            Some(fallback) => t!(
                "app-config-source-fallback",
                variable = variable,
                fallback = fallback
            ),
            None => t!("app-config-source-default-none", variable = variable),
        },
    }
}

/// What a field's text changes, if anything: back to the default when it
/// reads as the default does, else this text (empty turns it off).
fn change_for(key: &Key, typed: &str) -> Option<Change> {
    let typed = typed.trim();
    let default = app_config::default_value(key).unwrap_or_default();
    let set = app_config::overridden(key.name);
    if typed == default {
        set.is_some().then_some(Change::Default)
    } else if set.as_deref().map(str::trim) == Some(typed) {
        None
    } else {
        Some(Change::Set(typed.to_owned()))
    }
}

impl MailApp {
    /// Fields show what's in effect again.
    fn show_config(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        for (key, state) in &self.configuration.fields {
            Self::set(state, shown(key), w, cx);
        }
    }

    /// Warns, once the window is up, that the config was changed outside
    /// Picacho (when it was).
    pub(super) fn warn_outside_config(&mut self, cx: &mut Context<Self>) {
        if app_config::outside_change().is_some() {
            self.notice(t!("app-config-outside-notice"), true, cx);
        }
    }

    pub(super) fn config_action(
        &mut self,
        action: ConfigAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.configuration.saving {
            return;
        }
        let changes: Vec<(String, Change)> = match action {
            ConfigAction::Save => self
                .configuration
                .fields
                .iter()
                .filter_map(|(key, state)| {
                    change_for(key, &Self::value(state, cx)).map(|c| (key.name.to_owned(), c))
                })
                .collect(),
            ConfigAction::UseDefault(name) => vec![(name.to_owned(), Change::Default)],
            ConfigAction::Recheck => {
                self.task(
                    cx,
                    |b| {
                        app_config::recheck(&b.store);
                        Ok(())
                    },
                    |this, _, cx| {
                        this.configuration.reshow = true;
                        cx.notify();
                    },
                );
                return;
            }
            ConfigAction::AcceptOutside | ConfigAction::DiscardOutside => {
                let accept = action == ConfigAction::AcceptOutside;
                self.configuration.saving = true;
                self.configuration.status = None;
                self.task(
                    cx,
                    move |b| {
                        if accept {
                            app_config::accept_outside(&b.store)
                        } else {
                            app_config::discard_outside(&b.store)
                        }
                    },
                    |this, result, cx| this.config_saved(result, cx),
                );
                cx.notify();
                return;
            }
        };
        if changes.is_empty() {
            self.configuration.status = Some((true, t!("app-config-unchanged").into()));
            cx.notify();
            return;
        }
        for (name, change) in &changes {
            if let Change::Set(value) = change
                && let Err(e) = app_config::check(name, value)
            {
                self.configuration.status = Some((false, format!("{e:#}")));
                cx.notify();
                return;
            }
        }
        // Fields going back to the default show it at once.
        for (name, change) in &changes {
            if *change == Change::Default
                && let Some((key, state)) = self
                    .configuration
                    .fields
                    .iter()
                    .find(|(k, _)| k.name == name)
            {
                Self::set(
                    state,
                    app_config::default_value(key).unwrap_or_default(),
                    w,
                    cx,
                );
            }
        }
        self.configuration.saving = true;
        self.configuration.status = None;
        self.task(
            cx,
            move |b| app_config::save(&b.store, changes),
            |this, result, cx| this.config_saved(result, cx),
        );
        cx.notify();
    }

    fn config_saved(&mut self, result: anyhow::Result<()>, cx: &mut Context<Self>) {
        self.configuration.saving = false;
        match result {
            Ok(()) => {
                self.configuration.status = Some((true, t!("app-config-saved").into()));
                self.notice(t!("app-config-saved"), false, cx);
                // Proton without Bridge may have come or gone.
                self.proton_direct = crate::sync::proton::available();
                self.configuration.reshow = true;
            }
            Err(e) => self.configuration.status = Some((false, format!("{e:#}"))),
        }
    }

    /// Shows what's in effect in the fields after the values changed under
    /// them (a recheck, accepting or discarding), on the next frame.
    pub(super) fn reshow_config(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.configuration.reshow) {
            self.show_config(w, cx);
        }
    }

    /// The warning that the config was changed outside Picacho, with what
    /// was found, and the choice to use or discard it.
    fn outside_warning(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let found = app_config::outside_change()?;
        let c = self.colors();
        let listed: Vec<String> = if found.is_empty() {
            vec![t!("app-config-outside-removed").to_owned()]
        } else {
            found
                .iter()
                .map(|(name, value)| {
                    let secret = app_config::key(name).is_some_and(|k| k.secret);
                    let shown = if value.is_empty() {
                        t!("app-config-outside-empty").to_owned()
                    } else if secret {
                        "••••••••".to_owned()
                    } else {
                        value.clone()
                    };
                    format!("{name} = {shown}")
                })
                .collect()
        };
        Some(
            div()
                .id("app-config-outside")
                .debug_selector(|| "app-config-outside".into())
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.danger))
                .text_size(c.ts(12.))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .child(div().pt(px(1.)).child(icon_el("warning", 14., c.danger)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_weight(FontWeight::MEDIUM)
                                .child(t!("app-config-outside-warning")),
                        ),
                )
                .child(
                    div()
                        .text_color(rgb(c.muted))
                        .flex()
                        .flex_col()
                        .children(listed.into_iter().map(|line| div().child(line))),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.button(
                            "app-config-outside-discard",
                            t!("app-config-outside-discard"),
                            "",
                            Action::Configuration(ConfigAction::DiscardOutside),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "app-config-outside-accept",
                            t!("app-config-outside-accept"),
                            "",
                            Action::Configuration(ConfigAction::AcceptOutside),
                            false,
                            cx,
                        )),
                ),
        )
    }

    pub(super) fn developer_page(&self, cx: &Context<Self>) -> AnyElement {
        let shown = self.developer_tab();
        // The other subtabs, for Settings' search.
        if super::settings_search::gathering() {
            use super::diagnostics::DevTab;
            for tab in [DevTab::General, DevTab::Config, DevTab::Logs, DevTab::Sync] {
                if tab != shown {
                    super::settings_search::noting_tab(tab, || {
                        drop(self.developer_tab_page(tab, cx))
                    });
                }
            }
        }
        self.developer_tab_page(shown, cx)
    }

    /// One of Developer's subtabs.
    fn developer_tab_page(
        &self,
        tab: super::diagnostics::DevTab,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let ui = &self.configuration;
        let caption = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        if tab == super::diagnostics::DevTab::Sync {
            return self
                .settings_column()
                .child(self.developer_tabs(cx))
                .children(self.sync_diagnostics_tab(cx))
                .into_any_element();
        }
        if tab == super::diagnostics::DevTab::Logs {
            return self
                .settings_column()
                .child(self.developer_tabs(cx))
                .child(self.logs_group(cx))
                .into_any_element();
        }
        if tab == super::diagnostics::DevTab::General {
            return self
                .settings_column()
                .child(self.developer_tabs(cx))
                .children(self.developer_tools(cx))
                .into_any_element();
        }
        let mut column = self
            .settings_column()
            .child(self.developer_tabs(cx))
            .children(self.outside_warning(cx))
            .child(
                self.settings_group(
                    "",
                    Rows::new()
                        .row(caption(t!("app-config-explained")))
                        .row(caption(t!("app-config-applies")))
                        .row(caption(t!("app-config-secrets"))),
                ),
            );
        for group in Group::ALL {
            let mut rows = Rows::new();
            for (key, state) in ui.fields.iter().filter(|(k, _)| k.group == group) {
                let id = SharedString::from(format!("app-config-{}", key.name));
                let set = app_config::overridden(key.name).is_some();
                let selector = id.to_string();
                let control = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id(id.clone())
                            .debug_selector(move || selector)
                            .w(px(460.))
                            .max_w_full()
                            .child(field(Input::new(state), c, ui.saving)),
                    )
                    .when(set, |d| {
                        d.child(self.button(
                            SharedString::from(format!("app-config-default-{}", key.name)),
                            t!("app-config-use-default"),
                            "",
                            Action::Configuration(ConfigAction::UseDefault(key.name)),
                            false,
                            cx,
                        ))
                    });
                rows = rows.row(self.setting(label(key.name), &source(key), control));
            }
            column = column.child(self.settings_group(group_title(group), rows));
        }
        let status = if ui.saving {
            Some((c.muted, t!("app-config-saving").to_owned()))
        } else {
            ui.status
                .as_ref()
                .map(|(ok, said)| (if *ok { c.accent } else { c.danger }, said.clone()))
        };
        column
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("app-config-status")
                            .debug_selector(|| "app-config-status".into())
                            .flex_1()
                            .min_w(px(160.))
                            .text_size(c.ts(12.))
                            .children(
                                status
                                    .map(|(color, said)| div().text_color(rgb(color)).child(said)),
                            ),
                    )
                    .child(
                        self.button(
                            "app-config-save",
                            t!("app-config-save"),
                            "save",
                            Action::Configuration(ConfigAction::Save),
                            true,
                            cx,
                        )
                        .when(ui.saving, |d| d.opacity(0.6)),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// The page shows every value's field; a bad server is refused before
    /// anything is saved; a value typed is saved to the store, and Use
    /// Default forgets it.
    #[gpui::test]
    fn the_configuration_page_saves_and_forgets_values(cx: &mut gpui::TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Developer), cx);
        frame(cx);
        // Diagnostics and the phone preview are on General, Config on its
        // own subtab.
        cx.run_until_parked();
        frame(cx);
        assert!(cx.debug_bounds("developer-copy-diagnostics").is_some());
        assert!(cx.debug_bounds("developer-open-data").is_some());
        assert!(cx.debug_bounds("developer-preview-top").is_some());
        assert!(cx.debug_bounds("app-config-save").is_none());
        act(
            &view,
            Action::Developer(super::super::diagnostics::DevAction::Tab(
                super::super::diagnostics::DevTab::Config,
            )),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("developer-copy-diagnostics").is_none());
        for key in app_config::KEYS {
            let id = format!("app-config-{}", key.name);
            assert!(
                cx.debug_bounds(Box::leak(id.into_boxed_str())).is_some(),
                "{}",
                key.name
            );
        }
        assert!(cx.debug_bounds("app-config-save").is_some());
        // The logs only on their own subtab.
        assert!(cx.debug_bounds("developer-log-picacho").is_none());
        act(
            &view,
            Action::Developer(super::super::diagnostics::DevAction::Tab(
                super::super::diagnostics::DevTab::Logs,
            )),
            cx,
        );
        cx.run_until_parked();
        frame(cx);
        assert!(cx.debug_bounds("developer-log-picacho").is_some());
        assert!(cx.debug_bounds("app-config-save").is_none());
        // Sync Diagnostics is a subtab here, not a page of its own, and off
        // until turned on: only its switch, nothing recorded to show.
        assert!(cx.debug_bounds("settings-diagnostics").is_none());
        act(
            &view,
            Action::Developer(super::super::diagnostics::DevAction::Tab(
                super::super::diagnostics::DevTab::Sync,
            )),
            cx,
        );
        cx.run_until_parked();
        frame(cx);
        assert!(cx.debug_bounds("diagnostics-record").is_some());
        assert!(cx.debug_bounds("diagnostics-refresh").is_none());
        assert!(cx.debug_bounds("diagnostics-export").is_none());
        act(
            &view,
            Action::Diagnostics(super::super::account_diagnostics::DiagAction::SetEnabled(
                true,
            )),
            cx,
        );
        cx.run_until_parked();
        frame(cx);
        assert!(cx.debug_bounds("diagnostics-export").is_some());
        view.update(cx, |this, _| {
            assert!(crate::manage::diagnostics::enabled(&this.backend.store));
        });
        act(
            &view,
            Action::Diagnostics(super::super::account_diagnostics::DiagAction::SetEnabled(
                false,
            )),
            cx,
        );
        cx.run_until_parked();
        frame(cx);
        assert!(cx.debug_bounds("diagnostics-export").is_none());
        view.update(cx, |this, _| {
            assert!(!crate::manage::diagnostics::enabled(&this.backend.store));
        });
        // Developer is the last of the options.
        let developer = cx.debug_bounds("settings-developer").unwrap();
        let shortcuts = cx.debug_bounds("settings-shortcuts").unwrap();
        assert!(developer.origin.y > shortcuts.origin.y);
        act(
            &view,
            Action::Developer(super::super::diagnostics::DevAction::Tab(
                super::super::diagnostics::DevTab::Config,
            )),
            cx,
        );
        frame(cx);
        let type_into = |name: &str, text: &'static str, cx: &mut gpui::VisualTestContext| {
            view.update_in(cx, |this, w, cx| {
                let (_, state) = this
                    .configuration
                    .fields
                    .iter()
                    .find(|(k, _)| k.name == name)
                    .unwrap();
                state.update(cx, |i, cx| i.set_text(text, w, cx));
            });
        };
        type_into("PICACHO_PINAL_IMAP", "no port", cx);
        act(&view, Action::Configuration(ConfigAction::Save), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let (ok, _) = this.configuration.status.clone().expect("a status");
            assert!(!ok);
        });
        assert_eq!(store.preference(app_config::PREFERENCE), None);
        // A value no other test reads, as tests alongside see what's saved:
        // a VAPID key does nothing without the rest of a Firebase project.
        view.update_in(cx, |this, w, cx| {
            for (key, state) in &this.configuration.fields {
                let text = if key.name == "PICACHO_PROTON_FCM_VAPID_KEY" {
                    "test-vapid".to_owned()
                } else {
                    shown(key)
                };
                state.update(cx, |i, cx| i.set_text(text, w, cx));
            }
        });
        act(&view, Action::Configuration(ConfigAction::Save), cx);
        cx.run_until_parked();
        let record = store.preference(app_config::PREFERENCE).expect("saved");
        // The store names the keychain entry; the values are only there.
        assert!(!record.contains("test-vapid"), "{record}");
        let saved = app_config::saved(&store);
        assert_eq!(
            saved
                .get("PICACHO_PROTON_FCM_VAPID_KEY")
                .map(String::as_str),
            Some("test-vapid")
        );
        assert!(!saved.contains_key("PICACHO_PINAL_IMAP"), "{saved:?}");
        act(
            &view,
            Action::Configuration(ConfigAction::UseDefault("PICACHO_PROTON_FCM_VAPID_KEY")),
            cx,
        );
        cx.run_until_parked();
        assert_eq!(store.preference(app_config::PREFERENCE), None);
    }
}
