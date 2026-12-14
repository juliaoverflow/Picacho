//! The attachment preview (`Modal::AttachmentPreview`): an attachment shown
//! inside Picacho, read only, so one from a stranger can be looked at
//! without opening it in another app.
//!
//! - PDFs: their pages, drawn by a renderer kept apart from the window
//!   (`manage::preview::pdf`), a few at a time as they scroll into view,
//!   zoomed; and their text.
//! - Text and code: line by line, code coloured, long lines wrapped or
//!   scrolled sideways; characters that would disguise text shown as codes.
//! - CSV and TSV: a table, and its text.
//! - Documents (Word, Excel, PowerPoint, OpenDocument, Rich Text, HTML) and
//!   archives: their text; an HTML file's source too.
//!
//! Long texts and tables are virtualized (only the rows in view are laid
//! out), and only `MAX_CACHED_PAGE_BYTES` of drawn pages are kept.
use super::*;
use crate::manage::preview::{
    Content, Kind, Prepared, Shown,
    code::Token,
    csv::Table,
    office::{self, Block},
    pdf::{self, Failure, Info},
};
use std::collections::VecDeque;

/// What the preview asks of the window.
pub(super) enum PreviewEvent {
    /// Save the attachment.
    Save,
    /// Open it in another app (as the reader's Open does).
    OpenElsewhere,
    /// Text was copied to the clipboard.
    Copied,
}

/// What the preview shows of the attachment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum View {
    Pages,
    Text,
    Table,
    Source,
    /// A word-processing document with its structure.
    Formatted,
}

impl View {
    fn label(self) -> &'static str {
        match self {
            Self::Pages => t!("preview-pages"),
            Self::Text => t!("preview-text"),
            Self::Table => t!("preview-table"),
            Self::Source => t!("preview-source"),
            Self::Formatted => t!("preview-document"),
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::Pages => "preview-view-pages",
            Self::Text => "preview-view-text",
            Self::Table => "preview-view-table",
            Self::Source => "preview-view-source",
            Self::Formatted => "preview-view-document",
        }
    }
}

/// The preview's width in the window (a dialog), in logical pixels.
pub(super) const MODAL_WIDTH: f32 = 1100.;
pub(super) const MODAL_HEIGHT: f32 = 780.;
/// Zoom levels for PDF pages, as a share of the width that fits.
const ZOOMS: [f32; 9] = [0.5, 0.67, 0.75, 0.9, 1.0, 1.25, 1.5, 2.0, 3.0];
const FIT: usize = 4;
/// The most bytes of drawn pages kept (BGRA), the least recently shown
/// let go of first. Each is in the window's atlas as well, which on a
/// phone is the same memory: less there.
const MAX_CACHED_PAGE_BYTES: usize = if cfg!(any(target_os = "android", target_os = "ios")) {
    48 << 20
} else {
    192 << 20
};
/// The most pages being drawn at once, and waiting to be.
const MAX_IN_FLIGHT: usize = 2;
const MAX_QUEUED: usize = 6;
/// The widest page shown at the fitting zoom.
const MAX_FIT_WIDTH: f32 = 1000.;
/// Page pictures are asked for in widths of this many pixels, so a
/// slight resize doesn't draw them all again.
const WIDTH_STEP: f32 = 64.;
/// Rows: a text line's height, and a table row's.
const LINE_HEIGHT: f32 = 19.;
const ROW_HEIGHT: f32 = 28.;

/// The text of a PDF, read when first shown: page by page by its renderer
/// (`Reading(pages read, pages)`), or by the search index's reader where
/// the renderer couldn't open it.
enum PdfText {
    NotRead,
    Reading(usize, usize),
    Read(Shown),
    Failed(String),
}

/// A PDF's pages, and those drawn.
struct Pages {
    /// Its pages (and the renderer drawing them), or why they can't be
    /// shown (a password asked for, among others).
    open: Result<(Info, pdf::Service), Failure>,
    /// Drawn pages: picture and the width in pixels it was drawn at.
    images: HashMap<usize, (Arc<RenderImage>, u32)>,
    /// Drawn pages, least recently shown first, and their bytes in all.
    order: VecDeque<usize>,
    cached: usize,
    /// Pages being drawn (at this width), waiting to be, and that failed.
    drawing: HashMap<usize, u32>,
    queued: VecDeque<usize>,
    failed: HashMap<usize, String>,
    text: PdfText,
}

impl Pages {
    /// Whether it asks for a password (or another one).
    fn locked(&self) -> bool {
        matches!(
            self.open,
            Err(Failure::Said(
                pdf::Problem::Encrypted | pdf::Problem::WrongPassword
            ))
        )
    }

    fn retire_all(&mut self) {
        for (_, (image, _)) in self.images.drain() {
            crate::display::textures::retire_rendered(image);
        }
        self.order.clear();
        self.cached = 0;
    }
}

enum State {
    Loading,
    Failed(String),
    Ready,
}

pub(super) struct AttachmentPreview {
    colors: Colors,
    /// The attachment's name, and as shown: a name from mail may hold
    /// characters that reorder it ("invoice", U+202E, "fdp.exe" shows as
    /// "invoiceexe.pdf"), shown here as codes.
    name: String,
    shown_name: String,
    size: usize,
    kind: Kind,
    /// A phone's sheet rather than a dialog.
    phone: bool,
    state: State,
    view: View,
    wrap: bool,
    /// What can be shown: text (of text, code, a document, a table), an
    /// HTML file's source, a table, a PDF's pages.
    text: Option<Shown>,
    source: Option<Shown>,
    table: Option<Arc<Table>>,
    pages: Option<Pages>,
    /// A word-processing document's blocks; a workbook's sheets, and the
    /// one shown (as `table`).
    formatted: Option<Arc<office::Document>>,
    sheets: Option<Arc<office::Sheets>>,
    sheet: usize,
    /// The PDF's bytes, for its text and opening it with a password.
    pdf_bytes: Option<Arc<Vec<u8>>>,
    /// A password-protected PDF's password field (made when first shown,
    /// with the window), what Enter in it does, and whether it's being
    /// tried.
    password: Option<Entity<InputState>>,
    password_subscription: Option<Subscription>,
    unlocking: bool,
    zoom: usize,
    /// The window's pixels per logical pixel, and the preview's width.
    scale: f32,
    width: f32,
    /// Lists: wrapped text and PDF pages (rows of their own heights), and
    /// text that doesn't wrap and tables (rows of one height).
    wrapped: ListState,
    /// What `wrapped` was last set up for: its view and row count.
    wrapped_for: (View, usize),
    page_list: ListState,
    blocks: ListState,
    lines: UniformListScrollHandle,
    rows: UniformListScrollHandle,
    /// The PDF page to show first (from 0): a citation's.
    start_page: Option<usize>,
}
impl EventEmitter<PreviewEvent> for AttachmentPreview {}

impl Drop for AttachmentPreview {
    fn drop(&mut self) {
        if let Some(pages) = self.pages.as_mut() {
            pages.retire_all();
        }
    }
}

