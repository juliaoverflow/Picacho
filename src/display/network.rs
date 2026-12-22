//! Settings → Network: the proxy Picacho's connections go through
//! (`sync::proxy`): the system's, none, one given by hand (HTTP or SOCKS5),
//! Tor, or a proxy auto-configuration (PAC) file; and whether mail servers
//! go through it too. The profile's settings, or one account's own instead
//! (a personal account through Tor beside a work account that goes
//! straight to its servers), chosen at the top. Then how names are looked
//! up (`sync::dns`: the system's resolver, the network's own encrypted where
//! it can be, or a service over HTTPS, TLS or QUIC), and the
//! certificates trusted beyond the system's (`certificates`).
use super::*;
use crate::sync::dns::{Choice as DnsChoice, Doh, Now, Over};
use crate::sync::proxy::{self, Kind, Mode, PasswordChange, Settings as ProxySettings};
use std::collections::BTreeMap;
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
    /// Shows the profile's settings (`None`) or an account's (by id).
    Scope(Option<String>),
    /// The account shown follows the profile's settings (when saved).
    Inherit,
    Save,
    Test,
    /// Encrypted DNS: the service chosen, saved at once but for a custom
    /// one, which `SaveDoh` saves with its address.
    Doh(DohChoice),
    /// Encrypted DNS over HTTPS, TLS or QUIC, saved at once as `Doh` is.
    DnsOver(Over),
    SaveDoh,
}

/// Settings → Network → Encrypted DNS's services.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DohChoice {
    Off,
    Network,
    Cloudflare,
    Google,
    Quad9,
    Custom,
}
impl DohChoice {
    fn of(doh: &Doh) -> Self {
        match doh {
            Doh::Off => Self::Off,
            Doh::Network => Self::Network,
            Doh::Cloudflare => Self::Cloudflare,
            Doh::Google => Self::Google,
            Doh::Quad9 => Self::Quad9,
            Doh::Custom { .. } => Self::Custom,
        }
    }
    /// The service, `url` being a custom one's address.
    fn service(self, url: String) -> Doh {
        match self {
            Self::Off => Doh::Off,
            Self::Network => Doh::Network,
            Self::Cloudflare => Doh::Cloudflare,
            Self::Google => Doh::Google,
            Self::Quad9 => Doh::Quad9,
            Self::Custom => Doh::Custom { url },
        }
    }
    /// Whether it's asked by a protocol chosen here.
    fn has_protocol(self) -> bool {
        !matches!(self, Self::Off | Self::Network)
    }
    fn offers(self, over: Over) -> bool {
        self.service(String::new()).offers(over)
    }
    fn name(self) -> &'static str {
        match self {
            Self::Off => t!("network-doh-off"),
            Self::Network => t!("network-doh-network"),
            Self::Cloudflare => "Cloudflare",
            Self::Google => "Google",
            Self::Quad9 => "Quad9",
            Self::Custom => t!("network-doh-custom"),
        }
    }
}

/// Whether the network's own resolver is asked encrypted now.
fn now_said(now: Option<&Now>) -> String {
    match now {
        None => t!("network-dns-now-checking").into(),
        Some(Now::Encrypted { resolver, over }) => t!(
            "network-dns-now-encrypted",
            protocol = match over {
                Over::Https => t!("network-dns-over-https"),
                Over::Tls => t!("network-dns-over-tls"),
                Over::Quic => t!("network-dns-over-quic"),
            },
            resolver = resolver.to_string()
        ),
        Some(Now::NotOffered) => t!("network-dns-now-not-offered").into(),
        Some(Now::Unverified) => t!("network-dns-now-unverified").into(),
        Some(Now::Local) => t!("network-dns-now-local").into(),
    }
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
    /// What's saved and in effect, for the settings shown: the profile's,
    /// or the account's own (the defaults while it has none).
    saved: ProxySettings,
    /// Whose settings are shown: the profile's (`None`) or an account's.
    account: Option<String>,
    /// The account shown follows the profile's settings (not yet saved
    /// where it has its own).
    inherit: bool,
    /// The profile's settings, as saved.
    profile: ProxySettings,
    /// Accounts' own settings, as saved, by account id.
    own: BTreeMap<String, ProxySettings>,
    /// The saved password goes when these settings are saved.
    forget_password: bool,
    saving: bool,
    testing: bool,
    /// What the last save or test found: whether it worked, and what it said.
    status: Option<(bool, String)>,
    /// The system's proxies for web requests and for mail, as last read.
    system: (Option<String>, Option<String>),
    /// A custom encrypted DNS service's address.
    doh_url: Entity<InputState>,
    /// Encrypted DNS as saved, the service and protocol shown, and what
    /// saving said.
    doh: DnsChoice,
    doh_choice: DohChoice,
    doh_over: Over,
    doh_saving: bool,
    doh_status: Option<(bool, String)>,
}

