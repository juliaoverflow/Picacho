//! Insert Available Times: your free times from the calendar, written
//! into the message where the caret is (a bulleted list in a formatted
//! message, lines in a plain one, HTML in hand-written HTML), for someone
//! to pick one. Opened from the More menu and the slash menu.
//!
//! The times are what `Backend::free_times` finds in the calendars kept
//! here (each read again first where it wasn't read in the last ten
//! minutes, `refresh_stale_calendars`; one out of reach as last read),
//! within the working hours (Settings → Calendar), from an hour from
//! now: as long as the meeting chosen, within the days chosen. They're
//! written in this computer's zone and, where one is given (the calendar's
//! second zone at first), in the other person's too
//! (`scheduling::available_text`), in the language chosen for outgoing
//! mail. Looking runs off the window's thread; an answer to an older look
//! (other choices since) is dropped.
use super::*;
use crate::manage::backend::scheduling as sched;

/// The meeting lengths offered, in seconds.
pub(super) const LENGTHS: [i64; 5] = [15 * 60, 30 * 60, 45 * 60, 60 * 60, 90 * 60];
/// How far ahead times are offered, in days.
pub(super) const SPANS: [i64; 3] = [3, 7, 14];
/// No time sooner than this from now is offered: nobody reads mail and
/// meets within minutes.
const LEAD: i64 = 3600;
/// How many lines of the list the panel shows before "…".
const PREVIEW_LINES: usize = 8;

/// The panel, while it's open.
pub(super) struct AvailablePanel {
    pub(super) length: i64,
    pub(super) days: i64,
    /// The other zone the times are written in too (a city or zone).
    pub(super) also: Entity<InputState>,
    /// The free times for these choices; `None` while looking.
    pub(super) found: Option<Vec<(i64, i64)>>,
    pub(super) error: Option<String>,
    /// Which look is the latest.
    lookup: u64,
    /// Booking links to share instead (`booking_links::shareable`): the
    /// service's name and the link.
    pub(super) links: Vec<(String, crate::manage::backend::booking_links::BookingLink)>,
    /// The other zone's field: typing redraws the list, Enter inserts it.
    _typed: Subscription,
}

