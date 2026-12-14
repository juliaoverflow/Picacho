//! A Proton account's Proton Pass in its Settings (Settings → the account
//! → Proton Pass): its vaults' items, searched by title; an item opened
//! shows its fields, secrets hidden until shown and copied as secrets
//! (`secret_clipboard`), a login's one-time code worked out here; logins
//! and notes made and changed, any item moved to Pass's trash. What's
//! decrypted stays in memory while it's open, and goes when it's closed.
use super::*;
use crate::manage::backend::proton_apps::{
    Edit, Kind, LOGIN_KEYS, Listed, Opened, Vault, totp_code,
};

/// The most items listed at once.
const SHOWN: usize = 300;

/// A Pass account's vaults and items, as read.
type Read = (Vec<Vault>, Vec<Listed>);

#[derive(Default)]
pub(super) struct PassPanel {
    pub items: Option<Result<Read, String>>,
    pub loading: bool,
    pub busy: bool,
    /// The item open: (vault, item), and what it holds.
    pub open: Option<(String, String)>,
    pub opened: Option<Result<Opened, String>>,
    /// Its secret fields shown, by index.
    pub shown: Vec<usize>,
    /// The item edited: (vault, item, a login), `None` item for a new one.
    pub editing: Option<(String, Option<String>, bool)>,
    /// The vault new items go in.
    pub vault: Option<String>,
}

pub(super) struct PassUi {
    pub panels: HashMap<String, PassPanel>,
    pub search: LazyInput,
    pub title: LazyInput,
    pub url: LazyInput,
    /// The note of the item edited, made when an editor opens.
    pub note: Option<Entity<TextareaState>>,
    /// The item edited's fields: (key, label, field), made when an editor
    /// opens, one for each field the item keeps.
    pub fields: Vec<(String, String, Entity<InputState>)>,
}

impl Default for PassUi {
    fn default() -> Self {
        Self {
            panels: HashMap::new(),
            search: LazyInput::new(|| t!("proton-pass-search").to_string(), false),
            title: LazyInput::new(|| t!("proton-pass-title-field").to_string(), false),
            url: LazyInput::new(|| t!("proton-pass-website-field").to_string(), false),
            note: None,
            fields: Vec::new(),
        }
    }
}

impl PassUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 3] {
        [&self.search, &self.title, &self.url]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum PassAction {
    Load(String),
    /// Opens an item, or closes it: (account, vault, item).
    Open(String, Option<(String, String)>),
    /// Shows or hides a secret field of the item open.
    Reveal(String, usize),
    /// Copies a field of the item open (its index), or its one-time code.
    Copy(String, usize),
    CopyCode(String),
    /// Where new items go.
    Vault(String, String),
    /// A new login (true) or note.
    New(String, bool),
    Edit(String),
    CancelEdit(String),
    Save(String),
    Trash(String, String, String),
    /// Saves a file of the item open: (account, file id, its name).
    SaveFile(String, String, String),
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Login => t!("proton-pass-login"),
        Kind::Note => t!("proton-pass-note"),
        Kind::Card => t!("proton-pass-card"),
        Kind::Identity => t!("proton-pass-identity"),
        Kind::Alias => t!("proton-pass-alias"),
        Kind::SshKey => t!("proton-pass-ssh-key"),
        Kind::Wifi => t!("proton-pass-wifi"),
        Kind::Custom | Kind::Other => t!("proton-pass-other"),
    }
}

/// Whether `item` matches what's searched for (its title or subtitle,
/// ignoring case).
fn matches(item: &Listed, search: &str) -> bool {
    let search = search.trim().to_lowercase();
    search.is_empty()
        || item.title.to_lowercase().contains(&search)
        || item.subtitle.to_lowercase().contains(&search)
}

