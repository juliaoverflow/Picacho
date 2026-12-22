# Workspaces (sets of accounts, calendars and address books shown together)

Workspaces (sets of accounts, calendars and address books shown together): `manage/workspaces.rs` (the `workspaces` preference;
each kind is a `Pick`, every one or a chosen set; `Workspaces::current_at` is the one on, by hand or by schedule, reusing `inbox_control::QuietWindow`;
`announces_account` is asked by `inbox_control::Gate`, so the background monitor and Proton's pushes keep quiet too;
`switch_in` switches away from the window). `widgets::snapshot` marks each account `shown` and names the `workspace`, so All Accounts in every widget (Rust's `filtered_*`, Android's `WidgetStore`, iOS's `WidgetSnapshot`) and Waybar is the workspace's, and lists `workspaces` for the tray;
`display/tray.rs` follows the snapshots (`follow`) for its tooltip and a workspace menu sending `TrayCommand::Workspace` (handled by `shell.rs` in the window's process, `resident.rs` in the background one);
Linux's tray is told from the snapshots' thread, while macOS's and Windows' (tray-icon, main thread only) get one coalesced `TrayCommand::Refresh` on the main thread, answered with `tray::apply`.
`display/badge` puts the snapshots' `total_unread` on the app icon (`show_unread`, called by `widgets::publish` in every process): the Dock's `NSDockTile` and Windows' `ITaskbarList3` overlay on the main thread (`attach`), iOS's `setBadgeCount` through Notifications.swift and from the Notification Service Extension's answer (`widgets::inbox_unread`), Linux's `com.canonical.Unity.LauncherEntry` signal from a thread of its own.
`display/workspaces.rs` is the window's side: the switcher (sidebar, rail, phones' Mailboxes), `in_workspace` and `shown_tree` (what the sidebar lists), `workspace_accounts` (what All Accounts' scope and counts draw on, in `update_scope` and `refresh_counts`), `workspace_agenda` and `shows_calendar` (through `Backend::agenda_in`), reminders filtered by `Backend::event_calendars`, `workspace_contacts` (through `Backend::contacts_in`;
the Contacts page and `MailApp::contacts`), `workspace_from` (compose), `apply_workspace` (on the 20-second timer, for schedules;
`views_moved` leaves a hidden mailbox), and Settings → Workspaces: `workspaces_page` (the list, templates) and `workspace_page` (`Page::Workspace`, one workspace;
phones go back from it to the list in `mobile_back`). New code listing accounts, calendars or contacts for the person to look at should go through these;
Settings and anything that syncs or sends should keep using every one.
