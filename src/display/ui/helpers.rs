use super::*;

/// Ends a left press on a layer drawn over the app (dialogs, floating
/// composers) once its own controls have had it. Selectable text views
/// check only their bounds, not what covers them, so without this a press
/// on the layer started a text selection in the email underneath.
pub(super) fn swallow_press(_: &MouseDownEvent, _: &mut Window, cx: &mut App) {
    cx.stop_propagation()
}
/// The attachments a question about removing them names: the first few,
/// quoted and shortened, and how many more; "all of its attachments"
/// where none are listed yet (the message isn't downloaded).
pub(in crate::display) fn attachment_names(chosen: &[Attachment]) -> String {
    if chosen.is_empty() {
        return t!("ui-all-its-attachments").to_owned();
    }
    const SHOWN: usize = 5;
    let mut names: Vec<String> = chosen
        .iter()
        .take(SHOWN)
        .map(|a| {
            // A name as long as a message can make it, shortened.
            let name: String = a.name.chars().take(80).collect();
            let more = if a.name.chars().count() > 80 {
                "…"
            } else {
                ""
            };
            format!("“{name}{more}”")
        })
        .collect();
    if chosen.len() > SHOWN {
        names.push(t!(
            "ui-and-more-attachments",
            shown = fmt_count(chosen.len() - SHOWN)
        ));
    }
    names.join(", ")
}
/// What deleting `count` attachments did, with the room it freed where
/// that is worth saying (a kilobyte or more).
pub(in crate::display) fn deleted_text(count: usize, freed: u64) -> String {
    if freed >= 1024 {
        t!(
            "ui-attachments-deleted",
            count = count,
            shown = fmt_count(count),
            size = human_size(freed)
        )
    } else {
        t!(
            "ui-attachments-deleted-small",
            count = count,
            shown = fmt_count(count)
        )
    }
}
/// Whether `text` holds an email address (a name and address, or one
/// alone): text with a long unbreakable run, told apart by both its ends.
pub(super) fn has_address(text: &str) -> bool {
    text.char_indices()
        .any(|(i, c)| c == '@' && i > 0 && text[i + 1..].contains('.'))
}

/// `text` on one line that never overflows its box: cut with "…" where
/// it doesn't fit, in the middle when it holds an email address (whose
/// start and domain tell one from another), else at its end.
pub(in crate::display) fn one_line(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    let address = has_address(&text);
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .map(|d| {
            if address {
                d.text_ellipsis_middle()
            } else {
                d.text_ellipsis()
            }
        })
        .child(text)
}

/// A file's size as attachments show it: B, KB, or MB with a decimal.
pub(in crate::display) fn human_size(bytes: u64) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => t!("ui-kb", kb = bytes / 1024),
        _ => t!(
            "ui-mb",
            mb = crate::i18n::decimal(bytes as f64 / 1_048_576., 1)
        ),
    }
}
/// A count with thousands separators: 12,345.
pub(super) fn fmt_count(n: usize) -> String {
    let digits = n.to_string();
    // "1,234" in English; the language's own mark between thousands.
    let separator = t!("ui-thousands-separator");
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(separator);
        }
        out.push(ch);
    }
    out
}
/// What the reader's tracker indicator says: how many open-tracking pixels
/// weren't loaded, and the services they're from where known.
pub(super) fn trackers_blocked_text(trackers: &super::super::html::BlockedTrackers) -> String {
    let (count, shown) = (trackers.count, fmt_count(trackers.count));
    // The services by name, then what else told them apart.
    let mut named: Vec<&str> = trackers.providers.clone();
    if trackers.listed {
        named.push(t!("reader-trackers-sites-you-blocked"));
    }
    if trackers.identifying {
        named.push(t!("reader-trackers-your-address"));
    }
    if named.is_empty() {
        t!("reader-trackers-blocked", count = count, shown = shown)
    } else {
        let providers = named.join(t!("reader-trackers-separator"));
        t!(
            "reader-trackers-blocked-from",
            count = count,
            shown = shown,
            providers = providers
        )
    }
}
/// A circular progress track starting at twelve o'clock.
pub(super) fn ring(progress: f32, track: u32, fill: u32) -> Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds, _, w, _| {
            let center = bounds.center();
            let radius = bounds.size.width / px(1.) / 2. - 1.5;
            let arc = |from: f32, to: f32| {
                let mut path = PathBuilder::stroke(px(3.));
                let steps = ((to - from) * 64.).ceil().max(2.) as usize;
                for i in 0..=steps {
                    let a = std::f32::consts::TAU * (from + (to - from) * i as f32 / steps as f32)
                        - std::f32::consts::FRAC_PI_2;
                    let p = point(
                        center.x + px(radius * a.cos()),
                        center.y + px(radius * a.sin()),
                    );
                    if i == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                path.build()
            };
            if let Ok(path) = arc(0., 1.) {
                w.paint_path(path, rgb(track));
            }
            if progress > 0.
                && let Ok(path) = arc(0., progress.min(1.))
            {
                w.paint_path(path, rgb(fill));
            }
        },
    )
}
/// Overshooting ease-out. GPUI requires easing output within 0..=1, so apply
/// this inside an animator rather than with `with_easing`.
pub(super) fn back_out(t: f32) -> f32 {
    let (c1, t) = (1.70158, t - 1.);
    1. + (c1 + 1.) * t.powi(3) + c1 * t.powi(2)
}
thread_local! {
    /// Set while a render draws a spinner, so the app keeps ticking it.
    pub(super) static SPINNING: Cell<bool> = const { Cell::new(false) };
    /// Motion is reduced (Settings → General, or the system): spinners
    /// stand still.
    pub(super) static STILL: Cell<bool> = const { Cell::new(false) };
    pub(super) static SPIN_EPOCH: std::time::Instant = std::time::Instant::now();
}
/// What the search's code mail and package updates were worked out for
/// (`MailApp::load_mail_kinds`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MailKindsRead {
    pub(super) accounts: Vec<String>,
    /// Each account's list revision then.
    pub(super) revisions: Vec<u64>,
    /// Tracking numbers confirmed by the model, and codes.
    pub(super) parcel_model: bool,
    pub(super) code_model: bool,
}

