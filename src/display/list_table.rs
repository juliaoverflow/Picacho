//! The message list as a table (`manage::list_columns`): a header of column
//! titles over a row per message. A header is clicked to sort by its
//! column (again to sort the other way), dragged onto another to move it,
//! and its edge dragged to resize it; right-clicked, the headers offer
//! every column to show or hide. The columns' order and widths are kept
//! with the rest of `Organizing`.
//!
//! The subject (or, without it, the last text column) takes the room the
//! others leave; when they need more than the list has, the table scrolls
//! sideways, its header with it.
//!
//! Phones keep the cards: their list is too narrow for columns.
use super::organize::OrgAction;
use super::*;
use crate::manage::list_columns::{ColumnKind, Columns, ListView};
use crate::manage::model::Priority;

/// A table row's height.
pub(super) const TABLE_ROW_HEIGHT: f32 = 32.;
/// The header's height.
const HEADER_HEIGHT: f32 = 28.;
/// Space before the first column.
const LEFT: f32 = 6.;
/// Space after the last column: room for the list's scrollbar.
const RIGHT: f32 = 16.;
/// The widest the recipients read for the To column (a huge header costs no
/// more than any other).
const MAX_RECIPIENTS: usize = 2048;

/// A column header being dragged onto another, to move it there.
#[derive(Clone)]
pub(super) struct ColumnDrag {
    pub(super) kind: ColumnKind,
    label: SharedString,
}

/// What follows the pointer while a header is dragged.
pub(super) struct ColumnDragPreview {
    label: SharedString,
    c: Colors,
}

impl Render for ColumnDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let c = self.c;
        div()
            .h(px(HEADER_HEIGHT))
            .px_2()
            .flex()
            .items_center()
            .rounded(px(radius_sm()))
            .bg(rgb(c.raised))
            .border_1()
            .border_color(rgb(c.accent))
            .shadow_md()
            .text_size(c.ts(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.text))
            .child(self.label.clone())
    }
}

/// A column's name, in its header (as a tooltip for icon columns) and in
/// the menu choosing columns.
pub(super) fn column_label(kind: ColumnKind) -> &'static str {
    match kind {
        ColumnKind::Select => t!("list-table-column-select"),
        ColumnKind::Unread => t!("list-table-column-unread"),
        ColumnKind::Star => t!("list-table-column-star"),
        ColumnKind::Attachment => t!("list-table-column-attachment"),
        ColumnKind::Priority => t!("list-table-column-priority"),
        ColumnKind::From => t!("list-table-column-from"),
        ColumnKind::To => t!("list-table-column-to"),
        ColumnKind::Subject => t!("list-table-column-subject"),
        ColumnKind::Date => t!("list-table-column-date"),
        ColumnKind::Size => t!("list-table-column-size"),
        ColumnKind::Account => t!("list-table-column-account"),
        ColumnKind::Folder => t!("list-table-column-folder"),
        ColumnKind::Labels => t!("list-table-column-labels"),
    }
}

/// What clicking a column's header sorts the list by, if anything.
pub(super) fn sort_field(kind: ColumnKind) -> Option<list_sort::SortField> {
    use list_sort::SortField;
    Some(match kind {
        ColumnKind::Unread => SortField::Unread,
        ColumnKind::Star => SortField::Starred,
        ColumnKind::Attachment => SortField::Attachments,
        ColumnKind::Priority => SortField::Priority,
        ColumnKind::From => SortField::Sender,
        ColumnKind::To => SortField::Recipient,
        ColumnKind::Subject => SortField::Subject,
        ColumnKind::Date => SortField::Date,
        ColumnKind::Size => SortField::Size,
        ColumnKind::Select | ColumnKind::Account | ColumnKind::Folder | ColumnKind::Labels => {
            return None;
        }
    })
}

/// The icon an icon column's header shows.
fn header_icon(kind: ColumnKind) -> Option<&'static str> {
    match kind {
        ColumnKind::Unread => Some("mail"),
        ColumnKind::Star => Some("star"),
        ColumnKind::Attachment => Some("paperclip"),
        ColumnKind::Priority => Some("arrow-up-down"),
        _ => None,
    }
}

