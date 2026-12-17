//! Settings → Calendar for a Tuta account's calendars: calendars subscribed
//! to by address (made in Tuta, their events copied from there, each read
//! again on demand), each calendar's reminders for new events (Tuta's
//! default reminders), a name of one's own for calendars shared with
//! the account, and invitations to other people's calendars, accepted or
//! declined. A CalDAV server's calendars that keep default reminders
//! (`Calendar::keeps_default_alarms`) offer the same reminder choices.
use super::*;

/// The reminders offered as defaults, in seconds before the start.
const PRESETS: [i64; 5] = [0, 600, 3600, 86_400, 7 * 86_400];
/// Those offered for all-day events, in seconds before the day starts: at
/// 9:00 on the day, the day before, and a week before.
const ALL_DAY_PRESETS: [i64; 3] = [-9 * 3600, 15 * 3600, 7 * 86_400 - 9 * 3600];

fn all_day_label(seconds: i64) -> &'static str {
    match seconds {
        -32_400 => t!("calendar-all-day-on-the-day"),
        54_000 => t!("calendar-all-day-the-day-before"),
        _ => t!("calendar-all-day-a-week-before"),
    }
}

pub(super) struct TutaCalendarsUi {
    pub url: LazyInput,
    pub name: LazyInput,
}

impl Default for TutaCalendarsUi {
    fn default() -> Self {
        Self {
            url: LazyInput::new(|| "https://example.org/calendar.ics".to_string(), false),
            name: LazyInput::new(|| t!("tuta-calendars-name").to_string(), false),
        }
    }
}

impl TutaCalendarsUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 2] {
        [&self.url, &self.name]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum TutaCalendarAction {
    Subscribe,
    /// Reads a subscribed calendar's address again (its href).
    Refresh(String),
    /// Turns a default reminder (seconds before) on or off for a calendar.
    Alarm(String, i64),
    /// The same for its all-day events (seconds before the day starts).
    AllDayAlarm(String, i64),
    /// The same for its tasks: due on a day (`true`) or at a time, in
    /// seconds before they're due.
    TaskAlarm(String, bool, i64),
    /// Accepts (`true`) or declines an invitation to a calendar (its id).
    Answer(String, bool),
}

fn preset_label(seconds: i64) -> &'static str {
    match seconds {
        0 => t!("tuta-calendars-at-start"),
        600 => t!("calendar-10-minutes-before"),
        3600 => t!("calendar-an-hour-before"),
        86_400 => t!("calendar-a-day-before"),
        _ => t!("tuta-calendars-a-week-before"),
    }
}

/// `alarms` with `seconds` turned on (added, kept in order) or off.
fn toggled(alarms: &[i64], seconds: i64) -> Vec<i64> {
    let mut out: Vec<i64> = alarms.iter().copied().filter(|a| *a != seconds).collect();
    if out.len() == alarms.len() {
        out.push(seconds);
        out.sort_unstable();
    }
    out
}

