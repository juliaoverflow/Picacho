//! Themes in the window: writing one in Settings' editor previews it as it
//! changes, saves its file and chooses it; editing the file reloads it;
//! Cancel, Escape and closing Settings leave the chosen theme as it was;
//! deleting it goes back to Picacho's own look.
use super::tests::{act, frame, two_accounts};
use super::theme::{self, Hex, Radius, Token};
use super::theme_editor::{FontRole, ThemeAction};
use super::*;
use std::prelude::v1::test;

#[test]
fn font_lists_offer_installed_fonts_and_the_one_named() {
    use super::theme_editor::{FontItems, font_choices};
    let installed = vec!["Inter".to_owned(), "JetBrains Mono".to_owned()];
    let names = |mono, current| -> Vec<String> {
        font_choices(&installed, mono, current)
            .into_iter()
            .map(|f| f.name.to_string())
            .collect()
    };
    assert_eq!(names(false, None), ["Inter", "JetBrains Mono"]);
    assert_eq!(names(true, None), ["monospace", "Inter", "JetBrains Mono"]);
    // Installed already: listed once.
    assert_eq!(names(false, Some("inter")), ["Inter", "JetBrains Mono"]);
    // Not installed: still listed, so it shows as chosen.
    assert_eq!(
        names(true, Some("Fira Code")),
        ["monospace", "Fira Code", "Inter", "JetBrains Mono"]
    );

    // What is typed is offered last when no family has that name, so
    // Enter takes the first family found.
    let mut items = FontItems::new(font_choices(&installed, false, None));
    let shown = |items: &[super::theme_editor::FontChoice]| -> Vec<(String, bool)> {
        items
            .iter()
            .map(|f| (f.name.to_string(), f.typed))
            .collect()
    };
    assert_eq!(
        shown(items.search("int")),
        [("Inter".into(), false), ("int".into(), true)]
    );
    assert_eq!(shown(items.search(" inter ")), [("Inter".into(), false)]);
    assert_eq!(
        shown(items.search("Fira Code")),
        [("Fira Code".into(), true)]
    );
    assert_eq!(items.search("").len(), 2);
}

fn theme_action(action: ThemeAction) -> Action {
    Action::CustomTheme(action)
}

/// Picks `hex` for `token` in the editor's palette (dark or light), as
/// choosing it in its color picker does.
fn pick(view: &Entity<MailApp>, dark: bool, token: Token, hex: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |this, w, cx| {
        let editor = this.theme_editor.as_ref().unwrap();
        let (.., picker) = editor
            .pickers
            .iter()
            .find(|(d, t, _)| *d == dark && *t == token)
            .unwrap();
        picker.clone().update(cx, |p, cx| p.commit_hex(hex, w, cx));
    });
    cx.run_until_parked();
}

