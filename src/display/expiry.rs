//! Mail its sender says has lost its validity (RFC 10080's Expires): its
//! row is drawn quieter, with a mark, and a banner above it says since
//! when; its details say when it expires. Nothing is hidden or deleted
//! for it (`manage::expiry`).
use super::*;

/// Whether `m` has expired by now.
pub(in crate::display) fn expired_now(m: &Mail) -> bool {
    m.expired(chrono::Utc::now().timestamp())
}

impl MailApp {
    /// An expired message's mark in its row, with the date on hover.
    pub(in crate::display) fn expired_mark(&self, m: &Mail, size: f32) -> Option<Stateful<Div>> {
        if !expired_now(m) {
            return None;
        }
        let c = self.colors();
        let said = t!("reader-expired-on", date = date_full(m.expires()));
        let selector = format!("expired-mark-{}", m.id);
        Some(
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector)
                .flex_shrink_0()
                .role(Role::Image)
                .aria_label(said.clone())
                .child(icon_el("expired", size, c.muted))
                .tooltip(move |w, cx| Tooltip::new(said.clone()).build(w, cx)),
        )
    }

    /// Above an expired message: since when.
    pub(in crate::display) fn expiry_banner(&self, m: &Mail) -> Option<AnyElement> {
        if !expired_now(m) {
            return None;
        }
        Some(
            self.banner(
                "expired-banner",
                "expired",
                BannerStyle::Outlined,
                t!("reader-expired-on", date = date_full(m.expires())),
                [],
            )
            .into_any_element(),
        )
    }
}
