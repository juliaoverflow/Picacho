//! Settings → Network: the proxy Picacho's connections go through
//! (`sync::proxy`): the system's, none, one given by hand (HTTP or SOCKS5),
//! Tor, or a proxy auto-configuration (PAC) file; and whether mail servers
//! go through it too. Below, the certificates trusted beyond the system's
//! (`certificates`).
use super::*;
use crate::sync::proxy::{self, Kind, Mode, PasswordChange, Settings as ProxySettings};
use zeroize::Zeroizing;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum NetworkAction {
    Mode(Mode),
    Kind(Kind),
    /// SOCKS5: the proxy looks names up.
    RemoteDns(bool),
    /// Mail servers go through the proxy too.
    Mail(bool),
    /// Forgets the saved password when next saved (or takes that back).
    ForgetPassword(bool),
    Save,
    Test,
}

pub(super) struct NetworkUi {
    host: Entity<InputState>,
    port: Entity<InputState>,
    user: Entity<InputState>,
    password: Entity<InputState>,
    bypass: Entity<InputState>,
    tor_host: Entity<InputState>,
    tor_port: Entity<InputState>,
    pac_url: Entity<InputState>,
    /// The choices made without typing (mode, kind, switches), not yet saved.
    draft: ProxySettings,
    /// What's saved and in effect.
    saved: ProxySettings,
    /// The saved password goes when these settings are saved.
    forget_password: bool,
    saving: bool,
    testing: bool,
    /// What the last save or test found: whether it worked, and what it said.
    status: Option<(bool, String)>,
    /// The system's proxies for web requests and for mail, as last read.
    system: (Option<String>, Option<String>),
}

impl NetworkUi {
    pub(super) fn new(store: &Store, window: &mut Window, cx: &mut App) -> Self {
        let saved = proxy::saved(store);
        let field =
            |placeholder: &str, value: String, masked: bool, window: &mut Window, cx: &mut App| {
                let state = input(placeholder, masked, window, cx);
                state.update(cx, |s, cx| s.set_text(value, window, cx));
                state
            };
        let port = |p: u16| if p == 0 { String::new() } else { p.to_string() };
        Self {
            host: field(
                t!("network-host-placeholder"),
                saved.host.clone(),
                false,
                window,
                cx,
            ),
            port: field(
                &proxy::DEFAULT_HTTP_PORT.to_string(),
                port(saved.port),
                false,
                window,
                cx,
            ),
            user: field(
                t!("network-optional"),
                saved.username.clone(),
                false,
                window,
                cx,
            ),
            password: field(t!("network-optional"), String::new(), true, window, cx),
            bypass: field(
                t!("network-bypass-placeholder"),
                saved.bypass.clone(),
                false,
                window,
                cx,
            ),
            tor_host: field(
                proxy::DEFAULT_TOR_HOST,
                saved.tor_host.clone(),
                false,
                window,
                cx,
            ),
            tor_port: field(
                &proxy::DEFAULT_TOR_PORT.to_string(),
                port(saved.tor_port),
                false,
                window,
                cx,
            ),
            pac_url: field(
                "http://wpad.example.com/wpad.dat",
                saved.pac_url.clone(),
                false,
                window,
                cx,
            ),
            draft: saved.clone(),
            saved,
            forget_password: false,
            saving: false,
            testing: false,
            status: None,
            system: proxy::system_proxies(),
        }
    }

    /// Enter in any of the fields saves.
    pub(super) fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<MailApp>,
    ) -> Vec<Subscription> {
        self.fields()
            .into_iter()
            .map(|(state, _)| {
                cx.subscribe_in(state, window, |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.network_action(NetworkAction::Save, w, cx);
                    }
                })
            })
            .collect()
    }

    /// The fields, with whether each is a server's name (`Some(false)`), a
    /// port (`Some(true)`), or text (`None`), for the phone's keyboard.
    pub(super) fn fields(&self) -> [(&Entity<InputState>, Option<bool>); 8] {
        [
            (&self.host, Some(false)),
            (&self.port, Some(true)),
            (&self.user, None),
            (&self.password, None),
            (&self.bypass, None),
            (&self.tor_host, Some(false)),
            (&self.tor_port, Some(true)),
            (&self.pac_url, Some(false)),
        ]
    }

    /// The password field, which is masked.
    pub(super) fn password_field(&self) -> &Entity<InputState> {
        &self.password
    }
}

/// A port as typed: empty is `default`; anything but 1–65535 is 0, which
/// the settings' check refuses.
fn typed_port(text: &str, default: u16) -> u16 {
    let text = text.trim();
    if text.is_empty() {
        return default;
    }
    text.parse::<u16>().unwrap_or(0)
}

