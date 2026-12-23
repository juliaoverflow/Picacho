#[path = "accounts.rs"]
mod accounts;
/// Notices, sync progress and errors spoken to screen readers (live regions).
#[path = "announce.rs"]
pub(crate) mod announce;
#[cfg(test)]
#[path = "announce_tests.rs"]
mod announce_tests;
#[path = "applock.rs"]
mod applock;
#[cfg(test)]
#[path = "applock_tests.rs"]
mod applock_tests;
#[path = "client_certificate.rs"]
mod client_certificate;
#[path = "impersonation.rs"]
mod impersonation;
#[cfg(test)]
#[path = "impersonation_tests.rs"]
mod impersonation_tests;
#[path = "links.rs"]
mod links;
/// The Profile Manager shown before Picacho starts.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[path = "profiles.rs"]
mod profiles;
#[path = "proton_login.rs"]
mod proton_login;
#[path = "reading_choices.rs"]
mod reading_choices;
#[path = "recovery.rs"]
mod recovery;
use crate::i18n::dates::Local as _;
use crate::manage::backend::calendar::tasks as tasks_model;
use crate::manage::backend::{KeyMethod, KeyPrompt};
use proton_login::ProtonStage;
#[path = "catalog.rs"]
mod catalog;
#[path = "listed.rs"]
mod listed;
use listed::{ListEntry, Listed, RowTest};
#[path = "categories.rs"]
mod categories;
#[path = "compose.rs"]
mod compose;
/// Settings → Local AI → Writing help, kept in step in open composers.
#[path = "compose_assist.rs"]
mod compose_assist;
#[cfg(test)]
#[path = "compose_assist_tests.rs"]
mod compose_assist_tests;
/// The contact editor's further fields, as text and back.
#[path = "contact_fields.rs"]
mod contact_fields;
#[path = "contacts.rs"]
mod contacts;
#[path = "encryption.rs"]
mod encryption;
/// The event editor's further details (RFC 9073, RFC 9253, RFC 9074's
/// reminders at places), as text and back.
#[path = "event_fields.rs"]
mod event_fields;
#[path = "hues.rs"]
mod hues;
#[path = "junk.rs"]
mod junk;
use hues::{Hue, person_index};
#[path = "label_colors.rs"]
mod label_colors;
#[cfg(test)]
#[path = "label_colors_tests.rs"]
mod label_colors_tests;
#[cfg(test)]
#[path = "layout_direction_tests.rs"]
mod layout_direction_tests;
#[path = "offline_policy.rs"]
mod offline_policy;
#[path = "outbox.rs"]
mod outbox;
#[cfg(test)]
#[path = "outbox_tests.rs"]
mod outbox_tests;
#[path = "retention.rs"]
mod retention;
#[path = "security_keys.rs"]
mod security_keys;
#[path = "storage.rs"]
mod storage;
#[path = "verdicts.rs"]
mod verdicts;
use security_keys::SecurityKeyAction;
/// Settings → Developer → Sync Diagnostics: accounts' servers, capabilities, TLS, recent
/// syncs, security checks and the redacted diagnostic bundle.
#[path = "account_diagnostics.rs"]
mod account_diagnostics;
#[path = "attachment_preview.rs"]
mod attachment_preview;
#[cfg(test)]
#[path = "attachment_preview_tests.rs"]
mod attachment_preview_tests;
#[path = "attachments.rs"]
mod attachments;
#[cfg(test)]
#[path = "attachments_tests.rs"]
mod attachments_tests;
#[cfg(test)]
#[path = "authoring_tests.rs"]
mod authoring_tests;
/// What the command line asks of the window: checking for mail, locking,
/// new messages (`manage::automation`).
#[path = "automation.rs"]
mod automation;
#[cfg(test)]
#[path = "automation_tests.rs"]
mod automation_tests;
#[cfg(test)]
#[path = "books_tests.rs"]
mod books_tests;
#[path = "calendar.rs"]
mod calendar;
#[cfg(test)]
#[path = "calendar_views_tests.rs"]
mod calendar_views_tests;
/// Settings → Network → Certificates.
#[path = "certificates.rs"]
mod certificates;
#[cfg(test)]
#[path = "compose_rules_tests.rs"]
mod compose_rules_tests;
#[cfg(test)]
#[path = "compose_tests.rs"]
mod compose_tests;
#[path = "composer.rs"]
mod composer;
#[path = "contact_panel.rs"]
mod contact_panel;
#[path = "dav_calendars.rs"]
mod dav_calendars;
/// Settings → Connected Apps: the CalDAV/CardDAV server for apps on this device.
#[path = "dav_server.rs"]
mod dav_server;
/// Settings → Developer: its Config section, the values builds take from
/// `.env`.
#[path = "developer.rs"]
mod developer;
/// Settings → Developer: diagnostics, data locations, the phone preview.
#[path = "diagnostics.rs"]
mod diagnostics;
#[path = "event_server.rs"]
mod event_server;
#[cfg(test)]
#[path = "event_server_tests.rs"]
mod event_server_tests;
#[path = "extensions.rs"]
mod extensions;
/// The reader's card for a task, note or free/busy sent by mail.
#[path = "imip_cards.rs"]
mod imip_cards;
#[path = "item_editors.rs"]
mod item_editors;
#[cfg(test)]
#[path = "item_editors_tests.rs"]
mod item_editors_tests;
#[path = "jmap_extras.rs"]
mod jmap_extras;
#[cfg(test)]
#[path = "jmap_extras_tests.rs"]
mod jmap_extras_tests;
#[path = "local_folders.rs"]
mod local_folders;
/// Settings → Backup & Sync: a calendar, task list, notebook or address book
/// copied or moved to another account.
#[path = "mail_move.rs"]
mod mail_move;
#[path = "mailbox_sharing.rs"]
mod mailbox_sharing;
#[path = "motion.rs"]
pub(crate) mod motion;
#[path = "multi_input.rs"]
mod multi_input;
#[path = "network.rs"]
mod network;
#[path = "pim_move.rs"]
mod pim_move;
/// A Proton account's Proton Drive files.
#[path = "proton_drive.rs"]
mod proton_drive;
/// A Proton account's Proton Pass items.
#[path = "proton_pass.rs"]
mod proton_pass;
/// A Proton account's security: Sentinel, sessions, the sign-in log, keys,
/// Key Transparency.
#[path = "proton_security.rs"]
mod proton_security;
#[path = "proton_settings.rs"]
mod proton_settings;
/// Contacts' Companies and Keep in Touch.
#[path = "relationships.rs"]
mod relationships;
#[cfg(test)]
#[path = "relationships_tests.rs"]
mod relationships_tests;
#[path = "remote_folders.rs"]
mod remote_folders;
#[path = "rich_editor.rs"]
mod rich_editor;
#[path = "server_extras.rs"]
mod server_extras;
#[path = "sharing.rs"]
mod sharing;
#[path = "sign_in_ways.rs"]
mod sign_in_ways;
#[path = "team.rs"]
mod team;
#[cfg(test)]
#[path = "team_tests.rs"]
mod team_tests;
/// Settings → Calendar for Tuta: subscriptions, default reminders.
#[path = "tuta_calendars.rs"]
mod tuta_calendars;
/// Settings → the account → Tuta security: sessions, second factors,
/// the recovery code, key rotation.
#[path = "tuta_security.rs"]
mod tuta_security;
/// Settings → the account → Tuta: addresses, signatures, domains.
#[path = "tuta_settings.rs"]
mod tuta_settings;
#[path = "tuta_templates.rs"]
mod tuta_templates;
use composer::{Composer, ComposerDrag, Placement};
#[path = "ask_inbox.rs"]
mod ask_inbox;
#[path = "datetime.rs"]
mod datetime;
#[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
#[path = "devdriver.rs"]
mod devdriver;
#[path = "filters.rs"]
mod filters;
#[path = "follow_up.rs"]
mod follow_up;
#[path = "later.rs"]
mod later;
#[path = "patch_series.rs"]
mod patch_series;
#[path = "redirect.rs"]
mod redirect;
#[path = "save_to.rs"]
mod save_to;
#[path = "scroll_box.rs"]
mod scroll_box;
use datetime::{DateTimePicker, PickerEvent};
use save_to::DetachDest;
use scroll_box::ScrollBoxes;
#[path = "local_ai.rs"]
mod ai;
#[cfg(test)]
#[path = "categories_tests.rs"]
mod categories_tests;
#[cfg(test)]
#[path = "error_tests.rs"]
mod error_tests;
#[path = "forwarding.rs"]
mod forwarding;
#[cfg(test)]
#[path = "junk_tests.rs"]
mod junk_tests;
#[path = "lazy_input.rs"]
mod lazy_input;
#[cfg(test)]
#[path = "local_ai_tests.rs"]
mod local_ai_tests;
#[path = "message_window.rs"]
mod message_window;
/// The phone and tablet presentation of this same app state: touch-first
/// screens, sheets and bars (src/display-mobile).
#[path = "../display-mobile/mod.rs"]
mod mobile;