impl Composer {
    /// Opens Insert Available Times (looked up at once), or closes it.
    pub(in crate::display::ui) fn toggle_available(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.available.take().is_some() {
            cx.notify();
            return;
        }
        // The calendar's second zone, offered at first.
        let second = self
            .backend
            .store
            .preference(sched::SECOND_ZONE)
            .unwrap_or_default();
        let also = cx
            .new(|cx| InputState::new(window, cx).placeholder(t!("composer-available-zone-hint")));
        if !second.is_empty() {
            also.update(cx, |s, cx| s.set_text(second, window, cx));
        }
        let typed = cx.subscribe_in(&also, window, |this, _, event, w, cx| match event {
            InputEvent::PressEnter { .. } => this.insert_available(w, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        let links = crate::manage::backend::booking_links::shareable(
            &crate::manage::backend::booking_links::kept(&self.backend.store),
        );
        self.available = Some(AvailablePanel {
            length: LENGTHS[1],
            days: SPANS[1],
            also,
            found: None,
            error: None,
            lookup: 0,
            links,
            _typed: typed,
        });
        self.look_available(cx);
    }

    /// Looks for the free times the panel's choices ask for.
    fn look_available(&mut self, cx: &mut Context<Self>) {
        let has_calendar = !self.backend.calendar_list().is_empty();
        let Some(panel) = self.available.as_mut() else {
            return;
        };
        panel.lookup += 1;
        panel.found = None;
        panel.error = None;
        if !has_calendar {
            panel.error = Some(t!("composer-available-no-calendar").into());
            cx.notify();
            return;
        }
        let (lookup, length, days) = (panel.lookup, panel.length, panel.days);
        let backend = self.backend.clone();
        let now = chrono::Utc::now().timestamp() + LEAD;
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        // As the calendars say now, not as last read.
                        backend.refresh_stale_calendars(sched::STALE);
                        backend.free_times(now, days, length)
                    }))
                    .ok()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = this.available.as_mut().filter(|p| p.lookup == lookup) {
                    match found {
                        Some(found) => panel.found = Some(found),
                        None => {
                            panel.error =
                                Some(t!("ui-something-went-wrong-while-doing-this").into())
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// The other zone typed: `Ok(None)` for none, `Err` for one not known.
    fn available_also(&self, cx: &App) -> Result<Option<chrono_tz::Tz>, ()> {
        let Some(panel) = &self.available else {
            return Ok(None);
        };
        let typed = panel.also.read(cx).value().to_string();
        if typed.trim().is_empty() {
            return Ok(None);
        }
        sched::find_zone(&typed).map(Some).ok_or(())
    }

    /// Writes the free times found into the message, where the caret is.
    fn insert_available(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(found) = self.available.as_ref().and_then(|p| p.found.clone()) else {
            return;
        };
        let also = match self.available_also(cx) {
            Ok(also) => also,
            // The panel says it isn't a zone it knows, under the field.
            Err(()) => {
                cx.notify();
                return;
            }
        };
        let text = sched::available_text(&found, sched::here(), also);
        if text.days == 0 {
            return;
        }
        self.available = None;
        if self.editing_source() {
            let html = rhtml::to_html(&rhtml::from_markdown(&text.markdown, ""));
            return self.type_at_caret(&html, window, cx);
        }
        if !self.draft.formatted {
            let lead = if self.caret_at_line_start(window, cx) {
                ""
            } else {
                "\n"
            };
            return self.type_at_caret(&format!("{lead}{}\n", text.plain), window, cx);
        }
        self.preview = false;
        let fragment = rhtml::from_markdown(&text.markdown, "");
        self.rich.update(cx, |r, cx| {
            r.insert_doc(&fragment, Some(window), cx);
            r.focus(window, cx);
        });
    }

    /// Writes booking link `i` of the panel into the message, where the
    /// caret is: its title linked, or in plain text the title and address.
    fn insert_booking_link(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, link)) = self
            .available
            .as_ref()
            .and_then(|p| p.links.get(i).cloned())
        else {
            return;
        };
        self.available = None;
        let title = if link.title.trim().is_empty() {
            link.url.clone()
        } else {
            link.title.clone()
        };
        let markdown = format!(
            "[{}](<{}>)",
            title.replace(['[', ']'], ""),
            link.url.replace(['<', '>'], "")
        );
        if self.editing_source() {
            let html = rhtml::to_html(&rhtml::from_markdown(&markdown, ""));
            return self.type_at_caret(&html, window, cx);
        }
        if !self.draft.formatted {
            let lead = if self.caret_at_line_start(window, cx) {
                ""
            } else {
                "\n"
            };
            return self.type_at_caret(&format!("{lead}{title}: {}\n", link.url), window, cx);
        }
        self.preview = false;
        let fragment = rhtml::from_markdown(&markdown, "");
        self.rich.update(cx, |r, cx| {
            r.insert_doc(&fragment, Some(window), cx);
            r.focus(window, cx);
        });
    }

    /// Whether the plain text editor's caret starts a line.
    fn caret_at_line_start(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let (text, range) = self.selection(window, cx);
        range.start == 0 || text.as_bytes().get(range.start - 1) == Some(&b'\n')
    }

    /// The panel: the meeting's length, how far ahead, the other zone, the
    /// list as it will be written, and Insert.
    pub(super) fn available_panel(&mut self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors;
        let mobile = self.mobile;
        let also = self.available_also(cx);
        let panel = self.available.as_ref()?;
        let pill = |id: String, label: String, on: bool| {
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .role(Role::RadioButton)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .aria_label(label.clone())
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .h(px(if mobile {
                    super::super::mobile::TOUCH
                } else {
                    28.
                }))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .text_size(px(12.))
                .border_1()
                .border_color(rgb(if on { c.accent } else { c.border }))
                .bg(rgb(if on { c.accent } else { c.surface }))
                .text_color(rgb(if on { c.on_accent } else { c.text }))
                .child(label)
        };
        let label = |text: &str| {
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let mut lengths = div()
            .id("available-lengths")
            .role(Role::RadioGroup)
            .aria_label(t!("composer-available-length"))
            .flex()
            .flex_wrap()
            .gap_1();
        for length in LENGTHS {
            lengths = lengths.child(
                pill(
                    format!("available-length-{}", length / 60),
                    t!("composer-available-minutes", minutes = length / 60),
                    panel.length == length,
                )
                .on_click(cx.listener(move |t, _, _, cx| {
                    if let Some(p) = t.available.as_mut() {
                        p.length = length;
                    }
                    t.look_available(cx);
                })),
            );
        }
        let mut spans = div()
            .id("available-spans")
            .role(Role::RadioGroup)
            .aria_label(t!("composer-available-within"))
            .flex()
            .flex_wrap()
            .gap_1();
        for days in SPANS {
            spans = spans.child(
                pill(
                    format!("available-days-{days}"),
                    t!("composer-available-days", days = days),
                    panel.days == days,
                )
                .on_click(cx.listener(move |t, _, _, cx| {
                    if let Some(p) = t.available.as_mut() {
                        p.days = days;
                    }
                    t.look_available(cx);
                })),
            );
        }
        // The list as it will be written.
        let preview: Stateful<Div> = match (&panel.found, &panel.error) {
            (_, Some(e)) => div()
                .id("available-error")
                .debug_selector(|| "available-error".into())
                .text_size(px(12.))
                .text_color(rgb(c.danger))
                .child(e.clone()),
            (None, None) => div()
                .id("available-looking")
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(t!("composer-available-looking")),
            (Some(found), None) if found.is_empty() => div()
                .id("available-none")
                .debug_selector(|| "available-none".into())
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(t!("composer-available-none")),
            (Some(found), None) => {
                let text = sched::available_text(found, sched::here(), also.ok().flatten());
                let lines: Vec<&str> = text.plain.lines().collect();
                let more = lines.len() > PREVIEW_LINES;
                div()
                    .id("available-preview")
                    .debug_selector(|| "available-preview".into())
                    .p_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.surface))
                    .border_1()
                    .border_color(rgb(c.border))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(px(12.))
                    .children(
                        lines
                            .iter()
                            .take(PREVIEW_LINES)
                            .map(|l| div().truncate().child((*l).to_owned())),
                    )
                    .when(more, |d| d.child(div().text_color(rgb(c.muted)).child("…")))
            }
        };
        let can_insert = panel.found.as_ref().is_some_and(|f| !f.is_empty()) && also.is_ok();
        let links = (!panel.links.is_empty()).then(|| {
            let mut row = div()
                .id("available-booking-links")
                .debug_selector(|| "available-booking-links".into())
                .flex()
                .flex_wrap()
                .gap_1();
            for (i, (service, link)) in panel.links.iter().enumerate() {
                let label = if link.title.trim().is_empty() {
                    service.clone()
                } else {
                    link.title.clone()
                };
                let id = format!("available-booking-{i}");
                row = row.child(
                    div()
                        .id(SharedString::from(id.clone()))
                        .debug_selector(move || id)
                        .role(Role::Button)
                        .aria_label(t!("meetings-booking-insert", title = label.as_str()))
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                        .h(px(if mobile {
                            super::super::mobile::TOUCH
                        } else {
                            28.
                        }))
                        .px_2()
                        .flex()
                        .items_center()
                        .gap_1()
                        .rounded(px(radius_sm()))
                        .cursor_pointer()
                        .text_size(px(12.))
                        .border_1()
                        .border_color(rgb(c.border))
                        .bg(rgb(c.surface))
                        .text_color(rgb(c.text))
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .child(icon_el("link", 12., c.muted))
                        .child(label)
                        .on_click(cx.listener(move |t, _, w, cx| t.insert_booking_link(i, w, cx))),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(label(t!("meetings-booking-links")))
                .child(row)
        });
        let zone_note = match &also {
            Err(()) => Some((
                t!("calendar-views-second-zone-unknown").to_owned(),
                c.danger,
            )),
            Ok(Some(z)) => {
                let now = chrono::Utc::now().timestamp();
                Some((
                    format!(
                        "{} ({}, {})",
                        sched::zone_city(Some(*z)),
                        sched::abbreviation(now, Some(*z)),
                        sched::utc_offset(sched::offset_at(now, Some(*z)))
                    ),
                    c.muted,
                ))
            }
            Ok(None) => None,
        };
        Some(
            self.popup("available-panel", 440., cx, |t, cx| {
                t.available = None;
                cx.notify();
            })
            .p_3()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("calendar", 15., c.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("composer-available-title")),
                    )
                    .child(self.icon_button(
                        "available-close",
                        "close",
                        t!("composer-available-close"),
                        false,
                        cx,
                        |t, _, cx| {
                            t.available = None;
                            cx.notify();
                        },
                    )),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("composer-available-explained")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("composer-available-length")))
                    .child(lengths),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("composer-available-within")))
                    .child(spans),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("composer-available-also-in")))
                    .child(
                        div()
                            .id("available-zone")
                            .debug_selector(|| "available-zone".into())
                            .child(Input::new(&panel.also)),
                    )
                    .children(zone_note.map(|(text, color)| {
                        div().text_size(px(11.)).text_color(rgb(color)).child(text)
                    })),
            )
            .child(preview)
            .children(links)
            .child(
                div().flex().justify_end().child(
                    div()
                        .id("available-insert")
                        .debug_selector(|| "available-insert".into())
                        .role(Role::Button)
                        .aria_label(t!("composer-available-insert"))
                        .focusable()
                        .tab_stop(true)
                        .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                        .h(px(30.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded(px(radius_sm()))
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .bg(rgb(c.accent))
                        .text_color(rgb(c.on_accent))
                        .when(!can_insert, |d| d.opacity(0.5))
                        .when(can_insert, |d| {
                            d.cursor_pointer().hover(move |s| s.bg(rgb(c.accent_hover)))
                        })
                        .child(t!("composer-available-insert"))
                        .on_click(cx.listener(|t, _, w, cx| t.insert_available(w, cx))),
                ),
            ),
        )
    }
}

#[cfg(test)]
impl Composer {
    /// The panel's free times, as a look would have found them.
    pub(in crate::display::ui) fn available_found(&mut self, found: Vec<(i64, i64)>) {
        if let Some(p) = self.available.as_mut() {
            p.lookup += 1;
            p.found = Some(found);
            p.error = None;
        }
    }
    pub(in crate::display::ui) fn available_open(&self) -> bool {
        self.available.is_some()
    }
    pub(in crate::display::ui) fn insert_available_now(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert_available(window, cx);
    }
}