#[gpui::test]
fn a_theme_written_in_settings_is_previewed_saved_and_chosen(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    act(&view, Action::SetAppearance(Appearance::Light), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Appearance), cx);
    frame(cx);
    // The gallery: Picacho's own look, chosen, and a card for a new theme.
    assert!(cx.debug_bounds("theme-gallery").is_some());
    assert!(cx.debug_bounds("theme-card-picacho").is_some());
    assert!(cx.debug_bounds("theme-new").is_some());
    assert!(
        cx.debug_bounds("theme-edit").is_none(),
        "nothing to edit yet"
    );
    let builtin = view.read_with(cx, |this, _| this.colors());

    act(&view, theme_action(ThemeAction::New), cx);
    frame(cx);
    assert!(cx.debug_bounds("theme-editor").is_some());
    assert!(cx.debug_bounds("theme-preview").is_some());
    // Nothing given yet: the app looks as it did.
    view.read_with(cx, |this, _| assert_eq!(this.colors(), builtin));

    // A new accent shows at once, with its hover and tint worked out.
    pick(&view, false, Token::Accent, "#1f6f8b", cx);
    view.read_with(cx, |this, cx| {
        let c = this.colors();
        assert_eq!(c.accent, 0x1f6f8b);
        assert_ne!(c.accent_hover, builtin.accent_hover);
        assert_ne!(c.soft, builtin.soft);
        assert_eq!(c.bg, builtin.bg);
        // The worked-out colors' pickers show them.
        let editor = this.theme_editor.as_ref().unwrap();
        let hover = editor
            .pickers
            .iter()
            .find(|(d, t, _)| !*d && *t == Token::AccentHover)
            .unwrap();
        assert_eq!(
            hover.2.read(cx).value().map(theme::from_hsla),
            Some(c.accent_hover)
        );
    });
    // Corners and fonts too.
    view.update_in(cx, |this, w, cx| {
        let editor = this.theme_editor.as_ref().unwrap();
        let md = editor
            .radii
            .iter()
            .find(|(r, _)| *r == Radius::Md)
            .unwrap()
            .1
            .clone();
        MailApp::set(&md, "3", w, cx);
        // The fixed-width list offers `monospace` first, then the
        // installed fonts; choosing one sets it.
        let first = editor.mono_font.read(cx).selection().is_empty();
        assert!(first, "nothing chosen yet");
        this.set_theme_font(FontRole::Mono, Some("monospace".into()), w, cx);
        this.set_theme_font(FontRole::Emoji, Some("system".into()), w, cx);
    });
    cx.run_until_parked();
    assert_eq!(radius_md(), 3.);
    assert_eq!(theme::mono_font().as_deref(), Some("monospace"));

    // A theme needs a name.
    act(&view, theme_action(ThemeAction::Save), cx);
    view.read_with(cx, |this, _| {
        assert!(this.theme_editor.as_ref().unwrap().error.is_some())
    });
    view.update_in(cx, |this, w, cx| {
        let name = this.theme_editor.as_ref().unwrap().name.clone();
        MailApp::set(&name, "Harbor", w, cx);
    });
    cx.run_until_parked();
    act(&view, theme_action(ThemeAction::Save), cx);

    let dir = view.read_with(cx, |this, _| this.themes.dir.clone());
    let saved =
        theme::ThemeFile::parse(&crate::sys::fs::read_to_string(dir.join("harbor.json")).unwrap())
            .unwrap();
    assert_eq!(saved.name, "Harbor");
    assert_eq!(saved.light.get(&Token::Accent), Some(&Hex(0x1f6f8b)));
    // Only what was given is written: worked-out colors stay worked out.
    assert_eq!(saved.light.len(), 1);
    assert_eq!(saved.radius.get(&Radius::Md), Some(&3.));
    assert_eq!(saved.font.mono.as_deref(), Some("monospace"));
    assert_eq!(saved.font.emoji.as_deref(), Some("system"));
    view.read_with(cx, |this, _| {
        assert!(this.theme_editor.is_none());
        assert_eq!(this.custom_theme, "harbor");
        assert_eq!(this.colors().accent, 0x1f6f8b);
    });
    // It joins the gallery, chosen, with its own actions.
    frame(cx);
    assert!(cx.debug_bounds("theme-card-harbor").is_some());
    assert!(cx.debug_bounds("theme-edit").is_some());
    cx.run_until_parked();
    assert_eq!(
        store.preference(theme::PREFERENCE).as_deref(),
        Some("harbor")
    );
    // The widgets take its accent.
    let widget_accent = store
        .preference(theme::WIDGET_ACCENT_PREFERENCE)
        .unwrap_or_default();
    assert!(widget_accent.starts_with("#1f6f8b,"), "{widget_accent}");

    // Editing the file elsewhere: read again (the watcher's job while
    // Picacho runs).
    crate::sys::fs::write(
        dir.join("harbor.json"),
        r##"{ "name": "Harbor", "light": { "accent": "#7a3e9d", "bg": "#f3f1ec" } }"##,
    )
    .unwrap();
    view.read_with(cx, |this, _| assert!(this.themes.changed()));
    view.update_in(cx, |this, w, cx| this.reload_themes(w, cx));
    view.read_with(cx, |this, _| {
        let c = this.colors();
        assert_eq!((c.accent, c.bg), (0x7a3e9d, 0xf3f1ec));
    });
    assert_eq!(radius_md(), 10., "the file no longer changes corners");
    assert_eq!(theme::mono_font(), None);

    // A broken file is reported, not applied, and the others stay.
    crate::sys::fs::write(dir.join("broken.json"), r##"{ "light": { "bg": "red" } }"##).unwrap();
    view.update_in(cx, |this, w, cx| this.reload_themes(w, cx));
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.themes.errors.len(), 1);
        assert_eq!(this.colors().accent, 0x7a3e9d);
    });
    assert!(cx.debug_bounds("theme-problems").is_some());

    // Back to Picacho's own look, and to the theme.
    act(&view, theme_action(ThemeAction::Select(String::new())), cx);
    view.read_with(cx, |this, _| assert_eq!(this.colors(), builtin));
    act(
        &view,
        theme_action(ThemeAction::Select("harbor".into())),
        cx,
    );
    view.read_with(cx, |this, _| assert_eq!(this.colors().accent, 0x7a3e9d));

    // Deleting the chosen theme goes back to Picacho's look.
    act(
        &view,
        theme_action(ThemeAction::Delete("harbor".into())),
        cx,
    );
    assert!(!dir.join("harbor.json").exists());
    view.read_with(cx, |this, _| {
        assert!(this.custom_theme.is_empty());
        assert_eq!(this.colors(), builtin);
    });
    cx.run_until_parked();
    assert_eq!(store.preference(theme::PREFERENCE).as_deref(), Some(""));
    assert_eq!(
        store.preference(theme::WIDGET_ACCENT_PREFERENCE).as_deref(),
        Some("")
    );
}