impl AttachmentPreview {
    pub(super) fn new(name: String, size: usize, kind: Kind, colors: Colors, phone: bool) -> Self {
        let shown_name = crate::manage::preview::text::sanitize(&name).0;
        Self {
            colors,
            name,
            shown_name,
            size,
            kind,
            phone,
            state: State::Loading,
            view: first_view(kind),
            // Prose wraps; code and plain text keep their lines.
            wrap: matches!(kind, Kind::Document | Kind::Word { .. }),
            text: None,
            source: None,
            table: None,
            pages: None,
            formatted: None,
            sheets: None,
            sheet: 0,
            pdf_bytes: None,
            password: None,
            password_subscription: None,
            unlocking: false,
            zoom: FIT,
            scale: 1.,
            width: MODAL_WIDTH,
            wrapped: ListState::new(0, ListAlignment::Top, px(800.)),
            wrapped_for: (View::Text, 0),
            page_list: ListState::new(0, ListAlignment::Top, px(1200.)),
            blocks: ListState::new(0, ListAlignment::Top, px(800.)),
            lines: UniformListScrollHandle::new(),
            rows: UniformListScrollHandle::new(),
            start_page: None,
        }
    }

    /// Shows PDF page `page` (from 0) first, once the PDF is open.
    pub(super) fn start_at_page(&mut self, page: usize) {
        self.start_page = Some(page);
        if let Some(Ok((info, _))) = self.pages.as_ref().map(|p| &p.open) {
            self.page_list.scroll_to(ListOffset {
                item_ix: page.min(info.count.saturating_sub(1)),
                offset_in_item: px(0.),
            });
        }
    }

    /// The page shown first (for tests).
    #[cfg(test)]
    pub(super) fn first_page(&self) -> Option<usize> {
        self.start_page
    }

    /// The attachment's name as shown, the dialog's title.
    pub(super) fn shown_name(&self) -> &str {
        &self.shown_name
    }

    /// The view shown, and whether it is still loading (for tests).
    #[cfg(test)]
    pub(super) fn state(&self) -> (View, bool) {
        (self.view, matches!(self.state, State::Loading))
    }

    /// PDF pages drawn, and failed (for tests).
    #[cfg(test)]
    pub(super) fn drawn(&self) -> (usize, usize) {
        self.pages
            .as_ref()
            .map_or((0, 0), |p| (p.images.len(), p.failed.len()))
    }

    /// The text the view shows, joined (for tests).
    #[cfg(test)]
    pub(super) fn shown(&self) -> Option<String> {
        self.shown_text().map(|s| s.lines.joined())
    }

    /// Zooms as the toolbar's buttons do (for tests).
    #[cfg(test)]
    pub(super) fn zoom_by(&mut self, step: isize, cx: &mut Context<Self>) {
        let zoom = self.zoom.saturating_add_signed(step);
        self.set_zoom(zoom, cx);
    }

    /// Whether a password is asked for, and whether one is being tried
    /// (for tests).
    #[cfg(test)]
    pub(super) fn password_state(&self) -> (bool, bool) {
        (
            self.pages.as_ref().is_some_and(Pages::locked),
            self.unlocking,
        )
    }

    /// Types `password` and presses Open (for tests).
    #[cfg(test)]
    pub(super) fn try_password(&mut self, password: &str, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = self.password.clone() {
            field.update(cx, |state, cx| state.set_value(password.to_owned(), w, cx));
            self.unlock(w, cx);
        }
    }

    /// The table shown's cell (for tests).
    #[cfg(test)]
    pub(super) fn cell(&self, row: usize, col: usize) -> Option<String> {
        let table = self.table.as_ref()?;
        (row < table.len()).then(|| table.row(row).get(col).map(str::to_owned))?
    }

    /// The document's blocks (for tests).
    #[cfg(test)]
    pub(super) fn block_count(&self) -> usize {
        self.formatted.as_ref().map_or(0, |d| d.blocks.len())
    }

    /// Copies the text shown, as Copy Text does (for tests).
    #[cfg(test)]
    pub(super) fn copy(&mut self, cx: &mut Context<Self>) {
        self.copy_text(cx);
    }

    /// Shows the attachment, now ready (or why it can't be).
    pub(super) fn loaded(&mut self, prepared: Result<Prepared, String>, cx: &mut Context<Self>) {
        let prepared = match prepared {
            Ok(p) => p,
            Err(e) => {
                self.state = State::Failed(e);
                cx.notify();
                return;
            }
        };
        // Converted by the server: shown as what it became.
        if self.kind != prepared.kind {
            self.view = first_view(prepared.kind);
            self.wrap = matches!(prepared.kind, Kind::Document | Kind::Word { .. });
        }
        self.kind = prepared.kind;
        match prepared.content {
            Content::Pdf { pages, bytes } => {
                let open = pages;
                if let Ok((info, _)) = &open {
                    self.page_list.reset(page_rows(info));
                    if let Some(page) = self.start_page {
                        self.page_list.scroll_to(ListOffset {
                            item_ix: page.min(info.count.saturating_sub(1)),
                            offset_in_item: px(0.),
                        });
                    }
                }
                // Pages that can't be shown (but not for want of a
                // password): their text instead.
                let failed = open.as_ref().is_err_and(|e| {
                    !matches!(
                        e,
                        Failure::Said(pdf::Problem::Encrypted | pdf::Problem::WrongPassword)
                    )
                });
                self.pages = Some(Pages {
                    open,
                    images: HashMap::new(),
                    order: VecDeque::new(),
                    cached: 0,
                    drawing: HashMap::new(),
                    queued: VecDeque::new(),
                    failed: HashMap::new(),
                    text: PdfText::NotRead,
                });
                // Kept only for a PDF that didn't open (its text read
                // another way, or a password tried): one that did is read
                // through its renderer.
                let opened = self.pages.as_ref().is_some_and(|p| p.open.is_ok());
                self.pdf_bytes = (!opened).then_some(bytes);
                if failed {
                    self.set_view(View::Text, cx);
                }
            }
            Content::Text(shown) => self.text = Some(shown),
            Content::Table(table, shown) => {
                self.table = Some(table);
                self.text = Some(shown);
            }
            Content::Formatted(doc, text) => {
                self.blocks.reset(doc.blocks.len());
                self.formatted = Some(doc);
                self.text = Some(text);
            }
            Content::Workbook(sheets, text) => {
                self.table = sheets.first().map(|(_, t)| t.clone());
                self.sheets = Some(sheets);
                self.sheet = 0;
                self.text = Some(text);
            }
            Content::Document(text, source) => {
                // An HTML file with no text: its source.
                if text.lines.lines.iter().all(|l| l.trim().is_empty()) && source.is_some() {
                    self.view = View::Source;
                }
                self.text = Some(text);
                self.source = source;
            }
        }
        self.state = State::Ready;
        cx.notify();
    }

    /// The views this attachment has.
    fn views(&self) -> Vec<View> {
        match self.kind {
            Kind::Pdf => vec![View::Pages, View::Text],
            Kind::Table { .. } | Kind::Sheet { .. } => vec![View::Table, View::Text],
            Kind::Word { .. } => vec![View::Formatted, View::Text],
            Kind::Document if self.source.is_some() => vec![View::Text, View::Source],
            _ => vec![View::Text],
        }
    }

