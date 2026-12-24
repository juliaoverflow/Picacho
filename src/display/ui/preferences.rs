use super::*;

impl MailApp {
    /// Shows the interface in `code` (empty: the system's language), in
    /// every window, from now on.
    pub(super) fn set_language(
        &mut self,
        code: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.backend
            .store
            .set_preference_soon(crate::i18n::PREFERENCE, &code);
        crate::i18n::set_preference(Some(&code));
        // The phone's own text for Picacho (notifications, widgets) follows,
        // and the widgets' text from the snapshot.
        #[cfg(target_os = "android")]
        crate::android::set_language(&code, true);
        crate::manage::widgets::publish_soon(self.backend.store.clone());
        // What was worded once: the app's menus, the tray's.
        cx.set_menus(menus());
        #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
        super::super::tray::relabel();
        // iOS's notification buttons, and the text fields' placeholders.
        #[cfg(target_os = "ios")]
        crate::ios::register_categories();
        reword_placeholders(window, cx);
        // Multilingual mail kept here, in the new language.
        self.follow_reading_languages(cx);
        // A right-to-left language lays the windows out mirrored.
        apply_layout_direction(cx);
        cx.refresh_windows();
    }
    /// Lays the interface out in `code`'s direction ("ltr", "rtl"; empty:
    /// the language's), in every window, from now on.
    pub(super) fn set_layout_direction(&mut self, code: String, cx: &mut Context<Self>) {
        let code = match code.as_str() {
            "ltr" | "rtl" => code,
            _ => String::new(),
        };
        self.backend
            .store
            .set_preference_soon(crate::i18n::DIRECTION_PREFERENCE, &code);
        crate::i18n::set_direction(Some(&code));
        apply_layout_direction(cx);
        cx.notify();
    }
    /// Writes mail (quotes, invitations, read receipts) in `code` (empty:
    /// the interface's language), from now on.
    pub(super) fn set_outgoing_language(&mut self, code: String, cx: &mut Context<Self>) {
        self.backend
            .store
            .set_preference_soon(crate::i18n::OUTGOING_PREFERENCE, &code);
        crate::i18n::set_outgoing(Some(&code));
        cx.notify();
    }
    pub(super) fn set_background(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::background::PREFERENCE;
        self.background = on;
        // The background process quits at once without it.
        if !on && self.start_in_background {
            self.set_start_in_background(false, cx);
        }
        // Read back at once (the shell reads it when the last window closes).
        self.backend
            .store
            .set_preference_soon(PREFERENCE, if on { "true" } else { "false" });
        #[cfg(target_os = "android")]
        crate::android::set_background(on);
        #[cfg(target_os = "ios")]
        crate::ios::set_background(on);
        // The session bus starts the background process for a push only
        // while it may run.
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        crate::manage::unified_push::reconcile();
        cx.notify();
    }
    /// Reads the system's Reduce motion and contrast again (off the UI
    /// thread: on desktops it may ask a system tool or the desktop portal),
    /// and applies them if they changed.
    pub(super) fn refresh_system_motion(&mut self, cx: &mut Context<Self>) {
        let (choice, contrast) = (self.motion, self.contrast);
        cx.spawn(async move |this, cx| {
            // Both may run commands (defaults, gsettings) or ask over D-Bus:
            // off the window.
            let (reduced, more) = cx
                .background_executor()
                .spawn(async move { (choice.reduced(), contrast.more()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.motion == choice && this.contrast == contrast {
                    Self::set_motion(reduced, cx);
                    // Media Queries 5 §11.3, §11.4: as emails see them.
                    motion::set_email_preferences(reduced, more);
                }
            });
        })
        .detach();
    }
    pub(super) fn set_motion(reduced: bool, cx: &mut Context<Self>) {
        STILL.with(|s| s.set(reduced));
        cx.set_reduce_motion(reduced);
        cx.notify();
    }
    /// Tells GPUI, and the spinners, whether to reduce motion.
    pub(super) fn apply_motion(&mut self, cx: &mut Context<Self>) {
        if self.motion == motion::Motion::System || self.contrast == motion::Contrast::System {
            // Read without holding up the window.
            self.refresh_system_motion(cx);
            return;
        }
        let reduced = self.motion.reduced();
        Self::set_motion(reduced, cx);
        motion::set_email_preferences(reduced, self.contrast.more());
    }
    /// Starts Picacho in the background at sign-in, or no longer: the
    /// system's login item is registered (or removed) off the window, and
    /// put back as it was if that fails. Running in the background comes on
    /// with it, as the background process needs it.
    pub(super) fn set_start_in_background(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::background::STARTUP_PREFERENCE;
        if on && !self.background {
            self.set_background(true, cx);
        }
        self.start_in_background = on;
        self.backend
            .store
            .set_preference_soon(STARTUP_PREFERENCE, if on { "true" } else { "false" });
        cx.notify();
        #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
        {
            let dir = self.backend.store.path.clone();
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move { super::super::autostart::set(&dir, on) })
                    .await;
                if let Err(e) = result {
                    let _ = this.update(cx, |this, cx| {
                        // Changed again meanwhile: that change stands.
                        if this.start_in_background != on {
                            return;
                        }
                        this.start_in_background = !on;
                        this.backend.store.set_preference_soon(
                            STARTUP_PREFERENCE,
                            if on { "false" } else { "true" },
                        );
                        this.notice(
                            t!(
                                "settings-couldnt-change-starting-at-sign-in",
                                error = e.to_string()
                            ),
                            true,
                            cx,
                        );
                    });
                }
            })
            .detach();
        }
    }
    pub(super) fn set_tray_icon(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::background::TRAY_PREFERENCE;
        self.tray_icon = on;
        self.backend
            .store
            .set_preference_soon(TRAY_PREFERENCE, if on { "true" } else { "false" });
        #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
        cx.defer(shell::update_tray);
        cx.notify();
    }
    pub(super) fn set_app_badge(&mut self, on: bool, cx: &mut Context<Self>) {
        self.app_badge = on;
        self.backend.store.set_preference_soon(
            super::super::badge::PREFERENCE,
            if on { "true" } else { "false" },
        );
        // Shown or cleared now, off the main thread (the preference may
        // be read from the database).
        let store = self.backend.store.clone();
        cx.background_executor()
            .spawn(async move { super::super::badge::refresh(&store) })
            .detach();
        cx.notify();
    }
    /// The theme to draw with: the one being written while the editor is
    /// open (a preview), otherwise the chosen one, if its file is there.
    pub(super) fn theme_in_use(&self) -> Option<theme::ThemeFile> {
        match &self.theme_editor {
            Some(editor) => Some(editor.draft.clone()),
            None => self.themes.get(&self.custom_theme).map(|t| t.file.clone()),
        }
    }
    pub(super) fn apply_theme(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.apply_theme_emoji(cx);
        theme::set_active(self.theme_in_use(), || cx.text_system().all_font_names());
        prompt::set_colors(self.colors());
        Theme::change(
            if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(w),
            cx,
        );
        let c = self.colors();
        for composer in &self.composers {
            composer.update(cx, |composer, cx| {
                composer.colors = c;
                cx.notify();
            });
        }
        // Through `update`, not `global_mut`: gpui-component paints from
        // `tokens`, which only `update` brings in step with `colors`.
        Theme::update(cx, |theme| {
            theme.colors.background = rgb(c.bg).into();
            theme.colors.foreground = rgb(c.text).into();
            theme.colors.input = rgb(c.border).into();
            theme.colors.border = rgb(c.border).into();
            theme.colors.primary = rgb(c.accent).into();
            theme.colors.ring = rgb(c.accent).into();
            theme.colors.muted_foreground = rgb(c.muted).into();
            theme.colors.accent = rgb(c.soft).into();
            // The app root draws its own rounded window outline and background
            // (`window::window_frame`); `Root`'s square fill would show past its
            // corners. Text fields set their background through `field`.
            theme.colors.window_border = transparent_black();
            // Scrollable areas always show a slim, quiet scrollbar.
            theme.scrollbar_mode = ScrollbarMode::Always;
            theme.colors.scrollbar = transparent_black();
            theme.colors.scrollbar_thumb = rgba((c.muted << 8) | 0x55).into();
            theme.colors.scrollbar_thumb_hover = rgba((c.muted << 8) | 0xa0).into();
            if cfg!(any(target_os = "linux", target_os = "freebsd")) {
                theme.colors.background = transparent_black();
                // Rounds `Root`'s frame, its shadow and the corners the
                // compositor treats as transparent, as `window_frame` does.
                theme.window_radius = px(window::WINDOW_RADIUS);
            }
            theme::style_components(theme);
        });
    }
}