impl MailKindsRead {
    /// Whether `other` is for the same mail, read the same way, though
    /// the mail may have changed.
    pub(super) fn same_way(&self, other: &Self) -> bool {
        self.accounts == other.accounts
            && self.parcel_model == other.parcel_model
            && self.code_model == other.code_model
    }
}

/// Spinners turn in steps on a slow clock instead of on every display frame:
/// each frame redraws the whole window, so a vsync spinner kept the CPU busy
/// for as long as a sync or download ran.
pub(super) const SPIN_STEP: Duration = Duration::from_millis(70);
/// How long the closing cover takes to fade in.
pub(super) const CLOSING_FADE: Duration = Duration::from_millis(160);
/// How much the closing cover blurs the window: the Gaussian's standard
/// deviation, in logical pixels.
pub(super) const CLOSING_BLUR: f32 = 14.;
/// How long a notice offering Undo shows.
pub(super) const UNDO_SHOWN: Duration = Duration::from_secs(8);
/// One breath of the closing cover's logo.
pub(super) const CLOSING_BREATH: Duration = Duration::from_millis(1400);
/// The least time the closing cover shows, so it's seen rather than a
/// flicker when there's nothing to wait for.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) const CLOSING_SHOWN: Duration = Duration::from_millis(450);
/// What the closing cover says (see `MailApp::begin_closing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub(super) enum Closing {
    /// Picacho quits.
    Quit,
    /// The window closes and Picacho keeps running in the background.
    Background,
}
pub(super) const SPIN_STEPS: u128 = 14;
/// The indexes of `messages` that `keep` keeps, in order. With `parallel`
/// and many messages, they are checked on several threads at once, each a
/// part of the list in turn. Searching text in every listed message is
/// bound by reading their strings from memory (about 10 ms for 68,000 on
/// one core, on each keystroke); eight cores do it in about 2.
/// How many rows of a long list are held (`MailApp::row_capacity`): the
/// rest are read from the store as they're scrolled to or asked for.
pub(super) const HELD_ROWS: usize = 2_000;
/// How many rows not held an action reads as it's taken, on the window's
/// thread (`MailApp::wait_for_rows`); more are read off it first.
pub(super) const READ_AT_ONCE: usize = 200;