/// The order of the list once `kind`'s header is clicked: by its column
/// the way round it's wanted first, or the other way when already sorted
/// by it.
pub(super) fn sort_after_click(
    current: list_sort::ListSort,
    kind: ColumnKind,
) -> Option<list_sort::ListSort> {
    let field = sort_field(kind)?;
    Some(if current.field == field {
        list_sort::ListSort {
            descending: !current.descending,
            ..current
        }
    } else {
        list_sort::ListSort::by(field)
    })
}

/// A cell `width` wide, or (the flexible column) at least that wide and
/// taking what the others leave.
fn cell(width: u16, flexible: bool) -> Div {
    let d = div().h_full().flex().items_center().overflow_hidden();
    if flexible {
        d.flex_1().min_w(px(f32::from(width)))
    } else {
        d.w(px(f32::from(width))).flex_shrink_0()
    }
}

/// A right-to-left table's sideways scroll as its scrollbar sees it. The
/// scrollbar draws its thumb from the left, as far along as the offset
/// says; a right-to-left table's offset counts from its right edge (where
/// its first column is), so it's turned around: unscrolled, the thumb is
/// on the right.
#[derive(Clone)]
struct ScrollFromLeft(ScrollHandle);

impl gpui_component::scroll::ScrollbarHandle for ScrollFromLeft {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.bounds()
    }

    fn offset(&self) -> Point<Pixels> {
        let offset = self.0.offset();
        point(-self.0.max_offset().x - offset.x, offset.y)
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        let max = self.0.max_offset().x;
        let from_start = (-max - offset.x).clamp(-max, px(0.));
        self.0.set_offset(point(from_start, offset.y));
    }

    fn content_size(&self) -> Size<Pixels> {
        (self.0.max_offset() + self.0.bounds().size.into()).into()
    }
}

impl MailApp {
    /// Whether the list shows the table: chosen, and not on a phone.
    pub(super) fn shows_table(&self) -> bool {
        self.org.view == ListView::Table && !self.mobile.on
    }

    /// The table's narrowest width: every column at its width, and the
    /// space around them.
    fn table_width(&self) -> f32 {
        // At most 12 columns of at most 1600 pixels: exact in an f32.
        self.org.columns.total_width() as f32 + LEFT + RIGHT
    }

