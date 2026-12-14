//! Labels' colors in the window (see `manage::label_colors`): the message
//! list's rows tinted and striped with their first colored label's color
//! and showing their labels as chips (the cards, the table's Labels column
//! and a phone's rows), the reader's chips in their colors, the colors
//! offered for a label (its chip's menu, the label picker's dots), and
//! Settings → Rules & Layout → Labels, where colors are chosen (the
//! palette's or any typed as hex), ordered and taken away.
use super::*;
use crate::manage::label_colors::{self as lc, MAX_LABELS, PALETTE, Refused};
use std::borrow::Cow;
use std::cell::Cell;

/// The most chips a card shows for its labels; the rest are counted.
pub(super) const ROW_CHIPS: usize = 3;
/// The most labels found in the mail that Settings offers to color.
const KNOWN_SHOWN: usize = 60;
/// The most labels kept of those found in the mail.
const KNOWN_KEPT: usize = 2000;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum LabelAction {
    /// Rows of messages with a colored label take its color, or don't.
    ToggleTintRows,
    /// Rows show their messages' labels, or don't.
    ToggleShowInList,
    /// Gives a label (as shown) a color.
    SetColor(String, u32),
    /// Takes a label's color away.
    RemoveColor(String),
    /// Moves a colored label one place earlier (-1) or later (1).
    Shift(String, isize),
    /// Lists the colors for a label (as shown), at the pointer.
    ColorMenu(String),
    /// Opens Settings' color editor for a label, or closes it.
    Edit(Option<String>),
    /// Gives the label being edited the color typed as hex.
    ApplyCustom,
    /// Colors the label typed in Settings, with the next unused color.
    AddTyped,
    /// Opens Settings at the color editor for a label (as shown).
    Customize(String),
    /// Opens Settings at its labels.
    OpenSettings,
}

/// What Settings scrolls to once drawn, when opened from a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reveal {
    /// The Labels card.
    Group,
    /// The color editor.
    Editor,
}

/// Settings' state for labels' colors.
pub(super) struct LabelUi {
    /// A label to color.
    pub(super) name: Entity<InputState>,
    /// A color typed as hex, for the label being edited.
    pub(super) hex: Entity<InputState>,
    /// The label whose color is being chosen (as shown).
    pub(super) editing: Option<String>,
    /// Labels found on the accounts' mail (as shown), to offer colors for.
    pub(super) known: Vec<String>,
    loading: bool,
    /// Scrolls Settings to this once it's drawn (`reveal_anchor`).
    pub(super) reveal: Rc<Cell<Option<Reveal>>>,
}

impl LabelUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            name: input(t!("label-colors-label-name"), false, window, cx),
            hex: input("#3e63dd", false, window, cx),
            editing: None,
            known: Vec::new(),
            loading: false,
            reveal: Rc::default(),
        }
    }
}

/// A palette color's name.
pub(super) fn swatch_name(key: &str) -> &'static str {
    match key {
        "red" => t!("label-colors-red"),
        "orange" => t!("label-colors-orange"),
        "amber" => t!("label-colors-amber"),
        "lime" => t!("label-colors-lime"),
        "green" => t!("label-colors-green"),
        "teal" => t!("label-colors-teal"),
        "cyan" => t!("label-colors-cyan"),
        "blue" => t!("label-colors-blue"),
        "purple" => t!("label-colors-purple"),
        "pink" => t!("label-colors-pink"),
        "brown" => t!("label-colors-brown"),
        _ => t!("label-colors-gray"),
    }
}

/// A label's name as shown to people: Thunderbird's tags by their names
/// rather than their keywords (`$label1` is Important).
pub(super) fn label_name(label: &str) -> Cow<'_, str> {
    match lc::thunderbird_tag(label) {
        Some(0) => Cow::Borrowed(t!("label-colors-tag-important")),
        Some(1) => Cow::Borrowed(t!("label-colors-tag-work")),
        Some(2) => Cow::Borrowed(t!("label-colors-tag-personal")),
        Some(3) => Cow::Borrowed(t!("label-colors-tag-to-do")),
        Some(4) => Cow::Borrowed(t!("label-colors-tag-later")),
        _ => Cow::Borrowed(label),
    }
}

