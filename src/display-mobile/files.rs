//! An email file opened in Picacho on a phone or tablet (an .eml or Outlook
//! .msg from Files, Mail or another app): the message covers the screen, as
//! a message window shows it on a computer (`message_window`, embedded), with
//! a bar along the top to close it and its answers in a bar along the bottom.
//! A reply written to it covers it in turn, and it's still there once the
//! reply is sent or closed.
use super::chrome::Tap;
use super::*;

impl MailApp {
    /// The open email file, covering the screen.
    pub(super) fn mobile_mail_file(
        &self,
        insets: Insets,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let file = self.mobile.mail_file.clone()?;
        let c = self.colors();
        let (subject, html, blocked, list) = {
            let view = file.read(cx);
            let mail = view.mail();
            (
                // Sign-in codes Local AI found hidden, as everywhere.
                self.hide_codes(mail, &mail.subject).into_owned(),
                mail.html.is_some(),
                view.remote_blocked(),
                crate::manage::list_headers::post_address(mail.list_links()).is_some(),
            )
        };
        let key = file.entity_id().as_u64();
        let close: Tap = Rc::new(
            |this: &mut MailApp, _: &mut Window, cx: &mut Context<MailApp>| {
                this.mobile_close_mail_file(cx);
            },
        );
        let back = self
            .touch_icon(
                "mobile-file-close",
                "chevron-left",
                t!("mobile-chrome-back"),
                close,
                cx,
            )
            .into_any_element();
        let answer = |id: &'static str, icon: &'static str, label: &'static str, mode: u8| {
            self.touch_icon(id, icon, label, answer_with(mode), cx)
                .into_any_element()
        };
        let mut actions = vec![
            answer("mobile-file-reply", "reply", t!("message-window-reply"), 1),
            answer(
                "mobile-file-reply-all",
                "reply-all",
                t!("message-window-reply-all"),
                2,
            ),
        ];
        // Mail from a mailing list that takes posts by mail.
        if list {
            actions.push(answer(
                "mobile-file-reply-list",
                "reply-list",
                t!("message-window-reply-list"),
                super::super::compose::REPLY_LIST,
            ));
        }
        actions.push(answer(
            "mobile-file-forward",
            "forward",
            t!("message-window-forward"),
            3,
        ));
        actions.push(answer(
            "mobile-file-edit-as-new",
            "compose",
            t!("message-window-edit-as-new"),
            super::super::compose::EDIT_AS_NEW,
        ));
        if html {
            let toggle: Tap = Rc::new(
                |this: &mut MailApp, _: &mut Window, cx: &mut Context<MailApp>| {
                    if let Some(file) = this.mobile.mail_file.clone() {
                        file.update(cx, |view, cx| view.toggle_remote(cx));
                    }
                },
            );
            actions.push(
                self.touch_icon(
                    "mobile-file-remote",
                    if blocked { "image-off" } else { "image" },
                    if blocked {
                        t!("message-window-load-images")
                    } else {
                        t!("message-window-block-images")
                    },
                    toggle,
                    cx,
                )
                .into_any_element(),
            );
        }
        Some(
            div()
                .id(("mobile-file", key))
                .debug_selector(|| "mobile-file".into())
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgb(c.bg))
                .flex()
                .flex_col()
                .child(self.nav_bar("mobile-file-bar", insets, Some(back), subject, None, vec![]))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .pl(px(insets.left))
                        .pr(px(insets.right))
                        .flex()
                        .flex_col()
                        .child(file),
                )
                .child(self.action_row("mobile-file-actions", insets, actions))
                .with_animation(
                    ("mobile-file-enter", key),
                    Animation::new(PUSH).with_easing(|t| 1. - (1. - t).powi(3)),
                    // Rises at its full height rather than growing into it.
                    move |d, t| {
                        d.top(px((1. - t) * 120.))
                            .bottom(px(-(1. - t) * 120.))
                            .opacity(t * 0.4 + 0.6)
                    },
                )
                .into_any_element(),
        )
    }

    /// Closes the email file covering the screen, if one does.
    pub(super) fn mobile_close_mail_file(&mut self, cx: &mut Context<Self>) -> bool {
        if self.mobile.mail_file.take().is_none() {
            return false;
        }
        cx.notify();
        true
    }
}

/// Answers the open email file: Reply (1), Reply All (2), Forward (3), Reply
/// to List or Edit as New, in a composer covering it.
fn answer_with(mode: u8) -> Tap {
    Rc::new(
        move |this: &mut MailApp, w: &mut Window, cx: &mut Context<MailApp>| {
            let Some(mail) = this
                .mobile
                .mail_file
                .as_ref()
                .map(|file| file.read(cx).mail().clone())
            else {
                return;
            };
            this.compose_reply(mode, Some(mail), None, w, cx);
        },
    )
}
