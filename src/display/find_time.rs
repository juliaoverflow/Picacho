//! Find a Time: the event editor's free/busy grid. One row for you (the
//! organizer) and one for each guest, a day of hours across in the event's
//! time zone, each person's busy time drawn in their row (and, lighter,
//! the time outside their working hours, where their server says), and the
//! event's time drawn over every row; a slot pressed moves the event there
//! (keeping its length), and the times everyone is free and at work are
//! offered beneath. Who is busy when comes from the calendar's server
//! (`Backend::free_busy`): a CalDAV free-busy query or the scheduling
//! outbox, Microsoft Graph's and Google's `getSchedule` and `freeBusy`,
//! EWS's GetUserAvailability, or JMAP's. An event being edited doesn't
//! count against you at the time it's saved at, so it can be moved within
//! its own time.
use super::*;
use chrono::{Duration as Days, NaiveDate, TimeZone};
use std::{cell::Cell, rc::Rc};

/// The hours the grid shows, in the event's zone: from and until.
pub(super) const FROM_HOUR: u32 = 6;
pub(super) const UNTIL_HOUR: u32 = 22;
/// A slot of the grid, and how far apart the times offered are.
pub(super) const STEP: i64 = 30 * 60;
/// Working hours taken for someone whose server doesn't say theirs.
const USUAL_FROM_HOUR: u32 = 8;
const USUAL_UNTIL_HOUR: u32 = 18;
/// How many free times are offered at most.
const SUGGESTIONS: usize = 6;
/// An event's length when the editor's times don't give one.
const DEFAULT_LENGTH: i64 = 3600;
const ROW_HEIGHT: f32 = 30.;

/// The zone the grid is drawn in: the event's (this computer's when `None`).
type Zone = Option<chrono_tz::Tz>;
/// Periods of time: (start, end) in Unix seconds.
type Periods = Vec<(i64, i64)>;

/// Each lookup gets a number, so an answer to an earlier one (another
/// day's, slower) is dropped.
static LOOKUPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FindTimeAction {
    /// Opens the grid on the event's day (looked up again if open).
    Open,
    /// Shows the day this many days on.
    Day(i64),
    /// Moves the event to start then, keeping its length.
    Pick(i64),
    Close,
}

/// The grid as shown.
#[derive(Clone, Debug)]
pub(super) struct FindTime {
    pub(super) day: NaiveDate,
    /// Its rows: the organizer, then each guest.
    pub(super) people: Vec<String>,
    /// Who is busy when, as the server said (the event's own time taken
    /// out of the organizer's); `None` while asking.
    pub(super) found: Option<Vec<crate::sync::ical::FreeBusy>>,
    pub(super) error: Option<String>,
    lookup: u64,
    /// Brings the grid into view the next time it's drawn.
    reveal: Rc<Cell<bool>>,
}

impl FindTime {
    /// What the server said of `who` (`None`: nothing, or not yet).
    pub(super) fn of(&self, who: &str) -> Option<&crate::sync::ical::FreeBusy> {
        self.found
            .as_ref()?
            .iter()
            .find(|f| same_person(&f.attendee, who))
    }

    /// `who`'s busy time, as found (`None`: not known, or not yet).
    #[cfg(test)]
    pub(super) fn busy_of(&self, who: &str) -> Option<&[(i64, i64)]> {
        self.of(who).map(|f| f.busy.as_slice())
    }

    /// Everyone's busy time, together.
    #[cfg(test)]
    pub(super) fn anyone_busy(&self) -> Vec<(i64, i64)> {
        merged(
            self.found
                .iter()
                .flatten()
                .flat_map(|f| f.busy.iter().copied()),
        )
    }

    /// When someone can't be met: busy, or outside their working hours —
    /// theirs where their server says, else outside `usual`'s hours (also
    /// for anyone it said nothing of).
    pub(super) fn anyone_unavailable(&self, usual: &[(i64, i64)]) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        for who in &self.people {
            match self.of(who) {
                Some(f) => {
                    out.extend(&f.busy);
                    out.extend(if f.away.is_empty() { usual } else { &f.away });
                }
                None => out.extend(usual),
            }
        }
        merged(out)
    }
}

