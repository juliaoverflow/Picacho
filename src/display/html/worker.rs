//! Each document lives on its own thread. Parsing, styling, layout, input and
//! rasterization never run on the UI thread, so opening a heavy newsletter,
//! hovering links or scrolling never stalls the window.
use super::accessible::{AccessibleTree, Rect, Sources};
use super::document::{ContextTarget, EmailDocument, Scroller, Tone};
use super::resources::BlockedTrackers;
use crate::manage::model::InlineParts;
use blitz_dom::Document;
use blitz_traits::events::{
    BlitzKeyEvent, BlitzPointerEvent, BlitzWheelDelta, BlitzWheelEvent, MouseEventButtons,
    PointerCoords, UiEvent, UiEventData,
};
use futures::channel::mpsc::UnboundedSender;
use std::sync::Arc;
use std::{
    collections::BTreeMap,
    sync::{atomic::Ordering, mpsc},
    time::Duration,
};
use web_time::Instant;

/// The side, in device pixels, of the textures GPUI's image atlas makes.
///
/// GPUI's atlas never reuses the space of an image dropped from a texture;
/// it frees a texture only once every image in it is gone. Strips and
/// thumbnails sharing a texture with images kept for good (avatars, emoji)
/// would leave it growing by their size with every email opened. So every
/// image here is at least this big both ways: it gets a texture of its own,
/// which it fills, and dropping it frees the texture.
pub const TILE: u32 = 1024;

/// The height of one cached raster strip, in CSS pixels: one texture tall.
pub fn band_height(scale: f32) -> f32 {
    TILE as f32 / scale
}

/// An image side in device pixels as uploaded: at least a texture's side,
/// and rounded up so that sizes repeat and GPUI's upload buffers are reused
/// rather than one kept for each new size.
pub fn padded(side: u32) -> u32 {
    side.max(TILE).next_multiple_of(256)
}

/// What `paint` paints (BGRA, `width` by `height`) at the top left of a
/// transparent image of the padded size. `paint` is handed an empty buffer
/// with room for the padded image, which then grows in place: one strip's
/// worth of memory, not a second for the copy.
fn padded_paint(
    width: u32,
    height: u32,
    paint: impl FnOnce(Vec<u8>) -> Vec<u8>,
) -> ((u32, u32), Vec<u8>) {
    let size = (padded(width), padded(height));
    let pixels = paint(Vec::with_capacity(size.0 as usize * size.1 as usize * 4));
    (size, pad(width, height, size, pixels))
}

/// `pixels` (BGRA, `width` by `height`) spread out in place to `size`, the
/// rest transparent.
fn pad(width: u32, height: u32, size: (u32, u32), mut pixels: Vec<u8>) -> Vec<u8> {
    if size == (width, height) {
        return pixels;
    }
    let (row, rows) = (width as usize * 4, height as usize);
    let stride = size.0 as usize * 4;
    debug_assert_eq!(pixels.len(), row * rows);
    pixels.resize(stride * size.1 as usize, 0);
    // Last row first: each moves later in the buffer, past where the rows
    // before it still are.
    for y in (1..rows).rev() {
        pixels.copy_within(y * row..(y + 1) * row, y * stride);
    }
    // What was left behind is all right of a row now.
    if stride > row {
        for y in 0..rows {
            pixels[y * stride + row..(y + 1) * stride].fill(0);
        }
    }
    pixels
}

/// Coordinates in commands and outputs are the view's: logical pixels from
/// the email's top left. They are the document's own unless the email is
/// shown scaled down to fit (see `EmailDocument::layout`).
pub enum Command {
    /// Lay the document out for this many CSS pixels of width, in a window
    /// this tall at this scale (for `vh` units and media queries).
    Layout {
        width: u32,
        height: u32,
        scale: f32,
    },
    Pointer(UiEventData),
    Key(BlitzKeyEvent),
    /// Select all of the email's text.
    SelectAll,
    /// A scroll wheel over one of the email's scrollable boxes, by this many
    /// pixels.
    Wheel {
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
    },
    /// Rasterize one strip for the current layout.
    Paint {
        band: u32,
        width: u32,
        scale: f32,
    },
    /// Rasterize the whole document scaled to `width` logical pixels wide
    /// and at most `max_height` tall, at the window's `scale`.
    Thumbnail {
        width: f32,
        max_height: f32,
        scale: f32,
    },
    /// The person's text zoom (1: the email's own size).
    TextZoom(f32),
    /// A long press: select the word at this point.
    SelectWord {
        x: f32,
        y: f32,
    },
    /// The finger still down after a long press moved here: extend its
    /// selection.
    ExtendWord {
        x: f32,
        y: f32,
    },
    /// Report what is under a secondary click.
    Context {
        x: f32,
        y: f32,
    },
    /// Bring the element with this id into view (Find in Message).
    Reveal(String),
    /// Whether a screen reader is listening, and so wants the email's
    /// structure (`Output::Accessible`) as it is laid out.
    Accessible(bool),
}

