//! The message list's table view (`list_table`), laid out by GPUI.
use super::list_table::TABLE_ROW_HEIGHT;
use super::organize::OrgAction;
use super::tests::{act, frame, two_accounts};
use super::*;
use crate::manage::list_columns::{ColumnKind, Columns, ListView, MAX_WIDTH};
use crate::manage::organize::{Density, Organizing};
use std::prelude::v1::test;

fn org(view: &Entity<MailApp>, action: OrgAction, cx: &mut VisualTestContext) {
    act(view, Action::Organize(action), cx);
    frame(cx);
}

fn kinds(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Vec<ColumnKind> {
    view.read_with(cx, |this, _| {
        this.org.columns.list().iter().map(|c| c.kind).collect()
    })
}

fn width(view: &Entity<MailApp>, kind: ColumnKind, cx: &mut VisualTestContext) -> u16 {
    view.read_with(cx, |this, _| this.org.columns.get(kind).unwrap().width)
}

fn drag(view: &Entity<MailApp>, pane: Pane, from: f32, to: f32, cx: &mut VisualTestContext) {
    view.update(cx, |this, cx| {
        this.begin_resize(pane, from, cx);
        this.resize_to(to, cx);
        this.end_resize(cx);
    });
    frame(cx);
}

/// What's kept for the next start.
fn saved(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Organizing {
    view.read_with(cx, |this, _| Organizing::load(&this.backend.store))
}

#[gpui::test]
fn the_table_shows_columns_that_sort_resize_move_and_hide(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("table-header").is_none());

    org(&view, OrgAction::SetView(ListView::Table), cx);
    assert!(cx.debug_bounds("table-header").is_some());
    assert_eq!(saved(&view, cx).view, ListView::Table);
    let first = view.read_with(cx, |this, _| this.messages[this.visible[0]].id.clone());
    let row = Box::leak(format!("row-{first}").into_boxed_str());
    let row = cx.debug_bounds(row).expect("the first row");
    assert_eq!(row.size.height, px(TABLE_ROW_HEIGHT));
    view.read_with(cx, |this, _| {
        assert_eq!(this.row_height(), TABLE_ROW_HEIGHT)
    });
    // Each column's header lines up over its cells: the subject's takes
    // the room the others leave.
    let header = cx.debug_bounds("table-header").unwrap();
    let subject = cx.debug_bounds("column-subject").unwrap();
    assert!(
        subject.size.width > px(f32::from(ColumnKind::Subject.default_width()) - 1.),
        "{subject:?}"
    );
    assert!(subject.right() <= header.right(), "{subject:?} {header:?}");

    // A header click sorts by its column; again, the other way.
    org(&view, OrgAction::SortByColumn(ColumnKind::From), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.list_sort.field, list_sort::SortField::Sender);
        assert!(!this.list_sort.descending);
    });
    org(&view, OrgAction::SortByColumn(ColumnKind::From), cx);
    view.read_with(cx, |this, _| assert!(this.list_sort.descending));
    // Columns without an order leave it.
    org(&view, OrgAction::SortByColumn(ColumnKind::Account), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.list_sort.field, list_sort::SortField::Sender)
    });

    // Dragging an edge resizes its column, kept once the drag ends.
    let from = width(&view, ColumnKind::From, cx);
    drag(
        &view,
        Pane::Column {
            kind: ColumnKind::From,
            inverse: false,
        },
        300.,
        360.,
        cx,
    );
    assert_eq!(width(&view, ColumnKind::From, cx), from + 60);
    assert_eq!(
        saved(&view, cx)
            .columns
            .get(ColumnKind::From)
            .unwrap()
            .width,
        from + 60
    );
    // The subject's edge pushes the next column the other way.
    let date = width(&view, ColumnKind::Date, cx);
    drag(
        &view,
        Pane::Column {
            kind: ColumnKind::Date,
            inverse: true,
        },
        800.,
        840.,
        cx,
    );
    assert_eq!(width(&view, ColumnKind::Date, cx), date - 40);
    // Never past a column's bounds.
    drag(
        &view,
        Pane::Column {
            kind: ColumnKind::From,
            inverse: false,
        },
        300.,
        -5000.,
        cx,
    );
    assert_eq!(
        width(&view, ColumnKind::From, cx),
        ColumnKind::From.min_width()
    );

    // Shown and hidden from the headers' menu.
    org(&view, OrgAction::ToggleColumn(ColumnKind::Size), cx);
    assert!(cx.debug_bounds("column-size").is_some());
    org(&view, OrgAction::ToggleColumn(ColumnKind::Size), cx);
    assert!(cx.debug_bounds("column-size").is_none());
    // The last text column stays.
    org(&view, OrgAction::ToggleColumn(ColumnKind::Subject), cx);
    org(&view, OrgAction::ToggleColumn(ColumnKind::From), cx);
    org(&view, OrgAction::ToggleColumn(ColumnKind::Date), cx);
    assert!(kinds(&view, cx).contains(&ColumnKind::Date));
    assert!(cx.debug_bounds("column-date").is_some());
    org(&view, OrgAction::ResetColumns, cx);
    assert_eq!(saved(&view, cx).columns, Columns::default());

    // Dropped on another header, a column takes its place.
    org(
        &view,
        OrgAction::MoveColumn(ColumnKind::Date, ColumnKind::Select),
        cx,
    );
    assert_eq!(kinds(&view, cx)[0], ColumnKind::Date);
    org(&view, OrgAction::ShiftColumn(ColumnKind::Date, 1), cx);
    assert_eq!(kinds(&view, cx)[1], ColumnKind::Date);
    let date = cx.debug_bounds("column-date").unwrap();
    let select = cx.debug_bounds("column-select").unwrap();
    assert!(
        select.right() <= date.left() + px(1.),
        "{select:?} {date:?}"
    );

    // Wider than the list, the table scrolls sideways within it.
    drag(
        &view,
        Pane::Column {
            kind: ColumnKind::From,
            inverse: false,
        },
        0.,
        f32::from(MAX_WIDTH),
        cx,
    );
    let list = cx.debug_bounds("message-list").unwrap();
    let table = cx.debug_bounds("message-table").unwrap();
    let header = cx.debug_bounds("table-header").unwrap();
    assert!(table.right() <= list.right() + px(1.), "{table:?} {list:?}");
    assert!(header.size.width > list.size.width, "{header:?} {list:?}");

    // Cards again: the table's columns are kept for next time.
    org(&view, OrgAction::SetDensity(Density::Compact), cx);
    assert!(cx.debug_bounds("table-header").is_none());
    let kept = saved(&view, cx);
    assert_eq!(kept.view, ListView::Cards);
    assert_eq!(kept.columns.get(ColumnKind::From).unwrap().width, MAX_WIDTH);
}

