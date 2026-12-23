//! The Summary's Trips section: the flights, trains, hotel stays and rental
//! cars an account's mail (or every account's) says are booked, gathered
//! into trips (see `manage::trips`). The Summary's Trips widget shows the
//! next few trips with what's next in each; its Trips page shows every trip
//! as a card, upcoming first, each a timeline of its bookings with their
//! confirmation codes, departure, arrival, check-in and boarding times,
//! gates, terminals, platforms and seats.
//!
//! Add to Calendar puts a booking (or a whole trip) in the calendar new
//! events go to, in one click, each booking's event updated rather than
//! added again when it's added again; without a calendar connected, it
//! saves them as a calendar file instead, for any calendar app. A trip
//! taken for one wrongly can be hidden.
use super::summary::{WIDGET_WIDTH, tag};
use super::*;
use crate::manage::trips::{self, Booked, Kind, Segment, Trip, When, calendar};

/// Trips the Summary's Trips widget lists; the rest are on its Trips page.
const WIDGET_TRIPS: usize = 3;
/// Past trips the Trips page shows until more are asked for.
const PAST_SHOWN: usize = 10;
/// Past trips each "Show earlier trips" adds (the page isn't a virtualized
/// list: it draws only what it shows).
pub(super) const PAST_PAGE: usize = 20;
/// The preference holding the trips hidden by hand, by their segments' keys.
const HIDDEN: &str = trips::HIDDEN_PREFERENCE;
/// Hidden segments kept at most; the oldest go first.
const MAX_HIDDEN: usize = 4000;

impl MailApp {
    /// The trips' segments hidden by hand, as saved.
    fn hidden_trips(&self) -> Vec<String> {
        self.backend
            .store
            .preference(HIDDEN)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default()
    }

    /// Marks the Summary's trips hidden as saved.
    pub(super) fn apply_hidden_trips(&mut self) {
        let hidden = self.hidden_trips();
        trips::apply_hidden(&mut self.trips, &hidden);
    }

    /// Hides the Summary's trip `key` (or shows it again), and saves that.
    pub(super) fn hide_trip(&mut self, key: &str, hide: bool, cx: &mut Context<Self>) {
        let Some(trip) = self.trips.iter().find(|t| t.key() == key) else {
            return;
        };
        let keys: Vec<String> = trip.segments.iter().map(Booked::key).collect();
        let mut hidden = self.hidden_trips();
        hidden.retain(|k| !keys.contains(k));
        if hide {
            hidden.extend(keys);
        }
        if hidden.len() > MAX_HIDDEN {
            hidden.drain(..hidden.len() - MAX_HIDDEN);
        }
        if let Ok(json) = serde_json::to_string(&hidden) {
            self.backend.store.set_preference_soon(HIDDEN, &json);
            crate::manage::widgets::publish_soon(self.backend.store.clone());
        }
        trips::apply_hidden(&mut self.trips, &hidden);
        cx.notify();
    }

    /// The Summary's trips as listed: without the hidden, unless asked for
    /// on the Trips page.
    pub(super) fn listed_trips(&self, with_hidden: bool) -> impl Iterator<Item = &Trip> {
        self.trips.iter().filter(move |t| with_hidden || !t.hidden)
    }

    /// The trips not over yet, soonest first.
    pub(super) fn upcoming_trips(&self, with_hidden: bool) -> impl Iterator<Item = &Trip> {
        let now = chrono::Utc::now().timestamp();
        self.listed_trips(with_hidden)
            .filter(move |t| t.upcoming(now) && !t.cancelled())
    }

    /// Whether a booking's event is in the calendar (added from here).
    fn in_calendar(&self, b: &Booked) -> bool {
        self.trips_in_calendar.contains(&calendar::uid(&b.segment))
    }