    /// The list's table: the headers, and the rows below them, scrolling
    /// sideways together when they're wider than the list.
    pub(super) fn message_table(&self, count: usize, cx: &Context<Self>) -> AnyElement {
        let entity = cx.entity();
        let mut list = uniform_list("message-list", count, move |range, _, cx| {
            entity.update(cx, |this, cx| {
                this.want_rows(range.clone(), cx);
                range
                    .map(|i| this.table_row(this.visible[i], cx))
                    .collect::<Vec<_>>()
            })
        })
        .track_scroll(&self.list_scroll)
        .flex_1()
        .min_h_0();
        // Sideways gestures scroll the table, not the rows.
        list.style().restrict_scroll_to_axis = Some(true);
        let table = div()
            .id("message-table")
            .debug_selector(|| "message-table".into())
            .track_scroll(&self.table_scroll)
            .overflow_x_scroll()
            .restrict_scroll_to_axis();
        let frame = div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col();
        if count == 0 {
            // The headers, and below them (at the list's own width, not
            // the columns') what an empty list says.
            return frame
                .child(
                    table.flex_shrink_0().child(
                        div()
                            .w_full()
                            .min_w(px(self.table_width()))
                            .child(self.table_header(cx)),
                    ),
                )
                .child(self.empty_list(cx))
                .into_any_element();
        }
        frame
            .child(
                table.flex_1().min_h_0().child(
                    div()
                        .h_full()
                        .w_full()
                        .min_w(px(self.table_width()))
                        .flex()
                        .flex_col()
                        .child(self.table_header(cx))
                        .child(list),
                ),
            )
            // The scrollbars stay at the list's edges, wherever the table
            // has scrolled sideways.
            .child(
                div()
                    .absolute()
                    .top(px(HEADER_HEIGHT))
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .child(
                        gpui_component::scroll::Scrollbar::vertical(&self.list_scroll)
                            .placement(super::panes::scrollbar_placement()),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(if crate::i18n::direction().is_rtl() {
                        gpui_component::scroll::Scrollbar::horizontal(&ScrollFromLeft(
                            self.table_scroll.clone(),
                        ))
                    } else {
                        gpui_component::scroll::Scrollbar::horizontal(&self.table_scroll)
                    }),
            )
            .into_any_element()
    }

    /// The row of column titles.
    fn table_header(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let columns = &self.org.columns;
        let flexible = columns.flexible();
        let mut header = div()
            .id("table-header")
            .debug_selector(|| "table-header".into())
            .role(Role::Row)
            .aria_label(t!("list-table-header"))
            .h(px(HEADER_HEIGHT))
            .flex_shrink_0()
            .w_full()
            .pl(px(LEFT))
            .pr(px(RIGHT))
            .flex()
            .items_center()
            .bg(rgb(c.bg))
            .border_b_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.muted))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, e: &MouseDownEvent, _, cx| {
                    let entries = this.column_entries(None);
                    this.open_menu(e.position, entries, cx)
                }),
            );
        for (i, column) in columns.list().iter().enumerate() {
            header = header.child(self.header_cell(
                column.kind,
                column.width,
                flexible == Some(column.kind),
                self.resize_target(columns, i),
                cx,
            ));
        }
        header
    }

    /// The column the handle at the end of the `i`th one resizes: its own,
    /// or, for the flexible column (whose width follows the others), the
    /// next resizable one, which its edge pushes. None where no column can
    /// be resized from there.
    fn resize_target(&self, columns: &Columns, i: usize) -> Option<(ColumnKind, bool)> {
        let list = columns.list();
        let kind = list.get(i)?.kind;
        if kind.is_icon() {
            return None;
        }
        if columns.flexible() != Some(kind) {
            return Some((kind, false));
        }
        list[i + 1..]
            .iter()
            .find(|c| !c.kind.is_icon())
            .map(|c| (c.kind, true))
    }

    /// One column's title: sorts on a click, moves when dragged onto
    /// another, and resizes from its right edge.
    fn header_cell(
        &self,
        kind: ColumnKind,
        width: u16,
        flexible: bool,
        resize: Option<(ColumnKind, bool)>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let c = self.colors();
        let label = column_label(kind);
        let sorted = sort_field(kind)
            .filter(|f| *f == self.list_sort.field)
            .map(|_| self.list_sort.descending);
        let key = kind.key();
        let selector = format!("column-{key}");
        let mut el = cell(width, flexible)
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector)
            .relative()
            .gap(px(4.))
            .role(Role::ColumnHeader)
            .aria_label(label)
            .when(kind.is_icon(), |d| d.justify_center())
            .when(!kind.is_icon(), |d| d.px(px(6.)))
            .when(sorted.is_some(), |d| d.text_color(rgb(c.accent)));
        el = match kind {
            ColumnKind::Select => {
                let n = self.selection.len();
                let all = n > 0 && n >= self.selectable_count();
                el.child(table_checkbox(all, n > 0 && !all, c))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, w, cx| this.handle(Action::SelectAll, w, cx)))
            }
            _ => {
                let content = match header_icon(kind) {
                    Some(icon) => {
                        icon_el(icon, 12., if sorted.is_some() { c.accent } else { c.muted })
                            .into_any_element()
                    }
                    None => div().min_w_0().truncate().child(label).into_any_element(),
                };
                el.child(content).when_some(sorted, |d, descending| {
                    d.when(!kind.is_icon(), |d| {
                        d.child(icon_el(
                            if descending { "arrow-down" } else { "arrow-up" },
                            11.,
                            c.accent,
                        ))
                    })
                })
            }
        };
        if sort_field(kind).is_some() {
            el = el
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.soft)))
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Organize(OrgAction::SortByColumn(kind)), w, cx)
                }));
        }
        let tip: SharedString = match sort_field(kind) {
            Some(_) => t!("list-table-sort-by", column = label).into(),
            None => label.into(),
        };
        el.tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            .on_drag(
                ColumnDrag {
                    kind,
                    label: label.into(),
                },
                move |drag: &ColumnDrag, _, _, cx| {
                    cx.new(|_| ColumnDragPreview {
                        label: drag.label.clone(),
                        c,
                    })
                },
            )
            .drag_over::<ColumnDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
            .on_drop(cx.listener(move |this, d: &ColumnDrag, w, cx| {
                this.handle(Action::Organize(OrgAction::MoveColumn(d.kind, kind)), w, cx)
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let entries = this.column_entries(Some(kind));
                    this.open_menu(e.position, entries, cx)
                }),
            )
            .children(resize.map(|(target, inverse)| self.column_handle(target, inverse, cx)))
    }

    /// The grab area at a header's right edge, resizing `target` (pushed
    /// the other way when `inverse`: the flexible column's edge).
    fn column_handle(
        &self,
        target: ColumnKind,
        inverse: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let pane = Pane::Column {
            kind: target,
            inverse,
        };
        let active = self.resizing_pane() == Some(pane);
        let selector = format!("resize-column-{}", target.key());
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector)
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(-3.))
            .w(px(6.))
            .flex()
            .justify_center()
            .cursor(CursorStyle::ResizeLeftRight)
            .group("column-handle")
            .child(
                div()
                    .w(px(2.))
                    .h_full()
                    .when(active, |d| d.bg(rgb(c.accent)))
                    .when(!active, |d| {
                        d.bg(rgb(c.border))
                            .group_hover("column-handle", |s| s.bg(rgb(c.accent)))
                    }),
            )
            .tooltip(move |w, cx| {
                Tooltip::new(t!("list-table-resize", column = column_label(target))).build(w, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    this.begin_resize(pane, super::panes::layout_x(e.position.x, w), cx);
                }),
            )
            // A click on the edge isn't a click on the header (sorting).
            .on_click(|_, _, cx| cx.stop_propagation())
    }

    /// The headers' menu: every column, checked when shown; moving the
    /// column right-clicked (when one was); putting the columns back as
    /// they were; and the cards.
    pub(super) fn column_entries(&self, on: Option<ColumnKind>) -> Vec<Entry> {
        let columns = &self.org.columns;
        let mut entries: Vec<Entry> = ColumnKind::ALL
            .into_iter()
            .map(|kind| {
                checked(
                    column_label(kind),
                    columns.shows(kind),
                    Action::Organize(OrgAction::ToggleColumn(kind)),
                )
            })
            .collect();
        entries.push(Entry::Separator);
        if let Some(kind) = on {
            let at = columns.list().iter().position(|c| c.kind == kind);
            if at.is_some_and(|i| i > 0) {
                entries.push(entry(
                    t!("list-table-move-left"),
                    "arrow-left",
                    Action::Organize(OrgAction::ShiftColumn(kind, -1)),
                ));
            }
            if at.is_some_and(|i| i + 1 < columns.list().len()) {
                entries.push(entry(
                    t!("list-table-move-right"),
                    "arrow-right",
                    Action::Organize(OrgAction::ShiftColumn(kind, 1)),
                ));
            }
        }
        entries.push(entry(
            t!("list-table-reset"),
            "refresh",
            Action::Organize(OrgAction::ResetColumns),
        ));
        entries.push(entry(
            t!("list-table-show-as-cards"),
            "list",
            Action::Organize(OrgAction::SetView(ListView::Cards)),
        ));
        entries
    }

    /// One message's row in the table.
    pub(super) fn table_row(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(m) = self.messages.row(index).filter(|m| !m.pending) else {
            return placeholder_row(self.messages.id(index), c)
                .h(px(TABLE_ROW_HEIGHT))
                .into_any_element();
        };
        let id = m.id.clone();
        let selected = self.selected.as_ref() == Some(&m.id);
        let checked = self.selection.contains(&m.id);
        let highlighted = selected || checked;
        let row_group = SharedString::from(format!("row-group-{id}"));
        // A mailbox kept to its aliases sent it as the alias.
        let sender = match self.mask_for(m) {
            Some(k) if k.sent => k.sender(),
            _ => m.sender.to_string(),
        };
        let spoken = self.spoken_row(m, &sender);
        // Tinted with its first colored label's color.
        let (fill, fill_hover) = self.row_fill(m, highlighted);
        let columns = &self.org.columns;
        let flexible = columns.flexible();
        let weight = if m.unread {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        };
        let mut row = div()
            .id(SharedString::from(format!("row-{id}")))
            .debug_selector(|| format!("row-{id}"))
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_selected(selected)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.messages.len())
            .group(row_group.clone())
            .relative()
            .h(px(TABLE_ROW_HEIGHT))
            .w_full()
            .pl(px(LEFT))
            .pr(px(RIGHT))
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .items_center()
            .text_size(c.ts(13.))
            .font_weight(weight)
            .bg(rgb(fill))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(fill_hover)))
            .children(self.label_stripe(m))
            .children(self.watch_stripe(m));
        for column in columns.list() {
            let flex = flexible == Some(column.kind);
            let el = cell(column.width, flex);
            let el = if column.kind.is_icon() {
                el.justify_center()
            } else {
                el.px(px(6.)).gap(px(6.))
            };
            row = row.child(self.table_cell(
                el,
                column.kind,
                column.width,
                index,
                m,
                &sender,
                &row_group,
                cx,
            ));
        }
        row.map(|row| self.row_interactions(row, m, cx))
            .into_any_element()
    }

    /// What `kind`'s cell shows for `m`, in `el`.
    #[allow(clippy::too_many_arguments)]
    fn table_cell(
        &self,
        el: Div,
        kind: ColumnKind,
        width: u16,
        index: usize,
        m: &Mail,
        sender: &str,
        row_group: &SharedString,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let drafts = self.folder == Folder::Drafts;
        let text = |t: String| div().min_w_0().truncate().child(t);
        match kind {
            ColumnKind::Select if drafts => el.into_any_element(),
            ColumnKind::Select => {
                let checked = self.selection.contains(&m.id);
                let id = m.id.clone();
                el.child(
                    div()
                        .id(SharedString::from(format!("check-{}", m.id)))
                        .role(Role::CheckBox)
                        .aria_label(t!("ui-select"))
                        .aria_toggled(if checked {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .size(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(table_checkbox(checked, false, c))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                            cx.stop_propagation();
                            if e.modifiers().shift
                                && let Some(anchor) = this.select_anchor.clone()
                            {
                                this.select_range(&anchor, &id, cx);
                            } else {
                                this.handle(Action::ToggleSelected(id.clone()), w, cx)
                            }
                        })),
                )
                .into_any_element()
            }
            ColumnKind::Unread => {
                let id = m.id.clone();
                let unread = m.unread;
                el.child(
                    div()
                        .id(SharedString::from(format!("unread-{}", m.id)))
                        .role(Role::CheckBox)
                        .aria_label(t!("ui-unread"))
                        .aria_toggled(if unread {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .size(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius_xs()))
                        .hover(move |s| s.bg(rgb(c.border)))
                        .child(
                            div()
                                .size(px(8.))
                                .rounded_full()
                                .when(unread, |d| d.bg(rgb(c.accent)))
                                .when(!unread, |d| {
                                    d.border_1()
                                        .border_color(rgb(c.border))
                                        .opacity(0.)
                                        .group_hover(row_group.clone(), |s| s.opacity(1.))
                                }),
                        )
                        .tooltip(move |w, cx| {
                            Tooltip::new(if unread {
                                t!("ui-mark-as-read-3")
                            } else {
                                t!("ui-mark-as-unread-3")
                            })
                            .build(w, cx)
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, w, cx| {
                            cx.stop_propagation();
                            this.handle(Action::Read(id.clone()), w, cx)
                        })),
                )
                .into_any_element()
            }
            ColumnKind::Star if drafts => el.into_any_element(),
            ColumnKind::Star => {
                let star = m.starred;
                let id = m.id.clone();
                el.child(
                    div()
                        .id(SharedString::from(format!("star-{}", m.id)))
                        .role(Role::CheckBox)
                        .aria_label(t!("ui-star-2"))
                        .aria_toggled(if star { Toggled::True } else { Toggled::False })
                        .size(px(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius_xs()))
                        .when(!star, |d| {
                            d.opacity(0.)
                                .group_hover(row_group.clone(), |s| s.opacity(1.))
                        })
                        .hover(move |s| s.bg(rgb(c.border)))
                        .child(if star {
                            icon_el("star-filled", 14., organize::star_color(m, c))
                        } else {
                            icon_el("star", 14., c.muted)
                        })
                        .tooltip(move |w, cx| {
                            Tooltip::new(if star {
                                t!("ui-unstar-2")
                            } else {
                                t!("ui-star-2")
                            })
                            .build(w, cx)
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, w, cx| {
                            cx.stop_propagation();
                            this.handle(Action::Star(id.clone()), w, cx)
                        })),
                )
                .into_any_element()
            }
            ColumnKind::Attachment => el
                .when(m.has_attachments(), |d| {
                    d.child(icon_el("paperclip", 13., c.muted))
                })
                .into_any_element(),
            ColumnKind::Priority => match m.priority() {
                Priority::High => el.child(icon_el("arrow-up", 13., c.danger)),
                Priority::Low => el.child(icon_el("arrow-down", 13., c.muted)),
                Priority::Normal => el,
            }
            .into_any_element(),
            ColumnKind::From => {
                // Sent mail names the alias it went out as.
                let alias = self.sent_alias(m);
                el.child(text(sender.to_owned()))
                    .children(self.vip_mark(m, 12.))
                    .when_some(alias, |d, alias| {
                        d.child(alias_tag(&format!("sent-alias-{}", m.id), alias, c))
                    })
                    .into_any_element()
            }
            ColumnKind::To => el.child(text(self.recipients_brief(m))).into_any_element(),
            ColumnKind::Subject => el
                .children(self.list_tree_lead(index, cx))
                .child(
                    div().flex_1().min_w_0().truncate().child(
                        match self
                            .server_snippet(m)
                            .and_then(|f| f.subject.as_ref())
                            .and_then(|f| self.marked_text(m, f))
                        {
                            Some(marked) => marked.into_any_element(),
                            None => self
                                .hide_codes(m, &m.subject)
                                .into_owned()
                                .into_any_element(),
                        },
                    ),
                )
                .children(self.row_category(m, 10.))
                .child(self.row_marks(index, m))
                .when(m.answered, |d| d.child(icon_el("answered", 13., c.muted)))
                .when(m.forwarded, |d| d.child(icon_el("forwarded", 13., c.muted)))
                .when(self.snoozed_until(m).is_some(), |d| {
                    d.child(icon_el("snooze", 13., Hue::Violet.ink(c)))
                })
                .when_some(self.follow_up_of(m), |d, f| {
                    let overdue = f.overdue(chrono::Utc::now().timestamp());
                    d.child(icon_el(
                        "waiting",
                        13.,
                        if overdue { c.danger } else { Hue::Blue.ink(c) },
                    ))
                })
                .into_any_element(),
            ColumnKind::Date => el
                .text_size(c.ts(12.))
                .text_color(rgb(if m.unread { c.accent } else { c.muted }))
                // Wide enough, the whole date and time.
                .child(text(if width >= 170 {
                    date_full(m.date)
                } else {
                    date_short(m.date)
                }))
                .into_any_element(),
            ColumnKind::Size => el
                .justify_end()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text(human_size(u64::from(m.size))))
                .into_any_element(),
            ColumnKind::Account => el
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text(
                    self.accounts
                        .iter()
                        .find(|a| a.id == m.account)
                        .map(|a| a.label().to_owned())
                        .unwrap_or_default(),
                ))
                .into_any_element(),
            ColumnKind::Folder => el
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text(if m.folder == Folder::Other {
                    m.remote_folder.to_string()
                } else {
                    m.folder.label().to_owned()
                }))
                .into_any_element(),
            // As many as fit; the cell clips the rest.
            ColumnKind::Labels => el
                .overflow_hidden()
                .children(self.row_labels(m, 10., usize::MAX))
                .into_any_element(),
        }
    }

    /// The recipients' short names, for the To column: "me" for the
    /// person's own addresses.
    fn recipients_brief(&self, m: &Mail) -> String {
        let mut end = m.to.len().min(MAX_RECIPIENTS);
        while !m.to.is_char_boundary(end) {
            end -= 1;
        }
        let own: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        super::thread::short_names(&self.unreversed(m, &m.to[..end]), &own).join(", ")
    }

    /// The pane edge being dragged, if any.
    fn resizing_pane(&self) -> Option<Pane> {
        self.resizing.map(|r| r.pane())
    }

    /// Acts on the table's choices (`OrgAction`'s view and column actions,
    /// which `org_action` hands here).
    pub(super) fn table_action(
        &mut self,
        action: OrgAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            OrgAction::SetView(view) => {
                self.org.view = view;
                self.list_revision += 1;
                self.save_org(cx);
            }
            OrgAction::ToggleColumn(kind) => {
                if self.org.columns.toggle(kind) {
                    self.save_org(cx);
                } else {
                    self.notice(t!("list-table-keeps-one"), false, cx);
                }
            }
            OrgAction::MoveColumn(kind, onto) => {
                if self.org.columns.move_onto(kind, onto) {
                    self.save_org(cx);
                }
            }
            OrgAction::ShiftColumn(kind, by) => {
                if self.org.columns.shift(kind, by) {
                    self.save_org(cx);
                }
            }
            OrgAction::ResetColumns => {
                self.org.columns = Columns::default();
                self.save_org(cx);
            }
            OrgAction::SortByColumn(kind) => {
                if let Some(sort) = sort_after_click(self.list_sort, kind) {
                    self.handle(Action::SortList(sort), w, cx);
                }
            }
            OrgAction::ColumnsMenu => {
                let b = self.filter_anchor.get();
                let entries = self.column_entries(None);
                // Under the button's leading edge (its right, right to left).
                let x = if crate::i18n::direction().is_rtl() {
                    b.right()
                } else {
                    b.left()
                };
                self.open_menu(point(x, b.bottom() + px(4.)), entries, cx);
            }
            // The rest are `org_action`'s own.
            _ => {}
        }
    }

    /// Settings → Rules & Layout's columns, when the list is a table: a
    /// chip for each, filled when shown.
    pub(super) fn column_chips(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        div()
            .debug_selector(|| "column-chips".into())
            .flex()
            .flex_wrap()
            .gap_1()
            .children(ColumnKind::ALL.into_iter().map(|kind| {
                let on = self.org.columns.shows(kind);
                let selector = format!("column-chip-{}", kind.key());
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .role(Role::CheckBox)
                    .aria_label(column_label(kind))
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .px_2()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .gap_1()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(if on { c.accent } else { c.border }))
                    .bg(rgb(if on { c.soft } else { c.surface }))
                    .text_size(c.ts(12.))
                    .text_color(rgb(if on { c.accent } else { c.muted }))
                    .cursor_pointer()
                    .when(on, |d| d.child(icon_el("check", 11., c.accent)))
                    .child(column_label(kind))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Organize(OrgAction::ToggleColumn(kind)), w, cx)
                    }))
            }))
            .child(
                div()
                    .id("column-reset")
                    .debug_selector(|| "column-reset".into())
                    .px_2()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.accent))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.75))
                    .child(t!("list-table-reset"))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.handle(Action::Organize(OrgAction::ResetColumns), w, cx)
                    })),
            )
    }
}

