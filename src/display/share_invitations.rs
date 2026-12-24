//! Invitations to others' calendars and address books that a JMAP server
//! offers (`manage::jmap_invitations`), listed with WebDAV's in Settings →
//! Calendar and Contacts: accepted or declined, with a comment where one is
//! written; and what people answered to the account's own.
use super::*;
use crate::manage::backend::calendar::dav_invitations::jmap_invitations::JmapShares;
use crate::sync::jmap::invitations::{ShareAnswer, ShareInvitation, Shared};

/// A collection's name, or that it has none.
fn shown(name: &str) -> String {
    if name.is_empty() {
        t!("dav-calendars-unnamed").to_owned()
    } else {
        name.to_owned()
    }
}

impl MailApp {
    pub(super) fn answer_jmap_invitation(
        &mut self,
        kind: Pim,
        account: String,
        id: String,
        accept: bool,
        cx: &mut Context<Self>,
    ) {
        let ui = &self.dav_calendars;
        let open = ui
            .commenting
            .as_ref()
            .is_some_and(|(a, i)| *a == account && *i == id);
        let comment = if open {
            ui.comment.text(cx)
        } else {
            String::new()
        };
        self.share_run(kind, cx, move |b| {
            b.answer_jmap_invitation(&account, &id, accept, &comment)?;
            Ok(if accept {
                t!("share-invitations-accepted")
            } else {
                t!("tuta-calendars-declined")
            }
            .to_owned())
        });
    }

    pub(super) fn dismiss_share_answer(
        &mut self,
        kind: Pim,
        account: String,
        id: String,
        cx: &mut Context<Self>,
    ) {
        self.share_run(kind, cx, move |b| {
            b.dismiss_share_answer(&account, &id)?;
            Ok(t!("share-invitations-answer-removed").to_owned())
        });
    }

    /// Runs `job` as the page of `kind` runs its own.
    fn share_run(
        &mut self,
        kind: Pim,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<String> + Send + 'static,
    ) {
        match kind {
            Pim::Calendar => self.calendar_run(cx, job),
            Pim::Contacts => {
                // Read again: an accepted book is listed.
                self.address_books = None;
                self.contacts_run(cx, job);
            }
        }
    }

    /// Opens the comment field of an invitation, empty, or closes it.
    pub(super) fn toggle_share_comment(
        &mut self,
        account: String,
        id: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ui = &mut self.dav_calendars;
        let this = Some((account, id));
        ui.commenting = if ui.commenting == this { None } else { this };
        ui.comment.update(w, cx, |i, w, cx| {
            i.set_value("", w, cx);
            i.focus(w, cx);
        });
    }

    /// A row for each JMAP invitation.
    pub(super) fn jmap_invitation_rows(
        &self,
        shares: &JmapShares,
        kind: Pim,
        cx: &Context<Self>,
    ) -> Vec<Stateful<Div>> {
        shares
            .invitations
            .iter()
            .enumerate()
            .map(|(n, (account, i))| self.jmap_invitation_row(n, account, i, kind, cx))
            .collect()
    }

    /// The muted lines and the comment both an invitation and an answer
    /// have under their title.
    fn share_lines(&self, title: String, facts: Vec<String>, comment: &str) -> Div {
        let c = self.colors();
        let facts: Vec<String> = facts.into_iter().filter(|f| !f.is_empty()).collect();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
            .when(!facts.is_empty(), |d| {
                d.child(
                    // Apart rather than one text, which would mix a
                    // right-to-left language with addresses.
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x_3()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .children(
                            facts
                                .into_iter()
                                .map(|f| div().max_w_full().truncate().child(f)),
                        ),
                )
            })
            .when(!comment.is_empty(), |d| {
                d.child(
                    div()
                        .pl_2()
                        .border_l_2()
                        .border_color(rgb(c.border))
                        .text_size(c.ts(13.))
                        .child(comment.to_owned()),
                )
            })
    }

