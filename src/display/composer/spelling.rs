//! Spelling in the composer: the language a message is checked in (chosen
//! from the footer, kept with the draft), and checking the plain text
//! editor, whose misspelled words are underlined and offered spellings on a
//! right click as the formatted editor's are.
use super::*;
use crate::manage::spelling::{self as sp, spelling};
use gpui_component::input::TextDecoration;
use gpui_component::native_menu::NativeMenu;

/// A spelling chosen from the plain editor's menu: `with` in place of
/// `word`, which starts at byte `start` (if it is still there).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = composer, no_json)]
pub(in crate::display::ui) struct UseSpelling {
    pub(in crate::display::ui) start: usize,
    pub(in crate::display::ui) word: String,
    pub(in crate::display::ui) with: String,
}

/// Accept `word` from now on (Learn spelling).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = composer, no_json)]
pub(in crate::display::ui) struct LearnSpelling {
    pub(in crate::display::ui) word: String,
}

/// Let `word` be, this session (Ignore spelling).
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = composer, no_json)]
pub(in crate::display::ui) struct IgnoreSpelling {
    pub(in crate::display::ui) word: String,
}

/// How long typing pauses before the plain text is checked again.
const PLAIN_PAUSE: Duration = Duration::from_millis(300);

/// The plain text editor's spelling: what it was last checked with, and
/// the check waiting for typing to pause (dropped, so cancelled, when
/// another replaces it).
#[derive(Default)]
pub(super) struct PlainSpelling {
    key: Option<PlainKey>,
    task: Option<Task<()>>,
}

/// What the plain text's underlines depend on.
#[derive(Clone, PartialEq)]
struct PlainKey {
    on: bool,
    language: Option<String>,
    /// The composer's revision and the text's length: an edit changes one.
    revision: u64,
    len: usize,
    /// The word at the caret's end isn't checked while typed.
    caret: usize,
    epoch: u64,
}

impl Composer {
    /// The language chosen for this message, if one (and one that reads as
    /// a language: a draft is a file anyone could have written).
    pub(in crate::display::ui) fn spell_language(&self) -> Option<&str> {
        let tag = self.draft.spell_language.as_str();
        sp::valid_tag(tag).then_some(tag)
    }

    /// Whether spelling is checked as this composer writes: Settings says
    /// so, and phones' keyboards check it themselves.
    pub(super) fn spelling_on(&self) -> bool {
        self.options.spellcheck && !self.mobile
    }

    /// Whether the plain text editor checks spelling now.
    pub(super) fn plain_spelling_on(&self) -> bool {
        self.spelling_on() && !self.draft.formatted && spelling().available(self.spell_language())
    }