    /// Puts trip `key`'s bookings (or only its booking `segment`) in the
    /// calendar new events go to; without one, saves them as a calendar
    /// file. A booking added before is updated in place (its event's UID
    /// is the booking's).
    pub(super) fn add_trip_to_calendar(
        &mut self,
        key: &str,
        segment: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        let Some(trip) = self.trips.iter().find(|t| t.key() == key) else {
            return;
        };
        let events: Vec<crate::sync::ical::Event> = trip
            .segments
            .iter()
            .filter(|b| segment.is_none_or(|s| b.key() == s))
            .filter_map(|b| calendar::event(&b.segment))
            .collect();
        if events.is_empty() {
            self.notice(t!("trips-nothing-to-add"), true, cx);
            return;
        }
        if self.backend.default_calendar().is_some() {
            self.task(
                cx,
                move |b| {
                    let mut added = Vec::with_capacity(events.len());
                    for e in events {
                        let uid = e.uid.clone();
                        b.save_event(e, None)?;
                        added.push(uid);
                    }
                    Ok(added)
                },
                |this, r, cx| match r {
                    Ok(added) => {
                        let count = added.len();
                        this.trips_in_calendar.extend(added);
                        this.notice(t!("trips-added-to-calendar", count = count), false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
            return;
        }
        // No calendar connected: a file any calendar app opens.
        let title = trip.title();
        let file: String = title
            .chars()
            .map(|ch| {
                if r#"/\:*?"<>|"#.contains(ch) || ch.is_control() {
                    '-'
                } else {
                    ch
                }
            })
            .take(80)
            .collect();
        let file = file.trim();
        let name = if file.is_empty() || file.starts_with('.') {
            "trip.ics".to_owned()
        } else {
            format!("{file}.ics")
        };
        let text = calendar::ics(&events);
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.task(
                cx,
                move |_| {
                    crate::sys::fs::write(target.path(), text.as_bytes())?;
                    target.commit()?;
                    Ok(())
                },
                |this, r, cx| match r {
                    Ok(()) => this.notice(t!("trips-saved-calendar-file"), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }

    /// Offers what can be done with the Summary's trip `key`, at the
    /// pointer: add it to the calendar, copy its confirmation codes, open
    /// its newest email, hide it.
    pub(super) fn trip_menu(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(trip) = self.trips.iter().find(|t| t.key() == key) else {
            return;
        };
        let mut entries = vec![entry(
            t!("trips-add-trip-to-calendar"),
            "calendar-plus",
            Action::AddTripToCalendar(key.to_owned(), None),
        )];
        for code in trip.confirmations() {
            entries.push(entry(
                t!("trips-copy-confirmation", code = code),
                "copy",
                Action::CopyText(code.to_owned()),
            ));
        }
        if let Some(s) = trip.newest() {
            entries.push(entry(
                t!("trips-open-latest-email"),
                "mail-open",
                Action::OpenSummaryMail(s.account.clone(), s.mailbox.clone(), s.mail_id.clone()),
            ));
        }
        entries.push(Entry::Separator);
        let key = key.to_owned();
        entries.push(if trip.hidden {
            entry(t!("trips-show-trip"), "eye", Action::HideTrip(key, false))
        } else {
            entry(
                t!("trips-hide-trip"),
                "eye-off",
                Action::HideTrip(key, true),
            )
        });
        self.open_menu_here(entries, w, cx);
    }

    /// Offers what can be done with one booking of trip `key`, at the
    /// pointer.
    pub(super) fn segment_menu(
        &mut self,
        key: &str,
        segment: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(b) = self
            .trips
            .iter()
            .find(|t| t.key() == key)
            .and_then(|t| t.segments.iter().find(|b| b.key() == segment))
        else {
            return;
        };
        let mut entries = Vec::new();
        if !b.cancelled() {
            entries.push(entry(
                if self.in_calendar(b) {
                    t!("trips-update-in-calendar")
                } else {
                    t!("trips-add-to-calendar")
                },
                "calendar-plus",
                Action::AddTripToCalendar(key.to_owned(), Some(segment.to_owned())),
            ));
        }
        if let Some(code) = &b.segment.confirmation {
            entries.push(entry(
                t!("trips-copy-confirmation", code = code.clone()),
                "copy",
                Action::CopyText(code.clone()),
            ));
        }
        if let Some(url) = &b.segment.check_in_url {
            entries.push(entry(
                t!("trips-check-in-online"),
                "external-link",
                Action::OpenUrl(url.clone()),
            ));
        }
        entries.push(entry(t!("trips-open-email"), "mail-open", open_email(b)));
        self.open_menu_here(entries, w, cx);
    }

    /// "2 upcoming · 5 in all", or "5 in all".
    fn trips_count(&self) -> Option<Stateful<Div>> {
        let c = self.colors();
        let count = self.listed_trips(false).count();
        let upcoming = self.upcoming_trips(false).count();
        (count > 0).then(|| {
            div()
                .id("summary-trips-count")
                .debug_selector(|| "summary-trips-count".into())
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(if upcoming > 0 {
                    t!("trips-upcoming-in-all", upcoming = upcoming, count = count)
                } else {
                    t!("trips-in-all", count = count)
                })
        })
    }

    /// What an empty Trips section says.
    fn trips_empty_text(&self, upcoming: bool) -> &'static str {
        if self.summary_loading && self.trips.is_empty() {
            t!("trips-looking-through-your-mail")
        } else if upcoming && !self.trips.is_empty() {
            t!("trips-no-upcoming-trips")
        } else {
            t!("trips-no-trips-in-this-mail")
        }
    }

    /// A small square button with an icon and a tooltip.
    fn trip_icon_button(
        &self,
        id: String,
        icon: &'static str,
        tooltip: String,
        action: Action,
        on: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let selector = id.clone();
        let tooltip = SharedString::from(tooltip);
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .size(px(if self.mobile.on {
                super::mobile::TOUCH
            } else {
                26.
            }))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.border)))
            .child(icon_el(icon, 14., if on { c.accent } else { c.muted }))
            .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, w, cx| {
                cx.stop_propagation();
                this.handle(action.clone(), w, cx)
            }))
            .into_any_element()
    }

