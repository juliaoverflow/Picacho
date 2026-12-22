# Settings' search

Settings' search: `display/settings_search.rs` (tests in `settings_search_tests.rs`).
`Finding` holds the field above the list of pages (the phone's too), the index and the `Mark`.
When typing starts (`settings_search_changed`, from the field's `Change`), `settings_index` builds every page of `settings_pages` once through `page_body` without drawing it, noting what it offers into a thread-local, in order (`Piece`): each setting from `setting_label` (`noted`), every message from `i18n::listen` (`heard`, `i18n::text` and `format` telling it), the labels of buttons, links and choices (`button_of`, `link`, `segmented`, `dropdown`: `heard`, `chosen`), and groups from `settings_group` (`grouped`).
`entries` turns that into `Entry`s: settings, pages, and other text put with the setting it belongs to (`near`: the texts between a setting's name and the setting;
else, within the group, a choice with the setting after it and other text with the one above), leaving out names already listed and pieces of a longer message (`fragment`).
Rows shown only once another setting is on or chosen go through `MailApp::shown_with(rows, shown, parent, add)` (`Fresh` makes the empty `Rows`, `Div` or `Vec` they're built into while hidden), which builds them while gathering, noted with `under` that setting;
Developer's other subtabs are built too (`noting_tab`, `Entry::tab`). The index is forgotten once the field is empty.
`matching` folds case and accents (`palette::fold`) and needs every word in the name, the page's, group's or setting's name, or the description, a setting's name counting most, then other text.
`settings_results` replaces the page while something is typed; `FindAction::Open` opens a result's page (and subtab) with the setting marked (`marks_setting`: `setting_label` tints it;
`marks_text`: buttons and links ring the text found) and scrolled into view (`settings_mark_anchor`), saying which setting shows one that's hidden;
another page lets go of the mark.