    pub(super) fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        if view == View::Text {
            self.read_pdf_text(cx);
        }
        cx.notify();
    }

    /// Reads a PDF's text, once: page by page by its renderer, in its
    /// sandbox (the most recent request first, so pages in view still
    /// come first); or, where the renderer couldn't open it (but not for
    /// want of a password), as the search index reads it.
    fn read_pdf_text(&mut self, cx: &mut Context<Self>) {
        let Some(pages) = self.pages.as_mut() else {
            return;
        };
        if !matches!(pages.text, PdfText::NotRead) || pages.locked() {
            return;
        }
        match &pages.open {
            Ok((info, service)) => {
                let service = service.clone();
                let count = info.sizes.len();
                pages.text = PdfText::Reading(0, count);
                cx.spawn(async move |this, cx| {
                    let mut text = String::new();
                    let mut stopped = None;
                    for i in 0..count {
                        match service.text(i).await {
                            Ok(Ok(page)) => {
                                if i > 0 {
                                    text.push_str("\n\n");
                                }
                                text.push_str(&page);
                            }
                            // A page that couldn't be read: the rest still are.
                            Ok(Err(Failure::Said(_) | Failure::Slow)) => {}
                            Ok(Err(e)) => {
                                stopped = Some(e);
                                break;
                            }
                            // The preview closed.
                            Err(_) => return,
                        }
                        if text.len() >= crate::manage::preview::text::MAX_TEXT {
                            break;
                        }
                        let open = this.update(cx, |this, cx| {
                            if let Some(pages) = this.pages.as_mut() {
                                pages.text = PdfText::Reading(i + 1, count);
                            }
                            cx.notify();
                        });
                        if open.is_err() {
                            return;
                        }
                    }
                    let lines = cx
                        .background_executor()
                        .spawn(async move {
                            (!text.trim().is_empty())
                                .then(|| crate::manage::preview::text::Lines::new(&text))
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if let Some(pages) = this.pages.as_mut() {
                            pages.text = match (lines, stopped) {
                                (Some(lines), _) => PdfText::Read(Shown {
                                    lines: Arc::new(lines),
                                    spans: None,
                                    encoding: None,
                                }),
                                (None, Some(e)) => PdfText::Failed(e.to_string()),
                                (None, None) => {
                                    PdfText::Failed(t!("preview-pdf-no-text").to_owned())
                                }
                            };
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
            Err(_) => {
                let Some(bytes) = self.pdf_bytes.clone() else {
                    return;
                };
                pages.text = PdfText::Reading(0, 0);
                let name = self.name.clone();
                cx.spawn(async move |this, cx| {
                    let read = cx
                        .background_executor()
                        .spawn(async move {
                            crate::manage::preview::document_text(&bytes, "application/pdf", &name)
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if let Some(pages) = this.pages.as_mut() {
                            pages.text = match read {
                                Ok(lines) => PdfText::Read(Shown {
                                    lines: Arc::new(lines),
                                    spans: None,
                                    encoding: None,
                                }),
                                Err(e) => PdfText::Failed(e.to_string()),
                            };
                        }
                        cx.notify();
                    });
                })
                .detach();
            }
        }
    }

    /// Tries the password typed: opened in a new renderer on a background
    /// thread; the field is emptied, and the password kept only by that
    /// renderer (wiped from memory when it goes).
    fn unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(field), Some(bytes)) = (self.password.clone(), self.pdf_bytes.clone()) else {
            return;
        };
        if self.unlocking {
            return;
        }
        let typed = zeroize::Zeroizing::new(field.read(cx).value().to_string());
        if typed.is_empty() {
            return;
        }
        field.update(cx, |state, cx| state.set_value("", window, cx));
        self.unlocking = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let opened = cx
                .background_executor()
                .spawn(async move {
                    pdf::Renderer::open_with_password(bytes, typed).and_then(|(renderer, info)| {
                        pdf::Service::start(renderer)
                            .map(|service| (info, service))
                            .map_err(|_| Failure::Stopped)
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| this.unlocked(opened, cx));
        })
        .detach();
    }

    fn unlocked(&mut self, opened: Result<(Info, pdf::Service), Failure>, cx: &mut Context<Self>) {
        self.unlocking = false;
        let Some(pages) = self.pages.as_mut() else {
            return;
        };
        if let Ok((info, _)) = &opened {
            self.page_list.reset(page_rows(info));
            pages.text = PdfText::NotRead;
            pages.failed.clear();
            self.password = None;
            self.password_subscription = None;
            self.pdf_bytes = None;
        }
        pages.open = opened;
        if self.view == View::Text {
            self.read_pdf_text(cx);
        }
        cx.notify();
    }

    /// The password field's focus, while one is asked for (for the phone's
    /// keyboard).
    pub(super) fn password_focus(&self, cx: &App) -> Option<FocusHandle> {
        self.password.as_ref().map(|p| p.read(cx).focus_handle(cx))
    }

    /// The password form, its field made with the window when first shown.
    fn password_form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = self.colors;
        let field = match &self.password {
            Some(field) => field.clone(),
            None => {
                let field = super::input(t!("preview-pdf-password"), true, window, cx);
                self.password_subscription =
                    Some(
                        cx.subscribe_in(&field, window, |this, _, event: &InputEvent, w, cx| {
                            if matches!(event, InputEvent::PressEnter { .. }) {
                                this.unlock(w, cx);
                            }
                        }),
                    );
                field.update(cx, |state, cx| state.focus(window, cx));
                self.password = Some(field.clone());
                field
            }
        };
        let wrong = self
            .pages
            .as_ref()
            .is_some_and(|p| matches!(p.open, Err(Failure::Said(pdf::Problem::WrongPassword))));
        let unlocking = self.unlocking;
        self.centered(
            div()
                .id("preview-password")
                .debug_selector(|| "preview-password".into())
                .w_full()
                .max_w(px(360.))
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .child(icon_el("lock", 28., c.muted))
                .child(
                    div()
                        .text_center()
                        .text_color(rgb(c.text))
                        .child(t!("preview-pdf-encrypted-ask")),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(Input::new(&field)))
                        .child(if unlocking {
                            div()
                                .size(px(28.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(spinner(16., c.muted))
                                .into_any_element()
                        } else {
                            self.button(
                                "preview-unlock",
                                t!("preview-pdf-unlock"),
                                "lock-open",
                                cx,
                                |this, w, cx| this.unlock(w, cx),
                            )
                            .into_any_element()
                        }),
                )
                .when(wrong && !unlocking, |d| {
                    d.child(
                        div()
                            .id("preview-wrong-password")
                            .debug_selector(|| "preview-wrong-password".into())
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(t!("preview-pdf-wrong-password")),
                    )
                })
                .child(
                    div()
                        .text_center()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("preview-pdf-password-kept")),
                ),
        )
    }

    /// The text the view shows, if it shows text.
    fn shown_text(&self) -> Option<&Shown> {
        match self.view {
            View::Source => self.source.as_ref(),
            View::Formatted => self.text.as_ref(),
            View::Text | View::Table => match self.pages.as_ref().map(|p| &p.text) {
                Some(PdfText::Read(shown)) => Some(shown),
                Some(_) => None,
                None => self.text.as_ref(),
            },
            View::Pages => None,
        }
    }

    fn copy_text(&mut self, cx: &mut Context<Self>) {
        if let Some(shown) = self.shown_text() {
            cx.write_to_clipboard(ClipboardItem::new_string(shown.lines.joined()));
            cx.emit(PreviewEvent::Copied);
        }
    }

    // -----------------------------------------------------------------
    // PDF pages.

    /// The width a page is shown at, in logical pixels.
    fn page_width(&self) -> f32 {
        (self.width - 56.).clamp(160., MAX_FIT_WIDTH) * ZOOMS[self.zoom]
    }

    /// The width in pixels pages are drawn at: the shown width at the
    /// window's density, in steps of `WIDTH_STEP`.
    fn pixel_width(&self) -> u32 {
        let px = self.page_width() * self.scale.clamp(1., 4.);
        ((px / WIDTH_STEP).ceil() * WIDTH_STEP).clamp(WIDTH_STEP, pdf::MAX_SIDE as f32) as u32
    }

    fn set_zoom(&mut self, zoom: usize, cx: &mut Context<Self>) {
        let zoom = zoom.min(ZOOMS.len() - 1);
        if zoom != self.zoom {
            self.zoom = zoom;
            // Pages change height: measured again.
            self.page_list.remeasure();
            cx.notify();
        }
    }

    /// Asks for page `index` at the current width, unless it's drawn at
    /// it, being drawn, or failed. At most `MAX_IN_FLIGHT` are drawn at
    /// once; the rest wait, the most recently wanted first.
    fn want_page(&mut self, index: usize, cx: &mut Context<Self>) {
        let width = self.pixel_width();
        let Some(pages) = self.pages.as_mut() else {
            return;
        };
        let Ok((_, service)) = &pages.open else {
            return;
        };
        if pages.images.get(&index).is_some_and(|(_, w)| *w == width)
            || pages.drawing.get(&index) == Some(&width)
            || pages.failed.contains_key(&index)
        {
            // Shown: most recently.
            if let Some(at) = pages.order.iter().position(|&i| i == index) {
                pages.order.remove(at);
                pages.order.push_back(index);
            }
            return;
        }
        if pages.drawing.len() >= MAX_IN_FLIGHT {
            pages.queued.retain(|&i| i != index);
            pages.queued.push_back(index);
            while pages.queued.len() > MAX_QUEUED {
                pages.queued.pop_front();
            }
            return;
        }
        pages.drawing.insert(index, width);
        let reply = service.page(index, width);
        cx.spawn(async move |this, cx| {
            let drawn = match reply.await {
                Ok(Ok(page)) => {
                    // Converted off the window's thread.
                    let image = cx
                        .background_executor()
                        .spawn(async move {
                            let (w, h) = (page.width, page.height);
                            image::RgbaImage::from_raw(w, h, page.to_bgra()).map(|buffer| {
                                Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]))
                            })
                        })
                        .await;
                    image.ok_or(Failure::Stopped)
                }
                Ok(Err(e)) => Err(e),
                // The renderer ended (the preview is closing).
                Err(_) => Err(Failure::Stopped),
            };
            let _ = this.update(cx, |this, cx| this.page_drawn(index, width, drawn, cx));
        })
        .detach();
    }

    fn page_drawn(
        &mut self,
        index: usize,
        width: u32,
        drawn: Result<Arc<RenderImage>, Failure>,
        cx: &mut Context<Self>,
    ) {
        let Some(pages) = self.pages.as_mut() else {
            return;
        };
        pages.drawing.remove(&index);
        match drawn {
            Ok(image) => {
                let bytes = image_bytes(&image);
                if let Some((old, _)) = pages.images.insert(index, (image, width)) {
                    pages.cached = pages.cached.saturating_sub(image_bytes(&old));
                    crate::display::textures::retire_rendered(old);
                }
                pages.order.retain(|&i| i != index);
                pages.order.push_back(index);
                pages.cached += bytes;
                // Within the budget, keeping at least this page.
                while pages.cached > MAX_CACHED_PAGE_BYTES && pages.order.len() > 1 {
                    let Some(oldest) = pages.order.pop_front() else {
                        break;
                    };
                    if let Some((old, _)) = pages.images.remove(&oldest) {
                        pages.cached = pages.cached.saturating_sub(image_bytes(&old));
                        crate::display::textures::retire_rendered(old);
                    }
                }
            }
            Err(e) => {
                pages.failed.insert(index, e.to_string());
            }
        }
        // The next waiting page, if still not drawn.
        let next = pages.queued.pop_back();
        if let Some(next) = next {
            self.want_page(next, cx);
        }
        cx.notify();
    }

    // -----------------------------------------------------------------
    // Rendering.

    fn mono(&self) -> Option<SharedString> {
        // Phones resolve no monospace family; GPUI panics on a font it
        // can't find. A theme's is used only when installed.
        theme::mono_font().or_else(|| (!self.phone).then(|| "Menlo".into()))
    }

    fn chip(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        on: bool,
        cx: &mut Context<Self>,
        click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        div()
            .id(id)
            .debug_selector(move || id.into())
            .h(px(if self.phone { mobile::TOUCH } else { 28. }))
            .px_2()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .text_size(c.ts(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(if on { c.text } else { c.muted }))
            .when(on, |d| d.bg(rgb(c.soft)))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(label.into())
            .on_click(cx.listener(move |this, _, _, cx| click(this, cx)))
    }

    fn icon_button(
        &self,
        id: &'static str,
        icon: &'static str,
        tip: &'static str,
        enabled: bool,
        cx: &mut Context<Self>,
        click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        let size = if self.phone { mobile::TOUCH } else { 28. };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .when(!enabled, |d| d.opacity(0.4))
            .when(enabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .on_click(cx.listener(move |this, _, _, cx| click(this, cx)))
            })
            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
            .child(icon_el(icon, 15., c.text))
    }

    fn button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        icon: &'static str,
        cx: &mut Context<Self>,
        click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        div()
            .id(id)
            .debug_selector(move || id.into())
            .h(px(if self.phone { mobile::TOUCH } else { 30. }))
            .px_3()
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(12.))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(icon_el(icon, 13., c.text))
            .child(label.into())
            .on_click(cx.listener(move |this, _, w, cx| click(this, w, cx)))
    }

    /// What the attachment is, beside the views' tabs.
    fn summary(&self) -> String {
        let size = human_size(self.size as u64);
        let what = match (&self.state, self.kind) {
            (State::Ready, Kind::Pdf) => match self.pages.as_ref().map(|p| &p.open) {
                Some(Ok((info, _))) => t!("preview-summary-pdf", pages = info.count),
                _ => "PDF".to_owned(),
            },
            (State::Ready, Kind::Sheet { .. }) => match (&self.sheets, &self.table) {
                (Some(sheets), Some(table)) => format!(
                    "{} · {}",
                    t!("preview-summary-sheets", sheets = sheets.len()),
                    t!(
                        "preview-summary-table",
                        rows = table.len(),
                        columns = table.columns
                    )
                ),
                _ => String::new(),
            },
            (State::Ready, Kind::Word { .. }) => match &self.formatted {
                Some(doc) => t!("preview-summary-word", blocks = doc.blocks.len()),
                None => String::new(),
            },
            (State::Ready, Kind::Table { .. }) => match &self.table {
                Some(table) => t!(
                    "preview-summary-table",
                    rows = table.len(),
                    columns = table.columns
                ),
                None => String::new(),
            },
            (State::Ready, Kind::Document) => t!("preview-summary-document").to_owned(),
            (State::Ready, _) => match &self.text {
                Some(shown) => t!(
                    "preview-summary-text",
                    encoding = shown.encoding.unwrap_or("UTF-8"),
                    lines = shown.lines.lines.len()
                ),
                None => String::new(),
            },
            _ => String::new(),
        };
        if what.is_empty() {
            size
        } else {
            format!("{what} · {size}")
        }
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.colors;
        let views = self.views();
        let ready = matches!(self.state, State::Ready);
        let mut tabs = div().flex().items_center().gap_1();
        if ready && views.len() > 1 {
            for v in views {
                tabs = tabs.child(self.chip(
                    v.id(),
                    v.label(),
                    v == self.view,
                    cx,
                    move |this, cx| this.set_view(v, cx),
                ));
            }
        }
        if ready
            && self.view == View::Table
            && let Some(sheets) = self.sheets.as_ref().filter(|s| s.len() > 1)
        {
            let mut chips = div()
                .id("preview-sheets")
                .debug_selector(|| "preview-sheets".into())
                .w_full()
                .flex()
                .flex_wrap()
                .gap_1();
            for (i, (name, _)) in sheets.iter().enumerate() {
                let on = i == self.sheet;
                let name = if name.is_empty() {
                    t!("preview-sheet-number", n = i + 1)
                } else {
                    name.to_string()
                };
                chips = chips.child(
                    div()
                        .id(("preview-sheet", i))
                        .debug_selector(move || format!("preview-sheet-{i}"))
                        .h(px(if self.phone { mobile::TOUCH } else { 26. }))
                        .px_2()
                        .max_w(px(220.))
                        .flex()
                        .items_center()
                        .rounded(px(radius_sm()))
                        .border_1()
                        .border_color(rgb(if on { c.accent } else { c.border }))
                        .when(on, |d| d.bg(rgb(c.soft)).text_color(rgb(c.accent)))
                        .text_size(c.ts(12.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .child(div().truncate().child(name))
                        .on_click(cx.listener(move |this, _, _, cx| this.set_sheet(i, cx))),
                );
            }
            tabs = tabs.child(chips);
        }
        let mut controls = div().flex().items_center().gap_1();
        if ready && self.view == View::Pages && self.pages.as_ref().is_some_and(|p| p.open.is_ok())
        {
            let zoom = self.zoom;
            controls = controls
                .child(self.icon_button(
                    "preview-zoom-out",
                    "minus",
                    t!("preview-zoom-out"),
                    zoom > 0,
                    cx,
                    move |this, cx| this.set_zoom(zoom.saturating_sub(1), cx),
                ))
                .child(
                    div()
                        .id("preview-zoom")
                        .debug_selector(|| "preview-zoom".into())
                        .min_w(px(48.))
                        .text_center()
                        .text_size(c.ts(12.))
                        .child(format!("{}%", (ZOOMS[zoom] * 100.).round())),
                )
                .child(self.icon_button(
                    "preview-zoom-in",
                    "plus",
                    t!("preview-zoom-in"),
                    zoom + 1 < ZOOMS.len(),
                    cx,
                    move |this, cx| this.set_zoom(zoom + 1, cx),
                ))
                .when(zoom != FIT, |d| {
                    d.child(
                        self.chip("preview-fit", t!("preview-fit"), false, cx, |this, cx| {
                            this.set_zoom(FIT, cx)
                        }),
                    )
                });
        }
        if ready && matches!(self.view, View::Text | View::Source) && self.shown_text().is_some() {
            let wrap = self.wrap;
            controls = controls.child(self.chip(
                "preview-wrap",
                t!("preview-wrap"),
                wrap,
                cx,
                move |this, cx| {
                    this.wrap = !wrap;
                    cx.notify();
                },
            ));
        }
        div()
            .id("preview-toolbar")
            .debug_selector(|| "preview-toolbar".into())
            .flex_shrink_0()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div()
                    .id("preview-summary")
                    .debug_selector(|| "preview-summary".into())
                    .flex_1()
                    .min_w(px(120.))
                    .truncate()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(self.summary()),
            )
            .child(tabs)
            .child(controls)
    }

    /// Notes about what is shown: cut short, characters made visible,
    /// pages left out.
    fn notices(&self) -> Vec<AnyElement> {
        let c = self.colors;
        let mut notes: Vec<(String, bool)> = Vec::new();
        if !matches!(self.state, State::Ready) {
            return Vec::new();
        }
        if let Some(
            pages @ Pages {
                open: Err(e), text, ..
            },
        ) = &self.pages
            && !pages.locked()
        {
            let shown = matches!(text, PdfText::Read(_) | PdfText::Reading(..));
            let e = e.to_string();
            notes.push((
                if shown {
                    t!("preview-pdf-no-pages", error = e.as_str())
                } else {
                    e
                },
                true,
            ));
        }
        if let Some(Pages {
            open: Ok((info, _)),
            ..
        }) = &self.pages
            && self.view == View::Pages
            && info.count > info.sizes.len()
        {
            notes.push((
                t!("preview-more-pages", count = info.count - info.sizes.len()),
                false,
            ));
        }
        let table_cut = (self.view == View::Table
            && self.table.as_ref().is_some_and(|t| t.truncated))
            || (self.view == View::Formatted
                && self.formatted.as_ref().is_some_and(|d| d.truncated));
        let text_cut = self.shown_text().is_some_and(|s| s.lines.truncated);
        if table_cut || (self.view != View::Table && text_cut) {
            notes.push((t!("preview-truncated").to_owned(), false));
        }
        if let Some(shown) = self.shown_text()
            && shown.lines.bidi_controls > 0
        {
            notes.push((t!("preview-bidi", count = shown.lines.bidi_controls), true));
        }
        notes
            .into_iter()
            .enumerate()
            .map(|(i, (text, warn))| {
                div()
                    .id(("preview-notice", i))
                    .debug_selector(move || format!("preview-notice-{i}"))
                    .flex_shrink_0()
                    .px_4()
                    .py_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .bg(rgb(c.raised))
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .text_size(c.ts(12.))
                    .text_color(rgb(if warn { c.warning } else { c.muted }))
                    .child(icon_el(
                        if warn { "warning" } else { "info" },
                        14.,
                        if warn { c.warning } else { c.muted },
                    ))
                    .child(div().flex_1().min_w_0().child(text))
                    .into_any_element()
            })
            .collect()
    }

    fn centered(&self, content: impl IntoElement) -> AnyElement {
        div()
            .size_full()
            .p_6()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .text_size(self.colors.ts(13.))
            .child(content)
            .into_any_element()
    }

    fn loading(&self, text: impl Into<SharedString>) -> AnyElement {
        let c = self.colors;
        self.centered(
            div()
                .id("preview-loading")
                .debug_selector(|| "preview-loading".into())
                .flex()
                .items_center()
                .gap_2()
                .text_color(rgb(c.muted))
                .child(spinner(16., c.muted))
                .child(text.into()),
        )
    }

    fn failure(&self, text: impl Into<SharedString>) -> AnyElement {
        let c = self.colors;
        self.centered(
            div()
                .id("preview-error")
                .debug_selector(|| "preview-error".into())
                .max_w(px(520.))
                .text_center()
                .text_color(rgb(c.danger))
                .child(text.into()),
        )
    }

    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match &self.state {
            State::Loading => {
                return self.loading(t!("preview-loading", name = self.shown_name.as_str()));
            }
            State::Failed(e) => return self.failure(e.clone()),
            State::Ready => {}
        }
        // A password-protected PDF asks for it, in either view.
        if self.pages.as_ref().is_some_and(Pages::locked)
            && matches!(self.view, View::Pages | View::Text)
        {
            return self.password_form(window, cx);
        }
        match self.view {
            View::Pages => self.pages_view(cx),
            View::Formatted => match self.formatted.clone() {
                Some(doc) => self.formatted_view(doc, cx),
                None => self.failure(t!("preview-no-text")),
            },
            View::Table => match &self.table {
                Some(table) => self.table_view(table.clone()),
                None => self.failure(t!("preview-no-text")),
            },
            View::Text | View::Source => {
                if let Some(Pages { text, .. }) = &self.pages {
                    match text {
                        PdfText::Reading(read, count) if *count > 1 => {
                            let (read, count) = (*read, *count);
                            return self.loading(t!(
                                "preview-pdf-text-progress",
                                page = (read + 1).min(count),
                                count = count
                            ));
                        }
                        PdfText::NotRead | PdfText::Reading(..) => {
                            return self.loading(t!("preview-pdf-text-loading"));
                        }
                        PdfText::Failed(e) => return self.failure(e.clone()),
                        PdfText::Read(_) => {}
                    }
                }
                let Some(shown) = self.shown_text().cloned() else {
                    return self.failure(t!("preview-no-text"));
                };
                if shown.lines.lines.iter().all(|l| l.is_empty()) {
                    return self.failure(t!("preview-no-text"));
                }
                // Documents read as prose: no line numbers, the
                // interface's font. Text and code: numbered, monospace.
                let prose = matches!(self.kind, Kind::Document | Kind::Word { .. })
                    && self.view == View::Text;
                self.text_view(shown, !prose, !prose, cx)
            }
        }
    }

    /// Shows sheet `i` of a workbook.
    pub(super) fn set_sheet(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(table) = self
            .sheets
            .as_ref()
            .and_then(|s| s.get(i))
            .map(|s| s.1.clone())
        else {
            return;
        };
        self.sheet = i;
        self.table = Some(table);
        self.rows.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    fn block_style(&self, style: office::Style) -> HighlightStyle {
        HighlightStyle {
            font_weight: style.bold.then_some(FontWeight::BOLD),
            font_style: style.italic.then_some(FontStyle::Italic),
            underline: style.underline.then_some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            }),
            strikethrough: style.strike.then_some(StrikethroughStyle {
                thickness: px(1.),
                color: None,
            }),
            ..Default::default()
        }
    }

    /// One block of a document: a heading, a paragraph (in a list, with
    /// its marker) or a table row.
    fn block(&self, block: &Block) -> AnyElement {
        let c = self.colors;
        match block {
            Block::Paragraph {
                text,
                styles,
                level,
                indent,
                marker,
            } => {
                if text.is_empty() && marker.is_none() {
                    return div().h(px(10.)).into_any_element();
                }
                let size = match level {
                    1 => 22.,
                    2 => 19.,
                    3 => 17.,
                    4 => 15.5,
                    5 | 6 => 14.5,
                    _ => 14.,
                };
                let styled = StyledText::new(SharedString::from(text.clone())).with_highlights(
                    styles
                        .iter()
                        .map(|(r, s)| (r.clone(), self.block_style(*s))),
                );
                div()
                    .w_full()
                    .flex()
                    .pl(px(f32::from(*indent) * 22.))
                    .py(px(if *level > 0 { 6. } else { 3. }))
                    .when(*level > 0, |d| d.mt_2())
                    .when_some(marker.clone(), |d, m| {
                        d.child(
                            div()
                                .w(px(28.))
                                .flex_shrink_0()
                                .text_size(c.ts(size))
                                .text_color(rgb(c.muted))
                                .child(SharedString::from(m)),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(size))
                            .line_height(relative(1.5))
                            .when(*level > 0, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .child(styled),
                    )
                    .into_any_element()
            }
            Block::Row {
                cells,
                widths,
                header,
            } => div()
                .w_full()
                .flex()
                .border_b_1()
                .border_r_1()
                .border_color(rgb(c.border))
                .text_size(c.ts(13.))
                .when(*header, |d| {
                    d.bg(rgb(c.raised))
                        .font_weight(FontWeight::SEMIBOLD)
                        .border_t_1()
                })
                .children(widths.iter().enumerate().map(|(i, w)| {
                    let cell = cells.get(i).cloned().unwrap_or_else(|| Arc::from(""));
                    div()
                        .flex_basis(relative(f32::from(*w) / 10_000.))
                        .flex_shrink_0()
                        .min_w_0()
                        .px_2()
                        .py_1()
                        .border_l_1()
                        .border_color(rgb(c.border))
                        .line_height(relative(1.4))
                        .child(SharedString::from(cell))
                }))
                .into_any_element(),
        }
    }

    fn formatted_view(&mut self, doc: Arc<office::Document>, cx: &mut Context<Self>) -> AnyElement {
        let c = self.colors;
        if self.blocks.item_count() != doc.blocks.len() {
            self.blocks.reset(doc.blocks.len());
        }
        let entity = cx.entity();
        let state = self.blocks.clone();
        let blocks = list(state.clone(), move |i, _, cx| {
            let doc = doc.clone();
            entity.read(cx).block(&doc.blocks[i])
        })
        .size_full()
        .px_6()
        .py_4();
        div()
            .id("preview-document")
            .debug_selector(|| "preview-document".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .size_full()
            .bg(rgb(c.bg))
            .text_color(rgb(c.text))
            .child(super::panes::scroll_frame(blocks, &state).size_full())
            .into_any_element()
    }

    fn line_style(&self, token: Token) -> HighlightStyle {
        let c = self.colors;
        let color = match token {
            Token::Keyword | Token::Tag => c.accent,
            Token::String | Token::Added => c.success,
            Token::Comment => c.muted,
            Token::Number | Token::Attribute => c.warning,
            Token::Removed => c.danger,
        };
        HighlightStyle {
            color: Some(rgb(color).into()),
            font_style: (token == Token::Comment).then_some(FontStyle::Italic),
            font_weight: matches!(token, Token::Keyword | Token::Tag)
                .then_some(FontWeight::SEMIBOLD),
            ..Default::default()
        }
    }

    /// One line of text: its number, and the line coloured.
    fn line(&self, shown: &Shown, i: usize, numbered: bool, gutter: f32, wrap: bool) -> Div {
        let c = self.colors;
        let text = shown.lines.lines[i].clone();
        let styled = match shown.spans.as_ref().and_then(|s| s.get(i)) {
            Some(spans) if !spans.is_empty() => StyledText::new(SharedString::from(text))
                .with_highlights(spans.iter().map(|(r, t)| (r.clone(), self.line_style(*t)))),
            _ => StyledText::new(SharedString::from(text)),
        };
        div()
            .flex()
            .min_h(px(LINE_HEIGHT))
            .px_3()
            .when(!wrap, |d| d.h(px(LINE_HEIGHT)).whitespace_nowrap())
            .when(numbered, |d| {
                d.child(
                    div()
                        .w(px(gutter))
                        .flex_shrink_0()
                        .pr_3()
                        .text_right()
                        .text_color(rgb(c.muted))
                        .child(format!("{}", i + 1)),
                )
            })
            .child(
                div()
                    .when(wrap, |d| d.flex_1().min_w_0())
                    .when(!wrap, |d| d.flex_shrink_0())
                    .child(styled),
            )
    }

    fn text_view(
        &mut self,
        shown: Shown,
        numbered: bool,
        mono: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors;
        let count = shown.lines.lines.len();
        // The gutter fits the largest line number.
        let digits = count.max(1).ilog10() as f32 + 1.;
        let gutter = digits * 8. + 16.;
        let font = if mono { self.mono() } else { None };
        let size = if mono { c.ts(12.5) } else { c.ts(14.) };
        let entity = cx.entity();
        let frame = div()
            .id("preview-text")
            .debug_selector(|| "preview-text".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .size_full()
            .relative()
            .bg(rgb(c.bg))
            .text_size(size)
            .when_some(font, |d, f| d.font_family(f))
            .text_color(rgb(c.text));
        if self.wrap {
            if self.wrapped_for != (self.view, count) {
                self.wrapped.reset(count);
                self.wrapped_for = (self.view, count);
            }
            let state = self.wrapped.clone();
            let wrapped = list(state.clone(), move |i, _, cx| {
                let shown = shown.clone();
                entity.update(cx, |this, _| {
                    this.line(&shown, i, numbered, gutter, true)
                        .when(!mono, |d| d.py(px(2.)).line_height(relative(1.5)))
                        .into_any_element()
                })
            })
            .size_full()
            .py_3();
            frame
                .child(super::panes::scroll_frame(wrapped, &state).size_full())
                .into_any_element()
        } else {
            let scroll = self.lines.clone();
            frame
                .child(
                    uniform_list("preview-lines", count, move |range, _, cx| {
                        entity.update(cx, |this, _| {
                            range
                                .map(|i| this.line(&shown, i, numbered, gutter, false))
                                .collect::<Vec<_>>()
                        })
                    })
                    .track_scroll(&scroll)
                    // Long lines scroll sideways rather than being cut off.
                    .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
                    .absolute()
                    .inset_0()
                    .py_3(),
                )
                .child(div().absolute().inset_0().child(
                    Scrollbar::vertical(&self.lines).placement(super::panes::scrollbar_placement()),
                ))
                .into_any_element()
        }
    }

    fn table_view(&self, table: Arc<Table>) -> AnyElement {
        let c = self.colors;
        let widths: Vec<f32> = table
            .widths
            .iter()
            .map(|&w| (w.clamp(3, 40) as f32) * 7.4 + 20.)
            .collect();
        let count = table.len();
        let number_w = (count.max(1).ilog10() as f32 + 1.) * 8. + 20.;
        let header = table.header;
        let row_h = if self.phone { 36. } else { ROW_HEIGHT };
        let size = c.ts(12.5);
        div()
            .id("preview-table")
            .debug_selector(|| "preview-table".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .size_full()
            .relative()
            .bg(rgb(c.bg))
            .text_size(size)
            .child(
                uniform_list("preview-rows", count, move |range, _, _| {
                    range
                        .map(|r| {
                            let head = header && r == 0;
                            let row = table.row(r);
                            let mut el = div()
                                .h(px(row_h))
                                .flex()
                                .items_center()
                                .border_b_1()
                                .border_color(rgb(c.border))
                                .when(head, |d| {
                                    d.bg(rgb(c.raised)).font_weight(FontWeight::SEMIBOLD)
                                })
                                .child(
                                    div()
                                        .w(px(number_w))
                                        .flex_shrink_0()
                                        .px_2()
                                        .text_right()
                                        .text_color(rgb(c.muted))
                                        .child(if head {
                                            String::new()
                                        } else {
                                            (r + usize::from(!header)).to_string()
                                        }),
                                );
                            for (col, w) in widths.iter().enumerate() {
                                // Only the rows in view are drawn: a few
                                // short strings a frame.
                                let cell = row.get(col).unwrap_or_default().to_owned();
                                el = el.child(
                                    div()
                                        .w(px(*w))
                                        .flex_shrink_0()
                                        .h_full()
                                        .px_2()
                                        .flex()
                                        .items_center()
                                        .border_l_1()
                                        .border_color(rgb(c.border))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_ellipsis()
                                        .child(SharedString::from(cell)),
                                );
                            }
                            el
                        })
                        .collect::<Vec<_>>()
                })
                .track_scroll(&self.rows)
                .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
                .absolute()
                .inset_0(),
            )
            .child(div().absolute().inset_0().child(
                Scrollbar::vertical(&self.rows).placement(super::panes::scrollbar_placement()),
            ))
            .into_any_element()
    }

    /// One page: its picture once drawn (asked for as it comes into view),
    /// at the shown size; or a blank page while it's drawn.
    fn page_item(&mut self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let c = self.colors;
        let width = self.page_width();
        let Some(Pages {
            open: Ok((info, _)),
            ..
        }) = &self.pages
        else {
            return div().into_any_element();
        };
        let count = info.count;
        let Some(&(pw, ph)) = info.sizes.get(i) else {
            return div().into_any_element();
        };
        // A page of a nonsensical shape isn't shown miles long.
        let height = width * (ph / pw.max(1.)).clamp(0.02, 50.);
        self.want_page(i, cx);
        let Some(pages) = self.pages.as_ref() else {
            return div().into_any_element();
        };
        let picture = pages.images.get(&i).map(|(image, _)| image.clone());
        let failed = pages.failed.get(&i).cloned();
        div()
            .w_full()
            .py_3()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(
                div()
                    .id(("preview-page", i))
                    .debug_selector(move || format!("preview-page-{i}"))
                    .w(px(width))
                    .h(px(height))
                    .flex_shrink_0()
                    .bg(rgb(0xffffff))
                    .shadow_md()
                    .border_1()
                    .border_color(rgb(c.border))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when_some(picture, |d, image| {
                        d.child(img(image).size_full().object_fit(ObjectFit::Contain))
                    })
                    .when_some(failed, |d, e| {
                        d.child(
                            div()
                                .p_4()
                                .text_center()
                                .text_size(c.ts(12.))
                                .text_color(rgb(0xb3261e))
                                .child(e),
                        )
                    })
                    .when(
                        !pages.images.contains_key(&i) && !pages.failed.contains_key(&i),
                        |d| d.child(spinner(18., 0x9aa0a6)),
                    ),
            )
            .child(
                div()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(t!("preview-page-of", page = i + 1, count = count)),
            )
            .into_any_element()
    }

    fn pages_view(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let c = self.colors;
        let Some(pages) = &self.pages else {
            return self.failure(t!("preview-pdf-invalid"));
        };
        if let Err(e) = &pages.open {
            return self.failure(e.to_string());
        }
        let entity = cx.entity();
        let state = self.page_list.clone();
        let page_width = self.page_width();
        let pages_list = list(state.clone(), move |i, _, cx| {
            entity.update(cx, |this, cx| this.page_item(i, cx))
        })
        .size_full();
        // Zoomed past the width: the column of pages scrolls sideways.
        let wide = page_width + 56. > self.width;
        div()
            .id("preview-pages")
            .debug_selector(|| "preview-pages".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .size_full()
            .bg(rgb(c.bg))
            .when(wide, |d| d.overflow_x_scroll())
            .child(
                super::panes::scroll_frame(
                    div()
                        .h_full()
                        .when(wide, |d| d.w(px(page_width + 56.)))
                        .when(!wide, |d| d.w_full())
                        .child(pages_list),
                    &state,
                )
                .h_full()
                .when(wide, |d| d.w(px(page_width + 56.))),
            )
            .into_any_element()
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let c = self.colors;
        let can_copy = matches!(self.state, State::Ready)
            && self.view != View::Pages
            && self.shown_text().is_some();
        div()
            .flex_shrink_0()
            .px_4()
            .py_3()
            .border_t_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div()
                    .id("preview-read-only")
                    .debug_selector(|| "preview-read-only".into())
                    .flex_1()
                    .min_w(px(160.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(icon_el("shield", 14., c.muted))
                    .child(div().flex_1().min_w_0().child(t!("preview-read-only"))),
            )
            .when(can_copy, |d| {
                d.child(self.button(
                    "preview-copy",
                    t!("preview-copy-text"),
                    "copy",
                    cx,
                    |this, _, cx| this.copy_text(cx),
                ))
            })
            .child(self.button(
                "preview-open-elsewhere",
                t!("preview-open-elsewhere"),
                "external",
                cx,
                |_, _, cx| cx.emit(PreviewEvent::OpenElsewhere),
            ))
            .child(self.button(
                "preview-save",
                t!("tools-save"),
                "download",
                cx,
                |_, _, cx| cx.emit(PreviewEvent::Save),
            ))
    }
}

/// The rows of a PDF's page list: one a page listed.
fn page_rows(info: &Info) -> usize {
    info.sizes.len()
}

/// The bytes a drawn page holds.
fn image_bytes(image: &RenderImage) -> usize {
    image.as_bytes(0).map_or(0, <[u8]>::len)
}

impl Render for AttachmentPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The window's density and the preview's width, which pages are
        // drawn for.
        self.scale = window.scale_factor();
        let frame = window::content_size(window).width;
        self.width = if self.phone {
            MailApp::mobile_sheet_width(window)
        } else {
            f32::from((frame - px(32.)).min(px(MODAL_WIDTH)))
        };
        div()
            .id("attachment-preview")
            .debug_selector(|| "attachment-preview".into())
            .size_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(self.toolbar(cx))
            .children(self.notices())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.body(window, cx)),
            )
            .child(self.footer(cx))
    }
}

/// How an attachment is shown in the preview, if it is: not a picture
/// (those are shown in the reader) nor an attached email (summarized
/// there), and a kind the preview shows.
pub(super) fn previewable(a: &Attachment) -> Option<Kind> {
    if super::tools::is_image(a) {
        return None;
    }
    crate::manage::preview::kind(&a.mime, &a.name)
}

/// Kinds a converted attachment may be shown as: a PDF, text, or HTML's
/// text (`Backend::converted_attachment`).
fn converted_kind(mime: &str) -> Option<Kind> {
    match mime {
        "application/pdf" => Some(Kind::Pdf),
        "text/plain" => Some(Kind::Text),
        "text/html" => Some(Kind::Document),
        _ => None,
    }
}

/// The view a kind opens on.
fn first_view(kind: Kind) -> View {
    match kind {
        Kind::Pdf => View::Pages,
        Kind::Table { .. } | Kind::Sheet { .. } => View::Table,
        Kind::Word { .. } => View::Formatted,
        _ => View::Text,
    }
}

impl MailApp {
    /// Whether attachment `a` of `m`, which the preview can't show itself,
    /// can be shown once its server converts it (CONVERT, RFC 5259): not a
    /// picture or an attached email, of a message on an IMAP server that
    /// converted parts when last connected to. Cheap: drawn with the
    /// reader's buttons.
    pub(super) fn server_previewable(&self, m: &Mail, a: &Attachment) -> bool {
        if previewable(a).is_some()
            || super::tools::is_image(a)
            || m.uid == 0
            || m.remote_folder.is_empty()
            || a.size > crate::manage::preview::MAX_FILE
        {
            return false;
        }
        let mime = a.mime.to_ascii_lowercase();
        let lower = a.name.to_ascii_lowercase();
        if matches!(
            mime.as_str(),
            "message/rfc822" | "message/global" | "application/vnd.ms-outlook"
        ) || lower.ends_with(".eml")
            || lower.ends_with(".msg")
            || crate::sync::transport::encrypted_part(&mime, Some(&a.name))
        {
            return false;
        }
        self.accounts
            .iter()
            .find(|x| x.id == m.account)
            .is_some_and(|x| self.backend.offers_conversion(x))
    }

    /// Opens `item` in the preview: downloaded (if it isn't here), read
    /// and, for a PDF, opened in its renderer, on a background thread,
    /// while the preview shows that it's loading. One the preview can't
    /// show itself is converted by its server first, where it can.
    pub(super) fn open_attachment_preview(
        &mut self,
        item: crate::manage::attachments::Item,
        cx: &mut Context<Self>,
    ) {
        let a = item.attachment().clone();
        let converts = previewable(&a).is_none() && self.server_previewable(&item.mail, &a);
        let Some(kind) = previewable(&a).or(converts.then_some(Kind::Document)) else {
            return;
        };
        let Some(account) = self
            .accounts
            .iter()
            .find(|x| x.id == item.mail.account)
            .cloned()
        else {
            return;
        };
        // Told before anything downloads.
        if a.size > crate::manage::preview::MAX_FILE {
            self.notice(t!("preview-file-too-large"), true, cx);
            return;
        }
        let colors = self.colors();
        let phone = self.mobile.on;
        let preview =
            cx.new(|_| AttachmentPreview::new(a.name.clone(), a.size, kind, colors, phone));
        let subscription = cx.subscribe(&preview, |this, _, e: &PreviewEvent, cx| match e {
            PreviewEvent::Save => {
                if let Some(item) = this.attachment_preview_item.clone() {
                    this.library_save(item, cx);
                }
            }
            PreviewEvent::OpenElsewhere => {
                if let Some(item) = this.attachment_preview_item.clone() {
                    this.library_open_file(item, false, cx);
                }
            }
            PreviewEvent::Copied => this.notice(t!("preview-copied"), false, cx),
        });
        let weak = preview.downgrade();
        self.attachment_preview = Some(preview);
        self.attachment_preview_subscription = Some(subscription);
        self.attachment_preview_item = Some(item.clone());
        self.status.clear();
        self.error = false;
        self.modal = Some(Modal::AttachmentPreview);
        self.anim += 1;
        cx.notify();
        let (mime, name) = (a.mime, a.name);
        if converts {
            self.task(
                cx,
                move |b| {
                    let converted = b
                        .converted_attachment(&account, &item)?
                        .ok_or_else(|| anyhow::anyhow!(t!("preview-server-couldnt-convert")))?;
                    let kind = converted_kind(&converted.mime)
                        .ok_or_else(|| anyhow::anyhow!(t!("preview-server-couldnt-convert")))?;
                    Ok(crate::manage::preview::prepare(
                        converted.bytes,
                        &converted.mime,
                        &name,
                        kind,
                    )?)
                },
                move |_, result, cx| {
                    let result = result.map_err(|e| format!("{e:#}"));
                    let _ = weak.update(cx, |preview, cx| preview.loaded(result, cx));
                },
            );
            return;
        }
        self.task(
            cx,
            move |b| {
                let bytes = b.library_attachment(&account, &item)?;
                // Its listed size may be an estimate.
                anyhow::ensure!(
                    bytes.len() <= crate::manage::preview::MAX_FILE,
                    t!("preview-file-too-large")
                );
                Ok(crate::manage::preview::prepare(bytes, &mime, &name, kind)?)
            },
            // Closed meanwhile: what was prepared is let go of (a PDF's
            // renderer with it).
            move |_, result, cx| {
                let result = result.map_err(|e| format!("{e:#}"));
                let _ = weak.update(cx, |preview, cx| preview.loaded(result, cx));
            },
        );
    }
}
