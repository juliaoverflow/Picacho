//! The print preview: one message or several laid out on pages exactly as
//! they print, beside the layout's choices: the paper, its orientation,
//! the margins and scale, how each message's headers are laid out and
//! which fields they show, page numbers and a title at the foot of each
//! page, and (for several messages) whether each starts a page. From it
//! the messages are printed through the system's print dialog, or saved
//! as a PDF, an HTML page or plain text.
//!
//! The pages are laid out and drawn on a background thread
//! (`html::print::Laid`), again whenever a choice changes; a layout made
//! stale by a newer choice is cancelled. The messages are read whole one
//! at a time as they are laid out (a whole conversation can be hundreds),
//! and how many are done is shown meanwhile. Only the first
//! `PREVIEW_PAGES` pages are kept and drawn, within `PREVIEW_BYTES` of
//! pictures; the rest are only counted.
use super::tools::SaveFormat;
use super::*;
use crate::display::html::print::{Cancelled, Control, Laid};
use crate::manage::printing::{HeaderStyle, Margins, Paper, PrintOptions, PrintSource};
use std::sync::atomic::{AtomicBool, AtomicUsize};

/// What the preview reports.
pub(super) enum PreviewEvent {
    /// The choices changed: they are kept for next time.
    Changed(PrintOptions),
    /// Print with these choices.
    Print(PrintOptions),
    /// Save as this, with these choices.
    Save(SaveFormat, PrintOptions),
    Cancel,
}

/// How wide a page is shown, in logical pixels.
const PAGE_WIDTH: f32 = 440.;
/// The most pages drawn.
pub(super) const PREVIEW_PAGES: usize = 12;
/// The most bytes of page pictures kept at once.
const PREVIEW_BYTES: usize = 64 * 1024 * 1024;

/// Pages drawn on the background thread: (width, height, BGRA pixels)
/// each, how many pages there are, and whether some were left out.
struct Drawn {
    pages: Vec<(u32, u32, Vec<u8>)>,
    total: usize,
    truncated: bool,
    /// The page's size in PDF points.
    page: (f32, f32),
}

/// How often the count of messages laid out is shown again.
const PROGRESS_EVERY: Duration = Duration::from_millis(300);

/// Lays the messages of `source` out as `options` say (counting them in
/// `progress`) and draws the first pages for a screen of `scale` pixels
/// per logical pixel.
fn draw(
    source: &dyn PrintSource,
    options: &PrintOptions,
    scale: f32,
    cancel: &AtomicBool,
    progress: &AtomicUsize,
) -> anyhow::Result<Drawn> {
    let laid = Laid::layout(
        source,
        options,
        None,
        Control {
            cancel: Some(cancel),
            progress: Some(progress),
            keep: Some(PREVIEW_PAGES),
            ..Control::default()
        },
    )?;
    let page = laid.page_size();
    let shown = laid.page_count().min(PREVIEW_PAGES);
    let mut px_per_pt = PAGE_WIDTH * scale.clamp(1., 4.) / page.0;
    // Within the budget for all the pictures together.
    let bytes = |px: f32| (page.0 * px).ceil() * (page.1 * px).ceil() * 4. * shown as f32;
    let wanted = bytes(px_per_pt);
    if wanted > PREVIEW_BYTES as f32 {
        px_per_pt *= (PREVIEW_BYTES as f32 / wanted).sqrt();
    }
    let mut pages = Vec::with_capacity(shown);
    for i in 0..shown {
        if cancel.load(Ordering::Relaxed) {
            return Err(Cancelled.into());
        }
        if let Some(picture) = laid.picture(i, px_per_pt) {
            pages.push(picture);
        }
    }
    Ok(Drawn {
        pages,
        total: laid.page_count(),
        truncated: laid.truncated(),
        page,
    })
}

pub(super) struct PrintPreview {
    colors: Colors,
    source: Arc<dyn PrintSource>,
    options: PrintOptions,
    /// The pages drawn, and their size shown (logical pixels).
    pages: Vec<(Arc<RenderImage>, Size<Pixels>)>,
    /// How many pages there are (more than drawn, past `PREVIEW_PAGES`).
    total: usize,
    truncated: bool,
    /// Pages are being laid out; `again` once more when that's done, for
    /// choices made meanwhile.
    drawing: bool,
    again: bool,
    /// How many messages the layout in progress has laid out.
    progress: Arc<AtomicUsize>,
    /// The count is being shown again as it goes.
    ticking: bool,
    /// Stops the layout in progress.
    cancel: Arc<AtomicBool>,
    error: Option<String>,
    /// Something to know about what's printed (a conversation its server
    /// couldn't complete), shown above the pages.
    note: Option<String>,
    /// The window's pixels per logical pixel, pages are drawn for.
    scale: f32,
    scroll: ScrollHandle,
}
impl EventEmitter<PreviewEvent> for PrintPreview {}