/// Whether a listed message waits for its delivery (`InboxControl::
/// holds_with`), by its entry and verdict.
pub(super) fn held(
    h: &crate::manage::delivery::Holding,
    e: &ListEntry,
    v: verdicts::Verdict,
) -> bool {
    crate::manage::inbox_control::InboxControl::holds_parts(
        h,
        e.folder,
        e.pending(),
        e.date,
        || v.vip(),
    )
}
pub(super) fn spinner(size: f32, color: u32) -> impl IntoElement {
    let still = STILL.with(|s| s.get());
    if !still {
        SPINNING.with(|s| s.set(true));
    }
    let step = if still {
        0
    } else {
        SPIN_EPOCH.with(|e| e.elapsed().as_millis() / SPIN_STEP.as_millis()) % SPIN_STEPS
    };
    svg()
        .path("icons/loader-circle.svg")
        .size(px(size))
        .flex_shrink_0()
        .text_color(rgb(color))
        .with_transformation(Transformation::rotate(percentage(
            step as f32 / SPIN_STEPS as f32,
        )))
}
/// The closing cover's logo: it breathes (fades gently in and out) while
/// Picacho closes, still where motion is reduced.
pub(super) fn closing_logo(color: u32, still: bool) -> AnyElement {
    let logo = icon_el("logo", 44., color);
    if still {
        return logo.into_any_element();
    }
    logo.with_animation(
        "closing-logo",
        Animation::new(CLOSING_BREATH).repeat(),
        |d, t| {
            // 1 at the start and end of each breath, dimmest halfway.
            let dip = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
            d.opacity(1. - 0.45 * dip)
        },
    )
    .into_any_element()
}
pub(super) fn folder_icon(f: Folder) -> &'static str {
    match f {
        Folder::Inbox => "inbox",
        Folder::Starred => "star",
        Folder::Sent => "send",
        Folder::Drafts => "compose",
        Folder::Archive => "archive",
        Folder::Junk => "spam",
        Folder::Trash => "trash",
        Folder::Other => "folder",
        Folder::All => "all-mail",
    }
}
/// A text field on the app's background. Inputs otherwise take the theme's
/// background, which is transparent on Linux so `Root` does not paint square
/// corners under the rounded window frame. Disabled fields keep the theme's
/// muted fill.
pub(super) fn field(input: Input, c: Colors, disabled: bool) -> Input {
    input
        .when(!disabled, |i| i.bg(rgb(c.bg)))
        // A phone's fields are a touch target tall, at its text size.
        .when(c.touch, |i| i.h(px(mobile::TOUCH)).text_size(c.ts(16.)))
}
/// A multi-line [`field`].
pub(super) fn textarea_field(input: Textarea, c: Colors, disabled: bool) -> Textarea {
    input
        .when(!disabled, |i| i.bg(rgb(c.bg)))
        .when(c.touch, |i| i.text_size(c.ts(16.)))
}
/// A message's preview as the list shows it. Previews are cleaned when
/// made; any that still carry a character reference or invisible padding
/// (cached by an older version, say) are cleaned here.
pub(super) fn preview(snippet: &str) -> String {
    let clean = snippet.is_ascii() && !snippet.contains('&');
    if clean {
        snippet.to_owned()
    } else {
        crate::sync::mime::snippet(snippet)
    }
}
pub(super) fn icon_el(name: &str, size: f32, color: u32) -> Div {
    let path = if crate::display::assets::DRAWN.contains(&name) {
        format!("mail/{name}.svg")
    } else {
        format!("icons/{name}.svg")
    };
    div().size(px(size)).flex_shrink_0().child(
        svg()
            .path(SharedString::from(path))
            .size_full()
            .text_color(rgb(color))
            .mirror_in_rtl(mirrors_in_rtl(name)),
    )
}
/// Whether icon `name` points the way text reads (back and forward,
/// replying, sending, lists' bullets), and so is drawn mirrored in a
/// right-to-left layout. Icons of real-world things (a clock, a lock) or
/// that point up and down stay as they are.
pub(in crate::display) fn mirrors_in_rtl(name: &str) -> bool {
    matches!(
        name,
        "chevron-left"
            | "chevron-right"
            | "arrow-left"
            | "arrow-right"
            | "corner-up-right"
            | "reply"
            | "reply-all"
            | "reply-list"
            | "forward"
            | "answered"
            | "forwarded"
            | "send"
            | "undo"
            | "undo-2"
            | "redo"
            | "redo-2"
            | "list"
            | "list-ordered"
            | "indent"
            | "outdent"
            | "panel-left"
            | "panel-right"
            | "text"
    )
}
/// The space a popup menu keeps from the window frame, each side.
pub(super) const MENU_MARGIN: f32 = 8.;
/// A menu's narrowest and widest.
pub(super) const MENU_WIDTH: (f32, f32) = (200., 380.);
/// A menu's width: its longest label's, between `MENU_WIDTH`'s bounds.
/// How wide `text` is drawn on one line in the interface's font.
pub(in crate::display) fn text_width(
    window: &Window,
    text: &str,
    size: Pixels,
    weight: FontWeight,
) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: Font {
            weight,
            ..font(theme::ui_font())
        },
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(
        window
            .text_system()
            .shape_line(SharedString::from(text.to_owned()), size, &[run], None)
            .width,
    )
}
/// A date field's text, and the moment (and whether it's a date) it was
/// read as.
pub(super) type WhenHint = (String, Option<(i64, bool)>);
pub(super) fn menu_width(entries: &[Entry], window: &Window) -> f32 {
    // Around the label: the border and padding (1 + 4 each side), a row's
    // padding (8 each side), its icon and gap (16 + 8), and the space after
    // the label (16); a pixel more so rounding never cuts a label short.
    const CHROME: f32 = 2. * (1. + 4. + 8.) + 16. + 8. + 16. + 1.;
    let font = font(theme::ui_font());
    let widest = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Item { label, .. } => Some(label),
            Entry::Separator => None,
        })
        .map(|label| {
            let run = TextRun {
                len: label.len(),
                font: font.clone(),
                color: black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            f32::from(
                window
                    .text_system()
                    .shape_line(label.clone(), px(13.), &[run], None)
                    .width,
            )
        })
        .fold(0., f32::max);
    // A submenu's chevron (14) and its gap (8).
    let chevron = if entries
        .iter()
        .any(|e| matches!(e, Entry::Item { action, .. } if opens_menu(action)))
    {
        22.
    } else {
        0.
    };
    (widest + CHROME + chevron).clamp(MENU_WIDTH.0, MENU_WIDTH.1)
}
/// Where a menu of `size` opened at `at` goes: there, moved only as far as
/// it takes to keep `MENU_MARGIN` inside the window's visible frame
/// (`insets` inside the `viewport`). A menu too big for it keeps its top
/// left corner in view. Right to left (`rtl`), the menu opens to the left
/// of `at`, and this is where its top right corner goes (`anchored` places
/// a right-to-left element from there), kept in view in turn.
pub(super) fn menu_origin(
    at: Point<Pixels>,
    size: Size<Pixels>,
    viewport: Size<Pixels>,
    insets: Edges<Pixels>,
    rtl: bool,
) -> Point<Pixels> {
    let margin = px(MENU_MARGIN);
    let (left, top) = (insets.left + margin, insets.top + margin);
    let right = viewport.width - insets.right - margin;
    let bottom = viewport.height - insets.bottom - margin;
    let y = at.y.min(bottom - size.height).max(top);
    if rtl {
        point(at.x.max(left + size.width).min(right), y)
    } else {
        point(at.x.min(right - size.width).max(left), y)
    }
}
/// A popup menu's largest height and its rows' height, for a window frame
/// `viewport` tall: the menu fits when it can, with rows from 28 down to 22
/// points high; beyond that it scrolls.
pub(super) fn menu_size(entries: &[Entry], viewport: f32) -> (f32, f32) {
    // The frame margin it keeps (each side), and its padding and border.
    const CHROME: f32 = 2. * MENU_MARGIN + 10.;
    const SEPARATOR: f32 = 9.;
    let items = entries
        .iter()
        .filter(|e| matches!(e, Entry::Item { .. }))
        .count() as f32;
    let separators = entries.len() as f32 - items;
    let available = (viewport - CHROME).max(120.);
    let row = if items == 0. {
        28.
    } else {
        ((available - separators * SEPARATOR) / items).clamp(22., 28.)
    };
    let needed = items * row + separators * SEPARATOR + 10.;
    (needed.min(available + 10.), row)
}
/// The look every switch shares, at any size: a track in the accent color
/// (on) or the border color, its white knob inset evenly, sliding across
/// when `slide` (the animation's key) is given. Settings' switches and the
/// reader's remote images switch were two designs.
pub(super) fn switch_track(
    on: bool,
    (w, h): (f32, f32),
    slide: Option<u64>,
    c: Colors,
) -> AnyElement {
    let inset = if h <= 16. { 2. } else { 3. };
    let knob_size = h - 2. * inset;
    let (off, at) = (inset, w - inset - knob_size);
    let (from, to) = if on { (off, at) } else { (at, off) };
    let knob = div()
        .absolute()
        .top(px(inset))
        .size(px(knob_size))
        .rounded_full()
        .bg(rgb(0xffffff))
        .shadow_sm();
    let knob = match slide {
        Some(key) => knob
            .with_animation(
                ("switch-knob", key),
                Animation::new(Duration::from_millis(140)).with_easing(|t| 1. - (1. - t).powi(3)),
                move |d, t| d.left(px(from + (to - from) * t)),
            )
            .into_any_element(),
        None => knob.left(px(to)).into_any_element(),
    };
    div()
        .relative()
        .w(px(w))
        .h(px(h))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(if on { c.accent } else { c.border }))
        .child(knob)
        .into_any_element()
}
/// The alias a sent message went out as: its icon and address.
pub(super) fn alias_tag(id: &str, alias: String, c: Colors) -> Stateful<Div> {
    let tip = t!("ui-sent-as", alias = alias);
    let selector = id.to_owned();
    div()
        .id(SharedString::from(id.to_owned()))
        .debug_selector(move || selector)
        .flex()
        .items_center()
        .gap_1()
        .min_w_0()
        .text_color(rgb(c.accent))
        .child(icon_el("alias", 11., c.accent))
        .child(div().min_w_0().truncate().child(alias))
        .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
}
/// A message the server has that is not listed yet: the row's shape, so the
/// list keeps its length and scrollbar while headers load.
pub(super) fn placeholder_row(id: &str, c: Colors) -> Stateful<Div> {
    let bar = |width: f32, height: f32| {
        div()
            .w(relative(width))
            .h(px(height))
            .rounded(px(height / 2.))
            .bg(rgb(c.soft))
    };
    div()
        .id(SharedString::from(format!("row-{id}")))
        .debug_selector(|| "placeholder-row".into())
        .h(px(ROW_HEIGHT))
        .w_full()
        .pl(px(14.))
        .pr(px(18.))
        .py(px(11.))
        .border_b_1()
        .border_color(rgb(c.border))
        .flex()
        .items_start()
        .gap(px(12.))
        .bg(rgb(c.surface))
        .child(
            div()
                .size(px(36.))
                .flex_shrink_0()
                .rounded_full()
                .bg(rgb(c.soft)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(9.))
                .pt(px(4.))
                .child(bar(0.38, 10.))
                .child(bar(0.72, 9.))
                .child(bar(0.55, 9.)),
        )
}
/// A quiet, tinted note that explains a limitation before the form asks
/// for something, e.g. why only an app password is offered.
impl MailApp {
    /// While a Pinal sign-in waits for the browser: the confirmation code
    /// its consent screen shows, to match before allowing.
    pub(in crate::display) fn sign_in_code_note(&self) -> Option<AnyElement> {
        let code = self
            .sign_in_code
            .as_ref()
            .filter(|_| self.connecting && self.sign_in_step == SignInStep::Browser)?;
        Some(
            notice_box(
                t!("zero-access-confirmation-code", code = code.as_str()),
                self.colors(),
            )
            .id("sign-in-code")
            .debug_selector(|| "sign-in-code".into())
            .into_any_element(),
        )
    }
}
pub(super) fn notice_box(text: impl Into<SharedString>, c: Colors) -> Div {
    let text: SharedString = text.into();
    div()
        .flex()
        .items_start()
        .gap_2()
        .p_3()
        .rounded(px(radius_sm()))
        .bg(rgb(c.soft))
        .text_size(c.ts(12.))
        .child(div().pt(px(1.)).child(icon_el("info", 14., c.accent)))
        .child(div().flex_1().min_w_0().child(text))
}
pub(super) fn avatar(initials: &str, size: f32, index: usize, c: Colors) -> Div {
    let hue = Hue::person(index);
    let (bg, fg) = (hue.tint(c), hue.ink(c));
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(size * 0.31))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initials.to_owned())
}
pub(super) fn date_short(ts: i64) -> String {
    use chrono::Datelike;
    let Some(date) = chrono::DateTime::from_timestamp(ts, 0) else {
        return String::new();
    };
    let now = chrono::Local::now();
    let local = date.with_timezone(&chrono::Local);
    if local.date_naive() == now.date_naive() {
        local.local(t!("dates-time"))
    } else if local.year() == now.year() {
        local.local(t!("dates-month-day"))
    } else {
        local.local(t!("dates-month-day-year"))
    }
}
#[cfg(test)]
#[::core::prelude::v1::test]
fn tooltips_are_spoken_without_their_shortcuts() {
    assert_eq!(spoken("@Hide sidebar · ⌃⌘S"), "Hide sidebar");
    assert_eq!(spoken("Archive"), "Archive");
    assert_eq!(spoken_keys("Archive"), None);
    assert!(spoken_keys("Save draft · ⌘S").is_some_and(|k| k.contains('S')));
}
#[cfg(test)]
#[::core::prelude::v1::test]
fn short_dates_name_the_year_only_when_it_differs() {
    use chrono::{Datelike, TimeZone};
    let now = chrono::Local::now();
    let at = |y: i32, m: u32| {
        chrono::Local
            .with_ymd_and_hms(y, m, 15, 12, 0, 0)
            .unwrap()
            .timestamp()
    };
    let earlier_month = if now.month() == 1 { 1 } else { now.month() - 1 };
    let this_year = date_short(at(now.year(), earlier_month));
    assert!(!this_year.contains(&now.year().to_string()), "{this_year}");
    let last_year = date_short(at(now.year() - 1, 6));
    assert!(
        last_year.ends_with(&format!(", {}", now.year() - 1)),
        "{last_year}"
    );
}
pub(super) fn date_full(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|d| crate::i18n::dates::format(&d.with_timezone(&chrono::Local), t!("dates-full")))
        .unwrap_or_default()
}

