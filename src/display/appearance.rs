//! Settings → Appearance: light or dark, the theme (a gallery of Picacho's
//! own look and the themes folder's, each drawn in its own colors), the
//! accent color, the toolbars (`toolbar::toolbar_rows`), and motion and
//! contrast.
use super::theme::{self, Token};
use super::theme_editor::ThemeAction;
use super::*;

/// A theme card's width.
const CARD_WIDTH: f32 = 120.;
/// The height of the little window drawn on a theme card.
const PREVIEW_HEIGHT: f32 = 68.;

impl MailApp {
    pub(super) fn appearance_page(&self, cx: &Context<Self>) -> AnyElement {
        let mode = self
            .segmented(
                "appearance",
                [
                    (Appearance::System, t!("settings-automatic")),
                    (Appearance::Light, t!("settings-light")),
                    (Appearance::Dark, t!("settings-dark")),
                ]
                .into_iter()
                .map(|(a, label)| {
                    (
                        label.to_owned(),
                        Action::SetAppearance(a),
                        self.appearance == a,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(320.));
        let motion = self
            .segmented(
                "reduce-motion",
                [
                    super::motion::Motion::System,
                    super::motion::Motion::Reduced,
                    super::motion::Motion::Full,
                ]
                .into_iter()
                .map(|m| (m.label().to_owned(), Action::SetMotion(m), self.motion == m))
                .collect(),
                cx,
            )
            .max_w(px(320.));
        let contrast = self
            .segmented(
                "email-contrast",
                [
                    super::motion::Contrast::System,
                    super::motion::Contrast::More,
                    super::motion::Contrast::Standard,
                ]
                .into_iter()
                .map(|c| {
                    (
                        c.label().to_owned(),
                        Action::SetContrast(c),
                        self.contrast == c,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(320.));
        self.settings_column()
            .child(self.settings_group(t!("settings-theme"), self.theme_rows(mode, cx)))
            .child(self.settings_group(
                t!("settings-accent-color"),
                Rows::new().row(self.accent_swatches(cx)),
            ))
            .child(self.settings_group(t!("toolbar-toolbars"), self.toolbar_rows(cx)))
            .child(
                self.settings_group(
                    t!("settings-accessibility"),
                    Rows::new()
                        .row(self.setting_row(t!("settings-reduce-motion"), "", motion))
                        .row(self.setting_row(t!("settings-contrast-in-emails"), "", contrast)),
                ),
            )
            .into_any_element()
    }

    /// The theme group: the gallery, what can be done with the chosen
    /// theme, where the files are, and anything wrong with them.
    fn theme_rows(&self, mode: Div, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let chosen = self.themes.get(&self.custom_theme);
        let builtin = |dark| Colors::builtin(dark, self.accent);
        let mut cards = vec![
            self.theme_card(
                "theme-card-picacho",
                t!("theme-picacho"),
                builtin(self.dark),
                theme::Radius::Md.builtin(),
                chosen.is_none(),
                ThemeAction::Select(String::new()),
                cx,
            )
            .into_any_element(),
        ];
        cards.extend(self.themes.themes.iter().map(|t| {
            let palette = theme::resolve(builtin(self.dark), t.file.colors(self.dark), self.dark);
            let radius = t
                .file
                .radius
                .get(&theme::Radius::Md)
                .copied()
                .unwrap_or(theme::Radius::Md.builtin());
            self.theme_card(
                &format!("theme-card-{}", t.id),
                t.name(),
                palette,
                radius,
                chosen.is_some_and(|ch| ch.id == t.id),
                ThemeAction::Select(t.id.clone()),
                cx,
            )
            .into_any_element()
        }));
        cards.push(self.new_theme_card(cx).into_any_element());
        let gallery = div()
            .id("theme-gallery")
            .debug_selector(|| "theme-gallery".into())
            .role(Role::RadioGroup)
            .aria_label(t!("settings-theme"))
            .flex()
            .flex_wrap()
            .gap_3()
            .children(cards);

        // The chosen theme's own actions, beside its name.
        let actions = chosen.map(|t| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(120.))
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(t.name().to_owned()),
                )
                .child(self.small_button(
                    "theme-edit".into(),
                    t!("theme-edit"),
                    "compose",
                    Action::CustomTheme(ThemeAction::Edit(t.id.clone())),
                    cx,
                ))
                .child(self.small_button(
                    "theme-duplicate".into(),
                    t!("theme-duplicate"),
                    "copy",
                    Action::CustomTheme(ThemeAction::Duplicate(t.id.clone())),
                    cx,
                ))
                .child(self.small_button(
                    "theme-delete".into(),
                    t!("theme-delete"),
                    "trash",
                    Self::ask(
                        t!("theme-delete-title"),
                        t!("theme-delete-body", name = t.name()).to_owned(),
                        t!("theme-delete"),
                        Action::CustomTheme(ThemeAction::Delete(t.id.clone())),
                    ),
                    cx,
                ))
        });

        // Where the files are (a phone's are only written by the editor).
        let folder = (!self.mobile.on).then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!(
                            "theme-caption",
                            folder = home_relative(&self.themes.dir)
                        )),
                )
                .child(self.small_button(
                    "theme-folder".into(),
                    t!("theme-open-folder"),
                    "folder-open",
                    Action::CustomTheme(ThemeAction::OpenFolder),
                    cx,
                ))
                .child(self.small_button(
                    "theme-reload".into(),
                    t!("theme-reload"),
                    "refresh",
                    Action::CustomTheme(ThemeAction::Reload),
                    cx,
                ))
        });

