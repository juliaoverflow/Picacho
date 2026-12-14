//! Adding or editing a contact, task or event on a phone: the shared editor
//! (`item_editors.rs`), covering the screen as the composer does, its
//! buttons riding on top of the keyboard. Back closes it without saving,
//! as its X does. On a tablet with room, it opens beside Calendar, Tasks,
//! Contacts or Notes instead (`EDITOR_BESIDE`), as the desktop's panel sits
//! over the view without hiding it.
use super::item_editors::{ItemKind, ItemPlace};
use super::*;

impl MailApp {
    /// The editor covering the screen: the one opened last.
    pub(super) fn mobile_item_editor_kind(&self) -> Option<ItemKind> {
        self.item_editors
            .last_open()
            .filter(|k| self.item_editing(*k))
            .or_else(|| ItemKind::ALL.into_iter().find(|k| self.item_editing(*k)))
    }

    /// Whether the open editor sits beside the view it was opened from: a
    /// tablet's full-screen view, with room for both.
    pub(super) fn mobile_editor_beside(&self, screen: Screen) -> bool {
        self.mobile.tablet
            && matches!(screen, Screen::AppView(_))
            && self.mobile.pane_room >= EDITOR_BESIDE
            && self.mobile_item_editor_kind().is_some()
    }

    /// The open editor beside the view, at the trailing side.
    pub(super) fn mobile_item_editor_pane(
        &self,
        insets: Insets,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let kind = self.mobile_item_editor_kind()?;
        let form = self.item_form(kind, cx)?;
        let c = self.colors();
        Some(
            div()
                .id("mobile-item-editor")
                .debug_selector(move || format!("{}-editor-panel", kind.key()))
                .w(px(EDITOR_PANE + insets.right))
                .flex_shrink_0()
                .h_full()
                .border_l_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.surface))
                .pt(px(insets.top))
                .pr(px(insets.right))
                .pb(px(insets.below()))
                .flex()
                .flex_col()
                .child(self.item_panel(kind, ItemPlace::Maximized, form, None, cx))
                .into_any_element(),
        )
    }

    /// The open editor as a full-screen cover, sliding up from the bottom.
    pub(super) fn mobile_item_editor(
        &self,
        insets: Insets,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if self.mobile.editor_beside {
            return None;
        }
        let kind = self.mobile_item_editor_kind()?;
        let form = self.item_form(kind, cx)?;
        let c = self.colors();
        Some(
            div()
                .id("mobile-item-editor")
                .debug_selector(move || format!("{}-editor-panel", kind.key()))
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgb(c.surface))
                .pt(px(insets.top))
                .pl(px(insets.left))
                .pr(px(insets.right))
                // Save stays right above the keyboard.
                .pb(px(insets.below()))
                .flex()
                .flex_col()
                .child(self.item_panel(kind, ItemPlace::Maximized, form, None, cx))
                .with_animation(
                    SharedString::from(format!("mobile-{}-editor-enter", kind.key())),
                    Animation::new(PUSH).with_easing(|t| 1. - (1. - t).powi(3)),
                    move |d, t| {
                        d.top(px((1. - t) * 120.))
                            .bottom(px(-(1. - t) * 120.))
                            .opacity(t * 0.4 + 0.6)
                    },
                )
                .into_any_element(),
        )
    }

    /// Back: closes the editor covering the screen, if one does.
    pub(super) fn mobile_close_item(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(kind) = self.mobile_item_editor_kind() else {
            return false;
        };
        self.stop_editing(kind);
        cx.notify();
        true
    }
}