impl NetworkUi {
    pub(super) fn new(store: &Store, window: &mut Window, cx: &mut App) -> Self {
        let saved = proxy::saved(store);
        let doh = DnsChoice::parse(
            &store
                .preference(crate::sync::dns::PREFERENCE)
                .unwrap_or_default(),
        );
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
            profile: saved.clone(),
            saved,
            account: None,
            inherit: false,
            own: proxy::saved_accounts(store),
            forget_password: false,
            saving: false,
            testing: false,
            status: None,
            system: proxy::system_proxies(),
            doh_url: field(
                "https://dns.example/dns-query",
                match &doh.service {
                    Doh::Custom { url } => url.clone(),
                    _ => String::new(),
                },
                false,
                window,
                cx,
            ),
            doh_choice: DohChoice::of(&doh.service),
            doh_over: doh.over,
            doh,
            doh_saving: false,
            doh_status: None,
        }
    }

    /// Enter in any of the fields saves.
    pub(super) fn subscribe(
        &self,
        window: &mut Window,
        cx: &mut Context<MailApp>,
    ) -> Vec<Subscription> {
        let mut subscriptions: Vec<Subscription> = self
            .proxy_fields()
            .into_iter()
            .map(|(state, _)| {
                cx.subscribe_in(state, window, |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.network_action(NetworkAction::Save, w, cx);
                    }
                })
            })
            .collect();
        subscriptions.push(
            cx.subscribe_in(&self.doh_url, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.network_action(NetworkAction::SaveDoh, w, cx);
                }
            }),
        );
        subscriptions
    }

    /// The fields, with whether each is a server's name (`Some(false)`), a
    /// port (`Some(true)`), or text (`None`), for the phone's keyboard.
    pub(super) fn fields(&self) -> Vec<(&Entity<InputState>, Option<bool>)> {
        let mut fields = self.proxy_fields().to_vec();
        fields.push((&self.doh_url, Some(false)));
        fields
    }

    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn stage_doh_custom(&mut self) {
        self.doh_choice = DohChoice::Custom;
        self.doh_status = Some((false, crate::sync::dns::Problem::NotHttps.message().into()));
    }

    fn proxy_fields(&self) -> [(&Entity<InputState>, Option<bool>); 8] {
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

    /// The server Settings' test connects to: the account's shown, else the
    /// first account's incoming server, or its outgoing one.
    fn network_test_target(&self) -> Option<proxy::TestTarget> {
        let shown = self.network.account.as_deref();
        self.accounts
            .iter()
            .filter(|a| shown.is_none_or(|id| a.id == id))
            .find_map(|a| {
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

    /// Shows `account`'s settings (`None`: the profile's) in the page's
    /// fields, as saved.
    fn show_network_scope(&mut self, account: Option<String>, w: &mut Window, cx: &mut App) {
        let ui = &mut self.network;
        let own = account.as_ref().and_then(|id| ui.own.get(id)).cloned();
        ui.inherit = account.is_some() && own.is_none();
        ui.saved = match &account {
            None => ui.profile.clone(),
            // An account without settings of its own starts from the
            // defaults when given some.
            Some(_) => own.unwrap_or_default(),
        };
        ui.draft = ui.saved.clone();
        ui.account = account;
        ui.forget_password = false;
        ui.status = None;
        let saved = ui.saved.clone();
        let port = |p: u16| if p == 0 { String::new() } else { p.to_string() };
        for (state, value) in [
            (ui.host.clone(), saved.host.clone()),
            (ui.port.clone(), port(saved.port)),
            (ui.user.clone(), saved.username.clone()),
            (ui.password.clone(), String::new()),
            (ui.bypass.clone(), saved.bypass.clone()),
            (ui.tor_host.clone(), saved.tor_host.clone()),
            (ui.tor_port.clone(), port(saved.tor_port)),
            (ui.pac_url.clone(), saved.pac_url.clone()),
        ] {
            Self::set(&state, value, w, cx);
        }
    }

    /// The name an account goes by on this page.
    fn network_account_name(a: &Account) -> String {
        if a.label().trim().is_empty() {
            a.email.clone()
        } else {
            a.label().to_owned()
        }
    }

    /// A mode's name, as the mode choice says it.
    fn network_mode_name(mode: Mode) -> &'static str {
        match mode {
            Mode::System => t!("network-mode-system"),
            Mode::Direct => t!("network-mode-direct"),
            Mode::Manual => t!("network-mode-manual"),
            Mode::Tor => t!("network-mode-tor"),
            Mode::Pac => t!("network-mode-pac"),
        }
    }

    pub(super) fn network_action(
        &mut self,
        action: NetworkAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            NetworkAction::Scope(account) => {
                if self.network.saving || self.network.testing {
                    return;
                }
                // Only an account that is here.
                let account = account.filter(|id| self.accounts.iter().any(|a| &a.id == id));
                self.show_network_scope(account, w, cx);
            }
            NetworkAction::Inherit => {
                if self.network.account.is_some() {
                    self.network.inherit = true;
                    self.network.status = None;
                }
            }
            NetworkAction::Mode(mode) => {
                self.network.draft.mode = mode;
                self.network.inherit = false;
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
                if crate::manage::policy::current()
                    .proxy
                    .as_ref()
                    .is_some_and(|m| m.locked)
                {
                    self.network.status = Some((false, t!("network-set-by-organization").into()));
                    cx.notify();
                    return;
                }
                let (settings, change) = self.typed_network(cx);
                let typed = match &change {
                    PasswordChange::Set(p) => Some(p.as_str()),
                    _ => None,
                };
                let account = self.network.account.clone();
                // Following the profile's settings again: nothing to check.
                let inherit = account.is_some() && self.network.inherit;
                if !inherit && let Err(problem) = settings.clone().normalized().check(typed) {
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
                        match &account {
                            None => b.set_network(settings, change)?,
                            Some(id) if inherit => {
                                b.set_account_network(id, None, PasswordChange::Clear)?
                            }
                            Some(id) => b.set_account_network(id, Some(settings), change)?,
                        }
                        Ok((
                            account,
                            proxy::saved(&b.store),
                            proxy::saved_accounts(&b.store),
                        ))
                    },
                    |this, result, cx| {
                        this.network.saving = false;
                        match result {
                            Ok((account, profile, own)) => {
                                let ui = &mut this.network;
                                ui.profile = profile;
                                ui.own = own;
                                // Unless another was chosen meanwhile.
                                if ui.account == account {
                                    let own = account.as_ref().and_then(|id| ui.own.get(id));
                                    ui.inherit = account.is_some() && own.is_none();
                                    ui.saved = match &account {
                                        None => ui.profile.clone(),
                                        Some(_) => own.cloned().unwrap_or_default(),
                                    };
                                    ui.draft = ui.saved.clone();
                                    ui.forget_password = false;
                                    ui.status = Some((true, t!("network-saved").into()));
                                }
                                this.notice(t!("network-saved"), false, cx);
                                // The connections let go for the new way.
                                this.watch_inboxes();
                            }
                            Err(e) => this.network.status = Some((false, format!("{e:#}"))),
                        }
                    },
                );
            }
            NetworkAction::Doh(choice) => {
                self.network.doh_choice = choice;
                self.network.doh_status = None;
                if !choice.offers(self.network.doh_over) {
                    self.network.doh_over = Over::default();
                }
                if choice != DohChoice::Custom {
                    self.save_doh(cx);
                }
            }
            NetworkAction::DnsOver(over) => {
                self.network.doh_over = over;
                self.network.doh_status = None;
                let choice = self.network.doh_choice;
                if choice.has_protocol() && choice != DohChoice::Custom {
                    self.save_doh(cx);
                }
            }
            NetworkAction::SaveDoh => self.save_doh(cx),
            NetworkAction::Test => {
                if self.network.testing {
                    return;
                }
                let (settings, change) = self.typed_network(cx);
                let target = self.network_test_target();
                let (account, inherit) = (self.network.account.clone(), self.network.inherit);
                let profile = self.network.profile.clone();
                self.network.testing = true;
                self.network.status = None;
                self.task(
                    cx,
                    move |_| match account {
                        None => proxy::test(settings, change, target),
                        // The profile's settings as saved, to this account's server.
                        Some(_) if inherit => proxy::test(profile, PasswordChange::Keep, target),
                        Some(id) => proxy::test_account(&id, settings, change, target),
                    },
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

    /// Saves the encrypted DNS choice shown, with the custom address typed.
    fn save_doh(&mut self, cx: &mut Context<Self>) {
        if self.network.doh_saving {
            return;
        }
        let shown = self.network.doh_choice;
        let choice = DnsChoice {
            over: if shown.has_protocol() {
                self.network.doh_over
            } else {
                Over::default()
            },
            service: shown.service(Self::value(&self.network.doh_url, cx).trim().to_owned()),
        };
        if let Err(problem) = choice.check() {
            self.network.doh_status = Some((false, problem.message().to_owned()));
            cx.notify();
            return;
        }
        self.network.doh_saving = true;
        self.network.doh_status = None;
        self.task(
            cx,
            move |b| {
                crate::sync::dns::save(&b.store, &choice)?;
                b.stop_directory_watches();
                Ok(choice)
            },
            |this, result, cx| {
                this.network.doh_saving = false;
                match result {
                    Ok(choice) => {
                        this.network.doh_choice = DohChoice::of(&choice.service);
                        this.network.doh_over = choice.over;
                        this.network.doh = choice;
                        this.network.doh_status = Some((true, t!("network-saved").into()));
                        this.notice(t!("network-saved"), false, cx);
                        // Connections made again, their names looked up the new way.
                        this.watch_inboxes();
                        this.check_network_dns(cx);
                    }
                    Err(e) => this.network.doh_status = Some((false, format!("{e:#}"))),
                }
            },
        );
        cx.notify();
    }

    /// Looks into what the network's own resolver offers, where that's the
    /// choice, for its row to say. Not with Tor, which looks names up
    /// itself.
    pub(super) fn check_network_dns(&mut self, cx: &mut Context<Self>) {
        if self.network.doh.service != Doh::Network || self.network.profile.mode == Mode::Tor {
            return;
        }
        self.task(
            cx,
            |_| {
                crate::sync::dns::check_network();
                Ok(())
            },
            |_, _, _| {},
        );
    }

    /// Settings → Network → Encrypted DNS: the service, and the protocol
    /// it's asked by.
    fn doh_group(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let ui = &self.network;
        let caption = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let choices = [
            DohChoice::Off,
            DohChoice::Network,
            DohChoice::Cloudflare,
            DohChoice::Google,
            DohChoice::Quad9,
            DohChoice::Custom,
        ]
        .into_iter()
        .map(|choice| {
            (
                choice.name().to_owned(),
                Action::Network(NetworkAction::Doh(choice)),
                ui.doh_choice == choice,
            )
        })
        .collect();
        let mut rows = Rows::new()
            .row(caption(t!("network-doh-explained")))
            .row(self.setting(
                t!("network-doh-service"),
                if ui.doh_choice == DohChoice::Network {
                    t!("network-doh-network-caption")
                } else {
                    ""
                },
                self.dropdown("network-doh", choices, cx),
            ));
        let protocols = [
            (Over::Https, t!("network-dns-over-https")),
            (Over::Tls, t!("network-dns-over-tls")),
            (Over::Quic, t!("network-dns-over-quic")),
        ]
        .into_iter()
        .filter(|(over, _)| ui.doh_choice.offers(*over))
        .map(|(over, name)| {
            (
                name.to_owned(),
                Action::Network(NetworkAction::DnsOver(over)),
                ui.doh_over == over,
            )
        })
        .collect();
        rows = self.shown_with(
            rows,
            ui.doh_choice.has_protocol(),
            t!("network-doh-service"),
            |rows| {
                rows.row(
                    self.setting(
                        t!("network-dns-protocol"),
                        "",
                        self.segmented("network-dns-over", protocols, cx)
                            .max_w(px(360.)),
                    ),
                )
            },
        );
        rows = self.shown_with(
            rows,
            ui.doh_choice == DohChoice::Custom,
            t!("network-doh-service"),
            |rows| {
                rows.row(
                    self.setting(
                        t!("network-doh-address"),
                        match ui.doh_over {
                            Over::Https => t!("network-doh-address-caption"),
                            Over::Tls | Over::Quic => t!("network-dot-address-caption"),
                        },
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("network-doh-url")
                                    .debug_selector(|| "network-doh-url".into())
                                    .w(px(360.))
                                    .max_w_full()
                                    .child(field(Input::new(&ui.doh_url), c, ui.doh_saving)),
                            )
                            .child(self.button(
                                "network-doh-save",
                                t!("network-save"),
                                "save",
                                Action::Network(NetworkAction::SaveDoh),
                                true,
                                cx,
                            )),
                    ),
                )
            },
        );
        // Tor looks names up itself; nothing is asked here.
        if self.network.profile.mode == Mode::Tor && ui.doh.is_on() {
            rows = rows.row(caption(t!("network-doh-tor")));
        } else if ui.doh.service == Doh::Network && ui.doh_choice == DohChoice::Network {
            rows = rows.row(
                div()
                    .id("network-dns-now")
                    .debug_selector(|| "network-dns-now".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(now_said(crate::sync::dns::network_now().as_ref())),
            );
        }
        if let Some((ok, said)) = &ui.doh_status {
            rows = rows.row(
                div()
                    .id("network-doh-status")
                    .debug_selector(|| "network-doh-status".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(if *ok { c.accent } else { c.danger }))
                    .child(said.clone()),
            );
        }
        self.settings_group(t!("network-encrypted-dns"), rows)
            .into_any_element()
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
        // The account shown, if not the profile's settings.
        let shown = ui
            .account
            .as_ref()
            .and_then(|id| self.accounts.iter().find(|a| &a.id == id));
        let inherit = shown.is_some() && ui.inherit;
        let mut choices: Vec<(String, Action, bool)> = Vec::new();
        if shown.is_some() {
            choices.push((
                t!("network-mode-profile").to_owned(),
                act(NetworkAction::Inherit),
                inherit,
            ));
        }
        choices.extend(
            [
                Mode::System,
                Mode::Direct,
                Mode::Manual,
                Mode::Tor,
                Mode::Pac,
            ]
            .into_iter()
            .map(|mode| {
                (
                    Self::network_mode_name(mode).to_owned(),
                    act(NetworkAction::Mode(mode)),
                    !inherit && draft.mode == mode,
                )
            }),
        );
        let modes = self
            .segmented("network-mode", choices, cx)
            .max_w(px(if shown.is_some() { 660. } else { 560. }));
        // An account's own settings cover all its connections; the
        // profile's may leave mail servers out.
        let mail_switch = || {
            if shown.is_some() {
                return caption(t!("network-account-everything").into());
            }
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
        let mut rows = Rows::new().row(caption(t!("network-explained").into()));
        // The organization's policy: settings Settings can't change, or the
        // defaults it chose.
        let policy = crate::manage::policy::current();
        let managed = policy.proxy.as_ref();
        let locked = managed.as_ref().is_some_and(|m| m.locked);
        if let Some(m) = managed {
            rows = rows.row(
                div()
                    .id("network-managed")
                    .debug_selector(|| "network-managed".into())
                    .child(caption(if m.locked {
                        t!("network-set-by-organization").into()
                    } else {
                        t!("network-organization-default").into()
                    })),
            );
        }
        // Whose settings: the profile's, or one account's own instead
        // (none while the organization's are locked).
        if !self.accounts.is_empty() && !locked {
            let mut scopes = vec![(
                t!("network-applies-to-profile").to_owned(),
                act(NetworkAction::Scope(None)),
                shown.is_none(),
            )];
            scopes.extend(self.accounts.iter().map(|a| {
                let name = Self::network_account_name(a);
                let label = if ui.own.contains_key(&a.id) {
                    t!("network-account-own", account = name.as_str())
                } else {
                    name
                };
                (
                    label,
                    act(NetworkAction::Scope(Some(a.id.clone()))),
                    shown.is_some_and(|s| s.id == a.id),
                )
            }));
            rows = rows.row(self.setting(
                t!("network-applies-to"),
                "",
                self.dropdown("network-scope", scopes, cx),
            ));
            rows = match shown {
                Some(a) => rows.row(caption(t!(
                    "network-account-explained",
                    account = Self::network_account_name(a).as_str()
                ))),
                None => {
                    let own: Vec<String> = self
                        .accounts
                        .iter()
                        .filter_map(|a| {
                            let mode = ui.own.get(&a.id)?.mode;
                            Some(format!(
                                "{} ({})",
                                Self::network_account_name(a),
                                Self::network_mode_name(mode)
                            ))
                        })
                        .collect();
                    if own.is_empty() {
                        rows
                    } else {
                        rows.row(
                            div()
                                .id("network-accounts-own")
                                .debug_selector(|| "network-accounts-own".into())
                                .child(caption(t!(
                                    "network-accounts-own",
                                    accounts = own.join(", ")
                                ))),
                        )
                    }
                }
            };
        }
        rows = rows.row(self.setting(t!("network-proxy"), "", modes));
        let mode = if inherit { None } else { Some(draft.mode) };
        // What each choice of proxy offers below it.
        let offered = |mut rows: Rows, mode: Option<Mode>| -> Rows {
            match mode {
                None => {
                    let name = shown.map(Self::network_account_name).unwrap_or_default();
                    rows = rows.row(
                        div()
                            .id("network-follows")
                            .debug_selector(|| "network-follows".into())
                            .child(caption(t!(
                                "network-account-follows",
                                account = name.as_str(),
                                mode = Self::network_mode_name(ui.profile.mode)
                            ))),
                    );
                }
                Some(Mode::System) => {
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
                Some(Mode::Direct) => {
                    rows = rows.row(caption(t!("network-direct-explained").into()));
                }
                Some(Mode::Manual) => {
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
                    rows = self.shown_with(
                        rows,
                        draft.kind == Kind::Socks5,
                        t!("network-kind"),
                        |rows| {
                            rows.row(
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
                            )
                        },
                    );
                    rows = bypass(rows).row(mail_switch());
                }
                Some(Mode::Tor) => {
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
                Some(Mode::Pac) => {
                    rows = rows
                        .row(self.setting(
                            t!("network-pac-url"),
                            t!("network-pac-url-caption"),
                            text_field("network-pac-url", &ui.pac_url, 460.),
                        ))
                        .row(caption(t!("network-pac-credentials").into()));
                    rows = bypass(credentials(rows)).row(mail_switch());
                    let error = match shown {
                        None => proxy::pac_error(),
                        Some(a) if ui.own.contains_key(&a.id) => proxy::pac_error_for(&a.id),
                        Some(_) => None,
                    };
                    if ui.saved.mode == Mode::Pac
                        && let Some(error) = error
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
            rows
        };
        rows = offered(rows, mode);
        // The other choices' rows, for Settings' search.
        for other in [
            Mode::System,
            Mode::Direct,
            Mode::Manual,
            Mode::Tor,
            Mode::Pac,
        ] {
            if mode != Some(other) {
                rows = self.shown_with(rows, false, t!("network-proxy"), |rows| {
                    offered(rows, Some(other))
                });
            }
        }
        // The accounts these settings are for: the one shown, or those
        // that follow the profile's.
        let covered: Vec<&Account> = match shown {
            Some(a) => vec![a],
            None => self
                .accounts
                .iter()
                .filter(|a| !ui.own.contains_key(&a.id))
                .collect(),
        };
        // Proton's pushes come through Firebase's own connection
        // (sync::proton_push), which can't go through Tor.
        if mode == Some(Mode::Tor)
            && covered
                .iter()
                .any(|a| a.provider == Provider::Proton && a.sync.proton_push)
        {
            rows = rows.row(caption(t!("network-proton-push-tor").into()));
        }
        // The system's Kerberos asks its realm's servers itself (sync::gss).
        if covered.iter().any(|a| a.kerberos) {
            rows = match mode {
                None | Some(Mode::System | Mode::Direct) => rows,
                Some(Mode::Tor) => rows.row(caption(t!("network-kerberos-tor").into())),
                Some(Mode::Manual | Mode::Pac) => {
                    rows.row(caption(t!("network-kerberos-direct").into()))
                }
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
                .when(!locked, |d| {
                    d.child(
                        self.button(
                            "network-save",
                            t!("network-save"),
                            "save",
                            act(NetworkAction::Save),
                            true,
                            cx,
                        )
                        .when(busy, |d| d.opacity(0.6)),
                    )
                }),
        );
        self.settings_column()
            .child(self.settings_group(t!("network-proxy"), rows))
            .child(self.doh_group(cx))
            .children(self.certificates_groups(cx))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// The organization's locked settings: said, not saved over, and no
    /// account gets settings of its own.
    #[gpui::test]
    fn an_organizations_locked_settings_cant_be_saved(cx: &mut gpui::TestAppContext) {
        use crate::manage::policy::{Policy, testing};
        let _policy = testing::set(Policy {
            proxy: Some(proxy::Managed {
                settings: ProxySettings {
                    mode: Mode::Direct,
                    ..ProxySettings::default()
                },
                locked: true,
            }),
            ..Policy::default()
        });
        let (view, cx, store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Network), cx);
        frame(cx);
        assert!(cx.debug_bounds("network-managed").is_some());
        assert!(cx.debug_bounds("network-save").is_none());
        assert!(cx.debug_bounds("network-scope").is_none());
        act(&view, Action::Network(NetworkAction::Save), cx);
        view.read_with(cx, |this, _| {
            let (ok, said) = this.network.status.clone().expect("a status");
            assert!(!ok);
            assert_eq!(said, t!("network-set-by-organization"));
        });
        assert_eq!(store.preference(proxy::PREFERENCE), None);
    }

    /// Encrypted DNS: a custom service's address is asked for, and one
    /// that isn't https (over HTTPS) or a name (over TLS) is refused
    /// before anything is saved.
    #[gpui::test]
    fn dns_over_https_takes_only_https_services(cx: &mut gpui::TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Network), cx);
        frame(cx);
        assert!(cx.debug_bounds("network-doh").is_some());
        assert!(cx.debug_bounds("network-doh-url").is_none());
        act(
            &view,
            Action::Network(NetworkAction::Doh(DohChoice::Custom)),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("network-doh-url").is_some());
        view.update_in(cx, |this, w, cx| {
            this.network.doh_url.update(cx, |i, cx| {
                i.set_text("http://dns.example/dns-query", w, cx)
            });
        });
        act(&view, Action::Network(NetworkAction::SaveDoh), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let (ok, said) = this.network.doh_status.clone().expect("a status");
            assert!(!ok);
            assert_eq!(said, crate::sync::dns::Problem::NotHttps.message());
        });
        // Over TLS, the service is named, not given an https address.
        frame(cx);
        assert!(cx.debug_bounds("network-dns-over-1").is_some());
        act(
            &view,
            Action::Network(NetworkAction::DnsOver(Over::Tls)),
            cx,
        );
        view.update_in(cx, |this, w, cx| {
            this.network.doh_url.update(cx, |i, cx| {
                i.set_text("https://dns.example/dns-query", w, cx)
            });
        });
        act(&view, Action::Network(NetworkAction::SaveDoh), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let (ok, said) = this.network.doh_status.clone().expect("a status");
            assert!(!ok);
            assert_eq!(said, crate::sync::dns::Problem::NotTls.message());
        });
        assert_eq!(store.preference(crate::sync::dns::PREFERENCE), None);
        // Off: the system's resolver, as other tests running alongside use.
        act(
            &view,
            Action::Network(NetworkAction::Doh(DohChoice::Off)),
            cx,
        );
        cx.run_until_parked();
        assert_eq!(store.preference(crate::sync::dns::PREFERENCE), None);
        assert_eq!(crate::sync::dns::choice(), DnsChoice::default());
    }

    /// DNS over QUIC is offered only for services that have it, and given up
    /// for one that doesn't; the network's own resolver has no protocol to
    /// choose, and says how lookups go now once it's saved.
    #[gpui::test]
    fn the_protocols_shown_are_the_services(cx: &mut gpui::TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Network), cx);
        let show = |cx: &mut gpui::VisualTestContext, choice, over| {
            // Shown without saving: the choice is the whole process's.
            view.update(cx, |this, cx| {
                this.network.doh_choice = choice;
                this.network.doh_over = over;
                cx.notify();
            });
            frame(cx);
        };
        show(cx, DohChoice::Quad9, Over::Quic);
        assert!(cx.debug_bounds("network-dns-over-2").is_some());
        show(cx, DohChoice::Google, Over::Https);
        assert!(cx.debug_bounds("network-dns-over-1").is_some());
        assert!(cx.debug_bounds("network-dns-over-2").is_none());
        show(cx, DohChoice::Network, Over::Https);
        assert!(cx.debug_bounds("network-dns-over-0").is_none());
        assert!(cx.debug_bounds("network-dns-now").is_none());
        view.update(cx, |this, cx| {
            this.network.doh.service = Doh::Network;
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("network-dns-now").is_some());
        // Custom services aren't saved until asked, but lose no protocol.
        show(cx, DohChoice::Quad9, Over::Quic);
        act(
            &view,
            Action::Network(NetworkAction::Doh(DohChoice::Custom)),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert_eq!(this.network.doh_over, Over::Quic);
        });
        for (choice, over) in [
            (DohChoice::Cloudflare, false),
            (DohChoice::Google, false),
            (DohChoice::Quad9, true),
            (DohChoice::Custom, true),
        ] {
            assert_eq!(choice.offers(Over::Quic), over);
        }
    }

    /// Each outcome is told apart, and only one of them says encrypted.
    #[test]
    fn how_lookups_go_now_is_said() {
        let encrypted = Now::Encrypted {
            resolver: "9.9.9.9".parse().unwrap(),
            over: Over::Quic,
        };
        let said = now_said(Some(&encrypted));
        assert!(said.contains("9.9.9.9") && said.contains(t!("network-dns-over-quic")));
        let all: std::collections::BTreeSet<String> = [
            None,
            Some(&encrypted),
            Some(&Now::NotOffered),
            Some(&Now::Unverified),
            Some(&Now::Local),
        ]
        .into_iter()
        .map(now_said)
        .collect();
        assert_eq!(all.len(), 5);
    }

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

    /// An account's own settings: chosen at the top, saved for it alone
    /// (the profile's left as they are), and given up again.
    #[gpui::test]
    fn an_account_gets_settings_of_its_own(cx: &mut gpui::TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Network), cx);
        frame(cx);
        assert!(cx.debug_bounds("network-scope").is_some());
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        act(
            &view,
            Action::Network(NetworkAction::Scope(Some(id.clone()))),
            cx,
        );
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.network.account.as_deref(), Some(id.as_str()));
            assert!(this.network.inherit);
        });
        // "Profile's" first, chosen; and what it follows said.
        assert!(cx.debug_bounds("network-follows").is_some());
        // Its own: no proxy (what tests running alongside expect anyway).
        act(
            &view,
            Action::Network(NetworkAction::Mode(Mode::Direct)),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("network-follows").is_none());
        // Mail servers aren't a choice of their own for an account.
        assert!(cx.debug_bounds("network-mail").is_none());
        act(&view, Action::Network(NetworkAction::Save), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(!this.network.saving);
            assert!(!this.network.inherit);
            assert_eq!(this.network.saved.mode, Mode::Direct);
            assert!(this.network.own.contains_key(&id));
        });
        assert_eq!(
            proxy::saved_account(&store, &id).map(|s| s.mode),
            Some(Mode::Direct)
        );
        assert_eq!(store.preference(proxy::PREFERENCE), None);
        // The profile's page lists it.
        act(&view, Action::Network(NetworkAction::Scope(None)), cx);
        frame(cx);
        assert!(cx.debug_bounds("network-accounts-own").is_some());
        // Following the profile's settings again.
        act(
            &view,
            Action::Network(NetworkAction::Scope(Some(id.clone()))),
            cx,
        );
        act(&view, Action::Network(NetworkAction::Inherit), cx);
        act(&view, Action::Network(NetworkAction::Save), cx);
        cx.run_until_parked();
        assert_eq!(proxy::saved_account(&store, &id), None);
        view.read_with(cx, |this, _| assert!(this.network.inherit));
        // An account that isn't here can't be chosen.
        act(
            &view,
            Action::Network(NetworkAction::Scope(Some("gone".into()))),
            cx,
        );
        view.read_with(cx, |this, _| assert_eq!(this.network.account, None));
    }

    #[test]
    fn ports_are_read_as_typed() {
        assert_eq!(typed_port("", 8080), 8080);
        assert_eq!(typed_port(" 3128 ", 8080), 3128);
        assert_eq!(typed_port("65536", 8080), 0);
        assert_eq!(typed_port("abc", 8080), 0);
    }
}