impl MailApp {
    /// The settings as the page shows them, and what happens to the password.
    fn typed_network(&self, cx: &App) -> (ProxySettings, PasswordChange) {
        let ui = &self.network;
        let default_port = match ui.draft.kind {
            Kind::Http => proxy::DEFAULT_HTTP_PORT,
            Kind::Socks5 => proxy::DEFAULT_SOCKS_PORT,
        };
        let settings = ProxySettings {
            host: Self::value(&ui.host, cx),
            port: typed_port(&Self::value(&ui.port, cx), default_port),
            username: Self::value(&ui.user, cx),
            bypass: Self::value(&ui.bypass, cx),
            tor_host: {
                let typed = Self::value(&ui.tor_host, cx);
                if typed.trim().is_empty() {
                    proxy::DEFAULT_TOR_HOST.to_owned()
                } else {
                    typed
                }
            },
            tor_port: typed_port(&Self::value(&ui.tor_port, cx), proxy::DEFAULT_TOR_PORT),
            pac_url: Self::value(&ui.pac_url, cx),
            has_password: ui.saved.has_password,
            ..ui.draft.clone()
        };
        let typed = Zeroizing::new(Self::value(&ui.password, cx));
        let change = if !typed.is_empty() {
            PasswordChange::Set(typed)
        } else if ui.forget_password {
            PasswordChange::Clear
        } else {
            PasswordChange::Keep
        };
        (settings, change)
    }

    /// The server Settings' test connects to: the first account's incoming
    /// server, or its outgoing one.
    fn network_test_target(&self) -> Option<proxy::TestTarget> {
        self.accounts.iter().find_map(|a| {
            let (host, port) = if !a.incoming_host.trim().is_empty() && a.incoming_port != 0 {
                (&a.incoming_host, a.incoming_port)
            } else if !a.smtp_host.trim().is_empty() && a.smtp_port != 0 {
                (&a.smtp_host, a.smtp_port)
            } else {
                return None;
            };
            Some(proxy::TestTarget {
                service: proxy::Service::for_port(port),
                host: host.trim().to_owned(),
                port,
            })
        })
    }

