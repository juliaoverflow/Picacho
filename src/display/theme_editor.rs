//! Themes in Settings: what choosing, writing and deleting a theme does
//! (Settings → Appearance draws the gallery, `appearance.rs`), and the
//! editor that writes one.
//!
//! The editor is a sheet over Settings. What it holds (`ThemeEditor::draft`)
//! is the theme the whole app draws with while it is open, so every change
//! shows at once, behind it as well as in its own preview card; Cancel
//! goes back to the chosen theme and Save writes the file and chooses it.
//! The folder is watched while Picacho runs, so a theme edited in a text
//! editor shows as soon as it is saved.
use super::theme::{self, Hex, Radius, ThemeFile, Token};
use super::*;
use gpui_component::IndexPath;
use gpui_component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use gpui_component::combobox::{Combobox, ComboboxEvent, ComboboxState};
use gpui_component::searchable_list::{SearchableListDelegate, SearchableListItem};

/// The theme's emoji font: fetching it, and choosing it in the editor.
#[path = "theme_emoji.rs"]
pub(super) mod emoji;

/// Which of a theme's fonts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FontRole {
    Interface,
    Mono,
    Emoji,
}

/// A font family in the editor's font lists, drawn in itself.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FontChoice {
    pub name: SharedString,
    /// Typed in the search field rather than found installed: offered as
    /// "Use “…”", for a font the list doesn't have.
    pub typed: bool,
    /// What the list calls it, in the interface's font: an emoji font may
    /// have no letters.
    label: Option<SharedString>,
}
impl FontChoice {
    fn shown(name: &str, label: &str) -> Self {
        Self {
            label: Some(label.to_owned().into()),
            ..Self::named(name.to_owned())
        }
    }
    fn named(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            typed: false,
            label: None,
        }
    }
}
impl SearchableListItem for FontChoice {
    type Value = SharedString;
    fn title(&self) -> SharedString {
        self.label.clone().unwrap_or_else(|| self.name.clone())
    }
    fn render(&self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text: SharedString = if self.typed {
            t!("theme-font-use", font = self.name.as_ref()).into()
        } else {
            self.title()
        };
        div()
            .when(self.label.is_none(), |d| d.font_family(self.name.clone()))
            .child(text)
    }
    fn value(&self) -> &SharedString {
        &self.name
    }
}

/// A font list's families, filtered by what is typed in its search field,
/// with what is typed offered too (last, so Enter takes the first family
/// found) when no family has that name.
pub(super) struct FontItems {
    all: Vec<FontChoice>,
    shown: Vec<FontChoice>,
}
impl FontItems {
    pub(super) fn new(all: Vec<FontChoice>) -> Self {
        Self {
            shown: all.clone(),
            all,
        }
    }
    /// What the list shows for `query`.
    pub(super) fn search(&mut self, query: &str) -> &[FontChoice] {
        let query = query.trim();
        let lower = query.to_lowercase();
        self.shown = self
            .all
            .iter()
            .filter(|f| f.title().to_lowercase().contains(&lower))
            .cloned()
            .collect();
        if !query.is_empty() && !self.all.iter().any(|f| f.name.eq_ignore_ascii_case(query)) {
            self.shown.push(FontChoice {
                name: query.to_owned().into(),
                typed: true,
                label: None,
            });
        }
        &self.shown
    }
}
impl SearchableListDelegate for FontItems {
    type Item = FontChoice;
    fn items_count(&self, _: usize) -> usize {
        self.shown.len()
    }
    fn item(&self, ix: IndexPath) -> Option<&FontChoice> {
        self.shown.get(ix.row)
    }
    fn position<V>(&self, value: &V) -> Option<IndexPath>
    where
        FontChoice: SearchableListItem<Value = V>,
        V: PartialEq,
    {
        self.shown
            .iter()
            .position(|f| f.value() == value)
            .map(|row| IndexPath::default().row(row))
    }
    fn perform_search(&mut self, query: &str, _: &mut Window, _: &mut App) -> Task<()> {
        self.search(query);
        Task::ready(())
    }
}
/// A font list: searchable, one family chosen (installed or typed), none
/// for the default.
pub(super) type FontList = ComboboxState<FontItems>;

