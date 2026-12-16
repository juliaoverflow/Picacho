//! Search Everything (`manage::everywhere`): mail, attachments, events,
//! tasks, contacts and notes found by one query, ranked together, in a
//! view of its own (`AppView::Search`) and among the command palette's
//! results. Each result shows where it's from and its text around the
//! words found; choosing it opens it where it lives.
use super::calendar_views::{AppView, CalAction};
use super::*;
use crate::manage::everywhere::{self as found, Found, Hit, Kind, Marked, Target};
use std::rc::Rc;
use std::time::Duration;

/// How long typing pauses before searching.
const PAUSE: Duration = Duration::from_millis(200);
/// The most results of each kind the view lists.
const PER_KIND: usize = 50;
/// The most results listed at once.
const MOST_SHOWN: usize = 150;

pub(super) struct EverywhereView {
    pub(super) input: Entity<InputState>,
    /// Only results of this kind.
    pub(super) kind: Option<Kind>,
    pub(super) found: Option<Rc<Found>>,
    pub(super) busy: bool,
    generation: u64,
}

impl EverywhereView {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            input: input(t!("everywhere-placeholder"), false, window, cx),
            kind: None,
            found: None,
            busy: false,
            generation: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum EverywhereAction {
    /// Opens the view, searching for this (or what was typed last).
    Show(Option<String>),
    /// Lists only one kind of result, or every kind.
    Kind(Option<Kind>),
    /// Opens result `i` of those listed.
    Open(usize),
}

/// What a kind of result is called, beside it and on its chip.
pub(super) fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Mail => t!("everywhere-kind-mail"),
        Kind::Attachment => t!("everywhere-kind-attachment"),
        Kind::Event => t!("everywhere-kind-event"),
        Kind::Task => t!("everywhere-kind-task"),
        Kind::Contact => t!("everywhere-kind-contact"),
        Kind::Note => t!("everywhere-kind-note"),
    }
}

pub(super) fn kind_icon(kind: Kind) -> &'static str {
    match kind {
        Kind::Mail => "mail",
        Kind::Attachment => "paperclip",
        Kind::Event => "calendar",
        Kind::Task => "tasks",
        Kind::Contact => "contact",
        Kind::Note => "sticky-note",
    }
}

/// `m`'s text, its found words bold in `color`.
pub(super) fn marked_text(m: &Marked, color: u32) -> StyledText {
    let style = HighlightStyle {
        color: Some(rgb(color).into()),
        font_weight: Some(FontWeight::BOLD),
        ..Default::default()
    };
    StyledText::new(SharedString::from(m.text.clone())).with_highlights(
        m.marks
            .iter()
            .filter(|r| {
                r.end <= m.text.len()
                    && m.text.is_char_boundary(r.start)
                    && m.text.is_char_boundary(r.end)
            })
            .map(|r| (r.clone(), style))
            .collect::<Vec<_>>(),
    )
}

/// When a result happens or was sent, as its row says it.
fn when_text(hit: &Hit) -> String {
    if hit.when <= 0 {
        return String::new();
    }
    let Some(at) = chrono::DateTime::from_timestamp(hit.when, 0) else {
        return String::new();
    };
    if hit.all_day {
        return at.date_naive().local(t!("dates-month-day-year"));
    }
    let local = at.with_timezone(&chrono::Local);
    match hit.kind {
        Kind::Event | Kind::Task => local.local(t!("dates-weekday-month-day-year-time")),
        _ => local.local(t!("dates-month-day-year")),
    }
}

impl MailApp {
    /// The accounts whose mail is searched: the workspace's.
    pub(super) fn everywhere_accounts(&self) -> HashSet<String> {
        self.workspace_accounts()
            .into_iter()
            .map(|a| a.id)
            .collect()
    }