// MailApp's methods, by area (one `impl MailApp` per file).
mod account_settings;
mod controls;
mod dispatch;
mod folder_menus;
mod inbox_watch;
mod lifecycle;
mod list_loading;
mod list_view;
mod mail_actions;
mod mail_menus;
mod mailbox_sync;
mod message_tools;
mod modals;
mod notices;
mod preferences;
mod render;
mod selection;
mod setup_flow;
mod setup_screens;
mod sidebar;
mod startup;
use lazy_input::{LazyInput, TextField};
#[path = "palette.rs"]
mod palette;
#[cfg(test)]
#[path = "palette_tests.rs"]
mod palette_tests;
#[path = "panes.rs"]
mod panes;
#[path = "paste.rs"]
mod paste;
#[path = "print_preview.rs"]
mod print_preview;
#[cfg(test)]
#[path = "print_preview_tests.rs"]
mod print_preview_tests;
#[path = "prompt.rs"]
mod prompt;
#[cfg(test)]
#[path = "retention_tests.rs"]
mod retention_tests;
#[cfg(test)]
#[path = "storage_tests.rs"]
mod storage_tests;
#[cfg(test)]
#[path = "when_tests.rs"]
mod when_tests;
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
#[path = "widget_window.rs"]
mod widget_window;
use panes::{LIST_MIN, Pane, Resize};
#[path = "reader.rs"]
mod reader;
#[path = "report_cards.rs"]
mod report_cards;
use reader::BannerStyle;
use settings::Rows;
#[path = "appearance.rs"]
mod appearance;
#[path = "calendar_print.rs"]
mod calendar_print;
#[path = "calendar_views.rs"]
mod calendar_views;
#[path = "cloud_settings.rs"]
mod cloud_settings;
#[cfg(test)]
#[path = "dav_calendars_tests.rs"]
mod dav_calendars_tests;
#[path = "find_time.rs"]
mod find_time;
#[cfg(test)]
#[path = "follow_up_tests.rs"]
mod follow_up_tests;
#[path = "inbox_control.rs"]
mod inbox_control;
#[cfg(test)]
#[path = "inbox_control_tests.rs"]
mod inbox_control_tests;
/// The message list's order: by date, sender, subject, size and more.
#[path = "list_sort.rs"]
mod list_sort;
/// The message list as a table: columns resized, reordered, shown, hidden
/// and sorted by.
#[path = "list_table.rs"]
mod list_table;
#[cfg(test)]
#[path = "list_table_tests.rs"]
mod list_table_tests;
#[path = "meetings.rs"]
mod meetings;
#[cfg(test)]
#[path = "pins_tests.rs"]
mod pins_tests;
#[cfg(test)]
#[path = "proton_apps_tests.rs"]
mod proton_apps_tests;
#[cfg(test)]
#[path = "proton_pim_tests.rs"]
mod proton_pim_tests;
/// A Proton calendar's public links (Settings → Calendar).
#[path = "public_links.rs"]
mod public_links;
/// The Quick Filter bar above the message list: Unread, Starred, Contacts,
/// Attachments and Tags toggles and a text filter with its scopes.
#[path = "quick_filter.rs"]
mod quick_filter;
#[path = "time_blocks.rs"]
mod time_blocks;
#[cfg(test)]
#[path = "time_blocks_tests.rs"]
mod time_blocks_tests;
use quick_filter::Filter;
/// The daily digest's page, and building digests due (`summarize::digest`).
#[path = "digest.rs"]
mod digest;
#[cfg(test)]
#[path = "digest_tests.rs"]
mod digest_tests;
#[path = "everywhere.rs"]
mod everywhere;
#[cfg(test)]
#[path = "everywhere_tests.rs"]
mod everywhere_tests;
#[path = "migration.rs"]
mod migration;
#[cfg(test)]
#[path = "migration_tests.rs"]
mod migration_tests;
#[path = "newsletters.rs"]
mod newsletters;
#[cfg(test)]
#[path = "newsletters_tests.rs"]
mod newsletters_tests;
#[path = "notes.rs"]
mod notes;
/// Events' and tasks' notes: multi-line fields (`notes_field.rs`).
#[path = "notes_field.rs"]
mod notes_field;
#[cfg(test)]
#[path = "notes_tests.rs"]
mod notes_tests;
#[path = "organize.rs"]
mod organize;
#[path = "overview.rs"]
mod overview;
/// Patches in plain-text mail, drawn as colored diffs.
#[path = "patch_view.rs"]
mod patch_view;
#[cfg(test)]
#[path = "patch_view_tests.rs"]
mod patch_view_tests;
#[cfg(test)]
#[path = "quick_filter_tests.rs"]
mod quick_filter_tests;
/// Reading the open message, or the digest shown, aloud (`manage::speech`).
#[path = "read_aloud.rs"]
mod read_aloud;
#[cfg(test)]
#[path = "read_aloud_tests.rs"]
mod read_aloud_tests;
#[cfg(test)]
#[path = "reading_tests.rs"]
mod reading_tests;
#[path = "receipts.rs"]
mod receipts;
#[path = "sender_pictures.rs"]
mod sender_pictures;
use sender_pictures::sender_picture;
/// Settings → Composing → Recipient rules.
#[path = "recipient_rules.rs"]
mod recipient_rules;
#[cfg(test)]
#[path = "responsive_tests.rs"]
mod responsive_tests;
#[cfg(test)]
#[path = "scenes_tests.rs"]
mod scenes_tests;
#[cfg(test)]
#[path = "search_tests.rs"]
mod search_tests;
/// Searching mail by meaning (Local AI's search model), and Settings →
/// Local AI → Search by meaning.
#[path = "semantic.rs"]
mod semantic;
#[cfg(test)]
#[path = "semantic_tests.rs"]
mod semantic_tests;
#[path = "settings.rs"]
mod settings;
/// Searching Settings: the field above the pages and what it finds.
#[path = "settings_search.rs"]
mod settings_search;
#[cfg(test)]
#[path = "settings_search_tests.rs"]
mod settings_search_tests;
/// The desktop app's life beyond its windows: background and tray.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
#[path = "shell.rs"]
mod shell;
#[path = "shortcuts.rs"]
mod shortcuts;
#[cfg(all(feature = "stalls", target_os = "linux"))]
#[path = "stalls.rs"]
mod stalls;
#[path = "subscriptions.rs"]
mod subscriptions;
/// Summarizing mail in the reader, and Settings → Local AI → Summaries.
#[path = "summarize.rs"]
mod summarize;
#[cfg(test)]
#[path = "summarize_tests.rs"]
mod summarize_tests;
#[path = "summary.rs"]
mod summary;
#[cfg(test)]
#[path = "summary_tests.rs"]
mod summary_tests;
#[path = "tabs.rs"]
mod tabs;
#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tabs_tests;
#[path = "tasks.rs"]
mod tasks;
#[cfg(test)]
#[path = "tasks_tests.rs"]
mod tasks_tests;
#[path = "templates.rs"]
mod templates;
/// Themes: the person's own colors, radii and fonts.
#[path = "theme.rs"]
mod theme;
#[path = "theme_editor.rs"]
mod theme_editor;
#[cfg(test)]
#[path = "theme_tests.rs"]
mod theme_tests;
#[path = "thread.rs"]
mod thread;
/// Toolbar layouts: drawing the reader's toolbars as laid out, and
/// Settings → Appearance → Toolbars.
#[path = "toolbar.rs"]
mod toolbar;
#[cfg(test)]
#[path = "toolbar_tests.rs"]
mod toolbar_tests;
#[path = "tools.rs"]
mod tools;
/// Translating mail in the reader, and Settings → Translation.
#[path = "translate.rs"]
mod translate;
#[cfg(test)]
#[path = "translate_tests.rs"]
mod translate_tests;
#[path = "tree.rs"]
mod tree;
/// The Summary's Trips widget and page, and adding trips to the calendar.
#[path = "trips.rs"]
mod trips;
#[path = "views.rs"]
mod views;
#[path = "virtual_folders.rs"]
mod virtual_folders;
#[cfg(test)]
#[path = "virtual_folders_tests.rs"]
mod virtual_folders_tests;
/// Playing voice notes in the reader (`manage::voice_note`).
#[path = "voice_notes.rs"]
mod voice_notes;
#[cfg(test)]
#[path = "voice_notes_tests.rs"]
mod voice_notes_tests;
#[path = "window.rs"]
mod window;
#[path = "workspaces.rs"]
mod workspaces;
#[cfg(test)]
#[path = "workspaces_tests.rs"]
mod workspaces_tests;
use super::html::{HtmlContextMenu, HtmlLink, HtmlReveal, HtmlView};
use crate::manage::composing::{
    ComposeOpen, ComposeOptions, ReplyPlacement, ReplyStyle, SignaturePlacement,
};
use crate::manage::reading::{EmailTheme, ReadingOptions, message_key};
use crate::manage::status::{AccountIssue, DownloadStatus as Download, IssueSource, SignInStep};
use crate::manage::subscriptions::Subscription as MailSubscription;
use crate::{
    manage::{
        backend::{Backend, Change, Moved},
        forwarding::{self as fwd, ALL_MAIL, AliasDisplay, ForwardingAccount, ForwardingService},
        model::*,
        store::Store,
    },
    sync::discover,
};
use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Input, InputEvent, InputModeKind, InputState, Textarea, TextareaState},
    scroll::{Scrollbar, ScrollbarMode},
    tooltip::Tooltip,
};
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

