//! Marking up a picture before it's sent (`manage::image_edit`): Mark Up
//! on an attachment's chip, or on the formatted editor's toolbar with a
//! picture selected, opens it over the composer. Dragging over it
//! redacts, highlights, draws an arrow or crops, as the tool chosen says;
//! Undo takes the last mark back. Done writes the picture again with the
//! marks (redactions blacked out in its pixels, its metadata left out) in
//! place of the draft's copy, never over a file of yours elsewhere.
use super::*;
use crate::manage::image_edit::{self, Area, Mark};

/// The largest preview's side.
const PREVIEW_SIDE: u32 = 2048;
/// The largest picture marked up.
const MOST_FILE: u64 = 64 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tool {
    Redact,
    Highlight,
    Arrow,
    Crop,
}

pub(super) struct Markup {
    /// The attachment's file.
    path: std::path::PathBuf,
    name: String,
    /// The picture as shown, once read, and its whole size.
    shown: Option<(Arc<gpui::Image>, (u32, u32))>,
    tool: Tool,
    marks: Vec<Mark>,
    /// A mark being dragged: where it started and where it is, in
    /// fractions of the picture.
    drag: Option<((f32, f32), (f32, f32))>,
    /// Where the picture's box was drawn last.
    stage: Rc<Cell<Bounds<Pixels>>>,
    saving: bool,
    error: Option<String>,
}

impl Drop for Markup {
    fn drop(&mut self) {
        if let Some((image, _)) = self.shown.take() {
            crate::display::textures::retire_image(image);
        }
    }
}

/// Where a picture `size` is drawn in `stage`, scaled to fit, centred.
fn fitted(stage: Bounds<Pixels>, size: (u32, u32)) -> Bounds<Pixels> {
    let (bw, bh) = (f32::from(stage.size.width), f32::from(stage.size.height));
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let scale = (bw / w).min(bh / h).max(0.);
    let (dw, dh) = (w * scale, h * scale);
    Bounds::new(
        point(
            stage.origin.x + px((bw - dw) / 2.),
            stage.origin.y + px((bh - dh) / 2.),
        ),
        gpui::size(px(dw), px(dh)),
    )
}

/// A point in the window as a fraction of `picture`, within it.
fn fraction(picture: Bounds<Pixels>, at: Point<Pixels>) -> (f32, f32) {
    let w = f32::from(picture.size.width).max(1.);
    let h = f32::from(picture.size.height).max(1.);
    (
        (f32::from(at.x - picture.origin.x) / w).clamp(0., 1.),
        (f32::from(at.y - picture.origin.y) / h).clamp(0., 1.),
    )
}

/// The mark a drag from `a` to `b` makes with `tool`.
fn mark_of(tool: Tool, a: (f32, f32), b: (f32, f32)) -> Option<Mark> {
    let area = Area::between(a, b);
    match tool {
        Tool::Arrow => {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            ((dx * dx + dy * dy).sqrt() > 0.01).then_some(Mark::Arrow { from: a, to: b })
        }
        _ if area.is_tiny() => None,
        Tool::Redact => Some(Mark::Redact(area)),
        Tool::Highlight => Some(Mark::Highlight(area)),
        Tool::Crop => Some(Mark::Crop(area)),
    }
}