pub struct Update {
    pub generation: u64,
    pub output: Output,
}

pub enum Output {
    /// The document changed: its new revision, height, cursor, selection,
    /// page color (0xRRGGBB) and scrollable boxes.
    State {
        revision: u64,
        width: u32,
        height: f32,
        cursor: gpui::CursorStyle,
        selection: Option<String>,
        page: u32,
        scrollers: Vec<Scroller>,
    },
    /// Bring this part of the email into view: the target of a `#` link
    /// (`start`: to the top), or the element Tab focused (just into view).
    Reveal {
        top: f32,
        bottom: f32,
        start: bool,
    },
    Tile {
        band: u32,
        revision: u64,
        width: u32,
        scale: f32,
        /// Device pixels, padded (see `TILE`).
        size: (u32, u32),
        pixels: Vec<u8>,
    },
    Context(ContextTarget),
    /// The pointer is over this link now (or over none).
    Hover(Option<String>),
    /// A link was clicked: this address, for the view's owner to open.
    Open(String),
    /// What a screen reader is given of the email (see `accessible.rs`),
    /// once asked for (`Command::Accessible`) and laid out, and again when
    /// a layout changes it.
    Accessible(AccessibleTree),
    /// Where the nodes of the latest `Accessible` tree are painted now, one
    /// box each, after a restyle moved them.
    AccessibleBounds(Vec<Rect>),
    /// The renderer failed on this email; nothing more will come.
    Failed,
    /// The trackers the email asked for and didn't get so far, sent when
    /// the count changes.
    Trackers(BlockedTrackers),
    Thumbnail {
        revision: u64,
        /// Device pixels, padded (see `TILE`), and those the email fills.
        size: (u32, u32),
        content: (u32, u32),
        /// The window scale it was painted at.
        scale: f32,
        pixels: Vec<u8>,
    },
}

/// A pointer event's coordinates in the document's own pixels.
fn unzoom(event: UiEventData, zoom: f32) -> UiEventData {
    if zoom == 1. {
        return event;
    }
    let scaled = |mut e: BlitzPointerEvent| {
        let c = e.coords;
        e.coords = PointerCoords {
            page_x: c.page_x / zoom,
            page_y: c.page_y / zoom,
            client_x: c.client_x / zoom,
            client_y: c.client_y / zoom,
            screen_x: c.screen_x / zoom,
            screen_y: c.screen_y / zoom,
        };
        e
    };
    match event {
        UiEventData::PointerMove(e) => UiEventData::PointerMove(scaled(e)),
        UiEventData::PointerUp(e) => UiEventData::PointerUp(scaled(e)),
        UiEventData::PointerDown(e) => UiEventData::PointerDown(scaled(e)),
        UiEventData::PointerCancel(e) => UiEventData::PointerCancel(scaled(e)),
        UiEventData::PointerLeave(e) => UiEventData::PointerLeave(scaled(e)),
        other => other,
    }
}

/// Successive presses counted as one double or triple click.
struct Clicks {
    at: Instant,
    x: f32,
    y: f32,
    count: u32,
}
impl Clicks {
    fn press(last: &mut Option<Clicks>, x: f32, y: f32) -> u32 {
        let count = match last {
            Some(c)
                if c.at.elapsed() < Duration::from_millis(500)
                    && (c.x - x).abs() <= 4.
                    && (c.y - y).abs() <= 4. =>
            {
                c.count + 1
            }
            _ => 1,
        };
        *last = Some(Clicks {
            at: Instant::now(),
            x,
            y,
            count,
        });
        count
    }
}

/// The width an email is laid out at before the reader has measured it,
/// for a thumbnail: most email templates are designed for 600 pixels.
const THUMBNAIL_LAYOUT: u32 = 640;