impl Drop for PrintPreview {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        for (image, _) in self.pages.drain(..) {
            crate::display::textures::retire_rendered(image);
        }
    }
}

impl PrintPreview {
    pub(super) fn new(
        source: Arc<dyn PrintSource>,
        options: PrintOptions,
        colors: Colors,
        scale: f32,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut preview = Self {
            colors,
            source,
            options: options.normalized(),
            pages: Vec::new(),
            total: 0,
            truncated: false,
            drawing: false,
            again: false,
            progress: Arc::new(AtomicUsize::new(0)),
            ticking: false,
            cancel: Arc::new(AtomicBool::new(false)),
            error: None,
            note: None,
            scale,
            scroll: ScrollHandle::new(),
        };
        preview.redraw(cx);
        preview
    }

    /// Shows `note` above the pages.
    pub(super) fn set_note(&mut self, note: String, cx: &mut Context<Self>) {
        self.note = Some(note);
        cx.notify();
    }

    /// The note shown above the pages.
    #[cfg(test)]
    pub(super) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// The messages shown.
    pub(super) fn source(&self) -> Arc<dyn PrintSource> {
        self.source.clone()
    }

    /// The choices shown.
    #[cfg(test)]
    pub(super) fn options(&self) -> PrintOptions {
        self.options
    }

    /// How many pages there are, once laid out; and whether the layout is
    /// in progress.
    #[cfg(test)]
    pub(super) fn state(&self) -> (usize, usize, bool) {
        (self.total, self.pages.len(), self.drawing)
    }

