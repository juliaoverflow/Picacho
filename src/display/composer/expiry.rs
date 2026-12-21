//! When the message loses its validity (RFC 10080's Expires header),
//! chosen from the More menu with Send Later's picker: recipients' apps
//! may show it quieter after that. A banner says when, and takes it off.
use super::*;

impl Composer {
    /// Opens the picker for when the message expires.
    pub(in crate::display::ui) fn open_expiry(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.sending {
            return;
        }
        self.open_picker(true, window, cx);
        cx.notify();
    }

    /// Sets when the message expires, or (`None`) that it doesn't.
    pub(in crate::display::ui) fn set_expiry_at(
        &mut self,
        at: Option<i64>,
        cx: &mut Context<Self>,
    ) {
        self.close_later();
        self.draft.expires_at = at;
        self.changed(cx);
        cx.notify();
    }

    /// While an expiry is set: when, a way to change it and one to drop it.
    pub(super) fn expiry_banner(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let at = self.draft.expires_at?;
        let c = self.colors;
        let when = crate::manage::composing::describe_later(at, chrono::Local::now());
        let action = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .role(Role::Button)
                .px_2()
                .py(px(3.))
                .rounded(px(radius_xs()))
                .flex_shrink_0()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.accent))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.border)))
                .child(label)
        };
        Some(
            div()
                .id("compose-expiry")
                .debug_selector(|| "compose-expiry".into())
                .flex_shrink_0()
                .px_4()
                .py_2()
                .flex()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.soft))
                .text_size(px(12.))
                .child(icon_el("expired", 14., c.accent))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(t!("composer-expires-on", when = when)),
                )
                .child(
                    action("compose-expiry-change", t!("composer-change-expiry"))
                        .on_click(cx.listener(|this, _, w, cx| this.open_expiry(w, cx))),
                )
                .child(
                    action("compose-no-expiry", t!("composer-remove-expiry"))
                        .on_click(cx.listener(|this, _, _, cx| this.set_expiry_at(None, cx))),
                ),
        )
    }
}