    fn jmap_invitation_row(
        &self,
        n: usize,
        account: &str,
        i: &ShareInvitation,
        kind: Pim,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let act = |accept: bool| {
            Action::DavCalendar(DavCalendarAction::AnswerJmap(
                kind,
                account.to_owned(),
                i.id.clone(),
                accept,
            ))
        };
        let ui = &self.dav_calendars;
        let commenting = ui
            .commenting
            .as_ref()
            .is_some_and(|(a, id)| a == account && *id == i.id);
        let facts = vec![
            if i.address == i.from {
                String::new()
            } else {
                i.address.clone()
            },
            if i.shared == Shared::TaskList {
                t!("share-invitations-task-list").to_owned()
            } else {
                String::new()
            },
            i.access.map_or_else(String::new, |a| {
                t!(
                    "tuta-calendars-invitation-access",
                    access = super::super::sharing::access_label(a)
                )
            }),
        ];
        let title = t!(
            "tuta-calendars-invitation",
            name = shown(&i.name),
            from = i.from.clone()
        );
        div()
            .id(SharedString::from(format!("jmap-invitation-{n}")))
            .flex()
            .flex_col()
            .gap_2()
            .child(self.share_lines(title, facts, &i.comment))
            .when(commenting, |d| {
                d.child(
                    div()
                        .id("jmap-invitation-comment")
                        .debug_selector(|| "jmap-invitation-comment".into())
                        .max_w(px(420.))
                        .child(field(
                            Input::new(ui.comment.shown(cx)),
                            c,
                            self.calendar_busy || self.contacts_busy,
                        )),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(self.button(
                        format!("jmap-accept-{n}"),
                        t!("tuta-calendars-accept"),
                        "check",
                        act(true),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("jmap-decline-{n}"),
                        t!("tuta-calendars-decline"),
                        "",
                        act(false),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("jmap-comment-{n}"),
                        if commenting {
                            t!("share-invitations-no-comment")
                        } else {
                            t!("share-invitations-add-comment")
                        },
                        "",
                        Action::DavCalendar(DavCalendarAction::CommentJmap(
                            account.to_owned(),
                            i.id.clone(),
                        )),
                        false,
                        cx,
                    )),
            )
    }

    /// What people answered to the account's own invitations, where anyone
    /// did.
    pub(super) fn share_answers_list(
        &self,
        shares: &JmapShares,
        kind: Pim,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if shares.answers.is_empty() {
            return None;
        }
        let rows = shares
            .answers
            .iter()
            .enumerate()
            .map(|(n, (account, a))| self.share_answer_row(n, account, a, kind, cx));
        Some(div().flex().flex_col().gap_3().children(rows))
    }

    /// `share_answers_list` under its own title, for a page without rows.
    pub(super) fn titled_share_answers(&self, list: Div) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("share-invitations-answers")),
            )
            .child(list)
    }

    fn share_answer_row(
        &self,
        n: usize,
        account: &str,
        a: &ShareAnswer,
        kind: Pim,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (who, name) = (a.from.clone(), shown(&a.name));
        let title = if a.accepted {
            t!("share-invitations-answer-accepted", who = who, name = name)
        } else {
            t!("share-invitations-answer-declined", who = who, name = name)
        };
        let when = chrono::DateTime::from_timestamp(a.created, 0)
            .filter(|_| a.created > 0)
            .map(|t| {
                t.with_timezone(&chrono::Local)
                    .local(t!("dates-month-day-time"))
            })
            .unwrap_or_default();
        let address = if a.address == a.from {
            String::new()
        } else {
            a.address.clone()
        };
        div()
            .id(SharedString::from(format!("share-answer-{n}")))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                self.share_lines(title, vec![address, when], &a.comment)
                    .flex_1()
                    .min_w(px(180.)),
            )
            .child(self.button(
                format!("share-answer-dismiss-{n}"),
                t!("calendar-dismiss"),
                "close",
                Action::DavCalendar(DavCalendarAction::DismissAnswer(
                    kind,
                    account.to_owned(),
                    a.id.clone(),
                )),
                false,
                cx,
            ))
    }
}
