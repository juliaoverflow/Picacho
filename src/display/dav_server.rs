//! Settings → Connected Apps: the CalDAV/CardDAV server for apps on this
//! device (`manage::backend::dav_server`), off by default. Turning it on
//! shows where apps connect; each collection is chosen to be served (none
//! until then; those of Pinal and Proton accounts say apps read them
//! decrypted); each app is given a password of its own, shown once, which
//! can be read-only and revoked. Below it, the phone's own apps: Android's
//! (`android_bridge`) or the iPhone's (`ios_bridge`), which has the page to
//! itself, as iOS offers no server. What the page shows is read off the
//! window's thread (`load_dav`) when it opens and after each change.
use super::*;
use crate::manage::backend::android_bridge::{self as bridge, BridgeSettings, Target};
use crate::manage::backend::dav_server::{self as server, App, Holds, Offered, Settings, Status};
use crate::manage::backend::ios_bridge::{self as ios, Unavailable};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum DavAction {
    SetEnabled(bool),
    SetRefuseLocked(bool),
    /// Serves a collection (`Offered::id`), or stops.
    SetServed(String, bool),
    SavePort,
    /// Whether the app about to be added may only read.
    NewAppReadOnly(bool),
    AddApp,
    RemoveApp(String),
    /// Copies the password just made, or the address apps connect to.
    CopyPassword,
    CopyAddress,
    /// Forgets the password shown once.
    DismissPassword,
    /// Opens a configuration profile setting up macOS's Calendar and
    /// Contacts for the app just added (macOS).
    AppleProfile,
    /// Opens DAVx⁵'s login filled in for the app just added (Android).
    OpenDavx5,
    /// Shows (or hides) which collections an app sees.
    EditApp(String),
    /// Whether an app sees every collection served, or those chosen.
    AppSeesAll(String, bool),
    /// Whether an app sees a collection (`Offered::id`).
    AppSees(String, String, bool),
    /// Whether apps may share collections with each other.
    SetAppSharing(bool),
    /// The phone's own apps (Android): on or off, and where a collection
    /// goes there (None: nowhere).
    BridgeEnabled(bool),
    BridgeCollection(String, Option<Target>),
    /// The iPhone's own apps: on or off, and where a collection goes there.
    IosEnabled(bool),
    IosCollection(String, Option<ios::Target>),
    /// Opens Picacho's page in iOS's Settings, to allow what was refused.
    OpenIosSettings,
}

pub(super) struct DavUi {
    settings: Settings,
    offered: Vec<Offered>,
    status: Status,
    loaded: bool,
    forbidden: bool,
    /// The organization's policy forbids the phone's own apps.
    bridge_forbidden: bool,
    /// The database opens only with a security key: neither is offered.
    keys_only: bool,
    /// DAVx⁵ is installed (Android), to be set up in one go.
    davx5: bool,
    new_read_only: bool,
    /// The app just added and its password, shown this once.
    made: Option<(App, String)>,
    /// The app whose collections are shown to choose.
    editing: Option<String>,
    /// The phone's own apps (Android): the bridge's settings, and the task
    /// and note apps installed.
    bridge: BridgeSettings,
    installed: Vec<Target>,
    /// The iPhone's own apps: the bridge's settings, what iOS allows, and
    /// whether the store is where the Contact Provider extension opens it.
    ios: ios::BridgeSettings,
    ios_state: ios::State,
    ios_shared: bool,
    pub(super) app_name: LazyInput,
    pub(super) port: LazyInput,
}

impl Default for DavUi {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            offered: Vec::new(),
            status: Status::default(),
            loaded: false,
            forbidden: false,
            bridge_forbidden: false,
            keys_only: false,
            davx5: false,
            new_read_only: false,
            made: None,
            editing: None,
            bridge: BridgeSettings::default(),
            installed: Vec::new(),
            ios: ios::BridgeSettings::default(),
            ios_state: ios::State::default(),
            ios_shared: false,
            app_name: LazyInput::new(|| t!("dav-server-app-name-placeholder").to_owned(), false),
            port: LazyInput::new(|| "5232".to_owned(), false),
        }
    }
}