    /// Checks the message's spelling as it now stands: makes the chosen
    /// language's checker (off the window's thread), tells the formatted
    /// editor how to check, and checks the plain text again when what its
    /// underlines depend on changed. Run as the composer is drawn.
    pub(super) fn sync_spelling(&mut self, cx: &mut Context<Self>) {
        let on = self.spelling_on();
        let language = self.spell_language().map(str::to_owned);
        if on
            && let Some(tag) = &language
            && !spelling().ready(Some(tag))
            && self.spell_loading.as_ref() != Some(tag)
        {
            self.spell_loading = Some(tag.clone());
            let tag = tag.clone();
            cx.spawn(async move |this, cx| {
                let loading = tag.clone();
                cx.background_spawn(async move {
                    spelling().load(&loading);
                })
                .await;
                let _ = this.update(cx, |this, cx| {
                    if this.spell_loading.as_ref() == Some(&tag) {
                        this.spell_loading = None;
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        if self.draft.formatted {
            let language = language.clone();
            self.rich
                .update(cx, |r, cx| r.set_spelling(on, language.as_deref(), cx));
        }
        self.sync_plain_spelling(language, cx);
    }

    fn sync_plain_spelling(&mut self, language: Option<String>, cx: &mut Context<Self>) {
        let on = self.plain_spelling_on();
        let body = self.body.read(cx);
        let key = PlainKey {
            on,
            language,
            revision: self.revision,
            len: body.text().len(),
            caret: body.cursor(),
            epoch: spelling().epoch(),
        };
        if self.plain_spelling.key.as_ref() == Some(&key) {
            return;
        }
        let had = !body.decorations().is_empty();
        let language = key.language.clone();
        self.plain_spelling.key = Some(key);
        if !on {
            self.plain_spelling.task = None;
            if had {
                self.body.update(cx, |s, cx| s.set_decorations(vec![], cx));
            }
            return;
        }
        let danger = self.colors.danger;
        self.plain_spelling.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PLAIN_PAUSE).await;
            // The text as it is once typing paused, read once.
            let Ok((text, caret)) = this.update(cx, |this, cx| {
                let body = this.body.read(cx);
                (body.value(), body.cursor())
            }) else {
                return;
            };
            let checked = text.clone();
            let found = cx
                .background_spawn(async move {
                    sp::plain_misspellings(&checked, language.as_deref(), Some(caret))
                })
                .await;
            let style = HighlightStyle {
                underline: Some(UnderlineStyle {
                    color: Some(rgb(danger).into()),
                    thickness: px(1.),
                    wavy: true,
                }),
                ..Default::default()
            };
            let _ = this.update(cx, |this, cx| {
                if this.draft.formatted {
                    return;
                }
                this.body.update(cx, |s, cx| {
                    // Edited meanwhile: the next check has the ranges.
                    if s.text().len() != text.len() || s.value() != text {
                        return;
                    }
                    let marks = found
                        .into_iter()
                        .map(|r| TextDecoration::new(r, style))
                        .collect();
                    s.set_decorations(marks, cx);
                });
            });
        }));
    }

    /// The plain editor's right-click menu, when it checks spelling: the
    /// spellings of a misspelled word under the pointer, Learn and Ignore,
    /// then the editing items it always has.
    pub(super) fn plain_text_menu(
        menu: NativeMenu,
        body: &Entity<TextareaState>,
        language: Option<&str>,
        cx: &App,
    ) -> NativeMenu {
        let state = body.read(cx);
        let capabilities = state.context_menu_capabilities();
        let enabled = !capabilities.is_disabled();
        let editable = enabled && !capabilities.is_readonly();
        let mut menu = menu;
        if editable && state.selected_range().is_empty() {
            let text = state.value();
            let offset = state.context_menu_offset().unwrap_or(state.cursor());
            if let Some((range, word)) = sp::word_at(&text, offset) {
                let line_start = text[..range.start].rfind('\n').map_or(0, |i| i + 1);
                let quoted = text[line_start..].trim_start().starts_with('>');
                if !quoted && spelling().misspelled(language, word) {
                    menu = Self::spelling_items(menu, range.start, word, language);
                }
            }
        }
        menu.menu_with_disabled(
            t!("composer-cut"),
            !(editable && capabilities.is_copyable()),
            Box::new(gpui_component::input::Cut),
        )
        .menu_with_disabled(
            t!("composer-copy"),
            !capabilities.is_copyable(),
            Box::new(gpui_component::input::Copy),
        )
        .menu_with_disabled(
            t!("composer-paste"),
            !editable,
            Box::new(gpui_component::input::Paste),
        )
        .separator()
        .menu(
            t!("composer-select-all"),
            Box::new(gpui_component::input::SelectAll),
        )
    }

    fn spelling_items(
        mut menu: NativeMenu,
        start: usize,
        word: &str,
        language: Option<&str>,
    ) -> NativeMenu {
        let suggestions = spelling().suggest(language, word);
        if suggestions.is_empty() {
            menu = menu.menu_with_disabled(
                t!("composer-no-spelling-suggestions"),
                true,
                Box::new(IgnoreSpelling {
                    word: word.to_owned(),
                }),
            );
        }
        for with in suggestions {
            menu = menu.menu(
                with.clone(),
                Box::new(UseSpelling {
                    start,
                    word: word.to_owned(),
                    with,
                }),
            );
        }
        menu.menu(
            t!("composer-learn-spelling"),
            Box::new(LearnSpelling {
                word: word.to_owned(),
            }),
        )
        .menu(
            t!("composer-ignore-spelling"),
            Box::new(IgnoreSpelling {
                word: word.to_owned(),
            }),
        )
        .separator()
    }

    /// Puts a spelling chosen from the plain editor's menu in place of the
    /// word, if the word is still where it was.
    pub(in crate::display::ui) fn use_spelling(
        &mut self,
        choice: &UseSpelling,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.draft.formatted || self.sending {
            return;
        }
        let end = choice.start.saturating_add(choice.word.len());
        let there = {
            let text = self.body.read(cx).value();
            text.get(choice.start..end) == Some(choice.word.as_str())
        };
        if !there || choice.with.contains(['\n', '\r']) {
            return;
        }
        self.edit(
            choice.start..end,
            &choice.with,
            choice.start + choice.with.len(),
            window,
            cx,
        );
    }

    pub(in crate::display::ui) fn learn_spelling(&mut self, word: &str, cx: &mut Context<Self>) {
        spelling().learn(word);
        cx.notify();
    }

    pub(in crate::display::ui) fn ignore_spelling(&mut self, word: &str, cx: &mut Context<Self>) {
        spelling().ignore(word);
        cx.notify();
    }

    /// Checks this message's spelling in `language` (`None`: the languages
    /// in use), kept with the draft.
    pub(in crate::display::ui) fn set_spell_language(
        &mut self,
        language: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        self.language_open = false;
        let language = language.filter(|t| sp::valid_tag(t)).unwrap_or("");
        if self.draft.spell_language != language {
            self.draft.spell_language = language.to_owned();
            self.changed(cx);
        }
        cx.notify();
    }

    /// Opens or closes the spelling language menu. Listing the languages
    /// reads folders (or asks the system), so it is done off the window's
    /// thread the first time, the menu saying so meanwhile.
    pub(in crate::display::ui) fn toggle_language_menu(&mut self, cx: &mut Context<Self>) {
        self.language_open = !self.language_open;
        if self.language_open && !spelling().languages_listed() {
            cx.spawn(async move |this, cx| {
                cx.background_spawn(async move {
                    spelling().languages();
                })
                .await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
        cx.notify();
    }

    /// The footer's spelling language button, while spelling is checked.
    pub(super) fn language_button(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.spelling_on() {
            return None;
        }
        let name = match self.spell_language() {
            Some(tag) => sp::language_name(tag),
            None => t!("composer-spelling-automatic").to_owned(),
        };
        Some(self.icon_button(
            "spell-language",
            "spell-check",
            t!("composer-spelling-language", language = name),
            self.language_open || self.spell_language().is_some(),
            cx,
            |t, _, cx| t.toggle_language_menu(cx),
        ))
    }

    /// The spelling language menu: Automatic, then each language there is
    /// a dictionary for.
    pub(super) fn language_menu(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors;
        let mobile = self.mobile;
        let chosen = self.spell_language().map(str::to_owned);
        let row = move |id: String, label: String, on: bool| {
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .role(Role::MenuItemRadio)
                .aria_label(SharedString::from(label.clone()))
                .when(on, |d| d.aria_toggled(Toggled::True))
                .min_h(px(if mobile {
                    super::super::mobile::TOUCH
                } else {
                    30.
                }))
                .px_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .text_size(px(if mobile { 17. } else { 13. }))
                .when(on, |d| {
                    d.text_color(rgb(c.accent))
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .hover(move |s| s.bg(rgb(c.soft)))
                .child(div().flex_1().min_w_0().truncate().child(label))
        };
        let note = |text: String| {
            div()
                .px_2()
                .py_1()
                .text_size(px(if mobile { 13. } else { 12. }))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut menu = self
            .popup("spell-language-menu", 280., cx, |this, cx| {
                this.language_open = false;
                cx.notify();
            })
            .max_h(px(420.))
            .overflow_y_scroll()
            .child(
                div()
                    .px_2()
                    .pb_1()
                    .text_size(px(if mobile { 13. } else { 11. }))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(t!("composer-check-spelling-in")),
            )
            .child(
                row(
                    "spell-language-auto".into(),
                    t!("composer-spelling-automatic").into(),
                    chosen.is_none(),
                )
                .on_click(cx.listener(|this, _, _, cx| this.set_spell_language(None, cx))),
            )
            .child(note(t!("composer-spelling-automatic-hint").into()))
            .child(div().h(px(1.)).my_1().bg(rgb(c.border)));
        let s = spelling();
        if !s.languages_listed() {
            return menu.child(note(t!("composer-spelling-looking").into()));
        }
        let languages = s.languages();
        // A language the draft names that has no dictionary here still
        // shows, chosen, so it can be seen and changed.
        if let Some(tag) = &chosen
            && !languages.contains(tag)
        {
            menu = menu.child(row(
                "spell-language-missing".into(),
                t!(
                    "composer-spelling-missing",
                    language = sp::language_name(tag)
                ),
                true,
            ));
        }
        if languages.is_empty() {
            return menu.child(note(t!("composer-spelling-no-dictionaries").into()));
        }
        for tag in languages {
            let pick = tag.clone();
            menu = menu.child(
                row(
                    format!("spell-language-{tag}"),
                    sp::language_name(tag),
                    chosen.as_ref() == Some(tag),
                )
                .on_click(
                    cx.listener(move |this, _, _, cx| this.set_spell_language(Some(&pick), cx)),
                ),
            );
        }
        menu
    }

    /// The plain editor's misspelled words, as underlined now (for tests).
    #[cfg(test)]
    pub(in crate::display::ui) fn plain_misspelled(&self, cx: &App) -> Vec<String> {
        let body = self.body.read(cx);
        let text = body.value();
        body.decorations()
            .iter()
            .filter_map(|d| text.get(d.range.clone()).map(str::to_owned))
            .collect()
    }
}
