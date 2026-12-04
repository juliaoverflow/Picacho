//! The Outbox in the window (`backend::outbox`): messages sent while
//! their server couldn't be reached, waiting for a connection.
//!
//! A message whose sending finds no connection goes there rather than
//! back to its composer (`send_to_outbox`), and is sent by the window's
//! timer with Send Later's (`send_due`), sooner as soon as one of its
//! account's checks gets through (`outbox_online`). The sidebar says how
//! many wait, and how many the server refused (`outbox_status`); the
//! Outbox dialog lists them, each with where it stands, to send again
//! now, open and change, move back to Drafts or delete.
use super::*;
use crate::manage::backend::outbox::{self, Status};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum OutboxAction {
    /// Opens the Outbox dialog.
    Show,
    /// Tries a message again now (one refused too, once more).
    SendNow(String),
    /// Tries every message again now.
    SendAll,
    /// Opens a message in a composer, to change it before it goes.
    Edit(String),
    /// Moves a message back to Drafts: it waits to be sent by hand.
    ToDrafts(String),
    /// Deletes a message.
    Delete(String),
}

impl MailApp {
    pub(super) fn outbox_action(
        &mut self,
        action: OutboxAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            OutboxAction::Show => {
                self.modal = Some(Modal::Outbox);
                self.anim += 1;
                self.load_outbox(cx);
            }
            OutboxAction::SendNow(id) => self.outbox_send_now(vec![id], cx),
            OutboxAction::SendAll => {
                let ids = self.outbox_items.iter().map(|d| d.id.clone()).collect();
                self.outbox_send_now(ids, cx);
            }
            OutboxAction::Edit(id) => {
                if self.outbox_sending(&id) {
                    self.notice(t!("outbox-being-sent"), false, cx);
                    return;
                }
                let Some(d) = self.outbox_items.iter().find(|d| d.id == id).cloned() else {
                    return;
                };
                if self.modal == Some(Modal::Outbox) {
                    self.modal = None;
                }
                // Not sent while it's open (`send_due` skips open drafts).
                self.open_draft(d, w, cx);
            }
            OutboxAction::ToDrafts(id) => {
                if self.outbox_sending(&id) {
                    self.notice(t!("outbox-being-sent"), false, cx);
                    return;
                }
                self.scheduled_retry.remove(&id);
                self.outbox_items.retain(|d| d.id != id);
                let backend = self.backend.clone();
                drop(composer::queue_draft_write(move || {
                    backend.outbox_release(&id).map(|_| ())
                }));
                self.notice(t!("outbox-moved-to-drafts"), false, cx);
                self.refresh_drafts(cx);
                self.load_outbox(cx);
            }
            OutboxAction::Delete(id) => {
                if self.outbox_sending(&id) {
                    self.notice(t!("outbox-being-sent"), false, cx);
                    return;
                }
                self.scheduled_retry.remove(&id);
                self.outbox_items.retain(|d| d.id != id);
                self.drop_composer_for_draft(&id, cx);
                self.discard_draft_now(&id, cx);
                self.load_outbox(cx);
            }
        }
        cx.notify();
    }

    /// Whether message `id` of the Outbox is being sent now, here or by
    /// the background monitor.
    fn outbox_sending(&self, id: &str) -> bool {
        self.scheduled_sending.contains(id) || self.backend.sending_scheduled(id)
    }

    /// Tries messages `ids` of the Outbox again now.
    fn outbox_send_now(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if ids.is_empty() {
            return;
        }
        for id in &ids {
            self.scheduled_retry.remove(id);
        }
        let backend = self.backend.clone();
        // After any save of theirs; `send_due` waits for it.
        drop(composer::queue_draft_write(move || {
            for id in &ids {
                backend.outbox_retry(id)?;
            }
            Ok(())
        }));
        self.send_due(cx);
    }

    /// A message whose sending couldn't reach its server: saved in the
    /// Outbox rather than handed back, and tried again later.
    pub(super) fn send_to_outbox(&mut self, id: u64, error: String, cx: &mut Context<Self>) {
        let Some(i) = self.outbox.iter().position(|o| o.id == id) else {
            return;
        };
        let out = self.outbox.remove(i);
        let now = chrono::Utc::now().timestamp();
        let (draft_id, account) = out.composer.update(cx, |c, cx| {
            c.sending = false;
            c.error = None;
            outbox::put_in(&mut c.draft, &error, now);
            c.save_now(cx);
            (c.draft.id.clone(), c.draft.account.clone())
        });
        self.scheduled_retry
            .insert(draft_id, std::time::Instant::now() + outbox::retry_after(1));
        self.notice(t!("outbox-saved-offline"), false, cx);
        announce::announce(cx, t!("outbox-saved-offline"), announce::Politeness::Polite);
        self.refresh_drafts(cx);
        self.sync_drafts_soon(&account, cx);
        self.load_outbox(cx);
    }

    /// A message of the Outbox the server refused: it stays there, saying
    /// why, until it is changed and sent again.
    pub(super) fn outbox_failed(&mut self, id: String, error: String, cx: &mut Context<Self>) {
        self.scheduled_retry.remove(&id);
        self.backend.schedule_failed(&id, &error);
        self.notice(t!("outbox-couldnt-send", error = error), true, cx);
        self.refresh_drafts(cx);
        self.load_outbox(cx);
    }

    /// Reads the Outbox again.
    pub(super) fn load_outbox(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| {
                composer::wait_for_draft_writes(None);
                outbox::list(&b.store)
            },
            |this, result, cx| {
                if let Ok(drafts) = result {
                    this.outbox_items = drafts;
                    cx.notify();
                }
            },
        );
    }

    /// The Outbox as found among the scheduled drafts `drafts`.
    pub(super) fn outbox_listed(&mut self, drafts: &[Draft], cx: &mut Context<Self>) {
        let mut items: Vec<Draft> = drafts
            .iter()
            .filter(|d| d.outbox.is_some())
            .cloned()
            .collect();
        items.sort_by_key(|d| d.outbox.as_ref().map_or(0, |o| o.queued));
        let key = |ds: &[Draft]| -> Vec<(String, Option<outbox::Outboxed>, String)> {
            ds.iter()
                .map(|d| (d.id.clone(), d.outbox.clone(), d.send_error.clone()))
                .collect()
        };
        if key(&items) != key(&self.outbox_items) {
            self.outbox_items = items;
            cx.notify();
        }
    }

    /// One of `account`'s checks got through: what waits in its Outbox
    /// for a connection is tried now, not at its next turn.
    pub(super) fn outbox_online(&mut self, account: &str, cx: &mut Context<Self>) {
        let waiting: Vec<String> = self
            .outbox_items
            .iter()
            .filter(|d| d.account == account && d.send_error.is_empty())
            .map(|d| d.id.clone())
            .filter(|id| self.scheduled_retry.contains_key(id))
            .collect();
        if waiting.is_empty() {
            return;
        }
        for id in &waiting {
            self.scheduled_retry.remove(id);
        }
        self.send_due(cx);
    }

    /// Where an Outbox message stands, in words, and whether it failed.
    fn outbox_line(&self, d: &Draft) -> (String, bool) {
        if self.outbox_sending(&d.id) {
            return (t!("outbox-sending").to_owned(), false);
        }
        let queued = d.outbox.as_ref().map_or(0, |o| o.queued);
        let attempts = d.outbox.as_ref().map_or(0, |o| o.attempts);
        match outbox::status(d) {
            Some(Status::Failed(error)) => (t!("outbox-failed", error = error), true),
            Some(Status::Waiting(Some(reason))) => (
                t!(
                    "outbox-waiting-tried",
                    since = date_short(queued),
                    count = attempts,
                    reason = reason
                ),
                false,
            ),
            _ => (t!("outbox-waiting", since = date_short(queued)), false),
        }
    }

    /// The sidebar's line saying what waits in the Outbox, opening it;
    /// nothing while it's empty.
    pub(super) fn outbox_status(&self, collapsed: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let count = self.outbox_items.len();
        if count == 0 {
            return div().into_any_element();
        }
        let failed = self
            .outbox_items
            .iter()
            .filter(|d| !d.send_error.is_empty())
            .count();
        let label = if failed > 0 {
            t!("outbox-status-failed", count = count, failed = failed)
        } else {
            t!("outbox-status", count = count)
        };
        let color = if failed > 0 { c.danger } else { c.accent };
        let open =
            cx.listener(|this, _, w, cx| this.handle(Action::Outbox(OutboxAction::Show), w, cx));
        if collapsed {
            let tooltip = label.clone();
            return div()
                .id("outbox-status")
                .debug_selector(|| "outbox-status".into())
                .role(Role::Button)
                .aria_label(label)
                .flex_shrink_0()
                .w(px(SIDEBAR_RAIL))
                .h(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .border_t_1()
                .border_color(rgb(c.border))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.surface)))
                .child(icon_el("send", 16., color))
                .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
                .on_click(open)
                .into_any_element();
        }
        div()
            .id("outbox-status")
            .debug_selector(|| "outbox-status".into())
            .role(Role::Button)
            .aria_label(label.clone())
            .flex_shrink_0()
            .w(px(self.sidebar_width))
            .px_4()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .border_t_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(12.))
            .text_color(rgb(if failed > 0 { c.danger } else { c.text }))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.surface)))
            .child(icon_el("send", 13., color))
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(icon_el("chevron-right", 12., c.muted))
            .on_click(open)
            .into_any_element()
    }

    /// The Outbox dialog: each message waiting, where it stands, and what
    /// can be done with it.
    pub(super) fn outbox_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let act = |a: OutboxAction| Action::Outbox(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut list = div()
            .id("outbox-list")
            .debug_selector(|| "outbox-list".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(small(t!("outbox-caption").to_owned()));
        if self.outbox_items.is_empty() {
            return list
                .child(
                    div()
                        .py_6()
                        .flex()
                        .justify_center()
                        .text_color(rgb(c.muted))
                        .child(t!("outbox-empty")),
                )
                .into_any_element();
        }
        let several_accounts = self.accounts.len() > 1;
        for (i, d) in self.outbox_items.iter().enumerate() {
            let (line, failed) = self.outbox_line(d);
            let sending = self.outbox_sending(&d.id);
            let subject = if d.subject.trim().is_empty() {
                t!("ui-no-subject").to_owned()
            } else {
                d.subject.clone()
            };
            let mut to = t!("outbox-to", to = d.to.clone());
            if several_accounts && let Some(a) = self.accounts.iter().find(|a| a.id == d.account) {
                to = format!("{to} · {}", a.email);
            }
            let id = d.id.clone();
            let mut buttons = div().flex().flex_wrap().items_center().gap_2();
            if !sending {
                buttons = buttons
                    .child(self.button(
                        format!("outbox-send-{i}"),
                        if failed {
                            t!("outbox-try-again")
                        } else {
                            t!("outbox-send-now")
                        },
                        "send",
                        act(OutboxAction::SendNow(id.clone())),
                        failed,
                        cx,
                    ))
                    .child(self.button(
                        format!("outbox-edit-{i}"),
                        t!("outbox-edit"),
                        "compose",
                        act(OutboxAction::Edit(id.clone())),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("outbox-to-drafts-{i}"),
                        t!("outbox-move-to-drafts"),
                        "file-text",
                        act(OutboxAction::ToDrafts(id.clone())),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("outbox-delete-{i}"),
                        t!("outbox-delete"),
                        "x",
                        act(OutboxAction::Delete(id.clone())),
                        false,
                        cx,
                    ));
            }
            list = list.child(
                div()
                    .id(SharedString::from(format!("outbox-item-{i}")))
                    .debug_selector(move || format!("outbox-item-{i}"))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(if failed { c.danger } else { c.border }))
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(subject),
                    )
                    .child(small(to))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(12.))
                            .text_color(rgb(if failed { c.danger } else { c.muted }))
                            .when(sending, |d| d.child(spinner(11., c.muted)))
                            .when(failed, |d| d.child(icon_el("warning", 12., c.danger)))
                            .child(div().flex_1().min_w_0().child(line)),
                    )
                    .child(buttons.mt_1()),
            );
        }
        if self.outbox_items.len() > 1 {
            list = list.child(div().flex().justify_end().child(self.button(
                "outbox-send-all",
                t!("outbox-send-all"),
                "send",
                act(OutboxAction::SendAll),
                true,
                cx,
            )));
        }
        list.into_any_element()
    }
}