impl MailApp {
    fn load_pass(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.pass_ui.panels.entry(a.id.clone()).or_default();
        if panel.loading {
            return;
        }
        panel.loading = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| b.proton_pass_items(&a),
            move |this, result, cx| {
                let panel = this.pass_ui.panels.entry(key).or_default();
                panel.loading = false;
                if let Ok((vaults, _)) = &result
                    && panel
                        .vault
                        .as_ref()
                        .is_none_or(|v| !vaults.iter().any(|x| x.id == *v && x.writable))
                {
                    panel.vault = vaults.iter().find(|v| v.writable).map(|v| v.id.clone());
                }
                panel.items = Some(result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }

    fn open_pass_item(&mut self, id: &str, vault: String, item: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.pass_ui.panels.entry(a.id.clone()).or_default();
        panel.open = Some((vault.clone(), item.clone()));
        panel.opened = None;
        panel.shown.clear();
        let key = a.id.clone();
        let want = (vault.clone(), item.clone());
        self.task(
            cx,
            move |b| b.proton_pass_item(&a, &vault, &item),
            move |this, result, cx| {
                let panel = this.pass_ui.panels.entry(key).or_default();
                // Another opened meanwhile: this one isn't kept.
                if panel.open.as_ref() == Some(&want) {
                    panel.opened = Some(result.map_err(|e| format!("{e:#}")));
                }
                cx.notify();
            },
        );
    }

    fn pass_job(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<()> + Send + 'static,
        done: &'static str,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.pass_ui.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                let panel = this.pass_ui.panels.entry(key.clone()).or_default();
                panel.busy = false;
                match result {
                    Ok(()) => {
                        panel.editing = None;
                        panel.open = None;
                        panel.opened = None;
                        this.pass_ui.note = None;
                        this.pass_ui.fields.clear();
                        this.notice(done, false, cx);
                        this.load_pass(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    fn start_pass_edit(
        &mut self,
        id: &str,
        editing: (String, Option<String>, bool),
        from: Option<&Opened>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        Self::set(
            &self.pass_ui.title,
            from.map(|o| o.listed.title.clone()).unwrap_or_default(),
            w,
            cx,
        );
        Self::set(
            &self.pass_ui.url,
            from.map(|o| o.urls.join(" ")).unwrap_or_default(),
            w,
            cx,
        );
        // A new login's fields, or each field the item keeps.
        let fields: Vec<(String, String, bool, String)> = match from {
            Some(o) => o
                .fields
                .iter()
                .filter_map(|f| {
                    Some((
                        f.key.clone()?,
                        f.name.clone(),
                        f.secret,
                        f.value.to_string(),
                    ))
                })
                .collect(),
            None if editing.2 => LOGIN_KEYS
                .iter()
                .zip([
                    (t!("sync-proton-pass-username"), false),
                    (t!("sync-proton-pass-email"), false),
                    (t!("sync-proton-pass-password"), true),
                ])
                .map(|(k, (name, secret))| {
                    ((*k).to_owned(), name.to_owned(), secret, String::new())
                })
                .collect(),
            None => Vec::new(),
        };
        self.pass_ui.fields = fields
            .into_iter()
            .map(|(key, name, secret, value)| {
                let made = input(&name, secret, w, cx);
                made.update(cx, |state, cx| state.set_value(value, w, cx));
                (key, name, made)
            })
            .collect();
        let note = super::notes_field::notes_area(t!("proton-pass-note-field"), w, cx);
        let text = from.map(|o| o.note.to_string()).unwrap_or_default();
        note.update(cx, |state, cx| state.set_value(text, w, cx));
        self.pass_ui.note = Some(note);
        self.pass_ui
            .panels
            .entry(id.to_owned())
            .or_default()
            .editing = Some(editing);
        cx.notify();
    }

    pub(super) fn pass_action(
        &mut self,
        action: PassAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use PassAction as P;
        match action {
            P::Load(id) => self.load_pass(&id, cx),
            P::Open(id, Some((vault, item))) => {
                let panel = self.pass_ui.panels.entry(id.clone()).or_default();
                if panel.open.as_ref() == Some(&(vault.clone(), item.clone())) {
                    panel.open = None;
                    panel.opened = None;
                    panel.shown.clear();
                    cx.notify();
                } else {
                    self.open_pass_item(&id, vault, item, cx);
                }
            }
            P::Open(id, None) => {
                let panel = self.pass_ui.panels.entry(id).or_default();
                panel.open = None;
                panel.opened = None;
                panel.shown.clear();
                cx.notify();
            }
            P::Reveal(id, i) => {
                let panel = self.pass_ui.panels.entry(id).or_default();
                match panel.shown.iter().position(|s| *s == i) {
                    Some(at) => {
                        panel.shown.remove(at);
                    }
                    None => panel.shown.push(i),
                }
                cx.notify();
            }
            P::Copy(id, i) => {
                let Some(Ok(opened)) = self.pass_ui.panels.get(&id).and_then(|p| p.opened.as_ref())
                else {
                    return;
                };
                let Some(f) = opened.fields.get(i) else {
                    return;
                };
                if f.secret {
                    let value = f.value.clone();
                    if crate::display::secret_clipboard::copy(&value, cx) {
                        self.notice(t!("proton-pass-copied-secret"), false, cx);
                    } else {
                        self.notice(t!("proton-pass-too-long-to-copy"), true, cx);
                    }
                } else {
                    cx.write_to_clipboard(ClipboardItem::new_string(f.value.to_string()));
                    self.notice(t!("proton-pass-copied"), false, cx);
                }
            }
            P::CopyCode(id) => {
                let code = self
                    .pass_ui
                    .panels
                    .get(&id)
                    .and_then(|p| p.opened.as_ref())
                    .and_then(|o| o.as_ref().ok())
                    .and_then(|o| o.totp.as_ref())
                    .and_then(|t| totp_code(t, chrono::Utc::now().timestamp()));
                if let Some((code, _)) = code
                    && crate::display::secret_clipboard::copy(&code, cx)
                {
                    self.notice(t!("proton-pass-copied-secret"), false, cx);
                }
            }
            P::Vault(id, vault) => {
                self.pass_ui.panels.entry(id).or_default().vault = Some(vault);
                cx.notify();
            }
            P::New(id, login) => {
                let Some(vault) = self.pass_ui.panels.get(&id).and_then(|p| p.vault.clone()) else {
                    self.notice(t!("proton-pass-no-vault"), true, cx);
                    return;
                };
                self.start_pass_edit(&id, (vault, None, login), None, w, cx);
            }
            P::Edit(id) => {
                let Some(panel) = self.pass_ui.panels.get(&id) else {
                    return;
                };
                let Some(Ok(opened)) = panel.opened.clone() else {
                    return;
                };
                let login = opened.listed.kind == Kind::Login;
                let editing = (
                    opened.listed.vault.clone(),
                    Some(opened.listed.id.clone()),
                    login,
                );
                self.start_pass_edit(&id, editing, Some(&opened), w, cx);
            }
            P::CancelEdit(id) => {
                self.pass_ui.panels.entry(id).or_default().editing = None;
                self.pass_ui.note = None;
                self.pass_ui.fields.clear();
                cx.notify();
            }
            P::Save(id) => {
                let Some((vault, item, login)) =
                    self.pass_ui.panels.get(&id).and_then(|p| p.editing.clone())
                else {
                    return;
                };
                let Some(note) = self
                    .pass_ui
                    .note
                    .as_ref()
                    .and_then(|n| Self::notes_value(n, cx))
                else {
                    self.notice(t!("sync-proton-pass-too-long"), true, cx);
                    return;
                };
                let edit = Edit {
                    title: Self::value(&self.pass_ui.title, cx),
                    note: zeroize::Zeroizing::new(note),
                    fields: self
                        .pass_ui
                        .fields
                        .iter()
                        .map(|(key, _, f)| {
                            (
                                key.clone(),
                                zeroize::Zeroizing::new(f.read(cx).value().to_string()),
                            )
                        })
                        .collect(),
                    urls: login.then(|| {
                        Self::value(&self.pass_ui.url, cx)
                            .split_whitespace()
                            .map(str::to_owned)
                            .collect()
                    }),
                };
                self.pass_job(
                    &id,
                    cx,
                    move |b, a| match &item {
                        Some(item) => b.proton_pass_update(&a, &vault, item, &edit),
                        None => b.proton_pass_create(&a, &vault, login, &edit),
                    },
                    t!("proton-pass-saved"),
                );
            }
            P::SaveFile(id, file, name) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let Some((vault, item)) = self.pass_ui.panels.get(&id).and_then(|p| p.open.clone())
                else {
                    return;
                };
                let start = self.save_start();
                self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
                    this.task(
                        cx,
                        move |b| {
                            b.proton_pass_save_file(&a, &vault, &item, &file, target.path())?;
                            target.commit()?;
                            Ok(target.shown())
                        },
                        |this, result, cx| match result {
                            Ok(place) => {
                                this.notice(t!("proton-pass-file-saved", place = place), false, cx)
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        },
                    );
                });
            }
            P::Trash(id, vault, item) => self.pass_job(
                &id,
                cx,
                move |b, a| b.proton_pass_trash(&a, &vault, &item),
                t!("proton-pass-trashed"),
            ),
        }
    }

    fn pass_editor(&self, id: &str, login: bool, busy: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = |p: PassAction| Action::ProtonPass(p);
        let mut editor = div()
            .pl_4()
            .flex()
            .flex_col()
            .gap_2()
            .border_l_2()
            .border_color(rgb(c.border))
            .child(field(Input::new(self.pass_ui.title.shown(cx)), c, busy));
        for (i, (_, name, state)) in self.pass_ui.fields.iter().enumerate() {
            editor = editor.child(
                div()
                    .id(SharedString::from(format!("proton-pass-edit-field-{i}")))
                    .debug_selector(move || format!("proton-pass-edit-field-{i}"))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(name.clone()),
                    )
                    .child(field(Input::new(state), c, busy)),
            );
        }
        if login {
            editor = editor.child(field(Input::new(self.pass_ui.url.shown(cx)), c, busy));
        }
        if let Some(note) = &self.pass_ui.note {
            editor = editor.child(self.notes_field(
                "proton-pass-note",
                t!("proton-pass-note-field"),
                note,
                act(PassAction::Save(id.to_owned())),
                busy,
                cx,
            ));
        }
        editor.child(
            div()
                .flex()
                .gap_2()
                .child(self.button(
                    format!("proton-pass-save-{id}"),
                    t!("server-extras-save"),
                    "check",
                    act(PassAction::Save(id.to_owned())),
                    true,
                    cx,
                ))
                .child(self.button(
                    format!("proton-pass-cancel-{id}"),
                    t!("proton-extras-cancel"),
                    "",
                    act(PassAction::CancelEdit(id.to_owned())),
                    false,
                    cx,
                )),
        )
    }

    /// Settings → the account → Proton Pass.
    pub(super) fn proton_pass_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if a.provider != Provider::Proton {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = |p: PassAction| Action::ProtonPass(p);
        let panel = self.pass_ui.panels.get(&a.id);
        let busy = panel.is_some_and(|p| p.busy || p.loading);
        let reload = self
            .button(
                format!("proton-pass-load-{id}"),
                if panel.is_some_and(|p| p.loading) {
                    t!("settings-looking")
                } else if panel.and_then(|p| p.items.as_ref()).is_some() {
                    t!("proton-extras-refresh")
                } else {
                    t!("proton-extras-show")
                },
                "refresh",
                act(PassAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let (panel, (vaults, items)) = match panel.and_then(|p| p.items.as_ref().map(|i| (p, i))) {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("proton-pass-title"),
                    t!("proton-pass-caption"),
                    reload,
                ));
            }
            Some((_, Err(e))) => {
                return Rows::new().row(self.setting_row(t!("proton-pass-title"), e, reload));
            }
            Some((p, Ok(i))) => (p, i),
        };
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = Rows::new().row(self.setting_row(
            t!("proton-pass-title"),
            t!("proton-pass-caption"),
            reload,
        ));
        // New items, in the vault chosen.
        let writable: Vec<&Vault> = vaults.iter().filter(|v| v.writable).collect();
        let mut new = div().flex().flex_col().gap_2();
        if writable.len() > 1 {
            new = new.child(
                self.segmented(
                    &format!("proton-pass-vault-{id}"),
                    writable
                        .iter()
                        .map(|v| {
                            (
                                v.name.clone(),
                                act(PassAction::Vault(id.clone(), v.id.clone())),
                                panel.vault.as_deref() == Some(v.id.as_str()),
                            )
                        })
                        .collect(),
                    cx,
                ),
            );
        }
        new = new.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(self.button(
                    format!("proton-pass-new-login-{id}"),
                    t!("proton-pass-new-login"),
                    "plus",
                    act(PassAction::New(id.clone(), true)),
                    false,
                    cx,
                ))
                .child(self.button(
                    format!("proton-pass-new-note-{id}"),
                    t!("proton-pass-new-note"),
                    "plus",
                    act(PassAction::New(id.clone(), false)),
                    false,
                    cx,
                )),
        );
        if let Some((_, None, login)) = &panel.editing {
            new = new.child(self.pass_editor(&id, *login, busy, cx));
        }
        if !writable.is_empty() {
            rows = rows.row(self.setting(t!("proton-pass-new"), "", new));
        }
        // The items, searched.
        let search = Self::value(&self.pass_ui.search, cx);
        let mut list = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().w(px(240.)).child(field(
                Input::new(self.pass_ui.search.shown(cx)),
                c,
                false,
            )));
        let found: Vec<&Listed> = items.iter().filter(|i| matches(i, &search)).collect();
        if found.is_empty() {
            list = list.child(muted(t!("proton-pass-empty").to_owned()));
        }
        let vault_name = |v: &str| {
            vaults
                .iter()
                .find(|x| x.id == v)
                .map(|x| x.name.clone())
                .unwrap_or_default()
        };
        for (i, item) in found.iter().take(SHOWN).enumerate() {
            let open = panel.open.as_ref() == Some(&(item.vault.clone(), item.id.clone()));
            list = list.child(
                div()
                    .id(SharedString::from(format!("proton-pass-item-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(self.link(
                        &format!("proton-pass-open-{i}"),
                        if item.title.trim().is_empty() {
                            t!("calendar-no-title")
                        } else {
                            &item.title
                        },
                        act(PassAction::Open(
                            id.clone(),
                            Some((item.vault.clone(), item.id.clone())),
                        )),
                        cx,
                    ))
                    .child(muted(kind_label(item.kind).to_owned()))
                    .when(!item.subtitle.is_empty(), |d| {
                        d.child(muted(item.subtitle.clone()))
                    })
                    .when(vaults.len() > 1, |d| {
                        d.child(muted(vault_name(&item.vault)))
                    }),
            );
            if open {
                list = list.child(self.pass_item_view(&id, panel, busy, cx));
            }
        }
        if found.len() > SHOWN {
            list = list.child(muted(t!("proton-pass-more").to_owned()));
        }
        rows.row(self.setting(
            t!("proton-pass-items"),
            t!("proton-pass-items-caption"),
            list,
        ))
    }

    fn pass_item_view(&self, id: &str, panel: &PassPanel, busy: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = |p: PassAction| Action::ProtonPass(p);
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut view = div()
            .pl_4()
            .flex()
            .flex_col()
            .gap_1()
            .border_l_2()
            .border_color(rgb(c.border));
        let opened = match &panel.opened {
            None => return view.child(muted(t!("settings-looking").to_owned())),
            Some(Err(e)) => return view.child(muted(e.clone())),
            Some(Ok(o)) => o,
        };
        if let Some((_, Some(item), login)) = &panel.editing
            && *item == opened.listed.id
        {
            return view.child(self.pass_editor(id, *login, busy, cx));
        }
        for (i, f) in opened.shown() {
            let shown = !f.secret || panel.shown.contains(&i);
            let value = if shown {
                f.value.to_string()
            } else {
                "••••••••".to_owned()
            };
            view = view.child(
                div()
                    .id(SharedString::from(format!("proton-pass-field-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(muted(f.name.clone()))
                    .child(div().child(value))
                    .when(f.secret, |d| {
                        d.child(self.button(
                            format!("proton-pass-reveal-{i}"),
                            if shown {
                                t!("proton-pass-hide")
                            } else {
                                t!("proton-pass-show")
                            },
                            "",
                            act(PassAction::Reveal(id.to_owned(), i)),
                            false,
                            cx,
                        ))
                    })
                    .child(self.button(
                        format!("proton-pass-copy-{i}"),
                        t!("proton-pass-copy"),
                        "",
                        act(PassAction::Copy(id.to_owned(), i)),
                        false,
                        cx,
                    )),
            );
        }
        if let Some((code, left)) = opened
            .totp
            .as_ref()
            .and_then(|t| totp_code(t, chrono::Utc::now().timestamp()))
        {
            view = view.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(muted(t!("proton-pass-code").to_owned()))
                    .child(div().font_weight(FontWeight::MEDIUM).child(code))
                    .child(muted(t!("proton-pass-code-left", seconds = left)))
                    .child(self.button(
                        format!("proton-pass-copy-code-{id}"),
                        t!("proton-pass-copy"),
                        "",
                        act(PassAction::CopyCode(id.to_owned())),
                        false,
                        cx,
                    )),
            );
        }
        for url in &opened.urls {
            view = view.child(muted(url.clone()));
        }
        for (i, file) in opened.files.iter().enumerate() {
            view = view.child(
                div()
                    .id(SharedString::from(format!("proton-pass-file-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(div().child(file.name.clone()))
                    .child(muted(human_size(file.size)))
                    .child(self.button(
                        format!("proton-pass-save-file-{i}"),
                        t!("proton-drive-download"),
                        "download",
                        act(PassAction::SaveFile(
                            id.to_owned(),
                            file.id.clone(),
                            file.name.clone(),
                        )),
                        false,
                        cx,
                    )),
            );
        }
        if !opened.note.is_empty() {
            view = view.child(
                div()
                    .text_size(c.ts(12.))
                    .whitespace_normal()
                    .child(opened.note.to_string()),
            );
        }
        let mut buttons = div().flex().gap_2();
        if opened.editable {
            buttons = buttons.child(self.button(
                format!("proton-pass-edit-{id}"),
                t!("proton-extras-edit"),
                "",
                act(PassAction::Edit(id.to_owned())),
                false,
                cx,
            ));
        }
        buttons = buttons.child(
            self.button(
                format!("proton-pass-trash-{id}"),
                t!("proton-drive-trash"),
                "trash",
                Self::ask(
                    t!("proton-pass-trash-title"),
                    t!("proton-pass-trash-body", name = opened.listed.title.clone()),
                    t!("proton-drive-trash"),
                    act(PassAction::Trash(
                        id.to_owned(),
                        opened.listed.vault.clone(),
                        opened.listed.id.clone(),
                    )),
                ),
                false,
                cx,
            )
            .text_color(rgb(c.danger)),
        );
        view.child(buttons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn items_are_found_by_title_or_subtitle() {
        let item = Listed {
            vault: "v".into(),
            id: "i".into(),
            kind: Kind::Login,
            title: "Bank".into(),
            subtitle: "ana@example.org".into(),
            pinned: false,
            modified: 0,
        };
        assert!(matches(&item, ""));
        assert!(matches(&item, " bAN "));
        assert!(matches(&item, "example"));
        assert!(!matches(&item, "shop"));
    }
}
