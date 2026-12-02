//! What the event editor does on the event's CalDAV server besides saving
//! it (`manage::backend::calendar_edits`): while an event is open in the
//! editor it's locked there, where the server locks (WebDAV LOCK), so no
//! one else changes it meanwhile; and where the server binds (RFC 5842),
//! the editor's Also In row shows it in more of that server's calendars,
//! the same event in each.
//!
//! The editor is followed as it's drawn (`follow_event_editor`, from
//! `sync_item_editors`): an event opened asks its server (off the
//! window's thread) and locks it, the lock is kept on while the editor
//! stays open (refreshed at half its time), and it's released when the
//! editor closes, or another event is opened in it. Saving and deleting
//! release it themselves once done (`hand_over_event_lock`), so the lock is
//! never let go of while the save that holds it is under way.
use super::summarize::off_thread;
use super::*;
use crate::manage::backend::calendar_edits::{BindChoice, EditLock, EditSession};
use std::time::Duration;

/// The least time between refreshes of a lock.
const SHORTEST_REFRESH: u64 = 30;
/// How soon a lock that couldn't be refreshed (the server unreachable) is
/// tried again.
const REFRESH_AGAIN: u64 = 60;

/// The event editor's dealings with the event's server.
#[derive(Default)]
pub(super) struct EventServer {
    /// The event open in the editor (its uid), as last followed.
    pub(super) uid: Option<String>,
    /// Moves on with each event opened, so answers about another are
    /// dropped.
    turn: u64,
    /// What its server said, once it has.
    pub(super) session: Option<EditSession>,
    /// The server's other calendars it can be shown in too, where it binds:
    /// read with the session, and again after each change.
    pub(super) choices: Vec<BindChoice>,
    /// A calendar the event is being shown in or taken out of (href).
    binding: Option<String>,
    /// Why the last change to its calendars failed.
    error: Option<String>,
}

/// Half of a lock's `seconds`, when it's refreshed; never sooner than
/// `SHORTEST_REFRESH`.
fn half(seconds: u32) -> Duration {
    Duration::from_secs((u64::from(seconds) / 2).max(SHORTEST_REFRESH))
}

impl MailApp {
    /// Follows the event editor (before each drawing): an event opened is
    /// opened on its server, one closed (or replaced) is released there.
    pub(super) fn follow_event_editor(&mut self, cx: &mut Context<Self>) {
        let open = self.event_editing.clone().filter(|uid| !uid.is_empty());
        if open == self.event_server.uid {
            return;
        }
        if let Some(old) = self.event_server.uid.take() {
            off_thread(self, cx, move |b| b.end_event_edit(&old), |_, _, _| {});
        }
        let server = &mut self.event_server;
        server.turn += 1;
        server.session = None;
        server.choices.clear();
        server.binding = None;
        server.error = None;
        server.uid = open.clone();
        let Some(uid) = open else {
            return;
        };
        // Tests have no calendar server to ask (nor a keychain to read its
        // password from): they say what it answered (`event_server_tests`).
        if cfg!(test) {
            return;
        }
        let turn = server.turn;
        off_thread(
            self,
            cx,
            move |b| {
                let session = b.begin_event_edit(&uid)?;
                let choices = if session.binds {
                    b.event_bind_choices(&uid)
                } else {
                    Vec::new()
                };
                Ok((session, choices))
            },
            move |this, result: anyhow::Result<(EditSession, Vec<BindChoice>)>, cx| {
                if this.event_server.turn != turn {
                    return;
                }
                // A server that can't be asked now: edited as without one.
                let Ok((session, choices)) = result else {
                    return;
                };
                this.event_server.session = Some(session);
                this.event_server.choices = choices;
                if let EditLock::Held { seconds } = session.lock {
                    this.refresh_event_lock_after(half(seconds), turn, cx);
                }
            },
        );
    }