impl MailApp {
    pub(super) fn tuta_calendar_action(
        &mut self,
        action: TutaCalendarAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            TutaCalendarAction::Subscribe => {
                let url = Self::value(&self.tuta_calendars.url, cx).trim().to_owned();
                if url.is_empty() {
                    self.calendar_error = Some(t!("tuta-calendars-type-an-address").into());
                    cx.notify();
                    return;
                }
                let name = Self::value(&self.tuta_calendars.name, cx).trim().to_owned();
                Self::set(&self.tuta_calendars.url, "", w, cx);
                Self::set(&self.tuta_calendars.name, "", w, cx);
                self.calendar_run(cx, move |b| {
                    b.subscribe_tuta_calendar(&url, &name)?;
                    Ok(t!("tuta-calendars-subscribed").to_owned())
                });
            }
            TutaCalendarAction::Refresh(href) => self.calendar_run(cx, move |b| {
                b.refresh_tuta_subscription(&href)?;
                Ok(t!("tuta-calendars-refreshed").to_owned())
            }),
            TutaCalendarAction::Alarm(href, seconds) => {
                let now = crate::manage::backend::calendar::tuta_calendars::default_alarms_of(
                    &self.backend.calendars(),
                    &href,
                );
                let alarms = toggled(&now, seconds);
                self.calendar_run(cx, move |b| {
                    b.set_calendar_default_alarms(&href, &alarms)?;
                    Ok(t!("tuta-calendars-reminders-saved").to_owned())
                });
            }
            TutaCalendarAction::AllDayAlarm(href, seconds) => {
                let now = self
                    .backend
                    .calendars()
                    .into_iter()
                    .find(|c| c.href == href)
                    .map(|c| c.default_all_day_alarms)
                    .unwrap_or_default();
                let alarms = toggled(&now, seconds);
                self.calendar_run(cx, move |b| {
                    b.set_calendar_default_all_day_alarms(&href, &alarms)?;
                    Ok(t!("tuta-calendars-reminders-saved").to_owned())
                });
            }
            TutaCalendarAction::TaskAlarm(href, all_day, seconds) => {
                let now = self
                    .backend
                    .calendars()
                    .into_iter()
                    .find(|c| c.href == href)
                    .map(|c| {
                        if all_day {
                            c.default_task_all_day_alarms
                        } else {
                            c.default_task_alarms
                        }
                    })
                    .unwrap_or_default();
                let alarms = toggled(&now, seconds);
                self.calendar_run(cx, move |b| {
                    b.set_calendar_default_task_alarms(&href, all_day, &alarms)?;
                    Ok(t!("tuta-calendars-reminders-saved").to_owned())
                });
            }
            TutaCalendarAction::Answer(id, accept) => self.calendar_run(cx, move |b| {
                b.answer_tuta_calendar_invitation(&id, accept)?;
                Ok(if accept {
                    t!("tuta-calendars-accepted")
                } else {
                    t!("tuta-calendars-declined")
                }
                .to_owned())
            }),
        }
    }

    /// The Tuta rows of Settings → Calendar, where its calendars are Tuta's.
    pub(super) fn tuta_calendar_rows(
        &self,
        rows: Rows,
        server: &crate::sync::caldav::Server,
        cx: &Context<Self>,
    ) -> Rows {
        if server.tuta_account.is_empty() {
            return rows;
        }
        let c = self.colors();
        let busy = self.calendar_busy;
        let act = |a: TutaCalendarAction| Action::TutaCalendar(a);
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = rows.row(
            self.setting(
                t!("tuta-calendars-subscribe"),
                t!("tuta-calendars-subscribe-caption"),
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().id("tuta-subscribe-url").w(px(260.)).child(field(
                        Input::new(self.tuta_calendars.url.shown(cx)),
                        c,
                        busy,
                    )))
                    .child(div().w(px(160.)).child(field(
                        Input::new(self.tuta_calendars.name.shown(cx)),
                        c,
                        busy,
                    )))
                    .child(self.button(
                        "tuta-subscribe",
                        t!("tuta-calendars-subscribe-button"),
                        "plus",
                        act(TutaCalendarAction::Subscribe),
                        false,
                        cx,
                    )),
            ),
        );
        let invitations = self.backend.tuta_calendar_invitations();
        let mut waiting = div().flex().flex_col().gap_3();
        if invitations.is_empty() {
            waiting = waiting.child(muted(t!("tuta-calendars-no-invitations").to_owned()));
        }
        for (i, inv) in invitations.into_iter().enumerate() {
            waiting = waiting.child(
                div()
                    .id(SharedString::from(format!("tuta-invitation-{i}")))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!(
                                "tuta-calendars-invitation",
                                name = inv.name.clone(),
                                from = inv.from.clone()
                            )),
                    )
                    .when(inv.address != inv.from, |d| {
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
                                format!("tuta-accept-{i}"),
                                t!("tuta-calendars-accept"),
                                "check",
                                act(TutaCalendarAction::Answer(inv.id.clone(), true)),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                format!("tuta-decline-{i}"),
                                t!("tuta-calendars-decline"),
                                "",
                                act(TutaCalendarAction::Answer(inv.id.clone(), false)),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        rows = rows.row(self.setting(
            t!("tuta-calendars-invitations"),
            t!("tuta-calendars-invitations-caption"),
            waiting,
        ));
        let mut list = div().flex().flex_col().gap_3();
        for (i, cal) in self
            .backend
            .calendars()
            .into_iter()
            .filter(|c| c.href.starts_with("tuta:"))
            .enumerate()
        {
            let mut block = div()
                .id(SharedString::from(format!("tuta-calendar-{i}")))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(cal.name.clone()),
                );
            if !cal.subscribed_from.is_empty() {
                let state = match self.backend.tuta_subscription(&cal.href) {
                    Some(s) if !s.error.is_empty() => t!(
                        "tuta-calendars-copy-failed",
                        when = date_full(s.read),
                        error = s.error.clone()
                    ),
                    Some(s) => t!("tuta-calendars-copied", when = date_full(s.read)),
                    None => t!("tuta-calendars-not-copied-yet").to_owned(),
                };
                block = block
                    .child(muted(t!(
                        "tuta-calendars-from",
                        url = cal.subscribed_from.clone()
                    )))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(muted(state))
                            .child(self.button(
                                format!("tuta-refresh-{i}"),
                                t!("tuta-calendars-refresh"),
                                "refresh",
                                act(TutaCalendarAction::Refresh(cal.href.clone())),
                                false,
                                cx,
                            )),
                    );
            } else if cal.joined {
                // Shared with the account: a name of one's own, from the
                // name field above (as Rename does).
                block = block.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(muted(t!("tuta-calendars-shared-name").to_owned()))
                        .child(self.button(
                            format!("tuta-name-{i}"),
                            t!("calendar-rename"),
                            "",
                            Action::RenameCalendar(cal.href.clone()),
                            false,
                            cx,
                        )),
                );
            }
            let mut presets = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(muted(t!("tuta-calendars-reminders").to_owned()));
            for (j, seconds) in PRESETS.iter().enumerate() {
                let on = cal.default_alarms.contains(seconds);
                presets = presets.child(self.button(
                    format!("tuta-alarm-{i}-{j}"),
                    preset_label(*seconds),
                    if on { "check" } else { "" },
                    act(TutaCalendarAction::Alarm(cal.href.clone(), *seconds)),
                    false,
                    cx,
                ));
            }
            for other in cal.default_alarms.iter().filter(|a| !PRESETS.contains(a)) {
                presets = presets.child(muted(t!(
                    "tuta-calendars-minutes-before",
                    minutes = other / 60
                )));
            }
            list = list.child(block.child(presets));
        }
        rows = rows.row(self.setting(
            t!("tuta-calendars-title"),
            t!("tuta-calendars-caption"),
            list,
        ));
        rows
    }
}

