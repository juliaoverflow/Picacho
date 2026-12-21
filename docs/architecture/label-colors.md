# Label colors

Label colors: `manage/label_colors.rs` (the `label-colors` preference, shared by `settings_sync`'s Organizing group;
`LabelColors` keeps the colored labels in priority order with a case-folded index, `first_color` picks a row's color, `read` parses the saved JSON leniently within `MAX_SAVED`/`MAX_LABELS`/`MAX_NAME`;
defaults are Thunderbird's `$label1`–`$label5`). Labels are matched by the name shown (`MailApp::shown_label` decodes Gmail's modified UTF-7), not per account.
`display/label_colors.rs` is the window's side: `row_fill`/`label_stripe`/`row_labels` for the cards, the table's `ColumnKind::Labels` and phone rows, `label_color_entries` (menus draw `Entry::Item::swatch` dots), the reader's chips, and Settings → Rules & Layout → Labels (`label_settings`, whose `reveal_anchor` scrolls the page to the editor when opened from a message).
