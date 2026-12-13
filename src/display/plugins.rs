//! Plugins in the window (`manage::plugins`). Settings → Plugins lists
//! those installed with what each asks for, allows each on this device,
//! keeps it to some accounts, takes its settings, installs packages and
//! removes them. The reader's side panel has a tab for each allowed plugin
//! with a panel (a card under the message on phones); messages' rows show
//! their badges; the composer's toolbar their buttons (`ComposerButtons`,
//! run by the composer itself).
//!
//! A plugin runs off the window's thread. What it drew is kept per plugin
//! for the message it drew it for, badges per message, so drawing reads
//! only memory.
use super::*;
use crate::manage::plugins::{self, Ask, Grant, Permission, Plugin, ui as pui};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// How long a message stays open before a plugin is asked to draw for it:
/// arrowing through the list asks only about the one it stops at.
const SETTLE: Duration = Duration::from_millis(150);
/// The most messages whose badges are remembered.
const MAX_BADGES_KEPT: usize = 4000;
/// The side panel's tab shown: a plugin's id, else the contact's.
const TAB_PREFERENCE: &str = "side_panel_tab";

/// The composer buttons of the plugins allowed: (plugin id, button).
#[derive(Clone, Default)]
pub(super) struct ComposerButtons(pub(super) Rc<Vec<(String, plugins::ComposerButton)>>);
impl Global for ComposerButtons {}

/// A text field a plugin's panel asked for.
enum Field {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
}

impl Field {
    fn text(&self, cx: &App) -> String {
        match self {
            Self::Line(f) => f.read(cx).value().to_string(),
            Self::Area(f) => f.read(cx).value().to_string(),
        }
    }
}

/// The open message's body, as the reader has it, for a plugin reading
/// its text.
enum Shown {
    Nothing,
    Plain(String),
    Html(String),
}

impl Shown {
    fn text(self) -> Option<String> {
        match self {
            Self::Nothing => None,
            Self::Plain(text) => Some(text),
            Self::Html(html) => Some(crate::manage::translate::text::html_text(
                &html,
                256 << 10,
                |_| crate::manage::translate::text::Visit::Read,
            )),
        }
    }
}

/// One plugin's panel.
#[derive(Default)]
struct PanelState {
    /// The message it was drawn for.
    for_message: String,
    /// The message it's being drawn for.
    loading: Option<String>,
    panel: Option<pui::Panel>,
    error: Option<String>,
    /// Its inputs' fields, made as first drawn (with the window).
    fields: RefCell<HashMap<String, Field>>,
    /// Its selects' choices, as changed.
    choices: HashMap<String, String>,
    /// A button's press is being answered.
    pressing: bool,
    /// It was drawn with the message's text, or doesn't read it: a panel
    /// drawn before the reader had the text is drawn again once it has.
    with_text: bool,
    /// Raised for each reading: an answer to an older one is dropped.
    generation: u64,
}

impl PanelState {
    fn forget_drawing(&mut self) {
        self.panel = None;
        self.error = None;
        self.fields.borrow_mut().clear();
        self.choices.clear();
    }
}

/// The settings of one plugin being edited.
struct Editing {
    id: String,
    fields: Vec<(String, Entity<InputState>)>,
}

/// What the window knows of plugins.
#[derive(Default)]
pub(super) struct PluginView {
    pub(super) installed: Vec<Plugin>,
    problems: Vec<(String, String)>,
    /// Allowed, as they are now.
    grants: HashMap<String, Grant>,
    /// Allowed once, since updated or asking for more.
    changed: HashSet<String>,
    settings: HashMap<String, plugins::SettingValues>,
    loaded: bool,
    dir: std::path::PathBuf,
    editing: Option<Editing>,
    /// The side panel's tab: a plugin's id, else the contact's.
    pub(super) tab: Option<String>,
    panels: HashMap<String, PanelState>,
    /// Badges by message id; messages asked about, answered or not.
    badges: HashMap<String, Vec<pui::Badge>>,
    asked: HashSet<String>,
    queue: Vec<String>,
    badging: bool,
    /// Installing or removing.
    busy: bool,
}

impl PluginView {
    pub(super) fn new(store: &crate::manage::store::Store) -> Self {
        Self {
            tab: store.preference(TAB_PREFERENCE).filter(|t| !t.is_empty()),
            ..Self::default()
        }
    }
    fn plugin(&self, id: &str) -> Option<&Plugin> {
        self.installed.iter().find(|p| p.id == id)
    }
    /// The plugins allowed that draw a panel, by name.
    pub(super) fn panel_plugins(&self) -> impl Iterator<Item = &Plugin> {
        self.installed
            .iter()
            .filter(|p| p.panel.is_some() && self.grants.contains_key(&p.id))
    }
    fn covers(&self, id: &str, account: &str) -> bool {
        self.grants.get(id).is_some_and(|g| g.covers(account))
    }
    /// The plugin tab shown, while it's one allowed.
    pub(super) fn shown_tab(&self) -> Option<&Plugin> {
        let tab = self.tab.as_deref()?;
        self.panel_plugins().find(|p| p.id == tab)
    }
}

/// What plugins' settings, panels and buttons do.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum PluginAction {
    Refresh,
    /// Asks for a package and installs it.
    Install,
    /// Shows the plugins' folder in the file manager (made if missing).
    Reveal,
    /// Allows a plugin as it is now, or stops allowing it.
    Allow(String, bool),
    /// Gives a plugin an account's mail, or stops.
    Account(String, String, bool),
    EditSettings(String),
    SaveSettings,
    CancelSettings,
    /// Removes a plugin with what it kept (once confirmed).
    Remove(String),
    /// Shows a tab of the side panel: a plugin's, else the contact's.
    Tab(Option<String>),
    /// A button of a plugin's panel: (plugin, action).
    Press(String, String),
    /// A choice of a plugin's select: (plugin, select, value).
    Choose(String, String, String),
    /// A plugin's link.
    Open(String),
    /// Turns a permission or host of a plugin on or off.
    Permit(String, Ask, bool),
    /// Grants what a plugin asked for after a press (once confirmed).
    Grant(String, Vec<Ask>),
    /// Asks a plugin to draw its panel again.
    Retry(String),
}

