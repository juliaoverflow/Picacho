# src/display (also applies to src/display-mobile)

GPUI views. Shared state and `Action`s are in `ui.rs` (`MailApp`). `display-mobile` is a child module of `ui` and renders the same state, so don't fork logic into it.

- No literal interface text: use `t!("id")` or `t!("id", name = value)`, with messages in `locales/en/<view>.ftl` (see `locales/AGENTS.md`).
- `render` must be cheap: no SQLite, no copying bodies (use `selected_ref()`, `reading_options`, `loaded_unread`), no repeating animations. Do work on the background executor. See "Frame budget" in `docs/DISPLAY.md`.
- Right-to-left: write views left to right. Physical things say so: `Insets::in_direction`, `menu_origin`, pointer and swipe math, `Svg::mirror_in_rtl`.
- Save files through `save_to.rs` (`ask_save_file`/`ask_save_folder`, write to `path()`, then `commit()`), never `prompt_for_new_path`.
- A new window type checks `applock::covered` in `render` and draws `applock::cover`. If it can open on iOS, call `window::detached_opened` and pad with `window::detached_insets`.
- A new toolbar action becomes a `Tool` in `manage/toolbar.rs` (`Bar::offered`, `locales/en/toolbar.ftl`), drawn in `toolbar.rs` and `display-mobile/reader.rs`.
- Mobile: touch targets are at least `mobile::TOUCH`. New text fields get a layout in `keyboard_fields`.
- Single-key shortcuts are bound only under `shortcuts::GUARD`.
- Settings: label settings with `setting_label` (or `setting`, `setting_row`, `switch_setting`, `toggle_row`) so Settings' search finds them. Rows shown only while another setting is on or chosen go through `shown_with(rows, shown, parent, …)`, not `if`/`.when`, so they're found while hidden.
- Tests: `#[gpui::test]` with `TestAppContext`. Layout sizes are in `responsive_tests.rs`. When changing views or onboarding, also run `cargo test --features sample-data`.