    /// Lays the pages out again, after a change; one layout at a time, the
    /// one in progress cancelled.
    fn redraw(&mut self, cx: &mut Context<Self>) {
        if self.drawing {
            self.again = true;
            self.cancel.store(true, Ordering::Relaxed);
            return;
        }
        self.drawing = true;
        self.again = false;
        self.error = None;
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = cancel.clone();
        let progress = Arc::new(AtomicUsize::new(0));
        self.progress = progress.clone();
        let source = self.source.clone();
        let options = self.options;
        let scale = self.scale;
        self.tick(cx);
        cx.spawn(async move |this, cx| {
            let work = move || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    draw(source.as_ref(), &options, scale, &cancel, &progress)
                }))
                .unwrap_or_else(|_| {
                    Err(anyhow::anyhow!(t!(
                        "ui-something-went-wrong-while-doing-this"
                    )))
                })
            };
            // A thread of its own: laying out hundreds of messages takes
            // minutes, which would hold one of the shared pool's threads.
            // Tests lay out on their executor, which they wait for.
            #[cfg(not(test))]
            let drawn = {
                let (sent, received) = futures::channel::oneshot::channel();
                let started = crate::sys::thread::Builder::new()
                    .name("print-preview".into())
                    .spawn(move || {
                        let _ = sent.send(work());
                    });
                match started {
                    Ok(_) => received.await.unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    }),
                    Err(e) => Err(e.into()),
                }
            };
            #[cfg(test)]
            let drawn = cx.background_executor().spawn(async move { work() }).await;
            let _ = this.update(cx, |this, cx| {
                this.drawing = false;
                if this.again {
                    this.redraw(cx);
                } else {
                    match drawn {
                        Ok(drawn) => this.show(drawn),
                        Err(e) if e.is::<Cancelled>() => {}
                        Err(e) => this.error = Some(format!("{e:#}")),
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Shows the count of messages laid out again every `PROGRESS_EVERY`
    /// while several are being laid out.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.ticking || self.source.len() < 2 {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PROGRESS_EVERY).await;
                let going = this.update(cx, |this, cx| {
                    if this.drawing {
                        cx.notify();
                    } else {
                        this.ticking = false;
                    }
                    this.drawing
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Shows pages just drawn, letting go of those shown before.
    fn show(&mut self, drawn: Drawn) {
        for (image, _) in self.pages.drain(..) {
            crate::display::textures::retire_rendered(image);
        }
        let shown_h = PAGE_WIDTH * drawn.page.1 / drawn.page.0.max(1.);
        for (w, h, pixels) in drawn.pages {
            let Some(buffer) = image::RgbaImage::from_raw(w, h, pixels) else {
                continue;
            };
            let image = Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]));
            self.pages.push((image, size(px(PAGE_WIDTH), px(shown_h))));
        }
        self.total = drawn.total;
        self.truncated = drawn.truncated;
    }

    /// Changes the choices with `change`; laid out again if they differ.
    fn change(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut PrintOptions)) {
        let before = self.options;
        change(&mut self.options);
        self.options = self.options.normalized();
        if self.options != before {
            cx.emit(PreviewEvent::Changed(self.options));
            self.redraw(cx);
        }
    }

    /// Sets the choices as a person would, for tests.
    #[cfg(test)]
    pub(super) fn set_options(&mut self, options: PrintOptions, cx: &mut Context<Self>) {
        self.change(cx, |o| *o = options);
    }

    fn section(&self, title: &str) -> Div {
        let c = self.colors;
        div()
            .mt_3()
            .mb_1()
            .text_size(c.ts(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.muted))
            .child(title.to_owned())
    }

    /// A choice among several, chosen when `on`.
    fn chip(
        &self,
        id: String,
        label: impl Into<SharedString>,
        on: bool,
        cx: &mut Context<Self>,
        set: impl Fn(&mut PrintOptions) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector.clone())
            .h(px(26.))
            .px_2()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(if on { c.accent } else { c.border }))
            .when(on, |d| d.bg(rgb(c.soft)).text_color(rgb(c.accent)))
            .text_size(c.ts(12.))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(label.into())
            .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |o| set(o))))
    }

    /// A choice on or off.
    fn check(
        &self,
        id: String,
        label: impl Into<SharedString>,
        on: bool,
        cx: &mut Context<Self>,
        flip: impl Fn(&mut PrintOptions) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector.clone())
            .py(px(3.))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_size(c.ts(12.))
            .child(
                div()
                    .size(px(16.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(rgb(if on { c.accent } else { c.muted }))
                    .bg(rgb(if on { c.accent } else { c.surface }))
                    .when(on, |d| d.child(icon_el("check", 12., c.on_accent))),
            )
            .child(label.into())
            .on_click(cx.listener(move |this, _, _, cx| this.change(cx, |o| flip(o))))
    }

    fn button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        icon: &str,
        primary: bool,
        cx: &mut Context<Self>,
        on: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        let fg = if primary { c.on_accent } else { c.text };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .h(px(30.))
            .px_3()
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(radius_sm()))
            .text_size(c.ts(12.))
            .when(primary, |d| {
                d.bg(rgb(c.accent))
                    .text_color(rgb(c.on_accent))
                    .font_weight(FontWeight::SEMIBOLD)
                    .hover(move |s| s.bg(rgb(c.accent_hover)))
            })
            .when(!primary, |d| {
                d.border_1()
                    .border_color(rgb(c.border))
                    .hover(move |s| s.bg(rgb(c.soft)))
            })
            .cursor_pointer()
            .when(!icon.is_empty(), |d| d.child(icon_el(icon, 13., fg)))
            .child(label.into())
            .on_click(cx.listener(move |this, _, _, cx| on(this, cx)))
    }

    /// The choices, beside the pages.
    fn choices(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.colors;
        let o = self.options;
        let row = || div().flex().flex_wrap().gap_1();
        let mut paper = row();
        for p in Paper::ALL {
            paper = paper.child(self.chip(
                format!("print-paper-{p:?}").to_lowercase(),
                p.label(),
                o.paper == p,
                cx,
                move |o| o.paper = p,
            ));
        }
        let orientation = row()
            .child(self.chip(
                "print-portrait".into(),
                t!("print-portrait"),
                !o.landscape,
                cx,
                |o| o.landscape = false,
            ))
            .child(self.chip(
                "print-landscape".into(),
                t!("print-landscape"),
                o.landscape,
                cx,
                |o| o.landscape = true,
            ));
        let mut margins = row();
        for m in Margins::ALL {
            margins = margins.child(self.chip(
                format!("print-margins-{m:?}").to_lowercase(),
                m.label(),
                o.margins == m,
                cx,
                move |o| o.margins = m,
            ));
        }
        let scale = row()
            .items_center()
            .child(
                self.chip("print-smaller".into(), "−", false, cx, |o| {
                    o.step_scale(-1)
                })
                .w(px(30.))
                .when(o.scale <= PrintOptions::SCALES[0], |d| d.opacity(0.4)),
            )
            .child(
                div()
                    .id("print-scale")
                    .debug_selector(|| "print-scale".into())
                    .min_w(px(52.))
                    .text_center()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(format!("{}%", o.scale)),
            )
            .child(
                self.chip("print-larger".into(), "+", false, cx, |o| o.step_scale(1))
                    .w(px(30.))
                    .when(
                        o.scale >= PrintOptions::SCALES[PrintOptions::SCALES.len() - 1],
                        |d| d.opacity(0.4),
                    ),
            )
            .when(o.scale != 100, |d| {
                d.child(
                    self.chip("print-actual-size".into(), "100%", false, cx, |o| {
                        o.scale = 100
                    }),
                )
            });
        let mut header = row();
        for h in HeaderStyle::ALL {
            header = header.child(self.chip(
                format!("print-header-{h:?}").to_lowercase(),
                h.label(),
                o.header == h,
                cx,
                move |o| o.header = h,
            ));
        }
        let fields = div()
            .flex()
            .flex_col()
            .when(o.header == HeaderStyle::None, |d| d.opacity(0.45))
            .child(self.check(
                "print-field-from".into(),
                t!("html-print-from"),
                o.fields.from,
                cx,
                |o| o.fields.from = !o.fields.from,
            ))
            .child(self.check(
                "print-field-to".into(),
                t!("html-print-to"),
                o.fields.to,
                cx,
                |o| o.fields.to = !o.fields.to,
            ))
            .child(self.check(
                "print-field-cc".into(),
                t!("html-print-cc"),
                o.fields.cc,
                cx,
                |o| o.fields.cc = !o.fields.cc,
            ))
            .child(self.check(
                "print-field-date".into(),
                t!("html-print-date"),
                o.fields.date,
                cx,
                |o| o.fields.date = !o.fields.date,
            ))
            .child(self.check(
                "print-field-attachments".into(),
                t!("html-print-attachments"),
                o.fields.attachments,
                cx,
                |o| o.fields.attachments = !o.fields.attachments,
            ))
            .child(self.check(
                "print-field-message-id".into(),
                t!("print-message-id"),
                o.fields.message_id,
                cx,
                |o| o.fields.message_id = !o.fields.message_id,
            ));
        let footer = div()
            .flex()
            .flex_col()
            .child(self.check(
                "print-page-numbers".into(),
                t!("print-page-numbers"),
                o.page_numbers,
                cx,
                |o| o.page_numbers = !o.page_numbers,
            ))
            .child(self.check(
                "print-footer-title".into(),
                t!("print-title-and-date"),
                o.footer_title,
                cx,
                |o| o.footer_title = !o.footer_title,
            ));
        div()
            .id("print-choices")
            .debug_selector(|| "print-choices".into())
            .w(px(270.))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .px_4()
            .pb_4()
            .border_r_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .child(self.section(t!("print-paper")))
            .child(paper)
            .child(self.section(t!("print-orientation")))
            .child(orientation)
            .child(self.section(t!("print-margins")))
            .child(margins)
            .child(self.section(t!("print-scale")))
            .child(scale)
            .child(self.section(t!("print-headers")))
            .child(header)
            .child(div().mt_1().child(fields))
            .child(self.section(t!("print-footer")))
            .child(footer)
            .when(self.source.len() > 1, |d| {
                d.child(self.section(t!("print-messages")))
                    .child(self.check(
                        "print-contents".into(),
                        t!("print-contents-page"),
                        o.contents,
                        cx,
                        |o| o.contents = !o.contents,
                    ))
                    .child(self.check(
                        "print-new-page-each".into(),
                        t!("print-each-on-a-new-page"),
                        o.new_page_each,
                        cx,
                        |o| o.new_page_each = !o.new_page_each,
                    ))
            })
            .child(self.section("PDF"))
            .child(self.check(
                "print-archival".into(),
                t!("print-archival"),
                o.archival,
                cx,
                |o| o.archival = !o.archival,
            ))
    }

    /// What the layout in progress says: how many messages of how many
    /// are laid out, when there are several.
    fn laying_out(&self) -> String {
        let count = self.source.len();
        if count > 1 {
            t!(
                "print-laying-out-messages",
                done = self.progress.load(Ordering::Relaxed).min(count),
                count = count
            )
        } else {
            t!("print-laying-out").to_owned()
        }
    }

    /// The pages, as they print.
    fn pages(&self) -> AnyElement {
        let c = self.colors;
        let mut column = div()
            .w_full()
            .py_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_4();
        if let Some(note) = &self.note {
            column = column.child(
                div()
                    .id("print-preview-note")
                    .debug_selector(|| "print-preview-note".into())
                    .max_w(px(PAGE_WIDTH))
                    .px_3()
                    .py_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.raised))
                    .border_1()
                    .border_color(rgb(c.border))
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.warning))
                    .child(note.clone()),
            );
        }
        if let Some(error) = &self.error {
            column = column.child(
                div()
                    .id("print-preview-error")
                    .debug_selector(|| "print-preview-error".into())
                    .px_4()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.danger))
                    .child(error.clone()),
            );
        } else if self.pages.is_empty() {
            column = column.child(
                div()
                    .pt_8()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .child(spinner(16., c.muted))
                    .child(self.laying_out()),
            );
        }
        for (i, (image, shown)) in self.pages.iter().enumerate() {
            column = column.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(("print-page", i))
                            .debug_selector(move || format!("print-page-{i}"))
                            .w(shown.width)
                            .h(shown.height)
                            .flex_shrink_0()
                            .bg(rgb(0xffffff))
                            .shadow_md()
                            .border_1()
                            .border_color(rgb(c.border))
                            .child(img(image.clone()).size_full()),
                    )
                    .child(
                        div()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(t!("print-page-of", page = i + 1, count = self.total)),
                    ),
            );
        }
        if self.total > self.pages.len() && !self.pages.is_empty() {
            column = column.child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!(
                        "print-more-pages-not-shown",
                        count = self.total - self.pages.len()
                    )),
            );
        }
        if self.truncated {
            column = column.child(
                div()
                    .px_4()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.warning))
                    .child(t!("print-too-many-pages")),
            );
        }
        div()
            .id("print-pages")
            .debug_selector(|| "print-pages".into())
            .track_scroll(&self.scroll)
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .bg(rgb(c.bg))
            .relative()
            .child(column)
            .when(self.drawing && !self.pages.is_empty(), |d| {
                d.child(
                    div()
                        .absolute()
                        .top_2()
                        .right_4()
                        .px_2()
                        .py_1()
                        .rounded(px(radius_sm()))
                        .bg(rgb(c.raised))
                        .border_1()
                        .border_color(rgb(c.border))
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(spinner(12., c.muted))
                        .child(if self.source.len() > 1 {
                            self.laying_out()
                        } else {
                            t!("print-updating").to_owned()
                        }),
                )
            })
            .into_any_element()
    }
}