/// The families a font list offers: the installed ones, `monospace` first
/// in the fixed-width list, and the one the theme names even when it
/// isn't installed (typed, or from its file: it shows as chosen, with a
/// note that it's missing).
pub(super) fn font_choices(
    installed: &[String],
    mono: bool,
    current: Option<&str>,
) -> Vec<FontChoice> {
    let mut names: Vec<&str> = Vec::new();
    if mono {
        names.push("monospace");
    }
    names.extend(installed.iter().map(String::as_str));
    if let Some(current) = current
        && !names.iter().any(|n| n.eq_ignore_ascii_case(current))
    {
        names.insert(usize::from(mono), current);
    }
    names
        .into_iter()
        .map(|n| FontChoice::named(n.to_owned()))
        .collect()
}

/// What Settings' theme controls do.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ThemeAction {
    /// Chooses a theme by id; empty for Picacho's own look.
    Select(String),
    /// Opens the editor on a new theme, starting from the current look.
    New,
    /// Opens the editor on a theme.
    Edit(String),
    /// Opens the editor on a copy of a theme.
    Duplicate(String),
    /// Deletes a theme's file (asked first).
    Delete(String),
    /// Shows the themes folder in the file manager.
    OpenFolder,
    /// Reads the themes folder and the installed fonts again.
    Reload,
    /// Which palette the editor shows: the dark one (true) or the light.
    EditPalette(bool),
    /// Gives a color back to Picacho (or to the colors it is worked out from).
    ResetColor(bool, Token),
    /// Downloads the emoji font again, after it couldn't be.
    RetryEmoji,
    Save,
    Cancel,
}

/// The theme being written.
pub(super) struct ThemeEditor {
    /// The file it was opened from; None for a new theme.
    pub id: Option<String>,
    pub draft: ThemeFile,
    /// The palette shown: dark (true) or light.
    pub dark: bool,
    pub name: Entity<InputState>,
    /// A picker per palette and color.
    pub pickers: Vec<(bool, Token, Entity<ColorPickerState>)>,
    pub radii: Vec<(Radius, Entity<InputState>)>,
    pub ui_font: Entity<FontList>,
    pub mono_font: Entity<FontList>,
    pub emoji_font: Entity<FontList>,
    /// Why the last Save failed.
    pub error: Option<String>,
    _subscriptions: Vec<Subscription>,
}
impl ThemeEditor {
    fn picker(&self, dark: bool, token: Token) -> Option<&Entity<ColorPickerState>> {
        self.pickers
            .iter()
            .find(|(d, t, _)| *d == dark && *t == token)
            .map(|(.., p)| p)
    }
}

/// A radius field's text as a size: None when empty (Picacho's own),
/// Err when it isn't one.
fn radius_text(text: &str) -> Result<Option<f32>, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    match text.parse::<f32>() {
        Ok(v) if v.is_finite() && (0. ..=theme::MAX_RADIUS).contains(&v) => Ok(Some(v)),
        _ => Err(()),
    }
}

