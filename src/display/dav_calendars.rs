//! Settings → Calendar and Contacts for CalDAV and CardDAV servers that
//! share by invitation or delegate (`manage::dav_invitations`,
//! `manage::calendar_delegation`): invitations to other people's calendars
//! and address books, accepted or declined; the account's delegates, who
//! may read or change its calendars; the people who made the account
//! theirs, whose calendars are shown when chosen; and whether changes
//! arrive by WebDAV Push. Invitations a JMAP server offers are listed with
//! them (`share_invitations`).
use super::*;
use crate::manage::backend::calendar::dav_invitations::Waiting;
use crate::manage::backend::pim_sources::Pim;
use crate::sync::caldav::proxy::Delegate;
use crate::sync::dav::FoundPrincipal;

#[path = "share_invitations.rs"]
mod share_invitations;

/// What's open of delegation.
pub(super) struct DavCalendarsUi {
    pub search: LazyInput,
    /// The calendar source whose delegates panel is open (`""` the
    /// first), if one is.
    pub open: Option<String>,
    /// The account's delegates, and those it's a delegate of; `None` while
    /// read (or not read yet).
    pub delegates: Option<Vec<Delegate>>,
    pub delegators: Option<Vec<Delegate>>,
    /// People found by the last search.
    pub found: Vec<FoundPrincipal>,
    /// New delegates may change the calendars (else only read them).
    pub writes: bool,
    pub busy: bool,
    pub error: Option<String>,
    /// The comment to answer a JMAP invitation with, and whose field is
    /// open: its account and id.
    pub comment: LazyInput,
    pub commenting: Option<(String, String)>,
}

impl Default for DavCalendarsUi {
    fn default() -> Self {
        Self {
            search: LazyInput::new(|| t!("dav-calendars-find-placeholder").to_string(), false),
            open: None,
            delegates: None,
            delegators: None,
            found: Vec::new(),
            writes: false,
            busy: false,
            error: None,
            comment: LazyInput::new(
                || t!("share-invitations-comment-placeholder").to_string(),
                false,
            ),
            commenting: None,
        }
    }
}