/// Starts a document thread for no account in particular (tests).
#[cfg(test)]
pub fn spawn(
    html: String,
    inline: Arc<InlineParts>,
    blocked: bool,
    tone: Tone,
    generation: u64,
    out: UnboundedSender<Update>,
) -> mpsc::Sender<Command> {
    spawn_for(
        Default::default(),
        crate::manage::spy_pixels::built_in(),
        html,
        false,
        inline,
        blocked,
        tone,
        generation,
        out,
    )
}

/// Starts a document thread, whose remote content goes by `route` (the
/// message's account's network). Dropping the returned sender ends it,
/// which drops the document and cancels its resource work. With
/// `clean_links`, trackers are taken out of the links first, on that
/// thread (`tracking::clean_html_links` reads the whole HTML).
#[allow(clippy::too_many_arguments)]
pub fn spawn_for(
    route: crate::sync::proxy::Route,
    policy: Arc<crate::manage::spy_pixels::TrackerPolicy>,
    html: String,
    clean_links: bool,
    inline: Arc<InlineParts>,
    blocked: bool,
    tone: Tone,
    generation: u64,
    out: UnboundedSender<Update>,
) -> mpsc::Sender<Command> {
    let (tx, rx) = mpsc::channel();
    let _ = crate::sys::thread::Builder::new()
        .name("picacho-html".into())
        .spawn(move || {
            // The document's resources take the route as they're made.
            let _route = route.enter();
            // A renderer panic on some email must not leave its view waiting
            // forever: say so, and the reader offers the plain text.
            let failed = out.clone();
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let html = if clean_links {
                    match crate::manage::tracking::clean_html_links(&html) {
                        std::borrow::Cow::Owned(cleaned) => cleaned,
                        std::borrow::Cow::Borrowed(_) => html,
                    }
                } else {
                    html
                };
                run(html, inline, policy, blocked, tone, generation, rx, out)
            }));
            if ran.is_err() {
                let _ = failed.unbounded_send(Update {
                    generation,
                    output: Output::Failed,
                });
            }
            // The document (its DOM, styles, decoded images) is gone now.
            crate::manage::memory::release_unused_soon();
        });
    tx
}