/// A key binding whose `secondary-` modifier is Command on macOS and
/// Control elsewhere, as the running platform reports. (`KeyBinding::new`
/// no longer resolves `secondary-`, and panics on it.)
pub(in crate::display) fn key<A: gpui::Action>(
    cx: &App,
    keystrokes: &str,
    action: A,
    context: Option<&str>,
) -> KeyBinding {
    let context = context.map(|c| {
        std::rc::Rc::new(KeyBindingContextPredicate::parse(c).expect("a valid key context"))
    });
    KeyBinding::load(
        &shortcuts::for_gpui(keystrokes),
        Box::new(action),
        context,
        false,
        None,
        cx,
    )
    .expect("a valid keystroke")
}

/// The main and detached windows' key bindings from `path`, plus any
/// unparseable override warnings.
pub(in crate::display) fn app_bindings_from(
    path: &std::path::Path,
    cx: &App,
) -> (Vec<KeyBinding>, Vec<String>) {
    // The main window's, as the shortcuts file changes them.
    let (mut bindings, warnings) = shortcuts::bindings_from(path, cx);
    bindings.extend([
        key(cx, "secondary-w", CloseWindow, Some("Detached")),
        key(cx, "escape", Close, Some("Detached")),
        key(cx, "cmd-h", Hide, None),
        key(cx, "alt-cmd-h", HideOthers, None),
    ]);
    (bindings, warnings)
}

