//! Settings → Calendar's Meeting polls and Booking links groups.
//!
//! A poll is started here: its title, people and place, how long, which
//! free times to propose (found in your calendars as Insert Available Times
//! finds them, `meeting_polls::suggest_slots`), how long it stays open, and
//! whether the invitation goes out by itself. Polls are listed with how
//! each time stands; a time is picked by hand where auto-send is off, or
//! the answers led nowhere. The window looks for answers every
//! `CHECK_EVERY` while a poll is open (`meetings_tick`), as the background
//! monitor does with the window closed.
//!
//! Booking links: the services added (Cal.com, Nextcloud, Proton, links
//! kept by hand), each with its pages to copy, open, hide, delete, or add.
//! A Proton page also says how soon it may be booked, whose busy time
//! keeps visitors off (the account's calendars), and whether each booking
//! gets a Proton Meet link; these are changed with Edit.
use super::*;
use crate::manage::backend::booking_links::{BookingKind, BookingLink, BookingService, NewLink};
use crate::manage::backend::meeting_polls::{self as polls, Poll, State};
use crate::manage::backend::scheduling as sched;

/// How often open polls are looked at for answers.
const CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(60);
/// The meeting lengths offered, in minutes.
const MINUTES: [i64; 5] = [15, 30, 45, 60, 90];
/// How many days a poll stays open, offered.
const OPEN_DAYS: [i64; 3] = [2, 3, 7];
/// How far ahead times are looked for, in days.
const AHEAD: i64 = 14;
/// No time sooner than this from now is proposed.
const LEAD: i64 = 3600;
/// Most times offered to choose from.
const OFFERED: usize = 12;
/// The notice a Proton page asks for, as offered: none, two hours, not
/// the same day, two days.
const NOTICES: [i64; 4] = crate::sync::proton::booking::NOTICE_MODES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MeetingsAction {
    NewPoll,
    ClosePollForm,
    PollMinutes(i64),
    PollOpenDays(i64),
    PollAccount(String),
    PollAuto(bool),
    FindPollTimes,
    TogglePollTime(i64),
    SendPoll,
    /// Sends poll (id)'s invitation for its time (index).
    PickPollTime(String, usize),
    CancelPoll(String),
    ForgetPoll(String),
    CheckPolls,
    /// Opens the form adding a service of this kind.
    AddService(BookingKind),
    CloseServiceForm,
    ServiceProton(String),
    SaveService,
    RemoveService(String),
    RefreshService(String),
    /// Opens the form making a page at this service (its id).
    NewLink(String),
    /// Opens the form changing page (service id, page id).
    EditLink(String, String),
    CloseLinkForm,
    LinkMinutes(i64),
    /// Proton: the notice asked (`NOTICES`), a calendar (its id) whose
    /// busy time counts or not, and a Proton Meet link for each booking.
    LinkNotice(i64),
    LinkConflict(String),
    /// Proton: the calendar a new page's bookings go in (its id).
    LinkCalendar(String),
    LinkMeet(bool),
    SaveLink,
    HideLink(String, String, bool),
    DeleteLink(String, String),
}

pub(super) struct MeetingsUi {
    pub(super) polls: Vec<Poll>,
    pub(super) services: Vec<BookingService>,
    loaded: bool,
    checking: bool,
    checked: Option<std::time::Instant>,
    busy: bool,
    error: Option<String>,
    poll_form: bool,
    poll_minutes: i64,
    poll_open_days: i64,
    poll_account: String,
    poll_auto: bool,
    /// Times offered to choose from; `None` while looking.
    poll_offered: Option<Vec<i64>>,
    poll_chosen: Vec<i64>,
    poll_lookup: u64,
    pub(super) poll_title: LazyInput,
    pub(super) poll_people: LazyInput,
    pub(super) poll_place: LazyInput,
    service_form: Option<BookingKind>,
    service_proton: String,
    pub(super) service_server: LazyInput,
    pub(super) service_user: LazyInput,
    pub(super) service_secret: LazyInput,
    link_form: Option<String>,
    /// The page the form changes; `None` makes a new one.
    link_editing: Option<String>,
    link_minutes: i64,
    link_notice: i64,
    link_conflicts: Vec<String>,
    link_meet: bool,
    /// The Proton account's calendars (id, name); `None` while read.
    link_calendars: Option<Vec<crate::sync::proton::booking::BookingCalendar>>,
    /// The calendar a new Proton page's bookings go in; empty: the first
    /// that can take them.
    link_book_in: String,
    link_lookup: u64,
    pub(super) link_title: LazyInput,
    pub(super) link_url: LazyInput,
    pub(super) link_description: LazyInput,
    pub(super) link_location: LazyInput,
}

impl Default for MeetingsUi {
    fn default() -> Self {
        Self {
            polls: Vec::new(),
            services: Vec::new(),
            loaded: false,
            checking: false,
            checked: None,
            busy: false,
            error: None,
            poll_form: false,
            poll_minutes: 30,
            poll_open_days: 3,
            poll_account: String::new(),
            poll_auto: true,
            poll_offered: None,
            poll_chosen: Vec::new(),
            poll_lookup: 0,
            poll_title: LazyInput::new(|| t!("meetings-poll-title-hint").into(), false),
            poll_people: LazyInput::new(|| t!("meetings-poll-people-hint").into(), false),
            poll_place: LazyInput::new(|| t!("meetings-poll-place-hint").into(), false),
            service_form: None,
            service_proton: String::new(),
            service_server: LazyInput::new(|| "https://cloud.example.com".into(), false),
            service_user: LazyInput::new(String::new, false),
            service_secret: LazyInput::new(String::new, true),
            link_form: None,
            link_editing: None,
            link_minutes: 30,
            link_notice: crate::sync::proton::booking::NOTICE_MODES[1],
            link_conflicts: Vec::new(),
            link_meet: false,
            link_calendars: None,
            link_book_in: String::new(),
            link_lookup: 0,
            link_title: LazyInput::new(|| t!("meetings-booking-title-hint").into(), false),
            link_url: LazyInput::new(|| "https://".into(), false),
            link_description: LazyInput::new(|| t!("meetings-booking-notes-hint").into(), false),
            link_location: LazyInput::new(|| t!("meetings-booking-place-hint").into(), false),
        }
    }
}