#[allow(clippy::too_many_arguments)]
fn run(
    html: String,
    inline: Arc<InlineParts>,
    policy: Arc<crate::manage::spy_pixels::TrackerPolicy>,
    blocked: bool,
    tone: Tone,
    generation: u64,
    rx: mpsc::Receiver<Command>,
    out: UnboundedSender<Update>,
) {
    let send = |output| out.unbounded_send(Update { generation, output }).is_ok();
    // Blitz counts double clicks by the events' times.
    let started = Instant::now();
    let stamped = |data| {
        UiEvent::new(
            data,
            blitz_traits::time::Timestamp::from_duration(started.elapsed()),
        )
    };
    let mut doc = EmailDocument::with_policy(&html, inline.clone(), blocked, tone, policy.clone());
    // Whether the pointer passing over an element can change how it looks:
    // only through a `:hover` rule, in the email's styles or a stylesheet it
    // links (not read yet). Most email has neither: there, a move from one
    // element to another needs no restyle and repaint of what is shown.
    let hover_styles = {
        // Looked for in place, not in a lowercase copy of the whole email.
        let has = |needle: &[u8]| {
            html.as_bytes()
                .windows(needle.len())
                .any(|w| w.eq_ignore_ascii_case(needle))
        };
        has(b":hover") || has(b"<link")
    };
    // Kept until the first layout shows whether the email's own dark styles
    // darken it (see `EmailDocument::mostly_light`).
    let mut source = (tone == Tone::NativeDark).then_some(html);
    let mut width = 0u32;
    let mut screen = (600u32, 1f32);
    // In the document's own pixels (see `EmailDocument::zoom`).
    let mut height = 1f32;
    let mut revision = 0u64;
    let mut selection = None;
    let mut word = None;
    let mut hovered: Option<String> = None;
    let mut clicks: Option<Clicks> = None;
    // While a screen reader listens: the tree last sent, and the DOM nodes
    // its boxes are measured from.
    let mut accessible: Option<(AccessibleTree, Sources)> = None;
    let mut wants_accessible = false;
    // The trackers' count last looked at (see `Output::Trackers`): its
    // revision, `None` for a document not looked at yet.
    let mut trackers_seen: Option<u64> = None;
    let mut trackers_sent = BlockedTrackers::default();
    loop {
        // While resources are arriving, look every 40 ms for them; once
        // none are, sleep until a command comes rather than waking 25 times
        // a second for nothing (every open email and thumbnail has a thread).
        let first = if doc.settled() {
            match rx.recv() {
                Ok(command) => Some(command),
                Err(_) => return,
            }
        } else {
            match rx.recv_timeout(Duration::from_millis(40)) {
                Ok(command) => Some(command),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        };
        // Coalesce everything queued: a burst of pointer moves resolves once.
        let commands: Vec<Command> = first.into_iter().chain(rx.try_iter()).collect();
        let mut relayout = doc.changed.swap(false, Ordering::Acquire) && width > 0;
        let mut restyle = false;
        let mut selection_changed = false;
        let mut paints = BTreeMap::new();
        let mut contexts = Vec::new();
        let mut thumbnail = None;
        let mut pointed = false;
        // The pointer left the email: over no link, whatever blitz keeps.
        let mut left = false;
        // A `#` link clicked, and whether Tab moved the focus.
        let mut fragment = None;
        let mut focus_moved = false;
        for command in commands {
            let zoom = doc.zoom();
            match command {
                Command::Layout {
                    width: w,
                    height: h,
                    scale,
                } => {
                    relayout |= w != width || (h, scale) != screen;
                    width = w;
                    screen = (h, scale);
                    doc.set_screen(h, scale);
                }
                Command::Pointer(event) => {
                    let event = unzoom(event, zoom);
                    pointed = true;
                    left = matches!(event, UiEventData::PointerLeave(_));
                    let interactive = !matches!(event, UiEventData::PointerMove(_))
                        || matches!(&event, UiEventData::PointerMove(e) if e.buttons != MouseEventButtons::None);
                    let mut presses = 0;
                    if let UiEventData::PointerDown(e) = &event {
                        let (x, y) = (e.coords.page_x, e.coords.page_y);
                        // Shift-click extends the selection.
                        if e.mods.contains(keyboard_types::Modifiers::SHIFT)
                            && doc.extend_selection_to(x, y)
                        {
                            selection_changed = true;
                            restyle = true;
                            continue;
                        }
                        presses = Clicks::press(&mut clicks, x, y);
                    }
                    if matches!(event, UiEventData::PointerUp(_)) {
                        fragment = doc
                            .hovered_href()
                            .and_then(|href| href.trim().strip_prefix('#').map(String::from))
                            .or(fragment);
                    }
                    let at = match &event {
                        UiEventData::PointerDown(e) => Some((e.coords.page_x, e.coords.page_y)),
                        _ => None,
                    };
                    let hover = doc.doc.get_hover_node_id();
                    let cursor = doc.cursor();
                    doc.doc.handle_ui_event(stamped(event));
                    // Blitz scrolls its viewport to a `#` link's target; the
                    // reader scrolls instead (`Output::Reveal`).
                    doc.doc
                        .set_viewport_scroll(blitz_dom::Point { x: 0., y: 0. });
                    if let Some((x, y)) = at {
                        match presses {
                            2 => word = doc.select_word_at(x, y),
                            3.. => doc.select_block_at(x, y),
                            _ => {}
                        }
                    }
                    restyle |= interactive
                        || (hover_styles && hover != doc.doc.get_hover_node_id())
                        || cursor != doc.cursor();
                    selection_changed |= interactive;
                }
                Command::Key(event) => {
                    let focused = doc.focused();
                    doc.doc
                        .handle_ui_event(stamped(UiEventData::KeyDown(event.clone())));
                    doc.doc
                        .handle_ui_event(stamped(UiEventData::KeyUp(BlitzKeyEvent {
                            state: blitz_traits::events::KeyState::Released,
                            ..event
                        })));
                    doc.doc
                        .set_viewport_scroll(blitz_dom::Point { x: 0., y: 0. });
                    focus_moved |= doc.focused() != focused;
                    // Enter on a `<summary>` opens its details: a restyle
                    // lays out what changed, without a new viewport.
                    restyle = true;
                }
                Command::SelectAll => {
                    doc.select_all();
                    selection_changed = true;
                    restyle = true;
                }
                Command::Wheel { x, y, dx, dy } => {
                    let coords = PointerCoords {
                        page_x: x / zoom,
                        page_y: y / zoom,
                        client_x: x / zoom,
                        client_y: y / zoom,
                        screen_x: x / zoom,
                        screen_y: y / zoom,
                    };
                    doc.doc
                        .handle_ui_event(stamped(UiEventData::Wheel(BlitzWheelEvent {
                            delta: BlitzWheelDelta::Pixels((dx / zoom) as f64, (dy / zoom) as f64),
                            phase: Default::default(),
                            source: Default::default(),
                            coords,
                            buttons: MouseEventButtons::None,
                            mods: Default::default(),
                            element: Default::default(),
                        })));
                    // A box scrolled to its end passes the rest to the
                    // viewport, which is not scrolled here.
                    doc.doc
                        .set_viewport_scroll(blitz_dom::Point { x: 0., y: 0. });
                    restyle = true;
                }
                Command::SelectWord { x, y } => {
                    word = doc.select_word_at(x / zoom, y / zoom);
                    // Repaint even when the same text is selected elsewhere.
                    selection_changed = true;
                    restyle = true;
                }
                Command::ExtendWord { x, y } => {
                    if let Some(word) = word {
                        doc.extend_word_to(word, x / zoom, y / zoom);
                        selection_changed = true;
                        restyle = true;
                    }
                }
                Command::Paint { band, width, scale } => {
                    paints.insert(band, (width, scale));
                }
                Command::TextZoom(z) => {
                    doc.set_text_zoom(z);
                    relayout |= width > 0;
                }
                Command::Context { x, y } => contexts.push((x / zoom, y / zoom)),
                Command::Reveal(id) => fragment = Some(id),
                Command::Accessible(on) => {
                    wants_accessible = on;
                    if !on {
                        accessible = None;
                    }
                }
                Command::Thumbnail {
                    width: w,
                    max_height,
                    scale,
                } => {
                    // A collapsed reader has not measured the email yet.
                    if width == 0 {
                        width = THUMBNAIL_LAYOUT;
                        relayout = true;
                    }
                    thumbnail = Some((w, max_height, scale));
                }
            }
        }
        if relayout {
            height = doc.layout(width);
            // An email whose dark styles leave it light is read inverted.
            if let Some(html) = source.take()
                && doc.mostly_light()
            {
                let zoom = doc.text_zoom();
                // The light document (its DOM, styles and pictures) goes
                // before the inverted one is built, not after.
                drop(doc);
                doc = EmailDocument::with_policy(
                    &html,
                    inline.clone(),
                    blocked,
                    Tone::InvertedDark,
                    policy.clone(),
                );
                trackers_seen = None;
                doc.set_screen(screen.0, screen.1);
                doc.set_text_zoom(zoom);
                height = doc.layout(width);
            }
        } else if restyle && width > 0 {
            doc.resolve();
            height = doc.content_height();
        }
        let zoom = doc.zoom();
        let revision_now = doc.trackers_revision();
        if trackers_seen != Some(revision_now) {
            trackers_seen = Some(revision_now);
            let now = doc.blocked_trackers();
            if now != trackers_sent {
                trackers_sent = now.clone();
                if !send(Output::Trackers(now)) {
                    return;
                }
            }
        }
        // For screen readers: the email's structure, built again by a layout
        // (a narrower one can show other content), its boxes measured again
        // by a restyle. Only what changed is sent.
        if wants_accessible && width > 0 {
            if relayout || accessible.is_none() {
                let (tree, sources) = doc.accessible_tree();
                let tree = tree.scaled(zoom);
                if accessible.as_ref().is_none_or(|(sent, _)| *sent != tree)
                    && !send(Output::Accessible(tree.clone()))
                {
                    return;
                }
                accessible = Some((tree, sources));
            } else if restyle && let Some((tree, sources)) = &mut accessible {
                let bounds: Vec<Rect> = doc
                    .accessible_bounds(sources)
                    .into_iter()
                    .map(|b| b.scaled(zoom))
                    .collect();
                if tree.set_bounds(bounds) && !send(Output::AccessibleBounds(tree.bounds())) {
                    return;
                }
            }
        }
        if selection_changed {
            let now = doc.doc.get_selected_text().filter(|s| !s.is_empty());
            selection_changed = now != selection;
            selection = now;
        }
        if relayout || restyle || selection_changed {
            revision += 1;
            let scrollers = doc
                .scrollers()
                .into_iter()
                .map(|s| Scroller {
                    x: s.x * zoom,
                    y: s.y * zoom,
                    width: s.width * zoom,
                    height: s.height * zoom,
                    ..s
                })
                .collect();
            if !send(Output::State {
                revision,
                width,
                height: height * zoom,
                cursor: doc.cursor(),
                selection: selection.clone(),
                page: doc.page_color(),
                scrollers,
            }) {
                return;
            }
        }
        let reveal = fragment
            .and_then(|f| doc.fragment_box(&f).map(|b| (b, true)))
            .or_else(|| {
                focus_moved
                    .then(|| doc.focused_box().map(|b| (b, false)))
                    .flatten()
            });
        if let Some(((top, bottom), start)) = reveal
            && !send(Output::Reveal {
                top: top * zoom,
                bottom: bottom * zoom,
                start,
            })
        {
            return;
        }
        if pointed {
            let now = if left { None } else { doc.hovered_link() };
            if now != hovered {
                hovered = now.clone();
                if !send(Output::Hover(now)) {
                    return;
                }
            }
        }
        for url in doc.take_clicked() {
            if !send(Output::Open(url)) {
                return;
            }
        }
        for (x, y) in contexts {
            if !send(Output::Context(doc.context_at(x, y))) {
                return;
            }
        }
        if let Some((w, max_height, scale)) = thumbnail
            && width > 0
        {
            // Scale the content column, not the page around it, to the strip.
            let (left, column) = doc.content_column();
            let factor = w / column;
            let pw = (w * scale).ceil().clamp(1., 4096.) as u32;
            let ph = ((height * factor).min(max_height) * scale)
                .ceil()
                .clamp(1., 8192.) as u32;
            let (size, pixels) = padded_paint(pw, ph, |buffer| {
                doc.pixels_into(pw, ph, factor * scale, left, 0., buffer)
            });
            if !send(Output::Thumbnail {
                revision,
                size,
                content: (pw, ph),
                scale,
                pixels,
            }) {
                return;
            }
        }
        for (band, (w, scale)) in paints {
            // A request for an older width waits for the layout it belongs to.
            if w != width || width == 0 {
                continue;
            }
            let top = band as f32 * band_height(scale);
            let shown = height * zoom;
            if top >= shown {
                continue;
            }
            let rows = (shown - top).min(band_height(scale));
            let pw = (width as f32 * scale).ceil().clamp(1., 8192.) as u32;
            let ph = ((rows * scale).ceil() as u32).clamp(1, TILE);
            let (size, pixels) = padded_paint(pw, ph, |buffer| {
                let offset = (band * TILE) as f32 / (scale * zoom);
                doc.pixels_into(pw, ph, scale * zoom, 0., offset, buffer)
            });
            if !send(Output::Tile {
                band,
                revision,
                width,
                scale,
                size,
                pixels,
            }) {
                return;
            }
        }
    }
}

#[cfg(test)]
mod pad_tests {
    use super::*;
    use std::prelude::v1::test;

    /// Spread out in place, each row lands at its stride and everything
    /// else is transparent, with no second buffer made.
    #[test]
    fn pad_spreads_rows_in_place() {
        let (width, height) = (3u32, 5u32);
        let size = (padded(width), padded(height));
        let (got, pixels) = padded_paint(width, height, |mut buffer| {
            let room = buffer.capacity();
            for y in 0..height {
                for x in 0..width {
                    buffer.extend_from_slice(&[y as u8 + 1, x as u8 + 1, 7, 255]);
                }
            }
            assert_eq!(buffer.capacity(), room, "painted within the room given");
            buffer
        });
        assert_eq!(got, size);
        let stride = size.0 as usize * 4;
        assert_eq!(pixels.len(), stride * size.1 as usize);
        for y in 0..size.1 as usize {
            for x in 0..size.0 as usize {
                let p = &pixels[y * stride + x * 4..][..4];
                if x < width as usize && y < height as usize {
                    assert_eq!(p, [y as u8 + 1, x as u8 + 1, 7, 255], "({x}, {y})");
                } else {
                    assert_eq!(p, [0; 4], "({x}, {y})");
                }
            }
        }
    }
}