#[gpui::test]
fn the_table_is_offered_beside_the_cards(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let has = |entries: &[Entry], action: &OrgAction| {
        entries
            .iter()
            .any(|e| matches!(e, Entry::Item { action: Action::Organize(a), .. } if a == action))
    };
    let entries = view.read_with(cx, |this, _| this.org_filter_entries());
    assert!(has(&entries, &OrgAction::SetView(ListView::Table)));
    assert!(!has(&entries, &OrgAction::ColumnsMenu));
    org(&view, OrgAction::SetView(ListView::Table), cx);
    let entries = view.read_with(cx, |this, _| this.org_filter_entries());
    assert!(has(&entries, &OrgAction::ColumnsMenu));
    // The headers' menu names every column, and moves the one clicked.
    let entries = view.read_with(cx, |this, _| this.column_entries(Some(ColumnKind::From)));
    for kind in ColumnKind::ALL {
        assert!(has(&entries, &OrgAction::ToggleColumn(kind)), "{kind:?}");
    }
    assert!(has(&entries, &OrgAction::ShiftColumn(ColumnKind::From, -1)));
    assert!(has(&entries, &OrgAction::ShiftColumn(ColumnKind::From, 1)));
    org(&view, OrgAction::ColumnsMenu, cx);
    view.read_with(cx, |this, _| assert!(this.menu.is_some()));
    // Settings shows the columns' chips while the list is a table.
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    frame(cx);
    assert!(cx.debug_bounds("column-chip-size").is_some());
}
