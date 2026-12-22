# src/display (also applies to src/display-mobile)

GPUI views. Shared state (`MailApp`) and `Action`s are in `ui/`. `display-mobile` is a child module of `ui` and renders the same state, so don't fork logic into it.

`ui.rs` only declares `ui`'s modules, its imports and the `actions!` key actions. Under `ui/`:

- `state.rs`: the `MailApp` struct and its text inputs; `action.rs`: `Action`; `types.rs`: constants, `Colors`, `Modal`, `Page`, `Entry` and the other small types; `helpers.rs`: free functions (formatting, menus' geometry, spinners, key bindings); `launch.rs`: `run`, `new_backend`, the main window and menus.
  `ui.rs` re-exports them (`pub use state::*` …), so `ui::MailApp` and `ui::run` keep their paths. Items are a level wider than they look (`pub(super)` is `ui`, `pub(in crate::display)` is `display`), and the globs cap each at its own.
  A name that `gpui::*` also exports needs a named import in `ui.rs`, as `Action` has.

`MailApp`'s methods are in `ui/<area>.rs`, one `impl MailApp` each, `pub(super)` so the rest of `ui` can call them:

- `startup` (construction), `lifecycle` (activation, closing), `preferences` (language, motion, theme, tray), `render`
- `list_loading` (filters, search, judging, counts), `list_view`, `selection`, `sidebar`, `mailbox_sync`, `inbox_watch` (new mail, notifications)
- `dispatch` (`handle` for every `Action`), `mail_actions` (apply, undo, move, label, erase), `folder_menus`, `mail_menus`, `notices` (toasts, background tasks)
- `setup_flow` and `setup_screens` (adding accounts), `account_settings`, `message_tools` (source, sender checks, attachments), `controls` (buttons, fields, links, top bar), `modals` (popup menus, dialogs)
- Tests: `ui/tests.rs`.

A new method goes in the matching file, or a new one. The files in `scripts/size-limits.txt` (`ui.rs` among them) may not grow.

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