/// Whether two addresses are one person's (case, and `mailto:`, aside).
fn same_person(a: &str, b: &str) -> bool {
    let bare = |a: &str| {
        let a = a.trim();
        a.get(..7)
            .filter(|p| p.eq_ignore_ascii_case("mailto:"))
            .map_or(a, |_| &a[7..])
            .to_owned()
    };
    bare(a).eq_ignore_ascii_case(&bare(b))
}

/// `day` at `hour`:00 in `zone` (or as near as a daylight saving change
/// allows); 24 is the next day's midnight.
pub(super) fn at_hour(day: NaiveDate, hour: u32, zone: Zone) -> i64 {
    let t = day.and_time(chrono::NaiveTime::MIN) + Days::hours(hour as i64);
    let found = match zone {
        Some(z) => z
            .from_local_datetime(&t)
            .earliest()
            .or_else(|| z.from_local_datetime(&(t + Days::hours(1))).earliest())
            .map(|d| d.timestamp()),
        None => chrono::Local
            .from_local_datetime(&t)
            .earliest()
            .or_else(|| {
                chrono::Local
                    .from_local_datetime(&(t + Days::hours(1)))
                    .earliest()
            })
            .map(|d| d.timestamp()),
    };
    found.unwrap_or_else(|| t.and_utc().timestamp())
}

/// The day `ts` falls on in `zone`.
fn day_of(ts: i64, zone: Zone) -> NaiveDate {
    let utc = chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default();
    match zone {
        Some(z) => utc.with_timezone(&z).date_naive(),
        None => utc.with_timezone(&chrono::Local).date_naive(),
    }
}

/// `ts` as a time of day in `zone`, as the calendar writes times.
fn clock(ts: i64, zone: Zone) -> String {
    let utc = chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default();
    match zone {
        Some(z) => utc.with_timezone(&z).local(t!("dates-calendar-time")),
        None => utc
            .with_timezone(&chrono::Local)
            .local(t!("dates-calendar-time")),
    }
}

