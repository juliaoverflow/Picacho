# The message list's table view

The message list's table view: `manage/list_columns.rs` (`ListView`, `Columns`: which columns show, in order, and their widths in whole pixels, kept in the `organizing` preference beside `density` and read leniently, so an older or newer version never loses its rules over a view or column it doesn't know: unknown views are the cards, unknown columns are skipped, at most `MAX_READ` entries are read, widths are clamped and the last text column can't be hidden).
`display/list_table.rs` draws it on the desktop (`MailApp::shows_table`; phones keep the cards): the headers sort through `list_sort` (`sort_after_click`), reorder by drag and drop (`ColumnDrag`) and resize through the panes' `Pane::Column` drag (`begin_resize`/`resize_to`/`end_resize`, saved once the drag ends;
the flexible column's edge pushes the next resizable column the other way). The subject (or the last text column) is the flexible column, at least its width wide;
header and rows share one sideways scroller (`table_scroll`, restricted to its axis so wheel gestures don't scroll both), with the rows' vertical scrollbar laid over the list's edge.
Rows share their clicks, menu and drag with the cards (`row_interactions`).
