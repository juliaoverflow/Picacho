//! Calendars in Picacho: an invitation's card in the reader (Accept, Maybe,
//! Decline), and Settings → Calendar: the CalDAV server, its calendars, the
//! coming events, and adding and editing events.
use super::item_editors::{ItemForm, ItemMark};
use super::multi_input::MultiField;
use super::*;
use crate::sync::ical::{self, Event, PartStat};

/// When an event is, as people say it: "Tue, Nov 24, 10:00 – 11:00", in
/// this computer's time, with the event's own when its zone keeps
/// another time ("… (16:00 – 17:00 in Asia/Tokyo)").
pub(super) fn event_when(e: &Event) -> String {
    let mut text = event_when_here(e);
    if !e.all_day
        && let Some(zone) = find_zone(&e.tzid)
        && !same_as_here(zone)
    {
        let at = |t: i64| {
            chrono::DateTime::from_timestamp(t, 0)
                .unwrap_or_default()
                .with_timezone(&zone)
        };
        text = t!(
            "calendar-when-in-its-zone",
            when = text,
            start = at(e.start).local(t!("dates-calendar-time")),
            end = at(e.end).local(t!("dates-calendar-time")),
            zone = zone.name()
        );
    }
    text
}

fn event_when_here(e: &Event) -> String {
    let local = |t: i64| {
        chrono::DateTime::from_timestamp(t, 0)
            .unwrap_or_default()
            .with_timezone(&chrono::Local)
    };
    let (start, end) = (local(e.start), local(e.end));
    if e.all_day {
        let last = local(e.end - 1);
        if last.date_naive() > start.date_naive() {
            t!(
                "calendar-all-day",
                first = start.local(t!("dates-weekday-month-day")),
                last = last.local(t!("dates-weekday-month-day"))
            )
        } else {
            t!(
                "calendar-all-day-2",
                day = start.local(t!("dates-weekday-month-day-year"))
            )
        }
    } else if start.date_naive() == end.date_naive() {
        format!(
            "{} – {}",
            start.local(t!("dates-weekday-month-day-year-time")),
            end.local(t!("dates-calendar-time"))
        )
    } else {
        format!(
            "{} – {}",
            start.local(t!("dates-weekday-month-day-time")),
            end.local(t!("dates-weekday-month-day-time"))
        )
    }
}

/// What a reminder of `e` (an event's occurrence, or a task) opens when
/// its notification is tapped.
fn reminded(e: &Event) -> crate::display::notify::Reminded {
    use crate::display::notify::Reminded;
    if e.task {
        return Reminded::Task { uid: e.uid.clone() };
    }
    // All-day events start at their date's midnight UTC (`parse_in`).
    let at = chrono::DateTime::from_timestamp(e.start, 0).unwrap_or_default();
    let day = if e.all_day {
        at.date_naive()
    } else {
        at.with_timezone(&chrono::Local).date_naive()
    };
    Reminded::Event {
        uid: e.uid.clone(),
        day,
        occurrence: e.recurrence_id,
    }
}

/// Reads "2026-11-24 10:00" (or "2026-11-24" for a date) as local time.
#[cfg(test)]
pub(super) fn parse_local(text: &str) -> Option<(i64, bool)> {
    parse_in(text, None)
}

/// Reads "2026-11-24 10:00" as a time in `zone` (this computer's when
/// `None`), or "2026-11-24" as a date.
pub(super) fn parse_in(text: &str, zone: Option<chrono_tz::Tz>) -> Option<(i64, bool)> {
    use chrono::TimeZone;
    let text = text.trim();
    if let Ok(t) = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M") {
        return match zone {
            Some(z) => z
                .from_local_datetime(&t)
                .earliest()
                .map(|t| (t.timestamp(), false)),
            None => chrono::Local
                .from_local_datetime(&t)
                .earliest()
                .map(|t| (t.timestamp(), false)),
        };
    }
    let d = chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
    Some((d.and_hms_opt(0, 0, 0)?.and_utc().timestamp(), true))
}