#[gpui::test]
fn leaving_the_editor_without_saving_keeps_the_chosen_look(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    act(&view, Action::SetAppearance(Appearance::Dark), cx);
    act(&view, Action::Settings, cx);
    let builtin = view.read_with(cx, |this, _| this.colors());

    // Cancel.
    act(&view, theme_action(ThemeAction::New), cx);
    pick(&view, true, Token::Bg, "#000000", cx);
    view.read_with(cx, |this, _| assert_eq!(this.colors().bg, 0x000000));
    act(&view, theme_action(ThemeAction::Cancel), cx);
    view.read_with(cx, |this, _| {
        assert!(this.theme_editor.is_none());
        assert_eq!(this.colors(), builtin);
    });

    // Escape.
    act(&view, theme_action(ThemeAction::New), cx);
    pick(&view, true, Token::Bg, "#000000", cx);
    view.update_in(cx, |this, w, cx| this.close(w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.theme_editor.is_none());
        assert!(
            this.modal == Some(Modal::Settings),
            "only the editor closed"
        );
        assert_eq!(this.colors(), builtin);
    });

    // Settings closing under it.
    act(&view, theme_action(ThemeAction::New), cx);
    pick(&view, true, Token::Bg, "#000000", cx);
    // The light palette is edited apart, and doesn't show in dark mode.
    act(&view, theme_action(ThemeAction::EditPalette(false)), cx);
    pick(&view, false, Token::Bg, "#ffffff", cx);
    view.read_with(cx, |this, _| assert_eq!(this.colors().bg, 0x000000));
    view.update(cx, |this, cx| {
        this.modal = None;
        cx.notify();
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.theme_editor.is_none());
        assert_eq!(this.colors(), builtin);
    });
    // Nothing was written.
    let dir = view.read_with(cx, |this, _| this.themes.dir.clone());
    assert!(theme::Library::load(&dir).themes.is_empty());
}

#[gpui::test]
fn a_reset_color_goes_back_to_being_worked_out(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    act(&view, Action::SetAppearance(Appearance::Light), cx);
    act(&view, Action::Settings, cx);
    act(&view, theme_action(ThemeAction::New), cx);
    pick(&view, false, Token::Accent, "#1f6f8b", cx);
    let worked_out = view.read_with(cx, |this, _| this.colors().soft);
    pick(&view, false, Token::Soft, "#ff00ff", cx);
    view.read_with(cx, |this, _| assert_eq!(this.colors().soft, 0xff00ff));
    act(
        &view,
        theme_action(ThemeAction::ResetColor(false, Token::Soft)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.colors().soft, worked_out);
        let editor = this.theme_editor.as_ref().unwrap();
        assert!(!editor.draft.light.contains_key(&Token::Soft));
    });
    frame(cx);
    assert!(cx.debug_bounds("theme-color-soft").is_some());
}

#[gpui::test]
fn a_themes_emoji_font_is_previewed_and_missed_when_not_installed(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Appearance), cx);
    act(&view, theme_action(ThemeAction::New), cx);
    cx.run_until_parked();
    let names = view.read_with(cx, |this, _| {
        this.emoji_choices(Some("No Such Font"))
            .into_iter()
            .map(|c| c.name.to_string())
            .collect::<Vec<_>>()
    });
    assert_eq!(names[..3], ["Sillymoji", "Sillymoji Extended", "system"]);
    assert_eq!(names.last().map(String::as_str), Some("No Such Font"));

    let choose = |name: &str, cx: &mut VisualTestContext| {
        view.update_in(cx, |this, w, cx| {
            this.set_theme_font(FontRole::Emoji, Some(name.into()), w, cx)
        });
        cx.run_until_parked();
        frame(cx);
    };
    choose("No Such Font", cx);
    assert!(cx.debug_bounds("emoji-problem").is_some());
    choose("system", cx);
    assert!(cx.debug_bounds("emoji-problem").is_none());
    assert!(cx.debug_bounds("emoji-sample").is_some());

    // A name in another case is the one listed.
    view.update_in(cx, |this, w, cx| {
        this.set_theme_font(FontRole::Emoji, Some("sillymoji extended".into()), w, cx);
        this.handle(theme_action(ThemeAction::Reload), w, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |this, cx| {
        let list = this.theme_editor.as_ref().unwrap().emoji_font.read(cx);
        let chosen: Vec<_> = list.selection().iter().map(|(_, f)| &*f.name).collect();
        assert_eq!(chosen, ["Sillymoji Extended"]);
    });

    // Left without saving: back to the chosen look's.
    choose("No Such Font", cx);
    act(&view, theme_action(ThemeAction::Cancel), cx);
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("emoji-problem").is_none());
}
