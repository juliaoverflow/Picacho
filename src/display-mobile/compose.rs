//! Writing a message on a phone: the shared composer, covering the screen.
//! Its fields and editor are the desktop's; the header becomes a navigation
//! bar (Close, the title) and the footer, with Send, rides on top of the
//! keyboard where a thumb reaches it. Where the list sits beside the reader
//! (a tablet, a large phone turned), it takes the reader's place beside the
//! list, as the desktop's docked composer does; its bar's button covers the
//! screen with it, and back.
use super::composer::{ComposerEvent, Placement};
use super::*;

impl MailApp {
    /// Whether the open composer sits beside the list, in the reader's
    /// place: the screen shows both, and it wasn't made to cover it.
    pub(super) fn mobile_composer_beside(&self, cx: &App) -> bool {
        self.mobile.split
            && !self.mobile.composer_full
            && matches!(
                self.mobile_screen(),
                Screen::List | Screen::Reader | Screen::Mailboxes
            )
            && self.mobile_composer(cx).is_some()
    }

    /// Tells the open composer whether it can sit beside the list, and
    /// whether it does, for its bar's button.
    fn mark_composer_place(&self, composer: &Entity<Composer>, cx: &App) {
        let split = self.mobile.split
            && matches!(
                self.mobile_screen(),
                Screen::List | Screen::Reader | Screen::Mailboxes
            );
        composer
            .read(cx)
            .beside
            .set(split.then_some(!self.mobile.composer_full));
    }

    /// The open composer in the reader's place, beside the list.
    pub(super) fn mobile_composer_pane(&self, insets: Insets, cx: &App) -> Option<AnyElement> {
        if !self.mobile_composer_beside(cx) {
            return None;
        }
        let composer = self.mobile_composer(cx)?;
        self.mark_composer_place(&composer, cx);
        let c = self.colors();
        let key = composer.entity_id().as_u64();
        Some(
            div()
                .id(("mobile-composer", key))
                .debug_selector(|| "compose-panel".into())
                .size_full()
                .bg(rgb(c.surface))
                .pt(px(insets.top))
                .pr(px(insets.right))
                .pb(px(insets.below()))
                .flex()
                .flex_col()
                .child(div().flex_1().min_h_0().flex().flex_col().child(composer))
                .into_any_element(),
        )
    }

    /// The open composer as a full-screen cover, sliding up from the bottom.
    pub(super) fn mobile_composers(&self, insets: Insets, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let Some(composer) = self.mobile_composer(cx) else {
            return vec![];
        };
        if self.mobile_composer_beside(cx) {
            return vec![];
        }
        self.mark_composer_place(&composer, cx);
        let key = composer.entity_id().as_u64();
        vec![
            div()
                .id(("mobile-composer", key))
                .debug_selector(|| "compose-panel".into())
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgb(c.surface))
                .pt(px(insets.top))
                .pl(px(insets.left))
                .pr(px(insets.right))
                // The footer, with Send, stays right above the keyboard.
                .pb(px(insets.below()))
                .flex()
                .flex_col()
                .child(div().flex_1().min_h_0().flex().flex_col().child(composer))
                .with_animation(
                    ("mobile-composer-enter", key),
                    Animation::new(PUSH).with_easing(|t| 1. - (1. - t).powi(3)),
                    // Rises at its full height rather than growing into it.
                    move |d, t| {
                        d.top(px((1. - t) * 120.))
                            .bottom(px(-(1. - t) * 120.))
                            .opacity(t * 0.4 + 0.6)
                    },
                )
                .into_any_element(),
        ]
    }
}

impl Composer {
    /// The composer's bar on a phone: Close (keeping the draft, as the
    /// desktop's Save and close does), the message's title, its preview
    /// switch, and on an iPad, moving it into a window of its own.
    pub(in crate::display::ui) fn mobile_header(
        &self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors;
        let title = self.title(cx);
        let formatted = self.draft.formatted;
        let beside = self.beside.get();
        // The title stays centered, clear of the buttons on either side.
        let side = TOUCH
            * (2.
                + f32::from(u8::from(crate::display::scenes::supported()))
                + f32::from(u8::from(beside.is_some())));
        div()
            .id("compose-header")
            .debug_selector(|| "compose-header".into())
            .h(px(NAV_BAR))
            .flex_shrink_0()
            .px_1()
            .relative()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(
                div()
                    .absolute()
                    .left(px(side))
                    .right(px(side))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .id("compose-cancel")
                    .debug_selector(|| "compose-cancel".into())
                    .role(Role::Button)
                    .aria_label(t!("mobile-compose-close-and-save"))
                    .h(px(TOUCH))
                    .px_3()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .text_size(px(17.))
                    .text_color(rgb(c.accent))
                    .active(|s| s.opacity(0.5))
                    .child(t!("mobile-compose-close"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(ComposerEvent::Close))),
            )
            .child(div().flex_1())
            // Beside the list, or covering the screen.
            .when_some(beside, |d, beside| {
                d.child(
                    div()
                        .id("compose-full-screen")
                        .debug_selector(|| "compose-full-screen".into())
                        .role(Role::Button)
                        .aria_label(if beside {
                            t!("composer-full-size")
                        } else {
                            t!("composer-exit-full-size")
                        })
                        .size(px(TOUCH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .active(|s| s.opacity(0.5))
                        .child(icon_el(
                            if beside { "expand" } else { "shrink" },
                            20.,
                            c.accent,
                        ))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(ComposerEvent::FullScreen(beside))
                        })),
                )
            })
            // An iPad shows each window as a scene: the message being
            // written may go into one, beside the mail.
            .when(crate::display::scenes::supported(), |d| {
                d.child(
                    div()
                        .id("compose-new-window")
                        .debug_selector(|| "compose-new-window".into())
                        .role(Role::Button)
                        .aria_label(t!("composer-open-in-new-window"))
                        .size(px(TOUCH))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .active(|s| s.opacity(0.5))
                        .child(icon_el("popout", 20., c.accent))
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.emit(ComposerEvent::Place(Placement::Window))
                        })),
                )
            })
            .when(formatted, |d| {
                d.child(
                    div()
                        .id("compose-preview-toggle")
                        .h(px(TOUCH))
                        .px_3()
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .text_size(px(17.))
                        .text_color(rgb(c.accent))
                        .active(|s| s.opacity(0.5))
                        .child(if self.previewing() {
                            t!("mobile-compose-edit")
                        } else {
                            t!("mobile-compose-preview")
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_preview(cx))),
                )
            })
    }
}
