//! The reader's card for a task, note or free/busy sent by mail (iMIP's
//! VTODO, VJOURNAL and VFREEBUSY, RFC 5546 §3.3–§3.5): what it is, and
//! what can be done with it (answer an assigned task, add it to Tasks or
//! Notes, take out a cancelled one, send your free/busy to who asked).
use super::calendar::{Invitation, event_when};
use super::*;
use crate::sync::ical::{self, Event, PartStat, imip};

/// The most busy periods listed on a card.
const LISTED_PERIODS: usize = 12;
/// The most of a note's text shown on a card, in characters.
const SHOWN_TEXT: usize = 600;

/// `text` cut to `most` characters, with an ellipsis where it was cut.
pub(super) fn shortened(text: &str, most: usize) -> String {
    let text = text.trim();
    match text.char_indices().nth(most) {
        Some((at, _)) => format!("{}…", text[..at].trim_end()),
        None => text.to_owned(),
    }
}

/// Someone as `Name <address>`, or the address alone.
fn person(a: &ical::Attendee) -> String {
    if a.name.is_empty() {
        a.email.clone()
    } else {
        format!("{} <{}>", a.name, a.email)
    }
}

/// A period as `event_when` says an event's time.
fn period(start: i64, end: i64) -> String {
    event_when(&Event {
        start,
        end,
        ..Default::default()
    })
}

impl MailApp {
    /// The card for a task, note or free/busy in message `m`, where that's
    /// what it carries.
    pub(super) fn mailed_item_card(
        &self,
        m: &Mail,
        inv: &Invitation,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if let Some(task) = &inv.task {
            return Some(self.mailed_task_card(m, inv, task, cx));
        }
        if let Some(note) = &inv.note {
            return Some(self.mailed_note_card(m, inv, note, cx));
        }
        inv.free_busy
            .as_ref()
            .map(|fb| self.free_busy_card(m, inv, fb, cx))
    }

    /// Whether `address` is one of the accounts' or their identities'.
    fn is_mine(&self, address: &str) -> bool {
        self.accounts.iter().any(|a| {
            a.email.eq_ignore_ascii_case(address)
                || a.identities
                    .iter()
                    .any(|i| i.email.trim().eq_ignore_ascii_case(address))
        })
    }