/// A tone's colors: (text, fill).
fn tone_colors(tone: pui::Tone, c: Colors) -> (u32, Rgba) {
    let tint = |color: u32, alpha: u32| rgba((color << 8) | alpha);
    match tone {
        pui::Tone::Neutral => (c.muted, tint(c.border, 0x99)),
        pui::Tone::Info => (c.accent, tint(c.accent, 0x1f)),
        pui::Tone::Success => (c.success, tint(c.success, 0x1f)),
        pui::Tone::Warning => (c.warning, tint(c.warning, 0x24)),
        pui::Tone::Danger => (c.danger, tint(c.danger, 0x1a)),
    }
}

/// A permission or host in words, with its icon.
fn ask_text(ask: &Ask) -> (&'static str, String) {
    let text = |s: &'static str| s.to_owned();
    match ask {
        Ask::Permission(Permission::MessageText) => ("file-text", text(t!("plugins-reads-text"))),
        Ask::Permission(Permission::DraftRead) => ("compose", text(t!("plugins-reads-draft"))),
        Ask::Permission(Permission::MessageMark) => ("mail-open", text(t!("plugins-writes-mark"))),
        Ask::Permission(Permission::MessageStar) => ("star", text(t!("plugins-writes-star"))),
        Ask::Permission(Permission::MessageLabel) => ("tag", text(t!("plugins-writes-label"))),
        Ask::Permission(Permission::MessageNote) => {
            ("sticky-note", text(t!("plugins-writes-note")))
        }
        Ask::Permission(Permission::DraftWrite) => ("pencil", text(t!("plugins-writes-compose"))),
        Ask::Host(host) => ("globe", t!("plugins-connects-to", hosts = host.clone())),
    }
}

/// What a plugin adds, in words.
fn slots_text(p: &Plugin) -> String {
    let mut parts: Vec<String> = Vec::new();
    if p.panel.is_some() {
        parts.push(t!("plugins-adds-panel").to_owned());
    }
    if p.badges {
        parts.push(t!("plugins-adds-badges").to_owned());
    }
    if !p.composer.is_empty() {
        parts.push(t!("plugins-adds-buttons", count = p.composer.len()));
    }
    if !p.rules.is_empty() {
        parts.push(t!("plugins-adds-rules", count = p.rules.len()));
    }
    t!("plugins-adds", slots = parts.join(", "))
}

/// Opens `url` (http or https) in the browser.
pub(super) fn open_web(url: &str, cx: &mut App) {
    if !pui::openable(url) {
        return;
    }
    // GPUI's `open_url` does nothing on Android.
    #[cfg(target_os = "android")]
    {
        let _ = cx;
        let _ = crate::android::open_url(url);
    }
    #[cfg(not(target_os = "android"))]
    cx.open_url(url);
}