/// The task and note apps installed on this phone (none elsewhere).
fn installed_apps() -> Vec<Target> {
    #[cfg(target_os = "android")]
    {
        crate::android::bridge_installed()
            .iter()
            .filter_map(|n| Target::from_name(n))
            .collect()
    }
    #[cfg(not(target_os = "android"))]
    {
        Vec::new()
    }
}

/// What the page reads: the server's settings, whether the database opens
/// only with a security key and whether DAVx⁵ is installed; what can be
/// served; the phone's own apps' settings and the task apps installed;
/// the iPhone's.
type Loaded = (
    (Settings, bool, bool),
    Vec<Offered>,
    BridgeSettings,
    Vec<Target>,
    ios::BridgeSettings,
);

/// Where apps connect, on `port`.
fn address(port: u16) -> String {
    format!("http://127.0.0.1:{port}/dav/")
}

impl MailApp {
    /// Reads the server's settings, what can be served and its status, off
    /// the window's thread.
    pub(super) fn load_dav(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| {
                let installed = if bridge::AVAILABLE {
                    installed_apps()
                } else {
                    Vec::new()
                };
                #[cfg(target_os = "android")]
                let davx5 = crate::android::davx5_installed();
                #[cfg(not(target_os = "android"))]
                let davx5 = false;
                Ok((
                    (b.dav_settings(), b.store_on_security_keys(), davx5),
                    b.dav_offered(),
                    b.android_bridge(),
                    installed,
                    b.ios_bridge(),
                ))
            },
            |this, result: anyhow::Result<Loaded>, cx| {
                if let Ok(((settings, keys_only, davx5), offered, bridge, installed, ios)) = result
                {
                    this.dav_ui.keys_only = keys_only;
                    this.dav_ui.davx5 = davx5;
                    this.dav_ui.settings = settings;
                    this.dav_ui.offered = offered;
                    this.dav_ui.bridge = bridge;
                    this.dav_ui.installed = installed;
                    this.dav_ui.ios = ios;
                    this.dav_ui.loaded = true;
                }
                this.dav_ui.ios_state = ios::state();
                this.dav_ui.ios_shared = ios::store_shared();
                this.dav_ui.status = server::status();
                this.dav_ui.forbidden = crate::manage::policy::current().disable_dav_server;
                this.dav_ui.bridge_forbidden =
                    crate::manage::policy::current().disable_system_bridges;
                cx.notify();
            },
        );
    }

    /// Runs a change of the server's, then reads what it shows again.
    fn dav_change(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&Backend) -> anyhow::Result<()> + Send + 'static,
    ) {
        self.task(
            cx,
            move |b| change(&b),
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
                // The server takes the change in a moment.
                this.load_dav(cx);
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(400))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.dav_ui.status = server::status();
                        cx.notify();
                    });
                })
                .detach();
            },
        );
    }

    pub(super) fn dav_action(&mut self, action: DavAction, w: &mut Window, cx: &mut Context<Self>) {
        match action {
            DavAction::SetEnabled(on) => {
                if !on {
                    self.dav_ui.made = None;
                }
                self.dav_change(cx, move |b| b.set_dav_enabled(on));
            }
            DavAction::SetRefuseLocked(on) => {
                self.dav_change(cx, move |b| b.set_dav_refuse_locked(on));
            }
            DavAction::SetAppSharing(on) => {
                self.dav_change(cx, move |b| b.set_dav_app_sharing(on));
            }
            DavAction::SetServed(id, on) => {
                self.dav_change(cx, move |b| b.set_dav_served(&id, on));
            }
            DavAction::SavePort => {
                let text = self.dav_ui.port.text(cx);
                match text.trim().parse::<u16>() {
                    Ok(port) => self.dav_change(cx, move |b| b.set_dav_port(port)),
                    Err(_) => self.notice(t!("manage-dav-server-port"), true, cx),
                }
            }
            DavAction::NewAppReadOnly(on) => self.dav_ui.new_read_only = on,
            DavAction::AddApp => {
                let name = self.dav_ui.app_name.text(cx);
                let read_only = self.dav_ui.new_read_only;
                self.task(
                    cx,
                    move |b| b.add_dav_app(&name, read_only, Vec::new()),
                    |this, result, cx| {
                        match result {
                            Ok(made) => this.dav_ui.made = Some(made),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_dav(cx);
                    },
                );
                self.dav_ui
                    .app_name
                    .update(w, cx, |s, w, cx| s.set_value("", w, cx));
            }
            DavAction::RemoveApp(id) => {
                if self.dav_ui.made.as_ref().is_some_and(|(a, _)| a.id == id) {
                    self.dav_ui.made = None;
                }
                self.dav_change(cx, move |b| b.remove_dav_app(&id));
            }
            DavAction::CopyPassword => {
                if let Some((_, password)) = &self.dav_ui.made {
                    cx.write_to_clipboard(ClipboardItem::new_string(password.clone()));
                    self.notice(t!("dav-server-password-copied"), false, cx);
                }
            }
            DavAction::CopyAddress => {
                cx.write_to_clipboard(ClipboardItem::new_string(address(
                    self.dav_ui.settings.port,
                )));
                self.notice(t!("dav-server-address-copied"), false, cx);
            }
            DavAction::DismissPassword => {
                self.dav_ui.made = None;
                // The profile holds the password: it goes with it.
                if cfg!(target_os = "macos") {
                    self.task(
                        cx,
                        |b| {
                            b.forget_apple_profiles();
                            Ok(())
                        },
                        |_, _, _| {},
                    );
                }
            }
            DavAction::OpenDavx5 =>
            {
                #[cfg(target_os = "android")]
                if let Some((app, password)) = &self.dav_ui.made {
                    let port = self.dav_ui.settings.port;
                    if !crate::android::open_davx5(port, &app.user, password) {
                        self.notice(t!("dav-server-davx5-failed"), true, cx);
                    }
                }
            }
            DavAction::AppleProfile => {
                if let Some((app, password)) = self.dav_ui.made.clone() {
                    self.task(
                        cx,
                        move |b| b.write_apple_profile(&app, &password),
                        |this, result, cx| match result.and_then(|path| {
                            open::that_detached(&path).map_err(anyhow::Error::from)
                        }) {
                            Ok(()) => this.notice(t!("dav-server-apple-opened"), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        },
                    );
                }
            }
            DavAction::BridgeEnabled(on) => {
                self.dav_change(cx, move |b| b.set_android_bridge(on));
            }
            DavAction::BridgeCollection(id, target) => {
                self.dav_change(cx, move |b| b.set_android_bridge_collection(&id, target));
            }
            DavAction::IosEnabled(on) => {
                self.dav_change(cx, move |b| b.set_ios_bridge(on));
            }
            DavAction::IosCollection(id, target) => {
                self.dav_change(cx, move |b| b.set_ios_bridge_collection(&id, target));
            }
            DavAction::OpenIosSettings =>
            {
                #[cfg(target_os = "ios")]
                crate::ios::open_app_settings()
            }
            DavAction::EditApp(id) => {
                self.dav_ui.editing = (self.dav_ui.editing.as_deref() != Some(&id)).then_some(id);
            }
            DavAction::AppSeesAll(id, all) => {
                // Choosing begins with what's served now, so nothing goes.
                let chosen = if all {
                    Vec::new()
                } else {
                    self.dav_ui.settings.served.clone()
                };
                self.dav_change(cx, move |b| b.set_dav_app_collections(&id, chosen));
            }
            DavAction::AppSees(id, collection, on) => {
                let Some(app) = self.dav_ui.settings.apps.iter().find(|a| a.id == id) else {
                    return;
                };
                let mut chosen = app.collections.clone();
                chosen.retain(|c| *c != collection);
                if on {
                    chosen.push(collection);
                }
                if chosen.is_empty() {
                    self.notice(t!("dav-server-app-sees-something"), true, cx);
                } else {
                    self.dav_change(cx, move |b| b.set_dav_app_collections(&id, chosen));
                }
            }
        }
        cx.notify();
    }

    /// The page.
    pub(super) fn dav_server_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let ui = &self.dav_ui;
        let s = &ui.settings;
        let on = s.enabled && !ui.forbidden && !ui.keys_only;
        let small = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };

        // The server.
        let mut rows = Rows::new().row(self.switch_setting(
            t!("dav-server-enable"),
            if ui.forbidden {
                t!("dav-server-enable-policy")
            } else if ui.keys_only {
                t!("dav-server-security-keys")
            } else {
                t!("dav-server-enable-caption")
            },
            "dav-server-enable".into(),
            on,
            Action::Dav(DavAction::SetEnabled(!on)),
            cx,
        ));
        rows = self.shown_with(rows, on, t!("dav-server-enable"), |rows| {
            let state = match (&ui.status.port, &ui.status.error) {
                (_, Some(e)) => e.clone(),
                (Some(port), None) => t!("dav-server-serving", address = address(*port)),
                (None, None) => t!("dav-server-starting").to_owned(),
            };
            rows.row(self.setting_row(
                t!("dav-server-address"),
                &state,
                self.button(
                    "dav-server-copy-address",
                    t!("dav-server-copy"),
                    "copy",
                    Action::Dav(DavAction::CopyAddress),
                    false,
                    cx,
                ),
            ))
            .row(
                self.setting(
                    t!("dav-server-port"),
                    &t!("dav-server-port-caption", port = s.port),
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("dav-server-port")
                                .debug_selector(|| "dav-server-port".into())
                                .w(px(120.))
                                .child(field(Input::new(ui.port.shown(cx)), c, false)),
                        )
                        .child(self.button(
                            "dav-server-save-port",
                            t!("dav-server-change-port"),
                            "check",
                            Action::Dav(DavAction::SavePort),
                            false,
                            cx,
                        )),
                ),
            )
            .row(self.switch_setting(
                t!("dav-server-refuse-locked"),
                t!("dav-server-refuse-locked-caption"),
                "dav-server-refuse-locked".into(),
                s.refuse_locked,
                Action::Dav(DavAction::SetRefuseLocked(!s.refuse_locked)),
                cx,
            ))
            .row(self.switch_setting(
                t!("dav-server-app-sharing"),
                t!("dav-server-app-sharing-caption"),
                "dav-server-app-sharing".into(),
                s.app_sharing,
                Action::Dav(DavAction::SetAppSharing(!s.app_sharing)),
                cx,
            ))
        });
        let mut page = self
            .settings_column()
            .id("dav-server-page")
            .debug_selector(|| "dav-server-page".into());
        if server::AVAILABLE {
            page = page.child(self.settings_group(t!("dav-server-title"), rows));
        }
        if bridge::AVAILABLE {
            page = page.child(self.bridge_group(cx));
        }
        if ios::AVAILABLE {
            page = page.child(self.ios_group(cx));
        }
        if !on || !server::AVAILABLE {
            return page.into_any_element();
        }

        // What's served.
        let mut served = Rows::new();
        if ui.offered.is_empty() && ui.loaded {
            served = served.row(small(t!("dav-server-nothing-to-serve").to_owned()));
        }
        for o in &ui.offered {
            let what = match o.holds {
                Holds::Calendar => t!("dav-server-holds-calendar"),
                Holds::Tasks => t!("dav-server-holds-tasks"),
                Holds::Notes => t!("dav-server-holds-notes"),
                Holds::Contacts => t!("dav-server-holds-contacts"),
            };
            let mut caption = format!("{what} · {}", o.place);
            if o.sealed {
                caption.push_str(" — ");
                caption.push_str(t!("dav-server-sealed"));
            }
            if !o.writable {
                caption.push_str(" — ");
                caption.push_str(t!("dav-server-read-only-collection"));
            }
            let chosen = s.served.contains(&o.id);
            served = served.row(self.switch_setting(
                &o.name,
                &caption,
                format!("dav-server-serve-{}", o.id),
                chosen,
                Action::Dav(DavAction::SetServed(o.id.clone(), !chosen)),
                cx,
            ));
        }
        page = page.child(self.settings_group(t!("dav-server-collections"), served));

        // Apps.
        let mut apps = Rows::new();
        if let Some((app, password)) = &ui.made {
            apps = apps.row(
                div()
                    .id("dav-server-made")
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(c.accent))
                    .child(self.setting_label(
                        &t!("dav-server-made", name = app.name.as_str()),
                        t!("dav-server-made-caption"),
                    ))
                    .child(small(t!(
                        "dav-server-made-address",
                        address = address(s.port)
                    )))
                    .child(small(t!("dav-server-made-user", user = app.user.as_str())))
                    .child(
                        div()
                            .id("dav-server-password")
                            .debug_selector(|| "dav-server-password".into())
                            .font_family("monospace")
                            .text_size(c.ts(14.))
                            .child(password.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(self.button(
                                "dav-server-copy-password",
                                t!("dav-server-copy-password"),
                                "copy",
                                Action::Dav(DavAction::CopyPassword),
                                true,
                                cx,
                            ))
                            .when(ui.davx5, |d| {
                                d.child(self.button(
                                    "dav-server-davx5",
                                    t!("dav-server-davx5-setup"),
                                    "external",
                                    Action::Dav(DavAction::OpenDavx5),
                                    false,
                                    cx,
                                ))
                            })
                            .when(cfg!(target_os = "macos"), |d| {
                                d.child(self.button(
                                    "dav-server-apple-profile",
                                    t!("dav-server-apple-setup"),
                                    "calendar",
                                    Action::Dav(DavAction::AppleProfile),
                                    false,
                                    cx,
                                ))
                            })
                            .child(self.button(
                                "dav-server-dismiss-password",
                                t!("dav-server-done"),
                                "check",
                                Action::Dav(DavAction::DismissPassword),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        for app in &s.apps {
            let caption = if app.read_only {
                t!("dav-server-app-read-only", user = app.user.as_str())
            } else {
                t!("dav-server-app-read-write", user = app.user.as_str())
            };
            let sees = if app.collections.is_empty() && app.withheld.is_empty() {
                t!("dav-server-app-sees-all").to_owned()
            } else {
                let n = s.served.iter().filter(|id| app.sees(id)).count();
                t!("dav-server-app-sees-some", n = n)
            };
            apps = apps.row(
                self.setting_row(
                    &app.name,
                    &format!("{caption} · {sees}"),
                    div()
                        .flex()
                        .gap_2()
                        .child(self.button(
                            format!("dav-server-edit-{}", app.id),
                            t!("dav-server-choose-collections"),
                            "list",
                            Action::Dav(DavAction::EditApp(app.id.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("dav-server-revoke-{}", app.id),
                            t!("dav-server-revoke"),
                            "close",
                            Action::Dav(DavAction::RemoveApp(app.id.clone())),
                            false,
                            cx,
                        )),
                ),
            );
            if ui.editing.as_deref() == Some(&app.id) {
                let all = app.collections.is_empty();
                let mut choose = div()
                    .id(SharedString::from(format!("dav-server-choose-{}", app.id)))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pl_4()
                    .child(self.switch_setting(
                        t!("dav-server-app-sees-all"),
                        t!("dav-server-app-sees-all-caption"),
                        format!("dav-server-sees-all-{}", app.id),
                        all,
                        Action::Dav(DavAction::AppSeesAll(app.id.clone(), !all)),
                        cx,
                    ));
                if !all {
                    for o in ui.offered.iter().filter(|o| s.served.contains(&o.id)) {
                        let on = app.sees(&o.id);
                        let place = if on && app.read_only_in.contains(&o.id) {
                            format!("{} · {}", o.place, t!("dav-server-shared-read-only"))
                        } else {
                            o.place.clone()
                        };
                        choose = choose.child(self.switch_setting(
                            &o.name,
                            &place,
                            format!("dav-server-sees-{}-{}", app.id, o.id),
                            on,
                            Action::Dav(DavAction::AppSees(app.id.clone(), o.id.clone(), !on)),
                            cx,
                        ));
                    }
                }
                apps = apps.row(choose);
            }
        }
        apps = apps
            .row(
                self.setting(
                    t!("dav-server-add-app"),
                    t!("dav-server-add-app-caption"),
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("dav-server-app-name")
                                .debug_selector(|| "dav-server-app-name".into())
                                .flex_1()
                                .max_w(px(280.))
                                .child(field(Input::new(ui.app_name.shown(cx)), c, false)),
                        )
                        .child(self.button(
                            "dav-server-add",
                            t!("dav-server-add"),
                            "plus",
                            Action::Dav(DavAction::AddApp),
                            true,
                            cx,
                        )),
                ),
            )
            .row(self.switch_setting(
                t!("dav-server-new-read-only"),
                t!("dav-server-new-read-only-caption"),
                "dav-server-new-read-only".into(),
                ui.new_read_only,
                Action::Dav(DavAction::NewAppReadOnly(!ui.new_read_only)),
                cx,
            ));
        page.child(self.settings_group(t!("dav-server-apps"), apps))
            .into_any_element()
    }

    /// The phone's own apps (Android): on or off, and where each
    /// collection goes there.
    fn bridge_group(&self, cx: &Context<Self>) -> Div {
        let ui = &self.dav_ui;
        let on = ui.bridge.enabled && !ui.bridge_forbidden && !ui.keys_only;
        let mut rows = Rows::new().row(self.switch_setting(
            t!("dav-server-phone-enable"),
            if ui.bridge_forbidden {
                t!("dav-server-enable-policy")
            } else if ui.keys_only {
                t!("dav-server-security-keys")
            } else {
                t!("dav-server-phone-enable-caption")
            },
            "dav-server-phone-enable".into(),
            on,
            Action::Dav(DavAction::BridgeEnabled(!on)),
            cx,
        ));
        rows = self.shown_with(rows, on, t!("dav-server-phone-enable"), |mut rows| {
            let target_name = |t: Target| match t {
                Target::Calendar => t!("dav-server-target-calendar"),
                Target::Contacts => t!("dav-server-target-contacts"),
                Target::OpenTasks => t!("dav-server-target-open-tasks"),
                Target::TasksOrg => t!("dav-server-target-tasks-org"),
                Target::Jtx => t!("dav-server-target-jtx"),
            };
            for o in &ui.offered {
                let chosen = ui.bridge.chosen.get(&o.id).copied();
                let offered: Vec<Target> = match o.holds {
                    Holds::Calendar => vec![Target::Calendar],
                    Holds::Contacts => vec![Target::Contacts],
                    Holds::Tasks => Target::TASK_APPS
                        .into_iter()
                        .filter(|t| ui.installed.contains(t))
                        .collect(),
                    Holds::Notes => vec![Target::Jtx]
                        .into_iter()
                        .filter(|t| ui.installed.contains(t))
                        .collect(),
                };
                let mut caption = o.place.clone();
                if o.sealed {
                    caption.push_str(" — ");
                    caption.push_str(t!("dav-server-phone-sealed"));
                }
                let row = match offered.as_slice() {
                    [] => self.setting(
                        &o.name,
                        &caption,
                        div().child(if o.holds == Holds::Notes {
                            t!("dav-server-phone-needs-jtx")
                        } else {
                            t!("dav-server-phone-needs-task-app")
                        }),
                    ),
                    [only] => self.switch_setting(
                        &o.name,
                        &caption,
                        format!("dav-server-phone-{}", o.id),
                        chosen.is_some(),
                        Action::Dav(DavAction::BridgeCollection(
                            o.id.clone(),
                            chosen.is_none().then_some(*only),
                        )),
                        cx,
                    ),
                    several => {
                        let mut options = vec![(
                            t!("dav-server-phone-off").to_owned(),
                            Action::Dav(DavAction::BridgeCollection(o.id.clone(), None)),
                            chosen.is_none(),
                        )];
                        options.extend(several.iter().map(|t| {
                            (
                                target_name(*t).to_owned(),
                                Action::Dav(DavAction::BridgeCollection(o.id.clone(), Some(*t))),
                                chosen == Some(*t),
                            )
                        }));
                        self.setting(
                            &o.name,
                            &caption,
                            self.segmented(&format!("dav-server-phone-{}", o.id), options, cx),
                        )
                    }
                };
                rows = rows.row(row);
            }
            rows
        });
        self.settings_group(t!("dav-server-phone-title"), rows)
    }

    /// The iPhone's own apps: on or off, and where each collection goes
    /// there, or why iOS doesn't allow it.
    fn ios_group(&self, cx: &Context<Self>) -> Div {
        let ui = &self.dav_ui;
        let on = ui.ios.enabled && !ui.bridge_forbidden && !ui.keys_only;
        let mut rows = Rows::new().row(self.switch_setting(
            t!("dav-server-iphone-enable"),
            if ui.bridge_forbidden {
                t!("dav-server-enable-policy")
            } else if ui.keys_only {
                t!("dav-server-security-keys")
            } else {
                t!("dav-server-iphone-enable-caption")
            },
            "dav-server-iphone-enable".into(),
            on,
            Action::Dav(DavAction::IosEnabled(!on)),
            cx,
        ));
        rows = self.shown_with(rows, on, t!("dav-server-iphone-enable"), |mut rows| {
            let state = &ui.ios_state;
            if !state.known {
                return rows.row(self.setting_label(
                    t!("dav-server-iphone-waiting"),
                    t!("dav-server-iphone-waiting-caption"),
                ));
            }
            rows = rows.row(self.setting_label(
                t!("dav-server-iphone-later"),
                t!("dav-server-iphone-later-caption"),
            ));
            if !state.denied.is_empty() {
                rows = rows.row(self.setting_row(
                    t!("dav-server-iphone-denied"),
                    t!("dav-server-iphone-denied-caption"),
                    self.button(
                        "dav-server-iphone-settings",
                        t!("dav-server-iphone-open-settings"),
                        "external",
                        Action::Dav(DavAction::OpenIosSettings),
                        false,
                        cx,
                    ),
                ));
            }
            let reason = |why: Unavailable| match why {
                Unavailable::OldIos => t!("dav-server-iphone-old-ios"),
                Unavailable::Encrypted => t!("dav-server-iphone-encrypted"),
                Unavailable::ICloudContacts => t!("dav-server-iphone-icloud-contacts"),
                Unavailable::ICloudCalendars => t!("dav-server-iphone-icloud-calendars"),
                Unavailable::ICloudReminders => t!("dav-server-iphone-icloud-reminders"),
                Unavailable::Denied => t!("dav-server-iphone-not-allowed"),
            };
            let target_name = |t: ios::Target| match t {
                ios::Target::Calendar => t!("dav-server-target-calendar"),
                ios::Target::Reminders => t!("dav-server-target-reminders"),
                ios::Target::Contacts => t!("dav-server-target-contacts"),
                ios::Target::ContactsCopy => t!("dav-server-target-contacts-copy"),
            };
            for o in &ui.offered {
                let targets = ios::Target::for_holds(o.holds);
                if targets.is_empty() {
                    continue;
                }
                let chosen = ui.ios.chosen.get(&o.id).copied();
                let offered: Vec<ios::Target> = targets
                    .iter()
                    .copied()
                    .filter(|t| Some(*t) == chosen || t.unavailable(state, ui.ios_shared).is_none())
                    .collect();
                let mut caption = o.place.clone();
                if o.holds == Holds::Contacts {
                    caption.push_str(" — ");
                    caption.push_str(t!("dav-server-iphone-contacts-caption"));
                }
                if o.sealed {
                    caption.push_str(" — ");
                    caption.push_str(t!("dav-server-phone-sealed"));
                }
                let row = match offered.as_slice() {
                    [] => {
                        let why = targets
                            .iter()
                            .filter_map(|t| t.unavailable(state, ui.ios_shared))
                            .map(reason)
                            .collect::<Vec<_>>()
                            .join(" ");
                        self.setting(&o.name, &caption, div().child(why))
                    }
                    [only] if targets.len() == 1 => self.switch_setting(
                        &o.name,
                        &caption,
                        format!("dav-server-iphone-{}", o.id),
                        chosen.is_some(),
                        Action::Dav(DavAction::IosCollection(
                            o.id.clone(),
                            chosen.is_none().then_some(*only),
                        )),
                        cx,
                    ),
                    several => {
                        let mut options = vec![(
                            t!("dav-server-phone-off").to_owned(),
                            Action::Dav(DavAction::IosCollection(o.id.clone(), None)),
                            chosen.is_none(),
                        )];
                        options.extend(several.iter().map(|t| {
                            (
                                target_name(*t).to_owned(),
                                Action::Dav(DavAction::IosCollection(o.id.clone(), Some(*t))),
                                chosen == Some(*t),
                            )
                        }));
                        // What isn't offered says why.
                        let why: Vec<&str> = targets
                            .iter()
                            .filter(|t| !several.contains(t))
                            .filter_map(|t| t.unavailable(state, ui.ios_shared))
                            .map(reason)
                            .collect();
                        if !why.is_empty() {
                            caption.push_str(" — ");
                            caption.push_str(&why.join(" "));
                        }
                        self.setting(
                            &o.name,
                            &caption,
                            self.segmented(&format!("dav-server-iphone-{}", o.id), options, cx),
                        )
                    }
                };
                rows = rows.row(row);
            }
            rows
        });
        self.settings_group(t!("dav-server-iphone-title"), rows)
    }
}