/// Lays every window out in the interface's direction
/// (`i18n::direction`): mirrored, right to left, for Arabic, Hebrew,
/// Persian or Urdu, or where Settings chose it.
pub(crate) fn apply_layout_direction(cx: &mut App) {
    cx.set_layout_direction(gpui_direction(crate::i18n::direction()));
}

/// GPUI's name for `direction`.
pub(crate) fn gpui_direction(direction: crate::i18n::Direction) -> gpui::LayoutDirection {
    match direction {
        crate::i18n::Direction::LeftToRight => gpui::LayoutDirection::LeftToRight,
        crate::i18n::Direction::RightToLeft => gpui::LayoutDirection::RightToLeft,
    }
}

/// The main and detached windows' key bindings.
#[cfg(test)]
pub(super) fn app_bindings(cx: &App) -> Vec<KeyBinding> {
    app_bindings_from(&shortcuts::file_path(), cx).0
}

pub(super) fn plain_markdown(text: &str) -> String {
    let mut result = String::with_capacity(text.len() + 100);
    // GPUI Component 0.5's native renderer drops markdown hard breaks and
    // paragraph margins in fit-content mode. Keep literal soft line breaks,
    // with a non-breaking space on empty lines to preserve plain email spacing.
    let text = text.replace("\r\n", "\n").replace("\n\n", "\n\u{00a0}\n");
    let escape = |out: &mut String, words: &str| {
        for ch in words.chars() {
            if "\\`*_{}[]<>()#+-.!|>".contains(ch) {
                out.push('\\');
            }
            out.push(ch);
        }
    };
    // Links go out as autolinks in angle brackets, which Markdown takes
    // literally: escaped, a bare link would keep the backslashes in its
    // address (GFM's literal autolinks don't read escapes).
    let mut rest = text.as_str();
    while let Some((start, end)) = plain_link(rest) {
        escape(&mut result, &rest[..start]);
        let link = &rest[start..end];
        if link.starts_with("www.") {
            result.push('[');
            escape(&mut result, link);
            result.push_str("](<http://");
            result.push_str(link);
            result.push_str(">)");
        } else {
            result.push('<');
            result.push_str(link);
            result.push('>');
        }
        rest = &rest[end..];
    }
    escape(&mut result, rest);
    result
}