/// Periods put together where they overlap or touch, in order.
pub(super) fn merged(periods: impl IntoIterator<Item = (i64, i64)>) -> Vec<(i64, i64)> {
    let mut all: Vec<(i64, i64)> = periods.into_iter().filter(|(s, e)| e > s).collect();
    all.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(all.len());
    for (s, e) in all {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

/// Whether `from`..`to` misses every one of `busy`.
pub(super) fn free_during(busy: &[(i64, i64)], from: i64, to: i64) -> bool {
    !busy.iter().any(|&(s, e)| s < to && e > from)
}

/// `busy` without the event's `own` time, but with `others` (your other
/// events) there again: the server's busy time counts the event being
/// moved, merged with whatever is next to it.
pub(super) fn without_own(
    busy: &[(i64, i64)],
    own: &[(i64, i64)],
    others: &[(i64, i64)],
) -> Vec<(i64, i64)> {
    let own = merged(own.iter().copied());
    let mut out: Vec<(i64, i64)> = Vec::new();
    for &(s, e) in busy {
        out.extend(crate::sync::ical::outside(s, e, &own));
    }
    for &(s, e) in others {
        for &(os, oe) in &own {
            let (s, e) = (s.max(os), e.min(oe));
            if e > s {
                out.push((s, e));
            }
        }
    }
    merged(out)
}

/// Whether event `e` makes you busy: not cancelled, not a task, and
/// shown as busy (`Event::shows_busy`: TRANSP, else not all day), as the
/// free/busy Picacho works out elsewhere has it.
fn makes_busy(e: &crate::sync::ical::Event) -> bool {
    !e.cancelled && !e.task && e.end > e.start && e.shows_busy()
}

/// Times `length` long, `step` apart from `from`, that fit before `to`, are
/// free of `busy` and start no sooner than `not_before`: at most `limit`.
pub(super) fn free_starts(
    busy: &[(i64, i64)],
    from: i64,
    to: i64,
    length: i64,
    step: i64,
    not_before: i64,
    limit: usize,
) -> Vec<i64> {
    let (length, step) = (length.max(1), step.max(1));
    let mut out = Vec::new();
    let mut s = from;
    while s + length <= to && out.len() < limit {
        if s >= not_before && free_during(busy, s, s + length) {
            out.push(s);
        }
        s += step;
    }
    out
}

/// Where `from`..`to` falls across `start`..`end`, as fractions of it
/// (its left and its width), or `None` outside it.
pub(super) fn span_of(from: i64, to: i64, start: i64, end: i64) -> Option<(f32, f32)> {
    let (s, e) = (from.max(start), to.min(end));
    let whole = (end - start) as f32;
    (e > s && whole > 0.).then(|| ((s - start) as f32 / whole, (e - s) as f32 / whole))
}

/// The grid's rows: `organizer` first, then each guest once.
pub(super) fn rows(organizer: &str, guests: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![organizer.to_owned()];
    for g in guests {
        let g = g.trim();
        if g.contains('@') && !out.iter().any(|o| same_person(o, g)) {
            out.push(g.to_owned());
        }
    }
    out
}

impl MailApp {
    /// The zone the event editor's times are in.
    fn editor_zone(&self, cx: &Context<Self>) -> Zone {
        calendar::find_zone(&self.event_zone.read(cx).value())
    }

    /// The event editor's start and length, as its fields say now.
    fn editor_times(&self, cx: &Context<Self>) -> Option<(i64, i64)> {
        let zone = self.editor_zone(cx);
        let read = |text: &str| {
            calendar::parse_in(text, zone)
                .or_else(|| self.read_when(text).map(|(t, all_day, _)| (t, all_day)))
        };
        let (start, all_day) = read(&self.event_start.read(cx).value())?;
        let length = match read(&self.event_end.read(cx).value()) {
            Some((end, false)) if !all_day && end > start && end - start <= 86_400 => end - start,
            _ => DEFAULT_LENGTH,
        };
        Some((start, length))
    }

    pub(super) fn find_time_action(
        &mut self,
        action: FindTimeAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            FindTimeAction::Open => {
                let start = self
                    .editor_times(cx)
                    .map_or_else(|| chrono::Utc::now().timestamp(), |(s, _)| s);
                self.find_time_look(day_of(start, self.editor_zone(cx)), cx);
            }
            FindTimeAction::Day(by) => {
                if let Some(day) = self.free_busy.as_ref().map(|f| f.day + Days::days(by)) {
                    self.find_time_look(day, cx);
                }
            }
            FindTimeAction::Pick(start) => {
                let length = self.editor_times(cx).map_or(DEFAULT_LENGTH, |(_, l)| l);
                let zone = self.editor_zone(cx);
                let (from, to) = (
                    calendar::format_in(start, false, zone),
                    calendar::format_in(start + length, false, zone),
                );
                self.event_start
                    .update(w, cx, |i, w, cx| i.set_text(from, w, cx));
                self.event_end
                    .update(w, cx, |i, w, cx| i.set_text(to, w, cx));
                cx.notify();
            }
            FindTimeAction::Close => {
                self.free_busy = None;
                cx.notify();
            }
        }
    }

    /// The event being edited on `from`..`to` as saved (its time, every
    /// repeat of it being changed), and your other events then that make
    /// you busy: from the calendars kept here.
    pub(super) fn own_time(&self, from: i64, to: i64) -> (Periods, Periods) {
        let Some(uid) = self.event_editing.as_deref().filter(|u| !u.is_empty()) else {
            return Default::default();
        };
        let only = self.event_occurrence.filter(|_| !self.event_all_repeats);
        let (mine, rest): (Vec<_>, Vec<_>) = self
            .backend
            .agenda_in(from, to, |_| true)
            .into_iter()
            .filter(makes_busy)
            .partition(|e| e.uid == uid && only.is_none_or(|o| e.recurrence_id == Some(o)));
        let times =
            |list: Vec<crate::sync::ical::Event>| list.iter().map(|e| (e.start, e.end)).collect();
        (times(mine), times(rest))
    }

    /// Asks the server who is busy on `day`, and shows the grid for it.
    fn find_time_look(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        let guests = self.event_guests.values(cx);
        let Some(organizer) = self.accounts.first().map(|a| a.email.clone()) else {
            self.calendar_error =
                Some(t!("calendar-add-an-email-account-first-invitations").into());
            cx.notify();
            return;
        };
        let zone = self.editor_zone(cx);
        let people = rows(&organizer, &guests);
        let lookup = LOOKUPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let reveal = Rc::new(Cell::new(true));
        self.free_busy = Some(FindTime {
            day,
            people: people.clone(),
            found: None,
            error: None,
            lookup,
            reveal: reveal.clone(),
        });
        cx.notify();
        let (from, to) = (at_hour(day, 0, zone), at_hour(day, 24, zone));
        let (own, others) = self.own_time(from, to);
        self.task(
            cx,
            move |b| b.free_busy(&organizer, &people, from, to),
            move |this, result, cx| {
                if let Some(f) = this.free_busy.as_mut().filter(|f| f.lookup == lookup) {
                    match result {
                        Ok(mut found) => {
                            if !own.is_empty() {
                                for fb in found
                                    .iter_mut()
                                    .filter(|fb| same_person(&fb.attendee, &f.people[0]))
                                {
                                    fb.busy = without_own(&fb.busy, &own, &others);
                                }
                            }
                            f.found = Some(found);
                        }
                        Err(e) => f.error = Some(format!("{e:#}")),
                    }
                    // Grown by what was found: into view again.
                    reveal.set(true);
                    cx.notify();
                }
            },
        );
    }

    /// The grid, under the event's guests, while it's open.
    pub(super) fn find_time_panel(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let f = self.free_busy.as_ref()?;
        let c = self.colors();
        let phone = self.mobile.on;
        let act = |a: FindTimeAction| Action::FindTime(a);
        let zone = self.editor_zone(cx);
        let (start, end) = (
            at_hour(f.day, FROM_HOUR, zone),
            at_hour(f.day, UNTIL_HOUR, zone),
        );
        let proposed = self.editor_times(cx).map(|(s, l)| (s, s + l));
        let length = proposed.map_or(DEFAULT_LENGTH, |(s, e)| e - s);
        let name_width = if phone { 96. } else { 150. };

        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .child(icon_el("calendar", 14., c.accent))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("calendar-find-a-time")),
            )
            .child(self.icon_action(
                "find-time-prev",
                t!("calendar-views-previous"),
                "chevron-left",
                act(FindTimeAction::Day(-1)),
                cx,
            ))
            .child(
                div()
                    .id("find-time-day")
                    .debug_selector(|| "find-time-day".into())
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(f.day.local(t!("dates-long-date"))),
            )
            .child(self.icon_action(
                "find-time-next",
                t!("calendar-views-next"),
                "chevron-right",
                act(FindTimeAction::Day(1)),
                cx,
            ))
            .child(self.icon_action(
                "find-time-close",
                t!("window-close"),
                "close",
                act(FindTimeAction::Close),
                cx,
            ));

        // Hours along the top: every other one, so they fit a narrow editor.
        let mut hours = div().relative().flex_1().min_w_0().h(px(16.));
        for hour in (FROM_HOUR..UNTIL_HOUR).step_by(2) {
            let Some((left, _)) = span_of(at_hour(f.day, hour, zone), end, start, end) else {
                continue;
            };
            hours = hours.child(
                div()
                    .absolute()
                    .top_0()
                    .left(relative(left))
                    .pl(px(2.))
                    .text_size(c.ts(10.))
                    .text_color(rgb(c.muted))
                    .child(format!("{hour:02}")),
            );
        }
        let mut grid = div()
            .id("find-time-grid")
            .debug_selector(|| "find-time-grid".into())
            .role(Role::Grid)
            .aria_label(t!("calendar-find-a-time"))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .child(div().w(px(name_width)).flex_shrink_0())
                    .child(hours),
            );

        let slots = ((end - start) / STEP).max(1);
        for (row, who) in f.people.iter().enumerate() {
            let found = f.of(who);
            let busy = found.map_or(&[][..], |f| f.busy.as_slice());
            let away = found.map_or(&[][..], |f| f.away.as_slice());
            // Its row read out: the sentence the editor used to show.
            let spoken = if busy.is_empty() {
                t!("calendar-is-free", attendee = who.as_str())
            } else {
                let times: Vec<String> = busy
                    .iter()
                    .map(|&(s, e)| format!("{}–{}", clock(s, zone), clock(e, zone)))
                    .collect();
                t!(
                    "calendar-is-busy",
                    attendee = who.as_str(),
                    times = times.join(", ")
                )
            };
            let mut line = div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .border_l_1()
                .border_color(rgb(c.border));
            // Each slot, pressed, moves the event there.
            for i in 0..slots {
                let at = start + i * STEP;
                line = line.child(
                    div()
                        .id(SharedString::from(format!("find-time-slot-{row}-{i}")))
                        .debug_selector(move || format!("find-time-slot-{row}-{i}"))
                        .flex_1()
                        .h_full()
                        .when(i > 0 && i % 2 == 0, |d| {
                            d.border_l_1().border_color(rgb(c.border))
                        })
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::FindTime(FindTimeAction::Pick(at)), w, cx)
                        })),
                );
            }
            // Outside their working hours: shaded, under their busy time.
            for (k, &(s, e)) in away.iter().enumerate() {
                if let Some((left, width)) = span_of(s, e, start, end) {
                    line = line.child(
                        div()
                            .id(SharedString::from(format!("find-time-away-{row}-{k}")))
                            .debug_selector(move || format!("find-time-away-{row}-{k}"))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(relative(left))
                            .w(relative(width))
                            .bg(rgb(c.border))
                            .opacity(0.5),
                    );
                }
            }
            for &(s, e) in busy {
                if let Some((left, width)) = span_of(s, e, start, end) {
                    line = line.child(
                        div()
                            .absolute()
                            .top(px(4.))
                            .bottom(px(4.))
                            .left(relative(left))
                            .w(relative(width))
                            .rounded(px(radius_xs()))
                            .bg(rgb(c.muted))
                            .opacity(0.55),
                    );
                }
            }
            // The event's time, over every row: red where this person is
            // busy, yellow where it's outside their working hours.
            if let Some((s, e)) = proposed
                && let Some((left, width)) = span_of(s, e, start, end)
            {
                let color = if !free_during(busy, s, e) {
                    c.danger
                } else if !free_during(away, s, e) {
                    c.warning
                } else {
                    c.accent
                };
                line = line.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(left))
                        .w(relative(width))
                        .border_2()
                        .border_color(rgb(color)),
                );
            }
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("find-time-row-{row}")))
                    .debug_selector(move || format!("find-time-row-{row}"))
                    .role(Role::Row)
                    .aria_label(spoken)
                    .flex()
                    .h(px(ROW_HEIGHT))
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .child(
                        div()
                            .w(px(name_width))
                            .flex_shrink_0()
                            .pr_2()
                            .flex()
                            .items_center()
                            .text_size(c.ts(12.))
                            .text_color(rgb(if found.is_some() { c.text } else { c.muted }))
                            .child(div().min_w_0().truncate().child(who.clone())),
                    )
                    .child(line),
            );
        }

        // The times everyone is free and at work.
        let status: Option<AnyElement> = if let Some(e) = &f.error {
            Some(
                div()
                    .id("find-time-error")
                    .debug_selector(|| "find-time-error".into())
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.danger))
                    .child(e.clone())
                    .into_any_element(),
            )
        } else if f.found.is_none() {
            Some(
                div()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(t!("calendar-looking"))
                    .into_any_element(),
            )
        } else {
            let usual = crate::sync::ical::outside(
                start,
                end,
                &[(
                    at_hour(f.day, USUAL_FROM_HOUR, zone),
                    at_hour(f.day, USUAL_UNTIL_HOUR, zone),
                )],
            );
            let free = free_starts(
                &f.anyone_unavailable(&usual),
                start,
                end,
                length,
                STEP,
                chrono::Utc::now().timestamp(),
                SUGGESTIONS,
            );
            let mut row = div()
                .id("find-time-suggestions")
                .debug_selector(|| "find-time-suggestions".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(11.5))
                .text_color(rgb(c.muted));
            if free.is_empty() {
                row = row.child(t!("calendar-find-a-time-none"));
            } else {
                row = row.child(t!("calendar-find-a-time-free"));
                for (i, s) in free.into_iter().enumerate() {
                    let on = proposed.is_some_and(|(p, _)| p == s);
                    row = row.child(self.choice_chip(
                        format!("find-time-suggestion-{i}"),
                        format!("{}–{}", clock(s, zone), clock(s + length, zone)),
                        String::new(),
                        None,
                        on,
                        act(FindTimeAction::Pick(s)),
                        cx,
                    ));
                }
            }
            Some(row.into_any_element())
        };

        // Opened (or grown) below what the editor shows: scrolled up into
        // view, its top kept in view.
        let reveal = f.reveal.clone();
        let scroll = self.item_editors.event_scroll.clone();
        let into_view = canvas(
            move |bounds, window, _| {
                let view = scroll.bounds();
                if !reveal.get() || view.size.height <= px(0.) {
                    return;
                }
                reveal.set(false);
                let below = bounds.bottom() - view.bottom();
                let room = bounds.top() - view.top();
                if below > px(0.) && room > px(0.) {
                    let mut offset = scroll.offset();
                    offset.y -= below.min(room);
                    scroll.set_offset(offset);
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        Some(
            div()
                .id("event-find-time")
                .debug_selector(|| "event-find-time".into())
                .relative()
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded(px(radius_sm()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.surface))
                .child(into_view)
                .child(header)
                .child(grid)
                .children(status)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::ical::FreeBusy;
    use chrono::Timelike;
    use std::prelude::v1::test;

    fn grid(found: Vec<FreeBusy>) -> FindTime {
        FindTime {
            day: NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(),
            people: vec!["ana@example.org".into(), "bo@example.org".into()],
            found: Some(found),
            error: None,
            lookup: 0,
            reveal: Rc::default(),
        }
    }

    #[test]
    fn busy_periods_merge_where_they_overlap_or_touch() {
        assert_eq!(
            merged([(50, 60), (10, 20), (15, 30), (30, 40), (70, 70)]),
            vec![(10, 40), (50, 60)]
        );
        assert!(merged([]).is_empty());
    }

    #[test]
    fn free_times_avoid_everyones_busy_time_and_the_past() {
        let busy = merged([(100, 200), (250, 300)]);
        // 50 long, 50 apart, from 0 until 400.
        assert_eq!(
            free_starts(&busy, 0, 400, 50, 50, 0, 10),
            vec![0, 50, 200, 300, 350]
        );
        // Not before 60, and at most two.
        assert_eq!(free_starts(&busy, 0, 400, 50, 50, 60, 2), vec![200, 300]);
        // 100 long: only after the last busy time.
        assert_eq!(free_starts(&busy, 0, 400, 100, 50, 0, 10), vec![0, 300]);
        assert!(free_starts(&[(0, 400)], 0, 400, 50, 50, 0, 10).is_empty());
    }

    #[test]
    fn spans_are_fractions_of_the_grid_clipped_to_it() {
        assert_eq!(span_of(25, 50, 0, 100), Some((0.25, 0.25)));
        assert_eq!(span_of(-50, 50, 0, 100), Some((0., 0.5)));
        assert_eq!(span_of(90, 200, 0, 100), Some((0.9, 0.1)));
        assert_eq!(span_of(100, 200, 0, 100), None);
    }

    #[test]
    fn rows_are_the_organizer_then_each_guest_once() {
        let guests = [
            "bo@example.org",
            " ANA@example.org",
            "not an address",
            "bo@example.org",
        ]
        .map(String::from);
        assert_eq!(
            rows("ana@example.org", &guests),
            vec!["ana@example.org".to_owned(), "bo@example.org".to_owned()]
        );
    }

    #[test]
    fn each_persons_busy_time_is_found_whatever_the_case_or_mailto() {
        let f = grid(vec![
            FreeBusy {
                attendee: "mailto:Ana@Example.org".into(),
                busy: vec![(10, 20)],
                ..Default::default()
            },
            FreeBusy {
                attendee: "bo@example.org".into(),
                busy: vec![(15, 30)],
                ..Default::default()
            },
        ]);
        assert_eq!(f.busy_of("ana@example.org"), Some(&[(10, 20)][..]));
        assert_eq!(f.busy_of("cy@example.org"), None);
        assert_eq!(f.anyone_busy(), vec![(10, 30)]);
    }

    #[test]
    fn working_hours_are_each_persons_own_else_the_usual_ones() {
        // Ana's server says she's away until 100 and from 300; Bo's says
        // nothing of his hours, so the usual ones (away until 50 and from
        // 350) are taken.
        let usual = [(0, 50), (350, 400)];
        let f = grid(vec![FreeBusy {
            attendee: "ana@example.org".into(),
            busy: vec![(150, 200)],
            away: vec![(0, 100), (300, 400)],
        }]);
        // Bo said nothing at all: the usual hours for him too.
        assert_eq!(
            f.anyone_unavailable(&usual),
            vec![(0, 100), (150, 200), (300, 400)]
        );
        let f = grid(vec![FreeBusy {
            attendee: "ana@example.org".into(),
            busy: vec![],
            away: vec![(0, 10)],
        }]);
        assert_eq!(f.anyone_unavailable(&usual), vec![(0, 50), (350, 400)]);
    }

    #[test]
    fn the_event_being_moved_doesnt_count_against_you() {
        // The server merged the event (10–11) with the next (11–12), and
        // another of yours overlaps it (10:30–10:45).
        let h = 3600;
        let busy = [(10 * h, 12 * h), (15 * h, 16 * h)];
        let own = [(10 * h, 11 * h)];
        let others = [(10 * h + 1800, 10 * h + 2700), (11 * h, 12 * h)];
        assert_eq!(
            without_own(&busy, &own, &others),
            vec![
                (10 * h + 1800, 10 * h + 2700),
                (11 * h, 12 * h),
                (15 * h, 16 * h)
            ]
        );
        assert_eq!(without_own(&busy, &[], &others), busy.to_vec());
    }

    #[test]
    fn transparent_and_cancelled_events_dont_make_you_busy() {
        let e = crate::sync::ical::Event {
            start: 0,
            end: 60,
            ..Default::default()
        };
        assert!(makes_busy(&e));
        let free = crate::sync::ical::Event {
            kept: "TRANSP:TRANSPARENT\r\n".into(),
            ..e.clone()
        };
        assert!(!makes_busy(&free));
        let cancelled = crate::sync::ical::Event {
            cancelled: true,
            ..e
        };
        assert!(!makes_busy(&cancelled));
    }

    #[test]
    fn the_grid_hours_are_in_the_events_zone() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(at_hour(day, 0, None), super::calendar_views::day_start(day));
        let next = day + Days::days(1);
        assert_eq!(
            at_hour(day, 24, None),
            super::calendar_views::day_start(next)
        );
        assert_eq!(
            chrono::Local
                .timestamp_opt(at_hour(day, 9, None), 0)
                .single()
                .unwrap()
                .hour(),
            9
        );
        // 9:00 in Tokyo is 0:00 UTC; and that's Tokyo's 3 December.
        let tokyo = Some(chrono_tz::Asia::Tokyo);
        let nine = at_hour(day, 9, tokyo);
        assert_eq!(
            nine,
            chrono::Utc
                .with_ymd_and_hms(2026, 12, 3, 0, 0, 0)
                .unwrap()
                .timestamp()
        );
        assert_eq!(day_of(nine, tokyo), day);
        assert_ne!(clock(nine, tokyo), clock(nine, Some(chrono_tz::UTC)));
    }
}