/// A repeating time's rule without the time of day it names (that is the
/// event's start): "FREQ=WEEKLY;BYDAY=MO;BYHOUR=9" is "FREQ=WEEKLY;BYDAY=MO".
fn rule_without_times(rule: &str) -> String {
    rule.split(';')
        .filter(|p| {
            let k = p.split('=').next().unwrap_or("").to_ascii_uppercase();
            !matches!(k.as_str(), "BYHOUR" | "BYMINUTE" | "BYSECOND" | "DTSTART")
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn format_local(t: i64, all_day: bool) -> String {
    format_in(t, all_day, None)
}

/// `t` written as the editor reads it, in `zone` (this computer's when `None`).
pub(super) fn format_in(t: i64, all_day: bool, zone: Option<chrono_tz::Tz>) -> String {
    let dt = chrono::DateTime::from_timestamp(t, 0).unwrap_or_default();
    if all_day {
        dt.format("%Y-%m-%d").to_string()
    } else {
        match zone {
            Some(z) => dt.with_timezone(&z).format("%Y-%m-%d %H:%M").to_string(),
            None => dt
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string(),
        }
    }
}

/// Calendar `href`'s default reminders, where its server keeps them.
pub(super) fn calendar_defaults(backend: &Backend, href: &str) -> Vec<i64> {
    crate::manage::backend::calendar::tuta_calendars::default_alarms_of(&backend.calendars(), href)
}

/// Calendar `href`'s default reminders for events at a time and all-day
/// ones, where a CalDAV server keeps them (draft-daboo-valarm-extensions
/// §11): its events' defaults are marked so (DEFAULT-ALARM).
pub(super) fn calendar_keeps_defaults(
    backend: &Backend,
    href: &str,
) -> Option<(Vec<i64>, Vec<i64>)> {
    backend
        .calendars()
        .into_iter()
        .find(|c| c.href == href && c.keeps_default_alarms)
        .map(|c| (c.default_alarms, c.default_all_day_alarms))
}

/// A time zone as typed: an IANA name ("Europe/Berlin", any case), or a
/// city alone where only one zone has it ("berlin", "New York").
pub(super) fn find_zone(text: &str) -> Option<chrono_tz::Tz> {
    crate::manage::backend::scheduling::find_zone(text)
}

/// Whether `zone` keeps this computer's time (the same offsets all year).
fn same_as_here(zone: chrono_tz::Tz) -> bool {
    use chrono::{Offset, TimeZone};
    let now = chrono::Utc::now();
    [0i64, 182].iter().all(|days| {
        let t = (now + chrono::Duration::days(*days)).naive_utc();
        zone.offset_from_utc_datetime(&t).fix() == chrono::Local.offset_from_utc_datetime(&t).fix()
    })
}

/// How an event being edited repeats.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Repeat {
    #[default]
    Never,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    /// A rule made elsewhere, kept as it was.
    Kept(String),
}

impl Repeat {
    pub(super) fn of(rule: &str) -> Self {
        match rule.trim().to_ascii_uppercase().as_str() {
            "" => Self::Never,
            "FREQ=DAILY" => Self::Daily,
            "FREQ=WEEKLY" => Self::Weekly,
            "FREQ=MONTHLY" => Self::Monthly,
            "FREQ=YEARLY" => Self::Yearly,
            _ => Self::Kept(rule.trim().to_owned()),
        }
    }
    fn rule(&self) -> String {
        match self {
            Self::Never => String::new(),
            Self::Daily => "FREQ=DAILY".into(),
            Self::Weekly => "FREQ=WEEKLY".into(),
            Self::Monthly => "FREQ=MONTHLY".into(),
            Self::Yearly => "FREQ=YEARLY".into(),
            Self::Kept(r) => r.clone(),
        }
    }
}

/// The event editor's travel times: none, a few common ones, and the
/// event's own where it's another.
fn travel_choices(current: Option<i64>) -> Vec<(String, Option<i64>)> {
    let minutes = |m: i64| t!("sync-ical-travel-minutes", minutes = m);
    let mut out = vec![(t!("calendar-travel-none").to_owned(), None)];
    out.extend([15, 30, 60].map(|m| (minutes(m), Some(m * 60))));
    if let Some(t) = current.filter(|t| ![900, 1800, 3600].contains(t)) {
        out.push((minutes((t + 59) / 60), Some(t)));
    }
    out
}

/// An invitation found in a message, for the reader's card.
#[derive(Clone, Debug, Default)]
pub(super) struct Invitation {
    pub method: String,
    pub event: Event,
    /// A poll to vote on (VPOLL) in place of an event, the votes chosen in
    /// the card, and those sent before (read with it).
    pub poll: Option<ical::vpoll::Poll>,
    pub votes: Vec<(u32, ical::vpoll::Choice)>,
    pub sent: Option<crate::manage::backend::meeting_polls::VotesSent>,
    /// Your busy times go with the votes (where the poll takes them).
    pub share_busy: bool,
    /// In place of an event: a task (VTODO), a journal entry (VJOURNAL) or
    /// free/busy (VFREEBUSY) sent by mail.
    pub task: Option<Event>,
    pub note: Option<crate::sync::caldav::Journal>,
    pub free_busy: Option<ical::imip::BusyTimes>,
    /// That task or note is kept here (for a cancellation, to take out; for
    /// a task's answer, to note it on).
    pub kept: bool,
}

impl MailApp {
    /// Looks for an invitation in the open message, once.
    pub(super) fn check_invitation(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if self.invitations.contains_key(&m.id) || m.body.is_none() {
            return;
        }
        // What was found per message, for the session: bounded, as the
        // other caches of the reader are.
        if self.invitations.len() >= super::READER_CACHE {
            // A new map, not `clear`: that keeps the full one's buckets.
            self.invitations = HashMap::new();
        }
        // Calendar parts are attachments, or the message says it's an invitation.
        let likely = m
            .attachments()
            .iter()
            .any(|a| crate::sync::ical::is_calendar_part(&a.mime, &a.name))
            || m.has_attachments
            || m.body
                .as_deref()
                .is_some_and(|b| b.contains("BEGIN:VCALENDAR"));
        let Some(a) = self.account_of(m) else { return };
        self.invitations.insert(m.id.clone(), None);
        let (id, mail) = (m.id.clone(), m.clone());
        self.task(
            cx,
            move |b| {
                if !likely && !b.holds_invitation(&mail) {
                    return Ok((None, None, false));
                }
                let cal = b.invitation(&a, &mail)?;
                // Votes sent before in a poll, read here off the window's
                // thread.
                let sent = cal
                    .as_ref()
                    .and_then(|c| c.polls.first())
                    .and_then(|p| b.poll_votes(&p.uid));
                // Whether a cancelled task or note is still kept, to offer
                // taking it out, or an answered task, to note the answer on:
                // looked up off the window's thread too.
                let kept = cal
                    .as_ref()
                    .filter(|c| {
                        matches!(c.method.as_str(), "CANCEL" | "REPLY") && c.events.is_empty()
                    })
                    .is_some_and(|c| b.mailed_item_kept(c));
                Ok((cal, sent, kept))
            },
            move |this, result: Result<_>, cx| {
                let Ok((Some(cal), sent, kept)) = result else {
                    return;
                };
                let found = Invitation::of(cal, sent, kept);
                if let Some(found) = found {
                    this.invitations.insert(id, Some(found));
                    cx.notify();
                }
            },
        );
    }

    /// Shows `cal` (a calendar file's, for a visual check) as the card of
    /// the open message.
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn stage_invitation(&mut self, cal: ical::Calendar) {
        let Some(id) = self.selected.clone() else {
            return;
        };
        let kept = cal.method == "CANCEL";
        if let Some(found) = Invitation::of(cal, None, kept) {
            self.invitations.insert(id, Some(found));
        }
    }
}

impl Invitation {
    /// The card for what `cal` carries: its first event, else its poll
    /// (with the votes `sent` before), else its task, note or free/busy;
    /// `kept` says a cancelled task or note is here to take out.
    fn of(
        cal: ical::Calendar,
        sent: Option<crate::manage::backend::meeting_polls::VotesSent>,
        kept: bool,
    ) -> Option<Self> {
        let mut other = Invitation {
            method: cal.method.clone(),
            kept,
            ..Default::default()
        };
        match cal.events.into_iter().next() {
            Some(event) => Some(Invitation {
                method: cal.method,
                event,
                ..Default::default()
            }),
            None if cal.polls.is_empty() => {
                other.task = cal.tasks.into_iter().next();
                other.note = cal.journals.into_iter().next();
                other.free_busy = cal.free_busy.into_iter().next();
                (other.task.is_some() || other.note.is_some() || other.free_busy.is_some())
                    .then_some(other)
            }
            None => cal.polls.into_iter().next().map(|poll| {
                // The votes sent before, chosen again.
                let votes = sent
                    .as_ref()
                    .filter(|s| s.uid == poll.uid)
                    .map(|s| {
                        s.votes
                            .iter()
                            .map(|&(i, r)| (i, ical::vpoll::Choice::of(r)))
                            .collect()
                    })
                    .unwrap_or_default();
                Invitation {
                    method: cal.method,
                    poll: Some(poll),
                    votes,
                    sent,
                    ..Default::default()
                }
            }),
        }
    }
}

impl MailApp {
    /// Votes in the poll in message `id` (a VPOLL REQUEST): a REPLY to its
    /// owner with the choices made in its card.
    pub(super) fn send_poll_votes(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(m) = self.messages.find(&id).cloned() else {
            return;
        };
        let Some(a) = self.account_of(&m) else { return };
        let Some((votes, share_busy)) = self
            .invitations
            .get(&id)
            .and_then(|i| i.as_ref())
            .map(|i| (i.votes.clone(), i.share_busy))
        else {
            return;
        };
        if self.invitation_busy.is_some() {
            return;
        }
        self.invitation_busy = Some(id.clone());
        self.task(
            cx,
            move |b| b.vote_in_poll(&a, &m, &votes, share_busy),
            move |this, result, cx| {
                this.invitation_busy = None;
                match result {
                    Ok(sent) => {
                        if let Some(Some(inv)) = this.invitations.get_mut(&id) {
                            inv.sent = Some(sent);
                        }
                        this.notice(t!("calendar-poll-votes-sent"), false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }

    /// A poll's card above a message's text (VPOLL, draft-ietf-calext-vpoll):
    /// what it's about, who runs it, when voting ends, each choice with
    /// how the votes in it stand, and, for a poll asking one of your
    /// addresses that's still open, yes, maybe and no for each and Send
    /// Votes.
    fn poll_card(
        &self,
        m: &Mail,
        inv: &Invitation,
        poll: &ical::vpoll::Poll,
        cx: &Context<Self>,
    ) -> AnyElement {
        use ical::vpoll::Choice;
        let c = self.colors();
        let busy = self.invitation_busy.as_deref() == Some(m.id.as_str());
        let cancelled = inv.method == "CANCEL" || poll.status == "CANCELLED";
        let title = match inv.method.as_str() {
            _ if cancelled => t!("calendar-poll-cancelled"),
            "REPLY" => t!("calendar-poll-votes"),
            "STATUS" => t!("calendar-poll-standing"),
            _ if poll.winner.is_some() && poll.closed() => t!("calendar-poll-decided"),
            _ if poll.closed() => t!("calendar-poll-closed"),
            _ => t!("calendar-poll"),
        };
        let mine = |address: &str| {
            self.accounts.iter().any(|a| {
                a.email.eq_ignore_ascii_case(address)
                    || a.identities
                        .iter()
                        .any(|i| i.email.trim().eq_ignore_ascii_case(address))
            })
        };
        let invited = inv.method == "REQUEST"
            && !cancelled
            && !poll.closed()
            && poll.voters.iter().any(|v| mine(&v.address));
        // Only BASIC mode's votes (one time wins) are Picacho's to send.
        let asked = invited && poll.mode == "BASIC";
        let row = |label: &'static str, text: String| {
            div()
                .flex()
                .gap_2()
                .text_size(c.ts(12.5))
                .child(
                    div()
                        .w(px(72.))
                        .flex_shrink_0()
                        .text_color(rgb(c.muted))
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(text))
        };
        let owner = poll.owner.as_ref().map(|o| {
            if o.name.is_empty() {
                o.email.clone()
            } else {
                format!("{} <{}>", o.name, o.email)
            }
        });
        let closes = poll.closes.map(|t| {
            chrono::DateTime::from_timestamp(t, 0)
                .unwrap_or_default()
                .with_timezone(&chrono::Local)
                .local(t!("dates-weekday-month-day-time"))
        });
        let voted = poll.voters.iter().any(|v| !v.votes.is_empty());
        let mut choices = div().flex().flex_col().gap_2();
        for item in &poll.items {
            let (yes, maybe, no) = poll.tally(item.id);
            let won = poll.winner == Some(item.id);
            let chosen = inv
                .votes
                .iter()
                .find(|(i, _)| *i == item.id)
                .map(|(_, c)| *c);
            let mut line = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.5))
                        .when(won, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .child(if won {
                            t!("calendar-poll-winner", when = event_when(&item.event))
                        } else {
                            event_when(&item.event)
                        }),
                )
                .when(
                    !item.event.location.is_empty()
                        && poll.properties.iter().any(|p| p == "LOCATION"),
                    |d| {
                        d.child(
                            div()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .child(item.event.location.clone()),
                        )
                    },
                )
                .when(voted, |d| {
                    d.child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-poll-tally", yes = yes, maybe = maybe, no = no)),
                    )
                });
            if asked {
                let id = m.id.clone();
                line = line.child(
                    self.segmented(
                        &format!("poll-{}", item.id),
                        [
                            (t!("calendar-poll-yes"), Choice::Yes),
                            (t!("calendar-poll-maybe"), Choice::Maybe),
                            (t!("calendar-poll-no"), Choice::No),
                        ]
                        .into_iter()
                        .map(|(label, choice)| {
                            (
                                label.to_owned(),
                                Action::PollChoice(id.clone(), item.id, choice),
                                chosen == Some(choice),
                            )
                        })
                        .collect(),
                        cx,
                    ),
                );
            }
            choices = choices.child(line);
        }
        div()
            .id("invitation")
            .role(Role::Region)
            .aria_label(format!("{title}: {}", poll.summary))
            .debug_selector(|| "poll".into())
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
                        "calendar",
                        16.,
                        if cancelled { c.danger } else { c.accent },
                    ))
                    .child(
                        div()
                            .text_size(c.ts(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.muted))
                            .child(title.to_uppercase()),
                    ),
            )
            .child(
                div()
                    .text_size(c.ts(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .when(cancelled, |d| d.line_through())
                    .child(if poll.summary.is_empty() {
                        t!("calendar-no-title").to_owned()
                    } else {
                        poll.summary.clone()
                    }),
            )
            .when(!poll.description.is_empty(), |d| {
                d.child(div().text_size(c.ts(12.5)).child(poll.description.clone()))
            })
            .when_some(owner, |d, o| d.child(row(t!("calendar-organizer"), o)))
            .when_some(closes.filter(|_| !poll.closed()), |d, when| {
                d.child(row(t!("calendar-poll-closes"), when))
            })
            .child(choices)
            // §4.6: busy times instead of (or with) votes, where it asks.
            .when(asked && poll.accepts_busy(), |d| {
                d.child(self.segmented(
                    "poll-share-busy",
                    vec![
                        (
                            t!("calendar-poll-share-busy").into(),
                            Action::PollShareBusy(m.id.clone(), true),
                            inv.share_busy,
                        ),
                        (
                            t!("calendar-poll-keep-busy").into(),
                            Action::PollShareBusy(m.id.clone(), false),
                            !inv.share_busy,
                        ),
                    ],
                    cx,
                ))
            })
            .when(asked, |d| {
                d.child(
                    div().mt_2().flex().child(
                        self.button(
                            "poll-send",
                            t!("calendar-poll-send"),
                            "send",
                            Action::SendPollVotes(m.id.clone()),
                            true,
                            cx,
                        )
                        .when(busy || (inv.votes.is_empty() && !inv.share_busy), |d| {
                            d.opacity(0.6)
                        }),
                    ),
                )
            })
            .when(invited && !asked, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("meetings-poll-other-mode")),
                )
            })
            .when_some(inv.sent.as_ref().filter(|_| asked), |d, _| {
                d.child(
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-poll-you-voted")),
                )
            })
            .into_any_element()
    }

    /// The invitation card above a message's text.
    pub(super) fn invitation_card(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let inv = self.invitations.get(&m.id)?.as_ref()?;
        if let Some(poll) = &inv.poll {
            return Some(self.poll_card(m, inv, poll, cx));
        }
        if let Some(card) = self.mailed_item_card(m, inv, cx) {
            return Some(card);
        }
        let e = &inv.event;
        let answered = self.backend.invitation_answer(&e.uid);
        let busy = self.invitation_busy.as_deref() == Some(m.id.as_str());
        let mine = |at: &ical::Attendee| {
            self.accounts.iter().any(|a| {
                a.email.eq_ignore_ascii_case(&at.email)
                    || a.identities
                        .iter()
                        .any(|i| i.email.trim().eq_ignore_ascii_case(&at.email))
            })
        };
        // An invitation you already have in your calendar, changed since.
        let changed = (inv.method == "REQUEST")
            .then(|| self.backend.invitation_changed(e))
            .flatten();
        let title = match inv.method.as_str() {
            "CANCEL" => t!("calendar-cancelled"),
            "REPLY" => t!("calendar-answer-to-your-invitation"),
            "COUNTER" => t!("calendar-new-time-proposed"),
            "DECLINECOUNTER" => t!("calendar-your-proposed-time-wasnt-taken"),
            "REFRESH" => t!("calendar-a-guest-asks-for-the-latest"),
            "ADD" => t!("calendar-more-times-added"),
            "PUBLISH" | "" => t!("calendar-event"),
            _ if changed.is_some() => t!("calendar-updated-invitation"),
            _ => t!("calendar-invitation"),
        };
        let row = |label: &'static str, text: String| {
            div()
                .flex()
                .gap_2()
                .text_size(c.ts(12.5))
                .child(
                    div()
                        .w(px(72.))
                        .flex_shrink_0()
                        .text_color(rgb(c.muted))
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(text))
        };
        let organizer = e.organizer.as_ref().map(|o| {
            if o.name.is_empty() {
                o.email.clone()
            } else {
                format!("{} <{}>", o.name, o.email)
            }
        });
        let people = e
            .attendees
            .iter()
            .map(|at| {
                let name = if at.name.is_empty() {
                    at.email.clone()
                } else {
                    at.name.clone()
                };
                // Optional guests and rooms say so (ROLE, CUTYPE).
                let role = ical::extra_param(&at.extra, "ROLE").unwrap_or_default();
                let kind = ical::extra_param(&at.extra, "CUTYPE").unwrap_or_default();
                let name = if role.eq_ignore_ascii_case("OPT-PARTICIPANT") {
                    t!("calendar-optional", name = name)
                } else if kind.eq_ignore_ascii_case("ROOM") || kind.eq_ignore_ascii_case("RESOURCE")
                {
                    format!("{name}, {}", kind.to_ascii_lowercase())
                } else {
                    name
                };
                match at.status {
                    Some(PartStat::Accepted) => t!("calendar-yes", name = name),
                    Some(PartStat::Declined) => t!("calendar-no", name = name),
                    Some(PartStat::Tentative) => t!("calendar-maybe", name = name),
                    Some(PartStat::Delegated) => t!("calendar-delegated", name = name),
                    _ => name,
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let invited = inv.method == "REQUEST" && !e.cancelled && e.attendees.iter().any(mine);
        let id = m.id.clone();
        let answer = |label: &'static str, icon: &'static str, status: PartStat| {
            let chosen = answered == Some(status);
            self.button(
                format!("invite-{}", status.as_str().to_ascii_lowercase()),
                label,
                icon,
                Action::AnswerInvitation(id.clone(), status),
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
        Some(
            div()
                .id("invitation")
                .role(Role::Region)
                .aria_label(format!("{title}: {}", e.summary))
                .debug_selector(|| "invitation".into())
                .mb_4()
                .p_4()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(if e.cancelled { c.danger } else { c.border }))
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
                            "calendar",
                            16.,
                            if e.cancelled { c.danger } else { c.accent },
                        ))
                        .child(
                            div()
                                .text_size(c.ts(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(c.muted))
                                .child(title.to_uppercase()),
                        ),
                )
                .child(
                    div()
                        .text_size(c.ts(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .when(e.cancelled, |d| d.line_through())
                        .child(if e.summary.is_empty() {
                            t!("calendar-no-title").to_owned()
                        } else {
                            e.summary.clone()
                        }),
                )
                .child(row(t!("calendar-when"), event_when(e)))
                .when(!e.recurrence.is_empty(), |d| {
                    d.child(row(
                        t!("calendar-repeats"),
                        match ical::Rule::parse(&e.recurrence) {
                            Some(r) if ical::Rule::understood(&e.recurrence) => r.describe(),
                            _ if ical::Rule::expandable(&e.recurrence) => {
                                t!("calendar-yes-on-a-schedule-of-its").into()
                            }
                            _ => t!("calendar-yes-2").into(),
                        },
                    ))
                })
                .when(!e.location.is_empty(), |d| {
                    d.child(row(t!("calendar-where"), e.location.clone()))
                })
                .children(
                    e.details()
                        .into_iter()
                        .map(|(label, text)| row(label, text)),
                )
                .when_some(organizer, |d, o| d.child(row(t!("calendar-organizer"), o)))
                .when(!people.is_empty(), |d| {
                    d.child(row(t!("calendar-guests"), people))
                })
                // Its video meeting, a click away (not once it's cancelled).
                .when_some(e.meeting().filter(|_| !e.cancelled), |d, meeting| {
                    d.child(div().mt_1().flex().child(self.button(
                        "invite-join",
                        &meeting.label(),
                        "video",
                        Action::JoinMeeting(meeting.url),
                        false,
                        cx,
                    )))
                })
                .when(invited, |d| {
                    d.child(
                        div()
                            .mt_2()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(answer(t!("calendar-accept"), "check", PartStat::Accepted))
                            .child(answer(t!("calendar-maybe-2"), "info", PartStat::Tentative))
                            .child(answer(t!("calendar-decline"), "close", PartStat::Declined)),
                    )
                })
                .when(
                    e.cancelled && self.backend.calendar_server().is_some(),
                    |d| {
                        d.child(div().mt_2().flex().child(self.button(
                            "invite-remove",
                            t!("calendar-remove-from-calendar"),
                            "trash",
                            Action::RemoveCancelled(m.id.clone()),
                            false,
                            cx,
                        )))
                    },
                )
                .when(
                    inv.method == "PUBLISH" && self.backend.default_calendar().is_some(),
                    |d| {
                        d.child(div().mt_2().flex().child(self.button(
                            "invite-add",
                            t!("calendar-add-to-calendar"),
                            "plus",
                            Action::AddEventFromMail(m.id.clone()),
                            false,
                            cx,
                        )))
                    },
                )
                // Changed since you answered: what changed, and an update.
                .when_some(changed.filter(|_| invited), |d, before| {
                    let mut what = Vec::new();
                    if before.event.start != e.start || before.event.end != e.end {
                        what.push(t!("calendar-was", when = event_when(&before.event)));
                    }
                    if before.event.location != e.location && !before.event.location.is_empty() {
                        what.push(t!("calendar-was-at", location = before.event.location));
                    }
                    d.child(div().text_size(c.ts(11.5)).text_color(rgb(c.muted)).child(
                        if what.is_empty() {
                            t!("calendar-changed-since-its-in-your-calendar").to_owned()
                        } else {
                            t!("calendar-changed", changes = what.join("; "))
                        },
                    ))
                    .child(div().flex().child(self.button(
                        "invite-update",
                        t!("calendar-update-my-calendar"),
                        "refresh",
                        Action::TakeInvitationUpdate(m.id.clone()),
                        false,
                        cx,
                    )))
                })
                // A guest proposing another time can say so.
                .when(
                    invited && self.proposing.as_deref() != Some(m.id.as_str()),
                    |d| {
                        d.child(div().flex().child(self.link(
                            "invite-propose",
                            t!("calendar-propose-a-new-time"),
                            Action::ProposeTime(m.id.clone()),
                            cx,
                        )))
                    },
                )
                .when(
                    invited && self.proposing.as_deref() == Some(m.id.as_str()),
                    |d| d.child(self.propose_form(&m.id, cx)),
                )
                // As organizer: a guest's answer, or proposed time.
                .when(
                    inv.method == "REPLY" && self.backend.stored_event(&e.uid).is_some(),
                    |d| {
                        d.child(div().mt_2().flex().child(self.button(
                            "invite-apply",
                            t!("calendar-note-their-answer"),
                            "check",
                            Action::ApplyReply(m.id.clone()),
                            false,
                            cx,
                        )))
                    },
                )
                .when(
                    inv.method == "COUNTER" && self.backend.stored_event(&e.uid).is_some(),
                    |d| {
                        let before = self
                            .backend
                            .stored_event(&e.uid)
                            .map(|s| event_when(&s.event))
                            .unwrap_or_default();
                        d.child(
                            div()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .child(t!("calendar-now", before = before)),
                        )
                        .child(
                            div()
                                .mt_2()
                                .flex()
                                .gap_2()
                                .child(self.button(
                                    "counter-accept",
                                    t!("calendar-move-the-event"),
                                    "check",
                                    Action::AcceptCounter(m.id.clone()),
                                    true,
                                    cx,
                                ))
                                .child(self.button(
                                    "counter-decline",
                                    t!("calendar-keep-the-time"),
                                    "close",
                                    Action::DeclineCounter(m.id.clone()),
                                    false,
                                    cx,
                                )),
                        )
                    },
                )
                .when(
                    inv.method == "REFRESH" && self.backend.stored_event(&e.uid).is_some(),
                    |d| {
                        d.child(div().mt_2().flex().child(self.button(
                            "invite-refresh",
                            t!("calendar-send-it-again"),
                            "send",
                            Action::AnswerRefresh(m.id.clone()),
                            true,
                            cx,
                        )))
                    },
                )
                .when(
                    inv.method == "ADD" && self.backend.stored_event(&e.uid).is_some(),
                    |d| {
                        d.child(div().mt_2().flex().child(self.button(
                            "invite-add",
                            t!("calendar-add-to-calendar"),
                            "check",
                            Action::TakeAddedOccurrences(m.id.clone()),
                            true,
                            cx,
                        )))
                    },
                )
                // A guest's note with a proposed time (COMMENT; older
                // Picachos wrote it as the description).
                .when(
                    inv.method == "COUNTER" && !(e.comment.is_empty() && e.description.is_empty()),
                    |d| {
                        d.child(row(
                            t!("calendar-note"),
                            if e.comment.is_empty() {
                                e.description.clone()
                            } else {
                                e.comment.clone()
                            },
                        ))
                    },
                )
                .when_some(answered.filter(|_| invited), |d, s| {
                    d.child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-you-answered", verb = s.verb())),
                    )
                })
                .into_any_element(),
        )
    }

    /// Answers the open message's invitation.
    pub(super) fn answer_invitation(
        &mut self,
        id: String,
        status: PartStat,
        cx: &mut Context<Self>,
    ) {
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
            move |b| b.answer_invitation(&a, &m, status),
            move |this, result, cx| {
                this.invitation_busy = None;
                match result {
                    Ok(None) => this.notice(
                        t!("calendar-the-organizer-was-told", verb = status.verb()),
                        false,
                        cx,
                    ),
                    Ok(Some(note)) => this.notice(note, true, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }

    pub(super) fn calendar_action(
        &mut self,
        action: Action,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            Action::AnswerInvitation(id, status) => self.answer_invitation(id, status, cx),
            Action::PollChoice(id, item, choice) => {
                if let Some(Some(inv)) = self.invitations.get_mut(&id) {
                    inv.votes.retain(|(i, _)| *i != item);
                    inv.votes.push((item, choice));
                }
            }
            Action::SendPollVotes(id) => self.send_poll_votes(id, cx),
            Action::PollShareBusy(id, on) => {
                if let Some(Some(inv)) = self.invitations.get_mut(&id) {
                    inv.share_busy = on;
                }
            }
            Action::RemoveCancelled(id) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else { return };
                self.task(
                    cx,
                    move |b| b.remove_cancelled(&a, &m),
                    |this, r, cx| match r {
                        Ok(()) => this.notice(t!("calendar-removed-from-your-calendar"), false, cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ProposeTime(id) => {
                let start = self.invitations.get(&id).cloned().flatten().map(|i| {
                    (
                        format_local(i.event.start, false),
                        format_local(i.event.end, false),
                    )
                });
                if let Some((start, end)) = start {
                    self.event_start
                        .update(w, cx, |i, w, cx| i.set_text(start, w, cx));
                    self.event_end
                        .update(w, cx, |i, w, cx| i.set_text(end, w, cx));
                    self.event_notes.update(cx, |i, cx| i.set_text("", w, cx));
                    self.event_zone_chosen = None;
                    self.proposing = Some(id);
                }
            }
            Action::CancelProposal => self.proposing = None,
            Action::SendProposal(id) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else { return };
                let value =
                    |i: &Entity<InputState>, cx: &Context<Self>| i.read(cx).value().to_string();
                let (Some((start, false, _)), Some((end, false, _))) = (
                    self.read_when(&value(self.event_start.get(w, cx), cx)),
                    self.read_when(&value(self.event_end.get(w, cx), cx)),
                ) else {
                    self.notice(t!("calendar-write-the-times-as-2026-11"), true, cx);
                    return;
                };
                let Some(note) = Self::notes_value(&self.event_notes, cx) else {
                    self.notice(t!("calendar-notes-too-long"), true, cx);
                    return;
                };
                self.proposing = None;
                self.task(
                    cx,
                    move |b| b.propose_time(&a, &m, start, end, &note),
                    |this, r, cx| match r {
                        Ok(()) => {
                            this.notice(t!("calendar-your-proposed-time-was-sent-to"), false, cx)
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ApplyReply(id) => self.on_invitation(&id, cx, |b, a, m| b.apply_reply(a, m)),
            Action::AcceptCounter(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.accept_counter(a, m)
                    .map(|n| t!("calendar-the-event-moved-told", n = n))
            }),
            Action::DeclineCounter(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.decline_counter(a, m)
                    .map(|()| t!("calendar-told-time-stays").into())
            }),
            Action::AnswerRefresh(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.answer_refresh(a, m)
                    .map(|()| t!("calendar-sent-event-as-it-is").into())
            }),
            Action::TakeAddedOccurrences(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.take_added(a, m)
                    .map(|()| t!("calendar-added-times-in-calendar").into())
            }),
            Action::TakeInvitationUpdate(id) => self.on_invitation(&id, cx, |b, a, m| {
                b.take_update(a, m)
                    .map(|()| t!("calendar-has-new-version").into())
            }),
            Action::AddEventFromMail(id) => {
                let Some(event) = self
                    .invitations
                    .get(&id)
                    .cloned()
                    .flatten()
                    .map(|i| i.event)
                else {
                    return;
                };
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else { return };
                self.task(
                    cx,
                    // One already in the calendar is replaced only by mail
                    // from its organizer, vouched for by their domain.
                    move |b| b.add_event_from_mail(&a, &m, event),
                    |this, r, cx| match r {
                        Ok(_) => this.notice(t!("calendar-added-to-your-calendar"), false, cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ConnectCalendar => {
                let server = crate::sync::caldav::Server {
                    url: self.calendar_url.read(cx).value().trim().to_owned(),
                    user: self.calendar_user.read(cx).value().trim().to_owned(),
                    ..Default::default()
                };
                let password = self.calendar_password.read(cx).value().to_string();
                self.calendar_password
                    .update(cx, |input, cx| input.set_text("", w, cx));
                // With calendars set up already, this one goes beside them.
                let another = self.backend.primary_calendar_server().is_some();
                self.calendar_run(cx, move |b| {
                    let n = if another {
                        b.add_calendar_source(|| b.connect_calendar(server, &password))?
                    } else {
                        b.connect_calendar(server, &password)?
                    };
                    Ok(t!("calendar-read-events", n = n))
                });
            }
            Action::ConnectCalendarInBrowser => {
                let url = self.calendar_url.read(cx).value().trim().to_owned();
                if url.is_empty() {
                    self.calendar_error = Some(t!("calendar-write-the-servers-address").into());
                    cx.notify();
                    return;
                }
                let user = self.calendar_user.read(cx).value().trim().to_owned();
                let client = self.calendar_client_id.read(cx).value().trim().to_owned();
                let another = self.backend.primary_calendar_server().is_some();
                self.calendar_run(cx, move |b| {
                    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let n = if another {
                        b.add_calendar_source(|| {
                            b.connect_calendar_in_browser(&url, &user, &client, cancel)
                        })?
                    } else {
                        b.connect_calendar_in_browser(&url, &user, &client, cancel)?
                    };
                    Ok(t!("calendar-read-events", n = n))
                });
            }
            Action::SyncCalendar => {
                self.calendar_run(cx, |b| {
                    let _ = b.sync_tasks();
                    b.sync_calendar().map(|n| t!("calendar-read-events", n = n))
                });
            }
            Action::DismissCalendarNotices => {
                let _ = self.backend.dismiss_calendar_notices();
                cx.notify();
            }
            Action::DisconnectCalendar => {
                self.calendar_run(cx, |b| {
                    b.disconnect_calendar()
                        .map(|()| t!("calendar-server-disconnected").into())
                });
            }
            Action::DefaultCalendar(href) => {
                let _ = self.backend.set_default_calendar(&href);
                // A JMAP server is told too, so its other apps agree.
                self.task(
                    cx,
                    move |b| b.share_default_calendar(&href),
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.calendar_error = Some(format!("{e:#}"));
                            cx.notify();
                        }
                    },
                );
                cx.notify();
            }
            Action::EventScope(all) => self.event_all_repeats = all,
            Action::EventRepeat(r) => self.event_repeat = r,
            Action::EventAlarm(a) => self.event_alarm = a,
            Action::EventBusy(busy) => self.event_busy = busy,
            Action::EventProtonMeet(on) => self.event_proton_meet = on,
            Action::EventTravel(travel) => self.event_travel = travel,
            Action::EventMore => self.event_extras.open = !self.event_extras.open,
            Action::LoadFormattedNotes => self.load_formatted_notes(cx),
            Action::NewEvent => {
                // Where new events go, unless another is chosen.
                self.item_editors.event_calendar = self
                    .backend
                    .default_calendar()
                    .map(|c| c.href)
                    .unwrap_or_default();
                // The calendar's own default reminders, where it keeps them.
                self.event_alarm =
                    calendar_defaults(&self.backend, &self.item_editors.event_calendar)
                        .first()
                        .copied();
                self.free_busy = None;
                self.event_busy = true;
                self.event_travel = None;
                self.event_proton_meet = false;
                self.event_occurrence = None;
                self.event_repeat = Repeat::Never;
                let here = crate::manage::backend::calendar::local_zone().unwrap_or_default();
                self.event_zone.update(cx, |i, cx| i.set_text(here, w, cx));
                let start = (chrono::Local::now() + chrono::Duration::hours(1))
                    .format("%Y-%m-%d %H:00")
                    .to_string();
                let end = (chrono::Local::now() + chrono::Duration::hours(2))
                    .format("%Y-%m-%d %H:00")
                    .to_string();
                self.show_event_extras(&Event::default(), w, cx);
                self.edit_event(String::new(), vec![], "", &start, &end, "", "", w, cx);
            }
            Action::EditEvent(uid, occurrence) => {
                let Some(mut s) = self
                    .backend
                    .calendar_events()
                    .into_iter()
                    .find(|s| s.event.uid == uid)
                else {
                    return;
                };
                // Its default reminders as its calendar's are now
                // (draft-daboo-valarm-extensions §11.2).
                self.backend.with_current_default_alarms(&mut s);
                // The series' further details (a repeat is copied without).
                self.show_event_extras(&s.event, w, cx);
                // In its calendar, unless moved to another.
                self.item_editors.event_calendar = s.calendar.clone();
                self.event_repeat = Repeat::of(&s.event.recurrence);
                self.event_alarm = s.event.alarms.first().copied();
                self.event_busy = s.event.shows_busy();
                self.free_busy = None;
                // One repeat: as it is now (changed on its own, or as the series has it).
                let e = match occurrence {
                    Some(at) => ical::occurrences(&s.event, &s.overrides, at, at + 1)
                        .into_iter()
                        .find(|o| o.recurrence_id == Some(at))
                        .unwrap_or_else(|| s.event.clone()),
                    None => s.event,
                };
                self.event_travel = e.travel_time();
                self.event_proton_meet = crate::sync::proton::meet::event_meet(&e).is_some();
                self.event_occurrence = occurrence;
                self.event_all_repeats = false;
                let end = if e.all_day { e.end - 86_400 } else { e.end };
                let zone = find_zone(&e.tzid)
                    .or_else(|| (e.utc && e.tzid.is_empty()).then_some(chrono_tz::UTC));
                let zone_text = match zone {
                    Some(z) => z.name().to_owned(),
                    None => crate::manage::backend::calendar::local_zone().unwrap_or_default(),
                };
                self.event_zone
                    .update(cx, |i, cx| i.set_text(zone_text, w, cx));
                let guests = e.attendees.iter().map(|g| g.email.clone()).collect();
                self.edit_event(
                    uid,
                    guests,
                    &e.summary,
                    &format_in(e.start, e.all_day, zone),
                    &format_in(end, e.all_day, zone),
                    &e.location,
                    // Its Proton Meet block is the link's, kept apart.
                    &crate::sync::proton::meet::without_meet_block(&e.description),
                    w,
                    cx,
                );
            }
            Action::CancelEventEdit => {
                self.event_editing = None;
                cx.notify();
            }
            Action::SaveEvent => {
                let Some(uid) = self.event_editing.clone() else {
                    return;
                };
                // Another job running (saved twice by Ctrl+Enter, say):
                // `calendar_run` would drop this one with the editor closed.
                if self.calendar_busy {
                    return;
                }
                let value =
                    |i: &Entity<InputState>, cx: &Context<Self>| i.read(cx).value().to_string();
                let summary = value(self.event_title.get(w, cx), cx);
                let zone_text = value(&self.event_zone, cx);
                let zone = find_zone(&zone_text);
                if !zone_text.trim().is_empty() && zone.is_none() {
                    self.calendar_error = Some(t!(
                        "calendar-isnt-a-time-zone-picacho-knows",
                        trim = zone_text.trim()
                    ));
                    cx.notify();
                    return;
                }
                self.event_zone_chosen = zone;
                let start_text = value(self.event_start.get(w, cx), cx);
                let (start, all_day) = match self.read_when(&start_text) {
                    Some((t, all_day, rule)) => {
                        // "every monday at 9": it repeats, as the words say.
                        if let Some(rule) = rule
                            && self.event_occurrence.is_none()
                        {
                            self.event_repeat = Repeat::of(&rule_without_times(&rule));
                        }
                        (t, all_day)
                    }
                    None => {
                        self.calendar_error = Some(if self.when.is_some() {
                            t!("calendar-picacho-couldnt-tell-when-it-starts").into()
                        } else {
                            t!("calendar-write-the-start-as-2026-11").into()
                        });
                        cx.notify();
                        return;
                    }
                };
                let end_text = value(self.event_end.get(w, cx), cx);
                let end = match self.read_when(&end_text) {
                    Some((t, true, _)) if all_day => t + 86_400,
                    Some((t, false, _)) if !all_day && t >= start => t,
                    // A time alone ("11:30") or a length ("1 hour") read on the start's day.
                    Some((t, false, _)) if !all_day => {
                        let day = 86_400;
                        let shifted = start - start.rem_euclid(day) + t.rem_euclid(day);
                        if shifted >= start {
                            shifted
                        } else {
                            start + 3600
                        }
                    }
                    _ if end_text.trim().is_empty() => {
                        if all_day {
                            start + 86_400
                        } else {
                            start + 3600
                        }
                    }
                    _ => {
                        self.calendar_error =
                            Some(t!("calendar-write-the-end-the-same-way").into());
                        cx.notify();
                        return;
                    }
                };
                // With its default reminders as its calendar's are now, as
                // the editor showed them.
                let stored = self
                    .backend
                    .calendar_events()
                    .into_iter()
                    .find(|s| !uid.is_empty() && s.event.uid == uid)
                    .map(|mut s| {
                        self.backend.with_current_default_alarms(&mut s);
                        s
                    });
                let location = value(self.event_location.get(w, cx), cx);
                let Some(description) = Self::notes_value(&self.event_notes, cx) else {
                    self.calendar_error = Some(t!("calendar-notes-too-long").into());
                    cx.notify();
                    return;
                };
                let occurrence = self.event_occurrence.filter(|_| !self.event_all_repeats);
                if let (Some(at), Some(s)) = (occurrence, &stored)
                    && !s.event.recurrence.is_empty()
                {
                    // Only this repeat.
                    let changed = Event {
                        summary,
                        start,
                        end,
                        location,
                        description,
                        organizer: s.event.organizer.clone(),
                        attendees: s.event.attendees.clone(),
                        ..Default::default()
                    };
                    let held = self.hand_over_event_lock();
                    self.calendar_run(cx, move |b| {
                        let saved = b.save_occurrence(&uid, at, changed);
                        if let Some(uid) = held {
                            let _ = b.end_event_edit(&uid);
                        }
                        saved.map(|()| t!("calendar-repeat-changed").into())
                    });
                    self.event_editing = None;
                    return;
                }
                let mut event = stored.as_ref().map(|s| s.event.clone()).unwrap_or_default();
                // Every repeat: a move by the time this one moved moves them all.
                let (start, end) = match (self.event_occurrence, &stored) {
                    (Some(at), Some(s)) if !s.event.recurrence.is_empty() => {
                        let shift = start - at;
                        (s.event.start + shift, s.event.start + shift + (end - start))
                    }
                    _ => (start, end),
                };
                event.uid = uid;
                event.summary = summary;
                event.start = start;
                event.end = end;
                event.all_day = all_day;
                if let Some(z) = zone.filter(|_| !all_day) {
                    event.utc = z == chrono_tz::UTC;
                    event.tzid = if event.utc {
                        String::new()
                    } else {
                        z.name().to_owned()
                    };
                }
                event.location = location;
                event.description = description;
                // Its further details, where its calendar keeps them.
                if self.event_extras_shown() {
                    let typed = event.description.clone();
                    if let Err(e) = self.read_event_extras(&mut event, &typed, w, cx) {
                        self.calendar_error = Some(e);
                        cx.notify();
                        return;
                    }
                }
                let had_defaults = event.has_default_alarms();
                // The first reminder is the one chosen; others stay.
                match (self.event_alarm, event.alarms.is_empty()) {
                    (Some(a), true) => event.alarms.push(a),
                    (Some(a), false) => event.alarms[0] = a,
                    (None, _) => event.alarms.clear(),
                }
                let keeps =
                    calendar_keeps_defaults(&self.backend, &self.item_editors.event_calendar);
                // A new event with its calendar's first default reminder
                // gets the others too, marked as its defaults where the
                // server keeps them (DEFAULT-ALARM).
                if stored.is_none() {
                    let defaults =
                        calendar_defaults(&self.backend, &self.item_editors.event_calendar);
                    if !defaults.is_empty() && self.event_alarm == defaults.first().copied() {
                        event.alarms = match &keeps {
                            Some((_, all_day_defaults)) if all_day => all_day_defaults.clone(),
                            _ => defaults,
                        };
                        if keeps.is_some() {
                            event.mark_default_alarms();
                        }
                    }
                }
                // Its default reminder taken off: said so, or the
                // calendar's defaults would stand in again (draft-daboo-
                // valarm-extensions §11.3); one chosen again unsays it.
                if keeps.is_some() {
                    let defaults_given = stored.is_none()
                        && !calendar_defaults(&self.backend, &self.item_editors.event_calendar)
                            .is_empty();
                    if self.event_alarm.is_none() && (had_defaults || defaults_given) {
                        event.set_no_default_alarm(true);
                    } else if self.event_alarm.is_some() && event.no_default_alarm() {
                        event.set_no_default_alarm(false);
                    }
                }
                event.recurrence = self.event_repeat.rule();
                if event.recurrence.is_empty() {
                    event.exdates.clear();
                    event.exrules.clear();
                }
                // Show As, where it would otherwise say another (a new
                // all-day event shown busy, a choice made): what's kept
                // stays as it was otherwise (Outlook's away or tentative).
                if event.shows_busy() != self.event_busy {
                    event.set_busy(self.event_busy);
                }
                if event.travel_time() != self.event_travel {
                    event.set_travel_time(self.event_travel);
                }
                // Its Proton Meet link: kept (its block back in the notes),
                // taken off, or made with the save.
                let meet = crate::sync::proton::meet::event_meet(&event);
                let wants_meet = self.event_proton_meet && self.event_meet_offered;
                crate::sync::proton::meet::set_event_meet(
                    &mut event,
                    meet.as_ref().filter(|_| wants_meet),
                );
                let make_meet = wants_meet && meet.is_none();
                // Guests: invited by mail, from the account they're organized from.
                // A guest a field.
                let guests: Vec<String> = self
                    .event_guests
                    .values(cx)
                    .into_iter()
                    .filter(|g| g.contains('@'))
                    .collect();
                let organizer = self.organizer_account(&event);
                let invite = !guests.is_empty() && organizer.is_some();
                if !guests.is_empty() {
                    let Some(a) = &organizer else {
                        self.calendar_error =
                            Some(t!("calendar-add-an-email-account-first-invitations").into());
                        cx.notify();
                        return;
                    };
                    // In someone else's calendar the account is a delegate
                    // of, they organize it, sent by the account.
                    if event.organizer.is_none() {
                        event.organizer = Some(self.backend.organizer_for(
                            &self.item_editors.event_calendar,
                            &a.email,
                            &a.name,
                        ));
                    }
                    let kept = event.attendees.clone();
                    event.attendees = guests
                        .iter()
                        .map(|g| {
                            kept.iter()
                                .find(|k| k.email.eq_ignore_ascii_case(g))
                                .cloned()
                                .unwrap_or(ical::Attendee {
                                    email: g.clone(),
                                    ..Default::default()
                                })
                        })
                        .collect();
                } else {
                    event.attendees.clear();
                }
                let calendar = self.item_editors.event_calendar.clone();
                let held = self.hand_over_event_lock();
                self.calendar_run(cx, move |b| {
                    let mut event = event;
                    let made = if make_meet {
                        b.add_proton_meet(&mut event, &calendar)
                    } else {
                        Ok(())
                    };
                    // In the calendar chosen: moved there if it was in another.
                    let calendar = (!calendar.is_empty()).then_some(calendar.as_str());
                    let saved = made.and_then(|()| b.save_event(event, calendar));
                    // Its lock, once saved through it (`event_server.rs`).
                    if let Some(uid) = held {
                        let _ = b.end_event_edit(&uid);
                    }
                    let saved = saved?;
                    match organizer.filter(|_| invite) {
                        Some(a) => {
                            let n = b.send_invitations(&a, &saved.event.uid)?;
                            Ok(t!("calendar-event-saved-and-invited", n = n))
                        }
                        None => Ok(t!("calendar-event-saved").into()),
                    }
                });
                self.event_editing = None;
            }
            Action::DeleteEvent(uid) => {
                let held = self.hand_over_event_lock();
                self.event_editing = None;
                if let Some(at) = self
                    .event_occurrence
                    .filter(|_| !self.event_all_repeats && self.event_repeat != Repeat::Never)
                {
                    self.calendar_run(cx, move |b| {
                        let deleted = b.delete_occurrence(&uid, at);
                        if let Some(uid) = held {
                            let _ = b.end_event_edit(&uid);
                        }
                        deleted.map(|()| t!("calendar-repeat-deleted").into())
                    });
                    return;
                }
                // Guests of an event you organize are told it's off.
                let stored = self
                    .backend
                    .calendar_events()
                    .into_iter()
                    .find(|s| s.event.uid == uid);
                let organizer = stored.as_ref().and_then(|s| {
                    (!s.event.attendees.is_empty())
                        .then(|| self.organizer_account(&s.event))
                        .flatten()
                });
                self.calendar_run(cx, move |b| {
                    let told = match organizer {
                        Some(a) => b.cancel_invitations(&a, &uid).unwrap_or(0),
                        None => 0,
                    };
                    // Its lock is released as it's deleted (`delete_event`).
                    let deleted = b.delete_event(&uid);
                    if let Some(uid) = held {
                        let _ = b.end_event_edit(&uid);
                    }
                    deleted?;
                    Ok(if told > 0 {
                        t!("calendar-event-deleted-told-its-cancelled", told = told)
                    } else {
                        t!("calendar-event-deleted").into()
                    })
                });
            }
            // Calendars from a mail account's provider, signed in as it is
            // (Google asks once for calendar access in the browser).
            Action::ConnectJmapCalendar(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let another = self.backend.primary_calendar_server().is_some();
                self.calendar_run(cx, move |b| {
                    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let n = if another {
                        b.add_calendar_source(|| b.use_mail_account_for_calendar(&a, cancel))?
                    } else {
                        b.use_mail_account_for_calendar(&a, cancel)?
                    };
                    Ok(t!("calendar-read-events-from", n = n, email = a.email))
                });
            }
            Action::SubscribeCalendarFeed => {
                let url = self.calendar_feed_url.read(cx).value().trim().to_owned();
                if url.is_empty() {
                    self.calendar_error = Some(t!("calendar-write-the-feeds-address").into());
                    cx.notify();
                    return;
                }
                self.calendar_feed_url
                    .update(cx, |i, cx| i.set_text("", w, cx));
                let minutes = self.feed_interval;
                self.calendar_run(cx, move |b| {
                    let n = b.subscribe_calendar_feed(&url, "", minutes)?;
                    Ok(t!("calendar-read-events", n = n))
                });
            }
            Action::NewFeedInterval(minutes) => self.feed_interval = minutes,
            Action::FeedInterval(id, minutes) => {
                if let Err(e) = self.backend.set_feed_interval(&id, minutes) {
                    self.calendar_error = Some(format!("{e:#}"));
                }
            }
            Action::AccountNotes(id, on) => {
                self.calendar_run(cx, move |b| {
                    b.set_account_notes(&id, on)?;
                    if !on {
                        return Ok(t!("calendar-account-notes-off").into());
                    }
                    let n = b.sync_notes()?;
                    Ok(t!("calendar-account-notes-on", n = n))
                });
            }
            Action::PinalBusy(id, on) => {
                self.calendar_run(cx, move |b| {
                    b.set_pinal_busy(&id, on)?;
                    Ok(if on {
                        t!("zero-access-busy-published").into()
                    } else {
                        t!("zero-access-busy-withdrawn").into()
                    })
                });
            }
            Action::ProtonTasks(id, on) => {
                self.calendar_run(cx, move |b| {
                    b.set_drive_tasks(&id, on)?;
                    if !on {
                        return Ok(t!("calendar-proton-tasks-off").into());
                    }
                    let n = b.in_calendar_source(&id, || b.sync_tasks())?;
                    Ok(t!("calendar-proton-tasks-on", n = n))
                });
            }
            Action::SyncCalendarSource(id) => {
                self.calendar_run(cx, move |b| {
                    let n = b.in_calendar_source(&id, || b.sync_calendar())?;
                    Ok(t!("calendar-read-events", n = n))
                });
            }
            Action::RemoveCalendarSource(id) => {
                self.calendar_run(cx, move |b| {
                    b.remove_calendar_source(&id)?;
                    Ok(t!("calendar-calendar-removed").into())
                });
            }
            Action::MoveCalendar(href, up) => {
                self.calendar_run(cx, move |b| {
                    b.move_calendar(&href, up)?;
                    Ok(t!("calendar-moved").into())
                });
            }
            Action::RenameCalendar(href) => {
                let name = self.collection_name.read(cx).value().trim().to_owned();
                if name.is_empty() {
                    self.calendar_error = Some(t!("calendar-write-the-new-name-in-the").into());
                    cx.notify();
                    return;
                }
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.calendar_run(cx, move |b| {
                    b.rename_calendar(&href, &name, "")?;
                    Ok(t!("calendar-renamed-the-calendar", name = name))
                });
            }
            Action::AttachToEvent(uid) => self.pick_event_attachment(uid, None, cx),
            Action::ReplaceEventAttachment(uid, managed_id) => {
                self.pick_event_attachment(uid, Some(managed_id), cx)
            }
            Action::RemoveEventAttachment(uid, managed_id) => {
                let occurrence = self.attachment_occurrence();
                self.calendar_run(cx, move |b| {
                    b.remove_event_attachment(&uid, &managed_id, occurrence)?;
                    Ok(t!("calendar-removed-the-attachment").into())
                });
            }
            Action::ImportCalendarFile(href) => {
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: Some(t!("calendar-import-prompt").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await {
                        let _ = this.update(cx, |this, cx| {
                            this.calendar_run(cx, move |b| {
                                let done = b.import_ics(&paths, href.as_deref())?;
                                let read =
                                    t!("calendar-imported-events", n = done.added + done.replaced);
                                Ok(match done.first_error {
                                    Some(e) if done.failed > 0 => crate::i18n::sentences(
                                        &read,
                                        &t!(
                                            "calendar-imported-some-failed",
                                            n = done.failed,
                                            e = e
                                        ),
                                    ),
                                    _ => read,
                                })
                            });
                        });
                    }
                })
                .detach();
            }
            Action::ExportCalendarFile(href) => {
                let name = href
                    .as_deref()
                    .and_then(|h| {
                        self.backend
                            .calendar_list()
                            .into_iter()
                            .find(|c| c.href == h)
                    })
                    .map(|c| c.name)
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| t!("calendar-views-calendar").to_owned());
                // Characters file systems refuse, out of the name.
                let file: String = name
                    .chars()
                    .map(|ch| if r#"/\:*?"<>|"#.contains(ch) { '-' } else { ch })
                    .collect();
                let start = self.save_start();
                let name = format!("{}.ics", file.trim());
                self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
                    this.calendar_run(cx, move |b| {
                        let n = b.export_ics(href.as_deref(), target.path())?;
                        target.commit()?;
                        Ok(t!("calendar-exported-events", n = n))
                    });
                });
            }
            Action::DeleteCalendar(href) => {
                let joined = self
                    .backend
                    .calendars()
                    .iter()
                    .any(|c| c.href == href && c.joined);
                self.calendar_run(cx, move |b| {
                    b.delete_calendar(&href)?;
                    Ok(if joined {
                        t!("calendar-left-the-calendar")
                    } else {
                        t!("calendar-deleted-the-calendar")
                    }
                    .into())
                });
            }
            Action::CreateCalendar => {
                let name = self.collection_name.read(cx).value().trim().to_owned();
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.calendar_run(cx, move |b| {
                    let made = b.create_calendar(&name, "")?;
                    Ok(t!("calendar-made-the-calendar", name = made.name))
                });
            }
            Action::AddTask => {
                let name = self.collection_name.read(cx).value().trim().to_owned();
                // Due as written in the task editor's Due field; else none.
                let due_text = self.task_due.read(cx).value().trim().to_owned();
                let due = if due_text.is_empty() {
                    0
                } else {
                    match self.read_when_in(&due_text, None) {
                        Some((t, ..)) => t,
                        None => {
                            self.calendar_error =
                                Some(t!("calendar-write-the-due-date-as-2026").into());
                            cx.notify();
                            return;
                        }
                    }
                };
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.task_due
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.calendar_run(cx, move |b| {
                    let t = b.add_task(&name, due)?;
                    Ok(t!("calendar-added-the-task", summary = t.event.summary))
                });
            }
            Action::CompleteTask(uid) => {
                if self.task_editing.as_ref() == Some(&uid) {
                    self.task_editing = None;
                }
                self.calendar_run(cx, move |b| {
                    b.complete_task(&uid, true)
                        .map(|()| t!("calendar-task-done").into())
                });
            }
            Action::EditTask(uid) => {
                let Some(t) = self
                    .backend
                    .calendar_tasks()
                    .into_iter()
                    .find(|t| t.event.uid == uid)
                else {
                    return;
                };
                let zone = find_zone(&t.event.tzid);
                let due = if t.event.start == 0 {
                    String::new()
                } else {
                    format_in(t.event.start, t.event.all_day, zone)
                };
                for (input, text) in [
                    (&self.task_title, t.event.summary.clone()),
                    (&self.task_due, due),
                ] {
                    input.update(w, cx, |i, w, cx| i.set_text(text, w, cx));
                }
                self.task_notes
                    .update(cx, |i, cx| i.set_text(t.event.description.clone(), w, cx));
                self.calendar_error = None;
                self.task_editing = Some(uid);
            }
            Action::CancelTaskEdit => {
                self.task_editing = None;
                self.task_due
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                cx.notify();
            }
            Action::SaveTask => {
                let Some(uid) = self.task_editing.clone() else {
                    return;
                };
                // Another job running (saved twice by Ctrl+Enter, say):
                // `calendar_run` would drop this one with the editor closed.
                if self.calendar_busy {
                    return;
                }
                let title = self.task_title.read(cx).value().trim().to_owned();
                let Some(notes) = Self::notes_value(&self.task_notes, cx) else {
                    self.calendar_error = Some(t!("calendar-notes-too-long").into());
                    cx.notify();
                    return;
                };
                let due_text = self.task_due.read(cx).value().trim().to_owned();
                let (due, all_day) = if due_text.is_empty() {
                    (0, false)
                } else {
                    // In the task's own zone, where it keeps one.
                    let zone = self
                        .backend
                        .calendar_tasks()
                        .into_iter()
                        .find(|t| t.event.uid == uid)
                        .and_then(|t| find_zone(&t.event.tzid));
                    match self.read_when_in(&due_text, zone).map(|(t, d, _)| (t, d)) {
                        Some(read) => read,
                        None => {
                            self.calendar_error =
                                Some(t!("calendar-write-the-due-date-as-2026").into());
                            cx.notify();
                            return;
                        }
                    }
                };
                self.task_editing = None;
                self.task_due
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.calendar_run(cx, move |b| {
                    b.edit_task(&uid, &title, &notes, due, all_day)
                        .map(|t| t!("calendar-saved-the-task", summary = t.event.summary))
                });
            }
            Action::DeleteTask(uid) => {
                self.task_editing = None;
                self.calendar_run(cx, move |b| {
                    b.delete_task(&uid)
                        .map(|()| t!("calendar-task-deleted").into())
                });
            }
            Action::ServerScheduling(on) => {
                self.calendar_run(cx, move |b| {
                    b.set_server_scheduling(on).map(|()| {
                        if on {
                            t!("calendar-the-calendar-server-now-sends-your").into()
                        } else {
                            t!("calendar-picacho-emails-your-invitations-again").into()
                        }
                    })
                });
            }
            Action::ResendInvitations(uid) => {
                let Some(stored) = self.backend.stored_event(&uid) else {
                    return;
                };
                let Some(a) = self.organizer_account(&stored.event) else {
                    self.calendar_error =
                        Some(t!("calendar-add-an-email-account-first-invitations").into());
                    cx.notify();
                    return;
                };
                self.calendar_run(cx, move |b| {
                    let n = b.resend_invitations(&a, &uid)?;
                    Ok(t!("calendar-invitations-sent-again-to", n = n))
                });
            }
            // The Find a Time grid, on the event's day (`find_time.rs`).
            Action::CheckFreeBusy => {
                self.find_time_action(super::find_time::FindTimeAction::Open, w, cx)
            }
            Action::ListHeld(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.held_submissions(&a),
                    move |this, result, cx| {
                        match result {
                            Ok(held) => this.held = Some((id.clone(), held)),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        cx.notify();
                    },
                );
            }
            Action::CancelHeld(id, submission) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                if let Some((_, held)) = self.held.as_mut() {
                    held.retain(|h| h.id != submission);
                }
                self.calendar_run(cx, move |b| {
                    Ok(if b.cancel_held(&a, &submission)? {
                        t!("calendar-taken-back-its-in-drafts").into()
                    } else {
                        t!("calendar-it-had-already-been-sent").into()
                    })
                });
            }
            _ => {}
        }
        cx.notify();
    }

    /// Reads again the calendars, tasks and contacts a JMAP server pushed
    /// changes to (`Backend::refresh_pushed_pim`). Called with the mail
    /// checks' timer.
    pub(super) fn refresh_pushed_pim(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| Ok(b.refresh_pushed_pim()),
            |this, read: anyhow::Result<crate::sync::jmap::Heard>, cx| {
                let Ok(read) = read else { return };
                if read.contacts {
                    this.contacts_cache.borrow_mut().take();
                }
                if read.pim() {
                    cx.notify();
                }
            },
        );
    }

    /// Shows reminders that are due, as notifications. Called with the
    /// mail checks' timer.
    pub(super) fn show_due_reminders(&mut self, cx: &mut Context<Self>) {
        if self.backend.calendar_server().is_none() {
            return;
        }
        self.task(
            cx,
            |b| {
                // What other devices dismissed or snoozed, where the
                // calendar can't keep that itself (when it's time).
                b.share_calendar_reminders();
                let now = chrono::Utc::now().timestamp();
                let gone = b.withdrawn_reminders(now);
                Ok((b.due_reminders(now), gone))
            },
            |this,
             result: anyhow::Result<(
                Vec<crate::manage::backend::calendar::reminders::DueReminder>,
                Vec<String>,
            )>,
             _| {
                let (due, gone) = result.unwrap_or_default();
                // Dismissed elsewhere (RFC 9074 §6): taken back, unless
                // another of its reminders is shown now under its key.
                for uid in gone
                    .iter()
                    .filter(|uid| !due.iter().any(|d| d.event.uid == **uid))
                {
                    crate::display::notify::withdraw_reminder(uid);
                }
                for due in due {
                    if !this.workspace_reminds(Some(due.calendar.as_str())) {
                        continue;
                    }
                    let e = &due.event;
                    let body = if e.location.is_empty() {
                        event_when(e)
                    } else {
                        format!("{} · {}", event_when(e), e.location)
                    };
                    let meeting = e.meeting().filter(|_| !e.cancelled);
                    crate::display::notify::reminder(
                        &reminded(e),
                        Some(&due.reminder),
                        &e.summary,
                        &body,
                        meeting.as_ref().map(|m| m.url.as_str()),
                    );
                }
            },
        );
        // Subscribed feeds whose interval has passed.
        if self
            .backend
            .calendar_sources()
            .iter()
            .any(|(_, s, _)| s.feed)
        {
            self.task(
                cx,
                |b| Ok(b.sync_due_feeds()),
                |_, read: anyhow::Result<usize>, cx| {
                    if read.is_ok_and(|n| n > 0) {
                        cx.notify();
                    }
                },
            );
        }
    }

    /// Opens what a tapped reminder told of: the Calendar on the event's
    /// day with the event open, or Tasks with the task open. Menus and
    /// Settings over the mail close, as for mail's notifications.
    pub(super) fn open_reminded(
        &mut self,
        reminded: crate::display::notify::Reminded,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use super::calendar_views::{AppView, CalAction};
        use crate::display::notify::Reminded;
        self.menu = None;
        self.presets_for = None;
        let view = match reminded {
            Reminded::Event { .. } => AppView::Calendar,
            Reminded::Task { .. } => AppView::Tasks,
        };
        // Settings → Calendar shown in its place gives way to the view.
        self.cal.manage = false;
        let open = CalAction::Open(view);
        if self.mobile.on {
            // Slides in on phones, as from Mailboxes; Back returns to
            // where they were.
            self.mobile_push(Action::Calendar(open), w, cx);
        } else if self.app_view != Some(view) || self.modal.is_some() {
            self.cal_action(open, w, cx);
        }
        match reminded {
            Reminded::Event {
                uid,
                day,
                occurrence,
            } => {
                self.cal_action(CalAction::OpenDay(day), w, cx);
                // Gone since (deleted, or its calendar removed): its day
                // still shows.
                self.handle(Action::EditEvent(uid, occurrence), w, cx);
            }
            Reminded::Task { uid } => self.handle(Action::EditTask(uid), w, cx),
        }
        cx.notify();
    }

    /// How often a feed can be read again: (minutes, words).
    fn feed_intervals() -> [(u32, &'static str); 4] {
        [
            (60, t!("calendar-every-hour")),
            (
                crate::sync::feed::DEFAULT_MINUTES,
                t!("calendar-every-6-hours"),
            ),
            (24 * 60, t!("calendar-every-day")),
            (7 * 24 * 60, t!("calendar-every-week")),
        ]
    }

    /// The switches keeping tasks and notes in a source's account where it
    /// can (each off until turned on): a zero-access Pinal account's sealed
    /// calendars keep notes; a Proton account's Proton Drive tasks and
    /// notes; a Tuta account's Tuta Drive tasks.
    fn account_switches(
        &self,
        id: &str,
        server: &crate::sync::caldav::Server,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let mut rows = Vec::new();
        let notes_caption = if !server.pinal_account.is_empty() {
            let on = self.backend.pinal_busy_on(id);
            rows.push(self.switch_setting(
                t!("zero-access-publish-busy"),
                t!("zero-access-publish-busy-about"),
                format!("calendar-pinal-busy-{id}"),
                on,
                Action::PinalBusy(id.to_owned(), !on),
                cx,
            ));
            t!("calendar-pinal-notes-caption")
        } else if !server.tuta_account.is_empty() && !server.feed {
            // Tasks alone: notebooks aren't kept in Tuta Drive.
            let on = self.backend.drive_tasks(id);
            rows.push(self.switch_setting(
                t!("calendar-proton-tasks"),
                t!("calendar-tuta-tasks-caption"),
                format!("calendar-proton-tasks-{id}"),
                on,
                Action::ProtonTasks(id.to_owned(), !on),
                cx,
            ));
            return rows;
        } else if !server.proton_account.is_empty() {
            let on = self.backend.drive_tasks(id);
            rows.push(self.switch_setting(
                t!("calendar-proton-tasks"),
                t!("calendar-proton-tasks-caption"),
                format!("calendar-proton-tasks-{id}"),
                on,
                Action::ProtonTasks(id.to_owned(), !on),
                cx,
            ));
            t!("calendar-proton-notes-caption")
        } else {
            return rows;
        };
        let on = self.backend.account_notes(id);
        rows.push(self.switch_setting(
            t!("calendar-account-notes"),
            notes_caption,
            format!("calendar-account-notes-{id}"),
            on,
            Action::AccountNotes(id.to_owned(), !on),
            cx,
        ));
        rows
    }

    /// Settings → Calendar: the sources beside the first (other accounts'
    /// calendars, subscribed feeds), each to read again or remove, and
    /// where more are added.
    fn calendar_sources_group(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let busy = self.calendar_busy;
        let first = self.backend.primary_calendar_server().is_some();
        let mut rows = Rows::new();
        for (id, server, synced) in self.backend.calendar_sources() {
            let when = synced
                .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                .map(|t| {
                    t.with_timezone(&chrono::Local)
                        .local(t!("dates-month-day-time"))
                })
                .unwrap_or_else(|| t!("calendar-never-read").to_owned());
            let kind = if server.feed {
                "feed"
            } else if !server.google_account.is_empty() {
                "google"
            } else if !server.proton_account.is_empty() {
                "proton"
            } else if !server.graph_account.is_empty() || !server.ews_account.is_empty() {
                "exchange"
            } else if !server.jmap_account.is_empty() {
                "jmap"
            } else {
                "caldav"
            };
            let caption = t!("calendar-source-caption", kind = kind, synced = when);
            let mut controls = div().flex().flex_wrap().items_center().gap_2();
            if server.feed {
                let every = if server.refresh_minutes == 0 {
                    crate::sync::feed::DEFAULT_MINUTES
                } else {
                    server.refresh_minutes
                };
                controls = controls.child(
                    self.segmented(
                        &format!("calendar-feed-every-{id}"),
                        Self::feed_intervals()
                            .into_iter()
                            .map(|(m, words)| {
                                (
                                    words.to_owned(),
                                    Action::FeedInterval(id.clone(), m),
                                    every == m,
                                )
                            })
                            .collect(),
                        cx,
                    )
                    .max_w(px(360.)),
                );
            }
            controls = controls
                .child(self.button(
                    SharedString::from(format!("calendar-source-sync-{id}")),
                    t!("calendar-read-now"),
                    "refresh",
                    Action::SyncCalendarSource(id.clone()),
                    false,
                    cx,
                ))
                .child(self.button(
                    SharedString::from(format!("calendar-source-remove-{id}")),
                    t!("calendar-remove"),
                    "close",
                    Action::RemoveCalendarSource(id.clone()),
                    false,
                    cx,
                ));
            rows = rows.row(self.setting_row(
                &self.backend.calendar_source_label(&id),
                &caption,
                controls,
            ));
            rows = rows.rows(self.account_switches(&id, &server, cx));
            if !server.jmap_account.is_empty() {
                rows = rows.row(self.participant_identities_setting(&id, cx));
            }
            // A CalDAV server's push and delegates, as the first source's.
            if server.dav() {
                rows = self.dav_source_rows(rows, &id, cx);
            }
        }
        // Another account, beside the first: as the first is set up.
        if first {
            let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(text),
                    )
                    .child(div().id(id).debug_selector(move || id.into()).child(field(
                        Input::new(input),
                        c,
                        busy,
                    )))
            };
            rows = rows.row(
                div()
                    .id("calendar-add-account")
                    .flex()
                    .flex_col()
                    .gap_3()
                    .max_w(px(420.))
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-add-another-account")),
                    )
                    .children(self.jmap_sources(
                        "calendar-add-jmap",
                        Action::ConnectJmapCalendar,
                        cx,
                    ))
                    .child(labelled(
                        t!("calendar-server"),
                        "calendar-url",
                        self.calendar_url.shown(cx),
                    ))
                    .child(labelled(
                        t!("calendar-user-name"),
                        "calendar-user",
                        self.calendar_user.shown(cx),
                    ))
                    .child(labelled(
                        t!("calendar-password"),
                        "calendar-password",
                        &self.calendar_password,
                    ))
                    .child(labelled(
                        t!("calendar-client-id"),
                        "calendar-client-id",
                        self.calendar_client_id.shown(cx),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                self.button(
                                    "calendar-connect",
                                    if busy {
                                        t!("calendar-connecting")
                                    } else {
                                        t!("calendar-add-calendars")
                                    },
                                    "plus",
                                    Action::ConnectCalendar,
                                    false,
                                    cx,
                                )
                                .when(busy, |d| d.opacity(0.6)),
                            )
                            .child(self.calendar_browser_sign_in(busy, cx)),
                    ),
            );
        }
        // A feed to subscribe to.
        rows = rows.row(
            div()
                .id("calendar-subscribe")
                .flex()
                .flex_col()
                .gap_2()
                .max_w(px(480.))
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-subscribe-caption")),
                )
                .child(
                    div()
                        .id("calendar-feed-url")
                        .debug_selector(|| "calendar-feed-url".into())
                        .child(field(Input::new(&self.calendar_feed_url), c, busy)),
                )
                .child(
                    self.segmented(
                        "calendar-feed-every",
                        Self::feed_intervals()
                            .into_iter()
                            .map(|(m, words)| {
                                (
                                    words.to_owned(),
                                    Action::NewFeedInterval(m),
                                    self.feed_interval == m,
                                )
                            })
                            .collect(),
                        cx,
                    ),
                )
                .child(div().flex().child(self.button(
                    "calendar-subscribe-button",
                    t!("calendar-subscribe"),
                    "plus",
                    Action::SubscribeCalendarFeed,
                    false,
                    cx,
                ))),
        );
        self.settings_group(t!("calendar-more-calendars"), rows)
    }

    /// The account an event you organize is sent from: the one whose
    /// address organizes it, or (for a new event) the first.
    /// The event's attached files (ATTACH); those the server keeps (RFC
    /// 8607 MANAGED-ID) can be removed here.
    /// A small Join button for an event's video meeting in a list whose
    /// rows open the event when clicked: a click on it joins only.
    /// `label` says which meeting it joins ("Join Zoom"), for its tooltip
    /// and screen readers.
    pub(super) fn join_chip(
        &self,
        id: impl Into<SharedString>,
        url: String,
        label: String,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let id: SharedString = id.into();
        let selector = id.to_string();
        div()
            .id(id)
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(label.clone())
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .py(px(3.))
            .rounded(px(radius_sm()))
            .bg(rgb(c.soft))
            .text_color(rgb(c.accent))
            .text_size(c.ts(11.5))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.border)))
            .child(icon_el("video", 13., c.accent))
            .child(t!("widgets-join"))
            .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, w, cx| {
                cx.stop_propagation();
                this.handle(Action::JoinMeeting(url.clone()), w, cx)
            }))
    }

    /// The event's video meeting, to join in one click: as saved (its
    /// CONFERENCE, its calendar's own properties) with the place and notes
    /// as they are typed now.
    /// The event editor's Proton Meet switch, for an event of a Proton
    /// calendar organized here (or a new one), changed as a whole.
    fn proton_meet_switch(&self, cx: &Context<Self>) -> Option<Div> {
        let one_repeat = self.event_occurrence.is_some() && !self.event_all_repeats;
        (self.event_meet_offered && !one_repeat).then(|| {
            self.switch_setting(
                t!("calendar-proton-meet"),
                t!("calendar-proton-meet-caption"),
                "event-proton-meet".into(),
                self.event_proton_meet,
                Action::EventProtonMeet(!self.event_proton_meet),
                cx,
            )
        })
    }

    /// Whether the event being edited may have a Proton Meet link made,
    /// in the calendar chosen; read when either changes, not when drawn.
    pub(super) fn offer_proton_meet(&mut self) {
        let uid = self.event_editing.clone().unwrap_or_default();
        self.event_meet_offered = self
            .backend
            .makes_proton_meet(&self.item_editors.event_calendar, &uid);
    }

    fn event_meeting(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let mut event = self
            .backend
            .stored_event(uid)
            .filter(|_| !uid.is_empty())
            .map(|s| s.event)
            .unwrap_or_default();
        event.location = Self::value(&self.event_location, cx);
        event.description = Self::value(&self.event_notes, cx);
        let meeting = event.meeting()?;
        Some(
            div()
                .flex()
                .child(self.button(
                    "event-join",
                    &meeting.label(),
                    "video",
                    Action::JoinMeeting(meeting.url),
                    true,
                    cx,
                ))
                .into_any_element(),
        )
    }

    /// Signing in to the CalDAV server in the form in the browser (OAuth),
    /// for servers that take no password.
    fn calendar_browser_sign_in(&self, busy: bool, cx: &Context<Self>) -> Stateful<Div> {
        self.button(
            "calendar-connect-browser",
            t!("calendar-sign-in-with-browser"),
            "",
            Action::ConnectCalendarInBrowser,
            false,
            cx,
        )
        .when(busy, |d| d.opacity(0.6))
    }

    /// Asks for a file and attaches it to event `uid` (in place of the
    /// attachment `replacing`, where given), for the repeat opened alone
    /// where only it is changed (`attachment_occurrence`).
    fn pick_event_attachment(
        &mut self,
        uid: String,
        replacing: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let occurrence = self.attachment_occurrence();
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(
                if replacing.is_some() {
                    t!("calendar-replace")
                } else {
                    t!("calendar-attach")
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picker.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |this, cx| {
                    this.calendar_run(cx, move |b| {
                        b.attach_to_event(&uid, &path, replacing.as_deref(), occurrence)?;
                        Ok(if replacing.is_some() {
                            t!("calendar-replaced-the-attachment")
                        } else {
                            t!("calendar-attached-the-file-to-the-event")
                        }
                        .into())
                    });
                });
            }
        })
        .detach();
    }

    /// The repeat of a repeating event that attachment changes are for
    /// (RFC 8607 §3.4 `rid`): the one opened, where only it is changed;
    /// `None` for the whole event.
    pub(super) fn attachment_occurrence(&self) -> Option<i64> {
        self.event_occurrence
            .filter(|_| !self.event_all_repeats && self.event_repeat != Repeat::Never)
    }

    fn event_attachments(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        if uid.is_empty() {
            return None;
        }
        let files = self
            .backend
            .event_attachments(uid, self.attachment_occurrence());
        if files.is_empty() {
            return None;
        }
        let mut list = div().id("event-attachments").flex().flex_col().gap_1();
        for (i, f) in files.into_iter().enumerate() {
            let name = if f.name.is_empty() {
                t!("calendar-attachment").to_owned()
            } else {
                f.name.clone()
            };
            let named = match f.size {
                Some(s) => t!("calendar-file-and-size", name = name, kb = s.div_ceil(1024)),
                None => name,
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("paperclip", 13., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(12.))
                            .child(named),
                    )
                    .when(!f.managed_id.is_empty(), |d| {
                        d.child(self.button(
                            format!("event-attachment-replace-{i}"),
                            t!("calendar-replace"),
                            "",
                            Action::ReplaceEventAttachment(uid.to_owned(), f.managed_id.clone()),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("event-attachment-remove-{i}"),
                            t!("calendar-remove"),
                            "",
                            Action::RemoveEventAttachment(uid.to_owned(), f.managed_id.clone()),
                            false,
                            cx,
                        ))
                    }),
            );
        }
        Some(list.into_any_element())
    }
    /// Under the guests: those the server says it couldn't reach (RFC 6638
    /// §7.3 SCHEDULE-STATUS 3.x or 5.x), and a way to send again.
    fn undelivered_guests(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let stored = self.backend.stored_event(uid).filter(|_| !uid.is_empty())?;
        let failed: Vec<String> = stored
            .event
            .attendees
            .iter()
            .filter(|g| g.delivery_failed())
            .map(|g| {
                if g.name.is_empty() {
                    g.email.clone()
                } else {
                    g.name.clone()
                }
            })
            .collect();
        if failed.is_empty() {
            return None;
        }
        Some(
            div()
                .id("event-undelivered")
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.danger))
                        .child(t!(
                            "calendar-the-server-couldnt-deliver-the-invitation",
                            addresses = failed.join(", ")
                        )),
                )
                .child(self.button(
                    "event-resend",
                    t!("calendar-send-again"),
                    "send",
                    Action::ResendInvitations(uid.to_owned()),
                    false,
                    cx,
                ))
                .into_any_element(),
        )
    }
    pub(super) fn organizer_account(&self, e: &Event) -> Option<Account> {
        let holds = |a: &Account, address: &str| {
            a.email.eq_ignore_ascii_case(address)
                || a.identities
                    .iter()
                    .any(|i| i.email.trim().eq_ignore_ascii_case(address))
        };
        match &e.organizer {
            Some(o) => self
                .accounts
                .iter()
                .find(|a| holds(a, &o.email))
                // Organized for someone by the account, their delegate.
                .or_else(|| {
                    let sender = crate::manage::backend::calendar::sent_by(o)?;
                    self.accounts.iter().find(|a| holds(a, &sender))
                })
                .cloned()
                // Another address of a Proton account whose calendars are
                // read (a calendar's own address organizes its events).
                .or_else(|| self.backend.organizing_account(&o.email)),
            None => self.accounts.first().cloned(),
        }
    }

    /// A start or end as written: the strict format, else (with Settings →
    /// Local AI → Understand dates) words like "tomorrow at 10" or "every
    /// monday at 9". Returns the moment, whether it's a date, and a rule
    /// when the words repeat.
    pub(super) fn read_when(&self, text: &str) -> Option<(i64, bool, Option<String>)> {
        self.read_when_in(text, self.event_zone_chosen)
    }

    /// `read_when` in `zone` (this computer's when `None`), for fields
    /// outside the event editor: a task's due date keeps its own zone.
    pub(super) fn read_when_in(
        &self,
        text: &str,
        zone: Option<chrono_tz::Tz>,
    ) -> Option<(i64, bool, Option<String>)> {
        let text = text.trim();
        if let Some((t, all_day)) = parse_in(text, zone) {
            return Some((t, all_day, None));
        }
        if text.is_empty() {
            return None;
        }
        let parser = self.when.as_ref()?;
        let read = match zone {
            Some(z) => parser.parse(text, &chrono::Utc::now().with_timezone(&z))?,
            None => parser.parse(text, &chrono::Local::now())?,
        };
        Some((read.at, false, read.rule))
    }

    /// A day typed in a field: 2026-12-24, or (with Understand dates) words
    /// such as "next friday" or "dec 24", read on this computer's calendar.
    pub(super) fn read_day(&self, text: &str) -> Option<chrono::NaiveDate> {
        let text = text.trim();
        if let Ok(d) = chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d") {
            return Some(d);
        }
        if text.is_empty() {
            return None;
        }
        let read = self.when.as_ref()?.parse(text, &chrono::Local::now())?;
        chrono::DateTime::from_timestamp(read.at, 0)
            .map(|t| t.with_timezone(&chrono::Local).date_naive())
    }

    /// Under a field a date is typed in, with Understand dates on: what
    /// the words are read as ("Tomorrow at 17:00"), or that they aren't a
    /// date. Nothing for an empty field or one in the written format, and
    /// nothing with the feature off. Read once for each text, as fields are
    /// drawn far more often than they change.
    pub(super) fn when_hint(
        &self,
        key: &'static str,
        text: &str,
        zone: Option<chrono_tz::Tz>,
    ) -> Option<Div> {
        let text = text.trim();
        if self.when.is_none() || text.is_empty() || parse_in(text, zone).is_some() {
            return None;
        }
        let read = {
            let mut hints = self.when_hints.borrow_mut();
            match hints.get(key) {
                Some((seen, read)) if seen == text => *read,
                _ => {
                    let read = self.read_when_in(text, zone).map(|(t, d, _)| (t, d));
                    hints.insert(key, (text.to_owned(), read));
                    read
                }
            }
        };
        let c = self.colors();
        let (line, color) = match read {
            Some((at, _)) => (
                crate::manage::composing::describe_later(at, chrono::Local::now()),
                c.accent,
            ),
            None => (
                t!("datetime-not-a-time-picacho-can-read").to_owned(),
                c.muted,
            ),
        };
        Some(
            div()
                .debug_selector(move || format!("{key}-hint"))
                .min_w_0()
                .text_size(c.ts(11.))
                .text_color(rgb(color))
                .child(line),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn edit_event(
        &mut self,
        uid: String,
        guests: Vec<String>,
        title: &str,
        start: &str,
        end: &str,
        location: &str,
        notes: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (input, text) in [
            (&self.event_title, title),
            (&self.event_start, start),
            (&self.event_end, end),
            (&self.event_location, location),
        ] {
            input.update(w, cx, |i, w, cx| i.set_text(text.to_owned(), w, cx));
        }
        self.event_notes
            .update(cx, |i, cx| i.set_text(notes.to_owned(), w, cx));
        self.event_guests.set_values(guests, w, cx);
        self.calendar_error = None;
        self.event_editing = Some(uid);
        self.offer_proton_meet();
    }

    pub(super) fn calendar_run(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<String> + Send + 'static,
    ) {
        if self.calendar_busy {
            return;
        }
        self.calendar_busy = true;
        self.calendar_error = None;
        self.task(cx, job, |this, result, cx| {
            this.calendar_busy = false;
            match result {
                Ok(done) => this.notice(done, false, cx),
                Err(e) => this.calendar_error = Some(format!("{e:#}")),
            }
        });
    }

    /// Reads the calendar from its server once at startup, quietly.
    pub(super) fn sync_calendar_at_start(&mut self, cx: &mut Context<Self>) {
        if self.backend.calendar_server().is_some() {
            self.task(
                cx,
                |b| {
                    // Locks a Picacho that ended unexpectedly left on events.
                    b.release_leftover_event_locks();
                    let _ = b.sync_calendar()?;
                    // Tasks and storage aren't worth failing the calendar for.
                    let _ = b.sync_tasks();
                    Ok(b.calendar_quota().ok().flatten())
                },
                |this, result, cx| {
                    if let Ok(quota) = result {
                        this.calendar_quota = quota;
                    }
                    cx.notify()
                },
            );
        }
    }

    /// Under the editor's time zone: what the start is here, when the zone
    /// chosen keeps another time.
    fn zone_note(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let zone = find_zone(&self.event_zone.read(cx).value())?;
        if same_as_here(zone) {
            return None;
        }
        let (start, all_day) = parse_in(&self.event_start.read(cx).value(), Some(zone))?;
        if all_day {
            return None;
        }
        let here = chrono::DateTime::from_timestamp(start, 0)?
            .with_timezone(&chrono::Local)
            .local(t!("dates-weekday-month-day-time"));
        Some(
            div()
                .id("event-zone-note")
                .debug_selector(|| "event-zone-note".into())
                .text_size(c.ts(11.5))
                .text_color(rgb(c.muted))
                .child(t!("calendar-thats-here", here = here))
                .into_any_element(),
        )
    }

    /// Runs `job` for the invitation in message `id`, and says how it went.
    pub(super) fn on_invitation(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend, &Account, &Mail) -> anyhow::Result<String> + Send + 'static,
    ) {
        let Some(m) = self.messages.find(id).cloned() else {
            return;
        };
        let Some(a) = self.account_of(&m) else { return };
        self.task(
            cx,
            move |b| job(&b, &a, &m),
            |this, r, cx| match r {
                Ok(done) => this.notice(done, false, cx),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// The guest's form for proposing another time.
    fn propose_form(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let labelled = |text: &'static str, el_id: &'static str, input: &Entity<InputState>| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(text),
                )
                .child(div().id(el_id).child(field(Input::new(input), c, false)))
        };
        div()
            .id("invite-propose-form")
            .debug_selector(|| "invite-propose-form".into())
            .role(Role::Form)
            .aria_label(t!("calendar-propose-a-new-time-2"))
            .mt_2()
            .flex()
            .flex_col()
            .gap_2()
            .max_w(px(420.))
            .child(labelled(
                t!("calendar-starts"),
                "propose-start",
                self.event_start.shown(cx),
            ))
            .children(self.when_hint(
                "propose-start",
                &self.event_start.read(cx).value(),
                self.event_zone_chosen,
            ))
            .child(labelled(
                t!("calendar-ends"),
                "propose-end",
                self.event_end.shown(cx),
            ))
            .children(self.when_hint(
                "propose-end",
                &self.event_end.read(cx).value(),
                self.event_zone_chosen,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-note-to-the-organizer-optional")),
                    )
                    .child(self.notes_field(
                        "propose-note",
                        t!("calendar-note-to-the-organizer-optional"),
                        &self.event_notes,
                        Action::SendProposal(id.to_owned()),
                        false,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        "propose-send",
                        t!("calendar-send-proposal"),
                        "send",
                        Action::SendProposal(id.to_owned()),
                        true,
                        cx,
                    ))
                    .child(self.button(
                        "propose-cancel",
                        t!("calendar-cancel"),
                        "close",
                        Action::CancelProposal,
                        false,
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// Buttons to use the calendars or contacts of each JMAP account whose
    /// server keeps them, instead of signing in to another server.
    pub(super) fn jmap_sources(
        &self,
        id: &'static str,
        action: fn(String) -> Action,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let c = self.colors();
        // Calendars and contacts are kept apart from mail; a mail account's
        // provider can serve them, as an option (see `dav_accounts`).
        let accounts: Vec<&Account> = self
            .accounts
            .iter()
            .filter(|a| crate::manage::backend::dav_accounts::MailProvider::of(a).is_some())
            .collect();
        if accounts.is_empty() {
            return None;
        }
        Some(
            div()
                .id(id)
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-or-use-your-email-providers-signed")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .children(accounts.into_iter().map(|a| {
                            self.button(
                                SharedString::from(format!("{id}-{}", a.id)),
                                &a.email,
                                "plus",
                                action(a.id.clone()),
                                false,
                                cx,
                            )
                        })),
                )
                .into_any_element(),
        )
    }

    /// The Calendar view: its toolbar, the event being added or edited,
    /// and the agenda or a Day, Week or Month grid. The calendar's
    /// settings are behind the toolbar's gear, and are what's shown until
    /// a calendar is connected.
    pub(super) fn calendar_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let heading = |text: &str| {
            div()
                .id("calendar-heading")
                .role(Role::Heading)
                .flex_1()
                .min_w_0()
                .text_size(c.ts(22.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text.to_owned())
        };
        if self.backend.primary_calendar_server().is_none() {
            // Laid out as the settings it is (`view_settings_page`), with
            // nothing behind it to go back to.
            return self
                .settings_column()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .size(px(40.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(rgb(Hue::Red.tint(c)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_el("calendar", 19., Hue::Red.ink(c))),
                        )
                        .child(heading(t!("calendar-views-connect-a-calendar"))),
                )
                .child(self.calendar_settings_page(cx))
                .into_any_element();
        }
        if self.cal.manage {
            return self.view_settings_page(
                (
                    "calendar-manage-done",
                    t!("calendar-views-calendar"),
                    Action::Calendar(super::calendar_views::CalAction::Manage(false)),
                ),
                ("calendar-heading", t!("calendar-views-calendar-settings")),
                self.calendar_settings_page(cx),
                cx,
            );
        }
        let can_add = self.backend.default_calendar().is_some() && self.event_editing.is_none();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_5()
            .child(self.calendar_toolbar(can_add, cx))
            .children(self.calendar_filter_row(cx))
            .child(match self.calendar_grid(cx) {
                // Beside the planner, while it's open (`time_blocks.rs`).
                Some(grid) => self.with_planner(grid, cx),
                None => self.calendar_agenda(cx),
            })
            .into_any_element()
    }

    /// The event being added or edited, for its frame (`item_editors.rs`)
    /// to show.
    pub(super) fn event_editor(&self, cx: &Context<Self>) -> Option<ItemForm> {
        let c = self.colors();
        let busy = self.calendar_busy;
        let uid = self.event_editing.as_ref()?;
        let over_jmap = self
            .backend
            .primary_calendar_server()
            .is_some_and(|s| !s.jmap_account.is_empty());
        let label = |text: &'static str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text)
        };
        let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
            div().flex().flex_col().gap_1().child(label(text)).child(
                div().id(id).debug_selector(move || id.into()).child(field(
                    Input::new(input),
                    c,
                    busy,
                )),
            )
        };
        let title = if uid.is_empty() {
            t!("calendar-new-event-2")
        } else {
            t!("calendar-edit-event-2")
        };
        let fields = div()
            .flex()
            .flex_col()
            .gap_4()
            .children(self.event_lock_note())
            .child(labelled(
                t!("calendar-title"),
                "event-title",
                self.event_title.shown(cx),
            ))
            .children(self.event_calendar_choice(cx))
            .children(self.event_also_in(uid, cx))
            .child(labelled(
                t!("calendar-starts-2026-11-24-10-00"),
                "event-start",
                self.event_start.shown(cx),
            ))
            .children(self.when_hint(
                "event-start",
                &self.event_start.read(cx).value(),
                find_zone(&self.event_zone.read(cx).value()),
            ))
            .child(labelled(
                t!("calendar-ends-empty-an-hour-later"),
                "event-end",
                self.event_end.shown(cx),
            ))
            .children(self.when_hint(
                "event-end",
                &self.event_end.read(cx).value(),
                find_zone(&self.event_zone.read(cx).value()),
            ))
            .child(labelled(
                t!("calendar-time-zone-the-times-above-are"),
                "event-zone",
                &self.event_zone,
            ))
            .children(self.zone_note(cx))
            .child(labelled(
                t!("calendar-where"),
                "event-location",
                self.event_location.shown(cx),
            ))
            .children(self.event_meeting(uid, cx))
            .children(self.proton_meet_switch(cx))
            // A focus block's email or task (`time_blocks.rs`).
            .children(self.focus_link_row(uid, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("calendar-notes")))
                    .child(self.notes_field(
                        "event-notes",
                        t!("calendar-notes"),
                        &self.event_notes,
                        Action::SaveEvent,
                        busy,
                        cx,
                    )),
            )
            .child(self.multi_field(
                MultiField::EventGuests,
                t!("calendar-guests-invited-by-mail"),
                busy,
                cx,
            ))
            .children(self.undelivered_guests(uid, cx))
            .children(self.event_attachments(uid, cx))
            .child(div().flex().items_center().gap_2().child(self.button(
                "event-free-busy",
                t!("calendar-find-a-time"),
                "calendar",
                Action::CheckFreeBusy,
                false,
                cx,
            )))
            .children(self.find_time_panel(cx))
            .when(self.event_extras_shown(), |d| {
                d.child(self.event_extras_rows(busy, cx))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-remind-me")),
                    )
                    .child(
                        self.segmented(
                            "event-alarm",
                            [
                                (t!("calendar-never"), None),
                                (t!("calendar-10-minutes-before"), Some(600)),
                                (t!("calendar-an-hour-before"), Some(3600)),
                                (t!("calendar-a-day-before"), Some(86_400)),
                            ]
                            .into_iter()
                            .map(|(label, a)| {
                                (
                                    label.to_owned(),
                                    Action::EventAlarm(a),
                                    self.event_alarm == a,
                                )
                            })
                            .collect(),
                            cx,
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-show-as")),
                    )
                    .child(self.segmented(
                        "event-busy",
                        vec![
                            (
                                t!("calendar-show-as-busy").into(),
                                Action::EventBusy(true),
                                self.event_busy,
                            ),
                            (
                                t!("calendar-show-as-free").into(),
                                Action::EventBusy(false),
                                !self.event_busy,
                            ),
                        ],
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(c.muted))
                            .child(t!("calendar-travel-time")),
                    )
                    .child(
                        self.segmented(
                            "event-travel",
                            travel_choices(self.event_travel)
                                .into_iter()
                                .map(|(label, t)| {
                                    (label, Action::EventTravel(t), self.event_travel == t)
                                })
                                .collect(),
                            cx,
                        ),
                    ),
            )
            .when(
                self.event_occurrence.is_some() && self.event_repeat != Repeat::Never,
                |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(c.ts(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(c.muted))
                                    .child(t!("calendar-this-event-repeats-change")),
                            )
                            .child(self.segmented(
                                "event-scope",
                                vec![
                                    (
                                        t!("calendar-only-this-one").into(),
                                        Action::EventScope(false),
                                        !self.event_all_repeats,
                                    ),
                                    (
                                        t!("calendar-every-repeat").into(),
                                        Action::EventScope(true),
                                        self.event_all_repeats,
                                    ),
                                ],
                                cx,
                            )),
                    )
                },
            )
            .when(
                self.event_occurrence.is_none()
                    || self.event_all_repeats
                    || self.event_repeat == Repeat::Never,
                |d| {
                    let mut choices = vec![
                        (t!("calendar-never").to_owned(), Repeat::Never),
                        (t!("calendar-daily").to_owned(), Repeat::Daily),
                        (t!("calendar-weekly").to_owned(), Repeat::Weekly),
                        (t!("calendar-monthly").to_owned(), Repeat::Monthly),
                        (t!("calendar-yearly").to_owned(), Repeat::Yearly),
                    ];
                    if let Repeat::Kept(rule) = &self.event_repeat {
                        let text = ical::Rule::parse(rule)
                            .map(|r| r.describe())
                            .unwrap_or_else(|| t!("calendar-as-it-was").into());
                        choices.push((text, self.event_repeat.clone()));
                    }
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(c.ts(12.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(c.muted))
                                    .child(t!("calendar-repeats")),
                            )
                            .child(
                                self.segmented(
                                    "event-repeat",
                                    choices
                                        .into_iter()
                                        .map(|(label, r)| {
                                            let on = self.event_repeat == r;
                                            (label, Action::EventRepeat(r), on)
                                        })
                                        .collect(),
                                    cx,
                                ),
                            )
                            .child(self.custom_repeat_form(cx)),
                    )
                },
            );
        let footer = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .when(!uid.is_empty(), |d| {
                d.child(
                    self.button(
                        "event-delete",
                        t!("calendar-delete"),
                        "trash",
                        Self::ask(
                            t!("calendar-delete-event-title"),
                            t!(
                                "calendar-delete-event-body",
                                name = Self::named(&Self::value(&self.event_title, cx))
                            ),
                            t!("calendar-delete"),
                            Action::DeleteEvent(uid.clone()),
                        ),
                        false,
                        cx,
                    )
                    .text_color(rgb(c.danger)),
                )
            })
            // Kept by the calendar server (RFC 8607), on
            // CalDAV; the server says whether it can.
            .when(!uid.is_empty() && !over_jmap, |d| {
                d.child(self.button(
                    "event-attach",
                    t!("calendar-attach-file"),
                    "paperclip",
                    Action::AttachToEvent(uid.clone()),
                    false,
                    cx,
                ))
            })
            .child(div().flex_1())
            .child(self.button(
                "event-cancel",
                t!("calendar-cancel"),
                "",
                Action::CancelEventEdit,
                false,
                cx,
            ))
            .child(self.button(
                "event-save",
                t!("calendar-save"),
                "check",
                Action::SaveEvent,
                true,
                cx,
            ));
        Some(ItemForm {
            id: "event-editor",
            label: if uid.is_empty() {
                t!("calendar-new-event")
            } else {
                t!("calendar-edit-event")
            }
            .to_owned(),
            title: title.to_owned(),
            mark: ItemMark::Icon("calendar"),
            fields: fields.children(
                (!uid.is_empty())
                    .then(|| {
                        self.linked_notes(
                            "event",
                            &[crate::manage::note_links::Linked::Event(uid.clone())],
                            Some(notes::About::Event(uid.clone(), self.event_occurrence)),
                            cx,
                        )
                    })
                    .flatten(),
            ),
            footer,
            error: self.calendar_error.clone(),
        })
    }

    /// The calendar's settings: connecting a server, its calendars, other
    /// sources, and what JMAP servers hold to send later. Settings →
    /// Calendar, and the Calendar view's gear.
    pub(super) fn calendar_settings_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let busy = self.calendar_busy;
        let label = |text: &'static str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text)
        };
        let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
            div().flex().flex_col().gap_1().child(label(text)).child(
                div().id(id).debug_selector(move || id.into()).child(field(
                    Input::new(input),
                    c,
                    busy,
                )),
            )
        };
        let Some(server) = self.backend.primary_calendar_server() else {
            let form = Rows::new()
                .row(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .max_w(px(420.))
                        .child(
                            div()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(t!(
                                    "calendar-fastmail-icloud-nextcloud-radicale-mailbox-org"
                                )),
                        )
                        .children(self.jmap_sources(
                            "calendar-jmap",
                            Action::ConnectJmapCalendar,
                            cx,
                        ))
                        .child(labelled(
                            t!("calendar-server"),
                            "calendar-url",
                            self.calendar_url.shown(cx),
                        ))
                        .child(labelled(
                            t!("calendar-user-name"),
                            "calendar-user",
                            self.calendar_user.shown(cx),
                        ))
                        .child(labelled(
                            t!("calendar-password"),
                            "calendar-password",
                            &self.calendar_password,
                        ))
                        .child(labelled(
                            t!("calendar-client-id"),
                            "calendar-client-id",
                            self.calendar_client_id.shown(cx),
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    self.button(
                                        "calendar-connect",
                                        if busy {
                                            t!("calendar-connecting")
                                        } else {
                                            t!("calendar-connect")
                                        },
                                        "plus",
                                        Action::ConnectCalendar,
                                        true,
                                        cx,
                                    )
                                    .when(busy, |d| d.opacity(0.6)),
                                )
                                .child(self.calendar_browser_sign_in(busy, cx)),
                        ),
                )
                .rows(self.calendar_error.clone().map(|e| {
                    div()
                        .id("calendar-error")
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e)
                }));
            return self
                .settings_column()
                .child(self.settings_group(t!("calendar-calendar-server-caldav"), form))
                .child(self.calendar_sources_group(cx))
                .children(self.source_certificates_group(
                    crate::manage::backend::pim_sources::Pim::Calendar,
                    cx,
                ))
                .children(self.meetings_groups(cx))
                .into_any_element();
        };
        let synced = self
            .backend
            .calendar_synced()
            .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
            .map(|t| {
                t.with_timezone(&chrono::Local)
                    .local(t!("dates-month-day-time"))
            })
            .unwrap_or_else(|| t!("calendar-never-read").to_owned());
        let over_jmap = !server.jmap_account.is_empty();
        let server_title = if over_jmap {
            t!("calendar-calendar-server-jmap")
        } else if !server.google_account.is_empty() {
            t!("calendar-calendars-google")
        } else if !server.proton_account.is_empty() {
            t!("calendar-calendars-proton")
        } else {
            t!("calendar-calendar-server-caldav")
        };
        let mut server_rows = Rows::new().row(
            self.setting_row(
                &server.url,
                &{
                    let account = self
                        .backend
                        .calendar_mail_account()
                        .and_then(|id| self.accounts.iter().find(|a| a.id == id))
                        .filter(|_| !over_jmap);
                    t!(
                        "calendar-read-read-again-each-time-picacho",
                        how = if over_jmap {
                            "jmap"
                        } else if account.is_some() {
                            "account"
                        } else if server.bearer {
                            "browser"
                        } else {
                            "password"
                        },
                        user = server.user,
                        email = account.map(|a| a.email.as_str()).unwrap_or_default(),
                        synced = synced
                    )
                },
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        self.button(
                            "calendar-sync",
                            if busy {
                                t!("calendar-reading")
                            } else {
                                t!("calendar-read-now")
                            },
                            "refresh",
                            Action::SyncCalendar,
                            false,
                            cx,
                        )
                        .when(busy, |d| d.opacity(0.6)),
                    )
                    .child(self.button(
                        "calendar-disconnect",
                        t!("calendar-disconnect"),
                        "close",
                        Action::DisconnectCalendar,
                        false,
                        cx,
                    )),
            ),
        );
        server_rows = server_rows.rows(self.account_switches("", &server, cx));
        // Changes made offline waiting, and what couldn't be done of them.
        if let Some(rows) = self.offline_rows(
            "calendar-offline".into(),
            self.backend.calendar_changes_waiting(),
            self.backend.calendar_offline_problems(),
            self.backend.calendar_queues(),
            cx,
        ) {
            server_rows = server_rows.row(rows);
        }
        // What the server said about shared calendars (JMAP).
        let notices = self.backend.calendar_notices();
        if !notices.is_empty() {
            server_rows = server_rows.row(self.setting(
                t!("calendar-shared-calendars"),
                &notices.join("\n"),
                self.button(
                    "calendar-notices-dismiss",
                    t!("calendar-dismiss"),
                    "close",
                    Action::DismissCalendarNotices,
                    false,
                    cx,
                ),
            ));
        }
        if over_jmap {
            server_rows = server_rows.row(self.participant_identities_setting("", cx));
        }
        let calendars: Vec<_> = self
            .backend
            .calendars()
            .into_iter()
            .filter(|c| c.writable)
            .collect();
        let default = self.backend.default_calendar().map(|c| c.href);
        if calendars.len() > 1 {
            server_rows = server_rows.row(
                self.setting(
                    t!("calendar-new-events-go-to"),
                    "",
                    self.dropdown(
                        "calendar-default",
                        calendars
                            .iter()
                            .map(|cal| {
                                (
                                    cal.name.clone(),
                                    Action::DefaultCalendar(cal.href.clone()),
                                    default.as_ref() == Some(&cal.href),
                                )
                            })
                            .collect(),
                        cx,
                    )
                    .max_w(px(420.)),
                ),
            );
        }
        // Google sends them itself, always; Proton's servers never do, so
        // Picacho sends Proton Calendar's by mail, as Proton's apps do.
        if !over_jmap && server.google_account.is_empty() && server.proton_account.is_empty() {
            server_rows = server_rows.row(self.switch_setting(
                t!("calendar-let-the-server-send-invitations"),
                "",
                "calendar-server-scheduling".into(),
                server.server_schedules,
                Action::ServerScheduling(!server.server_schedules),
                cx,
            ));
        }
        server_rows = server_rows.rows(self.working_hours_setting(cx));
        server_rows = self.tuta_calendar_rows(server_rows, &server, cx);
        server_rows = self.dav_default_alarm_rows(server_rows, &server, cx);
        server_rows = self.dav_calendar_rows(server_rows, &server, cx);
        server_rows = server_rows.rows(self.calendar_error.clone().map(|e| {
            div()
                .id("calendar-error")
                .text_size(c.ts(12.))
                .text_color(rgb(c.danger))
                .child(e)
        }));
        // A new calendar, or a task, named in one field.
        server_rows = server_rows.row(
            self.setting(
                t!("calendar-new-calendar-or-task"),
                "",
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().id("collection-name").w(px(200.)).child(field(
                        Input::new(self.collection_name.shown(cx)),
                        c,
                        busy,
                    )))
                    .child(
                        div()
                            .id("task-new-due")
                            .w(px(180.))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .when(self.task_editing.is_none(), |d| {
                                d.child(field(Input::new(self.task_due.shown(cx)), c, busy))
                                    .children(self.when_hint(
                                        "task-new-due",
                                        &self.task_due.read(cx).value(),
                                        None,
                                    ))
                            }),
                    )
                    .child(self.button(
                        "calendar-create",
                        t!("calendar-make-calendar"),
                        "plus",
                        Action::CreateCalendar,
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "task-add",
                        t!("calendar-add-task"),
                        "check",
                        Action::AddTask,
                        false,
                        cx,
                    )),
            ),
        );
        // Each calendar, to rename (to the name in the field) or delete.
        let all = self.backend.calendars();
        if !all.is_empty() {
            let mut list = div().id("calendar-list").flex().flex_col().gap_2();
            // One shared to read is there to be left.
            let listed: Vec<&crate::sync::caldav::Calendar> = all
                .iter()
                .filter(|c| c.writable || !c.shared_by.is_empty())
                .collect();
            for (place, cal) in listed.iter().enumerate() {
                // Up and down where the server keeps an order (CalDAV).
                let ordered = self.backend.orders_calendar(&cal.href);
                let first = place == 0;
                let last = place + 1 == listed.len();
                list = list.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(120.))
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(c.ts(13.))
                                        .child(cal.name.clone()),
                                )
                                .when(!cal.shared_by.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "calendar-shared-by-{}",
                                                cal.href
                                            )))
                                            .truncate()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .child(t!(
                                                "zero-access-shared-by",
                                                address = cal.shared_by.clone()
                                            )),
                                    )
                                })
                                // What its owner says it's for, where the
                                // server keeps that (RFC 4791 §5.2.1).
                                .when(!cal.description.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "calendar-description-{}",
                                                cal.href
                                            )))
                                            .truncate()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .child(cal.description.clone()),
                                    )
                                }),
                        )
                        .child(self.button(
                            format!("calendar-import-{}", cal.href),
                            t!("calendar-import"),
                            "",
                            Action::ImportCalendarFile(Some(cal.href.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("calendar-export-{}", cal.href),
                            t!("calendar-export"),
                            "",
                            Action::ExportCalendarFile(Some(cal.href.clone())),
                            false,
                            cx,
                        ))
                        .when(self.backend.shares_calendar(&cal.href), |d| {
                            d.child(self.button(
                                format!("calendar-share-{}", cal.href),
                                t!("sharing-share"),
                                "",
                                Action::OpenSharing(
                                    sharing::ShareKind::Calendar,
                                    cal.href.clone(),
                                    cal.name.clone(),
                                ),
                                false,
                                cx,
                            ))
                        })
                        .when(self.backend.has_public_links(&cal.href), |d| {
                            d.child(self.button(
                                format!("calendar-links-{}", cal.href),
                                t!("public-links"),
                                "",
                                Action::PublicLinks(public_links::PublicLinksAction::Open(
                                    cal.href.clone(),
                                    cal.name.clone(),
                                )),
                                false,
                                cx,
                            ))
                        })
                        .when(ordered && !first, |d| {
                            d.child(self.button(
                                format!("calendar-move-up-{}", cal.href),
                                t!("calendar-move-up"),
                                "",
                                Action::MoveCalendar(cal.href.clone(), true),
                                false,
                                cx,
                            ))
                        })
                        .when(ordered && !last, |d| {
                            d.child(self.button(
                                format!("calendar-move-down-{}", cal.href),
                                t!("calendar-move-down"),
                                "",
                                Action::MoveCalendar(cal.href.clone(), false),
                                false,
                                cx,
                            ))
                        })
                        // Its owner names one shared with the account.
                        .when(cal.shared_by.is_empty(), |d| {
                            d.child(self.button(
                                format!("calendar-rename-{}", cal.href),
                                t!("calendar-rename"),
                                "",
                                Action::RenameCalendar(cal.href.clone()),
                                false,
                                cx,
                            ))
                        })
                        .child({
                            // Someone else's shared with the account is left,
                            // not deleted.
                            let (label, title, body) = if cal.joined {
                                (
                                    t!("calendar-leave"),
                                    t!("calendar-leave-calendar-title"),
                                    t!(
                                        "calendar-leave-calendar-body",
                                        name = Self::named(&cal.name)
                                    ),
                                )
                            } else {
                                (
                                    t!("calendar-delete"),
                                    t!("calendar-delete-calendar-title"),
                                    t!(
                                        "calendar-delete-calendar-body",
                                        name = Self::named(&cal.name)
                                    ),
                                )
                            };
                            self.button(
                                format!("calendar-delete-{}", cal.href),
                                label,
                                "",
                                Self::ask(
                                    title,
                                    body,
                                    label,
                                    Action::DeleteCalendar(cal.href.clone()),
                                ),
                                false,
                                cx,
                            )
                            .text_color(rgb(c.danger))
                        }),
                );
                list = list
                    .children(self.sharing_panel(sharing::ShareKind::Calendar, &cal.href, cx))
                    .children(self.public_links_panel(&cal.href, cx));
            }
            let storage = self.calendar_quota.map(|(used, left)| {
                let mb = |b: u64| b as f64 / 1_048_576.0;
                t!(
                    "calendar-the-server-keeps-mb-of-yours",
                    used = format!("{:.0}", mb(used)),
                    left = format!("{:.0}", mb(left))
                )
            });
            server_rows = server_rows.row(
                self.setting_row(
                    t!("calendar-files"),
                    t!("calendar-files-hint"),
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.button(
                            "calendar-import-file",
                            t!("calendar-import"),
                            "upload",
                            Action::ImportCalendarFile(None),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "calendar-export-all",
                            t!("calendar-export-all"),
                            "download",
                            Action::ExportCalendarFile(None),
                            false,
                            cx,
                        )),
                ),
            );
            server_rows = server_rows.row(self.setting(
                t!("calendar-calendars"),
                &{
                    let rename = t!("calendar-rename-uses-the-name-written-in");
                    match storage {
                        Some(storage) => crate::i18n::sentences(rename, &storage),
                        None => rename.to_owned(),
                    }
                },
                list,
            ));
        }
        // Open tasks.
        // The workspace's calendars' tasks, one shown in several once.
        let tasks: Vec<_> = crate::manage::backend::calendar::tasks::listed_once(
            self.backend
                .calendar_tasks()
                .into_iter()
                .filter(|t| self.shows_calendar(&t.calendar)),
        );
        let mut task_section = None;
        if !tasks.is_empty() {
            let count = tasks.len();
            task_section = Some(
                div()
                    .id("calendar-tasks")
                    .role(Role::List)
                    .aria_label(t!("calendar-tasks"))
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .children(tasks.into_iter().take(50).enumerate().map(|(i, t)| {
                        let due = if t.event.start == 0 {
                            t!("calendar-no-due-date").to_owned()
                        } else if t.event.all_day {
                            chrono::DateTime::from_timestamp(t.event.start, 0)
                                .map(|d| d.local(t!("dates-weekday-month-day")))
                                .unwrap_or_default()
                        } else {
                            chrono::DateTime::from_timestamp(t.event.start, 0)
                                .map(|d| {
                                    d.with_timezone(&chrono::Local)
                                        .local(t!("dates-weekday-month-day-time"))
                                })
                                .unwrap_or_default()
                        };
                        let overdue =
                            t.event.start != 0 && t.event.start < chrono::Utc::now().timestamp();
                        div()
                            .id(SharedString::from(format!("task-{i}")))
                            .role(Role::ListItem)
                            .aria_label(t!("calendar-due", summary = t.event.summary, due = due))
                            .aria_position_in_set(i + 1)
                            .aria_size_of_set(count)
                            .px_4()
                            .py(px(10.))
                            .border_b_1()
                            .border_color(rgb(c.border))
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(c.ts(13.))
                                            .truncate()
                                            .child(t.event.summary.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(if overdue {
                                                c.danger
                                            } else {
                                                c.muted
                                            }))
                                            .child(if t.event.start == 0 {
                                                t!("calendar-no-due-date-2").to_owned()
                                            } else if overdue {
                                                t!("calendar-overdue", due = due)
                                            } else {
                                                t!("calendar-due-2", due = due)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .debug_selector(move || format!("task-edit-{i}"))
                                    .child(self.button(
                                        SharedString::from(format!("task-edit-{i}")),
                                        t!("calendar-edit"),
                                        "compose",
                                        Action::EditTask(t.event.uid.clone()),
                                        false,
                                        cx,
                                    )),
                            )
                            .child(self.button(
                                SharedString::from(format!("task-done-{i}")),
                                t!("calendar-done"),
                                "check",
                                Action::CompleteTask(t.event.uid.clone()),
                                false,
                                cx,
                            ))
                    })),
            );
        }
        // The task being edited.
        let mut task_editor = None;
        if let Some(uid) = &self.task_editing {
            task_editor = Some(
                div()
                    .id("task-editor")
                    .debug_selector(|| "task-editor".into())
                    .role(Role::Form)
                    .aria_label(t!("calendar-edit-task"))
                    .p_4()
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .max_w(px(480.))
                    .child(
                        div()
                            .text_size(c.ts(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("calendar-edit-task-2")),
                    )
                    .child(labelled(
                        t!("calendar-task"),
                        "task-title",
                        self.task_title.shown(cx),
                    ))
                    .child(labelled(
                        t!("calendar-due-2026-11-24-17-00"),
                        "task-due",
                        self.task_due.shown(cx),
                    ))
                    .children(self.when_hint(
                        "calendar-task-due",
                        &self.task_due.read(cx).value(),
                        None,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(label(t!("calendar-notes")))
                            .child(self.notes_field(
                                "task-notes",
                                t!("calendar-notes"),
                                &self.task_notes,
                                Action::SaveTask,
                                busy,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(self.button(
                                "task-save",
                                t!("calendar-save"),
                                "check",
                                Action::SaveTask,
                                true,
                                cx,
                            ))
                            .child(self.button(
                                "task-cancel",
                                t!("calendar-cancel"),
                                "close",
                                Action::CancelTaskEdit,
                                false,
                                cx,
                            ))
                            .child(self.button(
                                "task-delete",
                                t!("calendar-delete"),
                                "trash",
                                Self::ask(
                                    t!("calendar-delete-task-title"),
                                    t!(
                                        "calendar-delete-task-body",
                                        name = Self::named(&Self::value(&self.task_title, cx))
                                    ),
                                    t!("calendar-delete"),
                                    Action::DeleteTask(uid.clone()),
                                ),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        // Messages JMAP servers hold to send later.
        let jmap_accounts: Vec<&Account> = self
            .accounts
            .iter()
            .filter(|a| a.provider == crate::manage::model::Provider::Jmap)
            .collect();
        let mut held_rows = Rows::new();
        if !jmap_accounts.is_empty() {
            for a in jmap_accounts {
                let listed = self.held.as_ref().filter(|(id, _)| *id == a.id);
                let detail = match listed {
                    None => t!("calendar-messages-handed-to-the-server-to").to_owned(),
                    Some((_, held)) if held.is_empty() => {
                        t!("calendar-nothing-is-waiting").to_owned()
                    }
                    Some((_, held)) => t!("calendar-waiting", count = held.len()),
                };
                held_rows = held_rows.row(self.setting_row(
                    &a.email,
                    &detail,
                    self.button(
                        SharedString::from(format!("held-{}", a.id)),
                        t!("calendar-show"),
                        "refresh",
                        Action::ListHeld(a.id.clone()),
                        false,
                        cx,
                    ),
                ));
                for h in listed.map(|(_, h)| h.as_slice()).unwrap_or_default() {
                    let when = chrono::DateTime::from_timestamp(h.send_at, 0)
                        .map(|d| {
                            d.with_timezone(&chrono::Local)
                                .local(t!("dates-weekday-month-day-time"))
                        })
                        .unwrap_or_default();
                    held_rows = held_rows.row(self.setting_row(
                        if h.subject.is_empty() {
                            t!("calendar-no-subject")
                        } else {
                            &h.subject
                        },
                        &t!("calendar-goes", when = when),
                        self.button(
                            SharedString::from(format!("held-cancel-{}", h.id)),
                            t!("calendar-take-back"),
                            "undo",
                            Action::CancelHeld(a.id.clone(), h.id.clone()),
                            false,
                            cx,
                        ),
                    ));
                }
            }
        }
        self.settings_column()
            .when(task_section.is_some() || task_editor.is_some(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(self.section(t!("calendar-tasks")))
                        .children(task_section)
                        .children(task_editor),
                )
            })
            .child(self.settings_group(server_title, server_rows))
            .child(self.calendar_sources_group(cx))
            .children(
                self.source_certificates_group(
                    crate::manage::backend::pim_sources::Pim::Calendar,
                    cx,
                ),
            )
            .children(self.shared_calendars_group(cx))
            .children(self.meetings_groups(cx))
            .child(self.settings_group(t!("calendar-held-to-send-later"), held_rows))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn times_are_written_and_read_back() {
        let (t, all_day) = parse_local("2026-11-24 10:00").unwrap();
        assert!(!all_day);
        assert_eq!(format_local(t, false), "2026-11-24 10:00");
        let (d, all_day) = parse_local("2026-12-25").unwrap();
        assert!(all_day);
        assert_eq!(format_local(d, true), "2026-12-25");
        assert!(parse_local("tomorrow").is_none());
        assert_eq!(
            rule_without_times("FREQ=WEEKLY;BYDAY=MO;BYHOUR=9;BYMINUTE=30"),
            "FREQ=WEEKLY;BYDAY=MO"
        );
        assert_eq!(Repeat::of("FREQ=WEEKLY"), Repeat::Weekly);
        assert_eq!(
            Repeat::of(" freq=weekly;BYDAY=MO"),
            Repeat::Kept("freq=weekly;BYDAY=MO".into())
        );
        assert_eq!(find_zone("berlin"), Some(chrono_tz::Europe::Berlin));
        assert_eq!(find_zone("New York"), Some(chrono_tz::America::New_York));
        assert!(find_zone("nowhere").is_none());
        let (t, _) = parse_in("2026-11-24 10:00", Some(chrono_tz::Asia::Tokyo)).unwrap();
        // 10:00 in Tokyo is 01:00 UTC.
        assert_eq!(t, 1_795_482_000);
        assert_eq!(
            format_in(t, false, Some(chrono_tz::Asia::Tokyo)),
            "2026-11-24 10:00"
        );
        let e = Event {
            start: d,
            end: d + 86_400,
            all_day: true,
            ..Default::default()
        };
        assert!(event_when(&e).ends_with("all day"));
    }

    use super::super::tests::{act, frame, two_accounts};

    #[gpui::test]
    fn new_settings_pages_and_the_invitation_card_draw(cx: &mut gpui::TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        for page in [
            Page::Contacts,
            Page::Calendar,
            Page::Encryption,
            Page::General,
        ] {
            act(&view, Action::SettingsPage(page), cx);
            frame(cx);
        }
        // Settings → Contacts is the address books' settings; people are
        // added in the Contacts view, without a server.
        act(&view, Action::SettingsPage(Page::Contacts), cx);
        frame(cx);
        assert!(cx.debug_bounds("contacts-list").is_none());
        act(&view, Action::Close, cx);
        view.update(cx, |this, cx| {
            this.app_view = Some(super::super::calendar_views::AppView::Contacts);
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("contacts-list").is_some());
        act(&view, Action::NewContact, cx);
        frame(cx);
        assert!(cx.debug_bounds("contact-save").is_some());
        view.update_in(cx, |this, w, cx| {
            this.contact_name
                .update(w, cx, |i, w, cx| i.set_text("Rae Park", w, cx));
            // A value a field.
            this.contact_emails.set_values(
                ["rae@example.com".into(), "rae@work.example".into()],
                w,
                cx,
            );
            this.contact_pronouns
                .set_values(["they/them".into()], w, cx);
            this.contact_social.set_values(
                [
                    "Mastodon: @rae@example.social".into(),
                    "https://example.org/rae".into(),
                ],
                w,
                cx,
            );
            // Not one of RFC 9554's: not saved.
            this.contact_gender
                .update(w, cx, |i, w, cx| i.set_text("plural", w, cx));
        });
        frame(cx);
        assert!(cx.debug_bounds("contact-pronouns").is_some());
        act(&view, Action::SaveContact, cx);
        assert!(view.read_with(cx, |this, _| this.backend.contacts().is_empty()));
        view.update_in(cx, |this, w, cx| {
            this.contact_gender
                .update(w, cx, |i, w, cx| i.set_text("Neuter", w, cx));
        });
        act(&view, Action::SaveContact, cx);
        let cards = view.read_with(cx, |this, _| this.backend.contacts());
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].emails, ["rae@example.com", "rae@work.example"]);
        assert_eq!(cards[0].pronouns, ["they/them"]);
        assert_eq!(cards[0].gram_gender, "neuter");
        assert_eq!(
            cards[0].social,
            [
                ("Mastodon".to_owned(), "@rae@example.social".to_owned()),
                (String::new(), "https://example.org/rae".to_owned()),
            ]
        );
        act(&view, Action::EditContact(cards[0].uid.clone()), cx);
        view.read_with(cx, |this, cx| {
            assert_eq!(this.contact_name.read(cx).value().to_string(), "Rae Park");
        });
        act(&view, Action::RemoveContact(cards[0].uid.clone()), cx);
        assert!(view.read_with(cx, |this, _| this.backend.contacts().is_empty()));
        // The gear shows the address books' settings in the view's place.
        act(
            &view,
            Action::Calendar(super::super::calendar_views::CalAction::Manage(true)),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("contacts-list").is_none());
        assert!(cx.debug_bounds("contacts-import").is_some());
        act(
            &view,
            Action::Calendar(super::super::calendar_views::CalAction::Close),
            cx,
        );
        act(&view, Action::Settings, cx);
        // Reduce motion: chosen, and kept.
        act(
            &view,
            Action::SetMotion(super::super::motion::Motion::Reduced),
            cx,
        );
        assert!(cx.update(|_, cx| cx.reduce_motion()));
        act(
            &view,
            Action::SetMotion(super::super::motion::Motion::Full),
            cx,
        );
        assert!(!cx.update(|_, cx| cx.reduce_motion()));
        act(&view, Action::Close, cx);
        // An invitation shows its card, with answers for the invited.
        let (id, me) = view.read_with(cx, |this, _| {
            (this.messages[0].id.clone(), this.accounts[0].email.clone())
        });
        let event = ical::parse(&format!(
            "BEGIN:VCALENDAR\nMETHOD:REQUEST\nBEGIN:VEVENT\nUID:inv-1\nDTSTART:20261124T090000Z\nDTEND:20261124T100000Z\nSUMMARY:Planning\nLOCATION:Room 4\nORGANIZER;CN=Ana:mailto:ana@example.org\nATTENDEE:mailto:{me}\nEND:VEVENT\nEND:VCALENDAR\n"
        ))
        .events
        .remove(0);
        view.update(cx, |this, cx| {
            this.invitations.insert(
                id.clone(),
                Some(Invitation {
                    method: "REQUEST".into(),
                    event,
                    ..Default::default()
                }),
            );
            cx.notify();
        });
        act(&view, Action::Select(id), cx);
        frame(cx);
        assert!(cx.debug_bounds("invitation").is_some());
        assert!(cx.debug_bounds("invite-accepted").is_some());
        assert!(cx.debug_bounds("invite-declined").is_some());
        // A guest can propose another time.
        let id = view.read_with(cx, |this, _| this.selected.clone().unwrap());
        act(&view, Action::ProposeTime(id.clone()), cx);
        frame(cx);
        assert!(cx.debug_bounds("propose-send").is_some());
        view.read_with(cx, |this, cx| {
            assert_eq!(this.proposing.as_deref(), Some(id.as_str()));
            assert!(
                !this.event_start.read(cx).value().is_empty(),
                "the invitation's time is filled in"
            );
        });
        act(&view, Action::CancelProposal, cx);
        // A poll (VPOLL) asking you shows its choices, each to vote on.
        let poll = ical::parse(&format!(
            "BEGIN:VCALENDAR\nMETHOD:REQUEST\nBEGIN:VPOLL\nUID:poll-1\nSUMMARY:Offsite\nORGANIZER:mailto:ana@example.org\nBEGIN:PARTICIPANT\nPARTICIPANT-TYPE:VOTER\nCALENDAR-ADDRESS:mailto:{me}\nEND:PARTICIPANT\nBEGIN:VEVENT\nPOLL-ITEM-ID:1\nDTSTART:20261124T090000Z\nDTEND:20261124T100000Z\nEND:VEVENT\nBEGIN:VEVENT\nPOLL-ITEM-ID:2\nDTSTART:20261125T090000Z\nDTEND:20261125T100000Z\nEND:VEVENT\nEND:VPOLL\nEND:VCALENDAR\n"
        ))
        .polls
        .remove(0);
        view.update(cx, |this, cx| {
            this.invitations.insert(
                id.clone(),
                Some(Invitation {
                    method: "REQUEST".into(),
                    poll: Some(poll),
                    ..Default::default()
                }),
            );
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("poll").is_some());
        assert!(cx.debug_bounds("poll-send").is_some());
        act(
            &view,
            Action::PollChoice(id.clone(), 2, ical::vpoll::Choice::Maybe),
            cx,
        );
        act(
            &view,
            Action::PollChoice(id.clone(), 2, ical::vpoll::Choice::Yes),
            cx,
        );
        view.read_with(cx, |this, _| {
            let votes = &this.invitations[&id].as_ref().unwrap().votes;
            assert_eq!(votes, &[(2, ical::vpoll::Choice::Yes)]);
        });
        // An event's editor has its time zone; one elsewhere says what time it is here.
        act(&view, Action::Settings, cx);
        view.update(cx, |this, _| {
            // A calendar server, as far as the page is concerned.
            this.backend
                .store
                .set_preference(
                    "calendar_server",
                    r#"{"url":"https://dav.example","user":"qa"}"#,
                )
                .unwrap();
        });
        act(&view, Action::SettingsPage(Page::Calendar), cx);
        frame(cx);
        // Settings → Calendar is the calendar's settings, without the
        // calendar itself.
        assert!(cx.debug_bounds("calendar-toolbar").is_none());
        // Tasks: listed with Edit, opened in their own editor; the server
        // scheduling switch is offered for CalDAV.
        assert!(cx.debug_bounds("calendar-server-scheduling").is_some());
        view.update(cx, |this, _| {
            this.backend
                .store
                .set_preference(
                    "calendar_tasks",
                    r#"[{"event":{"uid":"t1","summary":"File taxes","location":"","description":"Receipts in the drawer","start":0,"end":0,"all_day":false,"organizer":null,"attendees":[],"sequence":0,"recurrence":"","cancelled":false,"task":true},"calendar":"https://dav.example/cal/","href":"https://dav.example/cal/t1.ics","etag":""}]"#,
                )
                .unwrap();
        });
        frame(cx);
        assert!(cx.debug_bounds("task-edit-0").is_some());
        act(&view, Action::EditTask("t1".into()), cx);
        frame(cx);
        assert!(cx.debug_bounds("task-editor").is_some());
        view.read_with(cx, |this, cx| {
            assert_eq!(this.task_title.read(cx).value().to_string(), "File taxes");
            assert!(this.task_due.read(cx).value().is_empty(), "no due date");
            assert_eq!(
                this.task_notes.read(cx).value().to_string(),
                "Receipts in the drawer"
            );
        });
        act(&view, Action::CancelTaskEdit, cx);
        frame(cx);
        assert!(cx.debug_bounds("task-editor").is_none());
        act(&view, Action::Close, cx);
        // The Calendar view: its toolbar, and the event editor over it
        // with its time zone (opened here without reading the server).
        view.update_in(cx, |this, w, cx| {
            this.app_view = Some(super::super::calendar_views::AppView::Calendar);
            this.event_editing = Some(String::new());
            this.event_zone
                .update(cx, |i, cx| i.set_text("Pacific/Kiritimati", w, cx));
            this.event_start
                .update(w, cx, |i, w, cx| i.set_text("2026-11-24 10:00", w, cx));
        });
        frame(cx);
        assert!(cx.debug_bounds("calendar-toolbar").is_some());
        assert!(cx.debug_bounds("event-editor").is_some());
        assert!(cx.debug_bounds("event-zone").is_some());
        assert!(
            cx.debug_bounds("event-zone-note").is_some(),
            "a zone 14 hours ahead differs from here"
        );
        // The gear shows the calendar's settings in its place.
        act(
            &view,
            Action::Calendar(super::super::calendar_views::CalAction::Manage(true)),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("calendar-toolbar").is_none());
        assert!(cx.debug_bounds("calendar-server-scheduling").is_some());
        act(
            &view,
            Action::Calendar(super::super::calendar_views::CalAction::Close),
            cx,
        );
        act(&view, Action::Settings, cx);
        // Checking a key: its fingerprint and a field for theirs.
        let bo = crate::manage::openpgp::test_key("Bo <bo@example.se>", "");
        let fp = view.update(cx, |this, _| {
            use pgp::ser::Serialize as _;
            let mut ring = crate::manage::openpgp::Keyring::default();
            ring.add_found(
                "bo@example.se",
                &pgp::composed::SignedPublicKey::from(bo).to_bytes().unwrap(),
            )
            .unwrap();
            let fp = ring.list()[0].fingerprint.clone();
            this.backend.set_keyring(ring).unwrap();
            fp
        });
        act(&view, Action::SettingsPage(Page::Encryption), cx);
        act(&view, Action::CheckKey(fp.clone()), cx);
        frame(cx);
        assert!(cx.debug_bounds("openpgp-check-panel").is_some());
        view.update_in(cx, |this, w, cx| {
            this.key_check_input
                .update(w, cx, |i, w, cx| i.set_text(fp.clone(), w, cx))
        });
        act(&view, Action::MatchFingerprint(fp.clone()), cx);
        assert!(view.read_with(cx, |this, _| this.backend.keyring().list()[0].verified));
        // Autocrypt's prefer-encrypt=mutual: a switch per account with a
        // key, off until turned on (Autocrypt 1.1 §2.2).
        let (id, me) = view.update(cx, |this, _| {
            let a = this.accounts[0].clone();
            let mut ring = crate::manage::openpgp::Keyring::clone(&this.backend.keyring());
            ring.secret.push(
                crate::manage::openpgp::test_key(&format!("Me <{}>", a.email), "")
                    .to_armored_string(Default::default())
                    .unwrap(),
            );
            this.backend.set_keyring(ring).unwrap();
            (a.id, a.email)
        });
        frame(cx);
        let switch: &'static str = format!("autocrypt-mutual-{id}").leak();
        assert!(cx.debug_bounds(switch).is_some());
        assert!(!view.read_with(cx, |this, _| this.backend.keyring().prefers_mutual(&me)));
        act(&view, Action::ToggleAutocryptMutual(me.clone()), cx);
        assert!(view.read_with(cx, |this, _| this.backend.keyring().prefers_mutual(&me)));
        act(&view, Action::ToggleAutocryptMutual(me.clone()), cx);
        assert!(!view.read_with(cx, |this, _| this.backend.keyring().prefers_mutual(&me)));
    }
}
