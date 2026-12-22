//! What a message's sender says of it: its security label (RFC 7444),
//! marked in rows and across the top of the message; who wrote it, where
//! that isn't who it's from (RFC 9057); and what kind of message it is (RFC
//! 3458). All claims, worded so, and From's address always beside another
//! writer's name (`manage::author`).
use super::*;
use crate::manage::author::Author;
use crate::manage::security_label::SecurityLabel;

/// Done once: reads these from mail downloaded before they were kept.
const BACKFILL_PREFERENCE: &str = "sender_fields_backfilled";

/// A label's marking in its own colors, cut short at `max` wide.
pub(in crate::display) fn security_label_chip(
    label: &SecurityLabel,
    size: Pixels,
    max: Option<Pixels>,
    c: Colors,
) -> Div {
    let (fg, bg) = label.colors();
    div()
        .flex_shrink_0()
        .when_some(max, |d, max| d.max_w(max))
        .min_w_0()
        .px(size * 0.5)
        .py(px(1.))
        .rounded(px(radius_xs()))
        .border_1()
        .border_color(rgb(c.border))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(size)
        .font_weight(FontWeight::SEMIBOLD)
        .child(div().min_w_0().truncate().child(label.title()))
}

/// Across the top of a message: the label, and that it is the sender's
/// word.
pub(in crate::display) fn security_label_banner(m: &Mail, c: Colors) -> Option<Stateful<Div>> {
    let label = m.security_label()?;
    let (fg, bg) = label.colors();
    let title = label.title();
    Some(
        div()
            .id("security-label-banner")
            .debug_selector(|| "security-label-banner".into())
            .role(Role::Region)
            .aria_label(t!("security-label-spoken", label = title.clone()))
            .mb_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(
                div()
                    .w_full()
                    .px_3()
                    .py(px(5.))
                    .rounded(px(radius_sm()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(bg))
                    .text_color(rgb(fg))
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::BOLD)
                    .text_center()
                    .whitespace_normal()
                    .child(title),
            )
            .child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(if label.repeated {
                        t!("security-label-repeated")
                    } else {
                        t!("security-label-claim")
                    }),
            ),
    )
}

/// Who `m` says wrote it, where that is someone From doesn't name.
pub(in crate::display) fn author_text(m: &Mail) -> Option<String> {
    let others = m.other_authors();
    if others.is_empty() {
        return None;
    }
    let author = others
        .iter()
        .map(Author::full)
        .collect::<Vec<_>>()
        .join(", ");
    Some(if m.sent_by_its_list() {
        t!("message-author-listed", author = author)
    } else {
        t!("message-author-direct", author = author)
    })
}

/// `author_text`, under the sender's name and address.
pub(in crate::display) fn author_line(said: Option<String>, c: Colors) -> Option<Stateful<Div>> {
    Some(
        div()
            .id("message-author")
            .debug_selector(|| "message-author".into())
            .min_w_0()
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted))
            .whitespace_normal()
            .child(said?),
    )
}

impl MailApp {
    /// The security label's and the kind of message's marks in a row.
    pub(in crate::display) fn sender_field_marks(&self, m: &Mail, size: f32) -> Vec<AnyElement> {
        let c = self.colors();
        let mut out = Vec::new();
        if let Some(label) = m.security_label() {
            let said = t!("security-label-spoken", label = label.title());
            let selector = format!("security-label-{}", m.id);
            // As large as a row's labels, which are a little smaller than
            // its icons.
            let text = size - 2.;
            out.push(
                security_label_chip(label, px(text), Some(px(text * 11.)), c)
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .role(Role::Image)
                    .aria_label(said.clone())
                    .tooltip(move |w, cx| Tooltip::new(said.clone()).build(w, cx))
                    .into_any_element(),
            );
        }
        if let Some((icon, name)) = m.context().mark() {
            let selector = format!("message-context-{}", m.id);
            out.push(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .flex_shrink_0()
                    .role(Role::Image)
                    .aria_label(name)
                    .child(icon_el(icon, size, c.muted))
                    .tooltip(move |w, cx| Tooltip::new(name).build(w, cx))
                    .into_any_element(),
            );
        }
        out
    }

    /// The same, said with the row.
    pub(in crate::display) fn spoken_sender_fields(&self, m: &Mail) -> Vec<String> {
        let label = m
            .security_label()
            .map(|l| t!("security-label-spoken", label = l.title()));
        let context = m.context().mark().map(|(_, name)| name.to_owned());
        label.into_iter().chain(context).collect()
    }

    /// The kind of message, beside the reader's sender.
    pub(in crate::display) fn context_note(&self, m: &Mail) -> Option<Stateful<Div>> {
        let c = self.colors();
        let (icon, name) = m.context().mark()?;
        Some(
            div()
                .id("message-context")
                .debug_selector(|| "message-context".into())
                .flex()
                .items_center()
                .gap_1()
                .text_size(c.ts(11.))
                .text_color(rgb(c.muted))
                .child(icon_el(icon, 13., c.muted))
                .child(name),
        )
    }

    /// The writer's name a row shows in place of a mailing list's, the
    /// list's address staying beside it: only for mail that reads as sent
    /// on by its list, and once the name is known not to be borrowed
    /// (`SenderChecks::author_clear`).
    pub(in crate::display) fn row_author(&self, m: &Mail) -> Option<String> {
        let author = m.other_authors().first()?;
        (m.sent_by_its_list() && !author.name.is_empty() && self.sender_checks.author_clear(m))
            .then(|| author.name.to_string())
    }

    /// The details' rows: (label, value).
    pub(in crate::display) fn sender_field_details(
        &self,
        m: &Mail,
        history: &[crate::manage::security_label::LabelChange],
    ) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        if !m.authors().is_empty() {
            let authors: Vec<String> = m.authors().iter().map(Author::full).collect();
            out.push((t!("message-author-row"), authors.join(", ")));
        }
        if let Some(label) = m.security_label() {
            let mut parts = vec![label.title()];
            if !label.marking.is_empty() && !label.kind.is_empty() {
                parts.push(label.type_name().to_owned());
            }
            parts.extend(label.classification_name());
            out.push((t!("security-label-row"), parts.join(" · ")));
        }
        for change in history {
            out.push((t!("security-label-history-row"), change.line()));
        }
        if let Some((_, name)) = m.context().mark() {
            out.push((t!("message-context-row"), name.to_owned()));
        }
        out
    }

    /// Reads Author, SIO-Label and Message-Context from mail downloaded
    /// before they were kept; once.
    pub(in crate::display) fn backfill_sender_fields(&mut self, cx: &mut Context<Self>) {
        if self.backend.store.preference(BACKFILL_PREFERENCE).is_some() {
            return;
        }
        self.task(
            cx,
            |b| {
                let found = b.store.backfill_sender_fields()?;
                b.store.set_preference(BACKFILL_PREFERENCE, "1")?;
                Ok(found)
            },
            |this, result, cx| {
                if matches!(result, Ok(n) if n > 0) {
                    this.reload_cached(cx);
                }
            },
        );
    }
}

#[cfg(test)]
#[path = "sender_fields_tests.rs"]
mod tests;