impl MailApp {
    /// The themes folder.
    pub(super) fn themes_dir(&self) -> std::path::PathBuf {
        self.themes.dir.clone()
    }
    /// Rereads the themes folder whenever it changes (computers only: a
    /// phone's themes are written by the editor, which applies them itself).
    #[cfg_attr(
        any(test, target_os = "android", target_os = "ios"),
        allow(unused_variables)
    )]
    pub(super) fn watch_themes(&self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(not(any(test, target_os = "android", target_os = "ios")))]
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(theme::WATCH_INTERVAL).await;
                let Ok(changed) = this.read_with(cx, |this, _| this.themes.changed()) else {
                    break;
                };
                if changed
                    && this
                        .update_in(cx, |this, w, cx| this.reload_themes(w, cx))
                        .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }
    /// Reads the themes folder again and draws with what it now holds.
    pub(super) fn reload_themes(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.themes = theme::Library::load(&self.themes_dir());
        self.apply_theme(w, cx);
        self.publish_theme_accent();
        cx.notify();
    }
    /// Tells the home screen widgets the chosen theme's accent, which they
    /// draw in place of the theme color's (empty when it doesn't change it).
    pub(super) fn publish_theme_accent(&self) {
        let file = self.themes.get(&self.custom_theme).map(|t| &t.file);
        let value = file
            .map(|file| {
                let [light, dark] = [false, true]
                    .map(|d| theme::resolve(Colors::builtin(d, self.accent), file.colors(d), d));
                let [base_light, base_dark] =
                    [false, true].map(|d| Colors::builtin(d, self.accent));
                if (light.accent, light.soft, dark.accent, dark.soft)
                    == (
                        base_light.accent,
                        base_light.soft,
                        base_dark.accent,
                        base_dark.soft,
                    )
                {
                    return String::new();
                }
                [light.accent, dark.accent, light.soft, dark.soft]
                    .map(|c| Hex(c).to_string())
                    .join(",")
            })
            .unwrap_or_default();
        let store = &self.backend.store;
        if store
            .preference(theme::WIDGET_ACCENT_PREFERENCE)
            .unwrap_or_default()
            != value
        {
            store.set_preference_soon(theme::WIDGET_ACCENT_PREFERENCE, &value);
            crate::manage::widgets::publish_soon(store.clone());
        }
    }
    pub(super) fn theme_action(
        &mut self,
        action: ThemeAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ThemeAction::Select(id) => {
                self.custom_theme = id;
                self.backend
                    .store
                    .set_preference_soon(theme::PREFERENCE, &self.custom_theme);
                self.apply_theme(w, cx);
                self.publish_theme_accent();
            }
            ThemeAction::New => self.open_theme_editor(None, ThemeFile::default(), w, cx),
            ThemeAction::Edit(id) => {
                if let Some(t) = self.themes.get(&id).cloned() {
                    self.open_theme_editor(Some(t.id), t.file, w, cx);
                }
            }
            ThemeAction::Duplicate(id) => {
                if let Some(t) = self.themes.get(&id).cloned() {
                    let name = t!("theme-copy-name", name = t.name());
                    let file = ThemeFile { name, ..t.file };
                    self.open_theme_editor(None, file, w, cx);
                }
            }
            ThemeAction::Delete(id) => {
                if let Err(e) = theme::delete(&self.themes_dir(), &id) {
                    self.status = t!("theme-couldnt-delete", error = e.to_string());
                }
                if self.custom_theme == id {
                    self.custom_theme.clear();
                    self.backend
                        .store
                        .set_preference_soon(theme::PREFERENCE, "");
                }
                self.reload_themes(w, cx);
            }
            ThemeAction::OpenFolder => {
                let dir = self.themes_dir();
                let opened = crate::sys::fs::create_dir_all(&dir)
                    .map_err(anyhow::Error::from)
                    .and_then(|()| open::that_detached(&dir).map_err(anyhow::Error::from));
                if let Err(e) = opened {
                    self.status = t!("theme-couldnt-open-folder", error = e.to_string());
                }
            }
            ThemeAction::Reload => {
                theme::forget_installed_fonts();
                self.reload_themes(w, cx);
                self.retry_theme_emoji(cx);
                self.refresh_font_lists(None, w, cx);
            }
            ThemeAction::EditPalette(dark) => {
                if let Some(editor) = &mut self.theme_editor {
                    editor.dark = dark;
                }
            }
            ThemeAction::ResetColor(dark, token) => {
                if let Some(editor) = &mut self.theme_editor {
                    editor.draft.colors_mut(dark).remove(&token);
                }
                self.theme_draft_changed(w, cx);
            }
            ThemeAction::RetryEmoji => self.retry_theme_emoji(cx),
            ThemeAction::Save => self.save_theme(w, cx),
            ThemeAction::Cancel => {
                if self.theme_editor.take().is_some() {
                    self.apply_theme(w, cx);
                }
            }
        }
        cx.notify();
    }
    /// Opens the editor on `file`, the theme `id` (None: a new one).
    pub(super) fn open_theme_editor(
        &mut self,
        id: Option<String>,
        file: ThemeFile,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut subscriptions = Vec::new();
        let name = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder(t!("theme-name-placeholder"))
                .default_value(file.name.clone())
        });
        subscriptions.push(cx.subscribe_in(&name, w, |this, input, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                let value = Self::value(input, cx);
                if let Some(editor) = &mut this.theme_editor {
                    editor.draft.name = value.trim().to_owned();
                    editor.error = None;
                }
                cx.notify();
            }
        }));
        let mut pickers = Vec::new();
        for dark in [false, true] {
            let shown = theme::resolve(Colors::builtin(dark, self.accent), file.colors(dark), dark);
            for token in Token::ALL {
                let picker =
                    cx.new(|cx| ColorPickerState::new(w, cx).default_value(rgb(token.get(&shown))));
                subscriptions.push(cx.subscribe_in(
                    &picker,
                    w,
                    move |this, _, event: &ColorPickerEvent, w, cx| {
                        let ColorPickerEvent::Change(Some(color)) = event else {
                            return;
                        };
                        if let Some(editor) = &mut this.theme_editor {
                            editor
                                .draft
                                .colors_mut(dark)
                                .insert(token, Hex(theme::from_hsla(*color)));
                        }
                        this.theme_draft_changed(w, cx);
                    },
                ));
                pickers.push((dark, token, picker));
            }
        }
        let mut radii = Vec::new();
        for r in Radius::ALL {
            let given = file
                .radius
                .get(&r)
                .map(|v| v.to_string())
                .unwrap_or_default();
            let input = cx.new(|cx| {
                InputState::new(w, cx)
                    .placeholder(r.builtin().to_string())
                    .default_value(given)
            });
            subscriptions.push(
                cx.subscribe_in(&input, w, move |this, input, event, w, cx| {
                    if !matches!(event, InputEvent::Change) {
                        return;
                    }
                    // What isn't a size yet (being typed) keeps the last one.
                    let Ok(value) = radius_text(&Self::value(input, cx)) else {
                        cx.notify();
                        return;
                    };
                    if let Some(editor) = &mut this.theme_editor {
                        match value {
                            Some(v) => editor.draft.radius.insert(r, v),
                            None => editor.draft.radius.remove(&r),
                        };
                    }
                    this.theme_draft_changed(w, cx);
                }),
            );
            radii.push((r, input));
        }
        let installed = theme::installed_fonts(|| cx.text_system().all_font_names());
        let font_list = |value: &Option<String>,
                         role: FontRole,
                         choices: Vec<FontChoice>,
                         subscriptions: &mut Vec<Subscription>,
                         w: &mut Window,
                         cx: &mut Context<Self>| {
            let current = value.as_deref().map(str::trim).filter(|v| !v.is_empty());
            let chosen = current
                .and_then(|c| choices.iter().position(|f| f.name.eq_ignore_ascii_case(c)))
                .map(|row| gpui_component::IndexPath::default().row(row));
            let list = cx.new(|cx| {
                FontList::new(FontItems::new(choices), chosen.into_iter().collect(), w, cx)
                    .searchable(true)
            });
            subscriptions.push(cx.subscribe_in(
                &list,
                w,
                move |this, list, event: &ComboboxEvent<FontItems>, w, cx| {
                    if let ComboboxEvent::Change(values) = event {
                        let value = values.first().map(|v| v.trim().to_owned());
                        let typed = list
                            .read(cx)
                            .selection()
                            .first()
                            .is_some_and(|(_, f)| f.typed);
                        this.set_theme_font(role, value, w, cx);
                        // A typed name joins the list, so it stays chosen
                        // once the search field clears.
                        if typed {
                            this.refresh_font_lists(Some(role), w, cx);
                        }
                    }
                },
            ));
            list
        };
        let ui_font = font_list(
            &file.font.family,
            FontRole::Interface,
            font_choices(&installed, false, file.font.family.as_deref()),
            &mut subscriptions,
            w,
            cx,
        );
        let mono_font = font_list(
            &file.font.mono,
            FontRole::Mono,
            font_choices(&installed, true, file.font.mono.as_deref()),
            &mut subscriptions,
            w,
            cx,
        );
        let emoji_font = font_list(
            &file.font.emoji,
            FontRole::Emoji,
            self.emoji_choices(file.font.emoji.as_deref()),
            &mut subscriptions,
            w,
            cx,
        );
        self.theme_editor = Some(ThemeEditor {
            id,
            draft: file,
            dark: self.dark,
            name,
            pickers,
            radii,
            ui_font,
            mono_font,
            emoji_font,
            error: None,
            _subscriptions: subscriptions,
        });
        self.menu_anim += 1;
        self.apply_theme(w, cx);
        self.find_emoji_fonts(w, cx);
    }
    /// Draws with the editor's theme as it now is, and shows the colors
    /// worked out from the ones given in their pickers.
    /// Sets one of the theme's fonts; None for the default.
    pub(super) fn set_theme_font(
        &mut self,
        role: FontRole,
        value: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = &mut self.theme_editor else {
            return;
        };
        let font = &mut editor.draft.font;
        match role {
            FontRole::Interface => font.family = value,
            FontRole::Mono => font.mono = value,
            FontRole::Emoji => font.emoji = value,
        }
        self.theme_draft_changed(w, cx);
    }
    /// Lists the installed fonts again in the editor's font lists (or in
    /// `only` one's), keeping what each has chosen: after Reload, which
    /// reads them again, and after a typed name is chosen.
    fn refresh_font_lists(
        &mut self,
        only: Option<FontRole>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = &self.theme_editor else {
            return;
        };
        let installed = theme::installed_fonts(|| cx.text_system().all_font_names());
        let font = editor.draft.font.clone();
        let lists = [
            (
                FontRole::Interface,
                editor.ui_font.clone(),
                font_choices(&installed, false, font.family.as_deref()),
                font.family,
            ),
            (
                FontRole::Mono,
                editor.mono_font.clone(),
                font_choices(&installed, true, font.mono.as_deref()),
                font.mono,
            ),
            (
                FontRole::Emoji,
                editor.emoji_font.clone(),
                self.emoji_choices(font.emoji.as_deref()),
                font.emoji,
            ),
        ];
        for (role, list, choices, current) in lists {
            if only.is_some_and(|only| only != role) {
                continue;
            }
            // As the list has it: a theme's file may write it in another case.
            let chosen: Vec<SharedString> = choices
                .iter()
                .filter(|f| {
                    current
                        .as_deref()
                        .is_some_and(|c| f.name.eq_ignore_ascii_case(c.trim()))
                })
                .map(|f| f.name.clone())
                .collect();
            list.update(cx, |list, cx| {
                list.set_items(FontItems::new(choices), w, cx);
                list.set_selected_values(&chosen, w, cx);
            });
        }
    }
    fn theme_draft_changed(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &mut self.theme_editor else {
            return;
        };
        editor.error = None;
        for dark in [false, true] {
            let given = editor.draft.colors(dark);
            let shown = theme::resolve(Colors::builtin(dark, self.accent), given, dark);
            for token in Token::ALL {
                if given.contains_key(&token) {
                    continue;
                }
                if let Some(picker) = editor.picker(dark, token) {
                    let value = rgb(token.get(&shown));
                    picker.update(cx, |p, cx| {
                        if p.value().map(theme::from_hsla) != Some(token.get(&shown)) {
                            p.set_value(value, w, cx);
                        }
                    });
                }
            }
        }
        self.apply_theme(w, cx);
        cx.notify();
    }
    /// Writes the editor's theme to its file and chooses it.
    fn save_theme(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = &mut self.theme_editor else {
            return;
        };
        let name = editor.draft.name.trim().to_owned();
        if name.is_empty() {
            editor.error = Some(t!("theme-error-name").to_owned());
            return;
        }
        if let Some((r, _)) = editor
            .radii
            .iter()
            .find(|(_, input)| radius_text(&Self::value(input, cx)).is_err())
        {
            editor.error = Some(
                t!(
                    "theme-error-radius",
                    size = r.key(),
                    max = theme::MAX_RADIUS as i64
                )
                .to_owned(),
            );
            return;
        }
        if let Err(e) = editor.draft.validate() {
            editor.error = Some(e);
            return;
        }
        let id = editor
            .id
            .clone()
            .unwrap_or_else(|| self.themes.new_id(&name));
        let dir = self.themes.dir.clone();
        if let Err(e) = theme::save(&dir, &id, &editor.draft) {
            editor.error = Some(t!("theme-couldnt-save", error = e.to_string()).to_owned());
            return;
        }
        self.theme_editor = None;
        self.custom_theme = id;
        self.backend
            .store
            .set_preference_soon(theme::PREFERENCE, &self.custom_theme);
        self.reload_themes(w, cx);
    }

    /// What reads poorly in `palette`, as sentences.
    pub(super) fn contrast_notes(&self, palette: &Colors) -> Vec<String> {
        theme::contrast_issues(palette)
            .into_iter()
            .map(|i| {
                t!(
                    "theme-contrast-low",
                    fore = i.fore.label(),
                    back = i.back.label(),
                    ratio = crate::i18n::decimal(i.ratio.into(), 1),
                    needed = crate::i18n::decimal(i.needed.into(), 1)
                )
                .to_owned()
            })
            .collect()
    }

    /// The editor, over Settings.
    pub(super) fn theme_editor_sheet(
        &self,
        corners: Corners<Pixels>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Some(editor) = &self.theme_editor else {
            return div().into_any_element();
        };
        let c = self.colors();
        let dark = editor.dark;
        let palette = theme::resolve(
            Colors::builtin(dark, self.accent),
            editor.draft.colors(dark),
            dark,
        );
        // A card of settings, as Settings' groups are, under a heading.
        let section = |title: &str, body: AnyElement| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(self.section(title))
                .child(
                    div()
                        .p_3()
                        .rounded(px(radius_lg()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .bg(rgb(c.raised))
                        .child(body),
                )
        };
        let grid = || div().grid().grid_cols(2).gap_x_4().gap_y_3();
        let given = editor.draft.colors(dark);
        let color_cell = |token: Token| {
            let picker = editor.picker(dark, token).cloned();
            let set = given.contains_key(&token);
            let value = Hex(token.get(&palette)).to_string();
            let id = format!("theme-color-{}", token.key());
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .children(picker.map(|p| ColorPicker::new(&p).accessibility_label(token.label())))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().truncate().text_size(c.ts(13.)).child(token.label()))
                        .child(
                            div()
                                .truncate()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .child(if set {
                                    value
                                } else {
                                    t!("theme-color-automatic", value = value.as_str())
                                }),
                        ),
                )
                .when(set, |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("theme-reset-{}", token.key())))
                            .role(Role::Button)
                            .aria_label(t!("theme-reset-color"))
                            .size(px(24.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius_sm()))
                            .cursor_pointer()
                            .hover(move |s| s.bg(rgb(c.surface)))
                            .child(icon_el("undo-2", 13., c.muted))
                            .tooltip(|w, cx| Tooltip::new(t!("theme-reset-color")).build(w, cx))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(
                                    Action::CustomTheme(ThemeAction::ResetColor(dark, token)),
                                    w,
                                    cx,
                                )
                            })),
                    )
                })
        };
        let color_section = |title: &str, tokens: &[Token]| {
            section(
                title,
                grid()
                    .children(tokens.iter().map(|&t| color_cell(t)))
                    .into_any_element(),
            )
        };
        let radii = grid().children(editor.radii.iter().map(|(r, input)| {
            let text = Self::value(input, cx);
            let bad = radius_text(&text).is_err();
            let shown = radius_text(&text).ok().flatten().unwrap_or(r.builtin());
            div()
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .size(px(24.))
                        .flex_shrink_0()
                        .border_2()
                        .border_color(rgb(c.accent))
                        .bg(rgb(c.soft))
                        .rounded(px(shown.min(12.))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(c.ts(13.))
                        .child(r.label()),
                )
                .child(
                    div()
                        .w(px(64.))
                        .flex_shrink_0()
                        .id(SharedString::from(format!("theme-radius-{}", r.key())))
                        .child(
                            field(Input::new(input), c, false)
                                .when(bad, |i| i.border_color(rgb(c.danger))),
                        ),
                )
        }));
        let font_row =
            |label: &str, id: &'static str, list: &Entity<FontList>, placeholder: &str| {
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .w(px(110.))
                            .flex_shrink_0()
                            .text_size(c.ts(13.))
                            .child(label.to_owned()),
                    )
                    .child(
                        div().flex_1().min_w_0().id(id).child(
                            Combobox::new(list)
                                .w_full()
                                .bg(rgb(c.bg))
                                .when(c.touch, |b| b.h(px(mobile::TOUCH)).text_size(c.ts(16.)))
                                .placeholder(placeholder.to_owned())
                                .search_placeholder(t!("theme-font-search"))
                                .menu_max_h(px(320.))
                                .cleanable(true),
                        ),
                    )
            };
        let fonts = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(font_row(
                t!("theme-font-interface"),
                "theme-font-ui",
                &editor.ui_font,
                t!("theme-font-system"),
            ))
            .child(font_row(
                t!("theme-font-mono"),
                "theme-font-mono",
                &editor.mono_font,
                t!("theme-font-default"),
            ))
            .when(!cfg!(target_family = "wasm"), |d| {
                d.child(font_row(
                    t!("theme-font-emoji"),
                    "theme-font-emoji",
                    &editor.emoji_font,
                    crate::manage::emoji_fonts::SILLYMOJI.name,
                ))
                .children(self.emoji_sample())
                .children(self.emoji_note(cx))
            })
            .children(theme::missing_fonts().into_iter().map(|f| {
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(t!("theme-font-missing", font = f.as_str()))
            }));
        let palettes = self.segmented(
            "theme-palette",
            vec![
                (
                    t!("settings-light").to_owned(),
                    Action::CustomTheme(ThemeAction::EditPalette(false)),
                    !dark,
                ),
                (
                    t!("settings-dark").to_owned(),
                    Action::CustomTheme(ThemeAction::EditPalette(true)),
                    dark,
                ),
            ],
            cx,
        );
        let notes = self.contrast_notes(&palette);
        let content = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(div().id("theme-name").flex_1().min_w(px(200.)).child(field(
                        Input::new(&editor.name),
                        c,
                        false,
                    )))
                    .child(div().w(px(200.)).child(palettes)),
            )
            .child(theme_preview(palette))
            .when(!notes.is_empty(), |d| d.child(self.theme_problems(notes)))
            .child(color_section(
                t!("theme-group-surfaces"),
                &[Token::Bg, Token::Surface, Token::Raised, Token::Border],
            ))
            .child(color_section(
                t!("theme-group-text"),
                &[Token::Text, Token::Muted],
            ))
            .child(color_section(
                t!("theme-group-accent"),
                &[
                    Token::Accent,
                    Token::AccentHover,
                    Token::OnAccent,
                    Token::Soft,
                ],
            ))
            .child(color_section(
                t!("theme-group-status"),
                &[
                    Token::Danger,
                    Token::Warning,
                    Token::Success,
                    Token::OnStatus,
                ],
            ))
            .child(color_section(t!("theme-group-hues"), &Token::HUES))
            .child(section(t!("theme-corners"), radii.into_any_element()))
            .child(section(t!("theme-fonts"), fonts.into_any_element()));
        let footer = div()
            .children(editor.error.clone().map(|e| {
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e)
            }))
            .child(div().flex_1())
            .child(self.button(
                "theme-cancel",
                t!("theme-cancel"),
                "close",
                Action::CustomTheme(ThemeAction::Cancel),
                false,
                cx,
            ))
            .child(self.button(
                "theme-save",
                t!("theme-save"),
                "check",
                Action::CustomTheme(ThemeAction::Save),
                true,
                cx,
            ));
        self.sheet_over_settings(
            settings::Sheet {
                id: "theme-editor",
                title: if editor.id.is_some() {
                    t!("theme-edit-title")
                } else {
                    t!("theme-new-title")
                },
                width: 620.,
                close: Action::CustomTheme(ThemeAction::Cancel),
            },
            content,
            Some(footer),
            corners,
            cx,
        )
    }
}