impl MailApp {
    /// Settings → Calendar's default reminders of a CalDAV server's
    /// calendars, where the server keeps them (`default-alarm-vevent-
    /// datetime`): the same choices as Tuta's.
    pub(super) fn dav_default_alarm_rows(
        &self,
        rows: Rows,
        server: &crate::sync::caldav::Server,
        cx: &Context<Self>,
    ) -> Rows {
        if !server.dav() {
            return rows;
        }
        let calendars: Vec<_> = self
            .backend
            .calendars()
            .into_iter()
            .filter(|c| c.keeps_default_alarms && c.writable)
            .collect();
        if calendars.is_empty() {
            return rows;
        }
        let c = self.colors();
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut list = div().flex().flex_col().gap_3();
        for (i, cal) in calendars.into_iter().enumerate() {
            let id = format!("dav-defaults-{i}");
            let mut presets = div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .mr_2()
                        .child(cal.name.clone()),
                );
            for (j, seconds) in PRESETS.iter().enumerate() {
                let on = cal.default_alarms.contains(seconds);
                presets = presets.child(self.button(
                    format!("dav-alarm-{i}-{j}"),
                    preset_label(*seconds),
                    if on { "check" } else { "" },
                    Action::TutaCalendar(TutaCalendarAction::Alarm(cal.href.clone(), *seconds)),
                    false,
                    cx,
                ));
            }
            for other in cal.default_alarms.iter().filter(|a| !PRESETS.contains(a)) {
                presets = presets.child(muted(t!(
                    "tuta-calendars-minutes-before",
                    minutes = other / 60
                )));
            }
            let mut all_day = div()
                .id(SharedString::from(format!("dav-all-day-defaults-{i}")))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(muted(t!("calendar-all-day-reminders").to_owned()));
            for (j, seconds) in ALL_DAY_PRESETS.iter().enumerate() {
                let on = cal.default_all_day_alarms.contains(seconds);
                all_day = all_day.child(self.button(
                    format!("dav-all-day-alarm-{i}-{j}"),
                    all_day_label(*seconds),
                    if on { "check" } else { "" },
                    Action::TutaCalendar(TutaCalendarAction::AllDayAlarm(
                        cal.href.clone(),
                        *seconds,
                    )),
                    false,
                    cx,
                ));
            }
            for other in cal
                .default_all_day_alarms
                .iter()
                .filter(|a| !ALL_DAY_PRESETS.contains(a))
            {
                all_day = all_day.child(muted(t!(
                    "tuta-calendars-minutes-before",
                    minutes = other / 60
                )));
            }
            // Tasks' (`default-alarm-vtodo-*`), where it keeps tasks.
            let takes_tasks =
                cal.components.is_empty() || cal.components.iter().any(|k| k == "VTODO");
            let task_rows = takes_tasks.then(|| {
                let row = |all_day: bool, title: &'static str| {
                    let (presets, current): (&[i64], &[i64]) = if all_day {
                        (&ALL_DAY_PRESETS, &cal.default_task_all_day_alarms)
                    } else {
                        (&PRESETS, &cal.default_task_alarms)
                    };
                    let kind = if all_day { "day" } else { "time" };
                    let mut row = div()
                        .id(SharedString::from(format!("dav-task-{kind}-defaults-{i}")))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_1()
                        .child(muted(title.to_owned()));
                    for (j, seconds) in presets.iter().enumerate() {
                        let label = if all_day {
                            all_day_label(*seconds)
                        } else if *seconds == 0 {
                            t!("calendar-task-when-due")
                        } else {
                            preset_label(*seconds)
                        };
                        row = row.child(self.button(
                            format!("dav-task-{kind}-alarm-{i}-{j}"),
                            label,
                            if current.contains(seconds) {
                                "check"
                            } else {
                                ""
                            },
                            Action::TutaCalendar(TutaCalendarAction::TaskAlarm(
                                cal.href.clone(),
                                all_day,
                                *seconds,
                            )),
                            false,
                            cx,
                        ));
                    }
                    for other in current.iter().filter(|a| !presets.contains(a)) {
                        row = row.child(muted(t!(
                            "tuta-calendars-minutes-before",
                            minutes = other / 60
                        )));
                    }
                    row
                };
                [
                    row(false, t!("calendar-task-reminders")),
                    row(true, t!("calendar-task-day-reminders")),
                ]
            });
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(presets)
                    .child(all_day)
                    .children(task_rows.into_iter().flatten()),
            );
        }
        rows.row(self.setting(
            t!("calendar-default-reminders"),
            t!("calendar-default-reminders-caption"),
            list,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn reminders_turn_on_and_off_in_order() {
        assert_eq!(toggled(&[], 600), [600]);
        assert_eq!(toggled(&[86_400], 600), [600, 86_400]);
        assert_eq!(toggled(&[600, 86_400], 600), [86_400]);
    }
}
