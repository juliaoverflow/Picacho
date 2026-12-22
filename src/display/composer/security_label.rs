//! The message's security label (RFC 7444), chosen from those the
//! organization's policy offers (`policy::Policy::security_labels`). With
//! none offered there is nothing here, unless the draft has one already.
//! An answer starts with its original's where it is offered, and says so
//! where the two differ: no label is lowered without the writer seeing it.
use super::*;
use crate::display::ui::reader::sender_fields::security_label_chip;
use crate::manage::security_label::{self, SecurityLabel};

impl Composer {
    /// Sends the message with `label`, or without one.
    fn set_security_label(&mut self, label: Option<SecurityLabel>, cx: &mut Context<Self>) {
        if self.sending {
            return;
        }
        self.label_open = false;
        self.draft.security_label = label;
        self.changed(cx);
        cx.notify();
    }

    /// Why the message's label can't go from its account, if it can't.
    pub(super) fn security_label_problem(&self) -> Option<String> {
        let a = self.accounts.iter().find(|a| a.id == self.draft.account)?;
        security_label::check_carried(a, &self.draft)
            .err()
            .map(|e| format!("{e:#}"))
    }

    /// The label's row: what is chosen, and the choices while open.
    pub(super) fn security_label_bar(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let policy = crate::manage::policy::current();
        let offered = &policy.security_labels;
        let chosen = self.draft.security_label.as_ref();
        if offered.is_empty() && chosen.is_none() {
            return None;
        }
        let c = self.colors;
        let (text, height) = if self.mobile { (14., 44.) } else { (12., 26.) };
        let shown = |label: Option<&SecurityLabel>| match label {
            Some(l) => security_label_chip(l, px(text), Some(px(text * 24.)), c).into_any_element(),
            None => div()
                .text_color(rgb(c.muted))
                .child(t!("security-label-none"))
                .into_any_element(),
        };
        let note = self.security_label_problem().or_else(|| {
            let original = self.draft.answered_label.as_ref()?;
            (!chosen.is_some_and(|l| l.same_as(original)))
                .then(|| t!("security-label-answering", label = original.title()))
        });
        let open = self.label_open;
        let mut bar = div()
            .id("compose-security-label")
            .debug_selector(|| "compose-security-label".into())
            .flex_shrink_0()
            .px_4()
            .py_1()
            .flex()
            .flex_col()
            .gap_1()
            .border_b_1()
            .border_color(rgb(c.border))
            .text_size(px(text))
            .child(
                div()
                    .id("compose-security-label-toggle")
                    .debug_selector(|| "compose-security-label-toggle".into())
                    .role(Role::Button)
                    .aria_label(format!(
                        "{}, {}",
                        t!("security-label-choose"),
                        chosen.map_or_else(
                            || t!("security-label-none").to_owned(),
                            SecurityLabel::title
                        )
                    ))
                    .aria_expanded(open)
                    .min_h(px(height))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .child(icon_el("shield", 14., c.muted))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_color(rgb(c.muted))
                            .child(t!("security-label-choose")),
                    )
                    .child(shown(chosen))
                    .child(icon_el(
                        if open { "chevron-up" } else { "chevron-down" },
                        13.,
                        c.muted,
                    ))
                    .on_click(cx.listener(|t, _, _, cx| {
                        t.label_open = !t.label_open;
                        cx.notify();
                    })),
            );
        if open {
            let kept = chosen.filter(|l| !offered.contains(l));
            let choices = std::iter::once(None)
                .chain(kept.map(Some))
                .chain(offered.iter().map(Some));
            bar =
                bar.child(
                    div()
                        .id("compose-security-labels")
                        .role(Role::RadioGroup)
                        .aria_label(t!("security-label-choose"))
                        .max_h(px(height * 5.))
                        .overflow_y_scroll()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .children(choices.enumerate().map(|(i, label)| {
                            let on = label == chosen;
                            let set = label.cloned();
                            div()
                                .id(("compose-security-label", i))
                                .debug_selector(move || format!("compose-security-label-{i}"))
                                .role(Role::RadioButton)
                                .aria_label(label.map_or_else(
                                    || t!("security-label-none").to_owned(),
                                    SecurityLabel::title,
                                ))
                                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                                .min_h(px(height))
                                .px_2()
                                .flex()
                                .items_center()
                                .gap_1()
                                .rounded(px(radius_sm()))
                                .border_1()
                                .border_color(rgb(if on { c.accent } else { c.border }))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(c.soft)))
                                .child(shown(label))
                                .on_click(cx.listener(move |t, _, _, cx| {
                                    t.set_security_label(set.clone(), cx)
                                }))
                        })),
                );
        }
        Some(bar.when_some(note, |d, note| {
            d.child(
                div()
                    .id("compose-security-label-note")
                    .debug_selector(|| "compose-security-label-note".into())
                    .role(Role::Status)
                    .flex()
                    .items_center()
                    .gap_2()
                    .pb_1()
                    .child(icon_el("warning", 14., c.warning))
                    .child(div().flex_1().min_w_0().child(note)),
            )
        }))
    }
}

#[cfg(test)]
impl Composer {
    pub(in crate::display::ui) fn security_label_problem_for_test(&self) -> Option<String> {
        self.security_label_problem()
    }
    pub(in crate::display::ui) fn set_provider_for_test(&mut self, provider: Provider) {
        for a in &mut self.accounts {
            a.provider = provider;
        }
    }
}