/// A small window's worth of the interface in `p`: its surfaces, text, a
/// selected row, the accent and the status colors, so a palette other than
/// the one the app shows can be seen too.
fn theme_preview(p: Colors) -> Stateful<Div> {
    let chip = |text: &str, bg: u32, fg: u32| {
        div()
            .px_2()
            .py(px(3.))
            .rounded(px(radius_xs()))
            .bg(rgb(bg))
            .text_color(rgb(fg))
            .text_size(px(11.))
            .font_weight(FontWeight::MEDIUM)
            .child(text.to_owned())
    };
    let row = |title: &str, line: &str, selected: bool| {
        div()
            .px_2()
            .py_1()
            .rounded(px(radius_sm()))
            .when(selected, |d| d.bg(rgb(p.soft)))
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.text))
                    .child(title.to_owned()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(p.muted))
                    .child(line.to_owned()),
            )
    };
    div()
        .id("theme-preview")
        .debug_selector(|| "theme-preview".into())
        .flex()
        .gap_2()
        .p_2()
        .rounded(px(radius_lg()))
        .border_1()
        .border_color(rgb(p.border))
        .bg(rgb(p.bg))
        .child(
            div()
                .w(px(96.))
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded(px(radius_md()))
                .bg(rgb(p.surface))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.accent))
                        .child(t!("theme-preview-inbox")),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(p.muted))
                        .child(t!("theme-preview-archive")),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .p_2()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(p.border))
                .bg(rgb(p.raised))
                .child(row(
                    t!("theme-preview-sender"),
                    t!("theme-preview-subject"),
                    true,
                ))
                .child(row(
                    t!("theme-preview-sender-2"),
                    t!("theme-preview-subject-2"),
                    false,
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .pt_1()
                        .child(
                            div()
                                .px_3()
                                .py_1()
                                .rounded(px(radius_md()))
                                .bg(rgb(p.accent))
                                .text_color(rgb(p.on_accent))
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(t!("theme-preview-reply")),
                        )
                        .child(chip(t!("theme-preview-archived"), p.success, p.on_status))
                        .child(chip(t!("theme-preview-deleted"), p.danger, p.on_status))
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(p.warning))
                                .child(t!("theme-preview-warning")),
                        ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn radius_fields_read_sizes_or_nothing() {
        assert_eq!(radius_text(""), Ok(None));
        assert_eq!(radius_text(" 6 "), Ok(Some(6.)));
        assert_eq!(radius_text("0"), Ok(Some(0.)));
        assert_eq!(radius_text("2.5"), Ok(Some(2.5)));
        assert!(radius_text("99").is_err());
        assert!(radius_text("-1").is_err());
        assert!(radius_text("six").is_err());
    }
}
