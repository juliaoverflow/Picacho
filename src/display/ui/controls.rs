use super::*;

impl MailApp {
    pub(super) fn button(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &str,
        action: Action,
        primary: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let kind = if primary {
            ButtonKind::Primary
        } else {
            ButtonKind::Plain
        };
        self.button_of(id, label, icon, action, kind, cx)
    }
    /// The knob's slide for switch `id`, while it is the one just flipped.
    pub(super) fn switch_slide(&self, id: &str) -> Option<u64> {
        (self.switch_id.as_deref() == Some(id)
            && self
                .switch_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(300)))
        .then_some(self.switch_anim)
    }
    /// Marks switch `id` as just flipped, so its knob slides.
    pub(super) fn flip_switch(&mut self, id: SharedString) {
        self.switch_id = Some(id);
        self.switch_anim += 1;
        self.switch_at = Some(web_time::Instant::now());
    }
    /// `action`, once a `Modal::Confirm` with `title`, `body` and a
    /// `label`led button is confirmed.
    pub(super) fn ask(title: &str, body: String, label: &str, action: Action) -> Action {
        Action::Ask(Confirm {
            title: title.to_owned(),
            body,
            label: label.to_owned(),
            action: Rc::new(action),
        })
    }
    /// A name for a question, or the "(No title)" shown for none.
    pub(super) fn named(name: &str) -> String {
        let name = name.trim();
        if name.is_empty() {
            t!("calendar-no-title").to_owned()
        } else {
            name.to_owned()
        }
    }
    /// A button that confirms something which can't be undone: filled with
    /// the danger color, hovering in it too (a primary button recolored
    /// red took the accent color under the pointer).
    pub(super) fn danger_button(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &str,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        self.button_of(id, label, icon, action, ButtonKind::Danger, cx)
    }
    pub(super) fn button_of(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &str,
        action: Action,
        kind: ButtonKind,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let primary = kind != ButtonKind::Plain;
        let (fill, fill_hover, on_fill) = match kind {
            ButtonKind::Plain => (c.surface, c.raised, c.muted),
            ButtonKind::Primary => (c.accent, c.accent_hover, c.on_accent),
            ButtonKind::Danger => (c.danger, c.danger, c.on_status),
        };
        let icon_color = if primary {
            on_fill
        } else if matches!(&action, Action::Star(id) if self.messages.entry_of(id).is_some_and(|m| m.starred()))
        {
            c.accent
        } else {
            c.muted
        };
        settings_search::heard(label);
        // The text a Settings search result found.
        let marked = self.marks_text(label);
        let tooltip = keys(label.trim_start_matches('@'));
        let shortcut = spoken_keys(label);
        let name = spoken(label);
        let label = label.to_string();
        let id = id.into();
        let selector = id.to_string();
        let label_selector = format!("{selector}-label");
        let el = div()
            .id(id)
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(name)
            .when_some(shortcut, |d, k| d.aria_keyshortcuts(k))
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(px(if self.mobile.on { mobile::TOUCH } else { 36. }))
            .px_3()
            .rounded(px(if self.mobile.on {
                radius_lg()
            } else {
                radius_md()
            }))
            .cursor_pointer()
            .text_size(px(if self.mobile.on { 15. } else { 13. }))
            .font_weight(FontWeight::MEDIUM)
            .when_some(marked, |d, reveal| {
                d.relative()
                    .border_2()
                    .border_color(rgb(c.accent))
                    .when(reveal, |d| d.child(self.settings_mark_anchor()))
            })
            .bg(rgb(fill))
            .text_color(rgb(on_fill))
            .hover(move |s| {
                let s = s.bg(rgb(fill_hover));
                if kind == ButtonKind::Danger {
                    s.opacity(0.9)
                } else {
                    s
                }
            })
            .active(|s| s.opacity(0.75))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)));
        let el = if icon.is_empty() {
            el
        } else {
            el.child(icon_el(icon, 16., icon_color))
        };
        if label.starts_with('@') {
            el.w(px(if self.mobile.on { mobile::TOUCH } else { 34. }))
                .px_0()
                .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
        } else {
            // An address (an account's, say) is cut to fit rather than
            // pushing past what holds the button; its whole text is a
            // tooltip away.
            let address = has_address(&label);
            el.max_w_full()
                .child(one_line(label.clone()).debug_selector(move || label_selector))
                .when(address, |d| {
                    d.tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                })
        }
    }
    pub(super) fn topbar(&self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let small =
            |el: Stateful<Div>| window::no_drag(el.h(px(28.)).w(px(28.)).rounded(px(radius_sm())));
        let bar = div()
            .id("topbar")
            .flex()
            .items_center()
            .h(px(TITLEBAR_HEIGHT))
            .flex_shrink_0()
            // Room for the macOS window buttons; on Linux the window controls
            // are appended by `client_titlebar`.
            // In a web page, room for the site's own controls (its account card).
            .map(|bar| window::with_button_room(bar, 12., 12. + topbar_inset()))
            .border_b_1()
            .border_color(rgb(c.border))
            .gap_1()
            .on_click(window::on_titlebar_double_click)
            .child(img(brand().0).w(px(20.)).h(px(17.)))
            .child(
                div()
                    .ml_1()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(brand().1),
            )
            .child(self.tab_strip(cx))
            .child(small(self.button(
                "theme",
                t!("ui-switch-appearance"),
                if self.dark { "sun" } else { "moon" },
                Action::Theme,
                false,
                cx,
            )))
            .child(small(self.button(
                "about",
                t!("ui-about-picacho"),
                "info",
                Action::About,
                false,
                cx,
            )))
            .child(small(self.button(
                "accounts",
                &shortcuts::tip("@Settings", "settings", cx),
                "settings",
                Action::Settings,
                false,
                cx,
            )))
            .when(window::is_client_decorated(w), |bar| {
                bar.child(div().w(px(1.)).h(px(18.)).mx_1().bg(rgb(c.border)))
            });
        let close = self.close_listener(cx);
        window::client_titlebar(bar, c, true, close, w, cx)
    }
    /// The close control of a client-decorated title bar: the same rules as
    /// the compositor's close request, so a message that is sending is never
    /// interrupted and the draft is kept.
    pub(super) fn close_listener(
        &self,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(|this, _: &ClickEvent, w, cx| {
            #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
            if this.ask_to_close(w, cx) {
                w.remove_window();
            }
            #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
            if this.sending {
                this.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
            } else {
                this.persist_draft(cx);
                w.remove_window();
            }
        })
    }
    pub(super) fn unread_for(&self, account: &str, mailbox: &Mailbox) -> usize {
        // Starred and All Mail show no count: their mail is counted where it is.
        if mailbox.folder().is_virtual() {
            return 0;
        }
        self.unread
            .get(&(account.to_owned(), mailbox.key()))
            .copied()
            .unwrap_or_default()
    }
    pub(super) fn field(&self, label: &str, index: usize) -> impl IntoElement {
        let c = self.colors();
        div()
            .debug_selector(move || format!("form-{index}"))
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(c.muted))
                    .child(label.to_string()),
            )
            .child(
                field(Input::new(&self.form[index]), c, self.connecting)
                    .disabled(self.connecting)
                    .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                    .text_size(c.ts(13.)),
            )
    }
    pub(super) fn link(
        &self,
        id: &str,
        label: &str,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        settings_search::heard(label);
        let selector = id.to_owned();
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector(move || selector)
            .role(Role::Link)
            .aria_label(label.to_owned())
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .text_size(c.ts(12.))
            .text_color(rgb(c.accent))
            .when_some(self.marks_text(label), |d, reveal| {
                d.relative()
                    .rounded(px(radius_sm()))
                    .bg(rgba((c.accent << 8) | 0x26))
                    .when(reveal, |d| d.child(self.settings_mark_anchor()))
            })
            // A touch target tall on a phone, its words centered in it.
            .when(c.touch, |d| {
                d.min_h(px(mobile::TOUCH)).flex().items_center()
            })
            .cursor_pointer()
            .hover(|s| s.opacity(0.75))
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }
}