impl MeetingsUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 10] {
        [
            &self.poll_title,
            &self.poll_people,
            &self.poll_place,
            &self.service_server,
            &self.service_user,
            &self.service_secret,
            &self.link_title,
            &self.link_url,
            &self.link_description,
            &self.link_location,
        ]
    }
}

/// A time as the lists write it: its day and hour, here.
fn when(ts: i64) -> String {
    sched::written(ts, sched::here(), t!("dates-weekday-month-day-time"))
}

impl MailApp {
    /// Reads the polls and services kept, off the window's thread.
    pub(super) fn load_meetings(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| Ok((b.meeting_polls(), b.booking_services())),
            |this, result, cx| {
                if let Ok((polls, services)) = result {
                    this.meetings.polls = polls;
                    this.meetings.services = services;
                    this.meetings.loaded = true;
                    cx.notify();
                }
            },
        );
    }

    /// Now and then: open polls are looked at for answers.
    pub(super) fn meetings_tick(&mut self, cx: &mut Context<Self>) {
        if !self.meetings.loaded {
            return self.load_meetings(cx);
        }
        let due = self
            .meetings
            .checked
            .is_none_or(|at| at.elapsed() >= CHECK_EVERY);
        if self.meetings.checking
            || !due
            || !self
                .meetings
                .polls
                .iter()
                .any(|p| matches!(p.state, State::Open))
        {
            return;
        }
        self.check_meeting_polls(cx);
    }

    fn check_meeting_polls(&mut self, cx: &mut Context<Self>) {
        self.meetings.checking = true;
        self.meetings.checked = Some(std::time::Instant::now());
        self.task(
            cx,
            |b| Ok((b.check_meeting_polls()?, b.meeting_polls())),
            |this, result, cx| {
                this.meetings.checking = false;
                let (check, polls) = match result {
                    Ok(r) => r,
                    Err(e) => {
                        this.meetings.error = Some(format!("{e:#}"));
                        cx.notify();
                        return;
                    }
                };
                this.meetings.polls = polls;
                for title in &check.scheduled {
                    this.notice(
                        t!("meetings-poll-scheduled", title = title.as_str()),
                        false,
                        cx,
                    );
                }
                for title in &check.ready {
                    this.notice(t!("meetings-poll-ready", title = title.as_str()), false, cx);
                }
                for title in &check.no_time {
                    this.notice(
                        t!("meetings-poll-no-time", title = title.as_str()),
                        false,
                        cx,
                    );
                }
                for (title, why) in &check.failed {
                    this.notice(
                        t!(
                            "meetings-poll-not-sent",
                            title = title.as_str(),
                            why = why.as_str()
                        ),
                        true,
                        cx,
                    );
                }
                cx.notify();
            },
        );
    }

    /// Runs `job` off the window's thread, then reads the lists again; its
    /// answer, if any, as a notice, and `done` once it worked.
    fn meetings_run(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend) -> anyhow::Result<Option<String>> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if self.meetings.busy {
            return;
        }
        self.meetings.busy = true;
        self.meetings.error = None;
        let backend = self.backend.clone();
        let work = cx.background_executor().spawn(async move {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let said = job(&backend)?;
                Ok((said, backend.meeting_polls(), backend.booking_services()))
            }))
            .unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!(
                    "ui-something-went-wrong-while-doing-this"
                )))
            })
        });
        cx.spawn_in(w, async move |this, cx| {
            let result: anyhow::Result<(Option<String>, Vec<Poll>, Vec<BookingService>)> =
                work.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.meetings.busy = false;
                match result {
                    Ok((said, polls, services)) => {
                        this.meetings.polls = polls;
                        this.meetings.services = services;
                        this.meetings.loaded = true;
                        if let Some(said) = said {
                            this.notice(said, false, cx);
                        }
                        done(this, w, cx);
                    }
                    Err(e) => this.meetings.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn meetings_action(
        &mut self,
        action: MeetingsAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use MeetingsAction as A;
        let m = &mut self.meetings;
        match action {
            A::NewPoll => {
                m.poll_form = true;
                m.error = None;
                m.poll_chosen.clear();
                if m.poll_account.is_empty() {
                    m.poll_account = self
                        .accounts
                        .first()
                        .map(|a| a.id.clone())
                        .unwrap_or_default();
                }
                self.find_poll_times(cx);
            }
            A::ClosePollForm => {
                m.poll_form = false;
                m.poll_offered = None;
            }
            A::PollMinutes(minutes) => {
                m.poll_minutes = minutes;
                m.poll_chosen.clear();
                self.find_poll_times(cx);
            }
            A::PollOpenDays(days) => m.poll_open_days = days,
            A::PollAccount(id) => m.poll_account = id,
            A::PollAuto(on) => m.poll_auto = on,
            A::FindPollTimes => self.find_poll_times(cx),
            A::TogglePollTime(at) => {
                if let Some(i) = m.poll_chosen.iter().position(|t| *t == at) {
                    m.poll_chosen.remove(i);
                } else if m.poll_chosen.len() < polls::MOST_SLOTS {
                    m.poll_chosen.push(at);
                    m.poll_chosen.sort_unstable();
                }
            }
            A::SendPoll => self.send_poll(w, cx),
            A::PickPollTime(id, slot) => self.meetings_run(
                w,
                cx,
                move |b| {
                    b.schedule_meeting_poll(&id, slot)?;
                    Ok(Some(t!("meetings-poll-sent-invitation").into()))
                },
                |_, _, _| {},
            ),
            A::CancelPoll(id) => self.meetings_run(
                w,
                cx,
                move |b| b.cancel_meeting_poll(&id).map(|()| None),
                |_, _, _| {},
            ),
            A::ForgetPoll(id) => self.meetings_run(
                w,
                cx,
                move |b| b.forget_meeting_poll(&id).map(|()| None),
                |_, _, _| {},
            ),
            A::CheckPolls => {
                if !self.meetings.checking {
                    self.check_meeting_polls(cx);
                }
            }
            A::AddService(kind) => {
                m.service_form = Some(kind);
                m.error = None;
                if kind == BookingKind::Proton && m.service_proton.is_empty() {
                    m.service_proton = self
                        .accounts
                        .iter()
                        .find(|a| a.provider == crate::manage::model::Provider::Proton)
                        .map(|a| a.id.clone())
                        .unwrap_or_default();
                }
            }
            A::CloseServiceForm => m.service_form = None,
            A::ServiceProton(id) => m.service_proton = id,
            A::SaveService => self.save_service(w, cx),
            A::RemoveService(id) => self.meetings_run(
                w,
                cx,
                move |b| b.remove_booking_service(&id).map(|()| None),
                |_, _, _| {},
            ),
            A::RefreshService(id) => self.meetings_run(
                w,
                cx,
                move |b| b.refresh_booking_links(&id).map(|_| None),
                |_, _, _| {},
            ),
            A::NewLink(id) => {
                m.link_form = Some(id.clone());
                m.link_editing = None;
                m.link_notice = NOTICES[1];
                m.link_conflicts.clear();
                m.link_meet = false;
                m.link_book_in.clear();
                m.error = None;
                for field in [&m.link_description, &m.link_location] {
                    field.update(w, cx, |s, w, cx| s.set_value("", w, cx));
                }
                self.load_link_calendars(id, cx);
            }
            A::EditLink(id, link) => {
                let Some(l) = m
                    .services
                    .iter()
                    .find(|s| s.id == id)
                    .and_then(|s| s.links.iter().find(|l| l.id == link))
                    .cloned()
                else {
                    return;
                };
                m.link_form = Some(id.clone());
                m.link_editing = Some(link);
                m.link_minutes = l.minutes;
                m.link_notice = l.notice;
                m.link_conflicts = l.conflicts.clone();
                m.link_meet = l.meet;
                m.link_book_in = l.calendar.clone();
                m.error = None;
                for (field, text) in [
                    (&m.link_title, &l.title),
                    (&m.link_description, &l.description),
                    (&m.link_location, &l.location),
                ] {
                    field.update(w, cx, |s, w, cx| s.set_value(text.clone(), w, cx));
                }
                self.load_link_calendars(id, cx);
            }
            A::CloseLinkForm => {
                m.link_form = None;
                m.link_editing = None;
            }
            A::LinkMinutes(minutes) => m.link_minutes = minutes,
            A::LinkNotice(n) if NOTICES.contains(&n) => m.link_notice = n,
            A::LinkNotice(_) => {}
            A::LinkConflict(calendar) => {
                if let Some(i) = m.link_conflicts.iter().position(|c| *c == calendar) {
                    m.link_conflicts.remove(i);
                } else if m.link_conflicts.len() < crate::sync::proton::booking::MAX_CONFLICTS {
                    m.link_conflicts.push(calendar);
                }
            }
            A::LinkMeet(on) => m.link_meet = on,
            A::LinkCalendar(id) => m.link_book_in = id,
            A::SaveLink => self.save_link(w, cx),
            A::HideLink(id, link, hidden) => self.meetings_run(
                w,
                cx,
                move |b| b.set_booking_link_hidden(&id, &link, hidden).map(|()| None),
                |_, _, _| {},
            ),
            A::DeleteLink(id, link) => self.meetings_run(
                w,
                cx,
                move |b| b.delete_booking_link(&id, &link).map(|()| None),
                |_, _, _| {},
            ),
        }
        cx.notify();
    }

    /// Reads the calendars a Proton service's pages may take busy time
    /// from, for the form; none for other services.
    fn load_link_calendars(&mut self, id: String, cx: &mut Context<Self>) {
        let m = &mut self.meetings;
        let proton = m
            .services
            .iter()
            .any(|s| s.id == id && s.kind == BookingKind::Proton);
        m.link_lookup += 1;
        if !proton {
            m.link_calendars = Some(Vec::new());
            return;
        }
        m.link_calendars = None;
        let lookup = m.link_lookup;
        self.task(
            cx,
            move |b| b.booking_calendars(&id),
            move |this, result, cx| {
                if this.meetings.link_lookup != lookup {
                    return;
                }
                match result {
                    Ok(list) => this.meetings.link_calendars = Some(list),
                    Err(e) => {
                        this.meetings.link_calendars = Some(Vec::new());
                        this.meetings.error = Some(format!("{e:#}"));
                    }
                }
                cx.notify();
            },
        );
    }

    /// Looks for free times to propose, as long as the meeting chosen.
    fn find_poll_times(&mut self, cx: &mut Context<Self>) {
        let m = &mut self.meetings;
        m.poll_lookup += 1;
        m.poll_offered = None;
        let (lookup, length) = (m.poll_lookup, m.poll_minutes * 60);
        let now = chrono::Utc::now().timestamp() + LEAD;
        self.task(
            cx,
            move |b| {
                b.refresh_stale_calendars(sched::STALE);
                Ok(polls::suggest_slots(
                    &b.free_times(now, AHEAD, length),
                    length,
                    OFFERED,
                ))
            },
            move |this, result, cx| {
                if this.meetings.poll_lookup != lookup {
                    return;
                }
                this.meetings.poll_offered = Some(result.unwrap_or_default());
                cx.notify();
            },
        );
    }

    fn send_poll(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let m = &self.meetings;
        let people = m.poll_people.text(cx);
        let attendees: Vec<String> = match crate::sync::smtp::recipients(&people) {
            Ok(list) => list.into_iter().map(|(_, a)| a).collect(),
            Err(e) => {
                self.meetings.error = Some(format!("{e:#}"));
                return;
            }
        };
        let new = polls::NewPoll {
            account: m.poll_account.clone(),
            title: m.poll_title.text(cx),
            location: m.poll_place.text(cx),
            notes: String::new(),
            length: m.poll_minutes * 60,
            slots: m.poll_chosen.clone(),
            attendees,
            days_open: m.poll_open_days,
            auto_send: m.poll_auto,
        };
        self.meetings_run(
            w,
            cx,
            move |b| {
                let p = b.start_meeting_poll(new)?;
                Ok(Some(t!("meetings-poll-sent", count = p.attendees.len())))
            },
            |this, w, cx| {
                let m = &mut this.meetings;
                m.poll_form = false;
                m.poll_offered = None;
                m.poll_chosen.clear();
                for field in [&m.poll_title, &m.poll_people, &m.poll_place] {
                    field.update(w, cx, |s, w, cx| s.set_value("", w, cx));
                }
            },
        );
    }

    fn save_service(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let m = &self.meetings;
        let Some(kind) = m.service_form else {
            return;
        };
        let service = BookingService {
            kind,
            server: m.service_server.text(cx).trim().to_owned(),
            user: m.service_user.text(cx).trim().to_owned(),
            proton_account: m.service_proton.clone(),
            ..Default::default()
        };
        let secret = zeroize::Zeroizing::new(m.service_secret.text(cx));
        self.meetings_run(
            w,
            cx,
            move |b| b.add_booking_service(service, &secret).map(|_| None),
            |this, w, cx| {
                let m = &mut this.meetings;
                m.service_form = None;
                for field in [&m.service_server, &m.service_user, &m.service_secret] {
                    field.update(w, cx, |s, w, cx| s.set_value("", w, cx));
                }
            },
        );
    }

    fn save_link(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let m = &self.meetings;
        let Some(id) = m.link_form.clone() else {
            return;
        };
        let new = NewLink {
            title: m.link_title.text(cx),
            minutes: m.link_minutes,
            url: m.link_url.text(cx),
            description: m.link_description.text(cx),
            location: m.link_location.text(cx),
            calendar: m.link_book_in.clone(),
            notice: m.link_notice,
            conflicts: m.link_conflicts.clone(),
            meet: m.link_meet,
        };
        let editing = m.link_editing.clone();
        self.meetings_run(
            w,
            cx,
            move |b| match editing {
                Some(link) => b
                    .update_booking_link(&id, &link, new)
                    .map(|_| Some(t!("meetings-booking-changed").into())),
                None => b.create_booking_link(&id, new).map(|_| None),
            },
            |this, w, cx| {
                let m = &mut this.meetings;
                m.link_form = None;
                m.link_editing = None;
                for field in [
                    &m.link_title,
                    &m.link_url,
                    &m.link_description,
                    &m.link_location,
                ] {
                    field.update(w, cx, |s, w, cx| s.set_value("", w, cx));
                }
            },
        );
    }

    /// Calendar settings' Meeting polls and Booking links groups.
    pub(super) fn meetings_groups(&self, cx: &Context<Self>) -> [Div; 2] {
        [
            self.settings_group(t!("meetings-polls"), self.poll_rows(cx)),
            self.settings_group(t!("meetings-booking-links"), self.booking_rows(cx)),
        ]
    }

    fn meetings_label(&self, text: &str) -> Div {
        let c = self.colors();
        div()
            .text_size(c.ts(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(c.muted))
            .child(text.to_owned())
    }

    fn meetings_field(
        &self,
        id: &'static str,
        label: &str,
        input: &LazyInput,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.meetings_label(label))
            .child(
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .max_w(px(420.))
                    .child(field(Input::new(input.shown(cx)), c, self.meetings.busy)),
            )
    }

    fn meetings_error(&self) -> Option<Stateful<Div>> {
        let c = self.colors();
        self.meetings.error.clone().map(|e| {
            div()
                .id("meetings-error")
                .debug_selector(|| "meetings-error".into())
                .text_size(c.ts(12.))
                .text_color(rgb(c.danger))
                .child(e)
        })
    }

    fn poll_rows(&self, cx: &Context<Self>) -> Rows {
        let m = &self.meetings;
        let act = |a: MeetingsAction| Action::Meetings(a);
        let mut rows = Rows::new().row(
            self.setting_row(
                t!("meetings-polls-about"),
                t!("meetings-polls-about-caption"),
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        "poll-new",
                        t!("meetings-poll-new"),
                        "plus",
                        act(MeetingsAction::NewPoll),
                        false,
                        cx,
                    ))
                    .when(
                        m.polls.iter().any(|p| matches!(p.state, State::Open)),
                        |d| {
                            d.child(self.button(
                                "poll-check",
                                if m.checking {
                                    t!("meetings-poll-checking")
                                } else {
                                    t!("meetings-poll-check")
                                },
                                "refresh",
                                act(MeetingsAction::CheckPolls),
                                false,
                                cx,
                            ))
                        },
                    ),
            ),
        );
        if m.poll_form {
            rows = rows.row(self.poll_form(cx));
        }
        for p in m.polls.iter().rev() {
            rows = rows.row(self.poll_row(p, cx));
        }
        rows
    }

    fn poll_form(&self, cx: &Context<Self>) -> Stateful<Div> {
        let m = &self.meetings;
        let c = self.colors();
        let act = |a: MeetingsAction| Action::Meetings(a);
        let lengths = self.segmented(
            "poll-minutes",
            MINUTES
                .iter()
                .map(|&n| {
                    (
                        t!("meetings-minutes", minutes = n),
                        act(MeetingsAction::PollMinutes(n)),
                        m.poll_minutes == n,
                    )
                })
                .collect(),
            cx,
        );
        let open_days = self.segmented(
            "poll-open-days",
            OPEN_DAYS
                .iter()
                .map(|&n| {
                    (
                        t!("meetings-days", days = n),
                        act(MeetingsAction::PollOpenDays(n)),
                        m.poll_open_days == n,
                    )
                })
                .collect(),
            cx,
        );
        let mut times = div()
            .id("poll-times")
            .debug_selector(|| "poll-times".into())
            .flex()
            .flex_wrap()
            .gap_2();
        match &m.poll_offered {
            None => {
                times = times.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("meetings-poll-looking")),
                )
            }
            Some(offered) if offered.is_empty() => {
                times = times.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("meetings-poll-no-free-times")),
                )
            }
            Some(offered) => {
                for (i, &at) in offered.iter().enumerate() {
                    times = times.child(self.choice_chip(
                        format!("poll-time-{i}"),
                        when(at),
                        String::new(),
                        None,
                        m.poll_chosen.contains(&at),
                        act(MeetingsAction::TogglePollTime(at)),
                        cx,
                    ));
                }
            }
        }
        let accounts: Vec<(String, Action, bool)> = self
            .accounts
            .iter()
            .map(|a| {
                (
                    a.email.clone(),
                    act(MeetingsAction::PollAccount(a.id.clone())),
                    a.id == m.poll_account,
                )
            })
            .collect();
        let can_send = m.poll_chosen.len() >= 2 && !m.busy;
        div()
            .id("poll-form")
            .debug_selector(|| "poll-form".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(self.meetings_field("poll-title", t!("meetings-poll-title"), &m.poll_title, cx))
            .child(self.meetings_field(
                "poll-people",
                t!("meetings-poll-people"),
                &m.poll_people,
                cx,
            ))
            .child(self.meetings_field("poll-place", t!("meetings-poll-place"), &m.poll_place, cx))
            .when(accounts.len() > 1, |d| {
                d.child(self.setting(
                    t!("meetings-poll-from"),
                    "",
                    self.dropdown("poll-account", accounts, cx),
                ))
            })
            .child(self.setting(t!("meetings-poll-length"), "", lengths))
            .child(
                self.setting(
                    t!("meetings-poll-times-label"),
                    &t!("meetings-poll-times-caption", most = polls::MOST_SLOTS),
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(times)
                        .child(div().flex().child(self.button(
                            "poll-find-times",
                            t!("meetings-poll-look-again"),
                            "refresh",
                            act(MeetingsAction::FindPollTimes),
                            false,
                            cx,
                        ))),
                ),
            )
            .child(self.setting(t!("meetings-poll-open-for"), "", open_days))
            .child(self.switch_setting(
                t!("meetings-poll-auto"),
                t!("meetings-poll-auto-caption"),
                "poll-auto".into(),
                m.poll_auto,
                act(MeetingsAction::PollAuto(!m.poll_auto)),
                cx,
            ))
            .children(self.meetings_error())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        self.button(
                            "poll-send",
                            t!("meetings-poll-send"),
                            "send",
                            act(MeetingsAction::SendPoll),
                            true,
                            cx,
                        )
                        .when(!can_send, |d| d.opacity(0.5)),
                    )
                    .child(self.button(
                        "poll-cancel-form",
                        t!("calendar-cancel"),
                        "close",
                        act(MeetingsAction::ClosePollForm),
                        false,
                        cx,
                    )),
            )
    }

    fn poll_row(&self, p: &Poll, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let act = |a: MeetingsAction| Action::Meetings(a);
        let answered = p.ballots.len();
        let state = match &p.state {
            State::Open => t!(
                "meetings-poll-state-open",
                answered = answered,
                asked = p.attendees.len(),
                closes = when(p.closes)
            ),
            State::Ready { .. } => t!("meetings-poll-state-ready").to_owned(),
            State::Scheduling { .. } => t!("meetings-poll-state-sending").to_owned(),
            State::Scheduled { slot, .. } => {
                t!("meetings-poll-state-scheduled", time = p.slot_text(*slot))
            }
            State::NoTime => t!("meetings-poll-state-no-time").to_owned(),
            State::Cancelled => t!("meetings-poll-state-cancelled").to_owned(),
        };
        let caption = if p.error.is_empty() {
            state
        } else {
            format!("{state}\n{}", p.error)
        };
        let id = p.id.clone();
        let controls = div()
            .flex()
            .gap_2()
            .when(p.is_open(), |d| {
                d.child(self.button(
                    SharedString::from(format!("poll-stop-{}", p.id)),
                    t!("meetings-poll-stop"),
                    "close",
                    Self::ask(
                        t!("meetings-poll-stop-title"),
                        t!("meetings-poll-stop-body", title = p.title.as_str()),
                        t!("meetings-poll-stop"),
                        act(MeetingsAction::CancelPoll(id.clone())),
                    ),
                    false,
                    cx,
                ))
            })
            .when(
                !p.is_open() && !matches!(p.state, State::Scheduling { .. }),
                |d| {
                    d.child(self.button(
                        SharedString::from(format!("poll-forget-{}", p.id)),
                        t!("meetings-poll-forget"),
                        "trash",
                        act(MeetingsAction::ForgetPoll(id.clone())),
                        false,
                        cx,
                    ))
                },
            );
        // Each time, as it stands; pressed, it's the one sent.
        let can_pick = matches!(p.state, State::Open | State::Ready { .. } | State::NoTime);
        let best = match p.state {
            State::Ready { slot }
            | State::Scheduled { slot, .. }
            | State::Scheduling { slot, .. } => Some(slot),
            _ => None,
        };
        let mut times = div()
            .id(SharedString::from(format!("poll-tally-{}", p.id)))
            .flex()
            .flex_wrap()
            .gap_2();
        for (i, t) in p.tallies().into_iter().enumerate() {
            let label = format!("{} · ✓{} ?{} ✗{}", p.slot_text(i), t.yes, t.maybe, t.no);
            let hint = t!(
                "meetings-poll-tally",
                yes = t.yes,
                maybe = t.maybe,
                no = t.no
            );
            let pick = Self::ask(
                t!("meetings-poll-pick-title"),
                t!(
                    "meetings-poll-pick-body",
                    title = p.title.as_str(),
                    time = p.slot_text(i),
                    count = p.attendees.len()
                ),
                t!("meetings-poll-pick"),
                act(MeetingsAction::PickPollTime(p.id.clone(), i)),
            );
            let chip = self.choice_chip(
                format!("poll-{}-time-{i}", p.id),
                label,
                hint,
                None,
                best == Some(i),
                pick,
                cx,
            );
            times = times.child(if can_pick { chip } else { chip.opacity(0.7) });
        }
        div()
            .id(SharedString::from(format!("poll-{}", p.id)))
            .flex()
            .flex_col()
            .gap_2()
            .child(self.setting_row(&p.title, &caption, controls))
            .child(times)
            .when(can_pick, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(t!("meetings-poll-pick-hint")),
                )
            })
    }

    fn booking_rows(&self, cx: &Context<Self>) -> Rows {
        let m = &self.meetings;
        let c = self.colors();
        let act = |a: MeetingsAction| Action::Meetings(a);
        let has_proton = self
            .accounts
            .iter()
            .any(|a| a.provider == crate::manage::model::Provider::Proton);
        let mut add = div().flex().flex_wrap().gap_2();
        for kind in BookingKind::ALL {
            if kind == BookingKind::Proton && !has_proton {
                continue;
            }
            add = add.child(self.button(
                SharedString::from(format!("booking-add-{kind:?}")),
                kind.label(),
                "plus",
                act(MeetingsAction::AddService(kind)),
                false,
                cx,
            ));
        }
        let mut rows = Rows::new().row(self.setting(
            t!("meetings-booking-add"),
            t!("meetings-booking-add-caption"),
            add,
        ));
        if let Some(kind) = m.service_form {
            rows = rows.row(self.service_form(kind, cx));
        }
        for s in &m.services {
            let count = s.links.len();
            let controls = div()
                .flex()
                .flex_wrap()
                .gap_2()
                .when(s.kind != BookingKind::Kept, |d| {
                    d.child(self.button(
                        SharedString::from(format!("booking-refresh-{}", s.id)),
                        t!("calendar-read-now"),
                        "refresh",
                        act(MeetingsAction::RefreshService(s.id.clone())),
                        false,
                        cx,
                    ))
                })
                .child(self.button(
                    SharedString::from(format!("booking-new-{}", s.id)),
                    t!("meetings-booking-new"),
                    "plus",
                    act(MeetingsAction::NewLink(s.id.clone())),
                    false,
                    cx,
                ))
                .child(self.button(
                    SharedString::from(format!("booking-remove-{}", s.id)),
                    t!("meetings-booking-remove"),
                    "close",
                    Self::ask(
                        t!("meetings-booking-remove-title"),
                        t!("meetings-booking-remove-body", service = s.name()),
                        t!("meetings-booking-remove"),
                        act(MeetingsAction::RemoveService(s.id.clone())),
                    ),
                    false,
                    cx,
                ));
            rows = rows.row(self.setting_row(
                &s.name(),
                &t!("meetings-booking-count", count = count),
                controls,
            ));
            if m.link_form.as_deref() == Some(s.id.as_str()) {
                rows = rows.row(self.link_form(s, cx));
            }
            for l in &s.links {
                rows = rows.row(self.link_row(s, l, cx));
            }
        }
        if m.service_form.is_none() && m.link_form.is_none() {
            rows = rows.rows(self.meetings_error());
        }
        let _ = c;
        rows
    }

    fn service_form(&self, kind: BookingKind, cx: &Context<Self>) -> Stateful<Div> {
        let m = &self.meetings;
        let c = self.colors();
        let act = |a: MeetingsAction| Action::Meetings(a);
        let mut form = div()
            .id("booking-service-form")
            .debug_selector(|| "booking-service-form".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(match kind {
                        BookingKind::CalCom => t!("meetings-booking-calcom-about"),
                        BookingKind::Nextcloud => t!("meetings-booking-nextcloud-about"),
                        BookingKind::Proton => t!("meetings-booking-proton-about"),
                        BookingKind::Kept => t!("meetings-booking-kept-about"),
                    }),
            );
        match kind {
            BookingKind::CalCom => {
                form = form
                    .child(self.meetings_field(
                        "booking-secret",
                        t!("meetings-booking-api-key"),
                        &m.service_secret,
                        cx,
                    ))
                    .child(self.meetings_field(
                        "booking-server",
                        t!("meetings-booking-calcom-server"),
                        &m.service_server,
                        cx,
                    ));
            }
            BookingKind::Nextcloud => {
                form = form
                    .child(self.meetings_field(
                        "booking-server",
                        t!("calendar-server"),
                        &m.service_server,
                        cx,
                    ))
                    .child(self.meetings_field(
                        "booking-user",
                        t!("calendar-user-name"),
                        &m.service_user,
                        cx,
                    ))
                    .child(self.meetings_field(
                        "booking-secret",
                        t!("meetings-booking-app-password"),
                        &m.service_secret,
                        cx,
                    ));
            }
            BookingKind::Proton => {
                let options: Vec<(String, Action, bool)> = self
                    .accounts
                    .iter()
                    .filter(|a| a.provider == crate::manage::model::Provider::Proton)
                    .map(|a| {
                        (
                            a.email.clone(),
                            act(MeetingsAction::ServiceProton(a.id.clone())),
                            a.id == m.service_proton,
                        )
                    })
                    .collect();
                form = form.child(self.setting(
                    t!("meetings-booking-proton-account"),
                    "",
                    self.dropdown("booking-proton", options, cx),
                ));
            }
            BookingKind::Kept => {}
        }
        form.children(self.meetings_error()).child(
            div()
                .flex()
                .gap_2()
                .child(
                    self.button(
                        "booking-service-save",
                        t!("meetings-booking-connect"),
                        "plus",
                        act(MeetingsAction::SaveService),
                        true,
                        cx,
                    )
                    .when(m.busy, |d| d.opacity(0.6)),
                )
                .child(self.button(
                    "booking-service-cancel",
                    t!("calendar-cancel"),
                    "close",
                    act(MeetingsAction::CloseServiceForm),
                    false,
                    cx,
                )),
        )
    }

    fn link_form(&self, s: &BookingService, cx: &Context<Self>) -> Stateful<Div> {
        let m = &self.meetings;
        let act = |a: MeetingsAction| Action::Meetings(a);
        let lengths = self.segmented(
            "booking-minutes",
            MINUTES
                .iter()
                .map(|&n| {
                    (
                        t!("meetings-minutes", minutes = n),
                        act(MeetingsAction::LinkMinutes(n)),
                        m.link_minutes == n,
                    )
                })
                .collect(),
            cx,
        );
        div()
            .id("booking-link-form")
            .debug_selector(|| "booking-link-form".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(self.meetings_field(
                "booking-link-title",
                t!("meetings-booking-title"),
                &m.link_title,
                cx,
            ))
            .when(s.kind == BookingKind::Kept, |d| {
                d.child(self.meetings_field(
                    "booking-link-url",
                    t!("meetings-booking-address"),
                    &m.link_url,
                    cx,
                ))
            })
            .when(s.kind != BookingKind::Kept, |d| {
                d.child(self.meetings_field(
                    "booking-link-notes",
                    t!("meetings-booking-notes"),
                    &m.link_description,
                    cx,
                ))
                .child(self.meetings_field(
                    "booking-link-place",
                    t!("meetings-booking-place"),
                    &m.link_location,
                    cx,
                ))
            })
            .child(self.setting(t!("meetings-poll-length"), "", lengths))
            .when(s.kind == BookingKind::Proton, |d| {
                d.child(self.proton_link_options(cx))
            })
            .children(self.meetings_error())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        self.button(
                            "booking-link-save",
                            if m.link_editing.is_some() {
                                t!("meetings-booking-save")
                            } else {
                                t!("meetings-booking-make")
                            },
                            "plus",
                            act(MeetingsAction::SaveLink),
                            true,
                            cx,
                        )
                        .when(m.busy, |d| d.opacity(0.6)),
                    )
                    .child(self.button(
                        "booking-link-cancel",
                        t!("calendar-cancel"),
                        "close",
                        act(MeetingsAction::CloseLinkForm),
                        false,
                        cx,
                    )),
            )
    }

    /// A Proton page's notice, busy calendars and Proton Meet link.
    fn proton_link_options(&self, cx: &Context<Self>) -> Div {
        let m = &self.meetings;
        let c = self.colors();
        let act = |a: MeetingsAction| Action::Meetings(a);
        let notice_label = |n: i64| match n {
            0 => t!("meetings-booking-notice-none"),
            1 => t!("meetings-booking-notice-two-hours"),
            3 => t!("meetings-booking-notice-next-day"),
            _ => t!("meetings-booking-notice-two-days"),
        };
        let notices = self.segmented(
            "booking-notice",
            NOTICES
                .iter()
                .map(|&n| {
                    (
                        notice_label(n).to_owned(),
                        act(MeetingsAction::LinkNotice(n)),
                        m.link_notice == n,
                    )
                })
                .collect(),
            cx,
        );
        let mut calendars = div()
            .id("booking-calendars")
            .debug_selector(|| "booking-calendars".into())
            .flex()
            .flex_wrap()
            .gap_2();
        match &m.link_calendars {
            None => {
                calendars = calendars.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("meetings-booking-reading-calendars")),
                )
            }
            Some(list) => {
                for (i, cal) in list.iter().enumerate() {
                    calendars = calendars.child(self.choice_chip(
                        format!("booking-calendar-{i}"),
                        cal.name.clone(),
                        String::new(),
                        None,
                        m.link_conflicts.contains(&cal.id),
                        act(MeetingsAction::LinkConflict(cal.id.clone())),
                        cx,
                    ));
                }
            }
        }
        // Where a new page's bookings go; a page made stays where it is.
        let book_in: Vec<(String, Action, bool)> = m
            .link_calendars
            .iter()
            .flatten()
            .filter(|c| c.takes_bookings)
            .enumerate()
            .map(|(i, c)| {
                let on = if m.link_book_in.is_empty() {
                    i == 0
                } else {
                    m.link_book_in == c.id
                };
                (
                    c.name.clone(),
                    act(MeetingsAction::LinkCalendar(c.id.clone())),
                    on,
                )
            })
            .collect();
        let choose_calendar = m.link_editing.is_none() && book_in.len() > 1;
        div()
            .flex()
            .flex_col()
            .gap_3()
            .when(choose_calendar, |d| {
                d.child(self.setting(
                    t!("meetings-booking-calendar"),
                    t!("meetings-booking-calendar-caption"),
                    self.dropdown("booking-book-in", book_in, cx),
                ))
            })
            .child(self.setting(
                t!("meetings-booking-notice"),
                t!("meetings-booking-notice-caption"),
                notices,
            ))
            .child(self.setting(
                t!("meetings-booking-busy-from"),
                t!("meetings-booking-busy-from-caption"),
                calendars,
            ))
            .child(self.switch_setting(
                t!("meetings-booking-meet"),
                t!("meetings-booking-meet-caption"),
                "booking-meet".into(),
                m.link_meet,
                act(MeetingsAction::LinkMeet(!m.link_meet)),
                cx,
            ))
    }

    fn link_row(&self, s: &BookingService, l: &BookingLink, cx: &Context<Self>) -> Div {
        let act = |a: MeetingsAction| Action::Meetings(a);
        let key = format!("{}-{}", s.id, l.id);
        let mut caption = Vec::new();
        if l.minutes > 0 {
            caption.push(t!("meetings-minutes", minutes = l.minutes));
        }
        if l.hidden {
            caption.push(t!("meetings-booking-hidden").to_owned());
        }
        if l.meet {
            caption.push(t!("meetings-booking-with-meet").to_owned());
        }
        caption.push(if l.url.is_empty() {
            t!("meetings-booking-no-link").to_owned()
        } else {
            l.url.clone()
        });
        let controls = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .when(!l.url.is_empty(), |d| {
                d.child(self.button(
                    SharedString::from(format!("booking-copy-{key}")),
                    t!("meetings-booking-copy"),
                    "copy",
                    Action::CopyText(l.url.clone()),
                    false,
                    cx,
                ))
                .child(self.button(
                    SharedString::from(format!("booking-open-{key}")),
                    t!("meetings-booking-open"),
                    "external-link",
                    Action::OpenUrl(l.url.clone()),
                    false,
                    cx,
                ))
            })
            .when(s.kind.edits_pages() && !l.url.is_empty(), |d| {
                d.child(self.button(
                    SharedString::from(format!("booking-edit-{key}")),
                    t!("meetings-booking-edit"),
                    "pencil",
                    act(MeetingsAction::EditLink(s.id.clone(), l.id.clone())),
                    false,
                    cx,
                ))
            })
            .when(s.kind.hides_pages(), |d| {
                d.child(self.button(
                    SharedString::from(format!("booking-hide-{key}")),
                    if l.hidden {
                        t!("meetings-booking-show")
                    } else {
                        t!("meetings-booking-hide")
                    },
                    if l.hidden { "eye" } else { "eye-off" },
                    act(MeetingsAction::HideLink(
                        s.id.clone(),
                        l.id.clone(),
                        !l.hidden,
                    )),
                    false,
                    cx,
                ))
            })
            .child(self.button(
                SharedString::from(format!("booking-delete-{key}")),
                t!("calendar-delete"),
                "trash",
                Self::ask(
                    t!("meetings-booking-delete-title"),
                    t!("meetings-booking-delete-body", title = l.title.as_str()),
                    t!("calendar-delete"),
                    act(MeetingsAction::DeleteLink(s.id.clone(), l.id.clone())),
                ),
                false,
                cx,
            ));
        div()
            .pl_4()
            .child(self.setting_row(&l.title, &caption.join(" · "), controls))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    #[gpui::test]
    fn polls_and_booking_links_show_in_calendar_settings(cx: &mut gpui::TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Calendar), cx);
        frame(cx);
        let m = |a: MeetingsAction| Action::Meetings(a);
        act(&view, m(MeetingsAction::NewPoll), cx);
        frame(cx);
        assert!(cx.debug_bounds("poll-form").is_some());
        assert!(cx.debug_bounds("poll-times").is_some());
        // Too few times chosen: nothing is sent, and the form says why.
        act(&view, m(MeetingsAction::SendPoll), cx);
        frame(cx);
        assert!(cx.debug_bounds("meetings-error").is_some());
        assert!(view.read_with(cx, |this, _| this.meetings.polls.is_empty()));
        act(&view, m(MeetingsAction::ClosePollForm), cx);

        act(&view, m(MeetingsAction::AddService(BookingKind::Kept)), cx);
        frame(cx);
        assert!(cx.debug_bounds("booking-service-form").is_some());
        act(&view, m(MeetingsAction::SaveService), cx);
        frame(cx);
        let services = view.read_with(cx, |this, _| this.meetings.services.clone());
        assert_eq!(services.len(), 1);
        assert!(cx.debug_bounds("booking-service-form").is_none());
        act(
            &view,
            m(MeetingsAction::NewLink(services[0].id.clone())),
            cx,
        );
        frame(cx);
        view.update_in(cx, |this, w, cx| {
            this.meetings
                .link_title
                .update(w, cx, |s, w, cx| s.set_value("Office hours", w, cx));
            this.meetings.link_url.update(w, cx, |s, w, cx| {
                s.set_value("https://book.example.org/rae", w, cx)
            });
        });
        act(&view, m(MeetingsAction::SaveLink), cx);
        frame(cx);
        let links = view.read_with(cx, |this, _| this.meetings.services[0].links.clone());
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "https://book.example.org/rae");
        assert!(cx.debug_bounds("booking-link-form").is_none());
        // Kept for the composer to offer.
        let shared = view.read_with(cx, |this, _| {
            crate::manage::backend::booking_links::shareable(&this.backend.booking_services())
        });
        assert_eq!(shared.len(), 1);
    }
}