    /// The Trips widget: the next few trips, each with what's next in it,
    /// and a link to the Trips page with every one.
    pub(super) fn trips_widget(&self, single: bool, all: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let upcoming: Vec<&Trip> = self.upcoming_trips(false).collect();
        let shown = upcoming.len().min(WIDGET_TRIPS);
        div()
            .id("summary-trips-widget")
            .debug_selector(|| "summary-trips-widget".into())
            .when(single, |d| d.w_full())
            .when(!single, |d| d.w(px(WIDGET_WIDTH)))
            .max_w_full()
            .flex()
            .flex_col()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .child(
                div()
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(icon_el("plane", 15., Hue::Sky.ink(c)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("trips-trips")),
                    )
                    .children(self.trips_count()),
            )
            .when(upcoming.is_empty(), |d| {
                d.child(
                    div()
                        .id("summary-trips-empty")
                        .debug_selector(|| "summary-trips-empty".into())
                        .px_3()
                        .py_4()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(icon_el("luggage", 18., c.border))
                        .child(self.trips_empty_text(true)),
                )
            })
            .children(
                upcoming
                    .iter()
                    .take(shown)
                    .enumerate()
                    .map(|(i, t)| self.widget_trip(i, t, all, cx)),
            )
            // Also when no trip is ahead: the Trips page shows the past ones.
            .when(!self.trips.is_empty(), |d| {
                d.child(
                    div()
                        .px_3()
                        .py_2()
                        .border_t_1()
                        .border_color(rgb(c.border))
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .child(if upcoming.len() > shown {
                                    t!("trips-of", shown = shown, count = upcoming.len())
                                } else {
                                    String::new()
                                }),
                        )
                        .child(self.summary_link(
                            "summary-trips-more",
                            t!("trips-view-all"),
                            Action::SummaryTrips(true),
                            cx,
                        )),
                )
            })
            .into_any_element()
    }

    /// A trip in the Trips widget: where it goes and when, and its next
    /// booking; clicking it opens the Trips page.
    fn widget_trip(&self, i: usize, t: &Trip, all: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let now = chrono::Utc::now().timestamp();
        let next = t.next(now).or(t.segments.first());
        let account = all
            .then(|| t.newest().and_then(|s| self.account_name(&s.account)))
            .flatten();
        let key = t.key();
        let all_in = t
            .segments
            .iter()
            .filter(|b| !b.cancelled())
            .all(|b| self.in_calendar(b));
        let mut detail = vec![t.date_range()];
        detail.extend(account);
        div()
            .id(SharedString::from(format!("summary-widget-trip-{i}")))
            .debug_selector(move || format!("summary-widget-trip-{i}"))
            .px_3()
            .py(px(6.))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(i > 0, |d| d.border_t_1().border_color(rgb(c.border)))
            .hover(move |s| s.bg(rgb(c.raised)))
            .on_mouse_down(MouseButton::Right, {
                let key = key.clone();
                cx.listener(move |this, _: &MouseDownEvent, w, cx| {
                    this.handle(Action::TripMenu(key.clone()), w, cx)
                })
            })
            .on_click(cx.listener(|this, _, w, cx| this.handle(Action::SummaryTrips(true), w, cx)))
            .child(icon_el(
                next.map_or("plane", |b| b.segment.kind.icon()),
                18.,
                c.accent,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t.title()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(detail.join(" · ")),
                    )
                    .when_some(next, |d, b| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("summary-widget-trip-next-{i}")))
                                .debug_selector(move || format!("summary-widget-trip-next-{i}"))
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(11.))
                                .child(next_line(&b.segment)),
                        )
                    }),
            )
            .child(self.trip_icon_button(
                format!("summary-widget-trip-calendar-{i}"),
                if all_in {
                    "calendar-check"
                } else {
                    "calendar-plus"
                },
                if all_in {
                    t!("trips-in-calendar-update").to_owned()
                } else {
                    t!("trips-add-trip-to-calendar").to_owned()
                },
                Action::AddTripToCalendar(key, None),
                all_in,
                cx,
            ))
            .into_any_element()
    }

    /// The Trips page: every trip as a card, upcoming first (soonest
    /// first), then the past ones (latest first).
    pub(super) fn trips_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let show_hidden = self.trips_show_hidden;
        let now = chrono::Utc::now().timestamp();
        let all = self.account.as_deref() == Some(fwd::ALL_MAIL);
        let listed: Vec<&Trip> = self.listed_trips(show_hidden).collect();
        let upcoming: Vec<&Trip> = listed.iter().copied().filter(|t| t.upcoming(now)).collect();
        let past: Vec<&Trip> = listed
            .iter()
            .rev()
            .copied()
            .filter(|t| !t.upcoming(now))
            .collect();
        let past_shown = past.len().min(PAST_SHOWN + self.trips_past_shown);
        let hidden = self.trips.len() - self.listed_trips(false).count();
        let section = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .pt_2()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(label)
        };
        let mut n = 0usize;
        let mut card = |t: &Trip| {
            let el = self.trip_card(n, t, all, now, cx);
            n += 1;
            el
        };
        let upcoming_cards: Vec<AnyElement> = upcoming.iter().map(|t| card(t)).collect();
        let past_cards: Vec<AnyElement> = past.iter().take(past_shown).map(|t| card(t)).collect();
        div()
            .id("summary-trips-page")
            .debug_selector(|| "summary-trips-page".into())
            .w_full()
            .max_w(px(920.))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("plane", 16., Hue::Sky.ink(c)))
                    .child(
                        div()
                            .text_size(c.ts(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("trips-trips")),
                    )
                    .children(self.trips_count())
                    .child(div().flex_1())
                    .when(hidden > 0, |d| {
                        d.child(self.summary_link(
                            "summary-trips-show-hidden",
                            &if show_hidden {
                                t!("trips-leave-out-hidden", hidden = hidden)
                            } else {
                                t!("trips-show-hidden", hidden = hidden)
                            },
                            Action::ShowHiddenTrips(!show_hidden),
                            cx,
                        ))
                    }),
            )
            .when(!self.trips_calendar, |d| {
                d.child(
                    div()
                        .id("summary-trips-no-calendar")
                        .debug_selector(|| "summary-trips-no-calendar".into())
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("trips-no-calendar-saves-file")),
                )
            })
            .children(self.summary_download_status(false, cx))
            .when(listed.is_empty(), |d| {
                d.child(
                    div()
                        .id("summary-trips-empty")
                        .debug_selector(|| "summary-trips-empty".into())
                        .py_6()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .rounded(px(radius_md()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .text_size(c.ts(13.))
                        .text_color(rgb(c.muted))
                        .child(icon_el("luggage", 28., c.border))
                        .child(self.trips_empty_text(false)),
                )
            })
            .when(!upcoming_cards.is_empty(), |d| {
                d.child(section("summary-trips-upcoming", t!("trips-upcoming")))
                    .children(upcoming_cards)
            })
            .when(!past_cards.is_empty(), |d| {
                d.child(section("summary-trips-past", t!("trips-past")))
                    .children(past_cards)
            })
            .when(past.len() > past_shown, |d| {
                d.child(div().child(self.summary_link(
                    "summary-trips-show-past",
                    &t!(
                        "trips-show-earlier",
                        count = (past.len() - past_shown).min(PAST_PAGE)
                    ),
                    Action::ShowPastTrips(true),
                    cx,
                )))
            })
            .child(
                div()
                    .pt_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!(
                        "trips-found-in-emails-on-this-device",
                        shown = fmt_count(self.trips_scanned),
                        count = self.trips_scanned
                    )),
            )
            .into_any_element()
    }

    /// A trip's card on the Trips page: where it goes and when, its
    /// buttons, and its bookings as a timeline.
    fn trip_card(&self, n: usize, t: &Trip, all: bool, now: i64, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let key = t.key();
        let account = all
            .then(|| t.newest().and_then(|s| self.account_name(&s.account)))
            .flatten();
        let mut detail = vec![t.date_range()];
        detail.push(t!("trips-bookings", count = t.segments.len()));
        detail.extend(account);
        let standing: Vec<&Booked> = t.segments.iter().filter(|b| !b.cancelled()).collect();
        let all_in = !standing.is_empty() && standing.iter().all(|b| self.in_calendar(b));
        let next = t.next(now).map(Booked::key);
        div()
            .id(SharedString::from(format!("summary-trip-{n}")))
            .debug_selector(move || format!("summary-trip-{n}"))
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .when(t.hidden || t.cancelled(), |d| d.opacity(0.7))
            .on_mouse_down(MouseButton::Right, {
                let key = key.clone();
                cx.listener(move |this, _: &MouseDownEvent, w, cx| {
                    this.handle(Action::TripMenu(key.clone()), w, cx)
                })
            })
            .child(
                div()
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .rounded_t(px(radius_md()))
                    .child(icon_el("luggage", 18., Hue::Sky.ink(c)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "summary-trip-title-{n}"
                                            )))
                                            .debug_selector(move || {
                                                format!("summary-trip-title-{n}")
                                            })
                                            .min_w_0()
                                            .truncate()
                                            .text_size(c.ts(14.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(t.title()),
                                    )
                                    .when(t.cancelled(), |d| d.child(tag(t!("trips-cancelled"), c)))
                                    .when(t.hidden, |d| d.child(tag(t!("summary-hidden"), c))),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(12.))
                                    .text_color(rgb(c.muted))
                                    .child(detail.join(" · ")),
                            ),
                    )
                    .when(!standing.is_empty(), |d| {
                        d.child(self.button_of(
                            SharedString::from(format!("summary-trip-calendar-{n}")),
                            if all_in {
                                t!("trips-in-calendar-update")
                            } else {
                                t!("trips-add-trip-to-calendar")
                            },
                            if all_in {
                                "calendar-check"
                            } else {
                                "calendar-plus"
                            },
                            Action::AddTripToCalendar(key.clone(), None),
                            ButtonKind::Plain,
                            cx,
                        ))
                    })
                    // Phones have no right click: hiding is a link.
                    .child(self.summary_link(
                        &format!("summary-trip-hide-{n}"),
                        if t.hidden {
                            t!("trips-show")
                        } else {
                            t!("trips-hide")
                        },
                        Action::HideTrip(key.clone(), !t.hidden),
                        cx,
                    )),
            )
            .children(t.segments.iter().enumerate().map(|(j, b)| {
                let last = j + 1 == t.segments.len();
                let current = next.as_deref() == Some(b.key().as_str());
                self.segment_row(n, j, &key, b, last, current, cx)
            }))
            .into_any_element()
    }

    /// A booking in a trip's timeline: its day and time, its icon on the
    /// line, and what it says.
    #[allow(clippy::too_many_arguments)]
    fn segment_row(
        &self,
        n: usize,
        j: usize,
        trip: &str,
        b: &Booked,
        last: bool,
        current: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let s = &b.segment;
        let cancelled = b.cancelled();
        let id = format!("{n}-{j}");
        let segment_key = b.key();
        let in_calendar = self.in_calendar(b);
        let (day, time) = match s.start {
            Some(w) => (
                w.day().local(t!("dates-weekday-month-day")),
                w.time()
                    .map(|_| w.local.local(t!("dates-time")))
                    .unwrap_or_default(),
            ),
            None => (String::new(), String::new()),
        };
        let mut facts: Vec<String> = Vec::new();
        facts.extend(
            s.terminal
                .as_ref()
                .map(|t| t!("trips-terminal", terminal = t.clone())),
        );
        facts.extend(s.gate.as_ref().map(|g| t!("trips-gate", gate = g.clone())));
        facts.extend(
            s.platform
                .as_ref()
                .map(|p| t!("trips-platform", platform = p.clone())),
        );
        facts.extend(
            s.seat
                .as_ref()
                .map(|x| t!("trips-seat-short", seat = x.clone())),
        );
        facts.extend(
            s.boarding
                .as_ref()
                .map(|w| t!("trips-boarding-at", time = moment(w, s.start.as_ref()))),
        );
        facts.extend(s.check_in.as_ref().filter(|_| s.kind.travels()).map(|w| {
            t!(
                "trips-check-in-opens-at",
                time = moment(w, s.start.as_ref())
            )
        }));
        let mut who: Vec<String> = Vec::new();
        who.extend(s.provider.clone().filter(|p| Some(p) != s.name.as_ref()));
        who.extend(s.passenger.clone());
        div()
            .id(SharedString::from(format!("summary-segment-{id}")))
            .debug_selector({
                let id = id.clone();
                move || format!("summary-segment-{id}")
            })
            .px_3()
            .flex()
            .gap_3()
            .on_mouse_down(MouseButton::Right, {
                let (trip, segment_key) = (trip.to_owned(), segment_key.clone());
                cx.listener(move |this, _: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    this.handle(
                        Action::SegmentMenu(trip.clone(), segment_key.clone()),
                        w,
                        cx,
                    )
                })
            })
            // When: its day, and its time under it.
            .child(
                div()
                    .w(px(96.))
                    .flex_shrink_0()
                    .py_2()
                    .flex()
                    .flex_col()
                    .items_end()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if current { c.accent } else { c.text }))
                            .child(day),
                    )
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(time),
                    ),
            )
            // The timeline: its icon on a line down to the next.
            .child(
                div()
                    .w(px(24.))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(div().w(px(2.)).h(px(8.)).bg(rgb(c.border)))
                    .child(
                        div()
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(if current { c.soft } else { c.raised }))
                            .border_1()
                            .border_color(rgb(if current { c.accent } else { c.border }))
                            .child(icon_el(
                                s.kind.icon(),
                                13.,
                                if cancelled { c.muted } else { c.accent },
                            )),
                    )
                    .when(!last, |d| {
                        d.child(div().w(px(2.)).flex_1().bg(rgb(c.border)))
                    }),
            )
            // What it says.
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .py_2()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id(SharedString::from(format!("summary-segment-title-{id}")))
                                    .debug_selector({
                                        let id = id.clone();
                                        move || format!("summary-segment-title-{id}")
                                    })
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .when(cancelled, |d| d.line_through())
                                    .child(s.title()),
                            )
                            .child(tag(s.kind.label(), c))
                            .when(cancelled, |d| d.child(tag(t!("trips-cancelled"), c)))
                            .when(s.source == trips::Source::Markup, |d| {
                                d.child(tag(t!("summary-from-sender"), c))
                            }),
                    )
                    .when(!who.is_empty(), |d| {
                        d.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(who.join(" · ")),
                        )
                    })
                    .child(
                        div()
                            .id(SharedString::from(format!("summary-segment-times-{id}")))
                            .debug_selector({
                                let id = id.clone();
                                move || format!("summary-segment-times-{id}")
                            })
                            .text_size(c.ts(12.))
                            .child(times_line(s)),
                    )
                    .when(!facts.is_empty(), |d| {
                        d.child(
                            div()
                                .id(SharedString::from(format!("summary-segment-facts-{id}")))
                                .debug_selector({
                                    let id = id.clone();
                                    move || format!("summary-segment-facts-{id}")
                                })
                                .flex()
                                .flex_wrap()
                                .gap_1()
                                .children(facts.into_iter().map(|f| fact(f, c))),
                        )
                    })
                    .when_some(s.address.clone().filter(|_| !s.kind.travels()), |d, a| {
                        d.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(a),
                        )
                    })
                    .child(
                        div()
                            .pt(px(2.))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .when_some(s.confirmation.clone(), |d, code| {
                                d.child(
                                    div()
                                        .id(SharedString::from(format!(
                                            "summary-segment-code-{id}"
                                        )))
                                        .debug_selector({
                                            let id = id.clone();
                                            move || format!("summary-segment-code-{id}")
                                        })
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .cursor_pointer()
                                        .text_size(c.ts(12.))
                                        .hover(|s| s.opacity(0.75))
                                        .child(icon_el("ticket", 12., c.muted))
                                        .child(
                                            div()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(code.clone()),
                                        )
                                        .tooltip(|w, cx| {
                                            Tooltip::new(t!("trips-copy-confirmation-code"))
                                                .build(w, cx)
                                        })
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            this.handle(Action::CopyText(code.clone()), w, cx);
                                            this.notice(t!("trips-copied-confirmation"), false, cx);
                                        })),
                                )
                            })
                            .when(!cancelled, |d| {
                                d.child(self.summary_link(
                                    &format!("summary-segment-calendar-{id}"),
                                    if in_calendar {
                                        t!("trips-in-calendar")
                                    } else {
                                        t!("trips-add-to-calendar")
                                    },
                                    Action::AddTripToCalendar(
                                        trip.to_owned(),
                                        Some(segment_key.clone()),
                                    ),
                                    cx,
                                ))
                            })
                            .when_some(s.check_in_url.clone().filter(|_| !cancelled), |d, url| {
                                d.child(self.summary_link(
                                    &format!("summary-segment-check-in-{id}"),
                                    t!("trips-check-in-online"),
                                    Action::OpenUrl(url),
                                    cx,
                                ))
                            })
                            .child(self.summary_link(
                                &format!("summary-segment-email-{id}"),
                                &if b.emails.len() > 1 {
                                    t!("trips-open-email-of", count = b.emails.len())
                                } else {
                                    t!("trips-open-email").to_owned()
                                },
                                open_email(b),
                                cx,
                            )),
                    ),
            )
            .into_any_element()
    }
}