    pub(super) fn network_action(
        &mut self,
        action: NetworkAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            NetworkAction::Mode(mode) => {
                self.network.draft.mode = mode;
                self.network.status = None;
                if mode == Mode::System {
                    // The system's settings may have changed since.
                    self.network.system = proxy::system_proxies();
                }
            }
            NetworkAction::Kind(kind) => {
                self.network.draft.kind = kind;
                self.network.status = None;
            }
            NetworkAction::RemoteDns(on) => self.network.draft.remote_dns = on,
            NetworkAction::Mail(on) => self.network.draft.mail = on,
            NetworkAction::ForgetPassword(on) => self.network.forget_password = on,
            NetworkAction::Save => {
                if self.network.saving {
                    return;
                }
                let (settings, change) = self.typed_network(cx);
                let typed = match &change {
                    PasswordChange::Set(p) => Some(p.as_str()),
                    _ => None,
                };
                if let Err(problem) = settings.clone().normalized().check(typed) {
                    self.network.status = Some((false, problem.message()));
                    cx.notify();
                    return;
                }
                // Not kept on screen; the keychain has it once saved.
                Self::set(&self.network.password, "", w, cx);
                self.network.saving = true;
                self.network.status = None;
                self.task(
                    cx,
                    move |b| {
                        proxy::save(&b.store, settings, change)?;
                        Ok(proxy::saved(&b.store))
                    },
                    |this, result, cx| {
                        this.network.saving = false;
                        match result {
                            Ok(saved) => {
                                this.network.draft = saved.clone();
                                this.network.saved = saved;
                                this.network.forget_password = false;
                                this.network.status = Some((true, t!("network-saved").into()));
                                this.notice(t!("network-saved"), false, cx);
                            }
                            Err(e) => this.network.status = Some((false, format!("{e:#}"))),
                        }
                    },
                );
            }
            NetworkAction::Test => {
                if self.network.testing {
                    return;
                }
                let (settings, change) = self.typed_network(cx);
                let target = self.network_test_target();
                self.network.testing = true;
                self.network.status = None;
                self.task(
                    cx,
                    move |_| proxy::test(settings, change, target),
                    |this, result, _| {
                        this.network.testing = false;
                        this.network.status = Some(match result {
                            Ok(said) => (true, said),
                            Err(e) => (false, format!("{e:#}")),
                        });
                    },
                );
            }
        }
        cx.notify();
    }

    pub(super) fn network_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let ui = &self.network;
        let draft = &ui.draft;
        let act = |a: NetworkAction| Action::Network(a);
        let busy = ui.saving || ui.testing;
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let text_field = |id: &'static str, state: &Entity<InputState>, width: f32| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w(px(width))
                .max_w_full()
                .child(field(Input::new(state), c, busy))
        };
        let modes = self
            .segmented(
                "network-mode",
                [
                    (t!("network-mode-system"), Mode::System),
                    (t!("network-mode-direct"), Mode::Direct),
                    (t!("network-mode-manual"), Mode::Manual),
                    (t!("network-mode-tor"), Mode::Tor),
                    (t!("network-mode-pac"), Mode::Pac),
                ]
                .into_iter()
                .map(|(label, mode)| {
                    (
                        label.to_owned(),
                        act(NetworkAction::Mode(mode)),
                        draft.mode == mode,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(560.));
        let mail_switch = || {
            self.toggle_row(
                t!("network-mail-too"),
                t!("network-mail-too-caption"),
                self.switch(
                    "network-mail".into(),
                    draft.mail,
                    act(NetworkAction::Mail(!draft.mail)),
                    cx,
                )
                .debug_selector(|| "network-mail".into()),
            )
        };
        let credentials = |rows: Rows| {
            let kept = ui.saved.has_password && !ui.forget_password;
            rows.row(self.setting_row(
                t!("network-user"),
                "",
                text_field("network-user", &ui.user, 300.),
            ))
            .row(
                self.setting_row(
                    t!("network-password"),
                    if kept {
                        t!("network-password-kept")
                    } else if ui.forget_password {
                        t!("network-password-forgotten")
                    } else {
                        ""
                    },
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(text_field("network-password", &ui.password, 300.))
                        .when(ui.saved.has_password, |d| {
                            d.child(self.button(
                                "network-forget-password",
                                if ui.forget_password {
                                    t!("network-keep-password")
                                } else {
                                    t!("network-forget-password")
                                },
                                "",
                                act(NetworkAction::ForgetPassword(!ui.forget_password)),
                                false,
                                cx,
                            ))
                        }),
                ),
            )
        };
        let bypass = |rows: Rows| {
            rows.row(self.setting(
                t!("network-bypass"),
                t!("network-bypass-caption"),
                text_field("network-bypass", &ui.bypass, 460.),
            ))
        };
        let mut rows = Rows::new()
            .row(caption(t!("network-explained").into()))
            .row(self.setting(t!("network-proxy"), "", modes));
        match draft.mode {
            Mode::System => {
                let (web, mail) = &ui.system;
                rows = rows
                    .row(caption(match web {
                        Some(proxy) => t!("network-system-web", proxy = proxy.as_str()),
                        None => t!("network-system-web-none").into(),
                    }))
                    .row(caption(match mail {
                        Some(proxy) => t!("network-system-mail", proxy = proxy.as_str()),
                        None => t!("network-system-mail-none").into(),
                    }))
                    .row(mail_switch());
            }
            Mode::Direct => {
                rows = rows.row(caption(t!("network-direct-explained").into()));
            }
            Mode::Manual => {
                let kinds = self
                    .segmented(
                        "network-kind",
                        [("HTTP", Kind::Http), ("SOCKS5", Kind::Socks5)]
                            .into_iter()
                            .map(|(label, kind)| {
                                (
                                    label.to_owned(),
                                    act(NetworkAction::Kind(kind)),
                                    draft.kind == kind,
                                )
                            })
                            .collect(),
                        cx,
                    )
                    .max_w(px(260.));
                rows = rows
                    .row(self.setting_row(t!("network-kind"), "", kinds))
                    .row(self.setting_row(
                        t!("network-host"),
                        "",
                        text_field("network-host", &ui.host, 300.),
                    ))
                    .row(self.setting_row(
                        t!("network-port"),
                        "",
                        text_field("network-port", &ui.port, 120.),
                    ));
                rows = credentials(rows);
                if draft.kind == Kind::Socks5 {
                    rows = rows.row(
                        self.toggle_row(
                            t!("network-remote-dns"),
                            t!("network-remote-dns-caption"),
                            self.switch(
                                "network-remote-dns".into(),
                                draft.remote_dns,
                                act(NetworkAction::RemoteDns(!draft.remote_dns)),
                                cx,
                            )
                            .debug_selector(|| "network-remote-dns".into()),
                        ),
                    );
                }
                rows = bypass(rows).row(mail_switch());
            }
            Mode::Tor => {
                rows = rows
                    .row(caption(t!("network-tor-explained").into()))
                    .row(self.setting_row(
                        t!("network-tor-host"),
                        "",
                        text_field("network-tor-host", &ui.tor_host, 300.),
                    ))
                    .row(self.setting_row(
                        t!("network-tor-port"),
                        t!("network-tor-port-caption"),
                        text_field("network-tor-port", &ui.tor_port, 120.),
                    ))
                    .row(caption(t!("network-tor-privacy").into()));
            }
            Mode::Pac => {
                rows = rows
                    .row(self.setting(
                        t!("network-pac-url"),
                        t!("network-pac-url-caption"),
                        text_field("network-pac-url", &ui.pac_url, 460.),
                    ))
                    .row(caption(t!("network-pac-credentials").into()));
                rows = bypass(credentials(rows)).row(mail_switch());
                if ui.saved.mode == Mode::Pac
                    && let Some(error) = proxy::pac_error()
                {
                    rows = rows.row(
                        div()
                            .id("network-pac-error")
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(t!("network-pac-last-error", error = error)),
                    );
                }
            }
        }
        // Proton's own client makes its connections (sync::proton).
        if self.accounts.iter().any(|a| a.provider == Provider::Proton) {
            rows = match draft.mode {
                Mode::System => rows,
                Mode::Tor => rows.row(caption(t!("network-proton-tor").into())),
                Mode::Direct | Mode::Manual | Mode::Pac => {
                    rows.row(caption(t!("network-proton-system").into()))
                }
            };
        }
        // The system's Kerberos asks its realm's servers itself (sync::gss).
        if self.accounts.iter().any(|a| a.kerberos) {
            rows = match draft.mode {
                Mode::System | Mode::Direct => rows,
                Mode::Tor => rows.row(caption(t!("network-kerberos-tor").into())),
                Mode::Manual | Mode::Pac => rows.row(caption(t!("network-kerberos-direct").into())),
            };
        }
        let status = if ui.saving {
            Some((c.muted, t!("network-saving").to_owned()))
        } else if ui.testing {
            Some((c.muted, t!("network-testing").to_owned()))
        } else {
            ui.status
                .as_ref()
                .map(|(ok, said)| (if *ok { c.accent } else { c.danger }, said.clone()))
        };
        rows = rows.row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("network-status")
                        .debug_selector(|| "network-status".into())
                        .flex_1()
                        .min_w(px(160.))
                        .text_size(c.ts(12.))
                        .children(
                            status.map(|(color, said)| div().text_color(rgb(color)).child(said)),
                        ),
                )
                .child(
                    self.button(
                        "network-test",
                        t!("network-test"),
                        "refresh",
                        act(NetworkAction::Test),
                        false,
                        cx,
                    )
                    .when(busy, |d| d.opacity(0.6)),
                )
                .child(
                    self.button(
                        "network-save",
                        t!("network-save"),
                        "save",
                        act(NetworkAction::Save),
                        true,
                        cx,
                    )
                    .when(busy, |d| d.opacity(0.6)),
                ),
        );
        self.settings_column()
            .child(self.settings_group(t!("network-proxy"), rows))
            .children(self.certificates_groups(cx))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// Every mode's form draws; a bad server name is refused before
    /// anything is saved; No proxy is saved to the store.
    #[gpui::test]
    fn the_network_page_shows_each_mode_and_saves(cx: &mut gpui::TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Network), cx);
        frame(cx);
        assert!(cx.debug_bounds("network-mode-0").is_some());
        assert!(cx.debug_bounds("network-save").is_some());
        for (mode, field) in [
            (Mode::Manual, "network-host"),
            (Mode::Tor, "network-tor-port"),
            (Mode::Pac, "network-pac-url"),
            (Mode::System, "network-mail"),
        ] {
            act(&view, Action::Network(NetworkAction::Mode(mode)), cx);
            frame(cx);
            assert!(cx.debug_bounds(field).is_some(), "{mode:?}: {field}");
        }
        act(
            &view,
            Action::Network(NetworkAction::Mode(Mode::Manual)),
            cx,
        );
        act(
            &view,
            Action::Network(NetworkAction::Kind(Kind::Socks5)),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("network-remote-dns").is_some());
        view.update_in(cx, |this, w, cx| {
            this.network
                .host
                .update(cx, |i, cx| i.set_text("not a host", w, cx));
        });
        act(&view, Action::Network(NetworkAction::Save), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let (ok, said) = this.network.status.clone().expect("a status");
            assert!(!ok);
            assert_eq!(said, proxy::Problem::Host.message());
        });
        assert_eq!(store.preference(proxy::PREFERENCE), None);
        // No proxy: what other tests running alongside do anyway.
        act(
            &view,
            Action::Network(NetworkAction::Mode(Mode::Direct)),
            cx,
        );
        act(&view, Action::Network(NetworkAction::Save), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(!this.network.saving);
            assert_eq!(this.network.saved.mode, Mode::Direct);
        });
        assert_eq!(proxy::saved(&store).mode, Mode::Direct);
    }

    #[test]
    fn ports_are_read_as_typed() {
        assert_eq!(typed_port("", 8080), 8080);
        assert_eq!(typed_port(" 3128 ", 8080), 3128);
        assert_eq!(typed_port("65536", 8080), 0);
        assert_eq!(typed_port("abc", 8080), 0);
    }
}