impl MailApp {
    /// Reads the plugins installed and which are allowed, off the window's
    /// thread.
    pub(super) fn load_plugins(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| {
                let dir = plugins::dir_for(&b.store);
                let (installed, problems) = plugins::installed(&dir);
                // Turned off by policy: listed, none allowed.
                let all = if plugins::turned_off() {
                    BTreeMap::new()
                } else {
                    plugins::grants(&b.store)
                };
                let mut grants = HashMap::new();
                let mut changed = HashSet::new();
                let mut settings = HashMap::new();
                for p in &installed {
                    match all.get(&p.id) {
                        Some(g) if g.digest == p.digest() => {
                            grants.insert(p.id.clone(), g.clone());
                        }
                        Some(_) => {
                            changed.insert(p.id.clone());
                        }
                        None => {}
                    }
                    settings.insert(p.id.clone(), plugins::settings(&b.store, &p.id));
                }
                Ok((dir, installed, problems, grants, changed, settings))
            },
            |this, result, cx| {
                let Ok((dir, installed, problems, grants, changed, settings)) = result else {
                    return;
                };
                let view = &mut this.plugins;
                view.dir = dir;
                view.installed = installed;
                view.problems = problems;
                view.grants = grants;
                view.changed = changed;
                view.settings = settings;
                view.loaded = true;
                // Drawn again as they're allowed now.
                view.badges.clear();
                view.asked.clear();
                view.queue.clear();
                let allowed: HashSet<String> = view.panel_plugins().map(|p| p.id.clone()).collect();
                view.panels.retain(|id, _| allowed.contains(id));
                for state in view.panels.values_mut() {
                    state.for_message.clear();
                    state.loading = None;
                    state.generation += 1;
                }
                let buttons: Vec<(String, plugins::ComposerButton)> = view
                    .installed
                    .iter()
                    .filter(|p| view.grants.contains_key(&p.id))
                    .flat_map(|p| p.composer.iter().map(|b| (p.id.clone(), b.clone())))
                    .collect();
                cx.set_global(ComposerButtons(Rc::new(buttons)));
                for composer in &this.composers {
                    composer.update(cx, |_, cx| cx.notify());
                }
                cx.notify();
            },
        );
    }

    pub(super) fn plugin_action(
        &mut self,
        action: PluginAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PluginAction::Refresh => self.load_plugins(cx),
            PluginAction::Install => self.install_plugin(cx),
            PluginAction::Reveal => {
                self.task(
                    cx,
                    |b| {
                        let dir = plugins::dir_for(&b.store);
                        if std::fs::symlink_metadata(&dir).is_err() {
                            crate::manage::paths::create_private(&dir)?;
                        }
                        Ok(dir)
                    },
                    |this, result, cx| match result {
                        Ok(dir) => cx.reveal_path(&dir),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            PluginAction::Allow(id, on) => {
                let Some(p) = self.plugins.plugin(&id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| {
                        if on {
                            plugins::allow(&b.store, &p)
                        } else {
                            plugins::revoke(&b.store, &p.id)
                        }
                    },
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.load_plugins(cx);
                    },
                );
            }
            PluginAction::Account(id, account, on) => {
                let every: BTreeSet<String> = self.accounts.iter().map(|a| a.id.clone()).collect();
                let Some(grant) = self.plugins.grants.get(&id) else {
                    return;
                };
                let mut kept = grant.accounts.clone().unwrap_or_else(|| every.clone());
                if on {
                    kept.insert(account);
                } else {
                    kept.remove(&account);
                }
                let kept = (!every.is_subset(&kept)).then_some(kept);
                self.task(
                    cx,
                    move |b| plugins::set_accounts(&b.store, &id, kept),
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.load_plugins(cx);
                    },
                );
            }
            PluginAction::EditSettings(id) => {
                let Some(p) = self.plugins.plugin(&id) else {
                    return;
                };
                let kept = self.plugins.settings.get(&id).cloned().unwrap_or_default();
                let fields = p
                    .settings
                    .iter()
                    .map(|s| {
                        let placeholder = if s.secret && kept.secrets.contains(&s.key) {
                            t!("plugins-secret-saved").to_owned()
                        } else {
                            s.placeholder.clone().unwrap_or_default()
                        };
                        let made = input(&placeholder, s.secret, w, cx);
                        if !s.secret
                            && let Some(v) = kept.values.get(&s.key)
                        {
                            made.update(cx, |f, cx| f.set_value(v.clone(), w, cx));
                        }
                        (s.key.clone(), made)
                    })
                    .collect();
                self.plugins.editing = Some(Editing { id, fields });
            }
            PluginAction::CancelSettings => self.plugins.editing = None,
            PluginAction::SaveSettings => {
                let Some(editing) = self.plugins.editing.take() else {
                    return;
                };
                let Some(p) = self.plugins.plugin(&editing.id).cloned() else {
                    return;
                };
                let values: Vec<(String, bool, String)> = editing
                    .fields
                    .iter()
                    .filter_map(|(key, made)| {
                        let secret = p.settings.iter().find(|s| &s.key == key)?.secret;
                        Some((key.clone(), secret, made.read(cx).value().to_string()))
                    })
                    .collect();
                self.task(
                    cx,
                    move |b| {
                        for (key, secret, value) in values {
                            // A secret left empty keeps the one saved.
                            if secret && value.trim().is_empty() {
                                continue;
                            }
                            plugins::save_setting(&b.store, &p, &key, Some(&value))?;
                        }
                        Ok(())
                    },
                    |this, result, cx| {
                        match result {
                            Ok(()) => this.notice(t!("plugins-settings-saved"), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_plugins(cx);
                    },
                );
            }
            PluginAction::Remove(id) => {
                self.plugins.busy = true;
                self.task(
                    cx,
                    move |b| plugins::remove(&b.store, &id),
                    |this, result, cx| {
                        this.plugins.busy = false;
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.load_plugins(cx);
                    },
                );
            }
            PluginAction::Tab(tab) => {
                self.plugins.tab = tab.clone();
                self.backend
                    .store
                    .set_preference_soon(TAB_PREFERENCE, tab.as_deref().unwrap_or(""));
            }
            PluginAction::Press(id, action) => self.press_plugin(id, action, cx),
            PluginAction::Choose(id, select, value) => {
                if let Some(state) = self.plugins.panels.get_mut(&id) {
                    state.choices.insert(select, value);
                }
            }
            PluginAction::Open(url) => open_web(&url, cx),
            PluginAction::Permit(id, ask, on) => {
                let Some(p) = self.plugins.plugin(&id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| plugins::set_choice(&b.store, &p, &ask, on),
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.load_plugins(cx);
                    },
                );
            }
            PluginAction::Grant(id, asks) => {
                let Some(p) = self.plugins.plugin(&id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| {
                        for ask in &asks {
                            plugins::set_choice(&b.store, &p, ask, true)?;
                        }
                        Ok(())
                    },
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.load_plugins(cx);
                    },
                );
            }
            PluginAction::Retry(id) => {
                if let Some(state) = self.plugins.panels.get_mut(&id) {
                    state.for_message.clear();
                    state.loading = None;
                    state.generation += 1;
                }
            }
        }
        cx.notify();
    }

    fn install_plugin(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("plugins-install").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.plugins.busy = true;
                this.task(
                    cx,
                    move |b| plugins::install_package(&b.store, &path),
                    |this, result, cx| {
                        this.plugins.busy = false;
                        match result {
                            Ok(p) => this.notice(
                                t!("plugins-installed", name = p.name.clone()),
                                false,
                                cx,
                            ),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_plugins(cx);
                    },
                );
            });
        })
        .detach();
    }

    /// Has plugin `id` draw its panel for `m` after this frame, unless it
    /// has or is. Called while drawing.
    pub(super) fn request_plugin_panel(&self, id: &str, m: &Mail, cx: &mut Context<Self>) {
        let has_text = m.body.is_some() || m.html.is_some();
        let stale = self.plugins.panels.get(id).is_none_or(|s| {
            let loading = s.loading.as_deref() == Some(m.id.as_str());
            (s.for_message != m.id && !loading)
                || (s.for_message == m.id && !loading && !s.pressing && !s.with_text && has_text)
        });
        if !stale {
            return;
        }
        let (id, open) = (id.to_owned(), m.id.clone());
        let view = cx.entity().downgrade();
        cx.defer(move |cx| {
            let _ = view.update(cx, |this, cx| this.read_plugin_panel(id, open, cx));
        });
    }

    fn read_plugin_panel(&mut self, id: String, open: String, cx: &mut Context<Self>) {
        let state = self.plugins.panels.entry(id.clone()).or_default();
        let redraw = state.for_message == open && !state.with_text;
        if (state.for_message == open && !redraw) || state.loading.as_deref() == Some(open.as_str())
        {
            return;
        }
        if state.for_message != open {
            state.forget_drawing();
        }
        state.generation += 1;
        let generation = state.generation;
        state.loading = Some(open);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = this.update(cx, |this, cx| this.run_panel(id, generation, None, cx));
        })
        .detach();
    }

    /// The open message as a plugin is handed it, without its body; and
    /// where the plugin reads its text, the body as the reader has it
    /// (decrypted, or just downloaded), made text off the window's thread
    /// (`Shown::text`).
    fn open_for_plugin(&self, p: &Plugin, open: &str) -> Option<(Account, Mail, Shown)> {
        let m = self.selected_ref().filter(|m| m.id == open)?;
        let account = self.account_of(m)?;
        let reads = self
            .plugins
            .grants
            .get(&p.id)
            .is_some_and(|g| g.access(p).has(Permission::MessageText));
        let shown = if !reads {
            Shown::Nothing
        } else if let Some(body) = m.body.as_deref().filter(|b| !b.trim().is_empty()) {
            Shown::Plain(body.to_owned())
        } else if let Some(html) = m.html.as_deref() {
            Shown::Html(html.to_owned())
        } else {
            Shown::Nothing
        };
        let mut light = m.clone();
        light.body = Default::default();
        light.html = Default::default();
        Some((account, light, shown))
    }

    /// Asks plugin `id` to draw its panel (or answer a press) for the
    /// message open, unless asking `generation` was overtaken.
    fn run_panel(
        &mut self,
        id: String,
        generation: u64,
        press: Option<(String, BTreeMap<String, String>)>,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.plugins.panels.get(&id) else {
            return;
        };
        if state.generation != generation {
            return;
        }
        let open = match &press {
            Some(_) => state.for_message.clone(),
            None => state.loading.clone().unwrap_or_default(),
        };
        let Some(p) = self.plugins.plugin(&id).cloned() else {
            return;
        };
        let Some((account, mail, shown)) = self.open_for_plugin(&p, &open) else {
            if let Some(state) = self.plugins.panels.get_mut(&id) {
                state.loading = None;
                state.pressing = false;
            }
            return;
        };
        if !self.plugins.covers(&id, &account.id) {
            if let Some(state) = self.plugins.panels.get_mut(&id) {
                state.for_message = open;
                state.loading = None;
                state.forget_drawing();
                state.error = Some(t!("plugins-not-for-account", name = p.name.clone()));
            }
            return;
        }
        let pressed = press.is_some();
        let backend = self.backend.clone();
        let task = cx.background_executor().spawn(async move {
            let text = shown.text();
            let event = match press {
                Some((action, values)) => plugins::Event::Action {
                    account: account.clone(),
                    mail: mail.clone(),
                    text,
                    action,
                    values,
                },
                None => plugins::Event::Panel {
                    account: account.clone(),
                    mail: mail.clone(),
                    text,
                },
            };
            let answer = plugins::run(&backend, &id, event).map(|response| {
                // A press's changes are made before the panel shows its answer.
                let applied = (pressed && !response.actions.is_empty())
                    .then(|| plugins::apply(&backend, &account, &mail, &response.actions));
                (response, applied)
            });
            (id, answer)
        });
        cx.spawn(async move |this, cx| {
            let (id, answer) = task.await;
            let _ = this.update(cx, |this, cx| {
                this.plugin_answered(id, answer, generation, open, cx);
            });
        })
        .detach();
    }

    fn plugin_answered(
        &mut self,
        id: String,
        answer: anyhow::Result<(plugins::Response, Option<anyhow::Result<()>>)>,
        generation: u64,
        open: String,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.plugins.panels.get_mut(&id) else {
            return;
        };
        if state.generation != generation {
            return;
        }
        state.loading = None;
        state.pressing = false;
        state.for_message = open.clone();
        let reads = self
            .plugins
            .plugin(&id)
            .zip(self.plugins.grants.get(&id))
            .is_some_and(|(p, g)| g.access(p).has(Permission::MessageText));
        let Some(state) = self.plugins.panels.get_mut(&id) else {
            return;
        };
        let (response, applied) = match answer {
            Ok(answer) => answer,
            Err(e) => {
                // Not tried again by itself: Try Again does.
                state.with_text = true;
                state.error = Some(format!("{e:#}"));
                cx.notify();
                return;
            }
        };
        state.error = None;
        state.with_text = response.had_text || !reads;
        if let Some(panel) = response.panel {
            state.fields.borrow_mut().clear();
            state.choices.clear();
            state.panel = Some(panel);
        }
        if let Some(url) = &response.open {
            open_web(url, cx);
        }
        if !response.ask.is_empty() {
            self.ask_plugin_permissions(id.clone(), response.ask.clone(), cx);
        }
        match applied {
            Some(Err(e)) => self.notice(format!("{e:#}"), true, cx),
            Some(Ok(())) => {
                if let Some(notice) = response.notice {
                    self.notice(notice, false, cx);
                }
                self.plugins.asked.remove(&open);
                self.plugins.badges.remove(&open);
                self.reload_cached(cx);
                self.refresh_counts(cx);
            }
            None => {
                if let Some(notice) = response.notice {
                    self.notice(notice, false, cx);
                }
            }
        }
        cx.notify();
    }

    /// A button of plugin `id`'s panel was pressed: sends it the action
    /// and what its inputs and selects say.
    fn press_plugin(&mut self, id: String, action: String, cx: &mut Context<Self>) {
        let Some(state) = self.plugins.panels.get_mut(&id) else {
            return;
        };
        let Some(panel) = &state.panel else {
            return;
        };
        if state.pressing || !panel.has_action(&action) {
            return;
        }
        let values: BTreeMap<String, String> = {
            let fields = state.fields.borrow();
            panel
                .inputs()
                .into_iter()
                .map(|(key, first)| {
                    let value = fields
                        .get(key)
                        .map(|f| f.text(cx))
                        .or_else(|| state.choices.get(key).cloned())
                        .unwrap_or_else(|| first.to_owned());
                    (key.to_owned(), value)
                })
                .collect()
        };
        state.pressing = true;
        state.generation += 1;
        let generation = state.generation;
        self.run_panel(id, generation, Some((action, values)), cx);
    }

    /// The side panel's tabs (the contact's, then each plugin's), when
    /// any plugin draws one.
    pub(super) fn side_panel_tabs(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let mut plugins = self.plugins.panel_plugins().peekable();
        plugins.peek()?;
        let c = self.colors();
        let shown = self.plugins.shown_tab().map(|p| p.id.clone());
        let tab = |id: String, label: String, on: bool, action: Action| {
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .role(Role::Tab)
                .aria_selected(on)
                .aria_label(label.clone())
                .flex_shrink_0()
                .max_w(px(140.))
                .h(px(26.))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(radius_sm()))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(if on { c.text } else { c.muted }))
                .when(on, |d| d.bg(rgb(c.soft)))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)))
                .child(div().truncate().child(label))
                .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
        };
        Some(
            div()
                .id("side-panel-tabs")
                .role(Role::TabList)
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_1()
                .overflow_x_scroll()
                .child(tab(
                    "side-panel-tab-contact".into(),
                    t!("contact-panel-contact").to_owned(),
                    shown.is_none(),
                    Action::Plugin(PluginAction::Tab(None)),
                ))
                .children(plugins.map(|p| {
                    tab(
                        format!("side-panel-tab-{}", p.id),
                        p.panel_title().to_owned(),
                        shown.as_deref() == Some(p.id.as_str()),
                        Action::Plugin(PluginAction::Tab(Some(p.id.clone()))),
                    )
                })),
        )
    }

    /// Plugin `p`'s panel for `m`, as last drawn: a spinner while it's
    /// drawn, its error with Try Again, or its nodes.
    pub(super) fn plugin_panel(
        &self,
        p: &Plugin,
        m: &Mail,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        self.request_plugin_panel(&p.id, m, cx);
        let state = self.plugins.panels.get(&p.id);
        let current = state.filter(|s| s.for_message == m.id);
        let loading = state.is_some_and(|s| s.loading.as_deref() == Some(m.id.as_str()));
        let muted = |text: String| {
            div()
                .py_4()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .whitespace_normal()
                .child(text)
        };
        let Some(state) = current else {
            return div()
                .flex()
                .justify_center()
                .py_8()
                .child(spinner(18., c.muted))
                .into_any_element();
        };
        let mut out = div().flex().flex_col().gap_2().pt_3();
        if loading || state.pressing {
            out = out.child(div().flex().justify_end().child(spinner(12., c.muted)));
        }
        if let Some(error) = &state.error {
            out = out.child(muted(error.clone())).child(div().child(self.link(
                &format!("plugin-retry-{}", p.id),
                t!("plugins-try-again"),
                Action::Plugin(PluginAction::Retry(p.id.clone())),
                cx,
            )));
        }
        match &state.panel {
            Some(panel) if !panel.nodes.is_empty() => {
                let mut index = 0;
                out =
                    out.children(self.plugin_nodes(p, state, &panel.nodes, &mut index, window, cx));
            }
            _ if state.error.is_none() => {
                out = out.child(muted(t!("plugins-panel-empty").to_owned()));
            }
            _ => {}
        }
        out.into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn plugin_nodes(
        &self,
        p: &Plugin,
        state: &PanelState,
        nodes: &[pui::Node],
        index: &mut usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let c = self.colors();
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes {
            *index += 1;
            let key = format!("plugin-{}-{}", p.id, *index);
            let label = |text: &str| {
                div()
                    .text_size(c.ts(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(text.to_owned())
            };
            let element: AnyElement = match node {
                pui::Node::Heading(text) => div()
                    .pt_2()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(text.clone())
                    .into_any_element(),
                pui::Node::Text { text, style, tone } => {
                    let color = match tone {
                        pui::Tone::Neutral if *style == pui::TextStyle::Muted => c.muted,
                        pui::Tone::Neutral => c.text,
                        tone => tone_colors(*tone, c).0,
                    };
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(color))
                        .whitespace_normal()
                        .when(*style == pui::TextStyle::Strong, |d| {
                            d.font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(*style == pui::TextStyle::Mono, |d| {
                            d.font_family(SharedString::from("monospace"))
                        })
                        .children(text.lines().map(|l| div().child(l.to_owned())))
                        .into_any_element()
                }
                pui::Node::Field { label: l, value } => div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(
                        div()
                            .w(px(96.))
                            .flex_shrink_0()
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(l.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_normal()
                            .child(value.clone()),
                    )
                    .into_any_element(),
                pui::Node::Badge { text, tone } => {
                    let (fg, bg) = tone_colors(*tone, c);
                    div()
                        .flex()
                        .child(
                            div()
                                .px(px(6.))
                                .py(px(1.))
                                .rounded(px(radius_xs()))
                                .bg(bg)
                                .text_size(c.ts(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(fg))
                                .child(text.clone()),
                        )
                        .into_any_element()
                }
                pui::Node::Link { text, url } => {
                    let shown = if text.is_empty() {
                        url.clone()
                    } else {
                        text.clone()
                    };
                    let tip = url.clone();
                    self.link(
                        &key,
                        &shown,
                        Action::Plugin(PluginAction::Open(url.clone())),
                        cx,
                    )
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                    .into_any_element()
                }
                pui::Node::Button {
                    text,
                    action,
                    primary,
                } => self
                    .button(
                        key,
                        text,
                        "",
                        Action::Plugin(PluginAction::Press(p.id.clone(), action.clone())),
                        *primary,
                        cx,
                    )
                    .h(px(30.))
                    .text_size(c.ts(12.))
                    .when(!*primary, |d| d.border_1().border_color(rgb(c.border)))
                    .when(state.pressing, |d| d.opacity(0.6))
                    .into_any_element(),
                pui::Node::Input {
                    id,
                    label: l,
                    value,
                    multiline,
                    placeholder,
                } => {
                    let mut fields = state.fields.borrow_mut();
                    let made = fields.entry(id.clone()).or_insert_with(|| {
                        if *multiline {
                            let area = textarea(placeholder, window, cx);
                            area.update(cx, |a, cx| a.set_value(value.clone(), window, cx));
                            Field::Area(area)
                        } else {
                            let line = input(placeholder, false, window, cx);
                            line.update(cx, |f, cx| f.set_value(value.clone(), window, cx));
                            Field::Line(line)
                        }
                    });
                    let control: AnyElement = match made {
                        Field::Line(f) => field(Input::new(f), c, false).into_any_element(),
                        Field::Area(f) => textarea_field(Textarea::new(f), c, false)
                            .h(px(96.))
                            .into_any_element(),
                    };
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .when(!l.is_empty(), |d| d.child(label(l)))
                        .child(control)
                        .into_any_element()
                }
                pui::Node::Select {
                    id,
                    label: l,
                    options,
                    value,
                } => {
                    let chosen = state.choices.get(id).unwrap_or(value);
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .when(!l.is_empty(), |d| d.child(label(l)))
                        .child(div().flex().flex_wrap().gap_1().children(
                            options.iter().enumerate().map(|(i, o)| {
                                let on = &o.value == chosen;
                                let action = Action::Plugin(PluginAction::Choose(
                                    p.id.clone(),
                                    id.clone(),
                                    o.value.clone(),
                                ));
                                div()
                                    .id(SharedString::from(format!("{key}-{i}")))
                                    .role(Role::RadioButton)
                                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                                    .aria_label(o.label.clone())
                                    .px_2()
                                    .h(px(if self.mobile.on { mobile::TOUCH } else { 26. }))
                                    .flex()
                                    .items_center()
                                    .rounded(px(radius_sm()))
                                    .border_1()
                                    .border_color(rgb(if on { c.accent } else { c.border }))
                                    .when(on, |d| d.bg(rgb(c.soft)))
                                    .text_size(c.ts(12.))
                                    .cursor_pointer()
                                    .child(o.label.clone())
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.handle(action.clone(), w, cx)
                                    }))
                            }),
                        ))
                        .into_any_element()
                }
                pui::Node::Divider => div().my_1().h(px(1.)).bg(rgb(c.border)).into_any_element(),
                pui::Node::Row(children) => div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(self.plugin_nodes(p, state, children, index, window, cx))
                    .into_any_element(),
                pui::Node::Section { title, children } => div()
                    .mt_2()
                    .p_3()
                    .rounded(px(radius_sm()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(!title.is_empty(), |d| d.child(label(title)))
                    .children(self.plugin_nodes(p, state, children, index, window, cx))
                    .into_any_element(),
            };
            out.push(element);
        }
        out
    }

    /// The plugins' panels as cards under the message, on phones (which
    /// have no side panel).
    pub(super) fn plugin_cards(
        &self,
        m: &Mail,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if !self.mobile.on {
            return Vec::new();
        }
        let c = self.colors();
        let shown: Vec<Plugin> = self
            .plugins
            .panel_plugins()
            .filter(|p| self.plugins.covers(&p.id, &m.account))
            .cloned()
            .collect();
        shown
            .iter()
            .map(|p| {
                div()
                    .id(SharedString::from(format!("plugin-card-{}", p.id)))
                    .role(Role::Group)
                    .aria_label(p.panel_title().to_owned())
                    .mt_4()
                    .p_3()
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.muted))
                            .child(icon_el("plug", 13., c.muted))
                            .child(p.panel_title().to_owned()),
                    )
                    .child(self.plugin_panel(p, m, window, cx))
                    .into_any_element()
            })
            .collect()
    }

    /// Asks the plugins with badges about the rows shown, `range` of the
    /// list, that weren't asked about yet.
    pub(super) fn want_plugin_badges(
        &mut self,
        range: std::ops::Range<usize>,
        cx: &mut Context<Self>,
    ) {
        if !self
            .plugins
            .installed
            .iter()
            .any(|p| p.badges && self.plugins.grants.contains_key(&p.id))
        {
            return;
        }
        let ids: Vec<String> = range
            .filter_map(|i| self.visible.get(i).copied())
            .filter_map(|i| self.messages.row(i))
            .filter(|m| !m.pending && !self.plugins.asked.contains(&m.id))
            .map(|m| m.id.clone())
            .collect();
        if ids.is_empty() {
            return;
        }
        if self.plugins.asked.len() > MAX_BADGES_KEPT {
            self.plugins.asked.clear();
            self.plugins.badges.clear();
        }
        for id in ids {
            self.plugins.asked.insert(id.clone());
            self.plugins.queue.push(id);
        }
        if !self.plugins.badging {
            self.run_badges(cx);
        }
    }

    fn run_badges(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = {
            let queue = &mut self.plugins.queue;
            let n = queue.len().min(plugins::BADGE_BATCH);
            queue.drain(..n).collect()
        };
        if ids.is_empty() {
            self.plugins.badging = false;
            return;
        }
        let mail: Vec<(Account, Mail)> = ids
            .iter()
            .filter_map(|id| self.messages.find(id))
            .filter_map(|m| {
                let mut light = (**m).clone();
                light.body = Default::default();
                light.html = Default::default();
                Some((self.account_of(m)?, light))
            })
            .collect();
        let ids: Vec<String> = self
            .plugins
            .installed
            .iter()
            .filter(|p| p.badges && self.plugins.grants.contains_key(&p.id))
            .map(|p| p.id.clone())
            .collect();
        self.plugins.badging = true;
        let backend = self.backend.clone();
        let task = cx.background_executor().spawn(async move {
            let mut found: HashMap<String, Vec<pui::Badge>> = HashMap::new();
            for id in ids {
                let event = plugins::Event::Badges { mail: mail.clone() };
                match plugins::run(&backend, &id, event) {
                    Ok(response) => {
                        for (message, badges) in response.badges {
                            found.entry(message).or_default().extend(badges);
                        }
                    }
                    Err(e) => eprintln!("Picacho: plugin {id}'s badges: {e:#}"),
                }
            }
            found
        });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |this, cx| {
                if !found.is_empty() {
                    this.plugins.badges.extend(found);
                    cx.notify();
                }
                this.run_badges(cx);
            });
        })
        .detach();
    }

    /// `m`'s badges from plugins, for its row.
    pub(super) fn plugin_badges(&self, m: &Mail, size: f32) -> Option<AnyElement> {
        let badges = self.plugins.badges.get(&m.id).filter(|b| !b.is_empty())?;
        let c = self.colors();
        Some(
            div()
                .flex_shrink_0()
                .max_w(relative(0.4))
                .min_w_0()
                .overflow_hidden()
                .flex()
                .items_center()
                .gap(px(4.))
                .children(badges.iter().take(pui::MAX_BADGES).map(|b| {
                    let (fg, bg) = tone_colors(b.tone, c);
                    div()
                        .max_w(px(size * 11.))
                        .h(px(size + 6.))
                        .px(px(5.))
                        .flex()
                        .items_center()
                        .rounded(px(radius_xs()))
                        .bg(bg)
                        .text_size(px(size))
                        .text_color(rgb(fg))
                        .font_weight(FontWeight::MEDIUM)
                        .child(div().min_w_0().truncate().child(b.text.clone()))
                }))
                .into_any_element(),
        )
    }

    /// What a screen reader says of `m`'s badges, if it has any.
    pub(super) fn spoken_plugin_badges(&self, m: &Mail) -> Option<String> {
        let badges = self.plugins.badges.get(&m.id).filter(|b| !b.is_empty())?;
        Some(
            badges
                .iter()
                .map(|b| b.text.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        )
    }

    /// What rules can have plugins do: each allowed plugin's rule actions,
    /// worded "Plugin: action".
    pub(super) fn plugin_rule_choices(&self) -> Vec<(crate::manage::organize::PluginRule, String)> {
        self.plugins
            .installed
            .iter()
            .filter(|p| self.plugins.grants.contains_key(&p.id))
            .flat_map(|p| {
                p.rules.iter().map(|r| {
                    (
                        crate::manage::organize::PluginRule {
                            plugin: p.id.clone(),
                            action: r.id.clone(),
                        },
                        format!("{}: {}", p.name, r.label),
                    )
                })
            })
            .collect()
    }

    /// Why rule `r`'s plugins won't run here, as last read: turned off by
    /// policy, not installed, or not allowed.
    pub(super) fn rule_plugin_problem(
        &self,
        r: &crate::manage::organize::Rule,
    ) -> Option<&'static str> {
        let mut runs = r.plugins().peekable();
        runs.peek()?;
        if plugins::turned_off() {
            return Some(t!("plugins-turned-off"));
        }
        if !self.plugins.loaded {
            return None;
        }
        for run in runs {
            match self.plugins.plugin(&run.plugin) {
                None => return Some(t!("organize-plugin-not-installed-here")),
                Some(p) if !p.rules.iter().any(|s| s.id == run.action) => {
                    return Some(t!("organize-plugin-not-installed-here"));
                }
                Some(p) if !self.plugins.grants.contains_key(&p.id) => {
                    return Some(t!("organize-plugin-not-allowed-here"));
                }
                Some(_) => {}
            }
        }
        None
    }

    /// Asks the person whether plugin `id` may have the optional
    /// permissions and hosts `asks`, as a press of it asked.
    pub(super) fn ask_plugin_permissions(
        &mut self,
        id: String,
        asks: Vec<Ask>,
        cx: &mut Context<Self>,
    ) {
        let Some(p) = self.plugins.plugin(&id) else {
            return;
        };
        let lines: Vec<String> = asks.iter().map(|a| ask_text(a).1).collect();
        if lines.is_empty() {
            return;
        }
        let confirm = Self::ask(
            &t!("plugins-ask-title", name = p.name.clone()),
            t!("plugins-ask-body", asks = lines.join("; ")),
            t!("plugins-ask-allow"),
            Action::Plugin(PluginAction::Grant(id, asks)),
        );
        if let Action::Ask(confirm) = confirm {
            self.modal = Some(Modal::Confirm(confirm));
            self.anim += 1;
        }
        cx.notify();
    }

    /// Settings → Plugins.
    pub(super) fn plugins_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let view = &self.plugins;
        let act = Action::Plugin;
        let small = |t: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .whitespace_normal()
                .child(t)
        };
        let off = plugins::turned_off();
        let intro = if off {
            t!("plugins-turned-off").to_owned()
        } else if view.installed.is_empty() && view.problems.is_empty() {
            if self.mobile.on {
                t!("plugins-none-phone").to_owned()
            } else {
                t!("plugins-none", path = view.dir.display())
            }
        } else {
            t!("plugins-intro").to_owned()
        };
        let mut page = self
            .settings_column()
            .id("plugins-page")
            .debug_selector(|| "plugins-page".into())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w(px(220.)).child(small(intro)))
                    .when(!off, |d| {
                        d.child(
                            self.button(
                                "plugins-install",
                                t!("plugins-install"),
                                "plus",
                                act(PluginAction::Install),
                                true,
                                cx,
                            )
                            .when(view.busy, |d| d.opacity(0.6)),
                        )
                    })
                    .when(!self.mobile.on, |d| {
                        d.child(self.button(
                            "plugins-reveal",
                            t!("plugins-show-folder"),
                            "folder-open",
                            act(PluginAction::Reveal),
                            false,
                            cx,
                        ))
                    })
                    .child(self.button(
                        "plugins-refresh",
                        t!("ui-refresh"),
                        "refresh",
                        act(PluginAction::Refresh),
                        false,
                        cx,
                    )),
            );
        for p in &view.installed {
            page = page.child(self.plugin_settings(p, cx));
        }
        if !view.problems.is_empty() {
            let rows = Rows::new().rows(view.problems.iter().enumerate().map(|(i, (id, why))| {
                div()
                    .id(SharedString::from(format!("plugin-problem-{i}")))
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .whitespace_normal()
                    .child(t!("plugins-cant-read", id = id.clone(), why = why.clone()))
            }));
            page = page.child(self.settings_group(t!("plugins-problems"), rows));
        }
        page.into_any_element()
    }

    /// One plugin's card in Settings: what it adds and asks for, whether
    /// it's allowed and for which accounts, its settings, and Remove.
    fn plugin_settings(&self, p: &Plugin, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let view = &self.plugins;
        let act = Action::Plugin;
        let grant = view.grants.get(&p.id);
        let allowed = grant.is_some();
        let small = |t: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .whitespace_normal()
                .child(t)
        };
        let mut about = vec![slots_text(p)];
        if !p.description.is_empty() {
            about.insert(0, p.description.clone());
        }
        let byline = match (p.version.is_empty(), p.author.is_empty()) {
            (false, false) => t!(
                "plugins-version-by",
                version = p.version.clone(),
                author = p.author.clone()
            ),
            (false, true) => t!("plugins-version", version = p.version.clone()),
            (true, false) => t!("plugins-by", author = p.author.clone()),
            (true, true) => String::new(),
        };
        if !byline.is_empty() {
            about.push(byline);
        }
        let caption = about.join(" ");
        let switch = self.switch(
            format!("plugin-allowed-{}", p.id),
            allowed,
            act(PluginAction::Allow(p.id.clone(), !allowed)),
            cx,
        );
        let mut rows = Rows::new().row(self.setting_row(
            &p.name,
            &caption,
            div().when(!plugins::turned_off(), |d| d.child(switch)),
        ));
        if view.changed.contains(&p.id) {
            rows = rows.row(small(t!("plugins-changed").to_owned()).text_color(rgb(c.warning)));
        }
        // What it asks for, each on or off on its own once it's allowed.
        let asks = p.asks();
        let off = plugins::turned_off();
        let ask_row =
            |icon: &'static str, text: String, optional: bool, control: Option<Stateful<Div>>| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(icon_el(icon, 13., c.muted))
                    .child(div().flex_1().min_w_0().whitespace_normal().child(text))
                    .when(optional, |d| {
                        d.child(
                            div()
                                .flex_shrink_0()
                                .px(px(5.))
                                .rounded(px(radius_xs()))
                                .bg(rgba((c.border << 8) | 0x99))
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .child(t!("plugins-optional")),
                        )
                    })
                    .children(control)
            };
        let mut asked = div().flex().flex_col().gap_1().child(
            div()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(t!("plugins-permissions")),
        );
        if p.sees_envelopes() {
            asked = asked.child(ask_row(
                "mail",
                t!("plugins-sees-envelope").to_owned(),
                false,
                None,
            ));
        }
        if asks.is_empty() && !p.sees_envelopes() {
            asked = asked.child(small(t!("plugins-asks-nothing").to_owned()));
        }
        for (i, (ask, optional)) in asks.iter().enumerate() {
            let (icon, text) = ask_text(ask);
            let control = grant.filter(|_| !off).map(|g| {
                let on = g.allows(p, ask);
                self.switch(
                    format!("plugin-{}-ask-{i}", p.id),
                    on,
                    act(PluginAction::Permit(p.id.clone(), ask.clone(), !on)),
                    cx,
                )
                .aria_label(text.clone())
            });
            asked = asked.child(ask_row(icon, text, *optional, control));
        }
        rows = rows.row(asked);
        // Whose mail it's given.
        if let Some(grant) = grant.filter(|_| self.accounts.len() > 1) {
            let mut accounts = div().flex().flex_col().gap_1().child(
                div()
                    .text_size(c.ts(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(t!("plugins-accounts")),
            );
            // Accounts' names aren't settings: kept out of Settings' search.
            for a in &self.accounts {
                let on = grant.covers(&a.id);
                accounts = accounts.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_4()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(13.))
                                .child(a.label().to_owned()),
                        )
                        .child(
                            self.switch(
                                format!("plugin-{}-account-{}", p.id, a.id),
                                on,
                                act(PluginAction::Account(p.id.clone(), a.id.clone(), !on)),
                                cx,
                            )
                            .aria_label(a.label().to_owned()),
                        ),
                );
            }
            rows = rows.row(accounts);
        }
        // Its settings.
        if !p.settings.is_empty() {
            rows = rows.row(self.plugin_setting_rows(p, cx));
        }
        rows = rows.row(
            div().flex().justify_end().child(
                self.button(
                    format!("plugin-remove-{}", p.id),
                    t!("plugins-remove"),
                    "trash",
                    Self::ask(
                        &t!("plugins-remove-title", name = p.name.clone()),
                        t!("plugins-remove-body").to_owned(),
                        t!("plugins-remove"),
                        act(PluginAction::Remove(p.id.clone())),
                    ),
                    false,
                    cx,
                )
                .h(px(30.))
                .text_size(c.ts(12.))
                .border_1()
                .border_color(rgb(c.border)),
            ),
        );
        self.settings_group("", rows)
    }

    fn plugin_setting_rows(&self, p: &Plugin, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = Action::Plugin;
        let kept = self.plugins.settings.get(&p.id);
        let editing = self.plugins.editing.as_ref().filter(|e| e.id == p.id);
        let mut out = div().flex().flex_col().gap_2().child(
            div()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(t!("plugins-settings")),
        );
        match editing {
            Some(editing) => {
                for (key, made) in &editing.fields {
                    let Some(s) = p.settings.iter().find(|s| &s.key == key) else {
                        continue;
                    };
                    out = out.child(self.setting(&s.label, "", field(Input::new(made), c, false)));
                }
                out = out.child(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(self.button(
                            "plugin-settings-cancel",
                            t!("plugins-cancel"),
                            "x",
                            act(PluginAction::CancelSettings),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "plugin-settings-save",
                            t!("plugins-save"),
                            "check",
                            act(PluginAction::SaveSettings),
                            true,
                            cx,
                        )),
                );
            }
            None => {
                for s in &p.settings {
                    let shown = match kept {
                        Some(k) if s.secret && k.secrets.contains(&s.key) => {
                            t!("plugins-secret-saved").to_owned()
                        }
                        Some(k) if !s.secret && k.values.contains_key(&s.key) => {
                            k.values[&s.key].clone()
                        }
                        _ => t!("plugins-not-set").to_owned(),
                    };
                    out = out.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(12.))
                            .child(
                                div()
                                    .w(px(140.))
                                    .flex_shrink_0()
                                    .truncate()
                                    .child(s.label.clone()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(rgb(c.muted))
                                    .child(shown),
                            ),
                    );
                }
                out = out.child(
                    div().flex().justify_end().child(
                        self.button(
                            format!("plugin-settings-edit-{}", p.id),
                            t!("plugins-edit-settings"),
                            "pencil",
                            act(PluginAction::EditSettings(p.id.clone())),
                            false,
                            cx,
                        )
                        .h(px(30.))
                        .text_size(c.ts(12.))
                        .border_1()
                        .border_color(rgb(c.border)),
                    ),
                );
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "plugins_tests.rs"]
mod tests;