actions!(
    mail,
    [
        Compose,
        Refresh,
        Search,
        Close,
        Next,
        Previous,
        Archive,
        DeleteMail,
        Reply,
        ToggleStar,
        ToggleTheme,
        ToggleSidebar,
        SelectAllMail,
        SendMail,
        Quit,
        CloseWindow,
        ShowHelp,
        ShowAccounts,
        ShowAbout,
        AddAccount,
        ReplyAll,
        /// Replies to the open message's mailing list (List-Post).
        ReplyList,
        ForwardMail,
        /// Redirects the open message (asks where to).
        RedirectMail,
        EditAsNew,
        ToggleRead,
        MoveToSpam,
        MarkAllRead,
        GoInbox,
        GoStarred,
        GoSent,
        GoDrafts,
        GoArchive,
        GoSpam,
        GoTrash,
        GoAllMail,
        ShowAllMail,
        ShowUnread,
        ShowStarred,
        ShowAttachments,
        /// Shows or hides the Quick Filter bar above the list (`quick_filter.rs`).
        ToggleQuickFilter,
        Minimize,
        Zoom,
        /// Opens Picacho's compact desktop widget window (macOS, Linux, Windows).
        ShowWidget,
        /// Locks Picacho now, when the app lock is on (Settings → Privacy).
        LockApp,
        /// Emails larger, smaller, or at their own size (WCAG 1.4.4).
        ZoomIn,
        ZoomOut,
        ActualSize,
        Hide,
        HideOthers,
        ShowAll,
        OpenInWindow,
        /// Find in Message (⌘F / Ctrl+F); the mailbox search where no
        /// message is open.
        FindInMessage,
        PrintMessage,
        SaveAsPdf,
        /// Prints, or saves as one PDF, the open message's whole
        /// conversation, oldest first.
        PrintConversation,
        SaveConversationAsPdf,
        ToggleThreads,
        /// Tabs (`tabs.rs`): a new one, the open one closed, the next and
        /// the previous one.
        NewTab,
        CloseTab,
        NextTab,
        PreviousTab,
        /// Workspaces (`workspaces.rs`): the next and the previous one.
        NextWorkspace,
        PreviousWorkspace,
        /// Opens or closes the reader's contact panel (`contact_panel.rs`).
        ToggleContactPanel,
        /// Opens the attachment browser, or goes back to mail from it
        /// (`attachments.rs`).
        ShowAttachmentBrowser,
        /// Opens or closes the command palette (`palette.rs`).
        ShowCommandPalette,
        /// Reads the open message (or the digest shown) aloud, or pauses
        /// and goes on while reading (`read_aloud.rs`).
        ReadAloud,
        /// Stops reading aloud and closes the player.
        StopReadingAloud,
        /// Reads aloud a step faster, or slower.
        ReadAloudFaster,
        ReadAloudSlower
    ]
);

// Types, state and helpers shared by the whole of `ui`, re-exported so
// their paths (`ui::MailApp`, `ui::run`…) and visibility stay as they were.
mod action;
// Named, as `gpui::*` has an `Action` trait too.
use action::Action;
mod helpers;
pub(crate) use helpers::*;
mod launch;
pub use launch::*;
mod state;
pub use state::*;
mod types;
pub(super) use types::*;

#[cfg(test)]
mod tests;