impl Render for PrintPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Moved to a screen of another density: drawn again for it.
        let scale = window.scale_factor();
        if (scale - self.scale).abs() > 0.01 {
            self.scale = scale;
            self.redraw(cx);
        }
        let c = self.colors;
        let summary = if self.total == 0 {
            t!("print-message-count", count = self.source.len())
        } else {
            t!(
                "print-summary",
                count = self.source.len(),
                pages = self.total
            )
        };
        let footer = div()
            .flex_shrink_0()
            .px_5()
            .py_3()
            .border_t_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div()
                    .id("print-summary")
                    .debug_selector(|| "print-summary".into())
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(summary),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("print-save-as")),
            )
            .child(self.button(
                "print-save-pdf",
                "PDF",
                "download",
                false,
                cx,
                |this, cx| cx.emit(PreviewEvent::Save(SaveFormat::Pdf, this.options)),
            ))
            .child(
                self.button("print-save-html", "HTML", "code", false, cx, |this, cx| {
                    cx.emit(PreviewEvent::Save(SaveFormat::Html, this.options))
                }),
            )
            .child(self.button(
                "print-save-text",
                t!("print-text"),
                "text",
                false,
                cx,
                |this, cx| cx.emit(PreviewEvent::Save(SaveFormat::Text, this.options)),
            ))
            .child(div().w(px(8.)))
            .child(self.button(
                "print-cancel",
                t!("tools-cancel"),
                "",
                false,
                cx,
                |_, cx| cx.emit(PreviewEvent::Cancel),
            ))
            .child(self.button(
                "print-print",
                t!("print-print"),
                "print",
                true,
                cx,
                |this, cx| cx.emit(PreviewEvent::Print(this.options)),
            ));
        div()
            .id("print-preview")
            .debug_selector(|| "print-preview".into())
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.choices(cx))
                    .child(self.pages()),
            )
            .child(footer)
    }
}
