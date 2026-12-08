//! A message, full screen: the desktop reader's body (the email, its
//! banners, attachments and conversation) between a navigation bar and a
//! bottom bar of the actions used most, within a thumb's reach.
use super::super::toolbar::ToolbarAction;
use super::chrome::{Tap, act};
use super::*;
use crate::manage::toolbar::{Bar, Tool};

impl MailApp {
    /// The open message. `stacked` when it covers the list (a phone), so
    /// it has a back button; beside the list it has none.
    pub(super) fn mobile_reader(
        &mut self,
        insets: Insets,
        stacked: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        // Several messages picked beside the list: what can be done with them.
        if self.selection.len() > 1 {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .pt(px(insets.top))
                .child(self.reader(Corners::default(), false, window, cx))
                .into_any_element();
        }
        let Some(m) = self.selected_ref() else {
            return div().into_any_element();
        };
        let id = m.id.clone();
        let drafts_or_sent = matches!(m.folder, Folder::Drafts | Folder::Sent);
        // Mail from a mailing list that takes posts by mail.
        let to_list = crate::manage::list_headers::post_address(m.list_links()).is_some();
        let pop = self
            .account_of(m)
            .is_some_and(|a| a.provider == Provider::Pop3);
        let position = self.visible.iter().position(|&i| self.messages.id(i) == id);
        let has_prev = position.is_some_and(|p| p > 0);
        let has_next = position.is_some_and(|p| p + 1 < self.visible.len());
        let step = |offset: isize, enabled: bool| -> Tap {
            Rc::new(move |this, _, cx| {
                // At either end there is no message to go to: the button
                // is dimmed, and does nothing (it used to replay the
                // open message's entrance).
                if !enabled {
                    return;
                }
                this.next(offset, cx);
                // The next message rises from below, the previous one
                // drops from above: not a new screen sliding in.
                this.mobile.push_anim += 1;
                this.mobile.slide = if offset < 0 {
                    super::Slide::Previous
                } else {
                    super::Slide::Next
                };
            })
        };
        let title = self.mailbox_label();
        let leading = stacked.then(|| self.back_icon("mobile-reader-back", cx));
        // Starring is beside the subject, in the message itself.
        let trailing = vec![
            self.touch_icon(
                "mobile-reader-prev",
                "chevron-up",
                t!("mobile-reader-previous-message"),
                step(-1, has_prev),
                cx,
            )
            .when(!has_prev, |d| d.opacity(0.35))
            .into_any_element(),
            self.touch_icon(
                "mobile-reader-next",
                "chevron-down",
                t!("mobile-reader-next-message"),
                step(1, has_next),
                cx,
            )
            .when(!has_next, |d| d.opacity(0.35))
            .into_any_element(),
        ];
        let mut reply_entries = vec![
            entry(t!("mobile-reader-reply"), "reply", Action::Reply(false)),
            entry(
                t!("mobile-reader-reply-all"),
                "reply-all",
                Action::Reply(true),
            ),
        ];
        if to_list {
            reply_entries.push(entry(
                t!("mobile-reader-reply-list"),
                "reply-list",
                Action::ReplyTo(id.clone(), super::super::compose::REPLY_LIST),
            ));
        }
        reply_entries.push(entry(
            t!("mobile-reader-forward"),
            "forward",
            Action::Forward,
        ));
        // Suggested replies, under the others, for mail one answers.
        if !drafts_or_sent {
            let smart = self.smart_replies_for(m, cx);
            if !smart.replies.is_empty() {
                reply_entries.push(Entry::Separator);
            }
            reply_entries.extend(
                smart
                    .replies
                    .iter()
                    .map(|s| entry(s.text, "sparkle", Action::SmartReply(s.intent.to_owned()))),
            );
        }
        let more_id = id.clone();
        let starred = m.starred;
        let can_move = self
            .move_folder_entry("", MoveTarget::Mail(vec![id.clone()]))
            .is_some();
        // The bar, as laid out in Settings → Appearance → Toolbars. What
        // it offers follows the message's folder, as a row's swipes and
        // menu do: no Archive for archived mail, and Delete for mail
        // already in the Trash or Spam.
        let mut tools = Vec::new();
        let mut reply_entries = Some(reply_entries);
        for tool in self.toolbars.tools(Bar::MobileReader) {
            let icon = |id: &'static str, label: &'static str, tap: Tap| {
                self.touch_icon(id, tool.icon(), label, tap, cx)
                    .into_any_element()
            };
            let el = match tool {
                Tool::Archive => (m.folder != Folder::Archive).then(|| {
                    icon(
                        "mobile-reader-archive",
                        t!("mobile-reader-archive"),
                        act(Action::Move(Folder::Archive)),
                    )
                }),
                Tool::Trash if matches!(m.folder, Folder::Trash | Folder::Junk) => Some(icon(
                    "mobile-reader-delete",
                    t!("mobile-list-delete"),
                    act(Action::DeleteForever(vec![id.clone()])),
                )),
                Tool::Trash => Some(icon(
                    "mobile-reader-trash",
                    t!("mobile-reader-move-to-trash"),
                    act(Action::Move(Folder::Trash)),
                )),
                Tool::Spam if m.folder == Folder::Junk => Some(icon(
                    "mobile-reader-not-spam",
                    t!("toolbar-not-spam"),
                    act(Action::Move(Folder::Inbox)),
                )),
                Tool::Spam => Some(icon(
                    "mobile-reader-spam",
                    t!("reader-move-to-spam"),
                    act(Action::Move(Folder::Junk)),
                )),
                Tool::MoveToFolder => can_move.then(|| {
                    icon(
                        "mobile-reader-move",
                        t!("mobile-reader-move-to-folder"),
                        act(Action::MoveMenu(MoveTarget::Mail(vec![id.clone()]))),
                    )
                }),
                Tool::Snooze => (!pop && !drafts_or_sent).then(|| {
                    icon(
                        "mobile-reader-snooze",
                        t!("mobile-reader-snooze"),
                        act(Action::SnoozeMenu(vec![id.clone()])),
                    )
                }),
                // Sent mail: be reminded if nobody replies.
                Tool::FollowUp => (m.folder == Folder::Sent && !m.message_id.trim().is_empty())
                    .then(|| {
                        icon(
                            "mobile-reader-follow-up",
                            t!("mobile-reader-remind-me-if-no-reply"),
                            act(Action::FollowUpMenu(id.clone())),
                        )
                    }),
                // The ways to answer, in a menu.
                Tool::Reply => reply_entries.take().map(|entries| {
                    icon(
                        "mobile-reader-reply",
                        t!("mobile-reader-reply"),
                        Rc::new(
                            move |this: &mut MailApp, w: &mut Window, cx: &mut Context<MailApp>| {
                                this.open_menu_here(entries.clone(), w, cx)
                            },
                        ),
                    )
                }),
                Tool::ReplyAll => Some(icon(
                    "mobile-reader-reply-all",
                    t!("mobile-reader-reply-all"),
                    act(Action::Reply(true)),
                )),
                Tool::ReplyList => to_list.then(|| {
                    icon(
                        "mobile-reader-reply-list",
                        t!("mobile-reader-reply-list"),
                        act(Action::ReplyTo(
                            id.clone(),
                            super::super::compose::REPLY_LIST,
                        )),
                    )
                }),
                Tool::Forward => Some(icon(
                    "mobile-reader-forward",
                    t!("mobile-reader-forward"),
                    act(Action::Forward),
                )),
                // A draft was sent to nobody: nothing to redirect.
                Tool::Redirect => (m.folder != Folder::Drafts).then(|| {
                    icon(
                        "mobile-reader-redirect",
                        t!("toolbar-tool-redirect"),
                        act(Action::Redirect(id.clone())),
                    )
                }),
                // A draft opens as itself.
                Tool::EditAsNew => (m.folder != Folder::Drafts).then(|| {
                    icon(
                        "mobile-reader-edit-as-new",
                        t!("toolbar-tool-edit-as-new"),
                        act(Action::ReplyTo(
                            id.clone(),
                            super::super::compose::EDIT_AS_NEW,
                        )),
                    )
                }),
                Tool::AddToTasks => Some(icon(
                    "mobile-reader-add-to-tasks",
                    t!("toolbar-tool-add-to-tasks"),
                    act(Action::Tasks(super::super::tasks::TaskAction::FromMail(
                        id.clone(),
                        None,
                    ))),
                )),
                Tool::ToggleRead => Some(icon(
                    "mobile-reader-read",
                    t!("toolbar-tool-toggle-read"),
                    act(Action::Read(id.clone())),
                )),
                Tool::Star => Some(icon(
                    "mobile-reader-star",
                    if starred {
                        t!("reader-unstar")
                    } else {
                        t!("reader-star")
                    },
                    act(Action::Star(id.clone())),
                )),
                Tool::ShowOriginal => Some(icon(
                    "mobile-reader-original",
                    t!("ui-show-raw"),
                    act(Action::ShowOriginal),
                )),
                Tool::ReadAloud => {
                    let (label, glyph) = self.read_aloud_tool(&id);
                    Some(
                        self.touch_icon(
                            "mobile-reader-read-aloud",
                            glyph,
                            label,
                            act(Action::ReadAloud(
                                super::super::read_aloud::ReadAloudAction::Message(id.clone()),
                            )),
                            cx,
                        )
                        .into_any_element(),
                    )
                }
                Tool::More => Some(icon(
                    "mobile-reader-more",
                    t!("mobile-reader-more"),
                    act(Action::Toolbar(ToolbarAction::More(more_id.clone()))),
                )),
                // Where the system prints (Android's print framework, AirPrint).
                Tool::Print => crate::display::html::print::printing_available().then(|| {
                    icon(
                        "mobile-reader-print",
                        t!("toolbar-tool-print"),
                        act(Action::Tools(super::super::tools::ToolAction::Print(
                            id.clone(),
                        ))),
                    )
                }),
                // A phone's bar spreads its buttons evenly; nor does it open
                // windows.
                Tool::OpenWindow | Tool::Spacer | Tool::Separator | Tool::Unknown => None,
            };
            tools.extend(el);
        }
        let body = self.reader_body(m, window, cx);
        div()
            .id("mobile-reader")
            .debug_selector(|| "mobile-reader".into())
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .child(self.nav_bar(
                "mobile-reader-bar",
                insets,
                leading,
                if stacked { title } else { String::new() },
                None,
                trailing,
            ))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .pl(px(insets.left))
                    .pr(px(insets.right))
                    .flex()
                    .flex_col()
                    .text_size(px(16.))
                    .child(body),
            )
            .child(self.action_row("mobile-reader-toolbar", insets, tools))
            .into_any_element()
    }
}