impl Composer {
    /// The attachment's Mark Up, for a picture that can be.
    pub(super) fn markup_button(
        &self,
        i: usize,
        path: &std::path::Path,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        let name = path.file_name()?.to_string_lossy().to_string();
        if !image_edit::editable(&name) || self.sending {
            return None;
        }
        let c = self.colors;
        Some(
            div()
                .id(("markup-attachment", i))
                .debug_selector(move || format!("compose-markup-{i}"))
                .role(Role::Button)
                .aria_label(t!("markup-open"))
                .size(px(if self.mobile {
                    super::super::mobile::TOUCH
                } else {
                    20.
                }))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_xs()))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.border)))
                .child(icon_el("pencil", 11., c.muted))
                .tooltip(|w, cx| Tooltip::new(t!("markup-open")).build(w, cx))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(path) = this.draft.attachments.get(i).cloned() {
                        this.open_markup(path, cx);
                    }
                })),
        )
    }

    /// The formatted editor's toolbar button while one of the draft's
    /// pictures is selected.
    pub(super) fn markup_picture_button(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let name = self.rich.read(cx).selected_file_picture()?;
        let path = self
            .draft
            .attachments
            .iter()
            .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy() == name))?
            .clone();
        if !image_edit::editable(&name) || self.sending {
            return None;
        }
        Some(self.icon_button(
            "markup-picture",
            "pencil",
            t!("markup-open"),
            false,
            cx,
            move |t, _, cx| t.open_markup(path.clone(), cx),
        ))
    }

    pub(super) fn open_markup(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        self.markup = Some(Markup {
            path: path.clone(),
            name,
            shown: None,
            tool: Tool::Redact,
            marks: vec![],
            drag: None,
            stage: Rc::new(Cell::new(Bounds::default())),
            saving: false,
            error: None,
        });
        cx.notify();
        let file = path.clone();
        cx.spawn(async move |this, cx| {
            let read = cx
                .background_spawn(async move {
                    let len = crate::manage::sealed_files::len(&file)?;
                    anyhow::ensure!(len <= MOST_FILE, t!("markup-too-large"));
                    let bytes = crate::manage::sealed_files::read(&file)?;
                    image_edit::preview(&bytes, PREVIEW_SIDE)
                })
                .await;
            let _ = this.update(cx, |t, cx| {
                let Some(m) = t.markup.as_mut().filter(|m| m.path == path) else {
                    return;
                };
                match read {
                    Ok((png, size)) => {
                        let image = Arc::new(gpui::Image::from_bytes(ImageFormat::Png, png));
                        m.shown = Some((image, size));
                    }
                    Err(e) => m.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn close_markup(&mut self, cx: &mut Context<Self>) {
        self.markup = None;
        cx.notify();
    }

    /// Writes the picture with its marks in place of the draft's copy.
    fn save_markup(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.markup.as_mut().filter(|m| !m.saving) else {
            return;
        };
        if m.marks.is_empty() {
            self.close_markup(cx);
            return;
        }
        m.saving = true;
        m.error = None;
        let (path, name, marks) = (m.path.clone(), m.name.clone(), m.marks.clone());
        let (backend, id) = (self.backend.clone(), self.draft.id.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let old = path.clone();
            let written = cx
                .background_spawn(async move {
                    let bytes = crate::manage::sealed_files::read(&old)?;
                    let edited = image_edit::apply(&bytes, &marks)?;
                    let named = image_edit::edited_name(&name, edited.extension);
                    let new = backend.replace_draft_file(&id, &old, &named, &edited.bytes)?;
                    anyhow::Ok((new, name, named))
                })
                .await;
            let _ = this.update(cx, |t, cx| match written {
                Ok((new, old_name, new_name)) => {
                    if let Some(slot) = t.draft.attachments.iter_mut().find(|p| **p == path) {
                        *slot = new.clone();
                    }
                    if t.draft.formatted {
                        let files = t.draft.attachments.clone();
                        t.rich.update(cx, |r, cx| {
                            r.set_files(&files);
                            r.picture_replaced(&path, &old_name, &new_name, cx);
                        });
                    }
                    t.markup = None;
                    t.changed(cx);
                    cx.notify();
                }
                Err(e) => {
                    if let Some(m) = t.markup.as_mut() {
                        m.saving = false;
                        m.error = Some(format!("{e:#}"));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn markup_drag(&mut self, at: Point<Pixels>, start: bool, cx: &mut Context<Self>) {
        let Some(m) = self.markup.as_mut() else {
            return;
        };
        let Some((_, size)) = &m.shown else {
            return;
        };
        let picture = fitted(m.stage.get(), *size);
        let p = fraction(picture, at);
        if start {
            if !picture.contains(&at) || m.saving {
                return;
            }
            m.drag = Some((p, p));
        } else if let Some((a, _)) = m.drag {
            m.drag = Some((a, p));
        } else {
            return;
        }
        cx.notify();
    }

    fn markup_drop(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.markup.as_mut() else {
            return;
        };
        if let Some((a, b)) = m.drag.take()
            && let Some(mark) = mark_of(m.tool, a, b)
        {
            m.marks.push(mark);
        }
        cx.notify();
    }

    /// The mark-up view over the composer, while open.
    pub(super) fn markup_view(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let m = self.markup.as_ref()?;
        let c = self.colors;
        let mobile = self.mobile;
        let tool = |id: &'static str, icon: &'static str, label: &'static str, which: Tool| {
            let on = m.tool == which;
            div()
                .id(id)
                .debug_selector(move || id.to_owned())
                .role(Role::RadioButton)
                .aria_label(label)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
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
                .flex_shrink_0()
                .items_center()
                .gap_1()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .text_size(px(12.))
                .bg(rgb(if on { c.soft } else { c.surface }))
                .text_color(rgb(if on { c.accent } else { c.text }))
                .hover(move |s| s.bg(rgb(c.border)))
                .child(icon_el(icon, 14., if on { c.accent } else { c.muted }))
                // The chosen tool says what it is.
                .when(on && !mobile, |d| d.child(label))
                .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                .on_click(cx.listener(move |t, _, _, cx| {
                    if let Some(m) = t.markup.as_mut() {
                        m.tool = which;
                    }
                    cx.notify();
                }))
        };
        let tools = div()
            .id("markup-tools")
            .role(Role::RadioGroup)
            .min_w_0()
            .overflow_x_scroll()
            .flex()
            .items_center()
            .gap_1()
            .child(tool(
                "markup-redact",
                "eraser",
                t!("markup-redact"),
                Tool::Redact,
            ))
            .child(tool(
                "markup-highlight",
                "highlighter",
                t!("markup-highlight"),
                Tool::Highlight,
            ))
            .child(tool(
                "markup-arrow",
                "move-up-right",
                t!("markup-arrow"),
                Tool::Arrow,
            ))
            .child(tool("markup-crop", "crop", t!("markup-crop"), Tool::Crop));
        let done = div()
            .id("markup-done")
            .debug_selector(|| "markup-done".into())
            .role(Role::Button)
            .aria_label(t!("markup-done"))
            .focusable()
            .tab_stop(true)
            .h(px(if mobile {
                super::super::mobile::TOUCH
            } else {
                28.
            }))
            .px_3()
            .flex()
            .flex_shrink_0()
            .items_center()
            .rounded(px(radius_sm()))
            .bg(rgb(c.accent))
            .text_color(rgb(c.on_accent))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.accent_hover)))
            .when(m.saving || m.shown.is_none(), |d| d.opacity(0.6))
            .child(if m.saving {
                t!("markup-saving")
            } else {
                t!("markup-done")
            })
            .on_click(cx.listener(|t, _, _, cx| t.save_markup(cx)));
        let header = div()
            .flex_shrink_0()
            .px_3()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(div().flex_1().min_w_0().child(tools))
            .child(self.icon_button(
                "markup-undo",
                "undo-2",
                t!("markup-undo"),
                false,
                cx,
                |t, _, cx| {
                    if let Some(m) = t.markup.as_mut() {
                        m.marks.pop();
                    }
                    cx.notify();
                },
            ))
            .child(self.icon_button(
                "markup-cancel",
                "close",
                t!("markup-cancel"),
                false,
                cx,
                |t, _, cx| t.close_markup(cx),
            ))
            .child(done);
        let stage = m.stage.clone();
        let measure = stage.clone();
        let shown = m.shown.clone();
        let size = shown.as_ref().map(|(_, s)| *s);
        let mut marks = m.marks.clone();
        if let Some((a, b)) = m.drag
            && let Some(mark) = mark_of(m.tool, a, b)
        {
            marks.push(mark);
        }
        let dragging_crop = m.drag.is_some() && m.tool == Tool::Crop;
        let paint = canvas(
            move |bounds, _, _| measure.set(bounds),
            move |bounds, _, w, _| {
                let Some(size) = size else { return };
                paint_marks(fitted(bounds, size), size, &marks, dragging_crop, w);
            },
        )
        .absolute()
        .inset_0();
        let picture = div()
            .id("markup-stage")
            .debug_selector(|| "markup-stage".into())
            .role(Role::Image)
            .aria_label(t!("markup-title", name = m.name.clone()))
            .flex_1()
            .min_h_0()
            .relative()
            .m_3()
            .cursor_crosshair()
            .when_some(shown.map(|(image, _)| image), |d, image| {
                d.child(img(image).size_full().object_fit(ObjectFit::Contain))
            })
            .when(m.shown.is_none() && m.error.is_none(), |d| {
                d.flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(c.muted))
                    .text_size(px(12.))
                    .child(t!("markup-loading"))
            })
            .child(paint)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|t, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    t.markup_drag(e.position, true, cx)
                }),
            )
            .on_mouse_move(cx.listener(|t, e: &MouseMoveEvent, _, cx| {
                if t.markup.as_ref().is_some_and(|m| m.drag.is_some()) {
                    t.markup_drag(e.position, false, cx)
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|t, e: &MouseUpEvent, _, cx| {
                    t.markup_drag(e.position, false, cx);
                    t.markup_drop(cx)
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|t, _: &MouseUpEvent, _, cx| t.markup_drop(cx)),
            );
        let note = match &m.error {
            Some(e) => div()
                .id("markup-error")
                .text_color(rgb(c.danger))
                .role(Role::Label)
                .aria_value(e.clone())
                .aria_live(Live::Assertive)
                .child(e.clone()),
            None => div()
                .id("markup-hint")
                .truncate()
                .text_color(rgb(c.muted))
                .child(format!("{} · {}", m.name, t!("markup-hint"))),
        };
        Some(
            div()
                .id("markup")
                .debug_selector(|| "markup".into())
                .role(Role::Dialog)
                .aria_label(t!("markup-title", name = m.name.clone()))
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .flex_col()
                .bg(rgb(c.surface))
                .child(header)
                .child(picture)
                .child(
                    div()
                        .flex_shrink_0()
                        .px_3()
                        .pb_2()
                        .text_size(px(11.))
                        .child(note),
                ),
        )
    }
}

/// The marks over the picture drawn at `picture` (whole size `size`), as
/// they'll be in the file: redactions black, highlights tinted, arrows,
/// and outside the crop dimmed.
fn paint_marks(
    picture: Bounds<Pixels>,
    size: (u32, u32),
    marks: &[Mark],
    dragging_crop: bool,
    w: &mut Window,
) {
    let at = |p: (f32, f32)| {
        point(
            picture.origin.x + picture.size.width * p.0,
            picture.origin.y + picture.size.height * p.1,
        )
    };
    let area = |a: &Area| Bounds::from_corners(at((a.x, a.y)), at((a.x + a.w, a.y + a.h)));
    let [hr, hg, hb] = image_edit::HIGHLIGHT;
    let [ar, ag, ab] = image_edit::ARROW;
    let highlight = rgba(u32::from_be_bytes([hr, hg, hb, 0x70]));
    let arrow = rgb(u32::from_be_bytes([0, ar, ag, ab]));
    let scale = f32::from(picture.size.width) / size.0.max(1) as f32;
    let width = image_edit::arrow_width(size.0, size.1) * scale;
    for mark in marks {
        match mark {
            Mark::Redact(a) => w.paint_quad(fill(area(a), rgb(0x000000))),
            Mark::Highlight(a) => w.paint_quad(fill(area(a), highlight)),
            Mark::Arrow { from, to } => {
                let (f, t) = (at(*from), at(*to));
                let p = |q: Point<Pixels>| (f32::from(q.x), f32::from(q.y));
                let head = image_edit::arrow_head(p(f), p(t), width);
                let base = point(
                    px((head[1].0 + head[2].0) / 2.),
                    px((head[1].1 + head[2].1) / 2.),
                );
                let mut line = PathBuilder::stroke(px(width));
                line.move_to(f);
                line.line_to(base);
                if let Ok(path) = line.build() {
                    w.paint_path(path, arrow);
                }
                let mut tip = PathBuilder::fill();
                tip.move_to(point(px(head[0].0), px(head[0].1)));
                tip.line_to(point(px(head[1].0), px(head[1].1)));
                tip.line_to(point(px(head[2].0), px(head[2].1)));
                tip.close();
                if let Ok(path) = tip.build() {
                    w.paint_path(path, arrow);
                }
            }
            Mark::Crop(_) => {}
        }
    }
    let crop = marks.iter().rev().find_map(|m| match m {
        Mark::Crop(a) => Some(area(a)),
        _ => None,
    });
    if let Some(kept) = crop {
        let dim = rgba(0x0000_0099);
        let (l, t, r, b) = (
            picture.left(),
            picture.top(),
            picture.right(),
            picture.bottom(),
        );
        for side in [
            Bounds::from_corners(point(l, t), point(r, kept.top())),
            Bounds::from_corners(point(l, kept.bottom()), point(r, b)),
            Bounds::from_corners(point(l, kept.top()), point(kept.left(), kept.bottom())),
            Bounds::from_corners(point(kept.right(), kept.top()), point(r, kept.bottom())),
        ] {
            w.paint_quad(fill(side, dim));
        }
        let edge = if dragging_crop { 2. } else { 1. };
        w.paint_quad(PaintQuad {
            bounds: kept,
            corner_radii: Corners::default(),
            background: transparent_black().into(),
            border_widths: Edges::all(px(edge)),
            border_color: rgb(0xffffff).into(),
            border_style: BorderStyle::Dashed,
        });
    }
}