    /// Keeps the open event's lock on: refreshed after `wait`.
    fn refresh_event_lock_after(&mut self, wait: Duration, turn: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| {
                let Some(uid) = this.event_server.uid.clone() else {
                    return;
                };
                if this.event_server.turn != turn {
                    return;
                }
                off_thread(
                    this,
                    cx,
                    move |b| b.refresh_event_lock(&uid),
                    move |this, result, cx| {
                        if this.event_server.turn != turn {
                            return;
                        }
                        let Some(session) = this.event_server.session.as_mut() else {
                            return;
                        };
                        match result {
                            Ok(lock) => {
                                session.lock = lock;
                                if let EditLock::Held { seconds } = lock {
                                    this.refresh_event_lock_after(half(seconds), turn, cx);
                                }
                            }
                            // Unreachable for now: the lock may be kept
                            // still, and is tried again soon.
                            Err(_) => {
                                this.refresh_event_lock_after(
                                    Duration::from_secs(REFRESH_AGAIN),
                                    turn,
                                    cx,
                                );
                            }
                        }
                    },
                );
            });
        })
        .detach();
    }

    /// The open event's uid, no longer followed: the save or delete about
    /// to close the editor releases its lock itself once done
    /// (`end_event_edit`), rather than the editor's closing racing it.
    /// None while another calendar job runs (`calendar_run` won't start
    /// this one): the editor's closing releases it then.
    pub(super) fn hand_over_event_lock(&mut self) -> Option<String> {
        if self.calendar_busy {
            return None;
        }
        let uid = self.event_server.uid.take()?;
        self.event_server.turn += 1;
        self.event_server.session = None;
        self.event_server.choices.clear();
        Some(uid)
    }

    /// Shows the open event in calendar `href` too (`on`), or takes it out
    /// of it.
    pub(super) fn bind_open_event(&mut self, href: String, on: bool, cx: &mut Context<Self>) {
        let Some(uid) = self.event_server.uid.clone() else {
            return;
        };
        if self.event_server.binding.is_some() {
            return;
        }
        self.event_server.binding = Some(href.clone());
        self.event_server.error = None;
        let turn = self.event_server.turn;
        off_thread(
            self,
            cx,
            move |b| {
                let changed = if on {
                    b.bind_event(&uid, &href).map(drop)
                } else {
                    b.unbind_event(&uid, &href)
                };
                // As it is now, whether or not that worked.
                Ok((changed, b.event_bind_choices(&uid)))
            },
            move |this, result: anyhow::Result<(anyhow::Result<()>, Vec<BindChoice>)>, cx| {
                if this.event_server.turn != turn {
                    return;
                }
                this.event_server.binding = None;
                match result {
                    Ok((changed, choices)) => {
                        this.event_server.choices = choices;
                        if let Err(e) = changed {
                            this.event_server.error = Some(format!("{e:#}"));
                        }
                    }
                    Err(e) => this.event_server.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }

    /// At the top of the editor: that the event is locked while it's
    /// edited, or that someone else is editing it.
    pub(super) fn event_lock_note(&self) -> Option<AnyElement> {
        let lock = self.event_server.session?.lock;
        let c = self.colors();
        let (icon, color, text) = match lock {
            EditLock::Held { .. } => ("lock", c.muted, t!("calendar-locked-while-you-edit")),
            EditLock::Taken => (
                "warning",
                c.danger,
                t!("calendar-someone-else-is-editing-it"),
            ),
            EditLock::Unsupported => return None,
        };
        Some(
            div()
                .id("event-lock")
                .debug_selector(|| "event-lock".into())
                .flex()
                .items_center()
                .gap_2()
                .text_size(c.ts(11.5))
                .text_color(rgb(color))
                .child(icon_el(icon, 13., color))
                .child(div().flex_1().min_w_0().whitespace_normal().child(text))
                .into_any_element(),
        )
    }

    /// Under the calendar: the server's other calendars the event can be
    /// shown in too, each on (it's there) or off, where the server binds.
    pub(super) fn event_also_in(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        if uid.is_empty()
            || self.event_server.uid.as_deref() != Some(uid)
            || !self.event_server.session.is_some_and(|s| s.binds)
        {
            return None;
        }
        let choices = &self.event_server.choices;
        if choices.is_empty() {
            return None;
        }
        let colors = self.calendar_colors();
        let c = self.colors();
        let busy = self.event_server.binding.clone();
        let mut row = div()
            .id("event-also-in")
            .debug_selector(|| "event-also-in".into())
            .role(Role::Group)
            .aria_label(t!("calendar-also-in"))
            .flex()
            .flex_wrap()
            .gap_2();
        for (i, choice) in choices.iter().enumerate() {
            let working = busy.as_deref() == Some(choice.href.as_str());
            let chip = self.choice_chip(
                format!("event-also-in-{i}"),
                choice.name.clone(),
                if working {
                    t!("calendar-also-in-working").to_owned()
                } else {
                    String::new()
                },
                colors.get(&choice.href).copied(),
                choice.bound,
                Action::Items(super::item_editors::ItemAction::EventAlsoIn(
                    choice.href.clone(),
                    !choice.bound,
                )),
                cx,
            );
            row = row.child(
                chip.when(choice.bound, |d| {
                    d.border_color(rgb(c.accent)).bg(rgb(c.soft))
                })
                .when(working, |d| d.opacity(0.6)),
            );
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-also-in")),
                )
                .child(row)
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .whitespace_normal()
                        .child(t!("calendar-the-same-event-in-each")),
                )
                .children(self.event_server.error.clone().map(|e| {
                    div()
                        .id("event-also-in-error")
                        .debug_selector(|| "event-also-in-error".into())
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.danger))
                        .whitespace_normal()
                        .child(e)
                }))
                .into_any_element(),
        )
    }
}