impl DavCalendarsUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 2] {
        [&self.search, &self.comment]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum DavCalendarAction {
    /// Accepts (`true`) or declines an invitation: its kind, source and id.
    Answer(Pim, String, String, bool),
    /// The same for a JMAP account's invitation: its kind, account and id.
    AnswerJmap(Pim, String, String, bool),
    /// Opens or closes the comment field of a JMAP account's invitation.
    CommentJmap(String, String),
    /// Removes an answer to a JMAP account's own invitation: its kind,
    /// account and id.
    DismissAnswer(Pim, String, String),
    /// Reads the invitations from the servers now.
    CheckInvitations,
    /// Opens (or closes) a calendar source's delegates panel (its id),
    /// reading who's in it.
    Delegates(String),
    FindDelegates,
    /// Whether new delegates may change the calendars.
    NewWrites(bool),
    /// Makes someone a delegate who may change (`Some(true)`) or read
    /// (`Some(false)`) the calendars, or no delegate (`None`).
    SetDelegate(String, Option<bool>),
    /// Shows (`true`) the calendars of someone the account is a delegate
    /// of, or stops.
    ShowDelegator(String, bool),
}

impl MailApp {
    pub(super) fn dav_calendar_action(
        &mut self,
        action: DavCalendarAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DavCalendarAction::Answer(kind, source, id, accept) => {
                let job = move |b: Arc<Backend>| -> anyhow::Result<String> {
                    b.answer_dav_invitation(kind, &source, &id, accept)?;
                    Ok(if accept {
                        t!("tuta-calendars-accepted")
                    } else {
                        t!("tuta-calendars-declined")
                    }
                    .to_owned())
                };
                match kind {
                    Pim::Calendar => self.calendar_run(cx, job),
                    Pim::Contacts => {
                        // Read again: an accepted book is listed.
                        self.address_books = None;
                        self.contacts_run(cx, job);
                    }
                }
            }
            DavCalendarAction::AnswerJmap(kind, account, id, accept) => {
                self.answer_jmap_invitation(kind, account, id, accept, cx);
            }
            DavCalendarAction::CommentJmap(account, id) => {
                self.toggle_share_comment(account, id, w, cx);
            }
            DavCalendarAction::DismissAnswer(kind, account, id) => {
                self.dismiss_share_answer(kind, account, id, cx);
            }
            DavCalendarAction::CheckInvitations => self.calendar_run(cx, |b| {
                let new = b.read_share_invitations(true);
                Ok(t!("dav-calendars-invitations-read", n = new))
            }),
            DavCalendarAction::Delegates(source) => {
                let ui = &mut self.dav_calendars;
                ui.open = if ui.open.as_ref() == Some(&source) {
                    None
                } else {
                    Some(source)
                };
                if ui.open.is_some() {
                    ui.delegates = None;
                    ui.delegators = None;
                    ui.found.clear();
                    self.delegation_job(cx, None);
                }
            }
            DavCalendarAction::FindDelegates => {
                let ui = &mut self.dav_calendars;
                if ui.busy {
                    return;
                }
                let Some(source) = ui.open.clone() else {
                    return;
                };
                let text = ui.search.text(cx).trim().to_owned();
                ui.busy = true;
                ui.error = None;
                self.task(
                    cx,
                    move |b| b.in_calendar_source(&source, || b.find_delegate_people(&text)),
                    |this, result, cx| {
                        let ui = &mut this.dav_calendars;
                        ui.busy = false;
                        match result {
                            Ok(found) => {
                                if found.is_empty() {
                                    ui.error = Some(t!("sharing-no-one-found").into());
                                }
                                ui.found = found;
                            }
                            Err(e) => ui.error = Some(format!("{e:#}")),
                        }
                        cx.notify();
                    },
                );
            }
            DavCalendarAction::NewWrites(writes) => self.dav_calendars.writes = writes,
            DavCalendarAction::SetDelegate(principal, writes) => {
                self.delegation_job(cx, Some(Change::Delegate(principal, writes)));
            }
            DavCalendarAction::ShowDelegator(principal, on) => {
                self.delegation_job(cx, Some(Change::Show(principal, on)));
            }
        }
        cx.notify();
    }