/// A small label of a booking's fact ("Gate F12").
fn fact(text: String, c: Colors) -> Div {
    div()
        .text_size(c.ts(11.))
        .px_1()
        .rounded(px(radius_xs()))
        .bg(rgb(c.soft))
        .child(text)
}

/// A moment beside a booking's start: its time on the same day, else its
/// day and time.
fn moment(w: &When, start: Option<&When>) -> String {
    match (w.time(), start) {
        (Some(_), Some(s)) if s.day() == w.day() => w.local.local(t!("dates-time")),
        (Some(_), _) => format!(
            "{} {}",
            w.day().local(t!("dates-weekday-month-day")),
            w.local.local(t!("dates-time"))
        ),
        (None, _) => w.day().local(t!("dates-weekday-month-day")),
    }
}

/// When a booking starts and ends, as its row says: "Departs 8:30 AM ·
/// Arrives 5:05 PM", "Check-in Fri, Mar 19 3:00 PM · Check-out Sun, Mar 21
/// 11:00 AM".
fn times_line(s: &Segment) -> String {
    let start = s.start.map(|w| moment(&w, None));
    let end = s.end.map(|w| moment(&w, s.start.as_ref()));
    let mut parts: Vec<String> = Vec::new();
    match s.kind {
        Kind::Hotel => {
            parts.extend(start.map(|t| t!("trips-check-in-at", time = t)));
            parts.extend(end.map(|t| t!("trips-check-out-at", time = t)));
        }
        Kind::Car => {
            parts.extend(start.map(|t| t!("trips-pick-up-at", time = t)));
            parts.extend(end.map(|t| t!("trips-drop-off-at", time = t)));
        }
        _ => {
            parts.extend(
                s.start
                    .filter(|w| !w.date_only)
                    .map(|w| t!("trips-departs-at", time = w.local.local(t!("dates-time")))),
            );
            parts.extend(end.map(|t| t!("trips-arrives-at", time = t)));
        }
    }
    parts.join(" · ")
}

/// What's next in a trip, as its widget row says it: "UA 1234 · SFO → JFK
/// · Mon, Mar 15 8:30 AM · Gate F12".
fn next_line(s: &Segment) -> String {
    let mut parts = vec![s.title()];
    parts.extend(s.when_label());
    parts.extend(s.gate.as_ref().map(|g| t!("trips-gate", gate = g.clone())));
    parts.join(" · ")
}

/// Opens a booking's newest email.
fn open_email(b: &Booked) -> Action {
    let s = b.newest();
    Action::OpenSummaryMail(s.account.clone(), s.mailbox.clone(), s.mail_id.clone())
}