    /// A card's frame: its icon and kind, its title, and `body`.
    fn mailed_card(
        &self,
        icon: &'static str,
        kind: &str,
        title: &str,
        cancelled: bool,
        body: Div,
    ) -> AnyElement {
        let c = self.colors();
        let title = if title.trim().is_empty() {
            t!("calendar-no-title").to_owned()
        } else {
            title.trim().to_owned()
        };
        div()
            .id("invitation")
            .role(Role::Region)
            .aria_label(format!("{kind}: {title}"))
            .debug_selector(|| "invitation".into())
            .mb_4()
            .p_4()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(if cancelled { c.danger } else { c.border }))
            .bg(rgb(c.raised))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el(
                        icon,
                        16.,
                        if cancelled { c.danger } else { c.accent },
                    ))
                    .child(
                        div()
                            .text_size(c.ts(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.muted))
                            .child(kind.to_uppercase()),
                    ),
            )
            .child(
                div()
                    .text_size(c.ts(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(cancelled, |d| d.line_through())
                    .child(title),
            )
            .child(body.flex().flex_col().gap_2())
            .into_any_element()
    }

    /// A label and its text, as the invitation card's rows are.
    fn card_row(&self, label: &str, text: String) -> Div {
        let c = self.colors();
        div()
            .flex()
            .gap_2()
            .text_size(c.ts(12.5))
            .child(
                div()
                    .w(px(72.))
                    .flex_shrink_0()
                    .text_color(rgb(c.muted))
                    .child(label.to_owned()),
            )
            .child(div().flex_1().min_w_0().child(text))
    }

    fn mailed_task_card(
        &self,
        m: &Mail,
        inv: &Invitation,
        task: &Event,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let cancelled = inv.method == "CANCEL" || task.cancelled;
        let invited = inv.method == "REQUEST"
            && !cancelled
            && task.attendees.iter().any(|a| self.is_mine(&a.email));
        let kind = match inv.method.as_str() {
            _ if cancelled => t!("calendar-imip-task-cancelled"),
            "REPLY" => t!("calendar-imip-task-answer"),
            _ if invited => t!("calendar-imip-task-assigned"),
            _ => t!("calendar-imip-task"),
        };
        let busy = self.invitation_busy.as_deref() == Some(m.id.as_str());
        let answered = invited
            .then(|| self.backend.invitation_answer(&task.uid))
            .flatten();
        let people = task
            .attendees
            .iter()
            .map(|at| {
                let name = if at.name.is_empty() {
                    at.email.clone()
                } else {
                    at.name.clone()
                };
                match at.status {
                    Some(PartStat::Accepted) => t!("calendar-yes", name = name),
                    Some(PartStat::Declined) => t!("calendar-no", name = name),
                    Some(PartStat::Tentative) => t!("calendar-maybe", name = name),
                    Some(PartStat::Completed) => t!("calendar-imip-task-done-by", name = name),
                    Some(PartStat::InProcess) => t!("calendar-imip-task-under-way-by", name = name),
                    Some(PartStat::Failed) => t!("calendar-imip-task-failed-by", name = name),
                    _ => name,
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let id = m.id.clone();
        let answer = |label: &'static str, icon: &'static str, status: PartStat| {
            let chosen = answered == Some(status);
            self.button(
                format!("task-answer-{}", status.as_str().to_ascii_lowercase()),
                label,
                icon,
                Action::AnswerTask(id.clone(), status),
                chosen,
                cx,
            )
            .aria_toggled(if chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .when(busy, |d| d.opacity(0.6))
        };
        let can_keep = self.backend.calendar_server().is_some();
        let body = div()
            .when(task.start != 0, |d| {
                d.child(self.card_row(
                    t!("calendar-imip-due"),
                    // One moment, not a span: the day, or the day and time.
                    if task.all_day {
                        period(task.start, task.start + 86_400)
                    } else {
                        chrono::DateTime::from_timestamp(task.start, 0)
                            .unwrap_or_default()
                            .with_timezone(&chrono::Local)
                            .local(t!("dates-weekday-month-day-time"))
                    },
                ))
            })
            .when_some(task.estimated_duration(), |d, estimate| {
                d.child(self.card_row(
                    t!("calendar-imip-estimate"),
                    super::tasks::estimate_text(estimate),
                ))
            })
            .when(task.priority > 0, |d| {
                d.child(
                    self.card_row(
                        t!("calendar-imip-priority"),
                        match task.priority {
                            1..=4 => t!("calendar-imip-priority-high"),
                            5 => t!("calendar-imip-priority-medium"),
                            _ => t!("calendar-imip-priority-low"),
                        }
                        .to_owned(),
                    ),
                )
            })
            .when_some(task.organizer.as_ref(), |d, o| {
                d.child(self.card_row(t!("calendar-imip-assigned-by"), person(o)))
            })
            .when(!people.is_empty(), |d| {
                d.child(self.card_row(t!("calendar-imip-assigned-to"), people))
            })
            .when(!task.description.trim().is_empty(), |d| {
                d.child(self.card_row(
                    t!("calendar-note"),
                    shortened(&task.description, SHOWN_TEXT),
                ))
            })
            .when(!task.categories.is_empty(), |d| {
                d.child(self.card_row(t!("sync-ical-categories"), task.categories.join(", ")))
            })
            .when(invited, |d| {
                d.child(
                    div()
                        .mt_2()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(answer(t!("calendar-accept"), "check", PartStat::Accepted))
                        .child(answer(t!("calendar-decline"), "close", PartStat::Declined))
                        // RFC 10051 §9.1: taken on, and not done after all.
                        .child(answer(
                            t!("calendar-imip-task-couldnt"),
                            "circle-x",
                            PartStat::Failed,
                        )),
                )
            })
            .when(
                !invited
                    && !cancelled
                    && can_keep
                    && matches!(inv.method.as_str(), "PUBLISH" | "REQUEST" | ""),
                |d| {
                    d.child(div().mt_2().flex().child(self.button(
                        "task-add",
                        t!("calendar-imip-add-to-tasks"),
                        "plus",
                        Action::AddTaskFromMail(m.id.clone()),
                        false,
                        cx,
                    )))
                },
            )
            .when(cancelled && inv.kept, |d| {
                d.child(div().mt_2().flex().child(self.button(
                    "task-remove",
                    t!("calendar-imip-remove-from-tasks"),
                    "trash",
                    Action::RemoveCancelledTask(m.id.clone()),
                    false,
                    cx,
                )))
            })
            .when(inv.method == "REPLY" && inv.kept, |d| {
                d.child(div().mt_2().flex().child(self.button(
                    "task-apply-reply",
                    t!("calendar-note-their-answer"),
                    "check",
                    Action::ApplyTaskReply(m.id.clone()),
                    false,
                    cx,
                )))
            })
            .when_some(answered, |d, s| {
                d.child(
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-you-answered", verb = s.verb())),
                )
            });
        self.mailed_card("check", kind, &task.summary, cancelled, body)
    }

    fn mailed_note_card(
        &self,
        m: &Mail,
        inv: &Invitation,
        note: &crate::sync::caldav::Journal,
        cx: &Context<Self>,
    ) -> AnyElement {
        let cancelled = inv.method == "CANCEL";
        let kind = if cancelled {
            t!("calendar-imip-note-cancelled")
        } else {
            t!("calendar-imip-note")
        };
        let organizer = ical::imip::organizer_in(&note.source);
        let body = div()
            .when(note.date != 0, |d| {
                d.child(
                    self.card_row(
                        t!("calendar-imip-note-date"),
                        chrono::DateTime::from_timestamp(note.date, 0)
                            .unwrap_or_default()
                            .with_timezone(&chrono::Local)
                            .local(t!("dates-weekday-month-day")),
                    ),
                )
            })
            .when_some(organizer, |d, o| {
                d.child(self.card_row(t!("calendar-organizer"), o))
            })
            .when(!note.description.trim().is_empty(), |d| {
                d.child(
                    div()
                        .text_size(self.colors().ts(12.5))
                        .whitespace_normal()
                        .child(shortened(&note.description, SHOWN_TEXT)),
                )
            })
            .when(!note.categories.is_empty(), |d| {
                d.child(self.card_row(t!("sync-ical-categories"), note.categories.join(", ")))
            })
            .when(
                matches!(inv.method.as_str(), "PUBLISH" | "ADD" | "REQUEST" | ""),
                |d| {
                    d.child(div().mt_2().flex().child(self.button(
                        "note-add",
                        t!("calendar-imip-add-to-notes"),
                        "plus",
                        Action::AddNoteFromMail(m.id.clone()),
                        false,
                        cx,
                    )))
                },
            )
            .when(cancelled && inv.kept, |d| {
                d.child(div().mt_2().flex().child(self.button(
                    "note-remove",
                    t!("calendar-imip-remove-from-notes"),
                    "trash",
                    Action::RemoveCancelledNote(m.id.clone()),
                    false,
                    cx,
                )))
            });
        self.mailed_card("sticky-note", kind, &note.summary, cancelled, body)
    }

    fn free_busy_card(
        &self,
        m: &Mail,
        inv: &Invitation,
        fb: &imip::BusyTimes,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let request = inv.method == "REQUEST";
        let kind = if request {
            t!("calendar-imip-free-busy-request")
        } else {
            t!("calendar-imip-free-busy")
        };
        let whose = if request {
            fb.organizer.as_ref().map(person)
        } else {
            fb.whose(&inv.method).map(person)
        }
        .unwrap_or_default();
        let title = if request {
            t!("calendar-imip-free-busy-asks", who = whose)
        } else {
            t!("calendar-imip-free-busy-of", who = whose)
        };
        let now = chrono::Utc::now().timestamp();
        let span = if request {
            let (from, to) = fb.answer_span(now);
            Some((from, to))
        } else {
            (fb.start != 0 && fb.end > fb.start).then_some((fb.start, fb.end))
        };
        let shown: Vec<String> = fb
            .busy
            .iter()
            .take(LISTED_PERIODS)
            .map(|b| {
                let when = period(b.start, b.end);
                match b.kind {
                    imip::BusyKind::Busy => when,
                    imip::BusyKind::Tentative => t!("calendar-imip-busy-tentative", when = when),
                    imip::BusyKind::Unavailable => t!("calendar-imip-busy-away", when = when),
                }
            })
            .collect();
        let more = fb.busy.len().saturating_sub(LISTED_PERIODS);
        let busy = self.invitation_busy.as_deref() == Some(m.id.as_str());
        let body = div()
            .when_some(span, |d, (from, to)| {
                d.child(self.card_row(
                    t!("calendar-imip-free-busy-span"),
                    t!(
                        "calendar-imip-free-busy-from-to",
                        from = chrono::DateTime::from_timestamp(from, 0)
                            .unwrap_or_default()
                            .with_timezone(&chrono::Local)
                            .local(t!("dates-weekday-month-day")),
                        to = chrono::DateTime::from_timestamp(to, 0)
                            .unwrap_or_default()
                            .with_timezone(&chrono::Local)
                            .local(t!("dates-weekday-month-day"))
                    ),
                ))
            })
            .when(!request, |d| {
                d.child(
                    div()
                        .flex()
                        .gap_2()
                        .text_size(c.ts(12.5))
                        .child(
                            div()
                                .w(px(72.))
                                .flex_shrink_0()
                                .text_color(rgb(c.muted))
                                .child(t!("calendar-imip-busy")),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .when(shown.is_empty(), |d| {
                                    d.child(t!("calendar-imip-free-throughout"))
                                })
                                .children(shown),
                        ),
                )
                .when(more > 0, |d| {
                    d.child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-imip-busy-more", count = more)),
                    )
                })
            })
            .when(request, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-imip-free-busy-what-is-sent")),
                )
                .child(
                    div().mt_2().flex().child(
                        self.button(
                            "free-busy-send",
                            t!("calendar-imip-send-free-busy"),
                            "send",
                            Action::SendFreeBusy(m.id.clone()),
                            true,
                            cx,
                        )
                        .when(busy, |d| d.opacity(0.6)),
                    ),
                )
            });
        self.mailed_card("calendar", kind, &title, false, body)
    }

    /// Runs what a task, note or free/busy card asks.
    pub(super) fn imip_action(&mut self, action: Action, cx: &mut Context<Self>) {
        match action {
            Action::AnswerTask(id, status) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else { return };
                if self.invitation_busy.is_some() {
                    return;
                }
                self.invitation_busy = Some(id);
                self.task(
                    cx,
                    move |b| b.answer_task(&a, &m, status),
                    move |this, result, cx| {
                        this.invitation_busy = None;
                        match result {
                            Ok(None) => this.notice(
                                t!("calendar-imip-organizer-told", verb = status.verb()),
                                false,
                                cx,
                            ),
                            Ok(Some(note)) => this.notice(note, true, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                    },
                );
            }
            Action::ApplyTaskReply(id) => {
                self.on_invitation(&id, cx, |b, a, m| b.apply_task_reply(a, m))
            }
            Action::AddTaskFromMail(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.add_task_from_mail(a, m)
                    .map(|()| t!("calendar-imip-added-to-tasks").into())
            }),
            Action::RemoveCancelledTask(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.remove_cancelled_task(a, m)
                    .map(|()| t!("calendar-imip-removed-from-tasks").into())
            }),
            Action::AddNoteFromMail(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.add_note_from_mail(a, m)
                    .map(|()| t!("calendar-imip-added-to-notes").into())
            }),
            Action::RemoveCancelledNote(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.remove_cancelled_note(a, m)
                    .map(|()| t!("calendar-imip-removed-from-notes").into())
            }),
            Action::SendFreeBusy(id) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else { return };
                if self.invitation_busy.is_some() {
                    return;
                }
                self.invitation_busy = Some(id);
                self.task(
                    cx,
                    move |b| b.answer_free_busy(&a, &m),
                    |this, result, cx| {
                        this.invitation_busy = None;
                        match result {
                            Ok(_) => this.notice(t!("calendar-imip-free-busy-sent"), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                    },
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "imip_cards_tests.rs"]
mod tests;