/// A square checkbox for the table: checked, partly (some of the list
/// selected, in the header), or empty.
fn table_checkbox(on: bool, partly: bool, c: Colors) -> Div {
    div()
        .size(px(14.))
        .rounded(px(3.))
        .border_1()
        .border_color(rgb(if on || partly { c.accent } else { c.muted }))
        .bg(rgb(if on || partly { c.accent } else { c.surface }))
        .flex()
        .items_center()
        .justify_center()
        .when(on, |d| d.child(icon_el("check", 10., c.on_accent)))
        .when(partly, |d| {
            d.child(
                div()
                    .w(px(8.))
                    .h(px(2.))
                    .rounded_full()
                    .bg(rgb(c.on_accent)),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use list_sort::{ListSort, SortField};
    use std::prelude::v1::test;

    #[test]
    fn clicking_a_header_sorts_by_it_then_the_other_way() {
        let newest = ListSort::default();
        assert_eq!(
            sort_after_click(newest, ColumnKind::Date),
            Some(ListSort {
                field: SortField::Date,
                descending: false
            })
        );
        let az = sort_after_click(newest, ColumnKind::From).unwrap();
        assert_eq!(az, ListSort::by(SortField::Sender));
        assert!(!az.descending);
        let za = sort_after_click(az, ColumnKind::From).unwrap();
        assert!(za.descending);
        assert_eq!(
            sort_after_click(za, ColumnKind::Size),
            Some(ListSort::by(SortField::Size))
        );
        assert_eq!(sort_after_click(za, ColumnKind::Account), None);
        assert_eq!(sort_after_click(za, ColumnKind::Select), None);
    }

    #[test]
    fn every_column_has_a_name() {
        for kind in ColumnKind::ALL {
            assert!(!column_label(kind).is_empty(), "{kind:?}");
        }
    }
}