/// The first link in plain text, as byte offsets: from a scheme
/// (`https://`, `mailto:`…) or `www.` at the start of a word, to the next
/// space, without the punctuation that ends a sentence or an unmatched
/// closing bracket.
pub(super) fn plain_link(text: &str) -> Option<(usize, usize)> {
    const STARTS: [&str; 6] = [
        "https://", "http://", "ftp://", "mailto:", "www.", "ftps://",
    ];
    // ASCII lowercasing keeps byte offsets.
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while from < text.len() {
        let (offset, prefix) = STARTS
            .iter()
            .filter_map(|p| lower[from..].find(p).map(|i| (from + i, *p)))
            .min_by_key(|(i, _)| *i)?;
        let after_word = text[..offset].chars().next_back().is_none_or(|c| {
            !c.is_alphanumeric() && !matches!(c, '@' | '.' | '/' | ':' | '-' | '_')
        });
        let tail = &text[offset..];
        let mut end = tail
            .find(|c: char| {
                c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '`')
            })
            .unwrap_or(tail.len());
        // Trailing punctuation, and closing brackets the link didn't open.
        loop {
            let link = &tail[..end];
            let Some(last) = link.chars().next_back() else {
                break;
            };
            let unmatched = |open: char, close: char| {
                last == close && link.matches(close).count() > link.matches(open).count()
            };
            if matches!(
                last,
                '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' | '_' | '~'
            ) || unmatched('(', ')')
                || unmatched('[', ']')
                || unmatched('{', '}')
            {
                end -= last.len_utf8();
            } else {
                break;
            }
        }
        // A scheme or `www.` alone isn't a link.
        if after_word && end > prefix.len() && !tail[prefix.len()..end].starts_with(['.', '/']) {
            return Some((offset, offset + end));
        }
        from = offset + prefix.len();
    }
    None
}

