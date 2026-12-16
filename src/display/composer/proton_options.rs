//! A Proton message's own options, from the composer's More menu: a
//! password for recipients Proton can't write to encrypted (they read it
//! on Proton's site, Encrypt-Outside) with its hint, and when it deletes
//! itself for every recipient (expiration). A Tuta message has the
//! password alone: recipients without Tuta keys read it in a mailbox of
//! their own at Tuta.
use super::*;
use crate::manage::model::MessagePassword;

/// How long after sending a message may delete itself, in seconds.
pub(super) const EXPIRIES: [i64; 5] = [0, 3600, 86_400, 7 * 86_400, 28 * 86_400];

fn expiry_label(seconds: i64) -> &'static str {
    match seconds {
        0 => t!("composer-proton-expires-never"),
        3600 => t!("composer-proton-expires-hour"),
        86_400 => t!("composer-proton-expires-day"),
        604_800 => t!("composer-proton-expires-week"),
        _ => t!("composer-proton-expires-four-weeks"),
    }
}

/// The options' fields, while open.
pub(super) struct ProtonEditor {
    pub(super) password: Entity<InputState>,
    pub(super) hint: Entity<InputState>,
    _subscriptions: [Subscription; 2],
}

impl Composer {
    /// Whether the message goes through Proton's API, which has these.
    pub(super) fn sends_through_proton(&self) -> bool {
        self.accounts
            .iter()
            .find(|a| a.id == self.draft.account)
            .is_some_and(|a| a.provider == Provider::Proton)
    }
    /// Whether the message goes through Tuta's API, which has a password.
    pub(super) fn sends_through_tuta(&self) -> bool {
        self.accounts
            .iter()
            .find(|a| a.id == self.draft.account)
            .is_some_and(|a| a.tuta())
    }
    /// Whether the message can have a password for outside recipients.
    pub(super) fn takes_message_password(&self) -> bool {
        self.sends_through_proton() || self.sends_through_tuta()
    }