    /// Reads the delegates and those the account is a delegate of, after
    /// `change` if asked.
    fn delegation_job(&mut self, cx: &mut Context<Self>, change: Option<Change>) {
        let ui = &mut self.dav_calendars;
        if ui.busy {
            return;
        }
        let Some(source) = ui.open.clone() else {
            return;
        };
        ui.busy = true;
        ui.error = None;
        self.task(
            cx,
            move |b| b.in_calendar_source(&source, || Self::delegation_work(&b, change)),
            |this, result, cx| {
                let ui = &mut this.dav_calendars;
                ui.busy = false;
                match result {
                    Ok((changed, delegates, delegators)) => {
                        let mut errors = Vec::new();
                        if let Err(e) = changed {
                            errors.push(format!("{e:#}"));
                        }
                        match delegates {
                            Ok(list) => ui.delegates = Some(list),
                            Err(e) => errors.push(format!("{e:#}")),
                        }
                        match delegators {
                            Ok(list) => ui.delegators = Some(list),
                            Err(e) => errors.push(format!("{e:#}")),
                        }
                        ui.error = (!errors.is_empty()).then(|| errors.join("\n"));
                    }
                    Err(e) => ui.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }

    /// A delegation job's work within its source: `change` made, then who
    /// the delegates are and whose the account is, read again.
    #[allow(clippy::type_complexity)]
    fn delegation_work(
        b: &Backend,
        change: Option<Change>,
    ) -> anyhow::Result<(
        anyhow::Result<()>,
        anyhow::Result<Vec<Delegate>>,
        anyhow::Result<Vec<Delegate>>,
    )> {
        let changed = match change {
            Some(Change::Delegate(principal, writes)) => {
                b.set_calendar_delegate(&principal, writes)
            }
            Some(Change::Show(principal, on)) => b.show_delegator(&principal, on).map(|_| ()),
            None => Ok(()),
        };
        Ok((changed, b.calendar_delegates(), b.calendar_delegators()))
    }

    /// Reads invitations from CalDAV, CardDAV and JMAP servers where it's
    /// time.
    /// Called with the mail checks' timer.
    pub(super) fn dav_invitations_tick(&mut self, cx: &mut Context<Self>) {
        let now = web_time::Instant::now();
        if self
            .dav_invitations_asked
            .is_some_and(|t| now.duration_since(t) < Duration::from_secs(60))
        {
            return;
        }
        self.dav_invitations_asked = Some(now);
        self.task(
            cx,
            |b| Ok(b.read_share_invitations(false)),
            |_, new: anyhow::Result<usize>, cx| {
                if new.is_ok_and(|n| n > 0) {
                    cx.notify();
                }
            },
        );
    }

    /// One invitation's row: what, from whom, with Accept and Decline.
    fn dav_invitation_row(
        &self,
        i: usize,
        w: &Waiting,
        kind: Pim,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let inv = &w.invitation;
        let act = |accept: bool| {
            Action::DavCalendar(DavCalendarAction::Answer(
                kind,
                w.source.clone(),
                inv.id.clone(),
                accept,
            ))
        };
        let name = if inv.name.is_empty() {
            t!("dav-calendars-unnamed").to_owned()
        } else {
            inv.name.clone()
        };
        div()
            .id(SharedString::from(format!("dav-invitation-{i}")))
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!(
                        "tuta-calendars-invitation",
                        name = name,
                        from = inv.from.clone()
                    )),
            )
            .when(!inv.address.is_empty() && inv.address != inv.from, |d| {
                d.child(muted(inv.address.clone()))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(muted(t!(
                        "tuta-calendars-invitation-access",
                        access = super::sharing::access_label(inv.access)
                    )))
                    .child(self.button(
                        format!("dav-accept-{i}"),
                        t!("tuta-calendars-accept"),
                        "check",
                        act(true),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("dav-decline-{i}"),
                        t!("tuta-calendars-decline"),
                        "",
                        act(false),
                        false,
                        cx,
                    )),
            )
    }

    /// Settings → Contacts' invitations to others' address books on
    /// CardDAV and JMAP servers, and answers to one's own, where there are
    /// any.
    pub(super) fn dav_book_invitations_view(&self, cx: &Context<Self>) -> Option<Div> {
        let waiting = self.backend.dav_book_invitations();
        let jmap = self.backend.jmap_shares(Pim::Contacts);
        let answers = self.share_answers_list(&jmap, Pim::Contacts, cx);
        if waiting.is_empty() && jmap.invitations.is_empty() {
            return answers.map(|list| self.titled_share_answers(list));
        }
        let c = self.colors();
        let mut out = div().flex().flex_col().gap_2().child(
            div()
                .text_size(c.ts(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(t!("dav-calendars-book-invitations")),
        );
        for (i, w) in waiting.iter().enumerate() {
            out = out.child(self.dav_invitation_row(i, w, Pim::Contacts, cx));
        }
        out = out.children(self.jmap_invitation_rows(&jmap, Pim::Contacts, cx));
        Some(out.children(answers.map(|list| self.titled_share_answers(list))))
    }

    /// The rows of Settings → Calendar for a CalDAV server: invitations to
    /// others' calendars (a JMAP server's too), delegates, and whether
    /// changes are pushed.
    pub(super) fn dav_calendar_rows(
        &self,
        mut rows: Rows,
        server: &crate::sync::caldav::Server,
        cx: &Context<Self>,
    ) -> Rows {
        let jmap = self.backend.jmap_shares(Pim::Calendar);
        if !server.dav() && !jmap.offered {
            return rows;
        }
        let c = self.colors();
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let act = Action::DavCalendar;
        // Invitations.
        let waiting = self.backend.dav_calendar_invitations();
        let mut list = div().flex().flex_col().gap_3();
        if waiting.is_empty() && jmap.invitations.is_empty() {
            list = list.child(muted(t!("tuta-calendars-no-invitations").to_owned()));
        }
        for (i, w) in waiting.iter().enumerate() {
            list = list.child(self.dav_invitation_row(i, w, Pim::Calendar, cx));
        }
        list = list.children(self.jmap_invitation_rows(&jmap, Pim::Calendar, cx));
        list = list.child(div().flex().child(self.button(
            "dav-check-invitations",
            t!("dav-calendars-check-now"),
            "refresh",
            act(DavCalendarAction::CheckInvitations),
            false,
            cx,
        )));
        rows = rows.row(self.setting(
            t!("tuta-calendars-invitations"),
            t!("dav-calendars-invitations-caption"),
            list,
        ));
        if let Some(answers) = self.share_answers_list(&jmap, Pim::Calendar, cx) {
            rows = rows.row(self.setting(t!("share-invitations-answers"), "", answers));
        }
        if !server.dav() {
            return rows;
        }
        self.dav_source_rows(rows, "", cx)
    }

    /// A CalDAV source's own rows (`id`, `""` the first): whether its
    /// changes are pushed, and its delegates.
    pub(super) fn dav_source_rows(&self, mut rows: Rows, id: &str, cx: &Context<Self>) -> Rows {
        let act = Action::DavCalendar;
        let suffix = if id.is_empty() {
            String::new()
        } else {
            format!("-{id}")
        };
        if crate::manage::backend::jmap_push::distributor().is_some() {
            let live = self.backend.dav_push_live(Pim::Calendar, id);
            rows = rows.row(self.setting(
                t!("dav-calendars-push"),
                if live {
                    t!("dav-calendars-push-on")
                } else {
                    t!("dav-calendars-push-off")
                },
                div(),
            ));
        }
        let ui = &self.dav_calendars;
        let open = ui.open.as_deref() == Some(id);
        let mut block = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().flex().child(self.button(
                format!("dav-delegates{suffix}"),
                if open {
                    t!("sharing-done")
                } else {
                    t!("dav-calendars-manage-delegates")
                },
                "",
                act(DavCalendarAction::Delegates(id.to_owned())),
                false,
                cx,
            )));
        if open {
            block = block.child(self.delegates_panel(id, cx));
        }
        rows.row(self.setting(
            t!("dav-calendars-delegates"),
            t!("dav-calendars-delegates-caption"),
            block,
        ))
    }

    /// Who the account's delegates are and whose it is, with their access,
    /// and finding new ones.
    fn delegates_panel(&self, source: &str, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let ui = &self.dav_calendars;
        let act = Action::DavCalendar;
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let who = |name: String, second: String| {
            div()
                .flex_1()
                .min_w(px(160.))
                .flex()
                .flex_col()
                .child(div().text_size(c.ts(13.)).truncate().child(name))
                .when(!second.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(second),
                    )
                })
        };
        let access = |writes: bool| {
            if writes {
                super::sharing::access_label(crate::sync::dav::Access::ReadWrite)
            } else {
                super::sharing::access_label(crate::sync::dav::Access::Read)
            }
        };
        let mut panel = div()
            .id("dav-delegates-panel")
            .role(Role::Group)
            .aria_label(t!("dav-calendars-delegates"))
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.bg));
        match &ui.delegates {
            None if ui.busy => panel = panel.child(muted(t!("sharing-reading").to_owned())),
            None => {}
            Some(list) if list.is_empty() => {
                panel = panel.child(muted(t!("dav-calendars-no-delegates").to_owned()))
            }
            Some(list) => {
                for (i, d) in list.iter().enumerate() {
                    panel = panel.child(
                        div()
                            .id(SharedString::from(format!("dav-delegate-{i}")))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(who(d.label(), d.addresses.join(", ")))
                            .child(
                                self.segmented(
                                    &format!("dav-delegate-access-{i}"),
                                    [false, true]
                                        .into_iter()
                                        .map(|w| {
                                            (
                                                access(w).to_owned(),
                                                act(DavCalendarAction::SetDelegate(
                                                    d.principal.clone(),
                                                    Some(w),
                                                )),
                                                d.writes == w,
                                            )
                                        })
                                        .collect(),
                                    cx,
                                )
                                .w_auto(),
                            )
                            .child(
                                self.button(
                                    SharedString::from(format!("dav-delegate-remove-{i}")),
                                    t!("sharing-remove"),
                                    "close",
                                    act(DavCalendarAction::SetDelegate(d.principal.clone(), None)),
                                    false,
                                    cx,
                                )
                                .text_color(rgb(c.danger)),
                            ),
                    );
                }
            }
        }
        panel = panel
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("dav-delegate-search")
                            .w(px(220.))
                            .max_w_full()
                            .child(field(Input::new(ui.search.shown(cx)), c, ui.busy)),
                    )
                    .child(self.button(
                        "dav-delegate-find",
                        t!("sharing-find"),
                        "search",
                        act(DavCalendarAction::FindDelegates),
                        false,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(muted(t!("dav-calendars-new-delegates-may").to_owned()))
                    .child(
                        self.segmented(
                            "dav-delegate-new-access",
                            [false, true]
                                .into_iter()
                                .map(|w| {
                                    (
                                        access(w).to_owned(),
                                        act(DavCalendarAction::NewWrites(w)),
                                        ui.writes == w,
                                    )
                                })
                                .collect(),
                            cx,
                        )
                        .w_auto(),
                    ),
            );
        for (i, person) in ui.found.iter().enumerate() {
            let already = ui
                .delegates
                .iter()
                .flatten()
                .any(|d| d.principal == person.href);
            let name = if person.name.is_empty() {
                person
                    .addresses
                    .first()
                    .cloned()
                    .unwrap_or_else(|| person.href.clone())
            } else {
                person.name.clone()
            };
            panel = panel.child(
                div()
                    .id(SharedString::from(format!("dav-delegate-found-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(who(name, person.addresses.join(", ")))
                    .child(if already {
                        muted(t!("dav-calendars-already-delegate").to_owned()).into_any_element()
                    } else {
                        self.button(
                            SharedString::from(format!("dav-delegate-add-{i}")),
                            t!("dav-calendars-add-delegate"),
                            "plus",
                            act(DavCalendarAction::SetDelegate(
                                person.href.clone(),
                                Some(ui.writes),
                            )),
                            true,
                            cx,
                        )
                        .into_any_element()
                    }),
            );
        }
        // Those who made the account their delegate.
        panel = panel.child(
            div()
                .text_size(c.ts(13.))
                .font_weight(FontWeight::MEDIUM)
                .child(t!("dav-calendars-delegate-for")),
        );
        let shown = self
            .backend
            .in_calendar_source(source, || self.backend.shown_delegators());
        match &ui.delegators {
            None if ui.busy => panel = panel.child(muted(t!("sharing-reading").to_owned())),
            None => {}
            Some(list) if list.is_empty() => {
                panel = panel.child(muted(t!("dav-calendars-no-delegators").to_owned()))
            }
            Some(list) => {
                for (i, d) in list.iter().enumerate() {
                    let on = shown.contains(&d.principal);
                    panel = panel.child(self.switch_setting(
                        &d.label(),
                        access(d.writes),
                        format!("dav-delegator-{i}"),
                        on,
                        act(DavCalendarAction::ShowDelegator(d.principal.clone(), !on)),
                        cx,
                    ));
                }
            }
        }
        if let Some(e) = &ui.error {
            panel = panel.child(
                div()
                    .id("dav-delegates-error")
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e.clone()),
            );
        }
        panel.when(ui.busy, |d| d.opacity(0.7))
    }
}

/// What a delegation job changes first.
enum Change {
    Delegate(String, Option<bool>),
    Show(String, bool),
}