    pub(super) fn everywhere_action(
        &mut self,
        action: EverywhereAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            EverywhereAction::Show(query) => {
                let open = CalAction::Open(AppView::Search);
                if self.mobile.on {
                    self.mobile_push(Action::Calendar(open), w, cx);
                } else {
                    self.cal_action(open, w, cx);
                }
                if let Some(q) = query {
                    Self::set(&self.everywhere.input, q, w, cx);
                }
                self.everywhere.input.update(cx, |s, cx| s.focus(w, cx));
                self.search_everything(cx);
            }
            EverywhereAction::Kind(kind) => self.everywhere.kind = kind,
            EverywhereAction::Open(i) => {
                let hit = self.everywhere_shown().get(i).map(|h| h.target.clone());
                if let Some(target) = hit {
                    self.open_found(target, w, cx);
                }
            }
        }
        cx.notify();
    }

    /// The field changed: searched again once typing pauses.
    pub(super) fn everywhere_input(
        &mut self,
        event: &InputEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.search_everything(cx),
            InputEvent::PressEnter { .. } if !self.everywhere_shown().is_empty() => {
                self.everywhere_action(EverywhereAction::Open(0), w, cx);
            }
            _ => {}
        }
    }

    /// Searches for what's typed in the view, after a pause; what an
    /// earlier search finds after a later one started is dropped.
    fn search_everything(&mut self, cx: &mut Context<Self>) {
        self.everywhere.generation += 1;
        let generation = self.everywhere.generation;
        let query = Self::value(&self.everywhere.input, cx);
        if query.trim().is_empty() {
            self.everywhere.found = None;
            self.everywhere.busy = false;
            cx.notify();
            return;
        }
        self.everywhere.busy = true;
        let backend = self.backend.clone();
        let accounts = self.everywhere_accounts();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let stale = this
                .update(cx, |this, _| this.everywhere.generation != generation)
                .unwrap_or(true);
            if stale {
                return;
            }
            let result = cx
                .background_executor()
                .spawn(async move {
                    let mut scope = found::Scope::new(PER_KIND);
                    scope.accounts = Some(accounts);
                    found::search(&backend, &query, &scope)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.everywhere.generation != generation {
                    return;
                }
                this.everywhere.busy = false;
                match result {
                    Ok(f) => this.everywhere.found = Some(Rc::new(f)),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The results listed: every kind's, or the one chosen's, best first.
    fn everywhere_shown(&self) -> Vec<&Hit> {
        let Some(found) = &self.everywhere.found else {
            return Vec::new();
        };
        found
            .hits
            .iter()
            .filter(|h| self.everywhere.kind.is_none_or(|k| h.kind == k))
            .take(MOST_SHOWN)
            .collect()
    }

    /// Opens a result (or what a note links to) where it lives.
    pub(super) fn open_found(&mut self, target: Target, w: &mut Window, cx: &mut Context<Self>) {
        match target {
            Target::Message {
                account,
                id,
                mailbox,
            } => {
                self.modal = None;
                self.open_notified(
                    crate::display::notify::Target {
                        account,
                        mailbox,
                        message: Some(id),
                        messages: Vec::new(),
                        action: None,
                        join: None,
                        link: None,
                        reminder: None,
                    },
                    w,
                    cx,
                );
            }
            Target::Attachment { mail, index } => {
                self.open_attachment_preview(crate::manage::attachments::Item { mail, index }, cx);
            }
            Target::Event {
                uid,
                start,
                all_day,
                occurrence,
            } => {
                let day = chrono::DateTime::from_timestamp(start, 0).map(|d| {
                    if all_day {
                        d.date_naive()
                    } else {
                        d.with_timezone(&chrono::Local).date_naive()
                    }
                });
                if let Some(day) = day {
                    self.open_reminded(
                        crate::display::notify::Reminded::Event {
                            uid,
                            day,
                            occurrence,
                        },
                        w,
                        cx,
                    );
                }
            }
            Target::Task { uid } => {
                self.open_reminded(crate::display::notify::Reminded::Task { uid }, w, cx);
            }
            Target::Contact { uid } => {
                let open = CalAction::Open(AppView::Contacts);
                if self.mobile.on {
                    self.mobile_push(Action::Calendar(open), w, cx);
                } else if self.app_view != Some(AppView::Contacts) {
                    self.cal_action(open, w, cx);
                }
                self.handle(Action::EditContact(uid), w, cx);
            }
            Target::Note { notebook, uid } => {
                self.notes_action(notes::NoteAction::Open(notebook, uid), w, cx);
            }
        }
        cx.notify();
    }

    /// A result's row: its kind's icon, its title and where it's from, and
    /// its text around the words found. `compact` leaves the text out.
    pub(super) fn found_row(
        &self,
        id: String,
        hit: &Hit,
        action: Action,
        compact: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.clone();
        let when = when_text(hit);
        let title = if hit.title.text.trim().is_empty() {
            Marked {
                text: t!("notes-untitled").to_owned(),
                marks: Vec::new(),
            }
        } else {
            hit.title.clone()
        };
        let mut meta = vec![kind_label(hit.kind).to_owned()];
        if !hit.detail.is_empty() {
            meta.push(hit.detail.clone());
        }
        if !when.is_empty() {
            meta.push(when);
        }
        let label = format!("{} · {}", title.text, meta.join(" · "));
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::ListItem)
            .aria_label(label)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .px_2()
            .py(px(if compact { 4. } else { 8. }))
            .min_h(px(if self.mobile.on { mobile::TOUCH } else { 30. }))
            .flex()
            .items_start()
            .gap_3()
            .rounded(px(radius_md()))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.raised)))
            .child(
                div()
                    .pt(px(2.))
                    .child(icon_el(kind_icon(hit.kind), 15., c.muted)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(c.ts(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(marked_text(&title, c.accent)),
                    )
                    .child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(meta.join(" · ")),
                    )
                    .when(!compact && !hit.snippet.text.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(c.ts(12.5))
                                .text_color(rgb(c.muted))
                                .line_clamp(2)
                                .child(marked_text(&hit.snippet, c.text)),
                        )
                    }),
            )
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }

    /// The view: the field, a chip for each kind found, and the results.
    pub(super) fn everywhere_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let query = Self::value(&self.everywhere.input, cx);
        let field_row = div()
            .id("everywhere-search")
            .debug_selector(|| "everywhere-search".into())
            .flex()
            .items_center()
            .gap_2()
            .child(icon_el("search", 15., c.muted))
            .child(div().flex_1().min_w_0().child(field(
                Input::new(&self.everywhere.input),
                c,
                false,
            )));
        let chip = |id: String, label: String, on: bool, action: EverywhereAction| {
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::Button)
                .aria_label(label.clone())
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .px_3()
                .h(px(if self.mobile.on { 34. } else { 26. }))
                .flex()
                .items_center()
                .rounded_full()
                .cursor_pointer()
                .text_size(c.ts(12.))
                .bg(rgb(if on { c.soft } else { c.bg }))
                .text_color(rgb(if on { c.accent } else { c.muted }))
                .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                .hover(move |s| s.text_color(rgb(c.text)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Everywhere(action.clone()), w, cx)
                }))
        };
        let mut page = div().flex().flex_col().gap_4().child(field_row);
        let Some(found) = self
            .everywhere
            .found
            .as_ref()
            .filter(|_| !query.trim().is_empty())
        else {
            return page
                .child(
                    div()
                        .id("everywhere-hint")
                        .debug_selector(|| "everywhere-hint".into())
                        .py_6()
                        .text_size(c.ts(13.))
                        .text_color(rgb(c.muted))
                        .child(if self.everywhere.busy {
                            t!("everywhere-searching")
                        } else {
                            t!("everywhere-hint")
                        }),
                )
                .into_any_element();
        };
        let mut chips = div().flex().flex_wrap().gap_1().child(chip(
            "everywhere-kind-all".into(),
            t!("everywhere-all", count = found.total()),
            self.everywhere.kind.is_none(),
            EverywhereAction::Kind(None),
        ));
        for kind in Kind::ALL {
            let n = found.count(kind);
            if n == 0 {
                continue;
            }
            chips = chips.child(chip(
                format!("everywhere-kind-{}", kind_icon(kind)),
                format!("{} {n}", kind_label(kind)),
                self.everywhere.kind == Some(kind),
                EverywhereAction::Kind(Some(kind)),
            ));
        }
        page = page.child(chips);
        let shown = self.everywhere_shown();
        if shown.is_empty() {
            return page
                .child(
                    div()
                        .id("everywhere-empty")
                        .debug_selector(|| "everywhere-empty".into())
                        .py_6()
                        .text_size(c.ts(13.))
                        .text_color(rgb(c.muted))
                        .child(if self.everywhere.busy {
                            t!("everywhere-searching")
                        } else {
                            t!("everywhere-nothing-found")
                        }),
                )
                .into_any_element();
        }
        let mut list = div()
            .id("everywhere-results")
            .debug_selector(|| "everywhere-results".into())
            .role(Role::List)
            .aria_label(t!("everywhere-results"))
            .flex()
            .flex_col()
            .gap_1();
        for (i, hit) in shown.into_iter().enumerate() {
            list = list.child(self.found_row(
                format!("everywhere-result-{i}"),
                hit,
                Action::Everywhere(EverywhereAction::Open(i)),
                false,
                cx,
            ));
        }
        page.child(list).into_any_element()
    }
}