/// Why a label couldn't be colored, to show.
fn refusal(r: Refused) -> String {
    match r {
        Refused::Empty => t!("label-colors-type-a-label").to_owned(),
        Refused::TooLong => t!("label-colors-too-long").to_owned(),
        Refused::Control => t!("label-colors-bad-name").to_owned(),
        Refused::Full => t!("label-colors-full", count = MAX_LABELS),
    }
}

impl MailApp {
    /// Whether `account` is a Gmail account, whose labels are named in
    /// modified UTF-7.
    fn gmail_account(&self, account: &str) -> bool {
        self.accounts
            .iter()
            .any(|a| a.id == account && a.provider == Provider::Gmail)
    }

    /// One of `m`'s labels as shown (and as colored): Gmail's decoded.
    pub(super) fn shown_label<'a>(&self, account: &str, label: &'a str) -> Cow<'a, str> {
        // Only names with `&` are encoded; most aren't, so the account
        // isn't looked up for every row.
        if label.contains('&') && self.gmail_account(account) {
            Cow::Owned(crate::sync::transport::decode_name(label))
        } else {
            Cow::Borrowed(label)
        }
    }

    /// The color `m`'s row takes: its first colored label's, when rows
    /// are colored.
    pub(super) fn row_label_color(&self, m: &Mail) -> Option<u32> {
        if !self.labels.tint_rows || m.pending || m.labels().is_empty() {
            return None;
        }
        self.labels
            .first_color(m.labels().iter().map(|l| self.shown_label(&m.account, l)))
    }

    /// A row's background, and under the pointer: its label's tint where
    /// it has one, the selection's color when selected.
    pub(super) fn row_fill(&self, m: &Mail, highlighted: bool) -> (u32, u32) {
        let c = self.colors();
        if highlighted {
            return (c.soft, c.soft);
        }
        match self.row_label_color(m) {
            Some(color) => {
                // Stronger on dark rows, where a faint tint is lost.
                let t = if self.dark { 0.2 } else { 0.13 };
                (
                    theme::mix(c.surface, color, t),
                    theme::mix(c.bg, color, t + 0.07),
                )
            }
            None => (c.surface, c.bg),
        }
    }

    /// The stripe down the left edge of a row with a colored label, in its
    /// color. A watched conversation's stripe (`watch_stripe`) is drawn
    /// over it.
    pub(super) fn label_stripe(&self, m: &Mail) -> Option<Div> {
        let color = self.row_label_color(m)?;
        let selector = format!("label-stripe-{}", m.id);
        Some(
            div()
                .debug_selector(move || selector)
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(px(3.))
                .bg(rgb(color)),
        )
    }

    /// A label chip's colors: (background, text, dot). A colored label's
    /// chip is tinted with it and has a dot of it; others are plain.
    pub(super) fn chip_colors(&self, color: Option<u32>) -> (u32, u32, Option<u32>) {
        let c = self.colors();
        match color {
            Some(color) => (
                theme::mix(c.surface, color, if self.dark { 0.3 } else { 0.18 }),
                c.text,
                Some(color),
            ),
            None => (c.soft, c.muted, None),
        }
    }

    /// `m`'s labels for its row, as shown, colored ones first in their
    /// order, each with its color.
    fn row_label_list(&self, m: &Mail) -> Vec<(String, Option<u32>)> {
        let mut labels: Vec<(Option<usize>, String, Option<u32>)> = m
            .shown_labels()
            .map(|l| {
                let shown = self.shown_label(&m.account, l);
                let rank = self.labels.rank(&shown);
                let color = self.labels.color_of(&shown);
                (rank, label_name(&shown).into_owned(), color)
            })
            .collect();
        // Colored first, by rank; the rest as the server lists them.
        labels.sort_by_key(|(rank, ..)| rank.unwrap_or(usize::MAX));
        labels.into_iter().map(|(_, l, c)| (l, c)).collect()
    }

    /// A row's labels as chips, at most `limit` and then how many more
    /// (`usize::MAX`: as many as the table's cell holds); none where rows
    /// don't show labels.
    pub(super) fn row_labels(&self, m: &Mail, size: f32, limit: usize) -> Option<AnyElement> {
        // In a team inbox, where its conversation stands comes first.
        let team = self.team_chip(m, size);
        let shown = self.labels.show_in_list && m.shown_labels().next().is_some();
        if m.pending || (team.is_none() && !shown) {
            return None;
        }
        let labels = if shown {
            self.row_label_list(m)
        } else {
            Vec::new()
        };
        let more = labels.len().saturating_sub(limit);
        let selector = format!("row-labels-{}", m.id);
        let c = self.colors();
        let mut row = div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector)
            .flex_shrink_0()
            // Beside a subject, half the room at most; in the table's
            // Labels column (no limit), all of its cell.
            .when(limit != usize::MAX, |d| d.max_w(relative(0.5)))
            .min_w_0()
            .overflow_hidden()
            .flex()
            .items_center()
            .gap(px(4.))
            .children(team);
        for (name, color) in labels.into_iter().take(limit) {
            let (bg, fg, dot) = self.chip_colors(color);
            row = row.child(
                div()
                    .min_w(px(size * 2.))
                    .max_w(px(size * 11.))
                    .h(px(size + 6.))
                    .px(px(5.))
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .rounded(px(radius_xs()))
                    .bg(rgb(bg))
                    .text_size(px(size))
                    .text_color(rgb(fg))
                    .font_weight(FontWeight::MEDIUM)
                    .when_some(dot, |d, color| {
                        d.child(
                            div()
                                .size(px(size * 0.6))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(rgb(color)),
                        )
                    })
                    .child(div().min_w_0().truncate().child(name)),
            );
        }
        if more > 0 {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .text_size(px(size))
                    .text_color(rgb(c.muted))
                    .child(format!("+{more}")),
            );
        }
        Some(row.into_any_element())
    }

    /// What a screen reader says of a row's labels, if it has any.
    pub(super) fn spoken_labels(&self, m: &Mail) -> Option<String> {
        m.shown_labels().next()?;
        let names: Vec<String> = self.row_label_list(m).into_iter().map(|(l, _)| l).collect();
        Some(t!("label-colors-spoken", labels = names.join(", ")))
    }

    /// The colors offered for `label` (as shown): the palette's, the one
    /// it has checked; a color of one's own; taking its color away.
    pub(super) fn label_color_entries(&self, label: &str) -> Vec<Entry> {
        let current = self.labels.color_of(label);
        let mut entries: Vec<Entry> = PALETTE
            .iter()
            .map(|s| {
                swatched(
                    checked(
                        swatch_name(s.key),
                        current == Some(s.color),
                        Action::Labels(LabelAction::SetColor(label.to_owned(), s.color)),
                    ),
                    Some(s.color),
                )
            })
            .collect();
        entries.push(Entry::Separator);
        // A color not the palette's is checked as itself.
        if let Some(color) = current.filter(|c| !PALETTE.iter().any(|s| s.color == *c)) {
            entries.push(swatched(
                checked(
                    lc::hex(color),
                    true,
                    Action::Labels(LabelAction::SetColor(label.to_owned(), color)),
                ),
                Some(color),
            ));
        }
        entries.push(entry(
            t!("label-colors-custom-color"),
            "palette",
            Action::Labels(LabelAction::Customize(label.to_owned())),
        ));
        if current.is_some() {
            entries.push(entry(
                t!("label-colors-remove-color"),
                "close",
                Action::Labels(LabelAction::RemoveColor(label.to_owned())),
            ));
        }
        entries
    }

    pub(super) fn save_labels(&mut self, cx: &mut Context<Self>) {
        self.labels.save(&self.backend.store);
        cx.notify();
    }

    /// Opens Settings → Rules & Layout, where labels' colors are chosen.
    fn open_label_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.handle(Action::SettingsPage(Page::Organizing), w, cx);
        if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
            self.modal = Some(Modal::Settings);
            self.anim += 1;
        }
    }

    /// `label` as it was first colored, where it has a color ("work" is
    /// "Work"), else as given.
    fn canonical_label(&self, label: &str) -> String {
        match self.labels.rank(label) {
            Some(i) => self.labels.entries()[i].label.clone(),
            None => label.trim().to_owned(),
        }
    }

    /// Starts choosing `label`'s color in Settings, its hex filled in.
    fn edit_label(&mut self, label: Option<String>, w: &mut Window, cx: &mut Context<Self>) {
        let label = label.map(|l| self.canonical_label(&l));
        let hex = label
            .as_deref()
            .and_then(|l| self.labels.color_of(l))
            .map(lc::hex)
            .unwrap_or_default();
        Self::set(&self.label_ui.hex, hex, w, cx);
        self.label_ui.editing = label;
    }

    /// Gives `label` `color`, saying why not where it can't have one.
    fn color_label(&mut self, label: &str, color: u32, cx: &mut Context<Self>) -> bool {
        match self.labels.set(label, color) {
            Ok(changed) => {
                if changed {
                    self.save_labels(cx);
                }
                true
            }
            Err(r) => {
                self.notice(refusal(r), true, cx);
                false
            }
        }
    }

    pub(super) fn label_action(
        &mut self,
        action: LabelAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            LabelAction::ToggleTintRows => {
                self.labels.tint_rows = !self.labels.tint_rows;
                self.flip_switch("label-tint-rows".into());
                self.save_labels(cx);
            }
            LabelAction::ToggleShowInList => {
                self.labels.show_in_list = !self.labels.show_in_list;
                self.flip_switch("label-show-in-list".into());
                self.save_labels(cx);
            }
            LabelAction::SetColor(label, color) => {
                if self.color_label(&label, color, cx)
                    && self.label_ui.editing.as_deref()
                        == Some(self.canonical_label(&label).as_str())
                {
                    Self::set(&self.label_ui.hex, lc::hex(color), w, cx);
                }
            }
            LabelAction::RemoveColor(label) => {
                let label = self.canonical_label(&label);
                if self.labels.remove(&label) {
                    self.save_labels(cx);
                }
                if self.label_ui.editing.as_deref() == Some(label.as_str()) {
                    self.label_ui.editing = None;
                }
            }
            LabelAction::Shift(label, by) => {
                if self.labels.shift(&label, by) {
                    self.save_labels(cx);
                }
            }
            LabelAction::ColorMenu(label) => {
                let entries = self.label_color_entries(&label);
                self.open_menu_here(entries, w, cx);
            }
            LabelAction::Edit(label) => {
                // Choosing the one open closes it.
                let label = label
                    .map(|l| self.canonical_label(&l))
                    .filter(|l| self.label_ui.editing.as_ref() != Some(l));
                self.edit_label(label, w, cx);
            }
            LabelAction::ApplyCustom => {
                let Some(label) = self.label_ui.editing.clone() else {
                    return;
                };
                let text = Self::value(&self.label_ui.hex, cx);
                match lc::parse_hex(&text) {
                    Some(color) => {
                        if self.color_label(&label, color, cx) {
                            Self::set(&self.label_ui.hex, lc::hex(color), w, cx);
                        }
                    }
                    None => self.notice(t!("label-colors-bad-hex"), true, cx),
                }
            }
            LabelAction::AddTyped => {
                let text = Self::value(&self.label_ui.name, cx).trim().to_owned();
                if text.is_empty() {
                    self.notice(refusal(Refused::Empty), true, cx);
                    return;
                }
                // One already colored is opened, rather than recolored.
                if self.labels.color_of(&text).is_none() {
                    let color = self.labels.next_color();
                    if !self.color_label(&text, color, cx) {
                        return;
                    }
                }
                Self::set(&self.label_ui.name, "", w, cx);
                self.edit_label(Some(text), w, cx);
            }
            LabelAction::Customize(label) => {
                self.open_label_settings(w, cx);
                self.edit_label(Some(label), w, cx);
                self.label_ui.reveal.set(Some(Reveal::Editor));
                self.label_ui.hex.update(cx, |s, cx| s.focus(w, cx));
            }
            LabelAction::OpenSettings => {
                self.open_label_settings(w, cx);
                self.label_ui.reveal.set(Some(Reveal::Group));
            }
        }
        cx.notify();
    }

    /// Finds the labels in each account's mail in the background, for
    /// Settings to offer colors for.
    pub(super) fn load_known_labels(&mut self, cx: &mut Context<Self>) {
        if self.label_ui.loading {
            return;
        }
        let accounts: Vec<(String, bool)> = self
            .accounts
            .iter()
            .filter(|a| a.provider != Provider::Pop3)
            .map(|a| (a.id.clone(), a.provider == Provider::Gmail))
            .collect();
        if accounts.is_empty() {
            return;
        }
        self.label_ui.loading = true;
        self.task(
            cx,
            move |b| {
                let mut found: Vec<String> = Vec::new();
                let mut seen = HashSet::new();
                for (id, gmail) in accounts {
                    // An account whose labels can't be read is left out.
                    for label in b.store.labels(&id).unwrap_or_default() {
                        // Gmail's system labels aren't a person's.
                        if label.starts_with('\\') {
                            continue;
                        }
                        let shown = if gmail {
                            crate::sync::transport::decode_name(&label)
                        } else {
                            label
                        };
                        if seen.insert(shown.to_lowercase()) {
                            found.push(shown);
                        }
                        if found.len() >= KNOWN_KEPT {
                            break;
                        }
                    }
                }
                found.sort_by_key(|l| l.to_lowercase());
                Ok(found)
            },
            |this, result: anyhow::Result<Vec<String>>, cx| {
                this.label_ui.loading = false;
                if let Ok(found) = result {
                    this.label_ui.known = found;
                }
                cx.notify();
            },
        );
    }

    /// An empty layer over the Labels card or the color editor (`kind`)
    /// that, once drawn while Settings was asked to reveal it, scrolls the
    /// page so it shows at the top: Settings opened from a message's menu
    /// otherwise starts at the page's top, the card further down.
    fn reveal_anchor(&self, kind: Reveal) -> impl IntoElement {
        let reveal = self.label_ui.reveal.clone();
        let scroll = self.settings_scroll.clone();
        canvas(
            move |bounds, w, cx| {
                if reveal.get() != Some(kind) {
                    return;
                }
                reveal.set(None);
                let window = w.window_handle();
                // Once this frame is drawn, outside the page's own layout.
                cx.defer(move |cx| {
                    let page = scroll.bounds();
                    let offset = scroll.offset();
                    let max = scroll.max_offset().y.max(px(0.));
                    let y = (offset.y - (bounds.top() - page.top() - px(12.)))
                        .max(-max)
                        .min(px(0.));
                    scroll.set_offset(point(offset.x, y));
                    let _ = window.update(cx, |_, w, _| w.refresh());
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// A round swatch of `color`, `size` across, ringed when `chosen`.
    fn color_swatch(&self, color: u32, size: f32, chosen: bool) -> Div {
        let c = self.colors();
        div()
            .size(px(size))
            .flex_shrink_0()
            .rounded_full()
            .p(px(2.))
            .border_2()
            .border_color(rgb(if chosen { c.text } else { c.raised }))
            .child(div().size_full().rounded_full().bg(rgb(color)))
    }

    /// Choosing `label`'s color: the palette's swatches and a hex field.
    fn label_editor(&self, label: &str, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let current = self.labels.color_of(label);
        let (area, size) = if self.mobile.on {
            (mobile::TOUCH, 32.)
        } else {
            (26., 24.)
        };
        let swatches = div()
            .id("label-editor-swatches")
            .debug_selector(|| "label-editor-swatches".into())
            .role(Role::RadioGroup)
            .flex()
            .flex_wrap()
            .gap_1()
            .children(PALETTE.iter().enumerate().map(|(i, s)| {
                let chosen = current == Some(s.color);
                let selector = format!("label-editor-swatch-{i}");
                let name = swatch_name(s.key);
                let action = Action::Labels(LabelAction::SetColor(label.to_owned(), s.color));
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .role(Role::RadioButton)
                    .aria_label(name)
                    .aria_toggled(if chosen {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .size(px(area))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(self.color_swatch(s.color, size, chosen))
                    .tooltip(move |w, cx| Tooltip::new(name).build(w, cx))
                    .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
            }));
        let custom = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("label-colors-hex")),
            )
            .child(
                div()
                    .id("label-editor-hex")
                    .debug_selector(|| "label-editor-hex".into())
                    .w(px(120.))
                    .child(field(Input::new(&self.label_ui.hex), c, false)),
            )
            .child(self.button(
                "label-editor-apply",
                t!("label-colors-apply"),
                "",
                Action::Labels(LabelAction::ApplyCustom),
                false,
                cx,
            ))
            .child(div().flex_1())
            .child(self.button(
                "label-editor-done",
                t!("label-colors-done"),
                "",
                Action::Labels(LabelAction::Edit(None)),
                true,
                cx,
            ));
        div()
            .id("label-editor")
            .debug_selector(|| "label-editor".into())
            .relative()
            .child(self.reveal_anchor(Reveal::Editor))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(radius_md()))
            .bg(rgb(c.bg))
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("label-colors-color-for", label = label_name(label))),
            )
            .child(swatches)
            .child(custom)
    }

    /// Settings → Rules & Layout → Labels: whether rows show labels and
    /// take their colors, the colored labels in order, and labels found in
    /// the mail to color.
    pub(super) fn label_settings(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = |a: LabelAction| Action::Labels(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let editing = self.label_ui.editing.as_deref();
        let mut rows = Rows::new()
            .row(self.switch_setting(
                t!("label-colors-show-in-list"),
                t!("label-colors-show-in-list-caption"),
                "label-show-in-list".into(),
                self.labels.show_in_list,
                act(LabelAction::ToggleShowInList),
                cx,
            ))
            .row(self.switch_setting(
                t!("label-colors-tint-rows"),
                t!("label-colors-tint-rows-caption"),
                "label-tint-rows".into(),
                self.labels.tint_rows,
                act(LabelAction::ToggleTintRows),
                cx,
            ));
        let entries = self.labels.entries();
        if entries.is_empty() {
            rows = rows.row(small(t!("label-colors-none-yet").into()));
        } else {
            rows = rows.row(small(t!("label-colors-order").into()));
        }
        let last = entries.len().saturating_sub(1);
        for (i, e) in entries.iter().enumerate() {
            let label = e.label.clone();
            let name = label_name(&label);
            // Kept as first colored (`canonical_label`).
            let open = editing == Some(label.as_str());
            let raw = (name != label.as_str()).then(|| label.clone());
            let swatch = div()
                .id(SharedString::from(format!("label-swatch-{i}")))
                .debug_selector(move || format!("label-swatch-{i}"))
                .role(Role::Button)
                .aria_label(t!("label-colors-change-color", label = name.as_ref()))
                .size(px(if self.mobile.on { mobile::TOUCH } else { 28. }))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(self.color_swatch(e.color, 24., open))
                .on_click({
                    let label = label.clone();
                    cx.listener(move |this, _, w, cx| {
                        this.handle(act(LabelAction::Edit(Some(label.clone()))), w, cx)
                    })
                });
            let row = div()
                .id(SharedString::from(format!("label-row-{i}")))
                .debug_selector(move || format!("label-row-{i}"))
                .flex()
                .items_center()
                .gap_3()
                .child(swatch)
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
                                .child(name.into_owned()),
                        )
                        .when_some(raw, |d, raw| d.child(small(raw))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .when(i > 0, |d| {
                            d.child(self.button(
                                format!("label-up-{i}"),
                                &format!("@{}", t!("label-colors-move-up")),
                                "chevron-up",
                                act(LabelAction::Shift(label.clone(), -1)),
                                false,
                                cx,
                            ))
                        })
                        .when(i < last, |d| {
                            d.child(self.button(
                                format!("label-down-{i}"),
                                &format!("@{}", t!("label-colors-move-down")),
                                "chevron-down",
                                act(LabelAction::Shift(label.clone(), 1)),
                                false,
                                cx,
                            ))
                        })
                        .child(self.button(
                            format!("label-remove-{i}"),
                            &format!("@{}", t!("label-colors-remove-color")),
                            "trash",
                            act(LabelAction::RemoveColor(label.clone())),
                            false,
                            cx,
                        )),
                );
            rows = rows.row(if open {
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(row)
                    .child(self.label_editor(&label, cx))
            } else {
                div().child(row)
            });
        }
        // A label without a color yet, chosen from a message's menu.
        if let Some(label) = editing.filter(|l| self.labels.color_of(l).is_none()) {
            rows = rows.row(self.label_editor(label, cx));
        }
        rows = rows.row(
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .id("label-name")
                        .debug_selector(|| "label-name".into())
                        .flex_1()
                        .child(field(Input::new(&self.label_ui.name), c, false)),
                )
                .child(self.button(
                    "label-add",
                    t!("label-colors-add"),
                    "plus",
                    act(LabelAction::AddTyped),
                    true,
                    cx,
                )),
        );
        let uncolored: Vec<&String> = self
            .label_ui
            .known
            .iter()
            .filter(|l| self.labels.color_of(l).is_none())
            .take(KNOWN_SHOWN)
            .collect();
        if !uncolored.is_empty() {
            let next = self.labels.next_color();
            rows = rows.row(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(small(t!("label-colors-in-your-mail").into()))
                    .child(
                        div()
                            .id("label-known")
                            .debug_selector(|| "label-known".into())
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .children(uncolored.into_iter().enumerate().map(|(i, l)| {
                                let name = label_name(l).into_owned();
                                let action = act(LabelAction::SetColor(l.clone(), next));
                                div()
                                    .id(SharedString::from(format!("label-known-{i}")))
                                    .debug_selector(move || format!("label-known-{i}"))
                                    .role(Role::Button)
                                    .aria_label(t!("label-colors-color-label", label = name))
                                    .max_w(px(220.))
                                    .h(px(if self.mobile.on { mobile::TOUCH } else { 26. }))
                                    .px_2()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(c.border))
                                    .text_size(c.ts(12.))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(rgb(c.soft)))
                                    .child(icon_el("plus", 11., c.muted))
                                    .child(div().min_w_0().truncate().child(name))
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.handle(action.clone(), w, cx)
                                    }))
                            })),
                    ),
            );
        }
        div()
            .relative()
            .child(self.settings_group(t!("label-colors-title"), rows))
            .child(self.reveal_anchor(Reveal::Group))
    }
}