    pub(in crate::display::ui) fn open_proton_options(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(editor) = &self.proton_options {
            let input = editor.password.clone();
            input.update(cx, |s, cx| s.focus(window, cx));
            return;
        }
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(if self.sends_through_tuta() {
                    t!("composer-tuta-password")
                } else {
                    t!("composer-proton-password")
                })
        });
        let hint = cx.new(|cx| InputState::new(window, cx).placeholder(t!("composer-proton-hint")));
        let shown = self
            .draft
            .message_password
            .get()
            .unwrap_or_default()
            .to_owned();
        password.update(cx, |s, cx| {
            s.set_value(shown, window, cx);
            s.focus(window, cx);
        });
        let hint_text = self.draft.password_hint.clone();
        hint.update(cx, |s, cx| s.set_value(hint_text, window, cx));
        let on_password = cx.subscribe(&password, |this, input, e, cx| {
            if matches!(e, InputEvent::Change) {
                let text = input.read(cx).value().to_string();
                this.draft.message_password = MessagePassword::new(&text);
                this.changed(cx);
            }
        });
        let on_hint = cx.subscribe(&hint, |this, input, e, cx| {
            if matches!(e, InputEvent::Change) {
                this.draft.password_hint = input.read(cx).value().to_string();
                this.changed(cx);
            }
        });
        self.proton_options = Some(ProtonEditor {
            password,
            hint,
            _subscriptions: [on_password, on_hint],
        });
        cx.notify();
    }

    pub(in crate::display::ui) fn close_proton_options(&mut self, cx: &mut Context<Self>) {
        if self.proton_options.take().is_some() {
            cx.notify();
        }
    }

    pub(in crate::display::ui) fn set_expiry(&mut self, seconds: i64, cx: &mut Context<Self>) {
        self.draft.expires_after = (seconds > 0).then_some(seconds);
        self.changed(cx);
    }

    /// Why the Proton options can't be sent, if they can't (as last
    /// read, `snapshot`).
    pub(super) fn proton_problem(&self) -> Option<String> {
        if self.sends_through_tuta() {
            let password = self.draft.message_password.get()?;
            return crate::sync::tuta::sending::password_problem(password);
        }
        if !self.sends_through_proton() {
            return None;
        }
        let password = self.draft.message_password.get()?;
        let least = crate::sync::proton::mail_extras::MIN_PASSWORD;
        (password.chars().count() < least)
            .then(|| t!("sync-proton-password-too-short", least = least))
    }

    /// The options' bar while open; otherwise, while the message has some,
    /// a line saying so that opens it.
    pub(super) fn proton_bar(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.takes_message_password() {
            return None;
        }
        let tuta = self.sends_through_tuta();
        let c = self.colors;
        let Some(editor) = &self.proton_options else {
            let protected = self.draft.message_password.is_set();
            let expires = !tuta && self.draft.expires_after.is_some();
            if !protected && !expires {
                return None;
            }
            let said = match (protected, expires) {
                (true, _) if tuta => t!("composer-tuta-summary-password"),
                (true, true) => t!("composer-proton-summary-both"),
                (true, false) => t!("composer-proton-summary-password"),
                _ => t!("composer-proton-summary-expires"),
            };
            return Some(
                div()
                    .id("compose-proton-summary")
                    .debug_selector(|| "compose-proton-summary".into())
                    .role(Role::Button)
                    .aria_label(if tuta {
                        t!("composer-tuta-options")
                    } else {
                        t!("composer-proton-options")
                    })
                    .flex_shrink_0()
                    .px_4()
                    .py_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .text_size(px(12.))
                    .text_color(rgb(c.muted))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .child(icon_el("lock", 13., c.muted))
                    .child(div().min_w_0().truncate().child(said))
                    .on_click(cx.listener(|t, _, w, cx| t.open_proton_options(w, cx))),
            );
        };
        let chosen = self.draft.expires_after.unwrap_or(0);
        let mut choices = div().flex().flex_wrap().gap_1();
        for seconds in EXPIRIES {
            let on = chosen == seconds;
            choices = choices.child(
                div()
                    .id(SharedString::from(format!("proton-expiry-{seconds}")))
                    .debug_selector(move || format!("proton-expiry-{seconds}"))
                    .role(Role::RadioButton)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .px_2()
                    .py(px(2.))
                    .rounded(px(radius_sm()))
                    .border_1()
                    .border_color(rgb(if on { c.accent } else { c.border }))
                    .text_size(px(12.))
                    .text_color(rgb(if on { c.accent } else { c.text }))
                    .cursor_pointer()
                    .child(expiry_label(seconds))
                    .on_click(cx.listener(move |t, _, _, cx| t.set_expiry(seconds, cx))),
            );
        }
        let field = |input: &Entity<InputState>| {
            div()
                .flex_1()
                .min_w(px(120.))
                .px_2()
                .rounded(px(radius_sm()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.surface))
                .child(Input::new(input).appearance(false).disabled(self.sending))
        };
        let problem = self.proton_problem();
        Some(
            div()
                .id("compose-proton")
                .debug_selector(|| "compose-proton".into())
                .flex_shrink_0()
                .px_3()
                .py_1()
                .flex()
                .flex_col()
                .gap_1()
                .border_b_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .capture_action(
                    cx.listener(|this, _: &gpui_component::input::Escape, _, cx| {
                        this.close_proton_options(cx);
                        cx.stop_propagation();
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon_el("lock", 14., c.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(if tuta {
                                    t!("composer-tuta-options")
                                } else {
                                    t!("composer-proton-options")
                                }),
                        )
                        .child(self.icon_button(
                            "proton-options-close",
                            "close",
                            t!("composer-custom-headers-close"),
                            false,
                            cx,
                            |t, _, cx| t.close_proton_options(cx),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(field(&editor.password))
                        // Tuta has no hint, nor expiration.
                        .when(!tuta, |d| d.child(field(&editor.hint))),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(if problem.is_some() { c.danger } else { c.muted }))
                        .child(problem.unwrap_or_else(|| {
                            if tuta {
                                t!("composer-tuta-password-caption").to_owned()
                            } else {
                                t!("composer-proton-password-caption").to_owned()
                            }
                        })),
                )
                .when(!tuta, |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(c.muted))
                                    .child(t!("composer-proton-expires")),
                            )
                            .child(choices),
                    )
                }),
        )
    }
}

#[cfg(test)]
impl Composer {
    pub(in crate::display::ui) fn type_message_password(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_proton_options(window, cx);
        let input = self.proton_options.as_ref().expect("open").password.clone();
        input.update(cx, |s, cx| s.set_value(text.to_owned(), window, cx));
    }
}
