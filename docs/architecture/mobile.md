# Phones and tablets

Phones and tablets: `src/display-mobile/` is a child module of `display::ui` (declared there with `#[path]`), so it renders the same state and dispatches the same `Action`s, reusing the desktop's message body, Settings pages, setup flow, composer and dialogs inside touch chrome.
It is on for iOS and Android builds; on a desktop, `PICACHO_MOBILE=1` previews it in a phone-sized window (`PICACHO_MOBILE_TOP` and `PICACHO_MOBILE_BOTTOM` set the simulated safe area).
Controls are at least `mobile::TOUCH` points; give new text fields a keyboard layout in `keyboard_fields`.
A tablet is a screen whose shorter side is at least `mobile::TABLET_SIDE` (`Mobile::tablet`, by the device's screen);
its full-screen views lay panes side by side within `Mobile::pane_room` (`attachments::preview_beside`, `local_folders::panes`), and Back first undoes a pane that took another's place (`mobile_app_view_back`).
Whether a hardware keyboard is connected is `display/hardware_keyboard.rs`, told by Android's configuration (`Native.hardwareKeyboard`) and iPadOS's GameController (`Keyboards.swift`, `picacho_ios_hardware_keyboard`), else learned from keys only a hardware keyboard sends (`MailApp::hardware_keyboard`);
`shows_shortcuts` gates Settings → Keyboard Shortcuts on it. `shortcuts::MAC_KEYS` makes `secondary` ⌘ on iPadOS too (`shortcuts::for_gpui` spells it out for GPUI).
Calendar, Tasks and the composer have a tablet's panes too: `calendar_compact` lays the calendar out as a phone's only below `TABLET_CALENDAR` of room, the planner and the Tasks rail go beside at `PLANNER_BESIDE_TABLET` and `TASKS_RAIL_TABLET`, an item editor opens beside a full-screen view at `EDITOR_BESIDE` (`mobile_editor_beside`, `mobile_item_editor_pane`, taking `EDITOR_PANE` from `pane_room`), and on a split screen the composer takes the reader's place (`mobile_composer_beside`, `mobile_composer_pane`) unless `Mobile::composer_full`, which its bar's button toggles (`ComposerEvent::FullScreen`, told where it is through `Composer::beside`).
Keyboard shortcut presets (`display/shortcut_presets.rs`) are a layer between each action's default and `shortcuts.txt`'s own lines (`shortcuts::base`);
a shortcut whose first key is typed as is (Gmail's `e`) is bound only under `shortcuts::GUARD`, the `Browse` key context the main window's root adds while no dialog is open (`MailApp::browsing`), with no `Input` or `PopupMenu` focused.
Security keys reach phones over USB-C and NFC (`security_keys_available`, `phone_cards`).