        let mut problems: Vec<String> = self
            .themes
            .errors
            .iter()
            .map(|(file, e)| t!("theme-file-error", file = file.as_str(), error = e.as_str()))
            .collect();
        if chosen.is_some() && self.theme_editor.is_none() {
            problems.extend(
                theme::missing_fonts()
                    .into_iter()
                    .map(|f| t!("theme-font-missing", font = f.as_str())),
            );
            problems.extend(self.contrast_notes(&c));
        }

        Rows::new()
            .row(self.setting_row(t!("settings-appearance-mode"), "", mode))
            .row(gallery)
            .when_some(actions, |rows, a| rows.row(a))
            .when(!problems.is_empty(), |rows| {
                rows.row(self.theme_problems(problems))
            })
            .when_some(
                self.emoji_note(cx).filter(|_| self.theme_editor.is_none()),
                |rows, note| rows.row(note),
            )
            .when_some(folder, |rows, f| rows.row(f))
    }

    /// A theme drawn as a little window in its own colors and corners,
    /// with its name; choosing it makes it the theme.
    #[allow(clippy::too_many_arguments)]
    fn theme_card(
        &self,
        id: &str,
        name: &str,
        p: Colors,
        radius: f32,
        selected: bool,
        action: ThemeAction,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let bar = |width: f32, color: u32| {
            div()
                .h(px(4.))
                .w(relative(width))
                .rounded_full()
                .bg(rgb(color))
        };
        let preview = div()
            .h(px(PREVIEW_HEIGHT))
            .w_full()
            .flex()
            .gap(px(4.))
            .p(px(5.))
            .rounded(px(radius_md()))
            .bg(rgb(p.bg))
            .border_1()
            .border_color(rgb(p.border))
            .overflow_hidden()
            // The sidebar.
            .child(
                div()
                    .w(px(30.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .p(px(4.))
                    .rounded(px((radius * 0.5).min(6.)))
                    .bg(rgb(p.surface))
                    .child(bar(1., p.accent))
                    .child(bar(0.8, p.muted))
                    .child(bar(0.6, p.muted)),
            )
            // The list: a selected row, a row, and a button.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .p(px(4.))
                    .rounded(px((radius * 0.5).min(6.)))
                    .bg(rgb(p.raised))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .p(px(3.))
                            .rounded(px((radius * 0.3).min(4.)))
                            .bg(rgb(p.soft))
                            .child(bar(0.7, p.text))
                            .child(bar(0.9, p.muted)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .px(px(3.))
                            .child(bar(0.6, p.text))
                            .child(bar(0.8, p.muted)),
                    )
                    .child(div().flex_1())
                    .child(
                        div().flex().justify_end().child(
                            div()
                                .h(px(10.))
                                .w(px(28.))
                                .rounded(px((radius * 0.5).min(5.)))
                                .bg(rgb(p.accent)),
                        ),
                    ),
            );
        let selector = id.to_owned();
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector(move || selector)
            .role(Role::RadioButton)
            .aria_label(name.to_owned())
            .aria_selected(selected)
            .aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .focusable()
            .tab_stop(true)
            .w(px(CARD_WIDTH))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(5.))
            .rounded(px(radius_lg()))
            .border_2()
            .border_color(rgb(if selected { c.accent } else { c.raised }))
            .cursor_pointer()
            .when(!selected, |d| {
                d.hover(move |s| s.border_color(rgb(c.border)))
            })
            .focus_visible(move |s| s.border_color(rgb(c.accent)))
            .child(preview)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(2.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if selected { c.text } else { c.muted }))
                            .child(name.to_owned()),
                    )
                    .when(selected, |d| d.child(icon_el("check", 13., c.accent))),
            )
            .on_click(cx.listener(move |this, _, w, cx| {
                this.handle(Action::CustomTheme(action.clone()), w, cx)
            }))
    }

    /// The gallery's last card: a new theme, starting from the current look.
    fn new_theme_card(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id("theme-new")
            .debug_selector(|| "theme-new".into())
            .role(Role::Button)
            .aria_label(t!("theme-new"))
            .focusable()
            .tab_stop(true)
            .w(px(CARD_WIDTH))
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(5.))
            .rounded(px(radius_lg()))
            .border_2()
            .border_color(rgb(c.raised))
            .cursor_pointer()
            .hover(move |s| s.border_color(rgb(c.border)))
            .focus_visible(move |s| s.border_color(rgb(c.accent)))
            .child(
                div()
                    .h(px(PREVIEW_HEIGHT))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(c.border))
                    .child(icon_el("plus", 20., c.muted)),
            )
            .child(
                div()
                    .px(px(2.))
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(c.muted))
                    .child(t!("theme-new")),
            )
            .on_click(cx.listener(|this, _, w, cx| {
                this.handle(Action::CustomTheme(ThemeAction::New), w, cx)
            }))
    }

    /// What is wrong with the themes, in one quiet box.
    pub(super) fn theme_problems(&self, problems: Vec<String>) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id("theme-problems")
            .debug_selector(|| "theme-problems".into())
            .flex()
            .gap_2()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .child(icon_el("warning", 14., c.warning))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .children(problems.into_iter().map(|p| div().child(p))),
            )
    }

    /// The accent colors, as swatches. A theme with its own accent outranks
    /// them, which they say.
    fn accent_swatches(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let overridden =
            theme::active().is_some_and(|t| t.colors(self.dark).contains_key(&Token::Accent));
        let swatches = div()
            .flex()
            .flex_wrap()
            .gap_3()
            .when(overridden, |d| d.opacity(0.5))
            .children(Accent::ALL.map(|accent| {
                let (color, .., on_color) = accent.colors(self.dark);
                let active = self.accent == accent;
                div()
                    .id(SharedString::from(format!("accent-{}", accent.key())))
                    .role(Role::RadioButton)
                    .aria_label(accent.label())
                    .aria_selected(active)
                    .size(px(30.))
                    .rounded_full()
                    .p(px(3.))
                    .border_2()
                    .border_color(rgb(if active { color } else { c.raised }))
                    .cursor_pointer()
                    .child(
                        div()
                            .size_full()
                            .rounded_full()
                            .bg(rgb(color))
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(active, |d| d.child(icon_el("check", 12., on_color))),
                    )
                    .tooltip(move |w, cx| Tooltip::new(accent.label()).build(w, cx))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::SetAccent(accent), w, cx)
                    }))
            }));
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(swatches)
            .when(overridden, |d| {
                d.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("settings-theme-color-overridden")),
                )
            })
    }
}

/// `path` with the home folder written `~`, as people know it.
fn home_relative(path: &std::path::Path) -> String {
    let home = directories::BaseDirs::new().map(|d| d.home_dir().to_owned());
    match home.as_deref().and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => path.display().to_string(),
    }
}