#[cfg(test)]
mod plain_markdown_tests {
    use super::plain_markdown;

    #[test]
    fn links_keep_their_addresses() {
        assert_eq!(
            plain_markdown(
                "Read it at:\nhttps://addons.mozilla.org/addon/roseal/reviews/2797911/\n"
            ),
            "Read it at:\n<https://addons.mozilla.org/addon/roseal/reviews/2797911/>\n"
        );
        assert_eq!(
            plain_markdown("See (https://x.org/a_(b)), then www.y.com."),
            "See \\(<https://x.org/a_(b)>\\), then [www\\.y\\.com](<http://www.y.com>)\\."
        );
        assert_eq!(plain_markdown("a.b_c"), "a\\.b\\_c");
        assert_eq!(plain_markdown("not https:// alone"), "not https:// alone");
    }
}

/// The open message's details, read from its original source.
pub(super) struct MessageInfo {
    pub(super) id: String,
    /// None while loading.
    pub(super) result: Option<Result<Rc<Original>, String>>,
}
/// A message's original source, prepared for display.
pub(in crate::display) struct Original {
    pub(super) details: crate::sync::mime::Details,
    pub(super) raw: Vec<u8>,
    /// The whole source, its header block, and its decoded HTML part (if
    /// it has one), each with its display lines, wrapped so every row has
    /// the same height: shared with the list drawing them, not copied for
    /// it each frame.
    pub(super) source: (SharedString, Arc<Vec<SharedString>>),
    pub(super) headers: (SharedString, Arc<Vec<SharedString>>),
    pub(super) html: Option<(SharedString, Arc<Vec<SharedString>>)>,
}
impl Original {
    pub(super) const WRAP: usize = 110;
    pub(super) fn new(details: crate::sync::mime::Details, raw: &[u8]) -> Self {
        let text = String::from_utf8_lossy(raw).into_owned();
        // Headers end at the first blank line.
        let end = [text.find("\r\n\r\n"), text.find("\n\n")]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(text.len());
        let headers = text[..end].to_owned();
        let html = mailparse::parse_mail(raw).ok().and_then(|p| {
            let mut leaves = Vec::new();
            crate::sync::mime::collect_leaves(&p, &mut leaves);
            leaves
                .iter()
                .find(|l| l.ctype.mimetype.eq_ignore_ascii_case("text/html"))
                .and_then(|l| l.get_body().ok())
        });
        Self {
            details,
            raw: raw.to_vec(),
            headers: Self::prepare(headers),
            html: html.map(Self::prepare),
            source: Self::prepare(text),
        }
    }
    pub(super) fn prepare(text: String) -> (SharedString, Arc<Vec<SharedString>>) {
        let mut lines = Vec::new();
        for line in text.lines() {
            let chars: Vec<char> = line.chars().collect();
            if chars.is_empty() {
                lines.push(SharedString::default());
            }
            for chunk in chars.chunks(Self::WRAP) {
                lines.push(chunk.iter().collect::<String>().into());
            }
        }
        (text.into(), Arc::new(lines))
    }
    /// A view's text and lines; `None` for HTML when there is none.
    pub(in crate::display) fn view(
        &self,
        view: SourceView,
    ) -> Option<(&SharedString, &Arc<Vec<SharedString>>)> {
        let (text, lines) = match view {
            SourceView::Headers => &self.headers,
            SourceView::Html => self.html.as_ref()?,
            SourceView::Original => &self.source,
        };
        Some((text, lines))
    }
}
pub(super) trait IfEmpty {
    fn if_empty<'a>(&'a self, other: &'a str) -> &'a str;
}
impl IfEmpty for str {
    fn if_empty<'a>(&'a self, other: &'a str) -> &'a str {
        if self.is_empty() { other } else { self }
    }
}

/// An attachment's name (a sender's choice) made safe to suggest for a
/// file: no folders (`/` or `\\`, on every system), no control or
/// direction-changing characters (U+202E shows "doc\u{202E}fdp.exe" as
/// "docexe.pdf"), and not hidden by a leading dot.
pub(super) fn safe_file_name(name: &str) -> String {
    crate::manage::backend::opened::safe_file_name(name)
}

#[cfg(test)]
mod save_name_tests {
    use super::safe_file_name;
    #[test]
    fn attachment_names_are_made_safe() {
        assert_eq!(safe_file_name("report.pdf"), "report.pdf");
        assert_eq!(safe_file_name("../../.bashrc"), "bashrc");
        assert_eq!(safe_file_name("C:\\Windows\\evil.dll"), "evil.dll");
        assert_eq!(safe_file_name("invoice\u{202E}fdp.exe"), "invoicefdp.exe");
        assert_eq!(safe_file_name("a\r\nb.txt"), "ab.txt");
        assert_eq!(safe_file_name("..."), "attachment");
        assert_eq!(safe_file_name("Ana's résumé.pdf"), "Ana's résumé.pdf");
    }
}

/// The thread `MailApp::write_in_order` runs writes on, in the order queued.
#[cfg_attr(test, allow(dead_code))]
pub(super) fn queue_write<T: Send + 'static>(
    backend: Arc<Backend>,
    job: impl FnOnce(&Backend) -> anyhow::Result<T> + Send + 'static,
) -> futures::channel::oneshot::Receiver<anyhow::Result<T>> {
    type Write = Box<dyn FnOnce() + Send>;
    static WRITES: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Write>>> =
        std::sync::OnceLock::new();
    let (tx, rx) = futures::channel::oneshot::channel();
    let write: Write = Box::new(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&backend)))
            .unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!(
                    "ui-something-went-wrong-while-doing-this"
                )))
            });
        let _ = tx.send(result);
    });
    let writes = WRITES.get_or_init(|| {
        let (sender, receiver) = std::sync::mpsc::channel::<Write>();
        let started = std::thread::Builder::new()
            .name("picacho-ui-writes".into())
            .spawn(move || {
                for write in receiver {
                    write();
                }
            });
        if let Err(e) = started {
            eprintln!("Picacho: the interface's writes run where they're made: {e}");
        }
        std::sync::Mutex::new(sender)
    });
    if let Err(std::sync::mpsc::SendError(write)) =
        writes.lock().unwrap_or_else(|e| e.into_inner()).send(write)
    {
        // No thread to take it: written here.
        write();
    }
    rx
}

/// A translation service by its id (`translate::Service::id`).
pub(super) fn translation_service(id: &str) -> Option<crate::manage::translate::Service> {
    use crate::manage::translate::Service;
    [
        Service::Apple,
        Service::MlKit,
        Service::DeepL,
        Service::LibreTranslate,
        Service::Envoy,
    ]
    .into_iter()
    .find(|s| s.id() == id)
}
