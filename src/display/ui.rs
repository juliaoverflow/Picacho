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
#[cfg(not(any(target_os = "android", target_os = "ios")))]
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
#[cfg(not(any(target_os = "android", target_os = "ios")))]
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

const TITLEBAR_HEIGHT: f32 = 38.;
/// The preference holding emails' text zoom.
const TEXT_ZOOM: &str = "text_zoom";
/// A conversation as a tree of replies, by message and list revision.
type ThreadTree = (String, u64, Rc<Vec<thread::TreeRow>>);
/// The preference that shows conversations as a tree of replies.
const THREAD_TREE_PREFERENCE: &str = "thread_tree";
/// The text zoom steps, as browsers have them.
const ZOOM_STEPS: [f32; 11] = [0.5, 0.67, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2., 3.];
/// The text zoom one step from `now` (`direction` 1 or -1, within
/// `ZOOM_STEPS`), or the email's own size (0). A zoom between steps (set by
/// hand) moves from 100%.
fn next_text_zoom(now: f32, direction: i32) -> f32 {
    if direction == 0 {
        return 1.;
    }
    let at = ZOOM_STEPS
        .iter()
        .position(|z| (z - now).abs() < 0.01)
        .unwrap_or(4) as i32;
    ZOOM_STEPS[(at + direction).clamp(0, ZOOM_STEPS.len() as i32 - 1) as usize]
}
/// Space around full-size Settings, the same on every side.
const MAXIMIZED_MARGIN: f32 = 40.;
const SIDEBAR_WIDTH: f32 = 228.;
const SIDEBAR_RAIL: f32 = 60.;
const SIDEBAR_MIN: f32 = 190.;
const SIDEBAR_MAX: f32 = 420.;
/// Sidebar and reader panes animate collapsing and expanding for this long.
const PANE_ANIMATION: Duration = Duration::from_millis(240);
const STAR: u32 = 0xe0a526;
const ROW_HEIGHT: f32 = 86.;
/// The newest messages a sync keeps current; the catalog lists the rest.
const SYNC_WINDOW: usize = 300;
/// How long a tapped notification's message, not yet listed, is waited
/// for (see `open_notified`).
const NOTIFIED_WAIT: Duration = Duration::from_secs(120);
/// Setup form inputs.
const EMAIL: usize = 0;
const PASSWORD: usize = 1;
const IMAP_HOST: usize = 2;
const IMAP_PORT: usize = 3;
const SMTP_HOST: usize = 4;
const SMTP_PORT: usize = 5;
/// The servers' user name, when it isn't the email address.
const LOGIN: usize = 6;
/// Proton: the authenticator app's code, when two-factor is on.
const TOTP: usize = 7;
/// Proton: the mailbox password, in two-password mode.
const MAILBOX_PASSWORD: usize = 8;
/// Proton: a security key's PIN, once the key asks for it.
const KEY_PIN: usize = 9;
/// Single sign-on: the organization's sign-in service (its issuer URL).
const SSO_ISSUER: usize = 10;
/// Single sign-on: the client id an administrator registered for Picacho,
/// where the sign-in service doesn't let apps register themselves.
const SSO_CLIENT: usize = 11;

/// Corner radii: every corner the app rounds by a fixed amount is one of
/// these (shapes sized by what they hold, as pills and pictures, round by
/// their own size). There were fourteen sizes between 2 and 18 points.
/// A theme may change them (`theme::Radius`, whose `builtin` sizes are
/// Picacho's own: 4, 7, 10, 14 and 18).
/// Marks, chips and small swatches.
fn radius_xs() -> f32 {
    theme::radius(theme::Radius::Xs)
}
/// What sits inside a control (a segment in its track), menu rows and
/// small buttons.
fn radius_sm() -> f32 {
    theme::radius(theme::Radius::Sm)
}
/// Buttons, fields and segmented tracks: 3 points round a `radius_sm`
/// segment inside them.
fn radius_md() -> f32 {
    theme::radius(theme::Radius::Md)
}
/// Cards, groups, toasts and a phone's buttons.
fn radius_lg() -> f32 {
    theme::radius(theme::Radius::Lg)
}
/// Dialogs and sheets.
fn radius_xl() -> f32 {
    theme::radius(theme::Radius::Xl)
}
/// What dims the app behind a dialog, a sheet or a prompt: the same on
/// every platform.
const SCRIM: u32 = 0x101c2c66;
/// How a `button` is filled.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Plain,
    Primary,
    /// Confirms something that can't be undone.
    Danger,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Colors {
    bg: u32,
    surface: u32,
    raised: u32,
    text: u32,
    muted: u32,
    border: u32,
    accent: u32,
    accent_hover: u32,
    /// Text and icons drawn on the accent color.
    on_accent: u32,
    soft: u32,
    danger: u32,
    /// Problems that don't stop the account (yellow).
    warning: u32,
    /// Done and kept, as archiving is (green): a swipe's background.
    success: u32,
    /// Text and icons drawn on `danger` or `success`.
    on_status: u32,
    /// Drawn for touch (the phone presentation): text at phone sizes and
    /// controls a fingertip can hit. Views shared with the desktop size
    /// themselves with `ts` and `field`.
    touch: bool,
    /// The dark appearance's palette (a theme's colors laid over it).
    dark: bool,
    /// The colors things are told apart by (`hues.rs`).
    hues: hues::Palette,
}
impl Colors {
    /// A text size given at the desktop's scale, as drawn here. A phone's
    /// own screens use 13 to 17 points (and 22 for titles); views shared
    /// with the desktop were drawn at 10 to 13 there, too small to read at
    /// arm's length and smaller than the screens around them.
    fn ts(self, size: f32) -> Pixels {
        px(if self.touch { phone_text(size) } else { size })
    }
}
/// The phone scale's size for a desktop text size: small print up to the
/// phone's 13, body text at its 15 to 16; headings already large stay.
fn phone_text(size: f32) -> f32 {
    match size {
        s if s <= 11.5 => 13.,
        s if s <= 12.5 => 14.,
        s if s <= 13.5 => 15.,
        s if s <= 14.5 => 16.,
        s if s < 18. => s + 1.,
        s => s,
    }
}
impl Colors {
    /// The palette views draw with: Picacho's own, with the active theme's
    /// colors laid over it (`theme::overlay`).
    fn new(dark: bool, accent: Accent) -> Self {
        theme::overlay(Self::builtin(dark, accent), dark)
    }
    /// Picacho's own palette, whatever the theme.
    fn builtin(dark: bool, accent: Accent) -> Self {
        let (accent, soft, accent_hover, on_accent) = accent.colors(dark);
        if dark {
            Self {
                bg: 0x1c1f26,
                surface: 0x242831,
                raised: 0x2a2f39,
                text: 0xedf0f5,
                muted: 0xa9b3c4,
                border: 0x3c4452,
                accent,
                accent_hover,
                on_accent,
                soft,
                danger: 0xff9aa7,
                warning: 0xf2c14e,
                success: 0x7fcfa3,
                on_status: 0x1c1f26,
                touch: false,
                dark: true,
                hues: hues::Palette::builtin(true),
            }
        } else {
            Self {
                bg: 0xeef0f3,
                surface: 0xf4f5f7,
                raised: 0xf8f9fb,
                text: 0x242b36,
                muted: 0x586474,
                border: 0xd8dde5,
                accent,
                accent_hover,
                on_accent,
                soft,
                danger: 0xa8313e,
                warning: 0xb7791f,
                success: 0x2a7a52,
                on_status: 0xffffff,
                touch: false,
                dark: false,
                hues: hues::Palette::builtin(false),
            }
        }
    }
}
/// The theme color chosen in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Accent {
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
    Orange,
    Graphite,
}
impl Accent {
    const ALL: [Self; 7] = [
        Self::Green,
        Self::Teal,
        Self::Blue,
        Self::Purple,
        Self::Pink,
        Self::Orange,
        Self::Graphite,
    ];
    fn key(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Teal => "teal",
            Self::Blue => "blue",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::Orange => "orange",
            Self::Graphite => "graphite",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Green => t!("ui-green"),
            Self::Teal => t!("ui-teal"),
            Self::Blue => t!("ui-blue"),
            Self::Purple => t!("ui-purple"),
            Self::Pink => t!("ui-pink"),
            Self::Orange => t!("ui-orange"),
            Self::Graphite => t!("ui-graphite"),
        }
    }
    fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|a| a.key() == key)
            .unwrap_or(Self::Green)
    }
    /// (accent, soft, hover, on accent). Light accents keep white text above
    /// 4.5:1 contrast; dark accents are light enough for dark text.
    fn colors(self, dark: bool) -> (u32, u32, u32, u32) {
        match (self, dark) {
            (Self::Green, false) => (0x1d6b47, 0xdcece3, 0x23794f, 0xffffff),
            (Self::Green, true) => (0x6fcf9d, 0x2c4138, 0x86dbb0, 0x0f2619),
            (Self::Teal, false) => (0x0b6b70, 0xd6ecec, 0x0f7a80, 0xffffff),
            (Self::Teal, true) => (0x7fd0d0, 0x2b4647, 0x93dcdc, 0x0f2a2b),
            (Self::Blue, false) => (0x2459a8, 0xdde7f6, 0x2c66bd, 0xffffff),
            (Self::Blue, true) => (0x93b8f0, 0x2e3a52, 0xa7c6f4, 0x132440),
            (Self::Purple, false) => (0x6741a8, 0xe8e0f5, 0x7550b8, 0xffffff),
            (Self::Purple, true) => (0xbea5ef, 0x3e3557, 0xcbb6f3, 0x261a40),
            (Self::Pink, false) => (0xa8336b, 0xf5dfe9, 0xb83f79, 0xffffff),
            (Self::Pink, true) => (0xf0a3c6, 0x53334a, 0xf4b5d2, 0x3d1428),
            (Self::Orange, false) => (0xa64a12, 0xf6e3d6, 0xb85716, 0xffffff),
            (Self::Orange, true) => (0xf2b07f, 0x553c2c, 0xf5bf95, 0x3d2210),
            (Self::Graphite, false) => (0x444c59, 0xe3e6eb, 0x525b69, 0xffffff),
            (Self::Graphite, true) => (0xc2c9d4, 0x3a404b, 0xd1d7e0, 0x1d2229),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Appearance {
    System,
    Light,
    Dark,
}
impl Appearance {
    fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}
fn system_dark(w: &Window) -> bool {
    // The activity's own configuration, which gpui-mobile's window appearance
    // lags behind (see `android::system_dark`).
    #[cfg(target_os = "android")]
    if let Some(dark) = crate::android::system_dark() {
        return dark;
    }
    matches!(
        w.appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}
/// A search for `value` in `field`, quoted when it has spaces.
fn search_term(field: &str, value: &str) -> String {
    let value = value.replace('"', "");
    if value.chars().any(char::is_whitespace) {
        format!("{field}:\"{value}\"")
    } else {
        format!("{field}:{value}")
    }
}
/// "Name <address>" as a header writes it, the name quoted when it holds
/// characters that would split it; the bare address when there is no name.
fn name_and_address(name: Option<&str>, email: &str) -> String {
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        None => email.to_owned(),
        Some(name) => {
            let plain = name
                .chars()
                .all(|ch| ch.is_alphanumeric() || " !#$%&'*+-/=?^_`{|}~".contains(ch));
            if plain {
                format!("{name} <{email}>")
            } else {
                let quoted = name.replace('\\', "\\\\").replace('"', "\\\"");
                format!("\"{quoted}\" <{email}>")
            }
        }
    }
}
/// The menu of an address in the open message's headers: copying it, and,
/// for a sender (`from`: the address to look its mail up by), writing to it
/// and finding its mail.
fn address_entries(name: Option<&str>, email: &str, from: Option<&str>) -> Vec<Entry> {
    let name = name.map(str::trim).filter(|n| !n.is_empty());
    let mut entries = Vec::new();
    if let Some(name) = name {
        entries.push(entry(
            t!("ui-copy-name"),
            "copy",
            Action::CopyText(name.to_owned()),
        ));
    }
    entries.push(entry(
        t!("ui-copy-address"),
        "copy",
        Action::CopyText(email.to_owned()),
    ));
    if name.is_some() {
        entries.push(entry(
            t!("ui-copy-name-and-address"),
            "copy",
            Action::CopyText(name_and_address(name, email)),
        ));
    }
    if let Some(from) = from {
        entries.push(Entry::Separator);
        entries.push(entry(
            t!("ui-send-email"),
            "compose",
            Action::ComposeTo(name_and_address(name, email)),
        ));
        entries.push(entry(
            t!("ui-show-mail-from-this-address"),
            "search",
            Action::SearchFor(search_term("from", from)),
        ));
    }
    entries
}
/// A label for screen readers: a tooltip's text without its keyboard
/// shortcut ("Reply · ⌘R" is read "Reply"; the shortcut is given apart).
pub(super) fn spoken(text: &str) -> String {
    let text = text.trim_start_matches('@');
    text.split(" · ").next().unwrap_or(text).trim().to_owned()
}
/// The keyboard shortcut in a tooltip's text, as a screen reader says it.
pub(super) fn spoken_keys(text: &str) -> Option<String> {
    text.split_once(" · ").map(|(_, k)| keys(k.trim()))
}
/// Shortcut text for this platform: macOS symbols, or Ctrl/Alt/Shift words.
fn keys(text: &str) -> String {
    if cfg!(target_os = "macos") {
        return text.into();
    }
    text.replace("⌃ ⌘", "Ctrl Alt")
        .replace("⌃⌘", "Ctrl+Alt+")
        .replace("⌘ ", "Ctrl ")
        .replace('⌘', "Ctrl+")
        .replace("⌥ ", "Alt ")
        .replace('⌥', "Alt+")
        .replace("⇧ ", "Shift ")
        .replace('⇧', "Shift+")
        .replace('⌫', "Backspace")
}
#[derive(Clone, PartialEq)]
enum Modal {
    Connect,
    Settings,
    About,
    RemoveAccount(String),
    /// Confirms deleting a folder on an account's server: (account, folder).
    DeleteFolder(String, String),
    /// Confirms deleting mail for good.
    Erase(Erase),
    /// Names a new label for messages.
    NewLabel(MoveTarget),
    Reconnect(String),
    /// The raw source of the open message.
    Original,
    /// Preset pictures for an account.
    AvatarPresets(String),
    /// A message wasn't sent because the alias in From no longer exists:
    /// (why, the address From was reset to).
    AliasGone(String, String),
    /// When to bring these messages back.
    Snooze(Vec<String>),
    /// When to be reminded if this sent message (its id) gets no reply.
    FollowUp(String),
    /// A link from an email that looks like a trick (desktop): its
    /// address, before it opens.
    LinkWarning(String),
    /// Signs a Proton forwarding service (its id) in to Proton Pass again,
    /// as signing in to a Proton Mail account again does.
    PassSignIn(String),
    /// Asks before something that can't be undone (deleting a calendar,
    /// an address book, a contact, an event or a task), as deleting a
    /// folder or mail does.
    Confirm(Confirm),
    /// The print preview (`print_preview`): messages laid out on pages
    /// as they print, with the layout's choices, to print or save.
    PrintPreview,
    /// An attachment shown inside Picacho, read only
    /// (`attachment_preview`): a PDF's pages, text, code, a table, a
    /// document's text.
    AttachmentPreview,
    /// Where to redirect a message (`redirect`), sent on as it is.
    Redirect,
    /// Naming a local folder, or archiving a mailbox into Local Folders.
    Local(local_folders::LocalModal),
    /// Who a server folder is shared with (`mailbox_sharing`).
    MailboxSharing,
    /// Messages sent offline, waiting for a connection (`outbox`).
    Outbox,
    /// A question about mail on this device, and its answer
    /// (`ask_inbox`).
    AskInbox,
    /// Sending a patch series with its cover letter (`patch_series`).
    PatchSeries,
}
/// A question before an action that can't be undone: its title, what
/// happens, the confirming button's label and the action it runs.
#[derive(Clone)]
struct Confirm {
    title: String,
    body: String,
    label: String,
    action: Rc<Action>,
}
impl PartialEq for Confirm {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title
            && self.body == other.body
            && Rc::ptr_eq(&self.action, &other.action)
    }
}
/// What is deleted for good, once confirmed.
#[derive(Clone, Debug, PartialEq)]
enum Erase {
    /// These messages.
    Mail(Vec<String>),
    /// Everything in an account's Trash or Spam.
    Mailbox(String, Folder),
}
/// A server folder being named in the sidebar, as top folders are.
#[derive(Clone, Debug, PartialEq)]
enum FolderEdit {
    /// Makes a folder inside this one, or at the top level.
    New(Option<String>),
    /// Renames this folder.
    Rename(String),
}
/// What the Original Message window shows of the open message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SourceView {
    Headers,
    Html,
    Original,
}
impl SourceView {
    pub(super) const ALL: [Self; 3] = [Self::Headers, Self::Html, Self::Original];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Headers => t!("ui-headers"),
            Self::Html => "HTML",
            Self::Original => t!("ui-raw"),
        }
    }
}
// A menu's few entries: the separator's few bytes against an action's
// are no reason to box every action.
#[allow(clippy::large_enum_variant)]
#[derive(Clone)]
enum Entry {
    Item {
        label: SharedString,
        icon: &'static str,
        action: Action,
        checked: bool,
        danger: bool,
        /// A dot of this color before the label (a label's color, or one
        /// of the colors offered for it).
        swatch: Option<u32>,
    },
    Separator,
}
fn entry(label: impl Into<SharedString>, icon: &'static str, action: Action) -> Entry {
    Entry::Item {
        label: label.into(),
        icon,
        action,
        checked: false,
        danger: false,
        swatch: None,
    }
}
fn checked(label: impl Into<SharedString>, on: bool, action: Action) -> Entry {
    Entry::Item {
        label: label.into(),
        icon: "",
        action,
        checked: on,
        danger: false,
        swatch: None,
    }
}
fn danger(label: impl Into<SharedString>, icon: &'static str, action: Action) -> Entry {
    Entry::Item {
        label: label.into(),
        icon,
        action,
        checked: false,
        danger: true,
        swatch: None,
    }
}
/// `e` with a dot of `color` before its label.
fn swatched(mut e: Entry, color: Option<u32>) -> Entry {
    if let Entry::Item { swatch, .. } = &mut e {
        *swatch = color;
    }
    e
}
/// A menu's dot of a color, `size` across, ringed so a color close to the
/// menu's own still shows.
fn swatch_dot(color: u32, size: f32, c: Colors) -> Div {
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(color))
        .border_1()
        .border_color(rgb(theme::mix(color, c.text, 0.25)))
}
struct PopupMenu {
    position: Point<Pixels>,
    entries: Vec<Entry>,
    key: u64,
    /// When the menu opened. A trackpad's two-finger click also sends small
    /// scroll events; those must not close the menu it just opened.
    opened: std::time::Instant,
    /// The window it opened in, when not the main window (popped-out
    /// Settings draws its own menus).
    window: Option<WindowId>,
    /// The dropdown it was opened from (its id), which shows itself open.
    owner: Option<SharedString>,
}
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Welcome,
    Provider,
    Email,
    Credentials,
    Done,
}
/// Where Settings is shown: a dialog, filling the main window, or in a
/// window of its own (like a composer).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum SettingsPlace {
    #[default]
    Dialog,
    Maximized,
    Window,
}
/// A Settings section.
#[derive(Clone, Debug, PartialEq)]
enum Page {
    General,
    /// Light or dark, the theme, the accent color, motion and contrast.
    Appearance,
    Reading,
    Composing,
    Forwarding,
    Contacts,
    Calendar,
    Encryption,
    /// The app lock and the encrypted database.
    Privacy,
    /// The proxy connections go through.
    Network,
    /// Translating mail: on or off, who translates, Picacho's own models.
    Translation,
    /// Developer Settings. Config: the values builds take from `.env`
    /// (sign-in registrations, servers, service keys), set here over the
    /// build's.
    Developer,
    LocalAi,
    /// Rules & Layout: blocked senders, rules applied here, saved
    /// searches, list density, the reader's place.
    Organizing,
    /// Inbox Control: VIPs, the Screener, notifications and quiet hours.
    InboxControl,
    /// Workspaces: sets of accounts and calendars shown together.
    Workspaces,
    /// One workspace's page, opened from Workspaces.
    Workspace(String),
    /// Backup & Sync: profiles, backups, moving from other apps, settings
    /// shared across computers, Maildir storage.
    Backup,
    /// Storage: what mail takes on its servers and here, and what to
    /// clean up first (`storage`).
    Storage,
    /// Connected Apps: the CalDAV/CardDAV server for apps on this device
    /// (`dav_server`).
    ConnectedApps,
    /// Keyboard Shortcuts: every shortcut, changed by pressing new keys.
    Shortcuts,
    Account(String),
    /// About Picacho: a page of Settings on a phone, a dialog elsewhere.
    About,
}
/// What a folder picker moves into the chosen folder.
#[derive(Clone, Debug, PartialEq)]
enum MoveTarget {
    /// These messages.
    Mail(Vec<String>),
    /// The selected messages.
    Selection,
    /// Every message from a subscription.
    Subscription(Box<MailSubscription>),
}
/// What of a Summary parcel is edited by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ParcelField {
    Name,
    Sender,
}
/// What a notice's Undo puts back.
#[derive(Clone)]
pub(super) enum Undo {
    /// Messages a move took out of their mailboxes, by account.
    Moves(Vec<(String, Vec<Moved>)>),
    /// A draft deleted, not yet discarded: kept.
    Draft(String),
    /// Messages just snoozed, by Message-ID: back to the inbox now.
    Snooze(String, Vec<String>),
    /// A task just added (from an email): deleted again (its UID).
    TaskAdded(String),
    /// Tasks just added from a conversation's action items: deleted again
    /// (their UIDs).
    TasksAdded(Vec<String>),
    /// A task just marked done: to do again (its UID).
    TaskDone(String),
    /// A task just moved on the Board (its UID): back to the column it
    /// was in.
    TaskMoved(String, tasks_model::BoardColumn),
    /// A task just given another priority on the Board (its UID): the
    /// priority it had.
    TaskPriority(String, u8),
    /// A note just added (from an email): deleted again (notebook, UID).
    NoteAdded(String, String),
    /// A redirect waiting out its delay (its token): not sent.
    Redirect(u64),
    /// A patch series waiting out its delay (its token): not sent.
    PatchSeries(u64),
    /// Focus time just blocked out (its events' UIDs): taken away again.
    FocusAdded(Vec<String>),
}
/// Which delivery report option (`DsnOptions`) a switch turns over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DsnChange {
    Success,
    Failure,
    Delay,
    ReturnFull,
}
#[derive(Clone)]
enum Action {
    /// Asks first (`Modal::Confirm`), then runs its action.
    Ask(Confirm),
    /// The open `Modal::Confirm` was confirmed: runs its action.
    Confirmed,
    /// Proton sign-in: a security key or passkey, this way.
    ProtonKey(KeyMethod),
    /// Tuta sign-in: wait for it to be approved on another device.
    TutaApprove,
    /// Proton sign-in: Direct (its API) or Bridge.
    ProtonMode(Service),
    /// Proton sign-in: back to the password.
    ProtonBack,
    Compose,
    /// A new message to these addresses.
    ComposeTo(String),
    Reply(bool),
    Forward,
    /// Asks where to redirect this message (sent on as it is).
    Redirect(String),
    /// Redirects as the Redirect dialog says.
    SendRedirect,
    /// Takes the Redirect dialog's suggested address at this index.
    RedirectSuggestion(usize),
    Refresh,
    OpenMailbox(String, Mailbox),
    Select(String),
    /// Opens a message in a window of its own.
    OpenWindow(String),
    Star(String),
    Read(String),
    Move(Folder),
    Apply(Vec<String>, Change),
    ApplySelection(Change),
    ReplyTo(String, u8),
    DeleteDraft(String),
    MarkAllRead(String, Mailbox),
    /// Saves every message of a mailbox to one mbox file: (account, mailbox).
    ExportMailbox(String, Mailbox),
    /// Adds mbox or .eml files to a mailbox on its server: (account, mailbox).
    ImportMail(String, Mailbox),
    /// Contacts settings: sign in to the CardDAV server in the form.
    ConnectContacts,
    /// Contacts settings: sign in to the CardDAV server in the form in the
    /// browser (OAuth), instead of with a password.
    ConnectContactsInBrowser,
    /// Reads the address book from its server again.
    SyncContacts,
    DisconnectContacts,
    ImportContacts,
    ExportContacts,
    /// Writes every contact to a CSV file, or an LDIF file, or a vCard 2.1
    /// file for devices that read nothing newer.
    ExportContactsCsv,
    ExportContactsLdif,
    ExportContactsVcard21,
    ClearImportedContacts,
    /// Looks through the address books for people kept twice.
    FindDuplicateContacts,
    /// Merges these contacts (UIDs) into one; every set found.
    MergeContacts(Vec<String>),
    MergeAllDuplicates,
    /// Puts the duplicates found away.
    CloseDuplicates,
    NewContact,
    /// Opens the contact with this UID for editing.
    EditContact(String),
    SaveContact,
    CancelContactEdit,
    RemoveContact(String),
    /// Encryption settings: import OpenPGP key files.
    ImportKeys,
    /// Makes a new OpenPGP key for the current account's address.
    CreateKey,
    /// Chooses how long new and renewed OpenPGP keys last.
    SetKeyExpiry(encryption::KeyExpiry),
    /// Chooses the OpenPGP version of new keys: v4 unless v6 is chosen.
    SetKeyVersion(crate::manage::openpgp::KeyVersion),
    /// Renews your OpenPGP key with this fingerprint for the chosen time.
    RenewKey(String),
    /// Takes in the key an Autocrypt Setup Message carries, with the code typed.
    ImportSetupMessage(String),
    /// Forgets the OpenPGP key with this fingerprint.
    RemoveKey(String),
    /// Marks a found OpenPGP key as compared with its owner.
    VerifyKey(String),
    /// Turns Autocrypt's prefer-encrypt=mutual on or off for this address of yours.
    ToggleAutocryptMutual(String),
    /// Forgets what Autocrypt learned of these people's addresses: their
    /// peer state, and keys only Autocrypt gave (Autocrypt 1.1 §2.3).
    /// Empty: the address in Settings → Encryption's reset field.
    ResetAutocrypt(Vec<String>),
    /// Opens (or closes) the fingerprint check for this key.
    CheckKey(String),
    /// Compares the fingerprint in the field with this key's.
    MatchFingerprint(String),
    ExportPublicKeys,
    /// Saves a revocation certificate for your OpenPGP key with this fingerprint.
    SaveRevocationCertificate(String),
    /// Settings → General → Reduce motion.
    SetMotion(motion::Motion),
    /// Settings → General → Contrast in emails (prefers-contrast).
    SetContrast(motion::Contrast),
    /// Looks up the OpenPGP key for the address in the field.
    FindKey,
    ImportCertificates,
    /// Imports the certificates this certs-only S/MIME message carries.
    ImportCarriedCertificates(String),
    /// Adds certificate revocation lists (CRL files) for S/MIME.
    AddCrls,
    /// Removes the added revocation list with this id.
    RemoveCrl(String),
    /// Forgets the S/MIME certificate with this fingerprint.
    RemoveCertificate(String),
    /// Answers the invitation in this message.
    AnswerInvitation(String, crate::sync::ical::PartStat),
    /// A vote on one choice of the poll in this message: (message, its
    /// POLL-ITEM-ID, the vote).
    PollChoice(String, u32, crate::sync::ical::vpoll::Choice),
    /// Sends the votes chosen in the poll in this message.
    SendPollVotes(String),
    /// Whether your busy times go with the votes in this message's poll.
    PollShareBusy(String, bool),
    /// Takes the cancelled event in this message out of the calendar.
    RemoveCancelled(String),
    /// Adds the event in this message to the calendar.
    AddEventFromMail(String),
    /// Answers the task assigned in this message.
    AnswerTask(String, crate::sync::ical::PartStat),
    /// Adds the task in this message to the task list.
    AddTaskFromMail(String),
    /// Takes the cancelled task in this message out of the task list.
    RemoveCancelledTask(String),
    /// Adds the note (journal entry) in this message to the notes.
    AddNoteFromMail(String),
    /// Takes the withdrawn note in this message out of the notes.
    RemoveCancelledNote(String),
    /// Sends your free/busy to who asked for it in this message.
    SendFreeBusy(String),
    /// Opens the form for proposing another time for this invitation.
    ProposeTime(String),
    CancelProposal,
    /// Sends the time proposed in the form for this invitation.
    SendProposal(String),
    /// Notes a guest's answer in this message on the calendar's event.
    ApplyReply(String),
    /// Moves the event to the time a guest proposed in this message.
    AcceptCounter(String),
    /// Tells the guest who proposed a time in this message it stays.
    DeclineCounter(String),
    /// Puts this updated invitation's version in the calendar.
    TakeInvitationUpdate(String),
    /// Sends a guest who asked (REFRESH) the event as it is now.
    AnswerRefresh(String),
    /// Adds the occurrences an organizer added (ADD) to the event.
    TakeAddedOccurrences(String),
    /// Calendar settings: sign in to the CalDAV server in the form.
    ConnectCalendar,
    /// Calendar settings: sign in to the CalDAV server in the form in the
    /// browser (OAuth), instead of with a password.
    ConnectCalendarInBrowser,
    SyncCalendar,
    DisconnectCalendar,
    /// Clears what the JMAP calendar server said about shared calendars.
    DismissCalendarNotices,
    /// Clears what couldn't be done of the changes made offline, of these
    /// queues (an account's id, a calendar or contacts source's queue).
    DismissOfflineProblems(Vec<String>),
    /// The calendar new events go to.
    DefaultCalendar(String),
    NewEvent,
    /// Opens an event for editing: (UID, which repeat of a repeating one).
    EditEvent(String, Option<i64>),
    /// Opens an event's video meeting (`Event::meeting`'s link).
    JoinMeeting(String),
    /// Edits only this repeat (false) or every repeat (true).
    EventScope(bool),
    EventRepeat(calendar::Repeat),
    SaveEvent,
    CancelEventEdit,
    DeleteEvent(String),
    /// The event editor's reminder (seconds before; none).
    EventAlarm(Option<i64>),
    /// The event editor's Show As: busy (TRANSP:OPAQUE) or free.
    EventBusy(bool),
    /// The event editor: a Proton Meet link for the event, or none.
    EventProtonMeet(bool),
    /// The event editor's travel time (seconds before it; none).
    EventTravel(Option<i64>),
    /// The event editor's "More details": shown or hidden.
    EventMore,
    /// Reads the event's formatted description given by address, asked.
    LoadFormattedNotes,
    /// Calendar settings: use this JMAP account's calendars (its id).
    ConnectJmapCalendar(String),
    /// Calendar settings: subscribes to the calendar feed in the form, read
    /// again as often as chosen (`NewFeedInterval`, minutes).
    SubscribeCalendarFeed,
    NewFeedInterval(u32),
    /// How often a subscribed feed (its source id) is read again (minutes).
    FeedInterval(String, u32),
    /// Whether a Pinal or Proton calendar source (its id) keeps notes in its
    /// account (sealed calendars, Proton Drive).
    AccountNotes(String, bool),
    /// Whether a Proton calendar source (its id) keeps tasks in the
    /// account's Proton Drive.
    ProtonTasks(String, bool),
    /// Reads one calendar source (its id) again, or disconnects it.
    SyncCalendarSource(String),
    RemoveCalendarSource(String),
    /// Makes a calendar named as in the form on the server.
    CreateCalendar,
    /// Renames a calendar (its href) as in the form, or deletes it.
    RenameCalendar(String),
    /// Moves a calendar up (true) or down among its source's.
    MoveCalendar(String, bool),
    DeleteCalendar(String),
    /// Adds an iCalendar file's events to a calendar (its href; `None`
    /// for where new events go).
    ImportCalendarFile(Option<String>),
    /// Writes a calendar's events (its href; every calendar's for `None`)
    /// to an iCalendar file.
    ExportCalendarFile(Option<String>),
    /// Attaches a file to an event (its UID) where the calendar keeps
    /// attachments itself (RFC 8607).
    AttachToEvent(String),
    /// Takes a file the calendar server keeps off an event: (UID,
    /// MANAGED-ID), RFC 8607 §3.6.
    RemoveEventAttachment(String, String),
    /// Puts another file in place of one the calendar server keeps on an
    /// event: (UID, MANAGED-ID), RFC 8607 §3.5.
    ReplaceEventAttachment(String, String),
    /// Adds the task in the form; marks a task (its UID) done.
    AddTask,
    CompleteTask(String),
    /// Opens a task (its UID) in the task editor; saves or cancels the
    /// editor; deletes a task (its UID) from the server.
    EditTask(String),
    SaveTask,
    CancelTaskEdit,
    DeleteTask(String),
    /// Calendar settings: the server sends invitations for events you
    /// organize (on), or Picacho emails them (off).
    ServerScheduling(bool),
    /// Looks up when the event's guests are busy around its time.
    CheckFreeBusy,
    /// The event editor's Find a Time grid (`find_time.rs`).
    FindTime(find_time::FindTimeAction),
    /// Meeting polls and booking links (`meetings.rs`).
    Meetings(meetings::MeetingsAction),
    /// A Proton calendar's public links (`public_links.rs`).
    PublicLinks(public_links::PublicLinksAction),
    /// Sends the edited event's invitations again (its uid), for guests
    /// the server couldn't reach (RFC 6638 SCHEDULE-STATUS).
    ResendInvitations(String),
    /// Messages a JMAP server holds to send later: lists them (account
    /// id), or takes one back: (account id, submission id).
    ListHeld(String),
    CancelHeld(String, String),
    /// A JMAP account's identities on its server: loads them (account),
    /// names one as in the field, removes one, or adds the address typed.
    LoadServerIdentities(String),
    RenameServerIdentity(String, String),
    RemoveServerIdentity(String, String),
    AddServerIdentity(String),
    /// Opens one (account, identity) in the editor of its Reply-To, Bcc
    /// and signatures; saves what the editor holds; closes it.
    EditServerIdentity(String, String),
    SaveServerIdentity,
    CloseServerIdentity,
    /// A JMAP calendar source's (its id) addresses for invitations: adds
    /// the one in the field, names one (its id) as in the field, removes
    /// one, makes one the default.
    AddParticipantIdentity(String),
    RenameParticipantIdentity(String, String),
    RemoveParticipantIdentity(String, String),
    DefaultParticipantIdentity(String, String),
    /// Contacts settings: use this JMAP account's contacts (its id).
    ConnectJmapContacts(String),
    /// Reads one contacts source (its id) again, or disconnects it.
    SyncContactsSource(String),
    RemoveContactsSource(String),
    /// How many of a directory's people (contacts source id) are kept
    /// for offline use; 0 to only search it.
    LdapOffline(String, u32),
    /// Whether a directory (contacts source id) is asked for people as
    /// recipients are typed.
    LdapLive(String, bool),
    /// Contacts settings: sign in to a directory with Kerberos.
    ToggleContactsKerberos,
    /// Makes an address book named as in the form on the server.
    CreateAddressBook,
    /// Lists the server's address books; renames one (its href) as in the
    /// form, deletes one, or makes it where new contacts go.
    /// Accepts (`true`) or declines an invitation to a Tuta contact list.
    TutaListInvitation(String, bool),
    ListAddressBooks,
    /// Asks the contacts server for those matching the filter (RFC 6352
    /// addressbook-query), for books it doesn't list whole.
    SearchServerContacts,
    RenameAddressBook(String),
    DeleteAddressBook(String),
    /// What some servers add (folder and message notes, the filter on
    /// Junk, saved searches on the server, relayed mail, TLS reports).
    ServerExtras(server_extras::ExtraAction),
    /// Proton's features, and Tuta's shared mailboxes.
    Proton(proton_settings::ProtonAction),
    /// A Proton account's security (`proton_security`).
    ProtonSecurity(proton_security::SecurityAction),
    /// A Proton account's Proton Drive (`proton_drive`).
    ProtonDrive(proton_drive::DriveAction),
    /// A Proton account's Proton Pass (`proton_pass`).
    ProtonPass(proton_pass::PassAction),
    /// Tuta's calendar settings (`tuta_calendars`).
    TutaCalendar(tuta_calendars::TutaCalendarAction),
    /// CalDAV and CardDAV invitations and delegates (`dav_calendars`).
    DavCalendar(dav_calendars::DavCalendarAction),
    /// A Tuta account's addresses, signatures and domains (`tuta_settings`).
    Tuta(tuta_settings::TutaAction),
    /// A Tuta account's security (`tuta_security`).
    TutaSecurity(tuta_security::TutaSecurityAction),
    /// A Tuta account's email templates and knowledge base (`tuta_templates`).
    TutaTemplates(tuta_templates::TutaTemplatesAction),
    /// Team inboxes (`team`).
    Team(team::TeamAction),
    /// Opens (or closes) who a calendar or address book is shared with:
    /// (kind, href, name); closes it.
    OpenSharing(sharing::ShareKind, String, String),
    CloseSharing,
    /// Finds people on the server as typed in the sharing search.
    FindSharePeople,
    /// The access those shared with next are given.
    ShareAccess(crate::sync::dav::Access),
    /// Shares the open calendar or address book with a principal (its
    /// href) with this access; none stops sharing it with them.
    ShareWith(String, Option<crate::sync::dav::Access>),
    /// Working hours: turns a day (0 Monday) on or off; saves them as in
    /// the form, removes them, or reads them from the server again.
    WorkingDay(usize),
    SaveWorkingHours,
    ClearWorkingHours,
    RefreshWorkingHours,
    RefreshAccount(String),
    ToggleAccount(String),
    ToggleSubfolders(String),
    /// Opens or closes a sidebar folder.
    ToggleGroup(String),
    /// Offers a new account, folder or separator.
    AddMenu,
    NewFolder(Option<String>),
    NewSeparator(Option<String>),
    RenameFolder(String),
    DeleteFolder(String),
    /// Asks to delete an account's folder on its server: (account, folder).
    DeleteRemoteFolder(String, String),
    /// Deletes it, as confirmed in the dialog.
    ConfirmDeleteFolder(String, String),
    /// Asks for a new folder's name on an account's server: (account, parent).
    NewRemoteFolder(String, Option<String>),
    /// Asks for a new name for an account's folder: (account, folder).
    RenameRemoteFolder(String, String),
    RemoveSeparator(String),
    ConfirmRemove(String),
    ToggleSidebar,
    ToggleReader,
    ChooseAvatar(String),
    RemoveAvatar(String),
    /// The account picture menu: provider, presets, upload, remove.
    AvatarMenu(String),
    ProviderAvatar(String),
    AvatarPresets(String),
    SetPresetAvatar(String, &'static str),
    StartSelecting(String),
    ToggleSelected(String),
    SelectAll,
    StopSelecting,
    /// Shows the list's checkboxes, or leaves selection mode.
    ToggleSelectMode,
    /// Selects every listed message from the same sender as this one.
    SelectFromSender(String),
    OpenSearch,
    /// Opens the search with this query, as `from:ana@example.com`.
    SearchFor(String),
    /// Searches the account's All Mail on its server for this message's
    /// whole conversation (`thread:…`).
    SearchConversation(String),
    CloseSearch,
    /// Shows only this filter's mail (`All`: every filter off), as the
    /// View menu's Unread, Starred and Has Attachments do.
    SetFilter(Filter),
    /// The Quick Filter bar (`quick_filter.rs`).
    QuickFilter(quick_filter::QuickAction),
    /// Orders the message list (and keeps the choice).
    SortList(list_sort::ListSort),
    /// The menu of what the list can be sorted by.
    SortMenu,
    FilterMenu,
    Download,
    Connect,
    Settings,
    AccountSettings(String),
    /// Edits an account's nickname: in the sidebar (true) or on its Settings page.
    EditNickname(String, bool),
    RetryAccount(String),
    /// Hides a warning (not a sign-in problem) of an account's.
    DismissIssue(String, IssueSource),
    Reconnect(String),
    SubmitReconnect(String),
    SettingsPage(Page),
    SetAppearance(Appearance),
    /// Signs in to the JMAP server in the form in the browser (OAuth).
    JmapBrowser,
    /// Signs in with a code entered on another device (RFC 8628): a new
    /// account, or one signing in again.
    ConnectOnDevice,
    ReconnectOnDevice(String),
    /// Chooses a key file for the sign-in (RFC 7523), or drops it.
    ChooseSigningKey,
    ClearSigningKey,
    SetAccent(Accent),
    /// Settings' theme controls and the theme editor.
    CustomTheme(theme_editor::ThemeAction),
    /// Settings → Appearance → Toolbars.
    Toolbar(toolbar::ToolbarAction),
    SetSync(String, SyncSettings),
    SetReadingDefaults(ReadingOptions),
    /// Lets mail from a sender (an address, or `@domain`) load remote
    /// content without asking.
    AllowRemoteFrom(String),
    /// Stops that again.
    DisallowRemoteFrom(String),
    /// Adds the sender typed in Settings → Reading.
    AddRemoteSender,
    /// Never loads content from this site in mail (a host, or a host and
    /// a path), remote content allowed or not.
    BlockTrackers(String),
    /// Loads it again.
    UnblockTrackers(String),
    /// Adds the site typed in Settings → Reading.
    AddBlockedTrackers,
    /// The open message's choices of whose remote content loads.
    RemoteSendersMenu,
    /// Reads the open message's text in this encoding (an encoding_rs
    /// label), or (`None`) as its parts are labelled.
    SetCharset(Option<String>),
    /// The text encodings the open message can be read in.
    CharsetMenu,
    /// Signs an account in with a TLS client certificate: a PKCS#12 file
    /// chosen next, opened with the password typed beside the button.
    ChooseClientCertificate(String),
    /// Stops presenting the account's client certificate.
    RemoveClientCertificate(String),
    /// Presents a TLS client certificate of its own to a calendar or
    /// contacts source's server (by its id): a PKCS#12 file chosen next,
    /// opened with the password typed in the group.
    ChooseSourceCertificate(crate::manage::backend::pim_sources::Pim, String),
    /// Stops presenting a calendar or contacts source's own certificate.
    RemoveSourceCertificate(crate::manage::backend::pim_sources::Pim, String),
    /// Removes tracking from links in mail, or stops.
    SetCleanLinks(bool),
    /// Says the system's proxy refuses requests to the local network itself,
    /// so remote content and other requests strangers chose may go
    /// through it (`public_net::PROXY_PREFERENCE`), or takes that back.
    SetProxyBlocksLocalNetwork(bool),
    /// Keep running in the background once the windows close.
    SetBackground(bool),
    /// Instant notifications through the push relay (iOS, `apns_push`;
    /// Windows and macOS, `relay_push`) or the desktop's UnifiedPush
    /// distributor (Linux, `unified_push`).
    #[cfg(any(
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd",
        target_os = "windows",
        target_os = "macos"
    ))]
    SetInstantNotifications(bool),
    /// Shows the interface in this language (a code; empty: the system's).
    SetLanguage(String),
    /// Writes mail in this language (a code; empty: the interface's).
    SetOutgoingLanguage(String),
    /// Lays the interface out in this direction ("ltr", "rtl"; empty: the
    /// language's).
    SetLayoutDirection(String),
    /// Show the tray icon while a window is open too.
    SetTrayIcon(bool),
    /// Show the unread count on the app icon (`badge`).
    SetAppBadge(bool),
    /// Start in the background (no window) when the person signs in.
    SetStartInBackground(bool),
    /// Turns Translation on, or off (deleting Picacho's own models).
    SetTranslation(bool),
    /// Puts Picacho's own translation models first, or last.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    SetTranslationOwnModels(bool),
    /// Translates this message.
    Translate(String),
    /// Shows this message's original (true) or its translation (false).
    ShowTranslationOriginal(String, bool),
    /// Always translates this language (or no longer).
    TranslateAlways(String, bool),
    /// Never offers to translate this language (or again).
    TranslateNever(String, bool),
    /// Lets mail go to this translation service (an id), translating this
    /// message with it.
    AllowTranslationService(String, String),
    /// Stops sending mail to this translation service (an id).
    RevokeTranslationService(String),
    /// Downloads Picacho's own models this message's language needs.
    DownloadTranslationModels(String),
    /// Opens one of Settings → Translation's language menus.
    TranslationMenu(translate::TranslationMenu),
    /// Translates into this language from now on ("" for the system's).
    SetTranslationTarget(String),
    /// Downloads Picacho's own models for translating this language.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    DownloadTranslationLanguage(String),
    /// Deletes Picacho's own models for translating this language.
    #[cfg_attr(not(feature = "envoy"), allow(dead_code))]
    DeleteTranslationLanguage(String),
    /// Turns Local AI on, or off (deleting its models).
    SetLocalAi(bool),
    /// Hides sign-in codes (downloading the model), or stops (deleting it).
    SetHideCodes(bool),
    /// Reads dates and times typed where Picacho asks when (downloading the
    /// model), or stops (deleting it).
    SetUnderstandDates(bool),
    /// Confirms tracking numbers found in mail with the model (installing
    /// it), or stops (deleting it).
    SetFindParcels(bool),
    /// Suggests replies under received mail with the model (installing
    /// it), or stops (deleting it).
    SetSuggestReplies(bool),
    /// Turns Settings → Local AI → Sort the inbox on or off.
    SetSortAi(bool),
    /// Searches mail by meaning too (downloading the search model), or
    /// stops (deleting it and every message's vector).
    SetSemanticSearch(bool),
    /// Reads pictures and scanned PDFs among attachments with Tesseract for
    /// the search index (Settings → Local AI → Text in pictures), or stops.
    SetAttachmentOcr(bool),
    /// Forgets what the inbox category model learned from mail moved.
    ForgetSortLearning,
    /// Answers the open message with this suggested reply.
    SmartReply(String),
    /// The menu of a suggested reply (right-click).
    SmartReplyMenu(String),
    /// Stops suggesting this reply.
    DismissSmartReply(String),
    /// Forgets which suggested replies were chosen and turned away.
    ForgetReplyHistory,
    /// Shows a message's hidden sign-in codes, or hides them again.
    ShowCodes(String, bool),
    /// Copies a message's sign-in code without showing it.
    CopyCode(String),
    /// Asks before deleting a Local AI model; deletes it once confirmed.
    AskDeleteModel(String),
    DeleteModel(String),
    CloseModelSheet,
    ToggleHtml,
    ToggleRemote,
    /// Shows the open email's body in light or dark colors.
    ToggleEmailTheme,
    /// Opens the collapsed reader at a fraction of the message's height.
    Reveal(f32),
    /// Shows the HTML part (true) or the plain text part (false).
    ShowHtml(bool),
    ToggleDetails,
    /// Checks the open message's sender (SPF, DKIM, DMARC) in DNS.
    CheckSender,
    /// Shows or hides the quoted history of the open reply.
    ToggleQuotes,
    /// Lists every message of a long conversation.
    ExpandThread,
    /// Shows conversations as a tree of replies (true) or oldest first.
    SetThreadTree(bool),
    /// Shows the whole of the open message's patch, past its first lines.
    ExpandPatch,
    /// Opens a conversation's row in the grouped list as a tree of its
    /// messages, or closes it again (by message index).
    ToggleListThread(usize),
    /// Answers the open message quoting just this hunk of its patch (by
    /// index), to comment under it; a reply already open gets the quote.
    QuoteHunk(usize),
    /// Copies a hunk of the open message's patch (by index).
    CopyHunk(usize),
    ShowOriginal,
    /// Emails one zoom step larger (1), smaller (-1), or at their own size
    /// (0), from the email's menu: the zoom a phone, without ⌘+ and ⌘−,
    /// reaches (WCAG 1.4.4).
    TextZoom(i32),
    /// Lists the subscriptions detected in an account, or in every account
    /// (All Accounts' id).
    OpenSubscriptions(String),
    /// Shows an account's Summary (or All Accounts'): the parcels its mail
    /// tells of.
    OpenSummary(String),
    /// Shows or hides a Summary parcel's history, by its key.
    ToggleParcel(String),
    /// Shows every Summary parcel on a page of its own (true), or goes back
    /// to the Summary's widgets (false).
    SummaryPackages(bool),
    /// Shows a Summary parcel on the Packages page with its history open,
    /// by its key.
    OpenParcel(String),
    /// Offers the statuses to set on a Summary parcel by hand, by its key.
    ParcelMenu(String),
    /// Sets a Summary parcel's status by hand, by its key; None gives it
    /// back what its emails say.
    SetParcelStatus(String, Option<crate::manage::parcels::Status>),
    /// Hides a Summary parcel (true) or shows it again, by its key.
    HideParcel(String, bool),
    /// Lists hidden parcels on the Packages page too (true), or not.
    ShowHiddenParcels(bool),
    /// Shows every Summary receipt on a page of its own (true), or goes
    /// back to the Summary's widgets (false).
    SummaryReceipts(bool),
    /// Shows the Summary's daily digest on a page of its own, with when it
    /// is written (true), or goes back to the Summary's widgets (false).
    SummaryDigest(bool),
    /// Offers what can be done with a Summary receipt, by its key.
    ReceiptMenu(String),
    /// Hides a Summary receipt (true) or shows it again, by its key.
    HideReceipt(String, bool),
    /// Shows or hides what a Summary receipt lists (its items, taxes,
    /// discounts…), by its key.
    ToggleReceipt(String),
    /// Lists hidden receipts on the Receipts page too (true), or not.
    ShowHiddenReceipts(bool),
    /// Opens the Receipts page's search field (true), or closes it and
    /// lists every receipt again.
    SearchReceipts(bool),
    /// Opens the Packages page's search field (true), or closes it and
    /// lists every package again.
    SearchParcels(bool),
    /// Shows every Summary trip on a page of its own (true), or goes back
    /// to the Summary's widgets (false).
    SummaryTrips(bool),
    /// Offers what can be done with a Summary trip, by its key.
    TripMenu(String),
    /// Offers what can be done with one booking of a Summary trip: the
    /// trip's key, the booking's.
    SegmentMenu(String, String),
    /// Hides a Summary trip (true) or shows it again, by its key.
    HideTrip(String, bool),
    /// Lists hidden trips on the Trips page too (true), or not.
    ShowHiddenTrips(bool),
    /// Lists more past trips on the Trips page (true), or the latest few.
    ShowPastTrips(bool),
    /// Puts a Summary trip's bookings in the calendar (or saves them as a
    /// calendar file without one): the trip's key, and one booking's key
    /// for that booking alone.
    AddTripToCalendar(String, Option<String>),
    /// Edits a Summary parcel's name or sender in place, by its key.
    EditParcel(String, ParcelField),
    /// Stops downloading shipping mail for the Summary.
    StopSummaryDownloads,
    /// Opens a message from the Summary in its mailbox: (account, mailbox,
    /// message id).
    OpenSummaryMail(String, Mailbox, String),
    /// Asks a subscription's sender to stop, from the list or an email.
    Unsubscribe(MailSubscription),
    /// Lists a subscription's mail in place of the subscriptions.
    OpenSubscription(MailSubscription),
    /// Back from a subscription's mail (or the Reading stream) to the
    /// subscriptions.
    CloseSubscription,
    /// Lists the newsletters in the Inbox as one stream to read.
    OpenReadingStream,
    /// Leaves the newsletters Reading lists out of the Inbox, or not.
    ToggleReadingHidesInbox,
    /// Shows subscribed (false) or unsubscribed (true) senders.
    SubscriptionsTab(bool),
    /// Marks or moves all of a subscription's mail.
    ChangeSubscription(Box<MailSubscription>, Change),
    /// Lists the account's server folders to move mail into.
    MoveMenu(MoveTarget),
    /// Lists the account's server folders to copy mail into.
    CopyMenu(MoveTarget),
    /// Puts a copy of the target's messages in the account's server
    /// folder, by name; the messages stay where they are.
    CopyToFolder(MoveTarget, String),
    /// Turns asking for read receipts on or off for an account.
    ToggleReadReceipts(String),
    /// Turns asking for delivery receipts on or off for an account.
    ToggleDeliveryReceipts(String),
    /// Turns requiring encryption all the way (REQUIRETLS) on or off.
    ToggleRequireTls(String),
    /// An account's delivery time limit (`Account::deliver_within_hours`).
    SetDeliverWithin(String, u32),
    /// Whether a late message is delivered with a note (DELIVERBY N mode)
    /// rather than returned: (account, on).
    SetDeliverLateNotify(String, bool),
    /// Turns DELIVERBY's trace on or off for an account.
    ToggleDeliverByTrace(String),
    /// Turns one of an account's delivery report options on or off.
    SetDsn(String, DsnChange),
    /// Signs this account (its id) in with Kerberos, or with its password again.
    ToggleKerberos(String),
    /// The account being set up signs in with Kerberos instead of a password.
    ToggleSetupKerberos,
    /// Allows or stops Basic sign-in (the password itself) for this
    /// Exchange account (its id).
    ToggleEwsBasic(String),
    /// The Exchange account being set up may sign in with Basic.
    ToggleSetupBasic,
    /// The Gmail or Outlook account being added uses its provider's API.
    ToggleSetupApi,
    /// Switches this Gmail or Outlook account (its id) between IMAP and its
    /// provider's API, signing in again in the browser.
    ToggleApi(String),
    /// Moves this IMAP account (its id) to the JMAP server its IMAP server
    /// names for the same mailbox (GETJMAPACCESS).
    SwitchToJmap(String),
    /// Reads this zero-access Pinal account (Open mode) over IMAP with the
    /// app password typed on its page.
    UsePinalAppPassword(String),
    /// The account being set up signs in with its organization's sign-in.
    ToggleSetupSso,
    /// Turns handing scheduled messages to the server on or off.
    ToggleServerSendLater(String),
    /// Turns a Tuta account's use of its contacts' passwords for outside
    /// recipients on or off.
    ToggleTutaContactPasswords(String),
    /// Starts adding a sending address to an account.
    AddIdentity(String),
    /// Edits one of an account's sending addresses: (account, identity).
    EditIdentity(String, String),
    /// Removes one of an account's sending addresses: (account, identity).
    RemoveIdentity(String, String),
    /// Switches the address being edited between the mailbox's outgoing
    /// server and one of its own.
    ToggleIdentityServer,
    /// Chooses whose mailbox the address being edited is: yours, or a
    /// shared or another's sent as or on behalf of.
    SetIdentityDelegation(crate::manage::model::Delegation),
    /// Switches whether the shared mailbox being edited keeps the copy of
    /// what is sent as it in its own Sent Items.
    ToggleIdentityCopy,
    /// Lists the shared mailboxes an Exchange account may open (account).
    FindSharedMailboxes(String),
    /// Starts adding one of those as a sending address: (account, address,
    /// name).
    AddSharedMailbox(String, String, String),
    /// Looks up the JMAP accounts shared with this account's sign-in.
    FindShared(String),
    /// Adds a JMAP account shared with this one's sign-in: (account, id at
    /// the server, name).
    AddShared(String, String, String),
    /// Switches the address being edited's own outgoing server between TLS
    /// from the start and STARTTLS.
    ToggleIdentityTls,
    /// Switches the outgoing server being set up between TLS from the
    /// start and STARTTLS.
    ToggleSmtpTls,
    ToggleIncomingStarttls,
    SaveIdentity,
    CancelIdentity,
    /// Asks before deleting messages for good.
    DeleteForever(Vec<String>),
    /// Asks before emptying an account's Trash or Spam.
    EmptyMailbox(String, Folder),
    /// Deletes, as confirmed in the dialog.
    ConfirmErase(Erase),
    /// The labels to add to or remove from messages.
    LabelMenu(MoveTarget),
    /// Asks for a new label's name.
    NewLabel(MoveTarget),
    /// Adds the label named in the dialog.
    SaveLabel,
    /// What can be done with all of a subscription's mail.
    SubscriptionMenu(MailSubscription),
    /// Opens the open message's headers, HTML or whole source.
    ShowSource(SourceView),
    CopyOriginal,
    SaveOriginal,
    CopyText(String),
    OpenUrl(String),
    /// A link (or image) address from an email: opened as `open_email_link`
    /// decides.
    OpenEmailLink(String),
    /// The answer to the warning before opening a link (phones).
    LinkChoice(links::LinkChoice),
    /// Warn before opening links from email (phones).
    SetLinkWarnings(bool),
    /// Stop trusting this site's links.
    UntrustSite(String),
    /// Point out senders who could pass for someone else.
    SetSenderWarnings(bool),
    /// Mail from this address isn't questioned again.
    TrustSender(String),
    /// Question mail from this address again.
    UntrustSender(String),
    About,
    ChooseService(Service),
    OpenLink(&'static str),
    Help,
    Close,
    Theme,
    Protocol(Provider),
    Start,
    Discover,
    SetupBack,
    RetrySignIn,
    /// Types the service's API token (Fastmail) or app password (Google)
    /// instead of signing in with the browser (true), or goes back (false).
    UseToken(bool),
    /// Sign In Again with the service's API token or app password instead
    /// of the browser (true), or with the browser again (false).
    ReconnectWithToken(bool),
    Manual,
    Finish,
    #[cfg(feature = "sample-data")]
    Sample,
    SubmitAccount,
    Remove(String),
    SaveAttachment(usize),
    /// Asks before deleting a message's attachments (its id; one of its
    /// attachments by index, or all of them), on its server too.
    DeleteAttachments(String, Option<usize>),
    /// Asks before detaching a message's attachments: each saved where
    /// chosen next, then deleted from it as `DeleteAttachments` does.
    DetachAttachments(String, Option<usize>),
    /// Confirmed: removes these attachments (none: all) from a message
    /// (its id); with `true`, each is saved first where chosen next.
    RemoveAttachments(String, Vec<Attachment>, bool),
    /// Shows who an attached message is from, its subject and start.
    PreviewAttachment(usize),
    /// Keeps an attachment of the open message (its index) in the files
    /// its JMAP server keeps (FileNode).
    SaveAttachmentToServer(usize),
    /// Copies the open message into another JMAP account that shares its
    /// sign-in (its id), on the server.
    CopyToJmapAccount(String),
    /// Asks the JMAP server what became of the open (sent) message.
    CheckDelivery,
    /// Asks the servers that tracked the open message (MTQP, RFC 3887)
    /// what became of it: a sent message, or the one a delivery report
    /// names (its envelope id).
    TrackDelivery(Option<String>),
    UnlockMail,
    BackToList,
    LockMail(String),
    OpenDraft(String),
    /// Puts back a message whose sending was delayed for undo.
    UndoSend(u64),
    /// Boxed: the options are large, and every control's action is cloned.
    SetComposeOptions(Box<ComposeOptions>),
    /// Lists All Accounts when there are several accounts.
    SetAllMail(bool),
    /// The service picked in Forwarding settings' add form.
    ForwardingService(ForwardingService),
    /// The Proton account (signed in without Bridge) picked in the add
    /// form, whose own aliases to list.
    ForwardingProtonAccount(String),
    /// Connects Fastmail's Masked Email through a JMAP account added here
    /// (its id), with no token.
    ConnectFastmailAccount(String),
    /// Security keys: finding, adding, unlocking and removing them.
    SecurityKey(SecurityKeyAction),
    /// Settings → Privacy: checks each message's sender (DKIM, SPF, DMARC
    /// and its brand logo) as it opens.
    SetBrandAuto(bool),
    /// Settings → Privacy: shows senders' pictures from a source, or not.
    SetSenderPictures(crate::manage::sender_pictures::Source, bool),
    /// Asks for an account's organization's pictures (its id).
    AllowDirectoryPictures(String),
    /// Settings → Privacy: how website icons are fetched.
    SetIconRoute(sender_pictures::RouteChoice),
    /// Uses the icon service typed.
    SaveIconService,
    /// Looks a sender (their address) up again.
    RefreshSenderPicture(String),
    /// Hides (or shows again) a sender's picture.
    HideSenderPicture(String, bool),
    /// Settings → Privacy: forgets every sender's picture.
    ClearSenderPictures,
    /// Opens the sign-in to Proton Pass for a Proton service (its id).
    PassSignIn(String),
    /// Continues that sign-in with what its step asks for.
    SubmitPassSignIn(String),
    ConnectForwarding,
    RefreshAliases(String),
    RemoveForwarding(String),
    /// Where a service's aliases forward to; `None` is any mailbox.
    SetDeliverTo(String, Option<String>),
    /// Opens the new alias form under a service, or closes it.
    NewAlias(String),
    /// Opens Forwarding settings at a service's new alias form, for an
    /// alias that forwards to a mailbox: (service, mailbox).
    NewAliasFor(String, String),
    CreateAlias(String),
    /// The new alias form's domain menu, for a service.
    DomainMenu(String),
    /// A domain chosen in the new alias form: its suffix.
    SetAliasDomain(String),
    /// The new alias form's random prefix menu, for a service.
    PrefixMenu(String),
    /// A random prefix: made here, or left to the service to make.
    RandomPrefix(fwd::AliasFormat),
    SetAliasPrefix(String),
    /// Edits an alias's description, or the name recipients see on mail
    /// from it, below its row: (service, alias, which).
    EditAlias(String, String, forwarding::AliasField),
    SaveAliasEdit,
    CancelAliasEdit,
    /// (service, alias, pinned)
    SetAliasPinned(String, String, bool),
    /// The menu of a service's mailboxes (or recipients) for an alias,
    /// and one of them turned on or off for it: (service, alias[, mailbox]).
    AliasMailboxMenu(String, String),
    ToggleAliasMailbox(String, String, String),
    /// SimpleLogin: PGP-encrypt an alias's forwarded mail: (service, alias, on).
    SetAliasPgp(String, String, bool),
    /// Shows or hides a SimpleLogin alias's reverse aliases, and fetches
    /// them again: (service, alias).
    ToggleReverseAliases(String, String),
    LoadReverseAliases(String, String),
    /// A reverse alias's menu, blocking or unblocking its contact, and
    /// deleting it (asked first): (service, alias, contact).
    ContactMenu(String, String, String),
    ToggleContactBlock(String, String, String),
    DeleteContact(String, String, String),
    /// Makes a reverse alias for the address typed in the panel: (service, alias).
    AddContact(String, String),
    /// Shows a page of a service's aliases: (service, page).
    AliasPage(String, usize),
    /// Shows a page of the open reverse aliases.
    ContactPage(usize),
    /// (service account, alias, on)
    SetAliasEnabled(String, String, bool),
    SetAliasDisplay(String, String, AliasDisplay),
    /// The first click asks again; the second deletes.
    DeleteAlias(String, String),
    /// Shows or hides a forwarding service's details in the list.
    ToggleForwarding(String),
    /// Shows or hides the form that connects a forwarding service.
    AddForwarding,
    /// Menus in Forwarding settings: a service's, where it delivers, an alias's.
    ServiceMenu(String),
    DeliverMenu(String),
    /// Keeps the mailboxes a service forwards to from sending as
    /// themselves (service, on).
    SetAliasesOnly(String, bool),
    AliasMenu(String, String),
    /// Leaves a pending Remove or Delete in Forwarding settings.
    CancelForwardingConfirm,
    PlaceSettings(SettingsPlace),
    ClosePresets,
    Dismiss,
    /// Puts back what the notice says was just done (`MailApp::undo`).
    Undo,
    /// Asks when to bring messages back: these, or the selection (empty).
    SnoozeMenu(Vec<String>),
    /// Brings a snoozed message back now: (account, Message-ID).
    Unsnooze(String, String),
    /// Asks when to be reminded if this sent message (its id) gets no reply.
    FollowUpMenu(String),
    /// Stops waiting for a reply to a sent message: (account, Message-ID).
    StopWaiting(String, String),
    /// Shows the sent mail an account (or All Accounts) waits on a reply to.
    OpenWaiting(String),
    /// Searches the open mailbox on the server for what is typed.
    SearchServer,
    /// Back to searching the mail on this computer.
    ClearServerSearch,
    /// Answers a read receipt request: (message, send it).
    Receipt(String, bool),
    /// Server-side filters and vacation replies in an account's Settings.
    Filters(filters::FilterAction),
    /// Pins, mutes, saved searches, blocked senders, rules and layout.
    Organize(organize::OrgAction),
    /// VIPs, the Screener and notifications (`inbox_control`).
    Control(inbox_control::ControlAction),
    /// The inbox's category tabs and sorting senders into them.
    Categories(categories::CatAction),
    /// Summaries in the reader, and Settings → Local AI → Summaries
    /// (`summarize.rs`).
    Summary(summarize::SummaryAction),
    /// Settings → Local AI → Writing help (`compose_assist.rs`).
    Writing(compose_assist::WritingAction),
    /// The daily digest's page (`digest.rs`).
    Digest(digest::DigestAction),
    /// Reading a message or a digest aloud, and its player (`read_aloud.rs`).
    ReadAloud(read_aloud::ReadAloudAction),
    /// Playing a voice note attached to the open message (`voice_notes.rs`).
    VoiceNote(voice_notes::VoiceAction),
    /// The junk filter's settings and training (`junk`).
    Junk(junk::JunkAction),
    /// Labels' colors and how the list shows labels (`label_colors`).
    Labels(label_colors::LabelAction),
    /// Settings' search (`settings_search`).
    SettingsSearch(settings_search::FindAction),
    /// Archiving by date, folder cleanup rules and emptying on closing
    /// (`retention`).
    Retention(retention::RetentionAction),
    /// Settings → Storage's explorer and cleanups (`storage`).
    Storage(storage::StorageAction),
    /// The Outbox: messages sent offline, waiting for a connection
    /// (`outbox`).
    Outbox(outbox::OutboxAction),
    /// Ask Your Inbox and its settings (`ask_inbox`).
    AskInbox(ask_inbox::AskInboxAction),
    /// Sending a patch series (`patch_series`).
    PatchSeries(patch_series::PatchSeriesAction),
    /// What folders keep for reading offline (`offline_policy`).
    OfflinePolicy(offline_policy::OfflineAction),
    /// Moving server folders under others and subscribing to them
    /// (`remote_folders`).
    RemoteFolders(remote_folders::FolderAction),
    /// Sharing a server folder with other people (IMAP ACL,
    /// `mailbox_sharing`).
    MailboxSharing(mailbox_sharing::AclAction),
    /// Find in Message, printing, PDFs and opening attachments.
    Tools(tools::ToolAction),
    /// Changing keyboard shortcuts in Settings.
    Keys(shortcuts::KeyAction),
    /// Signatures per mailbox and templates.
    Templates(templates::TemplateAction),
    /// Settings → Composing → Recipient rules.
    ComposeRules(recipient_rules::RuleAction),
    /// The cloud storage large attachments are shared from.
    Cloud(cloud_settings::CloudAction),
    /// Settings → Network: the proxy.
    Network(network::NetworkAction),
    /// Settings → Developer → Config: the values builds take from `.env`.
    Configuration(developer::ConfigAction),
    /// Settings → Developer: diagnostics, data locations, the phone preview.
    Developer(diagnostics::DevAction),
    /// Settings → Developer → Sync Diagnostics: an account's servers, syncs and checks.
    Diagnostics(account_diagnostics::DiagAction),
    /// Settings → Connected Apps.
    Dav(dav_server::DavAction),
    /// Settings → Backup & Sync → Move Calendars and Contacts.
    PimMove(pim_move::MoveAction),
    /// Settings → Backup & Sync → Move Mail.
    MailMove(mail_move::MailMoveAction),
    /// Settings → Network: certificates trusted beyond the system's.
    Certificates(certificates::CertificatesAction),
    /// Settings → Backup & Sync.
    Migration(migration::MigrationAction),
    /// Calendar and Contacts views, the calendar's grids, custom repeats.
    Calendar(calendar_views::CalAction),
    /// The Tasks view, and tasks made from email (`tasks.rs`).
    Tasks(tasks::TaskAction),
    /// The Notes view, and notes made from email (`notes.rs`).
    Notes(notes::NoteAction),
    /// Search Everything (`everywhere.rs`).
    Everywhere(everywhere::EverywhereAction),
    /// The app lock and the encrypted database (Settings → Privacy).
    Lock(applock::LockAction),
    /// Tabs in the title bar (`tabs.rs`).
    Tabs(tabs::TabAction),
    /// Switching workspaces and Settings → Workspaces (`workspaces.rs`).
    Workspaces(workspaces::WsAction),
    /// The attachment browser (`attachments.rs`).
    Attachments(attachments::LibAction),
    /// Local Folders (`local_folders.rs`).
    Local(local_folders::LocalAction),
    /// Extensions' settings and Send to entries (`extensions.rs`).
    Extension(extensions::ExtAction),
    /// The reader's contact panel (`contact_panel.rs`).
    ContactPanel(contact_panel::PanelAction),
    /// Companies and Keep in Touch (`relationships.rs`).
    Crm(relationships::CrmAction),
    /// Where the contact, task and event editors are shown
    /// (`item_editors.rs`).
    Items(item_editors::ItemAction),
    /// The command palette (`palette.rs`).
    Palette(palette::PaletteAction),
}

/// A conversation's rows for one message at one list revision.
type ThreadRows = (String, u64, Rc<Vec<usize>>);

/// How long typing in the sign-in name field pauses before the name applies.
const LOGIN_PAUSE: Duration = Duration::from_millis(1500);

/// An account's sign-in fields typed on its page, applied once typed
/// (`MailApp::login_pending`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SignInField {
    /// `Account::username`.
    Login,
    /// `Account::act_as`.
    ActAs,
}
impl SignInField {
    fn value(self, a: &Account) -> &str {
        match self {
            Self::Login => &a.username,
            Self::ActAs => &a.act_as,
        }
    }
    fn value_mut(self, a: &mut Account) -> &mut String {
        match self {
            Self::Login => &mut a.username,
            Self::ActAs => &mut a.act_as,
        }
    }
    /// Its place among the account page's fields (`sync_nickname_input`).
    fn shown_at(self) -> usize {
        match self {
            Self::Login => 1,
            Self::ActAs => 5,
        }
    }
}
/// A search's results: positions in its list, each with whether only what
/// its emails say matched.
type SearchFound = Rc<Vec<(usize, bool)>>;

/// How many messages' invitations, delivery reports and attached-message
/// previews the reader keeps found for the session; past it, they're
/// found again as messages open.
const READER_CACHE: usize = 2000;

/// Composers' address suggestions: the list revision and your addresses
/// they were gathered for, and the suggestions (`contacts`).
type ContactsCache = (u64, Vec<String>, Rc<Vec<(String, String)>>);
/// The open message's HTML as the reader prepared it: its key, the HTML,
/// whether it had quotes, whether Find marked it, and how many it found.
type PreparedHtml = (u64, Rc<String>, bool, bool, usize);
pub struct MailApp {
    backend: Arc<Backend>,
    accounts: Vec<Account>,
    account: Option<String>,
    messages: Listed,
    /// The row pass's inputs and state (`verdicts.rs`).
    passes: verdicts::Passes,
    /// The people the open list's mail is from and to, newest first, as
    /// the list thread found them (`views::Built::people`): the composer's
    /// suggestions, without the rows. None for lists made otherwise.
    list_people: Option<Arc<Vec<(String, String)>>>,
    /// How many of `messages`' rows are held before those far from what
    /// the list shows are let go (`hold_around`).
    row_capacity: usize,
    /// How many were held when rows were last let go: not tried again
    /// until more are (a large selection holds its rows).
    held_after_letting_go: usize,
    /// `wait_for_rows` read what it waited for: the action it runs again
    /// goes ahead.
    rows_read: bool,
    /// Rows to read for the list (`hold_around`), and whether a read runs.
    wanted_held: Vec<Arc<str>>,
    reading_held: bool,
    demo: Vec<MailRow>,
    visible: Vec<usize>,
    selected: Option<String>,
    folder: Folder,
    remote: String,
    folders: HashMap<String, Vec<RemoteFolder>>,
    /// The order server folders are shown in, by account, once one was made
    /// or renamed here: like top folders, they stay where they were put.
    /// Folders not in it (made elsewhere) follow, by name.
    folder_order: HashMap<String, Vec<String>>,
    unread: HashMap<(String, String), usize>,
    collapsed: HashSet<String>,
    /// The sidebar's accounts, folders and separators, in order.
    tree: Vec<tree::Node>,
    tree_ui: tree::TreeUi,
    rename_input: Entity<InputState>,
    sidebar_collapsed: bool,
    sidebar_anim: u64,
    /// The sidebar's width when its current animation started.
    sidebar_from: f32,
    sidebar_since: Option<std::time::Instant>,
    /// The width the sidebar was last laid out at.
    sidebar_shown: Cell<f32>,
    /// The expanded sidebar's width, which the person can drag.
    sidebar_width: f32,
    /// Whether the window is too narrow for the expanded sidebar.
    compact: Cell<bool>,
    window_width: Cell<f32>,
    /// The window's height as last drawn (the phone's screen's).
    window_height: Cell<f32>,
    /// The pane edge being dragged.
    resizing: Option<Resize>,
    /// The reader's dragged width; until then it fills the space left of the list.
    reader_width: Option<f32>,
    reader_collapsed: bool,
    reader_anim: u64,
    reader_from: f32,
    reader_since: Option<std::time::Instant>,
    reader_shown: Cell<f32>,
    /// Where the collapsed reader's preview was last laid out.
    preview_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Account pictures saved on this computer.
    avatars: HashMap<String, std::path::PathBuf>,
    /// Verified brand logos (BIMI) of messages whose sender was checked,
    /// by message id (`manage/bimi.rs`).
    brand_marks: HashMap<String, std::path::PathBuf>,
    /// Messages whose sender was checked on opening this session.
    brand_checked: HashSet<String>,
    /// Settings → Privacy: check senders (and their logos) as messages open.
    brand_auto: bool,
    /// Senders' pictures (contacts, directories, Gravatar, website icons).
    senders: sender_pictures::SenderPictures,
    menu: Option<PopupMenu>,
    filter_anchor: Rc<Cell<Bounds<Pixels>>>,
    selecting: bool,
    /// Selection mode was turned on from the list's Select button, so the
    /// checkboxes stay while nothing is picked yet.
    select_mode: bool,
    selection: HashSet<String>,
    select_anchor: Option<String>,
    select_anim: u64,
    search_open: bool,
    search_anim: u64,
    /// The Quick Filter bar and what it filters by (`quick_filter.rs`).
    quick: quick_filter::QuickFilter,
    /// How the message list is ordered (the `sort` setting).
    list_sort: list_sort::ListSort,
    download: Download,
    /// Catalog progress per (account, mailbox), and catalogs running now.
    catalogs: HashMap<(String, String), catalog::Progress>,
    cataloging: HashSet<(String, String)>,
    /// The open mailbox's layout: every message the server has, listed or not.
    layout: Option<crate::manage::backend::Layout>,
    /// Placeholder rows on screen waiting to be listed, and whether a
    /// request for them is running.
    wanted_rows: Vec<u32>,
    filling: bool,
    /// Placeholder rows a fill asked for that the server did not list.
    unfillable: HashSet<u32>,
    search: Entity<InputState>,
    focus: FocusHandle,
    /// Settings → General → Reduce motion.
    motion: motion::Motion,
    /// What emails' prefers-contrast sees (see `motion::Contrast`).
    contrast: motion::Contrast,
    /// The open popup menu's, so the keyboard lands in it.
    menu_focus: FocusHandle,
    /// The menu just opened: focus it once it's drawn.
    menu_focus_pending: bool,
    /// A link to act on with the window at hand: a `mailto:` to write, or
    /// `open:<id>`, a message a `mid:` link named.
    pending_link: Option<String>,
    /// The compact Desktop Widget window, when open (desktop only).
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    widget_window: Option<AnyWindowHandle>,
    modal: Option<Modal>,
    dark: bool,
    appearance: Appearance,
    accent: Accent,
    /// The themes folder's themes (`theme::Library`), reread when it changes.
    themes: theme::Library,
    /// The chosen theme's id (`theme::PREFERENCE`); empty for Picacho's own.
    custom_theme: String,
    /// The theme being written in Settings, previewed while it is open.
    theme_editor: Option<theme_editor::ThemeEditor>,
    page: Page,
    /// Whether the window is frontmost; new mail is announced only when not.
    active: bool,
    last_check: HashMap<String, std::time::Instant>,
    account_issues: HashMap<String, HashMap<IssueSource, AccountIssue>>,
    /// Warnings dismissed in Settings, by account and source, with what
    /// they said: the same failure again stays hidden until that check
    /// succeeds or fails some other way.
    dismissed_issues: HashMap<String, HashMap<IssueSource, String>>,
    sync_requests: HashSet<(String, String)>,
    /// Syncs asked for while the same one ran, by (account, mailbox key),
    /// with the largest limit asked: they run again once it ends, since it
    /// may have listed the mailbox before the change.
    sync_again: HashMap<(String, String), usize>,
    downloading: HashSet<String>,
    retrying: HashSet<String>,
    /// Syncs Refresh asked for, by (account, mailbox key): only the open
    /// mailbox (or the inbox) is fetched, and they show as checking.
    manual_refresh: HashSet<(String, String)>,
    /// Checks the command line asked for (`picacho sync`), answered once
    /// their accounts' inboxes are checked.
    cli_syncs: Vec<automation::CliSync>,
    /// While Refresh runs after it was announced: the accounts it couldn't
    /// check so far (their names), said when it ends (`announce.rs`).
    refresh_failures: Option<Vec<String>>,
    /// Unread inbox messages already seen per account, to spot new mail.
    known: HashMap<String, HashSet<String>>,
    busy: usize,
    syncing: bool,
    /// The open mailbox's cached mail is being read, before any sync.
    cache_loading: bool,
    status: String,
    error: bool,
    /// What the notice's Undo puts back (on phones, beside the notice).
    undo: Option<Undo>,
    /// Each account's moves on their way to its server.
    moves_in_flight: HashMap<String, usize>,
    /// Drafts deleted while Undo is offered, discarded after.
    discarding: HashSet<String>,
    /// Undo pressed while its move was still on its way: (account, what it
    /// moved), done once the account's moves have landed (`move_landed`).
    undo_after_moves: Vec<(String, Vec<Moved>)>,
    form: Vec<Entity<InputState>>,
    service: Service,
    provider: Provider,
    oauth: bool,
    /// The person chose to type an API token or app password instead of
    /// signing in with the browser (see `Service::token_instead`).
    setup_token: bool,
    /// As `setup_token`, for Sign In Again.
    reconnect_token: bool,
    connecting: bool,
    /// The last sign-in failed after the browser and can be retried as is.
    sign_in_retry: bool,
    /// How far the running sign-in has come, followed from the backend.
    sign_in_step: SignInStep,
    /// The confirmation code of the running Pinal sign-in's key grant,
    /// followed from the backend while the browser is open.
    sign_in_code: Option<String>,
    /// The code to enter on another device, followed from the backend
    /// while the sign-in waits for it.
    sign_in_device: Option<crate::sync::oauth::device::Prompt>,
    /// A key file chosen to sign in with (`sign_in_ways`).
    setup_signing_key: Option<sign_in_ways::SigningKey>,
    /// Whether this build offers Proton without Bridge (Direct): it needs
    /// Proton's app token or version. Without it, Proton Mail is Bridge.
    proton_direct: bool,
    /// The Proton sign-in's step after the password, while it has one.
    proton_stage: Option<ProtonStage>,
    /// The way a security key or passkey is being used, while it is.
    key_method: Option<KeyMethod>,
    /// What that key or phone waits for, followed from the backend.
    key_prompt: KeyPrompt,
    /// A Tuta sign-in waits to be approved on another device.
    tuta_approving: bool,
    cancel: Arc<AtomicBool>,
    onboarding: bool,
    step: Step,
    discovering: bool,
    manual: bool,
    /// The outgoing server being set up takes TLS from the first byte
    /// (true) or STARTTLS (false); `None` goes by its port.
    smtp_tls: Option<bool>,
    /// The incoming server being set up starts plain and upgrades with
    /// STARTTLS (IMAP) or STLS (POP3).
    incoming_starttls: bool,
    /// The account being set up signs in with Kerberos.
    setup_kerberos: bool,
    /// The Exchange account being set up may sign in with Basic, which
    /// sends the password itself.
    setup_basic: bool,
    /// The server offered only Basic sign-in when the account being set up
    /// was tried, so the choice to allow it is shown.
    setup_basic_offered: bool,
    /// The Gmail or Outlook account being set up uses its provider's API
    /// (the Gmail API, Microsoft Graph) instead of IMAP and SMTP.
    setup_api: bool,
    /// The account being set up signs in with its organization's single
    /// sign-on (OpenID Connect), and the scopes the domain's configuration
    /// asks for.
    setup_sso: bool,
    sso_scope: String,
    setup_generation: u64,
    notice_generation: u64,
    drafts: Vec<Draft>,
    /// Open message editors: floating, inline replies and windows.
    composers: Vec<Entity<Composer>>,
    compose_options: ComposeOptions,
    /// Messages waiting out their undo delay, or being sent.
    outbox: Vec<compose::Outgoing>,
    outbox_generation: u64,
    /// Messages sent offline, waiting in the Outbox for a connection
    /// (`outbox`), as last read.
    outbox_items: Vec<Draft>,
    /// Inline replies by the message they answer.
    inline_replies: HashMap<String, EntityId>,
    composer_subscriptions: HashMap<EntityId, Subscription>,
    /// The signature field in Composing settings.
    signature_input: Entity<TextareaState>,
    signature_revision: u64,
    /// The organization domains field in Composing settings (warnings
    /// about recipients outside them).
    internal_domains_input: Entity<InputState>,
    internal_domains_revision: u64,
    /// The nickname field on an account's Settings page, and the account it
    /// shows.
    nickname_input: Entity<InputState>,
    /// The account page's sign-in name and Reply-To fields.
    login_input: Entity<InputState>,
    /// The account page's identity to act as (`Account::act_as`).
    act_as_input: Entity<InputState>,
    /// A zero-access Pinal account's app password (Open mode), typed on
    /// its page; cleared once used.
    za_password_input: LazyInput,
    reply_to_input: Entity<InputState>,
    /// The account page's automatic Cc and Bcc fields (its own address's).
    auto_cc_input: Entity<InputState>,
    auto_bcc_input: Entity<InputState>,
    /// The sending address being added or changed in Settings, if any.
    identity_edit: Option<settings::IdentityEdit>,
    /// The shared mailboxes an Exchange account may open, as last looked up.
    shared_mailboxes: Option<settings::SharedMailboxes>,
    /// Its fields: address, name, Reply-To, server, port, sign-in name,
    /// password, automatic Cc and automatic Bcc.
    identity_inputs: [Entity<InputState>; 9],
    /// A sign-in field being typed and not yet applied: (account, field,
    /// value). Each change signs the account out, so it applies once
    /// typing pauses or ends, not on every key; see `apply_login`.
    login_pending: Option<(String, SignInField, String)>,
    /// Counts edits of the sign-in name, so only the latest pause applies.
    login_revision: u64,
    /// An account changed in Settings as it is typed (its nickname, its
    /// Reply-To), saved once typing pauses, the field is left, or the app
    /// quits: saved on every keystroke, each was a write to the cache, which
    /// a sync can hold for a while, on the interface's thread.
    account_unsaved: Option<String>,
    account_save_revision: u64,
    /// Storage use by account, once asked (None: no quota).
    quotas: HashMap<String, Option<crate::sync::transport::Quota>>,
    /// Where an IMAP account's mail is over JMAP too, where its server says
    /// (JMAPACCESS), by account.
    jmap_access: HashMap<String, String>,
    nickname_for: Option<String>,
    /// The account whose preset pictures are shown over Settings: the
    /// picker was opened from Settings, which it returns to.
    presets_for: Option<String>,
    settings_place: SettingsPlace,
    /// Settings' own window while it is popped out.
    settings_window: Option<AnyWindowHandle>,
    /// The main window, to return to from popped-out Settings.
    main_window: Option<AnyWindowHandle>,
    /// A move asked for by a composer whose subscription had no window.
    pending_place: Option<(EntityId, Placement)>,
    /// Messages being opened as new drafts (Edit as New), each once.
    opening_as_new: HashSet<String>,
    /// Any message is being delivered now; quitting waits for it.
    sending: bool,
    /// A spinner tick is pending (see `spinner`).
    spin_scheduled: bool,
    menu_anim: u64,
    /// A count refresh is running, and another was asked for meanwhile.
    counts_running: bool,
    counts_again: bool,
    /// A reload of the listed messages is running, and another was asked
    /// for meanwhile (see `reload_cached`).
    reload_running: bool,
    reload_again: bool,
    /// A check of the listed messages (`reload_if_changed`) was asked for
    /// while a reload ran.
    recheck_again: bool,
    /// Composers' address suggestions, with the list revision and your
    /// addresses they were gathered for; see `contacts`.
    contacts_cache: std::cell::RefCell<Option<ContactsCache>>,
    /// What the listed messages were built from; see `list_freshness`.
    listed: Option<views::ListKey>,
    /// Unread messages among those loaded, counted when the list changes.
    loaded_unread: usize,
    /// Bumped whenever the listed messages change; keys `thread_cache`.
    list_revision: u64,
    /// The open message's conversation: (message, list revision, rows).
    thread_cache: std::cell::RefCell<Option<ThreadRows>>,
    /// The open message's conversation as a tree of replies, by the same
    /// key as `thread_cache`.
    tree_cache: std::cell::RefCell<Option<ThreadTree>>,
    /// How many messages another message's conversation has (one a menu
    /// was opened for), by message and list revision, worked out once
    /// rather than each time the menu is drawn, without displacing the
    /// open message's `thread_cache`.
    conversation_size_cache: std::cell::RefCell<Option<(String, u64, usize)>>,
    /// What the next messages printed or saved say first, as their
    /// document's note (`tools::with_whole_conversation`).
    print_note: Option<String>,
    /// The selected messages' places in `messages` and who they are from,
    /// for the selection summary (`selection_summary`), drawn each frame.
    selection_cache: std::cell::RefCell<Option<reader::SelectionCache>>,
    /// The open reply's quoted history is shown, and every message of its
    /// conversation is listed.
    quotes_open: bool,
    thread_open: bool,
    /// The open message's patch is shown whole, not just its first lines.
    patch_open: bool,
    /// Conversations are shown as a tree of who replied to whom, indented,
    /// rather than oldest first (Settings → Reading).
    thread_tree: bool,
    /// The open HTML email without its quoted history, worked out once.
    quote_cache: std::cell::RefCell<Option<(String, Option<Rc<String>>)>>,
    /// The open message's HTML as the reader last prepared it (see
    /// `reader_body`): its key, the HTML, whether it had quotes, whether
    /// Find marked it, and how many it found.
    prepared_html: std::cell::RefCell<Option<PreparedHtml>>,
    /// The open message's HTML as its thumbnail (beside the list) shows it,
    /// by what it was made from (message, length, hidden codes): made once,
    /// and known to the HTML view by its pointer after.
    thumbnail_html: std::cell::RefCell<Option<(u64, Rc<String>)>>,
    /// The open plain email as Markdown: (message and quote state, text,
    /// whether it has quoted history).
    plain_cache: std::cell::RefCell<Option<(String, SharedString, bool)>>,
    /// The patch in the open plain email, ready to draw, by `plain_cache`'s
    /// key: `None` inside when it has none.
    patch_cache: std::cell::RefCell<Option<(String, Option<Rc<patch_view::PatchBody>>)>>,
    /// The open message's reading options, read from preferences once.
    options_cache: std::cell::RefCell<Option<(String, ReadingOptions)>>,
    _subscriptions: Vec<Subscription>,
    load_generation: u64,
    read_generation: u64,
    anim: u64,
    /// The message whose body is being fetched or decoded now.
    reading: Option<String>,
    /// Bumped only when a different message opens (its entrance animation),
    /// when details open, and when the remote-content switch flips.
    open_anim: u64,
    details_anim: u64,
    /// When the open message and its details appeared. Their entrance
    /// animations run only just after, never again when the reader is
    /// rebuilt (as at the end of a pane animation).
    open_at: Option<std::time::Instant>,
    details_at: Option<std::time::Instant>,
    /// A place in the message to show once the reader opens, as a fraction
    /// of its height (from the collapsed reader's preview).
    reveal: Option<f32>,
    /// Frames `reveal` has waited, laid out, for the message to scroll.
    reveal_waited: u16,
    /// The switch flipped last (its id), its knob's animation key and
    /// when: that switch's knob slides (`switch_track`).
    switch_id: Option<SharedString>,
    switch_anim: u64,
    switch_at: Option<std::time::Instant>,
    /// Whether the open message's details are expanded, and what was read
    /// from its original source.
    details_open: bool,
    /// The message whose sender is being checked.
    sender_checking: Option<String>,
    /// What the Original Message window shows.
    source_view: SourceView,
    /// The open subscriptions list (in place of the message list), for an
    /// account or All Accounts' id, and what it lists.
    subs_open: bool,
    subs: Vec<MailSubscription>,
    subs_loading: bool,
    subs_generation: u64,
    subs_scroll: UniformListScrollHandle,
    /// Subscribed or Unsubscribed senders.
    subs_tab: subscriptions::SubsTab,
    /// The subscription whose mail is listed, in place of the subscriptions.
    subs_sender: Option<MailSubscription>,
    /// The Reading stream is listed in place of a subscription's mail.
    subs_stream: bool,
    /// Newsletters Reading lists are left out of the Inbox.
    reading_hides_inbox: bool,
    subs_sender_loading: bool,
    /// Subscriptions whose mail is being marked or moved, by key.
    subs_busy: HashSet<String>,
    /// Server folders being deleted: (account, folder).
    deleting_folders: HashSet<(String, String)>,
    /// Accounts whose drafts are being synced with the server now.
    draft_syncs: HashSet<String>,
    /// Scheduled drafts being sent now (Send Later).
    scheduled_sending: HashSet<String>,
    /// Scheduled drafts that couldn't reach their server, and when to try
    /// them again.
    scheduled_retry: HashMap<String, std::time::Instant>,
    /// A mail merge being sent (kept in the database too), and the
    /// composer it came from while that's open.
    merge_queue: Option<crate::manage::authoring::merge::Queue>,
    merge_composer: Option<Entity<Composer>>,
    /// The date and time picker of the open dialog (Snooze).
    picker: Option<Entity<DateTimePicker>>,
    picker_subscription: Option<Subscription>,
    /// How messages are laid out to print or save (the print preview's
    /// last choices, the `print_options` preference).
    print_options: crate::manage::printing::PrintOptions,
    /// The open print preview.
    print_preview: Option<Entity<print_preview::PrintPreview>>,
    print_preview_subscription: Option<Subscription>,
    /// The attachment preview (`Modal::AttachmentPreview`), what it heard
    /// from, and the attachment it shows.
    attachment_preview: Option<Entity<attachment_preview::AttachmentPreview>>,
    attachment_preview_subscription: Option<Subscription>,
    attachment_preview_item: Option<crate::manage::attachments::Item>,
    /// Each account's snoozed messages.
    snoozed: HashMap<String, Vec<crate::manage::backend::Snoozed>>,
    /// Each account's sent mail waited on for a reply.
    follow_ups: HashMap<String, Vec<crate::manage::backend::FollowUp>>,
    /// Each account's mail as last looked through for those replies
    /// (`Backend::list_revision`), and when.
    follow_up_replies: HashMap<String, ((u64, u64), std::time::Instant)>,
    /// Replies and reminders are being looked at now.
    follow_ups_checking: bool,
    /// The list shows Waiting For: the open Sent's mail waited on.
    waiting_open: bool,
    /// Accounts whose snoozed messages are being brought back now.
    waking: HashSet<String>,
    /// When snoozed messages were last shared with other computers.
    snooze_shared: Option<std::time::Instant>,
    /// A search of the whole mailbox on the server.
    server_search: Option<later::ServerSearch>,
    /// The server's order for the open list, sorted by sender or
    /// recipient (SORT=DISPLAY, `server_extras.rs`).
    server_order: Option<server_extras::ServerOrder>,
    /// The list changed: whether the server's order is wanted is looked
    /// at as the window draws next.
    server_order_check: bool,
    /// A timer will look at the server's order again.
    server_order_wake: bool,
    /// The open list has rows not listed yet, which only the server's
    /// order can place (by subject or size).
    server_order_pending: bool,
    /// Accounts whose servers can't sort so: (account, by a name shown).
    server_order_unsupported: HashSet<(String, bool)>,
    /// The list its server keeps current (`server_extras::keep_list_live`),
    /// with a number telling its updates from an earlier one's.
    live_list: Option<(server_extras::LiveKey, u64)>,
    live_lists: u64,
    /// Lists their accounts' servers can't keep current: (account, a
    /// search rather than an order).
    live_unsupported: HashSet<(String, bool)>,
    /// Server-side filters by account, as loaded in Settings.
    filters: HashMap<String, filters::FiltersUi>,
    filter_inputs: filters::FilterInputs,
    /// Pinned and muted mail, saved searches, blocked senders, rules and
    /// layout (`manage::organize`), and Settings' fields for them.
    org: crate::manage::organize::Organizing,
    org_ui: organize::OrgUi,
    /// The junk filter's settings, and Settings' state for it.
    junk: junk::JunkUi,
    /// Labels' colors (`manage::label_colors`), and Settings' state for them.
    labels: crate::manage::label_colors::LabelColors,
    label_ui: label_colors::LabelUi,
    /// Settings' search field, what it finds and the setting it opened.
    settings_find: settings_search::Finding,
    /// Archiving by date and folder cleanup, and Settings' state for them.
    retention: retention::RetentionUi,
    /// Settings → Storage's report and choices.
    storage_ui: storage::StorageUi,
    /// What folders keep for reading offline, and Settings' state for it.
    offline: offline_policy::OfflineUi,
    /// Server folders being moved or subscribed to, and Settings' list of
    /// subscriptions (`remote_folders`).
    remote_folder_ui: remote_folders::RemoteFolderUi,
    /// VIPs, the Screener and when new mail is announced
    /// (`manage::inbox_control`), Settings' fields for them, how the
    /// inbox is looked at, and how much of it waits in the Screener.
    control: crate::manage::inbox_control::InboxControl,
    control_ui: inbox_control::ControlUi,
    /// What each toolbar shows, in order (`manage::toolbar`).
    toolbars: crate::manage::toolbar::Toolbars,
    lens: inbox_control::Lens,
    screened_waiting: usize,
    /// How much of the inbox waits for its delivery (`manage::delivery`),
    /// and where delivery held mail from when last looked: when that
    /// moves, mail was delivered (`delivery_tick`).
    held_waiting: usize,
    delivery_from: Option<i64>,
    /// Workspaces (`manage::workspaces`), the one the window shows, and
    /// Settings' fields for them.
    workspaces: crate::manage::workspaces::Workspaces,
    ws_ui: workspaces::WorkspaceUi,
    /// The inbox's categories: the tab shown, how mail is sorted into
    /// them, and each tab's unread count (`manage::categories`).
    sorting: categories::Sorting,
    /// Settings → Keyboard Shortcuts' recording.
    keys_ui: shortcuts::KeysUi,
    /// Rows standing for a conversation, by message index: how many
    /// messages it holds (Group by Conversation).
    thread_counts: HashMap<usize, usize>,
    /// The list's conversation index, kept while the list and the
    /// conversations split or merged by hand stay as they are
    /// (`organize_rows`): its list's revision, those overrides, the index.
    conversation_index: Option<(
        u64,
        crate::manage::threading::ThreadOverrides,
        thread::ConversationIndex,
    )>,
    /// Where each listed row sits in its conversation's tree (by message
    /// index), with conversations shown as trees.
    list_tree: HashMap<usize, thread::ListTree>,
    /// The conversations opened as trees in the list: a message of each.
    open_threads: thread::OpenThreads,
    /// Find in Message.
    find: tools::Find,
    /// Attached images shown in the reader: (message, attachment index).
    image_previews: HashMap<(String, usize), Arc<gpui::Image>>,
    /// The voice note loaded in the reader, and whether its player is
    /// being drawn again as it plays (`voice_notes.rs`).
    voice_note: Option<voice_notes::VoiceNote>,
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    voice_note_ticking: bool,
    /// Messages found in the local full-text index for a search: (query,
    /// ids), or the query being looked up.
    body_matches: Option<(String, Option<Arc<crate::manage::search::TextHits>>)>,
    /// Servers asked for a search's words, for mail whose text isn't here:
    /// (query, whether they're still being asked).
    undownloaded_search: Option<(String, bool)>,
    /// The full-text index is being completed (`index_texts`), and was
    /// asked to go through again once done.
    indexing: bool,
    index_again: bool,
    /// Search All Mail on This Computer's results are shown, and where
    /// they were opened from.
    local_results: Option<organize::LocalResults>,
    /// Unread mail in each virtual folder of unread mail, by the folders
    /// it looks in (`virtual_folders::count_unread`).
    virtual_unread: HashMap<Vec<crate::manage::organize::FolderRef>, usize>,
    /// A virtual folder's folders, while its results are listed: the list
    /// is built from them alone, its accounts are theirs, and Refresh
    /// fetches them (`open_mailbox_within`).
    within: Option<Arc<[crate::manage::organize::FolderRef]>>,
    /// Apply Rules Now is running.
    applying_rules: bool,
    /// Settings → Composing: the mailbox whose signature is edited (None:
    /// every mailbox's), and the template being named.
    templates: templates::TemplatesUi,
    /// Settings → Composing → Recipient rules' form.
    recipient_rules: recipient_rules::RulesUi,
    /// Settings → Composing → Large attachments: the cloud storage's fields.
    cloud: cloud_settings::CloudUi,
    /// Settings → Backup & Sync.
    migration: migration::MigrationUi,
    /// The app lock: whether Picacho is locked, its screen and Settings.
    lock: applock::LockUi,
    /// Settings → Network: the proxy's fields and choices.
    network: network::NetworkUi,
    /// Settings → Developer → Config: a field for each value.
    configuration: developer::ConfigUi,
    /// Settings → Developer: the logs read, the phone preview's fields.
    developer: diagnostics::DevUi,
    /// Settings → Developer → Sync Diagnostics: the reports read, the checks run.
    diag: account_diagnostics::DiagUi,
    dav_ui: dav_server::DavUi,
    pim_move: pim_move::MoveUi,
    mail_move: mail_move::MailMoveUi,
    /// Settings → Network: certificate authorities and server exceptions.
    certificates: certificates::CertificatesUi,
    /// Calendar or Contacts shown in place of the list and reader.
    app_view: Option<calendar_views::AppView>,
    /// The calendar's view (agenda or grids) and custom repeat form.
    cal: calendar_views::CalViews,
    /// The attachment browser's state (`attachments.rs`).
    library: attachments::Library,
    /// Local Folders: mail kept on this computer apart from any account
    /// (`local_folders.rs`).
    local_view: local_folders::LocalView,
    /// The extensions installed and allowed, as last read (`extensions.rs`).
    ext_view: extensions::ExtView,
    /// The reader's contact panel (`contact_panel.rs`).
    contact_panel: contact_panel::ContactPanel,
    /// Companies and Keep in Touch (`relationships.rs`).
    crm: relationships::Crm,
    /// Where the contact, task and event editors are shown
    /// (`item_editors.rs`).
    item_editors: item_editors::ItemEditors,
    /// The command palette (`palette.rs`).
    palette: palette::Palette,
    /// What each account's server says about itself (METADATA).
    server_notes: HashMap<String, crate::manage::backend::ServerNotes>,
    /// JMAP accounts shared with each account's sign-in, as last looked
    /// up: (id at the server, name), or why they couldn't be. Absent while
    /// looking (`shared_looking`) or before.
    jmap_shared: HashMap<String, Result<Vec<(String, String)>, String>>,
    shared_looking: HashSet<String>,
    /// Watchers (IDLE, NOTIFY) send their account's id and the mailbox
    /// here when the server reports a change.
    pushed: futures::channel::mpsc::UnboundedSender<(String, Mailbox)>,
    /// When each account's drafts were last synced.
    draft_synced: HashMap<String, std::time::Instant>,
    /// The name in the new label dialog.
    label_input: Entity<InputState>,
    /// The Redirect dialog, and redirects waiting out their Undo delay.
    redirect: redirect::RedirectDialog,
    /// The Send Patches dialog.
    patch_series: patch_series::PatchSeriesDialog,
    /// Ask Your Inbox: the question, its answer, the model server's
    /// settings.
    ask_inbox: ask_inbox::AskInbox,
    /// The Sharing dialog of a server folder.
    mailbox_acl: mailbox_sharing::AclDialog,
    /// The server folder being named in the sidebar: (account, edit).
    folder_edit: Option<(String, FolderEdit)>,
    /// A server folder change being made: (account, edit, its new name).
    folder_saving: Option<(String, FolderEdit, String)>,
    /// Where the sender's mail list was scrolled when a message opened over
    /// it, put back when the message closes.
    subs_return: Cell<Option<Point<Pixels>>>,
    /// Subscriptions being, or already, unsubscribed from.
    unsubscribing: HashSet<String>,
    unsubscribed: HashSet<String>,
    details: Option<MessageInfo>,
    original_scroll: UniformListScrollHandle,
    list_scroll: UniformListScrollHandle,
    /// The table view's sideways scroll, when its columns are wider than
    /// the list (`list_table`).
    table_scroll: ScrollHandle,
    reader_scroll: ScrollHandle,
    /// Boxes that scroll inside a scrolling page (`scroll_box`).
    scroll_boxes: ScrollBoxes,
    /// Renders left that scroll the reader to its end (see `scroll_reader_to_end`).
    reader_to_end: std::cell::Cell<u8>,
    reading_defaults: ReadingOptions,
    /// Senders whose mail loads remote content without asking.
    remote_senders: crate::manage::reading::RemoteSenders,
    /// Settings → Reading's field for adding one.
    remote_sender_input: LazyInput,
    /// Sites whose content never loads in mail (Settings → Reading).
    tracker_list: crate::manage::spy_pixels::TrackerList,
    /// Settings → Reading's field for adding one.
    tracker_input: LazyInput,
    /// The tracker policy for the list and the accounts' addresses, and
    /// what it was made from (see `tracker_policy`).
    tracker_policy:
        std::cell::RefCell<Option<(u64, Arc<crate::manage::spy_pixels::TrackerPolicy>)>>,
    /// Settings → Accounts: the password of the client certificate about
    /// to be chosen.
    client_cert_password: LazyInput,
    html_view: Entity<HtmlView>,
    settings_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    rail_scroll: ScrollHandle,
    onboarding_scroll: ScrollHandle,
    modal_scroll: ScrollHandle,
    /// Pinal Mail's password (or recovery key) prompt for encrypted mail.
    unlock_input: Entity<InputState>,
    /// Pinal accounts whose mail is encrypted, and those not unlocked here yet.
    encrypted: HashSet<String>,
    locked: HashSet<String>,
    unlocking: HashSet<String>,
    unlock_errors: HashMap<String, String>,
    /// Alias forwarding services and their aliases.
    forwarding: Vec<ForwardingAccount>,
    /// All Accounts is listed when there are several accounts.
    all_mail: bool,
    /// Links in mail lose their tracking parameters and redirect wrappers.
    clean_links: bool,
    /// The system's proxy is said to refuse requests to the local network
    /// (Settings → Reading; see `public_net::PROXY_PREFERENCE`).
    proxy_blocks_local: bool,
    /// Opening links from email: the phone's warning, trusted sites, the
    /// desktop's hovered address (see `links`).
    links: links::LinkSafety,
    /// Senders who could pass for someone else: the warnings' switch,
    /// trusted senders, and who the person knows (see `impersonation`).
    sender_checks: impersonation::SenderChecks,
    /// Picacho keeps checking mail once its windows close (Settings →
    /// General; on Android, its mail service), and shows its tray icon while
    /// a window is open too.
    background: bool,
    tray_icon: bool,
    /// The unread count shows on the app icon (Settings → General; see
    /// `badge`).
    app_badge: bool,
    /// Picacho starts in the background when the person signs in (desktop).
    start_in_background: bool,
    /// Instant notifications through a self-hosted push relay (iOS;
    /// Settings → General, see `apns_push`; Windows and macOS,
    /// `relay_push`) or the desktop's UnifiedPush distributor (Linux and the
    /// BSDs, `unified_push`).
    #[cfg(any(
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd",
        target_os = "windows",
        target_os = "macos"
    ))]
    instant_notifications: bool,
    /// Its window closed and the background monitor checks mail now (see
    /// `retire`).
    retired: bool,
    /// Picacho is closing (quitting, or its window going while it keeps
    /// running in the background): the window is covered, saying so, until
    /// it's gone. See `begin_closing`.
    closing: Option<Closing>,
    /// Translating mail (Settings → Translation) and each message's
    /// translation.
    translating: translate::Translating,
    /// Summarizing mail (Settings → Local AI → Summaries) and each
    /// message's summary.
    summarizing: summarize::Summarizing,
    /// Searching mail by meaning (Settings → Local AI → Search by meaning).
    semantic: semantic::Semantic,
    /// Writing help in the composer (Settings → Local AI → Writing help).
    writing: compose_assist::WritingHelp,
    /// The daily digests kept, and those being built (`digest.rs`).
    digests: digest::Digests,
    /// What is read aloud, and the player reading it (`read_aloud.rs`).
    read_aloud: read_aloud::ReadAloud,
    /// Local AI and its sign-in code hiding (Settings → Local AI).
    local_ai: bool,
    hide_codes: bool,
    /// The sign-in code model, loaded while codes are hidden.
    otp: Option<Arc<crate::manage::local_ai::otp::Detector>>,
    /// Codes found per message, with the lengths of the subject and text
    /// they were found in.
    otp_found: std::cell::RefCell<HashMap<String, ai::Found>>,
    /// Messages whose codes were shown on request.
    codes_shown: HashSet<String>,
    /// A model downloading, and why the last download or load failed.
    model_busy: bool,
    model_error: Option<String>,
    /// Bytes of the model downloaded so far.
    model_progress: Arc<std::sync::atomic::AtomicU64>,
    /// The model whose deletion is being confirmed over Settings.
    model_confirm: Option<String>,
    /// Typed dates and times are read (Settings → Local AI), with the date
    /// and time model once loaded; its download, as the sign-in code
    /// model's above.
    understand_dates: bool,
    when: Option<Rc<crate::manage::local_ai::when::Parser>>,
    when_busy: bool,
    /// What each date field's text was last read as (`when_hint`).
    when_hints: std::cell::RefCell<HashMap<&'static str, WhenHint>>,
    when_error: Option<String>,
    when_progress: Arc<std::sync::atomic::AtomicU64>,
    /// Tracking numbers found in mail are confirmed by the tracking number
    /// model (Settings → Local AI), once loaded; its download, as the
    /// sign-in code model's above.
    find_parcels: bool,
    /// Pictures and scanned PDFs are read with OCR for the search index
    /// (Settings → Local AI → Text in pictures; `manage::ocr`).
    attachment_ocr: bool,
    parcel_model: Option<Arc<crate::manage::local_ai::parcel::Confirmer>>,
    parcel_busy: bool,
    parcel_error: Option<String>,
    parcel_progress: Arc<std::sync::atomic::AtomicU64>,
    /// Parcels found per message for the reader, by the lengths of the
    /// subject and text they were found in and whether the model was used.
    parcels_found: std::cell::RefCell<summary::Found>,
    /// Replies are suggested under received mail (Settings → Local AI),
    /// with the reply model once loaded; its download, as the sign-in code
    /// model's above.
    suggest_replies: bool,
    reply_model: Option<Arc<crate::manage::local_ai::replies::Suggester>>,
    replies_busy: bool,
    replies_error: Option<String>,
    replies_progress: Arc<std::sync::atomic::AtomicU64>,
    /// The suggested replies chosen and turned away, and its revision (the
    /// suggestions found per message are for one revision).
    reply_history: crate::manage::local_ai::replies::History,
    reply_history_rev: u64,
    replies_found: std::cell::RefCell<ai::Suggested>,
    /// The open Summary (in place of the list and reader) of the open
    /// account, and the parcels it lists.
    summary_open: bool,
    summary: Vec<crate::manage::parcels::Tracked>,
    summary_loading: bool,
    summary_generation: u64,
    /// The Summary's parcels whose history is shown, by key.
    summary_expanded: HashSet<String>,
    /// The Summary pages' lists (Packages, Receipts): their scroll and
    /// measured rows, and the key they were measured for (see `summary_list`).
    summary_lists: std::cell::RefCell<HashMap<&'static str, (ListState, u64)>>,
    /// The rows a Summary page's list shows this frame, made once as the
    /// page is drawn for each row it builds: parcels as (index in `summary`,
    /// only in its emails), receipts as (index in `receipts`, only in its
    /// emails), with each month's heading as `usize::MAX`.
    summary_rows: std::cell::RefCell<Rc<Vec<(usize, bool)>>>,
    /// The Summary shows its Packages page (every parcel) rather than its
    /// widgets.
    summary_packages: bool,
    /// The Packages page lists hidden parcels too.
    summary_show_hidden: bool,
    /// The Summary parcel whose name or sender is being edited, by key,
    /// and its field.
    parcel_editing: Option<(String, ParcelField)>,
    parcel_input: Entity<InputState>,
    /// The Packages page's search field, and whether it is open.
    parcel_search: Entity<InputState>,
    summary_search: bool,
    /// The text of the Summary packages' and receipts' emails, lowercase, by
    /// message id, for searching what they say; read when a search opens,
    /// and let go when the Summary closes. An email that couldn't be read
    /// is kept empty, so it isn't asked for again.
    parcel_texts: HashMap<String, String>,
    /// The last Packages and Receipts searches' results, as positions in
    /// their lists with whether only the emails matched, by what they were
    /// worked out from (see `search_key`): searching every parcel and its
    /// emails' text again on every frame made typing slow.
    search_cache: std::cell::RefCell<HashMap<&'static str, (u64, SearchFound)>>,
    /// Reading `parcel_texts`; and which reading may still be heard.
    parcel_texts_loading: bool,
    parcel_texts_generation: u64,
    /// Which mail has a code, tells of a package or is a receipt, for the
    /// search's `has:otp`, `has:package-update` and `has:receipt`; worked
    /// out when a search first asks, and again once mail changed. What it
    /// was worked out for (accounts, their list revisions, the parcel
    /// model), and whether it is being.
    mail_kinds: Option<Arc<crate::manage::mail_kinds::Kinds>>,
    mail_kinds_read: Option<MailKindsRead>,
    mail_kinds_loading: bool,
    /// Shipping mail known only by its headers being downloaded for the
    /// Summary: how many so far, of how many; and the ids tried already
    /// (each only once, whether or not it downloaded).
    summary_downloads: Option<(usize, usize)>,
    summary_tried: HashSet<String>,
    /// Set to stop those downloads (the Summary closed).
    summary_cancel: Arc<std::sync::atomic::AtomicBool>,
    /// What the Summary last read: its id, the list revisions of its
    /// accounts, and whether with the model; reading again is skipped while
    /// they are the same.
    summary_read: Option<(String, Vec<u64>, bool)>,
    /// A look asked for while one ran, to run after it.
    summary_again: bool,
    /// A batch of shipping mail is downloading.
    summary_fetching: bool,
    /// How many emails the last look went through.
    summary_scanned: usize,
    /// The receipts the Summary lists, newest first; and how many emails
    /// were looked through for them.
    receipts: Vec<crate::manage::receipts::Listed>,
    receipts_scanned: usize,
    /// The Summary shows its Receipts page (every receipt) rather than its
    /// widgets.
    summary_receipts: bool,
    /// The Summary shows its Daily digest page rather than its widgets.
    summary_digest: bool,
    /// What the Summary's overview shows beside the parcels and receipts:
    /// the Inbox's activity and the calendar's next events.
    summary_overview: overview::Overview,
    /// The Receipts page lists hidden receipts too.
    receipts_show_hidden: bool,
    /// The Receipts page's search field, and whether it is open.
    receipt_search: Entity<InputState>,
    receipts_search: bool,
    /// The trips the Summary lists, soonest first; and how many emails were
    /// looked through for them.
    trips: Vec<crate::manage::trips::Trip>,
    trips_scanned: usize,
    /// The Summary shows its Trips page (every trip) rather than its widgets.
    summary_trips: bool,
    /// The Trips page lists hidden trips too; and how many more past trips
    /// than its first few it shows.
    trips_show_hidden: bool,
    trips_past_shown: usize,
    /// A calendar takes new events (Add to Calendar adds to it, rather than
    /// saving a calendar file), as of the Summary's last look.
    trips_calendar: bool,
    /// The UIDs of the calendar's events made from bookings
    /// (`trips::calendar::uid`): which are in the calendar already.
    trips_in_calendar: HashSet<String>,
    /// Why the last download of shipping mail stopped.
    summary_error: Option<String>,
    /// Reverse addresses that write as an alias, to show which alias sent
    /// mail went out as (see `fwd::routes`).
    alias_routes: HashMap<String, String>,
    /// The contacts SimpleLogin reverse aliases stand for, shown in their
    /// place on mail of a mailbox kept to its aliases (see
    /// `fwd::reverse_contacts`).
    reverse_contacts: Arc<HashMap<String, String>>,
    /// Aliases whose contacts were fetched this session to name the
    /// reverse aliases on mail being read.
    contacts_fetched: HashSet<String>,
    /// The Contacts list's pictures, avatar-sized (`contacts::ContactPhotos`),
    /// filled in as the list is drawn.
    contact_photos: std::cell::RefCell<contacts::ContactPhotos>,
    /// Every contacts source's cards as the Contacts view last read them,
    /// with the store's preference revision then: read again only once a
    /// preference changed, not each frame. Let go with `contact_photos`.
    contact_cards: std::cell::RefCell<Option<(u64, contacts::SourcedCards)>>,
    /// The open message the reader looked at (invitations, delivery
    /// reports, its server thread) before its text came: not looked at
    /// again each frame until it does.
    reader_asked_unloaded: std::cell::RefCell<Option<String>>,
    /// What the open view lists: its mailboxes and address filters.
    scope: fwd::Scope,
    /// Forwarding settings' add form, and the work running there.
    fwd_service: ForwardingService,
    /// For Proton's aliases, the Proton account picked; `None` is the first.
    fwd_proton: Option<String>,
    /// Proton Pass's extra password, for an account that protects Pass
    /// with one; cleared once sent.
    fwd_pass_password: Entity<InputState>,
    /// The Proton account a Proton Pass sign-in in progress is for, in a
    /// build with a Pass registration. It takes the same steps as Proton
    /// Mail's (`proton_login.rs`, sharing its fields and `proton_stage`).
    fwd_pass_login: Option<String>,
    /// Pass's extra password, taken from its field when the sign-in began,
    /// until the aliases are listed with it.
    fwd_pending_extra: zeroize::Zeroizing<String>,
    /// The Proton service a Proton Pass sign-in again is for (its dialog).
    fwd_pass_again: Option<String>,
    /// Proton services whose Pass session Proton ended (or never had), to
    /// sign in to Pass again.
    fwd_pass_expired: HashSet<String>,
    fwd_key: Entity<InputState>,
    fwd_server: LazyInput,
    fwd_note: Entity<InputState>,
    /// Narrows a service's aliases.
    fwd_search: Entity<InputState>,
    fwd_busy: HashSet<String>,
    fwd_error: Option<String>,
    /// Contacts settings' CardDAV form, and whether its work is running.
    contacts_url: LazyInput,
    contacts_user: LazyInput,
    /// As `calendar_client_id`, for the CardDAV server.
    contacts_client_id: LazyInput,
    /// A directory set up in Contacts settings signs in with Kerberos.
    contacts_kerberos: bool,
    contacts_password: Entity<InputState>,
    contacts_busy: bool,
    /// The contacts server's address books, once listed: (href, name,
    /// writable).
    address_books: Option<Vec<(String, String, bool)>>,
    /// The contacts server's storage (used, left), once asked (RFC 4331).
    contacts_quota: Option<(u64, u64)>,
    /// People kept twice, as last looked for: each set with the card the
    /// others would merge into first.
    contact_duplicates: Option<Vec<Vec<crate::sync::carddav::Card>>>,
    /// The calendar server's storage (used, left), once asked.
    calendar_quota: Option<(u64, u64)>,
    /// What each account's Settings page asked its server for, and the
    /// fields for the filter on Junk and relayed domains.
    account_extras: HashMap<String, server_extras::AccountExtras>,
    /// Proton's settings pages, its reader lines, and Tuta's shared
    /// mailboxes.
    proton_ui: proton_settings::ProtonUi,
    security_ui: proton_security::SecurityUi,
    drive_ui: proton_drive::DriveUi,
    pass_ui: proton_pass::PassUi,
    tuta_calendars: tuta_calendars::TutaCalendarsUi,
    dav_calendars: dav_calendars::DavCalendarsUi,
    /// When invitations on CalDAV and CardDAV servers were last looked
    /// for (`dav_invitations_tick`).
    dav_invitations_asked: Option<std::time::Instant>,
    tuta_ui: tuta_settings::TutaSettingsUi,
    tuta_security: tuta_security::TutaSecurityUi,
    tuta_templates: tuta_templates::TutaTemplatesUi,
    junk_filter_input: LazyInput,
    relay_domains_input: LazyInput,
    /// A storage limit to set on the server, in MB (SETQUOTA).
    storage_limit_input: LazyInput,
    /// Messages' notes (ANNOTATE), by message id; the one being edited,
    /// and its field.
    message_notes: HashMap<String, server_extras::NoteState>,
    note_editing: Option<String>,
    message_note_input: Entity<TextareaState>,
    /// A reply to a password-protected message (Proton's or Tuta's), in
    /// the reader's banner for it.
    eo_reply: Entity<TextareaState>,
    /// Team inboxes: their folders, the open conversation's notes and who
    /// is replying, and the replies open here (`team`).
    team: team::Team,
    /// The keys of each account's notes on messages, for the list's rows
    /// (`has_message_note`): read once, until notes change.
    note_keys: std::cell::RefCell<HashMap<String, HashSet<String>>>,
    /// The calendar or address book whose sharing is open, and its search.
    sharing: Option<sharing::Sharing>,
    share_search: LazyInput,
    /// The working hours' days as changed here (Monday first), until
    /// saved; their times as written.
    working_days: Option<[bool; 7]>,
    working_from: LazyInput,
    working_until: LazyInput,
    contacts_error: Option<String>,
    /// Contacts settings: the contact being added or edited (its UID; empty
    /// for a new one), its form, and the list's filter.
    contact_editing: Option<String>,
    contact_name: LazyInput,
    contact_emails: multi_input::MultiInput,
    contact_phones: multi_input::MultiInput,
    contact_org: LazyInput,
    contact_note: LazyInput,
    /// The contact's postal addresses (one a line), birthday and members
    /// (a group's, by name or address).
    contact_addresses: multi_input::MultiInput,
    contact_birthday: LazyInput,
    /// The contact's job title, nicknames, web and chat addresses, and
    /// anniversary (RFC 6350 TITLE, NICKNAME, URL/IMPP, ANNIVERSARY).
    contact_title: LazyInput,
    contact_nicknames: multi_input::MultiInput,
    contact_links: multi_input::MultiInput,
    contact_anniversary: LazyInput,
    contact_members: multi_input::MultiInput,
    /// The contact's pronouns, grammatical gender and language (RFC 9554),
    /// social profiles ("service: profile", separated by commas), birth and death
    /// places and date of death (RFC 6474), and contact addresses that
    /// reach them without naming them (CONTACT-URI, RFC 8605).
    contact_pronouns: multi_input::MultiInput,
    contact_gender: LazyInput,
    contact_language: LazyInput,
    contact_social: multi_input::MultiInput,
    contact_birth_place: LazyInput,
    contact_death_place: LazyInput,
    contact_death_date: LazyInput,
    contact_uris: multi_input::MultiInput,
    /// The contact's further properties: role, gender, position, time
    /// zone, logo, sound, names in other languages, tags, languages, keys,
    /// calendars, expertise, hobbies, interests and directories.
    contact_extras: contact_fields::ContactExtras,
    contact_filter: Entity<InputState>,
    /// Encryption settings: the passphrase of a key being imported.
    key_passphrase: LazyInput,
    /// Security keys: the PIN field, the PKCS#11 module field, and what
    /// Settings and the reader show of them.
    hw_pin: LazyInput,
    hw_module: LazyInput,
    hw: security_keys::SecurityKeys,
    key_error: Option<String>,
    /// Encryption settings: the address to look a key up for.
    key_lookup: LazyInput,
    /// Encryption settings: the address whose Autocrypt state to reset.
    autocrypt_reset: LazyInput,
    key_busy: bool,
    /// The key whose fingerprint check is open, and the fingerprint given.
    key_checking: Option<String>,
    key_check_input: LazyInput,
    /// How long new and renewed OpenPGP keys last.
    key_expiry: encryption::KeyExpiry,
    /// The OpenPGP version of new keys (v4 by default).
    key_version: crate::manage::openpgp::KeyVersion,
    /// Invitations found in messages, by message id (None: none found, or
    /// still looking).
    invitations: HashMap<String, Option<calendar::Invitation>>,
    /// Delivery reports (DSN) read from downloaded messages, by message id
    /// (None: not a report).
    delivery_reports: HashMap<String, Option<crate::sync::dsn::DeliveryReport>>,
    /// SMTP TLS reports (TLS-RPT, RFC 8460) read the same way.
    tls_reports: HashMap<String, crate::sync::tls_rpt::TlsReport>,
    /// DMARC aggregate reports (RFC 7489) read the same way.
    dmarc_reports: HashMap<String, crate::sync::dmarc_report::DmarcReport>,
    /// The message whose invitation is being answered.
    invitation_busy: Option<String>,
    /// The invitation (its message) whose propose-a-time form is open.
    proposing: Option<String>,
    /// Calendar settings: the CalDAV form, the event editor (the UID being
    /// edited; empty for a new event), and its work.
    calendar_url: LazyInput,
    calendar_user: LazyInput,
    /// The client id a CalDAV server's sign-in service gave for Picacho,
    /// for Sign In with Browser where it registers no apps; empty to register.
    calendar_client_id: LazyInput,
    calendar_password: Entity<InputState>,
    /// A calendar feed to subscribe to (`webcal://`, `.ics`), and how often
    /// it's to be read again (minutes).
    calendar_feed_url: Entity<InputState>,
    feed_interval: u32,
    calendar_busy: bool,
    calendar_error: Option<String>,
    event_editing: Option<String>,
    /// The repeat of a repeating event opened for editing (its original
    /// start), whether a change is for every repeat, and how it repeats.
    event_occurrence: Option<i64>,
    event_all_repeats: bool,
    /// The event editor's Proton Meet link: wanted (made on saving where
    /// the event has none yet), or not.
    event_proton_meet: bool,
    /// Whether the event being edited may have one (`offer_proton_meet`).
    event_meet_offered: bool,
    event_repeat: calendar::Repeat,
    event_title: LazyInput,
    event_start: LazyInput,
    event_end: LazyInput,
    event_location: LazyInput,
    event_notes: Entity<TextareaState>,
    event_guests: multi_input::MultiInput,
    /// The event editor's further details (`event_fields.rs`).
    event_extras: event_fields::EventExtras,
    /// Calendar and Contacts settings: a name for a new calendar, address
    /// book or task, what the free/busy lookup found, and messages a JMAP
    /// server holds to send later (account id, and what it holds).
    collection_name: LazyInput,
    /// The task editor: the UID of the task open in it, and its fields.
    task_editing: Option<String>,
    /// The Tasks view (`tasks.rs`).
    tasks: tasks::TasksView,
    /// The Notes view (`notes.rs`).
    notes: notes::NotesView,
    /// Search Everything (`everywhere.rs`).
    everywhere: everywhere::EverywhereView,
    task_title: LazyInput,
    task_due: LazyInput,
    task_notes: Entity<TextareaState>,
    /// The event editor's reminder: seconds before the start, if any.
    event_alarm: Option<i64>,
    /// The event editor's Show As (`Event::shows_busy` when it opened).
    event_busy: bool,
    /// The event editor's travel time (`Event::travel_time` when it opened).
    event_travel: Option<i64>,
    /// The event editor's dealings with the event's server: its lock, and
    /// the calendars it's in (`event_server.rs`).
    event_server: event_server::ItemServer,
    /// The same for the task, contact and note editors.
    task_server: event_server::ItemServer,
    contact_server: event_server::ItemServer,
    note_server: event_server::ItemServer,
    /// The event editor's Find a Time grid, while it's open.
    free_busy: Option<find_time::FindTime>,
    /// Meeting polls and booking links, as last read (`meetings.rs`).
    meetings: meetings::MeetingsUi,
    /// The Proton calendar whose public links are open (`public_links.rs`).
    public_links: public_links::PublicLinksUi,
    held: Option<(String, Vec<crate::manage::backend::HeldSubmission>)>,
    /// A JMAP account's identities on its server, as last loaded.
    server_identities: Option<jmap_extras::ServerIdentities>,
    /// The server identity open in its editor, with the editor's fields.
    server_identity_editor: Option<jmap_extras::IdentityEditor>,
    /// Conversations already completed from their servers (thread ids,
    /// `complete_server_thread`).
    threads_completed: std::collections::HashSet<String>,
    /// Messages brought in only to complete a conversation (other
    /// mailboxes'): shown in the conversation, not in the list.
    thread_extras: HashSet<String>,
    /// JMAP accounts' Thread and EmailSubmission states, to ask what
    /// changed since (account id → state; empty while being read).
    thread_states: HashMap<String, String>,
    delivery_states: HashMap<String, String>,
    /// Attached messages previewed: (message id, attachment index) → text.
    attached_previews: Rc<HashMap<(String, usize), String>>,
    /// What the JMAP server said became of a sent message: id → text.
    deliveries: HashMap<String, String>,
    /// Whether messages (by id, and envelope id for a delivery report)
    /// were sent with tracking, as last asked while drawing (`None` while
    /// being asked).
    trackable: std::cell::RefCell<HashMap<(String, String), Option<bool>>>,
    event_zone: Entity<InputState>,
    /// The zone the editor's times were read in, while saving.
    event_zone_chosen: Option<chrono_tz::Tz>,
    /// An alias waiting for its delete to be confirmed.
    fwd_confirm: Option<String>,
    /// The service whose new alias form is open.
    fwd_creating: Option<String>,
    /// The new alias form: its prefix, the domains each service offers (or
    /// why they could not be listed), the chosen domain's suffix, how a
    /// random prefix is made, and the mailbox the alias forwards to.
    fwd_prefix: Entity<InputState>,
    fwd_options: HashMap<String, Result<fwd::AliasOptions, String>>,
    fwd_domain: Option<String>,
    fwd_format: Option<fwd::AliasFormat>,
    fwd_mailbox: Option<String>,
    /// The alias whose description or display name is being edited:
    /// (service, alias, which), and the field it is edited in.
    fwd_editing: Option<(String, String, forwarding::AliasField)>,
    fwd_description: Entity<InputState>,
    /// A new alias form asked for by a composer whose subscription had no window.
    pending_new_alias: Option<(String, String)>,
    /// Settings → Local AI asked for by such a composer (writing help's
    /// model to download).
    pending_assist_settings: bool,
    /// When each service's aliases were last fetched.
    fwd_refreshed: HashMap<String, std::time::Instant>,
    /// The alias ("service:alias") whose reverse aliases are shown, and
    /// each alias's as last fetched (or why they could not be), ready to
    /// list. The panel's search and new-contact fields.
    fwd_reverse: Option<String>,
    fwd_contacts: HashMap<String, Result<forwarding::Contacts, String>>,
    fwd_contact_search: Entity<InputState>,
    fwd_contact_new: Entity<InputState>,
    /// The reverse aliases subpage's own scroll, so Forwarding settings'
    /// stays where it was underneath.
    fwd_reverse_scroll: ScrollHandle,
    /// The page of each service's aliases shown, and of the open reverse aliases.
    fwd_pages: HashMap<String, usize>,
    fwd_contact_page: usize,
    /// Forwarding services whose details are open in the list.
    fwd_open: HashSet<String>,
    fwd_adding: bool,
    /// The touch presentation's own state; `mobile.on` picks it.
    mobile: mobile::Mobile,
    /// A tapped notification's message, opened once the mailbox listing
    /// with this `load_generation` has it (see `open_notified`): it may
    /// only just have arrived, not yet synced. Until the `Instant`.
    open_listed: Option<(u64, String, std::time::Instant)>,
    /// The window's tabs: mailboxes and searches kept open (`tabs.rs`).
    tabs: tabs::Tabs,
}
fn input(placeholder: &str, masked: bool, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    reworded(cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(placeholder.to_owned())
            .masked(masked)
    }))
}

/// Words a text field's placeholder again in the language now shown,
/// saying whether the field still exists.
type Reword = Box<dyn Fn(&mut Window, &mut App) -> bool>;

/// Whether a field is still there (without a window, unlike `Reword`).
type Alive = Box<dyn Fn() -> bool>;

thread_local! {
    /// Each text field's `Reword` (`reword_placeholders`).
    static PLACEHOLDERS: std::cell::RefCell<Vec<(Alive, Reword)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Keeps `reword` for a field, `alive` while it is there. Fields made and
/// dropped again and again (a form's rows) are forgotten as more come,
/// not only when the language changes.
fn keep_reword(alive: Alive, reword: Reword) {
    PLACEHOLDERS.with_borrow_mut(|all| {
        if all.len() >= 256 && all.len().is_power_of_two() {
            all.retain(|(alive, _)| alive());
        }
        all.push((alive, reword));
    });
}

/// `field`, with its placeholder worded again when the language changes.
fn reworded(field: Entity<InputState>) -> Entity<InputState> {
    let weak = field.downgrade();
    let alive = weak.clone();
    keep_reword(
        Box::new(move || alive.upgrade().is_some()),
        Box::new(move |window, cx| {
            weak.update(cx, |s, cx| {
                if let Some(text) = crate::i18n::reword(s.presentation().placeholder()) {
                    s.set_placeholder(text, window, cx);
                }
            })
            .is_ok()
        }),
    );
    field
}

/// `reworded`, for a multi-line field.
fn reworded_area(field: Entity<TextareaState>) -> Entity<TextareaState> {
    let weak = field.downgrade();
    let alive = weak.clone();
    keep_reword(
        Box::new(move || alive.upgrade().is_some()),
        Box::new(move |window, cx| {
            weak.update(cx, |s, cx| {
                if let Some(text) = crate::i18n::reword(s.presentation().placeholder()) {
                    s.set_placeholder(text, window, cx);
                }
            })
            .is_ok()
        }),
    );
    field
}

/// Words every text field's placeholder in the language now shown, and
/// forgets the fields that are gone.
fn reword_placeholders(window: &mut Window, cx: &mut App) {
    let all = PLACEHOLDERS.take();
    let kept: Vec<_> = all
        .into_iter()
        .filter(|(_, reword)| reword(window, cx))
        .collect();
    PLACEHOLDERS.with_borrow_mut(|all| all.extend(kept));
}
/// Sets a field's text from code and reports it as a change, as a person's
/// edit would be. gpui-base's `set_value` stays silent; Picacho's handlers
/// (search filters, account fields) expect to hear about every new value.
pub(crate) trait SetText: Sized {
    fn set_text(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    );
}
impl<M: InputModeKind> SetText for gpui_base::input::InputBaseState<M> {
    fn set_text(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value: SharedString = value.into();
        self.set_value(value, window, cx);
        cx.emit(InputEvent::Change);
    }
}
/// A multi-line text field.
fn textarea(placeholder: &str, window: &mut Window, cx: &mut App) -> Entity<TextareaState> {
    reworded_area(cx.new(|cx| TextareaState::new(window, cx).placeholder(placeholder.to_owned())))
}
impl MailApp {
    /// A mail view with a backend of its own (tests).
    #[cfg(test)]
    pub fn new(store: Arc<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_backend(new_backend(store), window, cx)
    }
    /// The mail view on an existing backend: the app's, which outlives each
    /// window on a desktop running in the background (see `shell`).
    pub fn with_backend(
        backend: Arc<Backend>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        LazyInput::prepare(window, cx);
        // Proton's check asked for mid-session may be shown from here on.
        crate::sync::proton::routing::shows_checks();
        let store = backend.store.clone();
        // The windows' direction, from the language `new_backend` read.
        apply_layout_direction(cx);
        let brand_marks = backend.brand_marks();
        let brand_auto = backend.brand_auto();
        let senders = sender_pictures::SenderPictures::load(&backend);
        let motion = motion::Motion::from_key(
            &store
                .preference(motion::Motion::PREFERENCE)
                .unwrap_or_default(),
        );
        let contrast = motion::Contrast::from_key(
            &store
                .preference(motion::Contrast::PREFERENCE)
                .unwrap_or_default(),
        );
        let accounts = store.accounts().unwrap_or_default();
        let forwarding = fwd::load(&store);
        let all_mail = fwd::all_mail_enabled(&store);
        let alias_routes = fwd::routes(&store);
        let reverse_contacts = Arc::new(fwd::reverse_contacts(&store));
        let clean_links = store.preference("clean_links").as_deref() != Some("false");
        let thread_tree = store.preference(THREAD_TREE_PREFERENCE).as_deref() == Some("true");
        let open_threads = thread::OpenThreads::from_preference(
            store.preference(thread::OPEN_THREADS_PREFERENCE).as_deref(),
        );
        let print_options = crate::manage::printing::PrintOptions::parse(
            store
                .preference(crate::manage::printing::PREFERENCE)
                .as_deref(),
        );
        let proxy_blocks_local = crate::sync::public_net::proxy_setting(&store);
        let link_safety = links::LinkSafety::load(&store);
        let sender_checks = impersonation::SenderChecks::load(&store);
        let translating = translate::Translating::new(&store);
        let summarizing = summarize::Summarizing::new(&store);
        let semantic = semantic::Semantic::new(&store);
        let writing = compose_assist::WritingHelp::new(&store);
        let read_aloud = read_aloud::ReadAloud::new(&store);
        let local_ai = crate::manage::local_ai::enabled(&store);
        let hide_codes = crate::manage::local_ai::otp_enabled(&store);
        let understand_dates = crate::manage::local_ai::when_enabled(&store);
        let find_parcels = crate::manage::local_ai::parcel_enabled(&store);
        let attachment_ocr = crate::manage::ocr::wanted(&store);
        let suggest_replies = crate::manage::local_ai::replies_enabled(&store);
        let reply_history = crate::manage::local_ai::reply_history(&store);
        if clean_links {
            crate::manage::tracking::warm_up();
        }
        // Fonts for the first email opened, found while the window opens.
        #[cfg(not(test))]
        super::html::warm_up();
        let tree = Self::load_tree(&store, &Self::tree_ids(&accounts, &forwarding));
        let account = tree::account_order(&tree)
            .into_iter()
            .find(|id| !fwd::is_view(id));
        let appearance = match store.preference("theme").as_deref() {
            Some("dark") => Appearance::Dark,
            Some("light") => Appearance::Light,
            _ => Appearance::System,
        };
        let dark = match appearance {
            Appearance::System => system_dark(window),
            a => a == Appearance::Dark,
        };
        let accent = Accent::from_key(&store.preference("accent").unwrap_or_default());
        let themes = theme::Library::load(&theme::dir_for(&store.path));
        let custom_theme = store.preference(theme::PREFERENCE).unwrap_or_default();
        let background = crate::manage::background::enabled(&store);
        let tray_icon = crate::manage::background::tray_while_open(&store);
        let app_badge = super::badge::enabled(&store);
        let start_in_background = crate::manage::background::starts_at_login(&store);
        #[cfg(target_os = "ios")]
        let instant_notifications = crate::manage::apns_push::enabled(&store);
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        let instant_notifications = crate::manage::unified_push::enabled(&store);
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        let instant_notifications = crate::manage::backend::relay_push::enabled(&store);
        drop(store);
        let search = reworded(cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("ui-search-or-from-reply-to-is"))
                .input_action(TextInputAction::Search)
        }));
        let placeholders = [
            "you@example.com",
            t!("ui-password"),
            "imap.example.com",
            "993",
            "smtp.example.com",
            "587",
            t!("ui-same-as-the-email-address"),
            "123456",
            t!("ui-mailbox-password"),
            "PIN",
            "https://login.example.com/realms/mail",
            t!("ui-registered-by-picacho-when-allowed"),
        ];
        let form: Vec<_> = placeholders
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let masked = matches!(i, PASSWORD | MAILBOX_PASSWORD | KEY_PIN);
                input(p, masked, window, cx)
            })
            .collect();
        let mut subscriptions = vec![];
        for state in &form {
            subscriptions.push(cx.subscribe_in(state, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let action = if let Some(Modal::Reconnect(id)) = &this.modal {
                        Action::SubmitReconnect(id.clone())
                    } else if let Some(Modal::PassSignIn(id)) = &this.modal {
                        Action::SubmitPassSignIn(id.clone())
                    } else if this.pass_form_active() {
                        // Signing in to Proton Pass, in Forwarding settings.
                        Action::ConnectForwarding
                    } else if this.step == Step::Email {
                        Action::Discover
                    } else {
                        Action::SubmitAccount
                    };
                    this.handle(action, w, cx);
                }
            }));
        }
        subscriptions.extend([cx.subscribe_in(&search, window, |this, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.handle(Action::SearchServer, w, cx);
            }
            if matches!(event, InputEvent::Change) {
                // A new search lists other mail: start from its top rather
                // than keeping the place in the old list.
                this.apply_filter(cx);
                this.scroll_list_to_top();
                this.load_mail_kinds(cx);
                this.search_texts_soon(cx);
                this.save_tabs(cx);
                cx.notify();
            }
        })]);
        let filter_inputs = filters::FilterInputs::new(window, cx);
        let org = crate::manage::organize::Organizing::load(&backend.store);
        let org_ui = organize::OrgUi::new(window, cx);
        let junk = junk::JunkUi::load(&backend.store);
        let labels = crate::manage::label_colors::LabelColors::load(&backend.store);
        let label_ui = label_colors::LabelUi::new(window, cx);
        let settings_find = settings_search::Finding::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &settings_find.input,
            window,
            |this, _, event, w, cx| match event {
                InputEvent::Change => this.settings_search_changed(cx),
                InputEvent::PressEnter { .. } => this.handle(
                    Action::SettingsSearch(settings_search::FindAction::OpenFirst),
                    w,
                    cx,
                ),
                _ => {}
            },
        ));
        for (input, enter) in [
            (&label_ui.name, label_colors::LabelAction::AddTyped),
            (&label_ui.hex, label_colors::LabelAction::ApplyCustom),
        ] {
            subscriptions.push(
                cx.subscribe_in(input, window, move |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.handle(Action::Labels(enter.clone()), w, cx);
                    }
                }),
            );
        }
        let retention = retention::RetentionUi::load(&backend.store);
        let offline = offline_policy::OfflineUi::load(&backend.store);
        let control = crate::manage::inbox_control::InboxControl::load(&backend.store);
        let control_ui = inbox_control::ControlUi::new(window, cx);
        let toolbars = crate::manage::toolbar::Toolbars::load(&backend.store);
        let mut workspaces = crate::manage::workspaces::Workspaces::load(&backend.store);
        {
            // Accounts removed while Picacho was closed.
            let ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
            if !ids.is_empty() && workspaces.reconcile(&ids) {
                workspaces.save(&backend.store);
            }
        }
        let ws_ui =
            workspaces::WorkspaceUi::new(workspaces.current().map(|w| w.id.clone()), window, cx);
        // A workspace's name is saved as it's typed.
        subscriptions.push(
            cx.subscribe(&ws_ui.name, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.rename_workspace(cx);
                }
            }),
        );
        let sorting = categories::Sorting::load(&backend.store);
        let find = tools::Find::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &find.input,
            window,
            |this, _, event, w, cx| match event {
                InputEvent::Change => {
                    this.find.current = 0;
                    this.find.reveal.set(true);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    this.tool_action(tools::ToolAction::FindNext, w, cx);
                }
                _ => {}
            },
        ));
        let templates = templates::TemplatesUi::new(window, cx);
        let tuta_templates = tuta_templates::TutaTemplatesUi::new(window, cx);
        let recipient_rules = recipient_rules::RulesUi::new(window, cx);
        let lock = applock::LockUi::new(&backend.store, window, cx);
        subscriptions.extend(lock.subscribe(window, cx));
        let network = network::NetworkUi::new(&backend.store, window, cx);
        subscriptions.extend(network.subscribe(window, cx));
        let configuration = developer::ConfigUi::new(window, cx);
        subscriptions.extend(configuration.subscribe(window, cx));
        let developer = diagnostics::DevUi::new(window, cx);
        subscriptions.extend(developer.subscribe(window, cx));
        // Developer config changed outside Picacho: said once the window is up.
        cx.defer_in(window, |this: &mut Self, _, cx| {
            this.warn_outside_config(cx)
        });
        let certificates = certificates::CertificatesUi::new(&backend.store, window, cx);
        subscriptions.extend(certificates.subscribe(window, cx));
        #[cfg(target_os = "android")]
        crate::android::set_recents_private(lock.settings.enabled());
        #[cfg(target_os = "ios")]
        crate::ios::set_privacy_cover(lock.settings.enabled());
        if !crate::display::biometric::QUICK {
            // Found off the UI thread (D-Bus, WinRT); asked for once found
            // if the lock screen is in front by then.
            cx.defer_in(window, |this: &mut Self, w, cx| {
                this.refresh_biometry(w, cx)
            });
        }
        // Which security keys keep the database's key, for Settings.
        cx.defer_in(window, |this: &mut Self, _, cx| {
            this.refresh_database_keys(cx)
        });
        // The organization's policy wants the database encrypted.
        cx.defer_in(window, |this: &mut Self, _, cx| {
            this.enforce_database_encryption(cx)
        });
        if lock.locked {
            // Biometrics are asked for once the window is up and in front.
            cx.defer_in(window, |this: &mut Self, w, cx| {
                if w.is_window_active() {
                    this.lock_appeared(w, cx);
                }
            });
        }
        let mut cal = calendar_views::CalViews::new(window, cx);
        cal.load_hidden(&backend.store);
        let tasks = tasks::TasksView::new(window, cx).with_saved_layout(&backend.store);
        // Enter in the second time zone's field shows the zone typed;
        // typing redraws the zones it may be.
        subscriptions.push(
            cx.subscribe_in(
                &cal.zone_input,
                window,
                |this, _, event, w, cx| match event {
                    InputEvent::PressEnter { .. } => this.set_second_zone(None, w, cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            ),
        );
        let library = attachments::Library::new(window, cx);
        let local_view = local_folders::LocalView::new(window, cx);
        subscriptions.extend(local_view.subscribe(cx));
        subscriptions.push(cx.subscribe(&local_view.search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.local_search_changed(cx);
            }
        }));
        subscriptions.push(
            cx.subscribe_in(&local_view.name, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::Local(local_folders::LocalAction::SaveName), w, cx);
                }
            }),
        );
        subscriptions.push(cx.subscribe(&library.search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.library_search_changed(cx);
            }
        }));
        let contact_panel = contact_panel::ContactPanel::new(&backend.store);
        let crm = relationships::Crm::new(&backend);
        let quick = quick_filter::QuickFilter::new(&backend.store, window, cx);
        subscriptions.push(cx.subscribe(&quick.input, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.quick_typed(cx);
                cx.notify();
            }
        }));
        let item_editors = item_editors::ItemEditors::new(&backend.store);
        let rename_input = input(t!("ui-folder-name"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&rename_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_rename(w, cx);
                }
            }),
        );
        let parcel_input = input(t!("ui-name"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&parcel_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_parcel_edit(w, cx);
                }
            }),
        );
        let parcel_search = input(t!("ui-search-packages"), false, window, cx);
        subscriptions.push(cx.subscribe(&parcel_search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let receipt_search = input(t!("ui-search-receipts"), false, window, cx);
        subscriptions.push(cx.subscribe(&receipt_search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let palette = palette::Palette::new(window, cx);
        subscriptions.push(
            cx.subscribe_in(&palette.input, window, |this, _, event, w, cx| {
                this.palette_input(event, w, cx)
            }),
        );
        let label_input = input(t!("ui-label-name"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&label_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::SaveLabel, w, cx);
                }
            }),
        );
        let redirect = redirect::RedirectDialog::new(window, cx);
        let ask_inbox = ask_inbox::AskInbox::new(&backend.store, window, cx);
        subscriptions.push(
            cx.subscribe_in(&ask_inbox.input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::AskInbox(ask_inbox::AskInboxAction::Submit), w, cx);
                }
            }),
        );
        subscriptions.push(
            cx.subscribe_in(&redirect.input, window, |this, _, event, w, cx| {
                this.redirect_input_event(event, w, cx)
            }),
        );
        let patch_series = patch_series::PatchSeriesDialog::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &patch_series.range,
            window,
            |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let load = patch_series::PatchSeriesAction::LoadRange;
                    this.handle(Action::PatchSeries(load), w, cx);
                }
            },
        ));
        let mailbox_acl = mailbox_sharing::AclDialog::new(window, cx);
        subscriptions.push(
            cx.subscribe_in(&mailbox_acl.input, window, |this, _, event, w, cx| {
                this.mailbox_sharing_input_event(event, w, cx)
            }),
        );
        let unlock_input = input(t!("ui-pinal-password-or-recovery-key"), true, window, cx);
        subscriptions.push(
            cx.subscribe_in(&unlock_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::UnlockMail, w, cx);
                }
            }),
        );
        let encrypted = HashSet::new();
        let fwd_key = input(t!("ui-api-key"), true, window, cx);
        let fwd_pass_password = input(t!("ui-proton-pass-extra-password"), true, window, cx);
        let calendar_url = LazyInput::new(|| ("https://caldav.example.com").to_string(), false);
        let calendar_user = LazyInput::new(|| (t!("ui-user-name")).to_string(), false);
        let calendar_client_id = LazyInput::new(|| t!("ui-client-id-optional").to_string(), false);
        let calendar_password = input(t!("ui-password-or-app-password"), true, window, cx);
        subscriptions.push(
            cx.subscribe_in(&calendar_password, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::ConnectCalendar, w, cx);
                }
            }),
        );
        let calendar_feed_url = input("webcal://example.com/holidays.ics", false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&calendar_feed_url, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::SubscribeCalendarFeed, w, cx);
                }
            }),
        );
        let event_title = LazyInput::new(|| (t!("ui-title")).to_string(), false);
        let event_start = LazyInput::new(|| ("2026-11-24 10:00").to_string(), false);
        let event_end = LazyInput::new(|| ("2026-11-24 11:00").to_string(), false);
        let event_location = LazyInput::new(|| (t!("ui-where-optional")).to_string(), false);
        let event_notes = notes_field::notes_area(t!("ui-notes-optional"), window, cx);
        let event_zone = input(t!("ui-europe-berlin"), false, window, cx);
        subscriptions.push(cx.subscribe(&event_zone, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let event_guests =
            multi_input::MultiInput::new(t!("multi-input-guest-placeholder"), window, cx);
        let key_check_input = LazyInput::new(|| (t!("ui-their-fingerprint")).to_string(), false);
        let key_lookup = LazyInput::new(|| ("name@example.com").to_string(), false);
        let autocrypt_reset = LazyInput::new(|| ("name@example.com").to_string(), false);
        let hw_pin = LazyInput::new(|| (t!("security-keys-pin-placeholder")).to_string(), true);
        // Left empty, the token is found by itself (`token::find`).
        let hw_module = LazyInput::new(
            || (t!("security-keys-module-placeholder")).to_string(),
            false,
        );
        let key_passphrase = LazyInput::new(
            || (t!("ui-passphrase-only-for-a-protected-secret")).to_string(),
            true,
        );
        let contact_name = LazyInput::new(|| (t!("ui-name")).to_string(), false);
        let contact_emails = multi_input::MultiInput::new("name@example.com", window, cx);
        let contact_phones =
            multi_input::MultiInput::new(t!("multi-input-phone-placeholder"), window, cx);
        let contact_org = LazyInput::new(|| (t!("ui-organization-optional")).to_string(), false);
        let contact_note = LazyInput::new(|| (t!("ui-note-optional")).to_string(), false);
        let notes_view = notes::NotesView::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &notes_view.editor,
            window,
            |this, _, event: &rich_editor::RichEvent, w, cx| this.note_editor_event(event, w, cx),
        ));
        subscriptions.push(cx.subscribe_in(
            &notes_view.link_input,
            window,
            |this, _, event, w, cx| this.link_input_event(event, w, cx),
        ));
        let everywhere_view = everywhere::EverywhereView::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &everywhere_view.input,
            window,
            |this, _, event, w, cx| this.everywhere_input(event, w, cx),
        ));
        subscriptions.push(cx.subscribe(&notes_view.search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        subscriptions.push(cx.subscribe_in(
            &notes_view.notebook_name,
            window,
            |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::Notes(notes::NoteAction::SaveNotebook), w, cx);
                }
            },
        ));
        let contact_filter = input(t!("ui-find-a-contact"), false, window, cx);
        subscriptions.push(cx.subscribe(&contact_filter, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let contacts_url = LazyInput::new(|| ("https://carddav.example.com").to_string(), false);
        let contacts_user = LazyInput::new(|| (t!("ui-user-name")).to_string(), false);
        let contacts_client_id = LazyInput::new(|| t!("ui-client-id-optional").to_string(), false);
        let contacts_password = input(t!("ui-password-or-app-password"), true, window, cx);
        subscriptions.push(
            cx.subscribe_in(&contacts_password, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::ConnectContacts, w, cx);
                }
            }),
        );
        let fwd_server = LazyInput::new(
            || (t!("ui-server-optional-for-self-hosted")).to_string(),
            false,
        );
        let fwd_note = input(t!("ui-description-optional"), false, window, cx);
        let fwd_prefix = input(t!("ui-random-prefix"), false, window, cx);
        subscriptions.push(cx.subscribe_in(
            &fwd_prefix,
            window,
            |this, _, event, w, cx| match event {
                InputEvent::PressEnter { .. } => {
                    if let Some(id) = this.fwd_creating.clone() {
                        this.handle(Action::CreateAlias(id), w, cx);
                    }
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        ));
        let fwd_description = input(t!("ui-description"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&fwd_description, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::SaveAliasEdit, w, cx);
                }
            }),
        );
        let fwd_contact_search = input(t!("ui-find-a-contact"), false, window, cx);
        subscriptions.push(cx.subscribe(&fwd_contact_search, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value().to_string();
                this.filter_contacts(&query);
                this.fwd_contact_page = 0;
                cx.notify();
            }
        }));
        let fwd_contact_new = input(t!("ui-write-to-a-new-address"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&fwd_contact_new, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && let Some((id, alias)) =
                        this.fwd_reverse.as_ref().and_then(|k| k.split_once(':'))
                {
                    let action = Action::AddContact(id.to_owned(), alias.to_owned());
                    this.handle(action, w, cx);
                }
            }),
        );
        let fwd_search = input(t!("ui-find-an-alias"), false, window, cx);
        subscriptions.push(cx.subscribe(&fwd_search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.fwd_pages.clear();
                cx.notify();
            }
        }));
        for field in [&fwd_key, &fwd_pass_password] {
            subscriptions.push(cx.subscribe_in(field, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let action = match &this.modal {
                        Some(Modal::PassSignIn(id)) => Action::SubmitPassSignIn(id.clone()),
                        _ => Action::ConnectForwarding,
                    };
                    this.handle(action, w, cx);
                }
            }));
        }
        subscriptions.push(cx.subscribe_in(&fwd_note, window, |this, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && let Some(id) = this.fwd_creating.clone()
            {
                this.handle(Action::CreateAlias(id), w, cx);
            }
        }));
        subscriptions.push(cx.observe_window_appearance(window, |this, w, cx| {
            if this.appearance == Appearance::System {
                this.dark = system_dark(w);
                this.apply_theme(w, cx);
                cx.notify();
            }
        }));
        // On iOS Picacho is in front while any of its scenes is (an iPad
        // shows several windows): that comes from the host instead.
        #[cfg(not(target_os = "ios"))]
        subscriptions.push(cx.observe_window_activation(window, |this, w, cx| {
            this.activation_changed(w.is_window_active(), w, cx);
        }));
        // Brought forward while locked (another window's cover was tapped):
        // asks for Face ID or the passcode here.
        #[cfg(target_os = "ios")]
        subscriptions.push(cx.observe_window_activation(window, |this, w, cx| {
            if w.is_window_active() && this.lock.locked {
                this.lock_appeared(w, cx);
            }
        }));
        subscriptions.push(cx.on_app_quit(|this, cx| {
            this.discard_pending_drafts();
            this.redirect_pending_on_quit();
            this.patch_series_pending_on_quit();
            this.persist_draft(cx);
            this.save_unsaved_account(cx);
            // Preferences changed just before quitting are still written.
            this.backend.store.flush();
            // Gives back, once, the space compressed sources freed in a
            // database from before that was done as it goes. It holds the
            // cache while it runs (some seconds), so it waits for quitting,
            // when nothing is waiting on it. A failure is tried again in a
            // week; nothing is lost.
            let _ = this.backend.store.compact_on_quit();
            std::future::ready(())
        }));
        #[cfg(feature = "sample-data")]
        let demo = rows(demo_mail());
        #[cfg(not(feature = "sample-data"))]
        let demo = Vec::new();
        // A saved place is opened once the app is up; the first mailbox's
        // mail isn't read for it meanwhile.
        let restoring = backend.store.preference("last_place").is_some();
        let messages = if restoring {
            vec![]
        } else if let Some(id) = &account {
            backend
                .store
                .summaries(id, Folder::Inbox)
                .unwrap_or_default()
        } else {
            vec![]
        };
        let onboarding = accounts.is_empty();
        let folders = accounts
            .iter()
            .map(|a| (a.id.clone(), backend.store.folders(&a.id)))
            .collect();
        let folder_order = accounts
            .iter()
            .filter_map(|a| {
                let order = backend
                    .store
                    .preference(&format!("folder_order:{}", a.id))?;
                Some((a.id.clone(), serde_json::from_str(&order).ok()?))
            })
            .collect();
        let collapsed = backend
            .store
            .preference("collapsed_accounts")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let sidebar_collapsed = backend.store.preference("sidebar").as_deref() == Some("collapsed");
        let list_sort = list_sort::ListSort::parse(backend.store.preference("sort").as_deref());
        let sidebar_width = backend
            .store
            .preference("sidebar_width")
            .and_then(|w| w.parse::<f32>().ok())
            .map_or(SIDEBAR_WIDTH, |w| w.clamp(SIDEBAR_MIN, SIDEBAR_MAX));
        let reader_width = backend
            .store
            .preference("reader_width")
            .and_then(|w| w.parse::<f32>().ok())
            .map(|w| w.max(panes::READER_MIN));
        let reader_collapsed = backend.store.preference("reader").as_deref() == Some("collapsed");
        let reading_hides_inbox = newsletters::hides_inbox(&backend.store);
        let reading_defaults = backend
            .store
            .preference("reading_defaults")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let remote_senders = crate::manage::reading::RemoteSenders::from_json(
            &backend
                .store
                .preference(crate::manage::reading::REMOTE_SENDERS_PREFERENCE)
                .unwrap_or_default(),
        );
        let remote_sender_input =
            LazyInput::new(|| (t!("ui-address-or-domain")).to_string(), false);
        let tracker_list = crate::manage::spy_pixels::TrackerList::from_json(
            &backend
                .store
                .preference(crate::manage::spy_pixels::BLOCKED_PREFERENCE)
                .unwrap_or_default(),
        );
        let tracker_input = LazyInput::new(|| (t!("reading-choices-site")).to_string(), false);
        let client_cert_password =
            LazyInput::new(|| (t!("ui-certificate-password-if-any")).to_string(), true);
        let compose_options: ComposeOptions = backend
            .store
            .preference(crate::manage::composing::PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let cloud = cloud_settings::CloudUi::new(&compose_options.cloud, window, cx);
        let migration = migration::MigrationUi::new(&backend.store, window, cx);
        let signature_input = reworded_area(cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("ui-your-name-title-phone"))
                .default_value(compose_options.signature.clone())
        }));
        subscriptions.push(cx.subscribe(&signature_input, |this, input, e, cx| {
            if matches!(e, InputEvent::Change) {
                let signature = input.read(cx).value().to_string();
                this.signature_revision += 1;
                let revision = this.signature_revision;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if this.signature_revision == revision {
                            this.save_signature(signature, cx);
                        }
                    });
                })
                .detach();
            }
        }));
        let internal_domains_input = input(
            t!("settings-organization-domains-placeholder"),
            false,
            window,
            cx,
        );
        {
            let saved = compose_options.internal_domains.join(", ");
            internal_domains_input.update(cx, |s, cx| s.set_text(saved, window, cx));
        }
        subscriptions.push(cx.subscribe_in(
            &internal_domains_input,
            window,
            |this, input, e, window, cx| match e {
                // Saved once typing pauses, not on every key.
                InputEvent::Change => {
                    let typed = input.read(cx).value().to_string();
                    this.internal_domains_revision += 1;
                    let revision = this.internal_domains_revision;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(500))
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            if this.internal_domains_revision == revision {
                                this.save_internal_domains(&typed, cx);
                            }
                        });
                    })
                    .detach();
                }
                // Left, the field shows the domains as they were kept.
                InputEvent::PressEnter { .. } | InputEvent::Blur => {
                    let typed = input.read(cx).value().to_string();
                    this.internal_domains_revision += 1;
                    this.save_internal_domains(&typed, cx);
                    let kept = this.compose_options.internal_domains.join(", ");
                    if kept != typed {
                        input.update(cx, |s, cx| s.set_text(kept, window, cx));
                    }
                }
                _ => {}
            },
        ));
        let nickname_input = input(t!("ui-nickname"), false, window, cx);
        subscriptions.push(cx.subscribe(&nickname_input, |this, input, e, cx| match e {
            InputEvent::Change => {
                if let Some(id) = this.nickname_for.clone() {
                    let nickname = input.read(cx).value().to_string();
                    this.set_nickname(&id, &nickname, cx);
                }
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.save_unsaved_account(cx),
            _ => {}
        }));
        let za_password_input = LazyInput::new(|| ("abcd2345-efgh6789-…").to_string(), true);
        let login_input = input(t!("ui-same-as-the-email-address"), false, window, cx);
        subscriptions.push(Self::sign_in_text_field(
            &login_input,
            SignInField::Login,
            cx,
        ));
        let act_as_input = input(t!("ui-your-own-mailbox"), false, window, cx);
        subscriptions.push(Self::sign_in_text_field(
            &act_as_input,
            SignInField::ActAs,
            cx,
        ));
        let reply_to_input = input(
            t!("ui-replies-come-to-the-sending-address"),
            false,
            window,
            cx,
        );
        subscriptions.push(Self::account_text_field(
            &reply_to_input,
            |a| &mut a.reply_to,
            cx,
        ));
        // The account's own address's automatic Cc and Bcc.
        let auto_cc_input = input(t!("ui-addresses-copied-on-each-message"), false, window, cx);
        subscriptions.push(Self::account_text_field(
            &auto_cc_input,
            |a| &mut a.auto_cc,
            cx,
        ));
        let auto_bcc_input = input(t!("ui-addresses-copied-on-each-message"), false, window, cx);
        subscriptions.push(Self::account_text_field(
            &auto_bcc_input,
            |a| &mut a.auto_bcc,
            cx,
        ));
        let identity_inputs = [
            input("name@example.com", false, window, cx),
            input(t!("ui-your-name-as-recipients-see-it"), false, window, cx),
            input(t!("ui-replies-come-to-this-address"), false, window, cx),
            input("smtp.example.com", false, window, cx),
            input("587", false, window, cx),
            input(t!("ui-same-as-the-address"), false, window, cx),
            input(t!("ui-password-or-app-password"), true, window, cx),
            input(t!("ui-addresses-copied-on-each-message"), false, window, cx),
            input(t!("ui-addresses-copied-on-each-message"), false, window, cx),
        ];
        let html_view = cx.new(HtmlView::new);
        // The person's text zoom for emails, as last set.
        if let Some(zoom) = backend
            .store
            .preference(TEXT_ZOOM)
            .and_then(|z| z.parse::<f32>().ok())
        {
            html_view.update(cx, |v, cx| v.set_text_zoom(zoom, cx));
        }
        subscriptions.push(
            cx.subscribe(&html_view, |this, _, menu: &HtmlContextMenu, cx| {
                this.html_menu(menu, cx)
            }),
        );
        subscriptions.push(
            cx.subscribe(&html_view, |this, _, link: &HtmlLink, cx| match link {
                HtmlLink::Hovered(url) => {
                    if this.links.hovered != *url {
                        this.links.hovered = url.clone();
                        cx.notify();
                    }
                }
                HtmlLink::Opened(url) => this.open_email_link(url.clone(), cx),
            }),
        );
        // A `#` link's target, or what Tab focused, in the reader.
        subscriptions.push(
            cx.subscribe(&html_view, |this, _, reveal: &HtmlReveal, cx| {
                super::html::scroll_to_reveal(&this.reader_scroll, reveal);
                cx.notify();
            }),
        );
        // Android's Back, from its back callback (see `platform_back`).
        #[cfg(target_os = "android")]
        {
            let mut backs = crate::android::back_events();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while let Some(back) = backs.next().await {
                    if this
                        .update_in(cx, |this, w, cx| this.platform_back(back, w, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        // The system bars and keyboard moved: lay out again (see
        // `android::system_insets`).
        #[cfg(target_os = "android")]
        {
            let mut changes = crate::android::insets_events();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while changes.next().await.is_some() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // A hardware keyboard was connected or went away: Settings and
        // the command palette follow (see `hardware_keyboard`).
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let mut changes = crate::display::hardware_keyboard::changes();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while changes.next().await.is_some() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // The system's dark mode changed (see `android::system_dark`).
        #[cfg(target_os = "android")]
        {
            let mut changes = crate::android::dark_events();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while changes.next().await.is_some() {
                    let updated = this.update_in(cx, |this, w, cx| {
                        if this.appearance == Appearance::System {
                            this.dark = system_dark(w);
                            this.apply_theme(w, cx);
                            cx.notify();
                        }
                    });
                    if updated.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // A notification tapped while the window is up opens its mail.
        {
            let mut clicks = crate::display::notify::clicks();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                // Buttons pressed before the window was up (Android's,
                // kept until something could act on them) first.
                let _ = this.update_in(cx, |this, w, cx| {
                    for (target, action) in crate::display::notify::take_quick() {
                        this.quick_action(target, &action, w, cx);
                    }
                });
                while clicks.next().await.is_some() {
                    let opened = this.update_in(cx, |this, w, cx| {
                        if let Some(target) = crate::display::notify::take_clicked() {
                            w.activate_window();
                            this.open_notified(target, w, cx);
                        }
                        for (target, action) in crate::display::notify::take_quick() {
                            this.quick_action(target, &action, w, cx);
                        }
                    });
                    if opened.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // Mail a push told of, fetched: listed now.
        {
            let mut arrivals = crate::display::notify::arrivals();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while let Some(account) = arrivals.next().await {
                    if this
                        .update(cx, |this, cx| this.on_arrival(&account, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        // iOS: Picacho came to the front (one of its scenes did) or left it
        // (the last of them did).
        #[cfg(target_os = "ios")]
        {
            let mut activity = crate::ios::scenes::app_activity();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while let Some(active) = activity.next().await {
                    if this
                        .update_in(cx, |this, w, cx| this.activation_changed(active, w, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        // Scenes an iPad restored (Picacho had ended), each asking for the
        // window it showed: those waiting from before this window opened,
        // then any later.
        #[cfg(target_os = "ios")]
        {
            let mut wakes = crate::display::scenes::wakes();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                loop {
                    let requests = crate::display::scenes::take_requests();
                    if !requests.is_empty()
                        && this
                            .update_in(cx, |this, w, cx| this.open_restored_scenes(requests, w, cx))
                            .is_err()
                    {
                        break;
                    }
                    if wakes.next().await.is_none() {
                        break;
                    }
                }
            })
            .detach();
        }
        // What later launches (or the system) ask Picacho to open: drawn
        // again, the window takes it.
        {
            let mut wakes = crate::display::launch::wakes();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while wakes.next().await.is_some() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        let (pushed, mut pushes) = futures::channel::mpsc::unbounded::<(String, Mailbox)>();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some((id, mailbox)) = pushes.next().await {
                if this
                    .update(cx, |this, cx| this.on_push(id, mailbox, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let mut listed: Listed = messages.into();
        listed.set_loader(Some(listed::Loader::of(&backend)));
        let team_state = team::Team::new(&backend, window, cx);
        subscriptions.push(cx.subscribe_in(
            &team_state.member_input,
            window,
            |this, _, e, w, cx| {
                if matches!(e, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.save_team_member(w, cx);
                }
            },
        ));
        let mut this = Self {
            backend,
            accounts,
            account,
            messages: listed,
            passes: Default::default(),
            list_people: None,
            row_capacity: HELD_ROWS,
            held_after_letting_go: 0,
            wanted_held: Vec::new(),
            reading_held: false,
            rows_read: false,
            demo,
            visible: vec![],
            selected: None,
            folder: Folder::Inbox,
            remote: String::new(),
            folders,
            folder_order,
            unread: HashMap::new(),
            collapsed,
            tree,
            tree_ui: tree::TreeUi::default(),
            rename_input,
            sidebar_collapsed,
            sidebar_anim: 0,
            sidebar_from: 0.,
            sidebar_since: None,
            sidebar_shown: Cell::new(0.),
            sidebar_width,
            compact: Cell::new(false),
            window_width: Cell::new(0.),
            window_height: Cell::new(0.),
            resizing: None,
            reader_width,
            reader_collapsed,
            reader_anim: 0,
            reader_from: 0.,
            reader_since: None,
            reader_shown: Cell::new(0.),
            avatars: HashMap::new(),
            brand_marks,
            brand_checked: HashSet::new(),
            brand_auto,
            senders,
            menu: None,
            filter_anchor: Rc::new(Cell::new(Bounds::default())),
            selecting: false,
            select_mode: false,
            selection: HashSet::new(),
            select_anchor: None,
            select_anim: 0,
            search_open: false,
            search_anim: 0,
            quick,
            list_sort,
            download: Download::default(),
            catalogs: HashMap::new(),
            cataloging: HashSet::new(),
            layout: None,
            wanted_rows: Vec::new(),
            filling: false,
            unfillable: HashSet::new(),
            search,
            focus: cx.focus_handle(),
            motion,
            contrast,
            menu_focus: cx.focus_handle(),
            menu_focus_pending: false,
            pending_link: None,
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            widget_window: None,
            modal: None,
            dark,
            appearance,
            accent,
            themes,
            custom_theme,
            theme_editor: None,
            page: Page::General,
            active: true,
            last_check: HashMap::new(),
            account_issues: HashMap::new(),
            dismissed_issues: HashMap::new(),
            sync_requests: HashSet::new(),
            sync_again: HashMap::new(),
            downloading: HashSet::new(),
            retrying: HashSet::new(),
            manual_refresh: HashSet::new(),
            cli_syncs: Vec::new(),
            refresh_failures: None,
            known: HashMap::new(),
            busy: 0,
            syncing: false,
            cache_loading: false,
            status: String::new(),
            undo: None,
            moves_in_flight: HashMap::new(),
            discarding: HashSet::new(),
            undo_after_moves: Vec::new(),
            error: false,
            form,
            service: Service::Other,
            provider: Provider::Gmail,
            oauth: false,
            setup_token: false,
            reconnect_token: false,
            connecting: false,
            sign_in_retry: false,
            sign_in_step: SignInStep::Browser,
            sign_in_code: None,
            sign_in_device: None,
            setup_signing_key: None,
            proton_direct: crate::sync::proton::available(),
            proton_stage: None,
            key_method: None,
            key_prompt: KeyPrompt::Idle,
            tuta_approving: false,
            cancel: Arc::new(AtomicBool::new(false)),
            onboarding,
            step: Step::Welcome,
            discovering: false,
            manual: false,
            smtp_tls: None,
            incoming_starttls: false,
            setup_kerberos: false,
            setup_basic: false,
            setup_basic_offered: false,
            setup_api: false,
            setup_sso: false,
            sso_scope: String::new(),
            setup_generation: 0,
            notice_generation: 0,
            drafts: vec![],
            composers: vec![],
            compose_options,
            outbox: vec![],
            outbox_generation: 0,
            outbox_items: vec![],
            inline_replies: HashMap::new(),
            composer_subscriptions: HashMap::new(),
            signature_input,
            signature_revision: 0,
            internal_domains_input,
            internal_domains_revision: 0,
            nickname_input,
            login_input,
            act_as_input,
            za_password_input,
            reply_to_input,
            auto_cc_input,
            auto_bcc_input,
            identity_edit: None,
            shared_mailboxes: None,
            identity_inputs,
            login_pending: None,
            login_revision: 0,
            account_unsaved: None,
            account_save_revision: 0,
            quotas: HashMap::new(),
            jmap_access: HashMap::new(),
            nickname_for: None,
            presets_for: None,
            settings_place: SettingsPlace::Dialog,
            settings_window: None,
            main_window: Some(window.window_handle()),
            pending_place: None,
            opening_as_new: HashSet::new(),
            sending: false,
            spin_scheduled: false,
            menu_anim: 0,
            counts_running: false,
            counts_again: false,
            reload_running: false,
            reload_again: false,
            recheck_again: false,
            contacts_cache: Default::default(),
            listed: None,
            loaded_unread: 0,
            options_cache: Default::default(),
            list_revision: 0,
            thread_cache: Default::default(),
            tree_cache: Default::default(),
            conversation_size_cache: Default::default(),
            print_note: None,
            selection_cache: Default::default(),
            quotes_open: false,
            thread_open: false,
            patch_open: false,
            thread_tree,
            quote_cache: Default::default(),
            prepared_html: Default::default(),
            thumbnail_html: Default::default(),
            plain_cache: Default::default(),
            patch_cache: Default::default(),
            _subscriptions: subscriptions,
            load_generation: 0,
            read_generation: 0,
            anim: 0,
            reading: None,
            open_anim: 0,
            details_anim: 0,
            open_at: None,
            details_at: None,
            reveal: None,
            reveal_waited: 0,
            preview_bounds: Rc::new(Cell::new(Bounds::default())),
            switch_id: None,
            switch_anim: 0,
            switch_at: None,
            details_open: false,
            sender_checking: None,
            source_view: SourceView::Original,
            subs_open: false,
            subs: Vec::new(),
            subs_loading: false,
            subs_generation: 0,
            subs_scroll: UniformListScrollHandle::new(),
            subs_tab: subscriptions::SubsTab::Subscribed,
            subs_sender: None,
            subs_stream: false,
            reading_hides_inbox,
            subs_sender_loading: false,
            subs_busy: HashSet::new(),
            deleting_folders: HashSet::new(),
            draft_syncs: HashSet::new(),
            scheduled_sending: HashSet::new(),
            scheduled_retry: HashMap::new(),
            merge_queue: None,
            merge_composer: None,
            pushed,
            draft_synced: HashMap::new(),
            label_input,
            redirect,
            patch_series,
            ask_inbox,
            mailbox_acl,
            palette,
            folder_edit: None,
            folder_saving: None,
            subs_return: Cell::new(None),
            unsubscribing: HashSet::new(),
            unsubscribed: Default::default(),
            details: None,
            original_scroll: UniformListScrollHandle::new(),
            list_scroll: UniformListScrollHandle::new(),
            table_scroll: ScrollHandle::new(),
            reader_scroll: ScrollHandle::new(),
            scroll_boxes: Default::default(),
            reader_to_end: Default::default(),
            reading_defaults,
            remote_senders,
            remote_sender_input,
            tracker_list,
            tracker_input,
            tracker_policy: Default::default(),
            client_cert_password,
            html_view,
            settings_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            rail_scroll: ScrollHandle::new(),
            onboarding_scroll: ScrollHandle::new(),
            modal_scroll: ScrollHandle::new(),
            unlock_input,
            encrypted,
            locked: HashSet::new(),
            unlocking: HashSet::new(),
            unlock_errors: HashMap::new(),
            forwarding,
            all_mail,
            alias_routes,
            reverse_contacts,
            contacts_fetched: HashSet::new(),
            contact_photos: Default::default(),
            contact_cards: Default::default(),
            reader_asked_unloaded: Default::default(),
            clean_links,
            proxy_blocks_local,
            links: link_safety,
            sender_checks,
            background,
            tray_icon,
            app_badge,
            start_in_background,
            #[cfg(any(
                target_os = "ios",
                target_os = "linux",
                target_os = "freebsd",
                target_os = "windows",
                target_os = "macos"
            ))]
            instant_notifications,
            retired: false,
            closing: None,
            translating,
            summarizing,
            semantic,
            writing,
            digests: digest::Digests::default(),
            read_aloud,
            local_ai,
            hide_codes,
            otp: None,
            otp_found: Default::default(),
            codes_shown: HashSet::new(),
            model_busy: false,
            model_error: None,
            model_progress: Arc::default(),
            model_confirm: None,
            understand_dates,
            when: None,
            when_busy: false,
            when_hints: Default::default(),
            when_error: None,
            when_progress: Arc::default(),
            find_parcels,
            attachment_ocr,
            parcel_model: None,
            parcel_busy: false,
            parcel_error: None,
            parcel_progress: Arc::default(),
            parcels_found: Default::default(),
            suggest_replies,
            reply_model: None,
            replies_busy: false,
            replies_error: None,
            replies_progress: Arc::default(),
            reply_history,
            reply_history_rev: 0,
            replies_found: Default::default(),
            summary_open: false,
            summary: Vec::new(),
            summary_loading: false,
            summary_generation: 0,
            summary_expanded: HashSet::new(),
            summary_lists: Default::default(),
            summary_rows: Default::default(),
            summary_packages: false,
            summary_show_hidden: false,
            parcel_editing: None,
            parcel_input,
            parcel_search,
            summary_search: false,
            parcel_texts: HashMap::new(),
            search_cache: Default::default(),
            parcel_texts_loading: false,
            parcel_texts_generation: 0,
            mail_kinds: None,
            mail_kinds_read: None,
            mail_kinds_loading: false,
            summary_downloads: None,
            summary_tried: HashSet::new(),
            summary_cancel: Arc::default(),
            summary_read: None,
            summary_again: false,
            summary_fetching: false,
            summary_scanned: 0,
            receipts: Vec::new(),
            receipts_scanned: 0,
            summary_receipts: false,
            summary_digest: false,
            summary_overview: overview::Overview::default(),
            receipts_show_hidden: false,
            receipt_search,
            receipts_search: false,
            trips: Vec::new(),
            trips_scanned: 0,
            summary_trips: false,
            trips_show_hidden: false,
            trips_past_shown: 0,
            trips_calendar: false,
            trips_in_calendar: HashSet::new(),
            summary_error: None,
            scope: fwd::Scope::default(),
            fwd_service: ForwardingService::default(),
            fwd_proton: None,
            fwd_pass_password,
            fwd_pass_login: None,
            fwd_pending_extra: Default::default(),
            fwd_pass_again: None,
            fwd_pass_expired: HashSet::new(),
            fwd_key,
            fwd_server,
            fwd_note,
            fwd_search,
            fwd_busy: HashSet::new(),
            fwd_error: None,
            contacts_url,
            contacts_user,
            contacts_client_id,
            contacts_kerberos: false,
            contacts_password,
            contacts_busy: false,
            address_books: None,
            contacts_quota: None,
            contact_duplicates: None,
            calendar_quota: None,
            account_extras: HashMap::new(),
            proton_ui: Default::default(),
            security_ui: Default::default(),
            drive_ui: Default::default(),
            pass_ui: Default::default(),
            tuta_calendars: Default::default(),
            dav_calendars: Default::default(),
            dav_invitations_asked: None,
            tuta_ui: Default::default(),
            tuta_security: Default::default(),
            tuta_templates,
            junk_filter_input: LazyInput::new(
                || (t!("server-extras-filter-name")).to_string(),
                false,
            ),
            relay_domains_input: LazyInput::new(|| ("example.org").to_string(), false),
            storage_limit_input: LazyInput::new(|| ("2048").to_string(), false),
            message_notes: HashMap::new(),
            note_editing: None,
            message_note_input: textarea(t!("server-extras-note"), window, cx),
            eo_reply: notes_field::notes_area(t!("proton-extras-eo-reply"), window, cx),
            team: team_state,
            note_keys: Default::default(),
            sharing: None,
            share_search: LazyInput::new(|| (t!("sharing-name-or-address")).to_string(), false),
            working_days: None,
            working_from: LazyInput::new(|| ("9:00").to_string(), false),
            working_until: LazyInput::new(|| ("17:00").to_string(), false),
            contacts_error: None,
            contact_editing: None,
            contact_name,
            contact_emails,
            contact_phones,
            contact_org,
            contact_note,
            contact_addresses: multi_input::MultiInput::new(
                t!("multi-input-address-placeholder"),
                window,
                cx,
            ),
            contact_birthday: LazyInput::new(|| (t!("ui-1990-01-31-or-01-31")).to_string(), false),
            contact_title: LazyInput::new(|| (t!("ui-job-title-optional")).to_string(), false),
            contact_nicknames: multi_input::MultiInput::new(
                t!("multi-input-nickname-placeholder"),
                window,
                cx,
            ),
            contact_links: multi_input::MultiInput::new(
                t!("multi-input-link-placeholder"),
                window,
                cx,
            ),
            contact_anniversary: LazyInput::new(
                || (t!("ui-2010-06-12-or-06-12")).to_string(),
                false,
            ),
            contact_members: multi_input::MultiInput::new(
                t!("multi-input-member-placeholder"),
                window,
                cx,
            ),
            contact_pronouns: multi_input::MultiInput::new(
                t!("multi-input-pronouns-placeholder"),
                window,
                cx,
            ),
            contact_gender: LazyInput::new(
                || (t!("contacts-gender-placeholder")).to_string(),
                false,
            ),
            contact_language: LazyInput::new(
                || (t!("contacts-language-placeholder")).to_string(),
                false,
            ),
            contact_social: multi_input::MultiInput::new(
                t!("multi-input-profile-placeholder"),
                window,
                cx,
            ),
            contact_birth_place: LazyInput::new(|| (t!("contacts-optional")).to_string(), false),
            contact_death_place: LazyInput::new(|| (t!("contacts-optional")).to_string(), false),
            contact_death_date: LazyInput::new(
                || (t!("ui-2010-06-12-or-06-12")).to_string(),
                false,
            ),
            contact_uris: multi_input::MultiInput::new(
                t!("multi-input-contact-form-placeholder"),
                window,
                cx,
            ),
            contact_extras: contact_fields::ContactExtras::new(window, cx),
            contact_filter,
            key_passphrase,
            key_error: None,
            key_lookup,
            autocrypt_reset,
            hw_pin,
            hw_module,
            hw: Default::default(),
            key_busy: false,
            key_checking: None,
            key_check_input,
            key_expiry: encryption::KeyExpiry::default(),
            key_version: crate::manage::openpgp::KeyVersion::default(),
            invitations: HashMap::new(),
            delivery_reports: HashMap::new(),
            tls_reports: HashMap::new(),
            dmarc_reports: HashMap::new(),
            invitation_busy: None,
            proposing: None,
            calendar_url,
            calendar_user,
            calendar_client_id,
            calendar_password,
            calendar_feed_url,
            feed_interval: crate::sync::feed::DEFAULT_MINUTES,
            calendar_busy: false,
            calendar_error: None,
            event_editing: None,
            event_occurrence: None,
            event_all_repeats: false,
            event_proton_meet: false,
            event_meet_offered: false,
            event_repeat: calendar::Repeat::Never,
            event_title,
            event_start,
            event_end,
            event_location,
            event_notes,
            event_guests,
            event_extras: event_fields::EventExtras::new(window, cx),
            collection_name: LazyInput::new(|| (t!("ui-name")).to_string(), false),
            task_editing: None,
            tasks,
            notes: notes_view,
            everywhere: everywhere_view,
            task_title: LazyInput::new(|| (t!("ui-task")).to_string(), false),
            task_due: LazyInput::new(|| (t!("ui-2026-11-24-17-00-a")).to_string(), false),
            task_notes: notes_field::notes_area(t!("ui-notes"), window, cx),
            event_alarm: None,
            event_busy: true,
            event_travel: None,
            event_server: Default::default(),
            task_server: Default::default(),
            contact_server: Default::default(),
            note_server: Default::default(),
            free_busy: None,
            meetings: Default::default(),
            public_links: Default::default(),
            held: None,
            server_identities: None,
            server_identity_editor: None,
            threads_completed: Default::default(),
            thread_extras: Default::default(),
            thread_states: Default::default(),
            delivery_states: Default::default(),
            attached_previews: Default::default(),
            deliveries: Default::default(),
            trackable: Default::default(),
            event_zone,
            event_zone_chosen: None,
            fwd_confirm: None,
            fwd_creating: None,
            fwd_prefix,
            fwd_options: HashMap::new(),
            fwd_domain: None,
            fwd_format: None,
            fwd_mailbox: None,
            fwd_editing: None,
            fwd_description,
            pending_new_alias: None,
            pending_assist_settings: false,
            fwd_refreshed: HashMap::new(),
            fwd_reverse: None,
            fwd_contacts: HashMap::new(),
            fwd_contact_search,
            fwd_contact_new,
            fwd_reverse_scroll: ScrollHandle::new(),
            fwd_pages: HashMap::new(),
            fwd_contact_page: 0,
            fwd_open: HashSet::new(),
            fwd_adding: false,
            picker: None,
            picker_subscription: None,
            print_options,
            print_preview: None,
            print_preview_subscription: None,
            attachment_preview: None,
            attachment_preview_subscription: None,
            attachment_preview_item: None,
            snoozed: HashMap::new(),
            snooze_shared: None,
            follow_ups: HashMap::new(),
            follow_up_replies: HashMap::new(),
            follow_ups_checking: false,
            waiting_open: false,
            waking: HashSet::new(),
            server_search: None,
            server_order: None,
            server_order_check: false,
            server_order_wake: false,
            server_order_pending: false,
            server_order_unsupported: HashSet::new(),
            live_list: None,
            live_lists: 0,
            live_unsupported: HashSet::new(),
            filters: HashMap::new(),
            filter_inputs,
            org,
            org_ui,
            junk,
            labels,
            label_ui,
            settings_find,
            retention,
            storage_ui: storage::StorageUi::default(),
            offline,
            remote_folder_ui: remote_folders::RemoteFolderUi::default(),
            control,
            control_ui,
            toolbars,
            lens: inbox_control::Lens::Inbox,
            screened_waiting: 0,
            held_waiting: 0,
            delivery_from: None,
            workspaces,
            ws_ui,
            sorting,
            keys_ui: Default::default(),
            thread_counts: HashMap::new(),
            conversation_index: None,
            list_tree: HashMap::new(),
            open_threads,
            find,
            image_previews: HashMap::new(),
            voice_note: None,
            voice_note_ticking: false,
            body_matches: None,
            undownloaded_search: None,
            indexing: false,
            index_again: false,
            local_results: None,
            virtual_unread: HashMap::new(),
            within: None,
            applying_rules: false,
            templates,
            recipient_rules,
            cloud,
            network,
            configuration,
            developer,
            diag: Default::default(),
            dav_ui: Default::default(),
            pim_move: Default::default(),
            mail_move: Default::default(),
            certificates,
            migration,
            lock,
            app_view: None,
            cal,
            library,
            local_view,
            ext_view: extensions::ExtView::default(),
            contact_panel,
            crm,
            item_editors,
            server_notes: HashMap::new(),
            jmap_shared: HashMap::new(),
            shared_looking: HashSet::new(),
            mobile: mobile::Mobile::new(),
            open_listed: None,
            tabs: tabs::Tabs::new(),
        };
        // Favorites and virtual folders synced from another device find
        // this device's accounts.
        this.org.adopt_accounts(&this.accounts);
        this.update_scope();
        this.load_looks(cx);
        this.load_snoozed();
        this.load_follow_ups();
        this.load_unsubscribed();
        this.backfill_subscriptions(cx);
        this.refresh_previews(cx);
        this.pack_saved_sources(cx);
        this.index_texts(cx);
        this.fill_first_heard(cx);
        this.find_directory_permissions(cx);
        // Interrupted downloads and Sent copies a crash left, off this thread.
        this.task(
            cx,
            |b| {
                b.tidy_files();
                Ok(())
            },
            |_, _, _| {},
        );
        this.filter(cx);
        this.apply_theme(window, cx);
        this.watch_themes(window, cx);
        // A theme file may have changed while Picacho wasn't running.
        this.publish_theme_accent();
        #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
        devdriver::start(window, cx);
        this.watch_inboxes();
        this.sync_contacts_at_start(cx);
        this.sync_calendar_at_start(cx);
        this.apply_motion(cx);
        this.listen_push_failures(cx);
        if this.account.is_some() {
            cx.defer_in(window, |this, w, cx| {
                this.refresh_counts(cx);
                // A tapped notification's mail (it opened Picacho), else
                // back where the person was, else the first mailbox.
                if let Some(target) = crate::display::notify::take_clicked() {
                    this.restore_tabs_only();
                    this.open_notified(target, w, cx);
                } else if this.restore_tabs(w, cx) || this.restore_place(w, cx) {
                } else if this.messages.is_empty() {
                    let first = this.account.clone();
                    this.open_mailbox(first, Folder::Inbox.into(), w, cx);
                } else {
                    this.refresh(cx);
                }
            });
        }
        for a in this.accounts.clone() {
            this.load_avatar(a, cx);
        }
        this.start_local_ai(cx);
        // The extensions a message's menu offers.
        this.load_extensions(cx);
        this.start_team(cx);
        // What waits in the Outbox, for the sidebar (sent by `send_due`).
        this.load_outbox(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(20))
                    .await;
                let checked = this.update(cx, |this, cx| {
                    if this.retired {
                        return false;
                    }
                    this.watch_inboxes();
                    this.check_due(cx);
                    this.send_due(cx);
                    this.share_snoozed(cx);
                    this.share_notes(cx);
                    this.team_replies_tick(cx);
                    this.carry_team_folders(cx);
                    if let Some(m) = this.selected_ref().cloned() {
                        this.check_team(&m, cx);
                    }
                    this.migration_tick(cx);
                    this.retention_tick(cx);
                    this.wake_snoozed(cx);
                    this.check_follow_ups(cx);
                    this.keep_in_touch_tick(cx);
                    this.meetings_tick(cx);
                    this.digest_tick(cx);
                    this.refresh_aliases_due(views::ALIAS_REFRESH, cx);
                    this.show_due_reminders(cx);
                    this.refresh_pushed_pim(cx);
                    this.dav_invitations_tick(cx);
                    this.refresh_jmap_threads(cx);
                    // A workspace's schedule may have turned.
                    this.apply_workspace(true, cx);
                    // And a delivery time come (`manage::delivery`).
                    this.delivery_tick(cx);
                    true
                });
                if !checked.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
        this
    }
    fn colors(&self) -> Colors {
        Colors {
            touch: self.mobile.on,
            ..Colors::new(self.dark, self.accent)
        }
    }
    /// A text size given at the desktop's scale, as drawn here: a phone
    /// reads its own, larger scale (see `Colors::ts`).
    fn ts(&self, size: f32) -> Pixels {
        self.colors().ts(size)
    }
    /// Picacho came to the front (`active`) or left it: the main window's
    /// activation, or on iOS any of its scenes' (an iPad shows several of
    /// its windows, and the lock goes by whether any is in front).
    fn activation_changed(&mut self, active: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.active = active;
        self.lock_activation(active, w, cx);
        // Text copied here (from a message, a sign-in code) reaches
        // other apps as Picacho goes to the background.
        #[cfg(target_os = "android")]
        if !active {
            cx.defer(crate::android::clipboard_to_system);
        }
        if !active {
            self.release_memory_inactive(w, cx);
        }
        // The system's Reduce motion or contrast may have changed meanwhile.
        if active
            && (self.motion == motion::Motion::System || self.contrast == motion::Contrast::System)
        {
            self.refresh_system_motion(cx);
        }
    }
    /// Gives back what the window holds only to be quick while in use, as
    /// it stops being: the database connections' page caches and idle
    /// extra readers (`Store::shrink_memory`, off this thread, as a busy
    /// connection is waited for by none), then the allocator's free pages.
    /// On a phone, where inactive means out of sight, the email's painted
    /// strips go too (painted again when it's back).
    fn release_memory_inactive(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        self.html_view.update(cx, |view, _| view.drop_strips(w));
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let _ = (w, &cx);
        let store = self.backend.store.clone();
        let _ = std::thread::Builder::new()
            .name("picacho-shrink".into())
            .spawn(move || {
                store.shrink_memory();
                crate::manage::memory::release_unused_soon();
            });
    }
    /// Stops checking mail: the window is gone and the background monitor
    /// checks instead. The view is normally dropped with its window; should
    /// anything keep it, it must not check (and announce) alongside the
    /// monitor.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn retire(&mut self) {
        self.retired = true;
        // The monitor writes summaries of arriving mail, and digests, from
        // here on.
        self.summarizing.pause_ahead();
        self.digests.stop();
        // Nothing is read aloud from a window that's gone.
        self.read_aloud.halt();
        self.voice_note = None;
        // Nor are action items read for it.
        self.stop_extracting();
    }
    /// Phones: quits once Trash and Spam are emptied where asked
    /// (`retention::empty_on_exit`, within its limit).
    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn quit_after_emptying(&mut self, cx: &mut Context<Self>) {
        use crate::manage::backend::retention;
        if !retention::empties_on_exit(&self.backend.store, &self.accounts) {
            cx.quit();
            return;
        }
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| {
                Ok(retention::empty_on_exit(
                    &b,
                    &accounts,
                    retention::EXIT_BUDGET,
                ))
            },
            |_, _, cx| cx.quit(),
        );
    }
    /// Quits Picacho (not just the window), unless a message is being sent.
    fn quit_app(&mut self, cx: &mut Context<Self>) {
        if self.closing.is_some() {
            return;
        }
        if self.sending {
            self.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
        } else {
            self.persist_draft(cx);
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            self.begin_closing(Closing::Quit, None, cx);
            #[cfg(any(target_os = "android", target_os = "ios"))]
            self.quit_after_emptying(cx);
        }
    }
    /// The main window is asked to close (its close button, Close Window).
    /// True to close it at once: other windows stay open (a message,
    /// Settings), so Picacho isn't closing. Otherwise the closing cover is
    /// shown and the window goes once it has been seen (`begin_closing`).
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn ask_to_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.closing.is_some() {
            return false;
        }
        if self.sending {
            self.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
            return false;
        }
        self.persist_draft(cx);
        let handle = window.window_handle();
        if cx
            .windows()
            .iter()
            .any(|w| w.window_id() != handle.window_id())
        {
            return true;
        }
        let kind = if shell::hands_over(cx) {
            Closing::Background
        } else {
            Closing::Quit
        };
        window.disable_focus(cx);
        self.begin_closing(kind, Some(handle), cx);
        false
    }
    /// Covers the window, saying Picacho is closing, then (once the cover
    /// has faded in) saves what is waiting to be and tidies the cache, which
    /// used to happen after the window had gone, and finally removes
    /// `window` (the shell then quits, or hands over to the background
    /// process) or, without one, quits.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn begin_closing(
        &mut self,
        kind: Closing,
        window: Option<AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        if self.closing.is_some() {
            return;
        }
        self.closing = Some(kind);
        // Nothing else open over the cover.
        self.menu = None;
        cx.notify();
        let store = self.backend.store.clone();
        let backend = self.backend.clone();
        let accounts = self.accounts.clone();
        cx.spawn(async move |_, cx| {
            let started = std::time::Instant::now();
            // Drawn first: tidying holds the cache, which drawing may read.
            cx.background_executor()
                .timer(CLOSING_FADE + Duration::from_millis(40))
                .await;
            cx.background_executor()
                .spawn(async move {
                    // Trash and Spam emptied where asked, within a limit.
                    use crate::manage::backend::retention;
                    if retention::empties_on_exit(&store, &accounts) {
                        retention::empty_on_exit(&backend, &accounts, retention::EXIT_BUDGET);
                    }
                    // Both again as the app quits, by then with nothing
                    // left to do.
                    store.flush();
                    let _ = store.compact_on_quit();
                })
                .await;
            if let Some(left) = CLOSING_SHOWN.checked_sub(started.elapsed()) {
                cx.background_executor().timer(left).await;
            }
            cx.update(|cx| match window {
                Some(window) => {
                    if window.update(cx, |_, w, _| w.remove_window()).is_err() {
                        cx.quit();
                    }
                }
                None => cx.quit(),
            });
        })
        .detach();
    }
    /// Draws the closing cover over `content` while Picacho closes.
    fn with_closing_cover(
        &mut self,
        content: Stateful<Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(kind) = self.closing else {
            return content;
        };
        // Nothing typed into the window while it goes (Quit from the tray
        // doesn't come through it).
        if window.focused(cx).is_some() {
            window.disable_focus(cx);
        }
        let cover = self.closing_cover(kind, window, cx);
        self.keep_spinning(cx);
        content.child(cover)
    }
    /// While Picacho draws its own title bar: the bar over the closing
    /// cover, unblurred, so the window can still be moved, minimized and
    /// maximized as it closes. Close does nothing more: it is closing.
    fn closing_titlebar(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !window::is_client_decorated(window) {
            return None;
        }
        let c = self.colors();
        let corners = window::window_corners(window);
        let bar = div()
            .id("closing-titlebar")
            .debug_selector(|| "closing-titlebar".into())
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(TITLEBAR_HEIGHT))
            .flex()
            .items_center()
            .pl(px(12.))
            .pr_3()
            .gap_1()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .bg(rgb(c.bg))
            .border_b_1()
            .border_color(rgb(c.border))
            .on_click(window::on_titlebar_double_click)
            .child(img("brand/picacho.svg").w(px(20.)).h(px(17.)))
            .child(
                div()
                    .ml_1()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Picacho"),
            )
            .child(div().flex_1());
        let bar = window::client_titlebar(bar, c, true, |_, _, _| {}, window, cx);
        Some(bar.into_any_element())
    }
    /// The window blurred behind a frosted veil, with what is happening.
    fn closing_cover(
        &self,
        kind: Closing,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let corners = window::window_corners(window);
        let text = match kind {
            Closing::Quit => t!("ui-closing-picacho"),
            Closing::Background => t!("ui-moving-picacho-to-the-background"),
        };
        let still = STILL.with(|s| s.get());
        // What the window showed, blurred (growing as the cover fades in),
        // then the window's own background over it, translucent. Only the
        // wgpu renderer (Linux) draws the blur; elsewhere the background is
        // denser, the content showing through only as faint shapes.
        let blur_at = move |t: f32| {
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    window.paint_backdrop_blur(bounds, corners, px(CLOSING_BLUR * t));
                },
            )
            .size_full()
        };
        let blur = div().absolute().inset_0();
        let blur = if still {
            blur.child(blur_at(1.)).into_any_element()
        } else {
            blur.with_animation(
                "closing-blur",
                Animation::new(CLOSING_FADE).with_easing(ease_out_quint()),
                move |d, t| d.child(blur_at(t)),
            )
            .into_any_element()
        };
        let veil_alpha = if cfg!(any(target_os = "linux", target_os = "freebsd")) {
            0x80
        } else {
            0xd6
        };
        let veil = div()
            .absolute()
            .inset_0()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(rgba((c.bg << 8) | veil_alpha));
        let cover = div()
            .id("closing-cover")
            .debug_selector(|| "closing-cover".into())
            .occlude()
            .on_mouse_down(MouseButton::Left, swallow_press)
            .on_mouse_down(MouseButton::Right, swallow_press)
            .absolute()
            .inset_0()
            .child(blur)
            .child(veil)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .child(closing_logo(c.accent, still))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(spinner(16., c.muted))
                            .child(
                                div()
                                    .text_size(c.ts(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(c.text))
                                    .child(text),
                            ),
                    ),
            )
            .children(self.closing_titlebar(window, cx));
        if still {
            return cover.into_any_element();
        }
        cover
            .with_animation(
                "closing-cover",
                Animation::new(CLOSING_FADE).with_easing(ease_out_quint()),
                |d, t| d.opacity(t),
            )
            .into_any_element()
    }
    /// Shows the interface in `code` (empty: the system's language), in
    /// every window, from now on.
    fn set_language(&mut self, code: String, window: &mut Window, cx: &mut Context<Self>) {
        self.backend
            .store
            .set_preference_soon(crate::i18n::PREFERENCE, &code);
        crate::i18n::set_preference(Some(&code));
        // The phone's own text for Picacho (notifications, widgets) follows,
        // and the widgets' text from the snapshot.
        #[cfg(target_os = "android")]
        crate::android::set_language(&code, true);
        crate::manage::widgets::publish_soon(self.backend.store.clone());
        // What was worded once: the app's menus, the tray's.
        cx.set_menus(menus());
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        super::tray::relabel();
        // iOS's notification buttons, and the text fields' placeholders.
        #[cfg(target_os = "ios")]
        crate::ios::register_categories();
        reword_placeholders(window, cx);
        // A right-to-left language lays the windows out mirrored.
        apply_layout_direction(cx);
        cx.refresh_windows();
    }
    /// Lays the interface out in `code`'s direction ("ltr", "rtl"; empty:
    /// the language's), in every window, from now on.
    fn set_layout_direction(&mut self, code: String, cx: &mut Context<Self>) {
        let code = match code.as_str() {
            "ltr" | "rtl" => code,
            _ => String::new(),
        };
        self.backend
            .store
            .set_preference_soon(crate::i18n::DIRECTION_PREFERENCE, &code);
        crate::i18n::set_direction(Some(&code));
        apply_layout_direction(cx);
        cx.notify();
    }
    /// Writes mail (quotes, invitations, read receipts) in `code` (empty:
    /// the interface's language), from now on.
    fn set_outgoing_language(&mut self, code: String, cx: &mut Context<Self>) {
        self.backend
            .store
            .set_preference_soon(crate::i18n::OUTGOING_PREFERENCE, &code);
        crate::i18n::set_outgoing(Some(&code));
        cx.notify();
    }
    fn set_background(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::background::PREFERENCE;
        self.background = on;
        // The background process quits at once without it.
        if !on && self.start_in_background {
            self.set_start_in_background(false, cx);
        }
        // Read back at once (the shell reads it when the last window closes).
        self.backend
            .store
            .set_preference_soon(PREFERENCE, if on { "true" } else { "false" });
        #[cfg(target_os = "android")]
        crate::android::set_background(on);
        #[cfg(target_os = "ios")]
        crate::ios::set_background(on);
        // The session bus starts the background process for a push only
        // while it may run.
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        crate::manage::unified_push::reconcile();
        cx.notify();
    }
    /// Reads the system's Reduce motion and contrast again (off the UI
    /// thread: on desktops it may ask a system tool or the desktop portal),
    /// and applies them if they changed.
    fn refresh_system_motion(&mut self, cx: &mut Context<Self>) {
        let (choice, contrast) = (self.motion, self.contrast);
        cx.spawn(async move |this, cx| {
            // Both may run commands (defaults, gsettings) or ask over D-Bus:
            // off the window.
            let (reduced, more) = cx
                .background_executor()
                .spawn(async move { (choice.reduced(), contrast.more()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.motion == choice && this.contrast == contrast {
                    Self::set_motion(reduced, cx);
                    // Media Queries 5 §11.3, §11.4: as emails see them.
                    motion::set_email_preferences(reduced, more);
                }
            });
        })
        .detach();
    }
    fn set_motion(reduced: bool, cx: &mut Context<Self>) {
        STILL.with(|s| s.set(reduced));
        cx.set_reduce_motion(reduced);
        cx.notify();
    }
    /// Tells GPUI, and the spinners, whether to reduce motion.
    fn apply_motion(&mut self, cx: &mut Context<Self>) {
        if self.motion == motion::Motion::System || self.contrast == motion::Contrast::System {
            // Read without holding up the window.
            self.refresh_system_motion(cx);
            return;
        }
        let reduced = self.motion.reduced();
        Self::set_motion(reduced, cx);
        motion::set_email_preferences(reduced, self.contrast.more());
    }
    /// Starts Picacho in the background at sign-in, or no longer: the
    /// system's login item is registered (or removed) off the window, and
    /// put back as it was if that fails. Running in the background comes on
    /// with it, as the background process needs it.
    fn set_start_in_background(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::background::STARTUP_PREFERENCE;
        if on && !self.background {
            self.set_background(true, cx);
        }
        self.start_in_background = on;
        self.backend
            .store
            .set_preference_soon(STARTUP_PREFERENCE, if on { "true" } else { "false" });
        cx.notify();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let dir = self.backend.store.path.clone();
            cx.spawn(async move |this, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move { super::autostart::set(&dir, on) })
                    .await;
                if let Err(e) = result {
                    let _ = this.update(cx, |this, cx| {
                        // Changed again meanwhile: that change stands.
                        if this.start_in_background != on {
                            return;
                        }
                        this.start_in_background = !on;
                        this.backend.store.set_preference_soon(
                            STARTUP_PREFERENCE,
                            if on { "false" } else { "true" },
                        );
                        this.notice(
                            t!(
                                "settings-couldnt-change-starting-at-sign-in",
                                error = e.to_string()
                            ),
                            true,
                            cx,
                        );
                    });
                }
            })
            .detach();
        }
    }
    fn set_tray_icon(&mut self, on: bool, cx: &mut Context<Self>) {
        use crate::manage::background::TRAY_PREFERENCE;
        self.tray_icon = on;
        self.backend
            .store
            .set_preference_soon(TRAY_PREFERENCE, if on { "true" } else { "false" });
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        cx.defer(shell::update_tray);
        cx.notify();
    }
    fn set_app_badge(&mut self, on: bool, cx: &mut Context<Self>) {
        self.app_badge = on;
        self.backend
            .store
            .set_preference_soon(super::badge::PREFERENCE, if on { "true" } else { "false" });
        // Shown or cleared now, off the main thread (the preference may
        // be read from the database).
        let store = self.backend.store.clone();
        cx.background_executor()
            .spawn(async move { super::badge::refresh(&store) })
            .detach();
        cx.notify();
    }
    fn account_of(&self, m: &Mail) -> Option<Account> {
        self.accounts.iter().find(|a| a.id == m.account).cloned()
    }
    /// The open mailbox's account. In All Accounts or an alias's view, the
    /// first mailbox it draws from, which new messages are sent from.
    fn current_account(&self) -> Option<Account> {
        let id = self.account.as_ref()?;
        let id = if fwd::is_view(id) {
            self.scope.accounts.first()?
        } else {
            id
        };
        self.accounts.iter().find(|a| &a.id == id).cloned()
    }
    fn selected_mail(&self) -> Option<Mail> {
        self.selected_ref().cloned()
    }
    /// The open message, without copying its body.
    fn selected_ref(&self) -> Option<&Mail> {
        let id = self.selected.as_ref()?;
        self.messages.find(id).map(|m| &**m)
    }
    fn value(state: &impl TextField, cx: &App) -> String {
        state.field_text(cx)
    }
    fn set(state: &impl TextField, value: impl Into<SharedString>, w: &mut Window, cx: &mut App) {
        state.field_set(value.into(), w, cx);
    }
    /// `draw`, drawn again once the text fields not made yet that it
    /// drew are made (`LazyInput`): for drawing the app's pages in a window
    /// of their own (Settings, an editor).
    fn drawn_with_fields<T>(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        mut draw: impl FnMut(&mut Self, &mut Window, &mut Context<Self>) -> T,
    ) -> T {
        LazyInput::any_wanted();
        let drawn = draw(self, w, cx);
        if !LazyInput::any_wanted() {
            return drawn;
        }
        drop(drawn);
        LazyInput::realize_all(
            self.lazy_inputs()
                .into_iter()
                .chain(self.meetings.inputs())
                .chain(self.public_links.inputs())
                .chain(self.proton_ui.inputs())
                .chain(self.security_ui.inputs())
                .chain(self.drive_ui.inputs())
                .chain(self.pass_ui.inputs())
                .chain(self.tuta_calendars.inputs())
                .chain(self.dav_calendars.inputs())
                .chain(self.tuta_ui.inputs())
                .chain(self.tuta_security.inputs())
                .chain(self.tuta_templates.inputs())
                .chain(self.contact_extras.lazy())
                .chain(self.event_extras.lazy()),
            w,
            cx,
        );
        let drawn = draw(self, w, cx);
        LazyInput::any_wanted();
        drawn
    }
    /// The text fields made when first needed (`LazyInput`).
    fn lazy_inputs(&self) -> [&LazyInput; 43] {
        [
            &self.dav_ui.app_name,
            &self.dav_ui.port,
            &self.autocrypt_reset,
            &self.calendar_url,
            &self.calendar_user,
            &self.calendar_client_id,
            &self.client_cert_password,
            &self.collection_name,
            &self.contact_anniversary,
            &self.contact_birthday,
            &self.contact_birth_place,
            &self.contact_death_date,
            &self.contact_death_place,
            &self.contact_gender,
            &self.contact_language,
            &self.contact_name,
            &self.contact_note,
            &self.contact_org,
            &self.contacts_url,
            &self.contacts_user,
            &self.contacts_client_id,
            &self.contact_title,
            &self.event_end,
            &self.event_location,
            &self.event_start,
            &self.event_title,
            &self.fwd_server,
            &self.hw_module,
            &self.hw_pin,
            &self.junk_filter_input,
            &self.key_check_input,
            &self.key_lookup,
            &self.key_passphrase,
            &self.relay_domains_input,
            &self.remote_sender_input,
            &self.storage_limit_input,
            &self.share_search,
            &self.task_due,
            &self.task_title,
            &self.tracker_input,
            &self.working_from,
            &self.working_until,
            &self.za_password_input,
        ]
    }
    fn mailbox(&self) -> Mailbox {
        if self.folder == Folder::Other {
            Mailbox::Remote(self.remote.clone())
        } else {
            Mailbox::Standard(self.folder)
        }
    }
    fn mailbox_label(&self) -> String {
        if let Some(results) = &self.local_results {
            return match &results.saved {
                Some(saved) => saved.name.clone(),
                None => t!("ui-results-on-this-computer").into(),
            };
        }
        if self.waiting_open {
            return t!("ui-waiting-for").into();
        }
        if self.folder != Folder::Other {
            return self.folder.label().into();
        }
        self.account
            .as_ref()
            .and_then(|id| self.folders.get(id))
            .and_then(|fs| fs.iter().find(|f| f.name == self.remote))
            .map(|f| f.label.clone())
            .unwrap_or_else(|| self.remote.clone())
    }
    /// Recomputes the visible list, keeping the scroll on the same message.
    /// Works out which of the open mailbox's accounts' mail has a code or
    /// tells of a package, in the background, when the search asks for
    /// either and mail changed since; the list is filtered again with it.
    /// Until then, a message's subject and preview decide.
    fn load_mail_kinds(&mut self, cx: &mut Context<Self>) {
        let query = Self::value(&self.search, cx);
        if self.mail_kinds_loading || !crate::manage::search::Search::parse(&query).wants_kinds() {
            return;
        }
        let Some(open) = self.account.clone() else {
            return;
        };
        let accounts = if fwd::is_view(&open) {
            self.scope.accounts.clone()
        } else {
            vec![open]
        };
        let read = MailKindsRead {
            revisions: accounts
                .iter()
                .map(|a| self.backend.store.list_revision(a))
                .collect(),
            accounts,
            // As the Summary reads, so what it found is used.
            parcel_model: self.find_parcels && self.parcel_model.is_some(),
            code_model: self.hide_codes,
        };
        if self.mail_kinds_read.as_ref() == Some(&read) {
            return;
        }
        // What was worked out the same way is kept: only new mail is read.
        let previous = self.mail_kinds.clone().filter(|_| {
            self.mail_kinds_read
                .as_ref()
                .is_some_and(|r| r.same_way(&read))
        });
        self.mail_kinds_loading = true;
        let (accounts, use_model, use_detector) =
            (read.accounts.clone(), read.parcel_model, read.code_model);
        self.task(
            cx,
            move |b| {
                let model = use_model
                    .then(|| crate::manage::local_ai::parcel_confirmer(&b.store).ok())
                    .flatten();
                let detector = use_detector
                    .then(|| crate::manage::local_ai::otp_detector(&b.store).ok())
                    .flatten();
                b.store.mail_kinds(
                    &accounts,
                    model.as_ref(),
                    detector.as_ref(),
                    previous.as_deref(),
                )
            },
            move |this, result, cx| {
                this.mail_kinds_loading = false;
                match result {
                    Ok(kinds) => {
                        this.mail_kinds = Some(Arc::new(kinds));
                        this.mail_kinds_read = Some(read);
                        this.filter(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }
    fn filter(&mut self, cx: &App) {
        let anchor = self.scroll_anchor();
        self.apply_filter(cx);
        if let Some(anchor) = anchor {
            self.restore_scroll(anchor);
        }
    }
    /// Scrolls the message list to its first row now.
    fn scroll_list_to_top(&self) {
        self.list_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(0.)));
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
    }
    fn apply_filter(&mut self, cx: &App) {
        let query = Self::value(&self.search, cx).trim().to_owned();
        // Sorted into the inbox's tabs, or searched by category.
        // Not lowercased first: `OR` is an operator, `or` a word.
        let wants_categories = crate::manage::search::Search::parse(&query).wants_categories();
        let sorter = self.sort_listed(wants_categories);
        let now = chrono::Local::now();
        let holding_any = self.control.holding(&now);
        let inputs = self.pass_inputs(&query, sorter.is_some(), holding_any.as_ref());
        self.judge_rows(inputs);
        if sorter.is_some() && self.shows_categories() {
            self.count_tabs(holding_any.as_ref());
        }
        // The Quick Filter bar's toggles and text.
        let quick = &self.quick.criteria;
        let quick_on = quick.active();
        let (contacts, quick_body) = self.quick.lookup();
        let look = quick_filter::Lookup {
            open: self.selected.as_deref(),
            contacts,
            body: quick_body,
        };
        let subs_open = self.subs_open;
        let hides_reading = self.hides_reading(&query);
        let extras = &self.thread_extras;
        let listed = &self.messages;
        let entries = listed.entries();
        let keep = |i: usize| {
            let (e, v) = (&entries[i], listed.verdict(i));
            if extras.contains(&*e.id) || !v.within() || !v.waited() {
                return false;
            }
            // Placeholders have nothing to match yet; they show only in the
            // whole, unsearched list, where they hold their messages' places.
            (!e.pending() || (!quick_on && query.is_empty()))
                && (!quick_on || (quick.keeps_entry(e, &look) && v.quick_text()))
                && v.matched()
                // Views leave out mail of aliases shown on their own, or list
                // only an alias's mail.
                // A subscription's mail is listed whole, as its counts are.
                && (e.pending() || subs_open || v.admitted())
                // A team folder's notes message, which Picacho keeps there.
                && !crate::manage::backend::team::is_notes_message(e.labels())
                && !(hides_reading && self.in_reading(e))
        };
        self.visible = (0..entries.len()).filter(|&i| keep(i)).collect();
        self.find_tag_choices();
        // A search looks in every tab, as Gmail's does.
        if sorter.is_some() && query.is_empty() && self.shows_categories() {
            self.keep_tab();
        }
        // VIPs' mail, or the Screener's; the inbox without the Screener's.
        self.keep_lens(!query.is_empty());
        let entries = self.messages.entries();
        // Mail a search found on a server is added at the list's end.
        if !query.is_empty() {
            self.visible.sort_by(|&a, &b| {
                let (a, b) = (&entries[a], &entries[b]);
                b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id))
            });
        }
        // Newest first so far; the order chosen, stably over that. By a
        // name, in one folder, the server's order where it gave one; by
        // subject or size where it places rows not listed yet.
        self.server_order_pending = self
            .list_sort
            .server_sort()
            .is_some_and(|by| !by.needs_display())
            && self.visible.iter().any(|&i| entries[i].pending());
        let order_key = self.server_order_key();
        if self
            .server_order
            .as_ref()
            .is_some_and(|o| Some(&o.key) != order_key.as_ref())
        {
            self.server_order = None;
        }
        let ranks = self.server_order.as_ref().and_then(|o| o.ranks.as_ref());
        let listed = &self.messages;
        self.list_sort.apply_with(
            listed.entries(),
            &|i| listed.verdict(i).rank,
            &mut self.visible,
            self.selected.as_deref(),
            ranks,
        );
        self.server_order_check = order_key.is_some();
        self.organize_rows();
        if !self.selection.is_empty() {
            let messages = &self.messages;
            self.selection.retain(|id| messages.contains(id));
        }
        // Mail waiting for its delivery isn't in the inbox yet.
        let holding = holding_any
            .filter(|_| self.folder == Folder::Inbox || self.hides_held(!query.is_empty()));
        let listed = &self.messages;
        self.loaded_unread = listed
            .entries()
            .iter()
            .enumerate()
            .filter(|&(i, e)| {
                let v = listed.verdict(i);
                e.unread()
                    && v.admitted()
                    && !holding.as_ref().is_some_and(|h| held(h, e, v))
                    && !(hides_reading && self.in_reading(e))
            })
            .count();
        self.list_revision += 1;
        self.sync_selecting();
    }
    /// What the row pass works out verdicts from now (`verdicts.rs`):
    /// `query` typed, the inbox tabs' sorter used (`sorter_used`), and mail
    /// held for its delivery (`holding`).
    fn pass_inputs(
        &self,
        query: &str,
        sorter_used: bool,
        holding: Option<&crate::manage::delivery::Holding>,
    ) -> verdicts::PassInputs {
        let server = self
            .current_server_search(query)
            .filter(|s| !s.running && s.error.is_none())
            .map(|s| s.ids.clone());
        // Messages whose downloaded text matched, from the local index.
        let body = self
            .body_matches
            .as_ref()
            .filter(|(q, _)| *q == query)
            .and_then(|(_, ids)| ids.clone());
        // Waiting For lists only the sent mail still waited on.
        let waited = self.waiting_open.then(|| self.waited_on());
        let screening = self.control.screener.enabled && self.sorting.known_ready();
        let vips =
            self.lens == inbox_control::Lens::Vips || holding.is_some_and(|h| h.vips_immediate);
        verdicts::PassInputs {
            query: query.to_owned(),
            kinds: self.mail_kinds.clone(),
            accounts: self
                .accounts
                .iter()
                .map(|a| {
                    [
                        a.id.clone(),
                        a.email.clone(),
                        a.name.clone(),
                        a.nickname.clone(),
                    ]
                })
                .collect(),
            server,
            body,
            quick: self
                .quick
                .criteria
                .active()
                .then(|| (self.quick.criteria.clone(), self.quick.body_hits())),
            // A virtual folder lists only the mail of the folders it looks in.
            within: self
                .local_results
                .as_ref()
                .and_then(|r| r.saved.clone())
                .filter(|s| !s.folders.is_empty()),
            waited,
            scope: self.scope.clone(),
            sorter: (sorter_used || screening).then(|| self.sorting.generation()),
            tabs: sorter_used,
            control: (screening || vips).then(|| self.control.clone()),
            screening,
            vips,
            ranked: self
                .list_sort
                .field
                .by_text()
                .then_some(self.list_sort.field),
        }
    }
    /// Whether a search part of verdicts depends on rows: a search typed,
    /// or the Quick Filter bar's text.
    pub(super) fn searched(&self) -> bool {
        self.passes
            .inputs
            .as_ref()
            .is_some_and(|i| !i.query.trim().is_empty() || i.quick.is_some())
    }
    /// Takes in the row pass's inputs now: where they changed, the
    /// verdicts they decide are stale (`Passes::epoch`, or only the search
    /// part's, `Passes::query_epoch`).
    fn take_pass_inputs(&mut self, inputs: verdicts::PassInputs) {
        let next = |e: u32| e.wrapping_add(1).max(1);
        match &self.passes.inputs {
            Some(old) if old.same_rest(&inputs) => {
                if old.same_query(&inputs) {
                    return;
                }
                self.passes.query_epoch = next(self.passes.query_epoch);
            }
            _ => {
                self.passes.epoch = next(self.passes.epoch);
                self.passes.query_epoch = next(self.passes.query_epoch);
            }
        }
        self.passes.inputs = Some(inputs);
    }
    /// The rows whose verdicts are stale: those to judge whole, and those
    /// whose search part alone is (`Passes`). An order by text places
    /// every row among the others: then all are judged whole.
    fn stale_rows(&self) -> (Vec<usize>, Vec<usize>) {
        let (epoch, query_epoch) = (self.passes.epoch, self.passes.query_epoch);
        let (mut whole, mut query) = (Vec::new(), Vec::new());
        for i in 0..self.messages.len() {
            let v = self.messages.verdict(i);
            if v.epoch != epoch {
                whole.push(i);
            } else if v.query_epoch != query_epoch {
                query.push(i);
            }
        }
        let ranked = self
            .passes
            .inputs
            .as_ref()
            .is_some_and(|i| i.ranked.is_some());
        if ranked && !whole.is_empty() {
            whole = (0..self.messages.len()).collect();
            query.clear();
        }
        (whole, query)
    }
    /// Runs `then` once the rows of the listed messages `ids` are held:
    /// where many aren't (a large selection far down a long list), after
    /// reading them off the window's thread, so the window doesn't wait on
    /// the store; true then, and the caller does nothing more now. A few
    /// are read as they're asked for (`Listed::picked_rows`).
    fn wait_for_rows(
        &mut self,
        ids: &[String],
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) -> bool {
        // Called again by `then`: what's read is held now.
        if std::mem::take(&mut self.rows_read) {
            return false;
        }
        let missing: Vec<Arc<str>> = ids
            .iter()
            .filter_map(|id| self.messages.position(id))
            .filter(|&i| self.messages.row(i).is_none())
            .map(|i| self.messages.entries()[i].id.clone())
            .collect();
        if missing.len() <= READ_AT_ONCE {
            return false;
        }
        let Some(loader) = self.messages.loader() else {
            return false;
        };
        let job = cx.background_executor().spawn(async move {
            let ids: Vec<&str> = missing.iter().map(|id| &**id).collect();
            loader.read(&ids)
        });
        cx.spawn(async move |this, cx| {
            let rows = job.await;
            let _ = this.update(cx, |this, cx| {
                for row in rows {
                    if let Some(i) = this.messages.position(&row.id) {
                        this.messages.hold(i, row);
                    }
                }
                this.rows_read = true;
                then(this, cx);
                this.rows_read = false;
                cx.notify();
            });
        })
        .detach();
        true
    }
    /// Works out the verdicts the list lacks for `inputs` (`verdicts.rs`):
    /// at once for rows held, the rest off the window's thread
    /// (`judge_in_background`).
    fn judge_rows(&mut self, inputs: verdicts::PassInputs) {
        self.take_pass_inputs(inputs);
        let (epoch, query_epoch) = (self.passes.epoch, self.passes.query_epoch);
        let (whole, query) = self.stale_rows();
        if whole.is_empty() && query.is_empty() {
            return;
        }
        let held = |rows: &[usize]| -> Vec<usize> {
            rows.iter()
                .copied()
                .filter(|&i| self.messages.row(i).is_some())
                .collect()
        };
        let (whole_held, query_held) = (held(&whole), held(&query));
        let Some(inputs) = self.passes.inputs.as_ref() else {
            return;
        };
        let ranked = inputs.ranked.is_some();
        let sorter = self.sorting.sorter.clone();
        let search = inputs.search(Some(sorter.clone()));
        // The search part of rows not held, where what the list keeps of
        // them decides it (`is:unread`, `folder:`…): none read for it.
        let mut unread_rows = 0;
        if query_held.len() < query.len() {
            for &i in &query {
                if self.messages.row(i).is_some() {
                    continue;
                }
                let probe = self.messages.entries()[i].probe();
                match inputs.query_of_listed(&search, &probe) {
                    Some(bits) => {
                        let v = self.messages.verdict(i).with_query(bits, query_epoch);
                        self.messages.set_verdict(i, v);
                    }
                    None => unread_rows += 1,
                }
            }
        }
        self.passes.wanted = whole_held.len() < whole.len() || unread_rows > 0;
        // Ranks are of every row together: worked out off the window's
        // thread where some aren't held.
        let judged = if ranked && whole_held.len() < whole.len() {
            Vec::new()
        } else {
            let rows: Vec<&Mail> = whole_held
                .iter()
                .filter_map(|&i| self.messages.row(i))
                .map(|m| &**m)
                .collect();
            inputs.judge(&search, Some(&sorter), &rows, epoch, query_epoch)
        };
        let rows: Vec<&Mail> = query_held
            .iter()
            .filter_map(|&i| self.messages.row(i))
            .map(|m| &**m)
            .collect();
        let queried = inputs.judge_query(&search, &rows);
        drop(rows);
        for (&i, v) in whole_held.iter().zip(judged) {
            self.messages.set_verdict(i, v);
        }
        for (&i, bits) in query_held.iter().zip(queried) {
            let v = self.messages.verdict(i).with_query(bits, query_epoch);
            self.messages.set_verdict(i, v);
        }
    }
    /// Works out, off the window's thread, the verdicts of rows not held
    /// (`judge_rows` left them), reading their rows from the store: whole,
    /// or for the search alone only those whose stored JSON may match
    /// (`PassInputs::may_match`). The list is filtered again with them.
    /// One pass at a time.
    pub(super) fn judge_in_background(&mut self, cx: &mut Context<Self>) {
        if !self.passes.wanted || self.passes.running {
            return;
        }
        self.passes.wanted = false;
        let Some(inputs) = self.passes.inputs.clone() else {
            return;
        };
        let (epoch, query_epoch) = (self.passes.epoch, self.passes.query_epoch);
        let (whole, query) = self.stale_rows();
        if whole.is_empty() && query.is_empty() {
            return;
        }
        let ids = |rows: &[usize]| -> Vec<Arc<str>> {
            rows.iter()
                .map(|&i| self.messages.entries()[i].id.clone())
                .collect()
        };
        let held = |rows: &[usize]| -> Vec<Option<MailRow>> {
            rows.iter()
                .map(|&i| self.messages.row(i).cloned())
                .collect()
        };
        let (whole_ids, whole_held) = (ids(&whole), held(&whole));
        let (query_ids, query_held) = (ids(&query), held(&query));
        let loader = self.messages.loader();
        let sorter = self.sorting.sorter.clone();
        self.passes.running = true;
        let job = cx.background_executor().spawn(async move {
            let search = inputs.search(Some(sorter.clone()));
            // Rows read whole, or only where they may match the search.
            let read = |ids: &[Arc<str>], held: Vec<Option<MailRow>>, test: Option<&RowTest>| {
                let missing: Vec<&str> = ids
                    .iter()
                    .zip(&held)
                    .filter(|(_, r)| r.is_none())
                    .map(|(id, _)| &**id)
                    .collect();
                let found = match (&loader, test) {
                    (None, _) => Vec::new(),
                    (Some(l), None) => l.read(&missing),
                    (Some(l), Some(test)) => l.read_where(&missing, test),
                };
                let mut found: HashMap<String, MailRow> =
                    found.into_iter().map(|r| (r.id.clone(), r)).collect();
                ids.iter()
                    .zip(held)
                    .map(|(id, row)| row.or_else(|| found.remove(&**id)))
                    .collect::<Vec<Option<MailRow>>>()
            };
            let rows = read(&whole_ids, whole_held, None);
            let found: Vec<&Mail> = rows.iter().flatten().map(|m| &**m).collect();
            let mut judged = inputs
                .judge(&search, Some(&sorter), &found, epoch, query_epoch)
                .into_iter();
            // A row gone from the store meanwhile is judged as nothing, so
            // it isn't asked for again; the next list leaves it out.
            let whole: Vec<verdicts::Verdict> = rows
                .iter()
                .map(|r| match r {
                    Some(_) => judged.next().unwrap_or_default(),
                    None => verdicts::Verdict::nothing(epoch, query_epoch),
                })
                .collect();
            let words = inputs.words();
            let test = |id: &str, data: &str| inputs.may_match(&search, &words, id, data);
            let rows = read(&query_ids, query_held, Some(&test));
            let found: Vec<&Mail> = rows.iter().flatten().map(|m| &**m).collect();
            let mut judged = inputs.judge_query(&search, &found).into_iter();
            // Passed over (or gone): matching nothing.
            let query: Vec<u8> = rows
                .iter()
                .map(|r| match r {
                    Some(_) => judged.next().unwrap_or_default(),
                    None => 0,
                })
                .collect();
            (whole_ids, whole, query_ids, query)
        });
        cx.spawn(async move |this, cx| {
            let (whole_ids, whole, query_ids, query) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.passes.running = false;
                if this.passes.epoch == epoch {
                    for (id, v) in whole_ids.iter().zip(whole) {
                        if let Some(i) = this.messages.position(id) {
                            this.messages.set_verdict(i, v);
                        }
                    }
                    if this.passes.query_epoch == query_epoch {
                        for (id, bits) in query_ids.iter().zip(query) {
                            if let Some(i) = this.messages.position(id)
                                && this.messages.verdict(i).epoch == epoch
                            {
                                let v = this.messages.verdict(i).with_query(bits, query_epoch);
                                this.messages.set_verdict(i, v);
                            }
                        }
                    }
                }
                this.filter(cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// Reloads sidebar unread counts and download progress from the cache.
    /// Requests made while one runs are coalesced into a single follow-up,
    /// spaced out so a running download does not query on every batch.
    fn refresh_counts(&mut self, cx: &mut Context<Self>) {
        // Mail changed: who is written to may have too.
        self.load_known(cx);
        // And the address book, for the Quick Filter's Contacts.
        self.load_quick_contacts(cx);
        if self.counts_running {
            self.counts_again = true;
            return;
        }
        self.counts_running = true;
        let store = self.backend.store.clone();
        // All Accounts counts only the workspace's.
        let accounts = self.workspace_accounts();
        let forwarding = self.forwarding.clone();
        let all_mail = self.shows_all_mail();
        let now = chrono::Utc::now().timestamp();
        // Each account's range, and its folders' own (`offline_policy`).
        let offline_accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| a.provider != Provider::Pop3)
            .cloned()
            .collect();
        // Virtual folders of unread mail show how much is in them.
        let scopes = self.virtual_scopes();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    use crate::manage::offline_policy::{OfflinePolicies, Plan};
                    let policies = OfflinePolicies::load(&store);
                    let offline: Vec<(String, Plan)> = offline_accounts
                        .iter()
                        .map(|a| (a.id.clone(), Plan::for_account(a, &policies, now)))
                        .filter(|(_, plan)| plan.downloads_any())
                        .collect();
                    let virtual_unread = virtual_folders::count_unread(&store, scopes);
                    let mut raw = store.unread_counts()?;
                    // Mail waiting for its delivery isn't counted yet.
                    crate::manage::delivery::without_held(&store, &mut raw, &chrono::Local::now());
                    // Recipients are only read when an alias has a view of its own.
                    let rows = if fwd::separate_views(&forwarding).is_empty() {
                        Vec::new()
                    } else {
                        store.unread_recipients()?
                    };
                    // Unread counts changed, so may the widgets: published
                    // after (and apart from) the counts, which don't wait.
                    crate::manage::widgets::publish_soon(store.clone());
                    Ok::<_, anyhow::Error>((
                        fwd::view_counts(raw, &rows, &accounts, &forwarding, all_mail),
                        store.download_counts_planned(
                            crate::sync::transport::MAX_MESSAGE,
                            &offline,
                        )?,
                        virtual_unread,
                    ))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Ok((unread, (total, missing), virtual_unread)) = result {
                    if this.virtual_unread != virtual_unread {
                        this.virtual_unread = virtual_unread;
                        cx.notify();
                    }
                    let paused = missing > 0 && !this.download.active;
                    if this.unread != unread
                        || this.download.total != total
                        || this.download.missing != missing
                        || this.download.paused != paused
                    {
                        this.unread = unread;
                        this.download.total = total;
                        this.download.missing = missing;
                        this.download.paused = paused;
                        this.announce_download(cx);
                        cx.notify();
                    }
                }
            });
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.counts_running = false;
                if std::mem::take(&mut this.counts_again) {
                    this.refresh_counts(cx);
                }
            });
        })
        .detach();
    }
    /// Each account and mailbox has its own in-flight request. UI work and
    /// another account's slow server never suppress a due inbox check.
    fn check_due(&mut self, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        for a in self.accounts.clone() {
            let every = Duration::from_secs(u64::from(a.sync.refresh_minutes) * 60);
            if a.sync.refresh_minutes == 0
                || self.account_blocked(&a.id)
                // The server is limiting this account; wait it out.
                || self.backend.throttled_until(&a.id).is_some()
                || self
                    .last_check
                    .get(&a.id)
                    .is_some_and(|t| now.duration_since(*t) < every)
            {
                continue;
            }
            if self.account.as_ref() == Some(&a.id) && self.folder != Folder::Drafts {
                self.refresh(cx);
                if self.folder == Folder::Inbox {
                    continue;
                }
            }
            self.check_inbox(a, cx);
        }
    }
    /// Keeps an IDLE watch on each IMAP account's inbox, so new mail shows
    /// at once rather than at the next check; ends watches of accounts that
    /// are gone or can't sign in. Polling carries on regardless.
    fn watch_inboxes(&mut self) {
        if self.retired {
            return;
        }
        let watching = self.backend.watching();
        for id in &watching {
            let keep = self.accounts.iter().any(|a| &a.id == id) && !self.account_blocked(id);
            if !keep {
                self.backend.stop_watching(id);
            }
        }
        for a in &self.accounts {
            if a.provider == Provider::Pop3
                || a.incoming_host.is_empty()
                || watching.contains(&a.id)
                || self.account_blocked(&a.id)
            {
                continue;
            }
            let (pushed, id) = (self.pushed.clone(), a.id.clone());
            self.backend.watch_inbox(a, move |mailbox| {
                drop(pushed.unbounded_send((id.clone(), mailbox)))
            });
        }
        self.watch_open_folder();
    }
    /// Pushes the mailbox open in the window too (IDLE on a connection of
    /// its own), unless its account's inbox watcher already hears about
    /// every mailbox (NOTIFY). Other accounts' folder watches end.
    fn watch_open_folder(&mut self) {
        if self.retired {
            return;
        }
        let open = self
            .account
            .clone()
            .filter(|id| !fwd::is_view(id))
            .filter(|_| !self.folder.is_virtual() && self.folder != Folder::Drafts);
        for a in self.accounts.iter().filter(|a| !a.incoming_host.is_empty()) {
            let mailbox = (open.as_ref() == Some(&a.id) && !self.account_blocked(&a.id))
                .then(|| self.mailbox());
            let (pushed, id) = (self.pushed.clone(), a.id.clone());
            self.backend.watch_folder(a, mailbox, move |mailbox| {
                drop(pushed.unbounded_send((id.clone(), mailbox)))
            });
        }
    }
    /// The server reported a change in one of an account's mailboxes (IDLE,
    /// NOTIFY): check it now, as the regular check would.
    fn on_push(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if self.account_blocked(&id) {
            return;
        }
        let open = self.shows(&id) && self.mailbox() == mailbox;
        if open && self.account.as_ref() == Some(&id) {
            self.refresh(cx);
        } else if mailbox == Mailbox::Standard(Folder::Inbox) {
            self.check_inbox(a, cx);
        } else if mailbox.folder() != Folder::Drafts {
            // Other mailboxes keep their counts current.
            self.sync_mailbox(a, mailbox, 100, cx);
        }
    }
    fn check_inbox(&mut self, a: Account, cx: &mut Context<Self>) {
        self.sync_mailbox(a, Folder::Inbox.into(), 100, cx);
    }
    /// Remembers unread inbox mail and announces any that is new since the
    /// last check. The first check after launch only records what is there.
    /// Returns the new mail, for the junk filter, blocked senders, muted
    /// conversations and rules to apply to (`apply_arrival_rules`), and
    /// what would be announced but waits for the junk filter's verdicts
    /// (announced by `apply_arrival_rules` once they are known).
    fn note_inbox(&mut self, id: &str, messages: &[Mail]) -> (Vec<Mail>, Vec<Mail>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return (Vec::new(), Vec::new());
        };
        let first = !self.known.contains_key(id);
        let known = self.known.entry(id.to_owned()).or_default();
        let recent = chrono::Utc::now().timestamp() - 2 * 86400;
        let fresh: Vec<&Mail> = messages
            .iter()
            .filter(|m| m.unread && m.date > recent && !known.contains(&m.id))
            .collect();
        let present: HashSet<&String> = messages.iter().map(|m| &m.id).collect();
        known.retain(|m| present.contains(m));
        known.extend(messages.iter().filter(|m| m.unread).map(|m| m.id.clone()));
        let arrived: Vec<Mail> = fresh.iter().map(|m| (*m).clone()).collect();
        // Proton's pushes announce mail for accounts that take them.
        if first || !a.sync.notify || a.pushes_new_mail() || self.active || self.retired {
            return (arrived, Vec::new());
        }
        // Blocked, muted and filed away by a rule: not announced; nor,
        // where only Primary is, mail sorted into another tab. Only asked
        // when it would be announced: deciding the tab looks at the whole
        // message (with the category model, where it's on), which for the
        // first check's unread mail held up the window at launch.
        let fresh: Vec<&Mail> = fresh.into_iter().filter(|m| self.announces(m)).collect();
        if fresh.is_empty() {
            return (arrived, Vec::new());
        }
        // The junk filter reads what it learned from the cache: judged off
        // this thread first, and what it leaves announced then.
        if self.junk.settings.applies(id) {
            let held = fresh.into_iter().cloned().collect();
            return (arrived, held);
        }
        self.announce_new_mail(a, &fresh);
        (arrived, Vec::new())
    }
    /// Announces new mail of account `a`: the newest, and how many.
    pub(super) fn announce_new_mail(&self, a: &Account, fresh: &[&Mail]) {
        if let Some(latest) = fresh.iter().max_by_key(|m| m.date) {
            let subject = self.announced_subject(latest);
            let ids: Vec<&str> = fresh.iter().map(|m| m.id.as_str()).collect();
            let picture = self
                .known_sender_mark(latest)
                .map(|mark| mark.path().clone());
            crate::display::notify::new_mail_pictured(
                &a.email,
                &a.id,
                &latest.id,
                &ids,
                (&latest.sender, &subject),
                fresh.len(),
                picture,
            );
        }
    }
    /// One worker per account avoids starving healthy accounts behind a slow
    /// server. Batches release the account lock between network operations.
    fn download(&mut self, cx: &mut Context<Self>) {
        for a in self.accounts.clone() {
            self.download_account(a, cx);
        }
    }
    fn download_account(&mut self, a: Account, cx: &mut Context<Self>) {
        if self.account_blocked(&a.id)
            || self.backend.throttled_until(&a.id).is_some()
            || !self.downloading.insert(a.id.clone())
        {
            return;
        }
        self.download.active = true;
        self.download.paused = false;
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let (b, account) = (backend.clone(), a.clone());
                let result = cx
                    .background_executor()
                    .spawn(async move { b.download_batch(&account, 25) })
                    .await;
                let more = this
                    .update(cx, |this, cx| {
                        this.account_result(&a.id, IssueSource::Download, &result, cx);
                        let more = matches!(result, Ok(n) if n > 0)
                            && this.accounts.iter().any(|account| account.id == a.id)
                            && !this.account_blocked(&a.id);
                        if !more {
                            this.downloading.remove(&a.id);
                            this.download.active = !this.downloading.is_empty();
                            // What downloaded has attachments to index.
                            this.index_texts(cx);
                        }
                        // Proton's subscriptions are found as its mail
                        // downloads (its list doesn't say): show them as
                        // they are, when its subscriptions are open.
                        if a.provider == Provider::Proton
                            && matches!(result, Ok(n) if n > 0)
                            && this.subs_open
                            && this.subs_sender.is_none()
                            && this
                                .account
                                .as_ref()
                                .is_some_and(|id| id == &a.id || id == ALL_MAIL)
                        {
                            this.load_subscriptions(cx);
                        }
                        this.refresh_counts(cx);
                        cx.notify();
                        more
                    })
                    .unwrap_or(false);
                if !more {
                    break;
                }
                // Yield to interactive operations between batches.
                cx.background_executor()
                    .timer(Duration::from_millis(25))
                    .await;
            }
        })
        .detach();
        cx.notify();
    }
    /// Saves a preference without waiting for the cache. If it can't be
    /// saved, says why and calls `undo` to put back what it changed.
    pub(super) fn save_preference(
        &mut self,
        key: &str,
        value: &str,
        cx: &mut Context<Self>,
        undo: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let store = self.backend.store.clone();
        let ticket = store.set_preference_soon(key, value);
        let key = key.to_owned();
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move { store.preference_saved(&key, ticket) })
                .await;
            if let Err(e) = saved {
                let _ = this.update(cx, |this, cx| {
                    this.notice(format!("{e:#}"), true, cx);
                    undo(this, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }
    fn save_collapsed(&self) {
        if let Ok(json) = serde_json::to_string(&self.collapsed) {
            self.backend
                .store
                .set_preference_soon("collapsed_accounts", &json);
        }
    }
    fn open_menu(&mut self, position: Point<Pixels>, entries: Vec<Entry>, cx: &mut Context<Self>) {
        // Its own counter: bumping `anim` would replay an open dialog's
        // entrance, as if Settings reloaded under the menu.
        self.menu_anim += 1;
        self.menu = Some(PopupMenu {
            position,
            entries,
            key: self.menu_anim,
            opened: std::time::Instant::now(),
            window: None,
            owner: None,
        });
        // Keyboard and screen reader users land in the menu; Tab moves
        // through its items and Escape closes it.
        self.menu_focus_pending = true;
        cx.notify();
    }
    /// Opens a menu at the pointer in the window it was asked from: the
    /// main window, or popped-out Settings.
    fn open_menu_here(&mut self, entries: Vec<Entry>, w: &Window, cx: &mut Context<Self>) {
        self.open_menu(w.mouse_position(), entries, cx);
        let here = w.window_handle().window_id();
        if self.settings_window.is_some_and(|h| h.window_id() == here)
            && let Some(menu) = &mut self.menu
        {
            menu.window = Some(here);
        }
    }
    /// An account's menu. `inline` when it was opened from the expanded
    /// sidebar, which can edit the nickname in place.
    fn account_entries(&self, id: &str, inline: bool) -> Vec<Entry> {
        let id = id.to_owned();
        let has_nickname = self
            .accounts
            .iter()
            .any(|a| a.id == id && !a.nickname.is_empty());
        vec![
            entry(
                t!("ui-refresh"),
                "refresh",
                Action::RefreshAccount(id.clone()),
            ),
            entry(
                t!("ui-mark-inbox-as-read"),
                "mail-open",
                Action::MarkAllRead(id.clone(), Folder::Inbox.into()),
            ),
            Entry::Separator,
            entry(
                if self.collapsed.contains(&id) {
                    t!("ui-expand")
                } else {
                    t!("ui-collapse")
                },
                "chevron-down",
                Action::ToggleAccount(id.clone()),
            ),
            entry(
                t!("ui-account-settings"),
                "settings",
                Action::AccountSettings(id.clone()),
            ),
            entry(
                if has_nickname {
                    t!("ui-edit-nickname")
                } else {
                    t!("ui-add-nickname")
                },
                "compose",
                Action::EditNickname(id.clone(), inline),
            ),
            entry(
                t!("ui-change-picture"),
                "user",
                Action::AvatarMenu(id.clone()),
            ),
            Entry::Separator,
            danger(t!("ui-remove-account"), "trash", Action::ConfirmRemove(id)),
        ]
    }
    fn mailbox_entries(&self, id: &str, mailbox: Mailbox) -> Vec<Entry> {
        let mut entries = vec![entry(
            t!("ui-open"),
            "inbox",
            Action::OpenMailbox(id.into(), mailbox.clone()),
        )];
        if !self.mobile.on {
            entries.push(entry(
                t!("tabs-open-in-new-tab"),
                "plus",
                Action::Tabs(tabs::TabAction::New(Some((id.into(), mailbox.clone())))),
            ));
        }
        entries.extend([entry(
            t!("ui-refresh"),
            "refresh",
            Action::OpenMailbox(id.into(), mailbox.clone()),
        )]);
        if !matches!(mailbox, Mailbox::Standard(Folder::Drafts | Folder::Starred)) {
            entries.push(entry(
                t!("ui-mark-all-as-read"),
                "mail-open",
                Action::MarkAllRead(id.into(), mailbox.clone()),
            ));
        }
        entries.extend(self.favorite_entries(id, &mailbox));
        if (id == ALL_MAIL || self.accounts.iter().any(|a| a.id == id))
            && mailbox.folder() != Folder::Drafts
        {
            entries.push(entry(
                t!("attachments-browse-attachments"),
                "paperclip",
                Action::Attachments(attachments::LibAction::Open {
                    account: id.into(),
                    mailbox: Some(mailbox.clone()),
                    person: None,
                }),
            ));
        }
        if self.accounts.iter().any(|a| a.id == id) {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-export-as-mbox"),
                "download",
                Action::ExportMailbox(id.into(), mailbox.clone()),
            ));
            if !mailbox.folder().is_virtual() && mailbox.folder() != Folder::Drafts {
                entries.push(entry(
                    t!("ui-import-messages"),
                    "upload",
                    Action::ImportMail(id.into(), mailbox.clone()),
                ));
            }
            entries.push(entry(
                t!("local-folders-archive-mailbox"),
                "hard-drive-download",
                Action::Local(local_folders::LocalAction::ArchiveMailbox(
                    id.into(),
                    mailbox.clone(),
                )),
            ));
        }
        if self
            .accounts
            .iter()
            .any(|a| a.id == id && a.provider != Provider::Pop3)
            && crate::manage::offline_policy::takes_policy(&mailbox)
        {
            entries.push(entry(
                t!("offline-policy-menu"),
                "download",
                Action::OfflinePolicy(offline_policy::OfflineAction::Edit(
                    id.into(),
                    mailbox.clone(),
                )),
            ));
        }
        if self.accounts.iter().any(|a| a.id == id)
            && crate::manage::backend::retention::takes_rules(&mailbox)
        {
            entries.push(entry(
                t!("retention-cleanup-rule"),
                "clock",
                Action::Retention(retention::RetentionAction::Edit(id.into(), mailbox.clone())),
            ));
        }
        entries.extend(self.team_entry(id, &mailbox));
        if self.shares_mailbox(id, &mailbox) {
            entries.push(entry(
                t!("mailbox-sharing-menu"),
                "share-2",
                Action::MailboxSharing(mailbox_sharing::AclAction::Open(
                    id.into(),
                    mailbox.clone(),
                )),
            ));
        }
        if let Mailbox::Standard(folder @ (Folder::Trash | Folder::Junk)) = mailbox
            && self.accounts.iter().any(|a| a.id == id)
        {
            entries.push(Entry::Separator);
            entries.push(danger(
                if folder == Folder::Trash {
                    t!("ui-empty-trash")
                } else {
                    t!("ui-empty-spam")
                },
                "trash",
                Action::EmptyMailbox(id.into(), folder),
            ));
        }
        // The same entries, in the same order, as top folders have.
        if mailbox == Mailbox::Standard(Folder::Inbox) && self.manages_folders(id) {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-new-folder"),
                "folder-closed",
                Action::NewRemoteFolder(id.into(), None),
            ));
        }
        if let Mailbox::Remote(name) = mailbox
            && self.folder_deletable(id, &name)
        {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-rename"),
                "compose",
                Action::RenameRemoteFolder(id.into(), name.clone()),
            ));
            entries.extend(self.remote_folder_entries(id, &name));
            if self.folder_nestable(id, &name) {
                entries.push(Entry::Separator);
                entries.push(entry(
                    t!("ui-new-folder-inside"),
                    "folder-closed",
                    Action::NewRemoteFolder(id.into(), Some(name.clone())),
                ));
            }
            entries.push(Entry::Separator);
            entries.push(danger(
                t!("ui-delete-folder"),
                "trash",
                Action::DeleteRemoteFolder(id.into(), name),
            ));
        }
        entries
    }
    /// Whether the account keeps folders on a server that can make,
    /// rename and delete them.
    fn manages_folders(&self, id: &str) -> bool {
        self.accounts
            .iter()
            .any(|a| a.id == id && Backend::can_manage_folders(a))
    }
    /// Whether the server allows folders inside one of the account's own.
    fn folder_nestable(&self, id: &str, name: &str) -> bool {
        self.folder_deletable(id, name)
            && self
                .folders
                .get(id)
                .is_some_and(|fs| fs.iter().any(|f| f.name == name && f.nestable))
    }
    /// Whether a server folder can be offered for renaming or deleting:
    /// one of the account's own, on a server that keeps folders. The
    /// server has the last word (subfolders, access rights).
    fn folder_deletable(&self, id: &str, name: &str) -> bool {
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return false;
        };
        Backend::can_manage_folders(a)
            && !(a.provider == Provider::Gmail && name.starts_with("[Gmail]"))
            && self
                .folders
                .get(id)
                .is_some_and(|fs| fs.iter().any(|f| f.name == name))
    }
    /// A folder's name as the sidebar shows it.
    fn folder_label(&self, id: &str, name: &str) -> String {
        self.folders
            .get(id)
            .and_then(|fs| fs.iter().find(|f| f.name == name))
            .map_or_else(|| name.to_owned(), |f| f.label.clone())
    }
    /// The Delete Folder dialog: what deleting does on this account's server.
    fn delete_folder_modal(&self, id: &str, name: &str) -> AnyElement {
        let c = self.colors();
        let label = self.folder_label(id, name);
        let (email, gmail) = self
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| (a.email.clone(), a.provider == Provider::Gmail))
            .unwrap_or_default();
        div()
            .id("delete-folder")
            .debug_selector(|| "delete-folder".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("ui-delete", label = label)),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if gmail {
                        t!("ui-the-label-is-removed-from-its", email = email)
                    } else {
                        t!("ui-the-folder-and-the-messages-in", email = email)
                    }),
            )
            .into_any_element()
    }
    /// Deletes a folder on the account's server, as confirmed in the dialog,
    /// and forgets its cached mail. Its view closes if it was open.
    fn delete_remote_folder(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        if !self.folder_deletable(&id, &name)
            || !self.deleting_folders.insert((id.clone(), name.clone()))
        {
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            self.deleting_folders.remove(&(id, name));
            return;
        };
        let label = self.folder_label(&id, &name);
        let deleting = name.clone();
        self.task(
            cx,
            move |b| b.delete_remote_folder(&a, &deleting),
            move |this, result, cx| {
                this.deleting_folders.remove(&(id.clone(), name.clone()));
                // The dialog stays up, showing progress, until it is done.
                if this.modal == Some(Modal::DeleteFolder(id.clone(), name.clone())) {
                    this.modal = None;
                }
                match result {
                    Ok(folders) => {
                        // So did it (and those inside it) as a favorite,
                        // and in virtual folders.
                        if this.org.forget_missing(&id, &folders) {
                            this.save_org(cx);
                        }
                        this.folders.insert(id.clone(), folders);
                        // Its cleanup rule went with it.
                        this.reload_retention();
                        this.notice(t!("ui-deleted", label = label), false, cx);
                        // Its view is gone; show the account's inbox.
                        if this.account.as_ref() == Some(&id)
                            && this.mailbox() == Mailbox::Remote(name.clone())
                        {
                            this.show_mailbox_instead(Folder::Inbox.into(), cx);
                        }
                        this.refresh_counts(cx);
                    }
                    Err(e) => this.notice(
                        t!("ui-couldnt-delete", label = label, e = format!("{:#}", e)),
                        true,
                        cx,
                    ),
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// Shows another of the open account's mailboxes in place of one that
    /// was deleted or renamed on the server.
    fn show_mailbox_instead(&mut self, mailbox: Mailbox, cx: &mut Context<Self>) {
        self.load_generation += 1;
        self.subs_open = false;
        self.waiting_open = false;
        self.leave_summary();
        self.folder = mailbox.folder();
        self.remote = match mailbox {
            Mailbox::Remote(name) => name,
            Mailbox::Standard(_) => String::new(),
        };
        self.update_scope();
        self.selected = None;
        self.messages.clear();
        self.visible.clear();
        self.layout = None;
        self.filter(cx);
        self.reload_cached(cx);
        self.refresh(cx);
        self.save_place();
    }
    /// The sidebar row key of a server folder being named.
    fn folder_edit_key(account: &str, edit: &FolderEdit) -> String {
        match edit {
            FolderEdit::New(parent) => {
                format!(
                    "new-folder\u{1f}{account}\u{1f}{}",
                    parent.as_deref().unwrap_or("")
                )
            }
            FolderEdit::Rename(name) => format!("rename-folder\u{1f}{account}\u{1f}{name}"),
        }
    }
    /// Whether this row of the sidebar is being named now.
    fn editing_folder(&self, account: &str, edit: &FolderEdit) -> bool {
        self.tree_ui.renaming.as_deref() == Some(Self::folder_edit_key(account, edit).as_str())
    }
    /// A name for a new folder that its neighbours don't have yet: "New
    /// Folder", else "New Folder 2"…
    fn new_folder_name(&self, account: &str, parent: Option<&str>) -> String {
        let depth = parent.map_or(0, |p| {
            self.folders
                .get(account)
                .and_then(|fs| fs.iter().find(|f| f.name == p))
                .map_or(0, |f| f.depth + 1)
        });
        let taken = |label: &str| {
            self.folders.get(account).is_some_and(|fs| {
                fs.iter()
                    .any(|f| f.depth == depth && f.label.eq_ignore_ascii_case(label))
            })
        };
        (1..)
            .map(|n| {
                if n == 1 {
                    t!("ui-new-folder").to_owned()
                } else {
                    t!("ui-new-folder-2", n = n)
                }
            })
            .find(|name| !taken(name))
            .unwrap_or_default()
    }
    /// Names a new server folder, or renames one, in place in the sidebar,
    /// just as top folders are: a new one starts as "New Folder" with its
    /// name selected; Enter or clicking away saves, Escape keeps the name.
    fn edit_remote_folder(
        &mut self,
        id: String,
        edit: FolderEdit,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let allowed = match &edit {
            FolderEdit::New(None) => self.manages_folders(&id),
            FolderEdit::New(Some(parent)) => self.folder_nestable(&id, parent),
            FolderEdit::Rename(name) => self.folder_deletable(&id, name),
        };
        if !allowed || self.folder_saving.is_some() {
            return;
        }
        // Finish any other name being edited first.
        if self.tree_ui.renaming.is_some() {
            self.commit_rename(w, cx);
        }
        // The row is in the full sidebar, inside the account's open folders.
        if self.sidebar_collapsed {
            self.set_sidebar_collapsed(false, cx);
        }
        for key in [id.clone(), format!("folders:{id}")] {
            if self.collapsed.remove(&key) {
                self.save_collapsed();
            }
        }
        let value = match &edit {
            FolderEdit::Rename(name) => self.folder_label(&id, name),
            FolderEdit::New(parent) => self.new_folder_name(&id, parent.as_deref()),
        };
        self.tree_ui.renaming = Some(Self::folder_edit_key(&id, &edit));
        self.folder_edit = Some((id, edit));
        self.rename_input.update(cx, |s, cx| {
            s.set_placeholder(t!("ui-folder-name"), w, cx);
            s.set_text(value, w, cx);
            s.focus(w, cx);
        });
        // Select the whole name once the field has focus, so typing replaces it.
        w.on_next_frame(|w, cx| w.dispatch_action(Box::new(gpui_component::input::SelectAll), cx));
        cx.notify();
    }
    /// Ends naming a server folder: saves the name typed, or (`cancel`, as
    /// Escape does for top folders) keeps the old name; a new folder is
    /// still made, with its starting name.
    pub(super) fn finish_remote_folder(&mut self, cancel: bool, cx: &mut Context<Self>) -> bool {
        let Some((id, edit)) = self.folder_edit.take() else {
            return false;
        };
        let typed = Self::value(&self.rename_input, cx).trim().to_owned();
        let leaf = match &edit {
            FolderEdit::New(parent) if cancel || typed.is_empty() => {
                self.new_folder_name(&id, parent.as_deref())
            }
            FolderEdit::Rename(_) if cancel || typed.is_empty() => return true,
            FolderEdit::Rename(name) if typed == self.folder_label(&id, name) => return true,
            _ => typed,
        };
        self.save_remote_folder(id, edit, leaf, cx);
        true
    }
    /// Makes or renames a server folder. Until the server answers, the
    /// sidebar shows it by its new name; a refusal is said in a notice.
    fn save_remote_folder(
        &mut self,
        id: String,
        edit: FolderEdit,
        leaf: String,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        self.folder_saving = Some((id.clone(), edit.clone(), leaf.clone()));
        let job = edit.clone();
        self.task(
            cx,
            move |b| match &job {
                FolderEdit::New(parent) => b.create_remote_folder(&a, parent.as_deref(), &leaf),
                FolderEdit::Rename(name) => b.rename_remote_folder(&a, name, &leaf),
            },
            move |this, result, cx| {
                if this
                    .folder_saving
                    .as_ref()
                    .is_some_and(|(a, e, _)| *a == id && *e == edit)
                {
                    this.folder_saving = None;
                }
                match result {
                    Ok(change) => this.folders_renamed(&id, &edit, &change, cx),
                    Err(e) => {
                        let what = match &edit {
                            FolderEdit::New(_) => t!("ui-create-the-folder"),
                            FolderEdit::Rename(_) => t!("ui-rename-the-folder"),
                        };
                        this.notice(
                            t!("ui-couldnt", what = what, e = format!("{:#}", e)),
                            true,
                            cx,
                        );
                    }
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// After a server folder was made, renamed or moved: cleanup rules,
    /// the sidebar's order, favorites, virtual folders and the open folder
    /// follow it (and those inside it) to their new paths.
    fn folders_renamed(
        &mut self,
        id: &str,
        edit: &FolderEdit,
        change: &crate::manage::backend::FolderChange,
        cx: &mut Context<Self>,
    ) {
        // Cleanup rules followed a renamed folder.
        self.reload_retention();
        // The folder stays where it was shown while it was named, rather
        // than moving to where its name sorts.
        self.place_folders(id, edit, change);
        // Favorites and virtual folders follow it too.
        if self.org.follow_renames(id, &change.moved) {
            self.save_org(cx);
        }
        self.folders.insert(id.to_owned(), change.folders.clone());
        if let FolderEdit::Rename(_) = edit {
            // An open folder that moved is shown by its new name.
            let showing = self.mailbox();
            let moved = change
                .moved
                .iter()
                .find(|(old, _)| showing == Mailbox::Remote(old.clone()));
            if self.account.as_deref() == Some(id)
                && let Some((_, new)) = moved
            {
                self.show_mailbox_instead(Mailbox::Remote(new.clone()), cx);
            }
        }
        self.refresh_counts(cx);
    }
    /// Folders another client renamed, whose cache followed them
    /// (`Backend::take_renamed_elsewhere`): cleanup rules, favorites and
    /// virtual folders follow them as the store already has them (again,
    /// in case this window saved its own copy meanwhile), and an open
    /// folder that was renamed is shown by its new name.
    fn folders_renamed_elsewhere(
        &mut self,
        id: &str,
        moved: &[(String, String)],
        cx: &mut Context<Self>,
    ) {
        self.reload_retention();
        if self.retention.settings.follow_renames(id, moved) {
            let _ = self.retention.settings.save(&self.backend.store);
        }
        if self.org.follow_renames(id, moved) {
            self.save_org(cx);
        }
        if self.account.as_deref() == Some(id)
            && let Mailbox::Remote(showing) = self.mailbox()
        {
            // Oldest first, so a folder renamed twice ends at its last name.
            let now = moved.iter().fold(showing.clone(), |name, (old, new)| {
                if *old == name { new.clone() } else { name }
            });
            if now != showing {
                self.show_mailbox_instead(Mailbox::Remote(now), cx);
            }
        }
        cx.notify();
    }
    fn mail_entries(&self, id: &str) -> Vec<Entry> {
        if self.folder == Folder::Drafts {
            return vec![
                entry(t!("ui-open-draft"), "compose", Action::Select(id.into())),
                danger(
                    t!("ui-delete-draft"),
                    "trash",
                    Action::DeleteDraft(id.into()),
                ),
            ];
        }
        if self.selection.len() > 1 && self.selection.contains(id) {
            let n = fmt_count(self.selection.len());
            let all_starred = self.selection_all(|m| m.starred());
            return vec![
                entry(
                    t!("ui-mark-as-read", n = n),
                    "mail-open",
                    Action::ApplySelection(Change::Read(true)),
                ),
                entry(
                    t!("ui-mark-as-unread", n = n),
                    "mail",
                    Action::ApplySelection(Change::Read(false)),
                ),
                if all_starred {
                    entry(
                        t!("ui-unstar", n = n),
                        "star",
                        Action::ApplySelection(Change::Star(false)),
                    )
                } else {
                    entry(
                        t!("ui-star", n = n),
                        "star",
                        Action::ApplySelection(Change::Star(true)),
                    )
                },
                Entry::Separator,
                entry(
                    t!("ui-move-to-inbox", n = n),
                    "inbox",
                    Action::ApplySelection(Change::Move(Folder::Inbox)),
                ),
                entry(
                    t!("ui-archive", n = n),
                    "archive",
                    Action::ApplySelection(Change::Move(Folder::Archive)),
                ),
                entry(
                    t!("ui-move-to-spam", n = n),
                    "spam",
                    Action::ApplySelection(Change::Move(Folder::Junk)),
                ),
                danger(
                    t!("ui-move-to-trash", n = n),
                    "trash",
                    Action::ApplySelection(Change::Move(Folder::Trash)),
                ),
                entry(t!("ui-snooze", n = n), "snooze", Action::SnoozeMenu(vec![])),
            ]
            .into_iter()
            .chain(self.move_folder_entry(t!("ui-move-to-folder", n = n), MoveTarget::Selection))
            .chain(self.copy_folder_entry(t!("ui-copy-to-folder", n = n), MoveTarget::Selection))
            .chain(self.label_entry(t!("ui-label", n = n), MoveTarget::Selection))
            .chain(self.local_entries(&MoveTarget::Selection))
            .chain(
                self.selection_all(|m| matches!(m.folder, Folder::Trash | Folder::Junk))
                    .then(|| {
                        danger(
                            t!("ui-delete-permanently", n = n),
                            "trash",
                            Action::DeleteForever(self.selection.iter().cloned().collect()),
                        )
                    }),
            )
            .chain([
                Entry::Separator,
                entry(t!("ui-select-all"), "select", Action::SelectAll),
                entry(t!("ui-clear-selection"), "close", Action::StopSelecting),
            ])
            .collect();
        }
        let Some(m) = self.messages.find(id) else {
            return vec![];
        };
        let ids = vec![m.id.clone()];
        let mut entries = Vec::new();
        // A phone has no windows of its own to open a message in (an iPad
        // has: each is a scene).
        if self.has_windows() {
            entries.push(entry(
                t!("ui-open-in-new-window"),
                "popout",
                Action::OpenWindow(m.id.clone()),
            ));
        }
        if !self.mobile.on && self.folder != Folder::Drafts {
            entries.push(entry(
                t!("tabs-open-in-new-tab"),
                "plus",
                Action::Tabs(tabs::TabAction::Message(m.id.clone())),
            ));
        }
        if self.has_windows() {
            entries.push(Entry::Separator);
        }
        entries.extend([
            entry(t!("ui-reply"), "reply", Action::ReplyTo(m.id.clone(), 1)),
            entry(
                t!("ui-reply-all"),
                "reply-all",
                Action::ReplyTo(m.id.clone(), 2),
            ),
        ]);
        // Mail from a mailing list that takes posts by mail.
        if crate::manage::list_headers::post_address(m.list_links()).is_some() {
            entries.push(entry(
                t!("ui-reply-list"),
                "reply-list",
                Action::ReplyTo(m.id.clone(), compose::REPLY_LIST),
            ));
        }
        entries.extend([
            entry(
                t!("ui-forward"),
                "forward",
                Action::ReplyTo(m.id.clone(), 3),
            ),
            entry(
                t!("ui-forward-as-attachment"),
                "paperclip",
                Action::ReplyTo(m.id.clone(), 4),
            ),
        ]);
        // A draft is opened as it is, rather than as a new one; it has
        // been sent to nobody, so there's nothing to redirect.
        if m.folder != Folder::Drafts {
            entries.push(entry(
                t!("redirect-menu"),
                "corner-up-right",
                Action::Redirect(m.id.clone()),
            ));
            entries.push(entry(
                t!("ui-edit-as-new"),
                "compose",
                Action::ReplyTo(m.id.clone(), compose::EDIT_AS_NEW),
            ));
        }
        entries.extend([
            Entry::Separator,
            if m.unread {
                entry(
                    t!("ui-mark-as-read-2"),
                    "mail-open",
                    Action::Apply(ids.clone(), Change::Read(true)),
                )
            } else {
                entry(
                    t!("ui-mark-as-unread-2"),
                    "mail",
                    Action::Apply(ids.clone(), Change::Read(false)),
                )
            },
            if m.starred {
                entry(
                    t!("ui-unstar-2"),
                    "star",
                    Action::Apply(ids.clone(), Change::Star(false)),
                )
            } else {
                entry(
                    t!("ui-star-2"),
                    "star",
                    Action::Apply(ids.clone(), Change::Star(true)),
                )
            },
            Entry::Separator,
        ]);
        for (folder, label, icon) in [
            (Folder::Inbox, t!("ui-move-to-inbox-2"), "inbox"),
            (Folder::Archive, t!("ui-archive-2"), "archive"),
            (Folder::Junk, t!("ui-move-to-spam-2"), "spam"),
        ] {
            if m.folder != folder {
                entries.push(entry(
                    label,
                    icon,
                    Action::Apply(ids.clone(), Change::Move(folder)),
                ));
            }
        }
        if m.folder != Folder::Trash {
            entries.push(danger(
                t!("ui-move-to-trash-2"),
                "trash",
                Action::Apply(ids.clone(), Change::Move(Folder::Trash)),
            ));
        }
        entries.extend(self.tuta_report_entries(m));
        if self
            .account_of(m)
            .is_some_and(|a| a.provider != Provider::Pop3)
        {
            match self.snoozed_until(m) {
                Some(_) => entries.push(entry(
                    t!("ui-unsnooze"),
                    "inbox",
                    Action::Unsnooze(m.account.to_string(), m.message_id.clone()),
                )),
                None if !matches!(m.folder, Folder::Drafts | Folder::Sent) => entries.push(entry(
                    t!("ui-snooze-2"),
                    "snooze",
                    Action::SnoozeMenu(ids.clone()),
                )),
                None => {}
            }
        }
        // Sent mail: be reminded if nobody replies, or stop waiting.
        if self.follow_up_of(m).is_some() {
            entries.push(entry(
                t!("ui-stop-waiting-for-a-reply"),
                "close",
                Action::StopWaiting(m.account.to_string(), m.message_id.trim().to_owned()),
            ));
        } else if m.folder == Folder::Sent && !m.message_id.trim().is_empty() {
            entries.push(entry(
                t!("ui-remind-me-if-no-reply-2"),
                "waiting",
                Action::FollowUpMenu(m.id.clone()),
            ));
        }
        entries.push(entry(
            t!("tasks-add-to-tasks"),
            "tasks",
            Action::Tasks(tasks::TaskAction::FromMail(m.id.clone(), None)),
        ));
        // Its conversation's deadlines and action items, a task each.
        entries.push(entry(
            t!("tasks-extract-action-items"),
            "list-checks",
            Action::Tasks(tasks::TaskAction::Extract(m.id.clone())),
        ));
        // Focus time for it at the next free time (`time_blocks.rs`).
        if self.can_block_time() {
            entries.push(entry(
                t!("calendar-views-block-time"),
                "calendar-plus",
                Action::Calendar(calendar_views::CalAction::Block(
                    vec![time_blocks::BlockItem::Mail(m.id.clone())],
                    time_blocks::BlockAt::Next,
                )),
            ));
        }
        entries.push(entry(
            t!("notes-add-to-notes"),
            "sticky-note",
            Action::Notes(notes::NoteAction::FromMail(m.id.clone(), None)),
        ));
        {
            let (label, icon) = self.read_aloud_tool(&m.id);
            entries.push(entry(
                label,
                icon,
                Action::ReadAloud(read_aloud::ReadAloudAction::Message(m.id.clone())),
            ));
        }
        entries.extend(self.summary_entries(m));
        entries.extend(
            self.move_folder_entry(t!("ui-move-to-folder-2"), MoveTarget::Mail(ids.clone())),
        );
        entries.extend(
            self.copy_folder_entry(t!("ui-copy-to-folder-2"), MoveTarget::Mail(ids.clone())),
        );
        entries.extend(self.label_entry(t!("ui-labels"), MoveTarget::Mail(ids.clone())));
        entries.extend(self.local_entries(&MoveTarget::Mail(ids.clone())));
        entries.extend(self.extension_entries(&ids));
        if matches!(m.folder, Folder::Trash | Folder::Junk) {
            entries.push(danger(
                t!("ui-delete-permanently-2"),
                "trash",
                Action::DeleteForever(ids),
            ));
        }
        // Its attachments taken out, to free room (a draft's are changed
        // in the composer).
        if m.has_attachments && m.folder != Folder::Drafts {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-detach-attachments"),
                "download",
                Action::DetachAttachments(m.id.clone(), None),
            ));
            entries.push(danger(
                t!("ui-delete-attachments"),
                "paperclip",
                Action::DeleteAttachments(m.id.clone(), None),
            ));
        }
        entries.push(Entry::Separator);
        entries.push(entry(
            t!("ui-select"),
            "select",
            Action::StartSelecting(m.id.clone()),
        ));
        if !m.from.is_empty() {
            entries.push(entry(
                t!("ui-select-all-from-sender"),
                "select",
                Action::SelectFromSender(m.id.clone()),
            ));
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-show-mail-from-sender"),
                "search",
                Action::SearchFor(search_term("from", &m.from)),
            ));
            entries.extend(self.sender_picture_entries(m));
        }
        // Lists and alias services send from one address and take replies
        // at another: find everything that replies there.
        let reply_to = crate::sync::smtp::recipients(&m.reply_to)
            .ok()
            .and_then(|list| list.into_iter().next())
            .map(|(_, email)| email)
            .filter(|email| !email.eq_ignore_ascii_case(&m.from));
        let separated = !m.from.is_empty() || reply_to.is_some();
        if let Some(email) = reply_to {
            if m.from.is_empty() {
                entries.push(Entry::Separator);
            }
            entries.push(entry(
                t!("ui-show-mail-with-this-reply-to"),
                "search",
                Action::SearchFor(search_term("reply-to", &email)),
            ));
        }
        // Its whole conversation, as its server keeps it, wherever filed.
        if self.searches_conversation(m) {
            if !separated {
                entries.push(Entry::Separator);
            }
            entries.push(entry(
                t!("ui-show-whole-conversation"),
                "search",
                Action::SearchConversation(m.id.clone()),
            ));
        }
        entries.extend(self.cat_entries(m));
        entries.extend(self.control_entries(m));
        entries.extend(self.org_entries(m));
        entries
    }
    fn filter_entries(&self) -> Vec<Entry> {
        // The Quick Filter's toggles: each on or off, together; All
        // Messages turns them all off.
        let quick = &self.quick.criteria;
        let mut entries = vec![checked(
            Filter::All.label(),
            !quick.active(),
            Action::QuickFilter(quick_filter::QuickAction::Clear),
        )];
        entries.extend(Filter::TOGGLES.into_iter().map(|f| {
            checked(
                f.label(),
                quick.is_on(f),
                Action::QuickFilter(quick_filter::QuickAction::Toggle(f)),
            )
        }));
        entries.push(checked(
            t!("quick-filter-show-bar"),
            self.quick.shown,
            Action::QuickFilter(quick_filter::QuickAction::ToggleBar),
        ));
        entries.push(Entry::Separator);
        entries.extend(self.sort_direction_entries());
        entries.push(entry(
            t!("list-sort-by", field = self.list_sort.field.label()),
            "",
            Action::SortMenu,
        ));
        entries.extend(self.kept_search_entries());
        entries.extend(self.cat_filter_entries());
        entries.extend(self.org_filter_entries());
        entries
    }
    /// The two ways round the list's field can run, the current one checked.
    fn sort_direction_entries(&self) -> [Entry; 2] {
        let sort = self.list_sort;
        let (desc, asc) = sort.field.direction_labels();
        let way = |descending: bool| list_sort::ListSort { descending, ..sort };
        let (first, second) = if sort.field.descending_first() {
            ((desc, true), (asc, false))
        } else {
            ((asc, false), (desc, true))
        };
        [first, second].map(|(label, descending)| {
            checked(
                label,
                sort.descending == descending,
                Action::SortList(way(descending)),
            )
        })
    }
    /// What the list can be sorted by, the current field checked, then
    /// which way round.
    fn sort_entries(&self) -> Vec<Entry> {
        let mut entries: Vec<Entry> = list_sort::SortField::ALL
            .into_iter()
            .map(|field| {
                let on = self.list_sort.field == field;
                // Another field starts the way round it's wanted first.
                let sort = if on {
                    self.list_sort
                } else {
                    list_sort::ListSort::by(field)
                };
                checked(field.label(), on, Action::SortList(sort))
            })
            .collect();
        entries.push(Entry::Separator);
        entries.extend(self.sort_direction_entries());
        entries
    }
    fn notice(&mut self, text: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        self.notice_with(text, error, None, cx);
    }
    /// A notice whose Undo puts back what was just done.
    pub(super) fn notice_undo(
        &mut self,
        text: impl Into<String>,
        undo: Undo,
        cx: &mut Context<Self>,
    ) {
        self.notice_with(text, false, Some(undo), cx);
    }
    fn notice_with(
        &mut self,
        text: impl Into<String>,
        error: bool,
        undo: Option<Undo>,
        cx: &mut Context<Self>,
    ) {
        self.status = text.into();
        self.error = error;
        // Spoken too: the toast is out of the way of focus, and hidden
        // under a dialog (where the dialog shows the same text).
        announce::announce(cx, &self.status, announce::Politeness::of_error(error));
        // A notice offering Undo stays long enough to reach for it.
        let shown = if undo.is_some() {
            UNDO_SHOWN.as_secs()
        } else {
            4
        };
        self.undo = undo;
        self.notice_generation += 1;
        if !error {
            let generation = self.notice_generation;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_secs(shown))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.notice_generation == generation && !this.connecting {
                        this.status.clear();
                        this.undo = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }
    fn task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        self.busy += 1;
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            // A panic in a job is reported as its error; left alone, it would
            // end the background thread and then the app awaiting it.
            let result = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(backend)))
                        .unwrap_or_else(|_| {
                            Err(anyhow::anyhow!(t!(
                                "ui-something-went-wrong-while-doing-this"
                            )))
                        })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.busy = this.busy.saturating_sub(1);
                done(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// Writes the interface makes to the cache (an account's settings, the
    /// app lock's), off the UI thread, one after another in the order asked:
    /// a later change never lands before an earlier one, and the window
    /// doesn't wait for the cache's writer, which a sync can hold a while.
    /// `done` gets the outcome. In tests, at once (their executor doesn't
    /// wait for other threads).
    fn write_in_order<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        #[cfg(test)]
        {
            let result = job(&self.backend);
            done(self, result, cx);
        }
        #[cfg(not(test))]
        {
            let rx = queue_write(self.backend.clone(), job);
            cx.spawn(async move |this, cx| {
                let result = rx.await.unwrap_or_else(|_| {
                    Err(anyhow::anyhow!(t!(
                        "ui-something-went-wrong-while-doing-this"
                    )))
                });
                let _ = this.update(cx, |this, cx| {
                    done(this, result, cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }
    /// As `write_in_order`, with the window for `done`.
    fn write_in_order_in<T: Send + 'static>(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        #[cfg(test)]
        {
            let result = job(&self.backend);
            done(self, result, w, cx);
        }
        #[cfg(not(test))]
        {
            let rx = queue_write(self.backend.clone(), job);
            cx.spawn_in(w, async move |this, cx| {
                let result = rx.await.unwrap_or_else(|_| {
                    Err(anyhow::anyhow!(t!(
                        "ui-something-went-wrong-while-doing-this"
                    )))
                });
                let _ = this.update_in(cx, |this, w, cx| {
                    done(this, result, w, cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }
    /// Like `task`, for jobs that build a message list: they run one at a
    /// time on a thread of their own (see `views::on_list_thread`).
    fn list_task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        // Tests run jobs on GPUI's executor, which they wait for when parked.
        #[cfg(test)]
        return self.task(cx, job, done);
        #[cfg(not(test))]
        self.list_task_on_thread(cx, job, done);
    }
    #[cfg(not(test))]
    fn list_task_on_thread<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        self.busy += 1;
        let backend = self.backend.clone();
        // Every list job checks `load_generation` before using its result;
        // one a later view's list has superseded isn't built at all.
        let result = views::on_list_thread_for(self.load_generation, move || job(backend));
        cx.spawn(async move |this, cx| {
            let result = result.await.unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!(
                    "ui-something-went-wrong-while-doing-this"
                )))
            });
            let _ = this.update(cx, |this, cx| {
                this.busy = this.busy.saturating_sub(1);
                done(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// The theme to draw with: the one being written while the editor is
    /// open (a preview), otherwise the chosen one, if its file is there.
    fn theme_in_use(&self) -> Option<theme::ThemeFile> {
        match &self.theme_editor {
            Some(editor) => Some(editor.draft.clone()),
            None => self.themes.get(&self.custom_theme).map(|t| t.file.clone()),
        }
    }
    fn apply_theme(&self, w: &mut Window, cx: &mut App) {
        theme::set_active(self.theme_in_use(), || cx.text_system().all_font_names());
        prompt::set_colors(self.colors());
        Theme::change(
            if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(w),
            cx,
        );
        let c = self.colors();
        for composer in &self.composers {
            composer.update(cx, |composer, cx| {
                composer.colors = c;
                cx.notify();
            });
        }
        // Through `update`, not `global_mut`: gpui-component paints from
        // `tokens`, which only `update` brings in step with `colors`.
        Theme::update(cx, |theme| {
            theme.colors.background = rgb(c.bg).into();
            theme.colors.foreground = rgb(c.text).into();
            theme.colors.input = rgb(c.border).into();
            theme.colors.border = rgb(c.border).into();
            theme.colors.primary = rgb(c.accent).into();
            theme.colors.ring = rgb(c.accent).into();
            theme.colors.muted_foreground = rgb(c.muted).into();
            theme.colors.accent = rgb(c.soft).into();
            // The app root draws its own rounded window outline and background
            // (`window::window_frame`); `Root`'s square fill would show past its
            // corners. Text fields set their background through `field`.
            theme.colors.window_border = transparent_black();
            // Scrollable areas always show a slim, quiet scrollbar.
            theme.scrollbar_mode = ScrollbarMode::Always;
            theme.colors.scrollbar = transparent_black();
            theme.colors.scrollbar_thumb = rgba((c.muted << 8) | 0x55).into();
            theme.colors.scrollbar_thumb_hover = rgba((c.muted << 8) | 0xa0).into();
            if cfg!(any(target_os = "linux", target_os = "freebsd")) {
                theme.colors.background = transparent_black();
                // Rounds `Root`'s frame, its shadow and the corners the
                // compositor treats as transparent, as `window_frame` does.
                theme.window_radius = px(window::WINDOW_RADIUS);
            }
            theme::style_components(theme);
        });
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        // A virtual folder checks its own folders.
        if self.within.is_some() {
            for a in self.accounts.clone() {
                if !self.shows(&a.id) || self.account_blocked(&a.id) {
                    continue;
                }
                for mailbox in self.view_mailboxes(&a) {
                    self.sync_mailbox(a.clone(), mailbox, SYNC_WINDOW, cx);
                }
            }
            return;
        }
        if self.account.as_deref().is_some_and(fwd::is_view) {
            self.refresh_view(cx);
            return;
        }
        let Some(a) = self.current_account() else {
            return;
        };
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
            self.sync_drafts_soon(&a.id, cx);
            return;
        }
        if self.account_blocked(&a.id) {
            return;
        }
        self.sync_mailbox(a, self.mailbox(), SYNC_WINDOW, cx);
    }
    /// Refresh (the button, the menu, pulling the list down): fetches new
    /// mail for the open mailbox only, in each account it shows; see
    /// `refresh_mailbox`. Drafts are synced as Drafts' own. An account that
    /// can't sign in is tried again instead.
    fn refresh_now(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.account.clone() else {
            return;
        };
        if self.folder == Folder::Drafts && !self.subs_open {
            self.refresh(cx);
            return;
        }
        let ids = if fwd::is_view(&open) {
            self.scope.accounts.clone()
        } else {
            vec![open]
        };
        for id in ids {
            let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                continue;
            };
            if self.account_blocked(&id) {
                self.retry_account(id, cx);
                continue;
            }
            for mailbox in self.view_mailboxes(&a) {
                self.manual_refresh.insert((id.clone(), mailbox.key()));
                self.sync_mailbox(a.clone(), mailbox, SYNC_WINDOW, cx);
            }
        }
        self.announce_refresh_started(cx);
        cx.notify();
    }
    /// What Refresh fetches in `a`: `refresh_mailbox`, or, for a virtual
    /// folder, each of its folders of `a` (those fetched only as the
    /// inbox, once).
    pub(super) fn view_mailboxes(&self, a: &Account) -> Vec<Mailbox> {
        let Some(within) = &self.within else {
            return vec![self.refresh_mailbox(a)];
        };
        let mut out: Vec<Mailbox> = Vec::new();
        for f in within.iter().filter(|f| f.account == a.id) {
            let folder = f.mailbox.folder();
            let fetchable = match a.provider {
                Provider::Pop3 => folder == Folder::Inbox,
                Provider::Proton | Provider::Jmap => true,
                _ => !matches!(folder, Folder::Starred | Folder::All),
            };
            let mailbox = if fetchable {
                f.mailbox.clone()
            } else {
                Folder::Inbox.into()
            };
            if !out.contains(&mailbox) {
                out.push(mailbox);
            }
        }
        out
    }
    /// Whether a check of `account`'s mailbox (by its key) changes the
    /// open list: the open mailbox, or one of a virtual folder's.
    fn lists_mailbox(&self, account: &str, key: &str) -> bool {
        self.shows(account)
            && match &self.within {
                Some(within) => within
                    .iter()
                    .any(|f| f.account == account && f.mailbox.key() == key),
                None => self.mailbox().key() == key,
            }
    }
    /// What Refresh fetches in `a`: the open mailbox, or the inbox where
    /// the open one can't be fetched on its own: Starred and All Mail over
    /// IMAP (assembled from every folder), POP3's folders besides the
    /// inbox (kept only here), and the subscriptions list.
    pub(super) fn refresh_mailbox(&self, a: &Account) -> Mailbox {
        let mailbox = self.mailbox();
        let folder = mailbox.folder();
        let fetchable = match a.provider {
            Provider::Pop3 => folder == Folder::Inbox,
            // Proton lists Starred and All Mail as labels of their own, and
            // JMAP asks for them as queries; zero-access Pinal Mail lists
            // every mailbox.
            Provider::Proton | Provider::Jmap => true,
            _ if a.zero_access() => true,
            _ => !matches!(folder, Folder::Starred | Folder::All),
        };
        if self.subs_open || !fetchable || folder == Folder::Drafts {
            Folder::Inbox.into()
        } else {
            mailbox
        }
    }
    fn sync_mailbox(&mut self, a: Account, mailbox: Mailbox, limit: usize, cx: &mut Context<Self>) {
        let id = a.id.clone();
        let key = mailbox.key();
        if !self.sync_requests.insert((id.clone(), key.clone())) {
            let again = self.sync_again.entry((id, key)).or_default();
            *again = (*again).max(limit);
            return;
        }
        let inbox = mailbox == Mailbox::Standard(Folder::Inbox);
        if inbox {
            self.last_check
                .insert(id.clone(), std::time::Instant::now());
        }
        let visible = self.lists_mailbox(&id, &key);
        if visible {
            self.syncing = true;
        }
        let catalog = mailbox.clone();
        let again_mailbox = mailbox.clone();
        self.task(
            cx,
            move |b| {
                let messages = b.sync(&a, mailbox, limit)?;
                let encrypted = a.service == Service::Pinal && b.encrypted(&a);
                let renamed = b.take_renamed_elsewhere(&a.id);
                // What the sync learned of a zero-access account's keys
                // (its mode, shown in Settings).
                let zero_access = if a.zero_access.is_some() {
                    b.store
                        .accounts()?
                        .into_iter()
                        .find(|x| x.id == a.id)
                        .and_then(|x| x.zero_access)
                } else {
                    None
                };
                // Sending addresses a Tuta check brought in line.
                let changed = if a.tuta() {
                    b.take_tuta_account_change(&a.id)
                } else {
                    None
                };
                Ok((
                    messages,
                    b.store.folders(&a.id),
                    encrypted,
                    renamed,
                    zero_access,
                    changed,
                ))
            },
            move |this, result, cx| {
                this.sync_requests.remove(&(id.clone(), key.clone()));
                let again = this.sync_again.remove(&(id.clone(), key.clone()));
                let failure = result.as_ref().err().map(|e| format!("{e:#}"));
                let mut arrived_here = 0;
                // Asked for by Refresh. A sync asked for again runs once
                // more; that one finishes the refresh.
                let manual = if again.is_some() {
                    this.manual_refresh.contains(&(id.clone(), key.clone()))
                } else {
                    this.manual_refresh.remove(&(id.clone(), key.clone()))
                };
                this.account_result(&id, IssueSource::Sync(key.clone()), &result, cx);
                if manual && result.is_err() {
                    this.note_refresh_failure(&id);
                }
                this.announce_refresh_finished(cx);
                let visible = this.lists_mailbox(&id, &key);
                if visible {
                    this.syncing = false;
                }
                if let Ok((messages, folders, encrypted, renamed, zero_access, changed)) = result {
                    if !this.accounts.iter().any(|a| a.id == id) {
                        return;
                    }
                    if let Some(changed) = changed {
                        this.take_sending_addresses(changed, cx);
                    }
                    if let Some(za) = zero_access
                        && let Some(a) = this.accounts.iter_mut().find(|a| a.id == id)
                        && a.zero_access.as_ref() != Some(&za)
                    {
                        a.zero_access = Some(za);
                        cx.notify();
                    }
                    this.folders.insert(id.clone(), folders);
                    if !renamed.is_empty() {
                        this.folders_renamed_elsewhere(&id, &renamed, cx);
                    }
                    if encrypted {
                        this.encrypted.insert(id.clone());
                    }
                    if inbox {
                        let first = !this.known.contains_key(&id);
                        let (arrived, held) = this.note_inbox(&id, &messages);
                        arrived_here = arrived.len();
                        // Their senders' pictures, ready before their rows.
                        this.look_up_arrivals(&arrived, cx);
                        // What waits for its delivery is announced then.
                        this.hold_arrivals(&arrived, cx);
                        // Their threads are summarized ahead of time,
                        // where summaries as mail arrives are on.
                        this.summarize_arrivals(&id, first, &arrived, messages, cx);
                        // And searched by meaning.
                        if !arrived.is_empty() {
                            this.index_vectors(cx);
                        }
                        this.apply_arrival_rules(&id, arrived, held, cx);
                        // Drafts written on other devices appear, and ones
                        // written here reach them, with the inbox's checks
                        // (not Refresh's, which fetches only new mail).
                        let due = !manual
                            && this
                                .draft_synced
                                .get(&id)
                                .is_none_or(|t| t.elapsed() >= Duration::from_secs(120));
                        if due {
                            this.sync_drafts_soon(&id, cx);
                        }
                    }
                    if visible {
                        this.reload_if_changed(cx);
                        if !this.subs_open
                            && let Some(a) = this.accounts.iter().find(|a| a.id == id).cloned()
                        {
                            this.catalog_mailbox(a, catalog, cx);
                        }
                    } else if manual && this.shows(&id) {
                        // The inbox, fetched for a mailbox assembled from
                        // others (Starred, All Mail) or the subscriptions.
                        this.reload_if_changed(cx);
                    }
                    // Downloading bodies waits for the next check, not
                    // Refresh's.
                    if !manual && let Some(a) = this.accounts.iter().find(|a| a.id == id).cloned() {
                        this.download_account(a, cx);
                    }
                }
                if let Some(limit) = again
                    && let Some(a) = this.accounts.iter().find(|a| a.id == id).cloned()
                    && !this.account_blocked(&id)
                {
                    this.sync_mailbox(a, again_mailbox, limit, cx);
                } else if manual {
                    // Not run again: the refresh ends here.
                    this.manual_refresh.remove(&(id.clone(), key.clone()));
                    this.announce_refresh_finished(cx);
                }
                if inbox {
                    // Run again, the check the command line waits for ends
                    // with that one.
                    let ends = !this.sync_requests.contains(&(id.clone(), key.clone()));
                    this.cli_inbox_checked(&id, failure, arrived_here, ends);
                }
                this.refresh_counts(cx);
            },
        );
    }
    /// Whether the open mailbox's list shows, rather than the Summary or
    /// Subscriptions opened over it.
    fn showing_list(&self) -> bool {
        !self.summary_open && !self.subs_open
    }
    fn open_mailbox(
        &mut self,
        account: Option<String>,
        mailbox: Mailbox,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_mailbox_within(account, mailbox, None, w, cx);
    }
    /// `open_mailbox`, listing only `within`'s folders when given (a
    /// virtual folder's).
    fn open_mailbox_within(
        &mut self,
        account: Option<String>,
        mailbox: Mailbox,
        within: Option<Arc<[crate::manage::organize::FolderRef]>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.html_view.update(cx, |view, cx| view.clear(cx));
        Self::set(&self.unlock_input, "", w, cx);
        self.local_results = None;
        self.within = within.filter(|f| !f.is_empty());
        self.subs_open = false;
        self.waiting_open = false;
        self.leave_local_folders(cx);
        self.forget_contact_photos();
        self.leave_library();
        self.app_view = None;
        self.leave_summary();
        self.subs_sender = None;
        self.subs_stream = false;
        self.subs_return.set(None);
        self.account = account;
        self.folder = mailbox.folder();
        self.remote = match &mailbox {
            Mailbox::Remote(name) => name.clone(),
            Mailbox::Standard(_) => String::new(),
        };
        self.update_scope();
        self.selected = None;
        self.forget_open_message();
        self.selecting = false;
        self.select_mode = false;
        self.selection.clear();
        self.load_generation += 1;
        self.read_generation += 1;
        self.syncing = false;
        self.cache_loading = false;
        self.messages.clear();
        self.visible.clear();
        self.layout = None;
        self.wanted_rows.clear();
        self.unfillable.clear();
        self.quick_left_mailbox(w, cx);
        self.sorting.tab = self.sorting.default_tab();
        self.lens = inbox_control::Lens::Inbox;
        Self::set(&self.search, "", w, cx);
        self.search_open = false;
        self.server_search = None;
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
            for id in self.scope.accounts.clone() {
                self.sync_drafts_soon(&id, cx);
            }
        } else if self.account.is_none() {
            let folder = self.folder;
            let next: Listed = self
                .demo
                .iter()
                .filter(|m| {
                    if folder == Folder::Starred {
                        m.starred
                    } else if folder == Folder::All {
                        m.folder != Folder::Drafts
                    } else {
                        m.folder == folder
                    }
                })
                .cloned()
                .collect();
            self.messages.replace(next);
            self.filter(cx);
        } else {
            let gen_ = self.load_generation;
            self.cache_loading = true;
            let readying = self.readying(cx);
            self.list_task(
                cx,
                self.list_job(mailbox, readying),
                move |this, result, cx| {
                    if gen_ != this.load_generation {
                        return;
                    }
                    this.cache_loading = false;
                    if let Ok((built, layout, key)) = result {
                        this.layout = layout;
                        this.set_built(built, cx);
                        this.listed = Some(key);
                    }
                    this.finish_tab_restore(cx);
                    this.apply_pending_listed(cx);
                    this.refresh(cx);
                },
            );
        }
        self.save_place();
        self.watch_open_folder();
        self.anim += 1;
        cx.notify();
    }
    /// Reload confirmed cache state after a failed or partly applied operation.
    /// A generation check prevents an old request from replacing a newer view.
    ///
    /// Requests made while one runs are coalesced into a single follow-up:
    /// in All Accounts, every account's sync finishing asks for a reload,
    /// and each one lists every account's mailbox (tens of thousands of
    /// messages, tens of megabytes). Run side by side, they held several
    /// such lists at once, and the allocator kept that memory for good.
    fn reload_cached(&mut self, cx: &mut Context<Self>) {
        if self.subs_open {
            // Subscriptions list their own mail, not the mailbox under them.
            self.reload_subscriptions(cx);
            return;
        }
        if self.summary_open {
            // The Summary lists parcels, not the mailbox under it; only the
            // mail that arrived since is read.
            self.load_summary(cx);
            return;
        }
        if self.account.is_none() {
            return;
        }
        if self.reload_running {
            self.reload_again = true;
            return;
        }
        self.reload_running = true;
        let mailbox = self.mailbox();
        let generation = self.load_generation;
        let readying = self.readying(cx);
        self.list_task(
            cx,
            self.list_job(mailbox, readying),
            move |this, result, cx| {
                this.reload_running = false;
                if generation == this.load_generation
                    && let Ok((built, layout, key)) = result
                {
                    this.layout = layout;
                    this.set_built(built, cx);
                    this.listed = Some(key);
                }
                // Pins kept here changed meanwhile (a queued pin replayed into
                // a mailbox that can't keep it, say): read again.
                if this.org.overlay.pins.stale() {
                    this.reload_pins(cx);
                }
                this.reload_follow_up(cx);
            },
        );
    }
    /// What was asked for while a reload ran, in whichever view is open now:
    /// a whole reload, or a check for changes.
    fn reload_follow_up(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.reload_again) {
            self.recheck_again = false;
            self.reload_cached(cx);
        } else if std::mem::take(&mut self.recheck_again) {
            self.reload_if_changed(cx);
        }
    }
    /// After a check of a mailbox the list shows: rebuilds what changed.
    /// Most checks find nothing new, and the list stays as it is. In a view
    /// of several accounts, only the accounts whose mail changed are listed
    /// again and put in place of theirs; the others' mail stays.
    fn reload_if_changed(&mut self, cx: &mut Context<Self>) {
        // Waiting For lists itself whole.
        if self.subs_open || self.summary_open || self.waiting_open || self.account.is_none() {
            self.reload_cached(cx);
            return;
        }
        if self.reload_running {
            self.recheck_again = true;
            return;
        }
        let changed = match self.list_freshness() {
            views::Freshness::Current => return,
            views::Freshness::Stale(changed) if changed.len() < self.scope.accounts.len() => {
                changed
            }
            views::Freshness::Stale(_) | views::Freshness::Unknown => {
                self.reload_cached(cx);
                return;
            }
        };
        let accounts: Vec<String> = changed
            .into_iter()
            .map(|i| self.scope.accounts[i].clone())
            .collect();
        self.reload_running = true;
        let generation = self.load_generation;
        let readying = self.readying(cx);
        let job = Self::account_lists_job(
            accounts,
            self.mailbox(),
            self.within.clone(),
            self.messages.reusable(),
            readying,
        );
        self.list_task(cx, job, move |this, result, cx| {
            this.reload_running = false;
            match result {
                // Another view meanwhile lists itself; these parts are dropped.
                Ok(parts) => {
                    this.replace_account_lists(generation, parts, cx);
                }
                // Not built: the view it was for is gone.
                Err(e) if e.is::<views::Superseded>() => {}
                Err(_) => this.reload_again = true,
            }
            this.reload_follow_up(cx);
        });
    }
    fn load_drafts(&mut self, cx: &mut Context<Self>) {
        let ids = match &self.account {
            Some(id) if fwd::is_view(id) => self.scope.accounts.clone(),
            Some(id) => vec![id.clone()],
            None => vec!["demo".into()],
        };
        let generation = self.load_generation;
        self.task(
            cx,
            move |b| {
                // With the drafts saved or discarded just before.
                composer::wait_for_draft_writes(None);
                let mut drafts = Vec::new();
                for id in &ids {
                    drafts.extend(b.store.drafts(id)?);
                }
                Ok(drafts)
            },
            move |this, result, cx| {
                if generation != this.load_generation || this.folder != Folder::Drafts {
                    return;
                }
                match result {
                    Ok(mut ds) => {
                        // Deleted, while Undo is offered.
                        ds.retain(|d| !this.discarding.contains(&d.id));
                        this.drafts = ds;
                        let next: Listed = this
                            .drafts
                            .iter()
                            .map(|d| {
                                let mut m = Mail {
                                    id: d.id.clone(),
                                    account: d.account.as_str().into(),
                                    folder: Folder::Drafts,
                                    remote_folder: String::new().into(),
                                    uid: 0,
                                    from: d.to.as_str().into(),
                                    sender: if d.to.is_empty() {
                                        t!("ui-new-message").into()
                                    } else {
                                        d.to.as_str().into()
                                    },
                                    to: d.to.as_str().into(),
                                    subject: if d.subject.is_empty() {
                                        t!("ui-no-subject").into()
                                    } else {
                                        d.subject.clone()
                                    },
                                    // Scheduled ones say when they go, or why
                                    // they didn't; the Outbox's that they wait.
                                    snippet: match d.send_at {
                                        Some(_) if d.outbox.is_some() => {
                                            if d.send_error.is_empty() {
                                                t!("outbox-draft-waiting", body = d.body)
                                            } else {
                                                t!(
                                                    "outbox-draft-failed",
                                                    send_error = d.send_error,
                                                    body = d.body
                                                )
                                            }
                                        }
                                        Some(at) => {
                                            let when = crate::manage::composing::describe_later(
                                                at,
                                                chrono::Local::now(),
                                            );
                                            if d.send_error.is_empty() {
                                                t!(
                                                    "ui-scheduled-to-send",
                                                    when = when,
                                                    body = d.body
                                                )
                                            } else {
                                                t!(
                                                    "ui-not-sent",
                                                    when = when,
                                                    send_error = d.send_error,
                                                    body = d.body
                                                )
                                            }
                                        }
                                        None => d.body.clone(),
                                    },
                                    date: d
                                        .send_at
                                        .unwrap_or_else(|| chrono::Utc::now().timestamp()),
                                    unread: false,
                                    starred: false,
                                    size: 0,
                                    body: Some(d.body.clone()).into(),
                                    html: crate::manage::model::OptText::NONE,
                                    message_id: String::new(),
                                    has_attachments: !d.attachments.is_empty(),
                                    gmail_id: 0,
                                    list_unsubscribe: String::new().into(),
                                    one_click: false,
                                    pending: false,
                                    reply_to: String::new().into(),
                                    inline: Default::default(),
                                    ..Mail::default()
                                };
                                m.set_cc(d.cc.clone());
                                m.set_bcc(d.bcc.clone());
                                m
                            })
                            .collect();
                        this.messages.replace(next);
                        this.filter(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }
    /// Opens what a tapped notification tells of: its mailbox, and the
    /// message in it once listed. Menus and Settings over the mail close.
    pub(super) fn open_notified(
        &mut self,
        target: crate::display::notify::Target,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A calendar reminder's: no account, its event or task instead.
        let reminded = target.reminded();
        // A reminder's Join Meeting, pressed where the system opens
        // Picacho for it (iOS): its meeting.
        let meeting = target
            .meeting()
            .filter(|_| target.action.as_deref() == Some(crate::display::notify::JOIN));
        let touch = target.keeps_in_touch();
        if self.onboarding
            || self.retired
            || (reminded.is_none()
                && meeting.is_none()
                && !touch
                && target.reminder_ref().is_none()
                && !self.accounts.iter().any(|a| a.id == target.account))
        {
            return;
        }
        if self.lock.locked {
            if self.lock.deferred.len() < 256 {
                self.lock.deferred.push(applock::Deferred::Open(target));
            }
            return;
        }
        if let Some(url) = meeting {
            self.join_meeting(&url, cx);
            return;
        }
        // A notice with a web page of its own (Proton's): the page.
        if let Some(page) = target.page() {
            cx.open_url(&page);
            return;
        }
        // A reminder's Dismiss or Snooze pressed where the system opens
        // Picacho for it (iOS, or with the app lock on).
        if let Some(action) = target
            .action
            .clone()
            .filter(|a| crate::display::notify::is_reminder_action(a))
        {
            self.quick_action(target, &action, w, cx);
            return;
        }
        if let Some(reminded) = reminded {
            w.activate_window();
            // Seen: dismissed here and on the account's other devices
            // (RFC 9074 §6).
            if target.reminder_ref().is_some() {
                let tapped = target.clone();
                self.task(
                    cx,
                    move |b| {
                        crate::display::notify::act_on_reminder(
                            &b,
                            &tapped,
                            crate::display::notify::DISMISS,
                        )
                    },
                    |_, _: anyhow::Result<()>, _| {},
                );
            }
            self.open_reminded(reminded, w, cx);
            return;
        }
        if touch {
            self.open_keep_in_touch(w, cx);
            return;
        }
        // A digest's notification: its inbox's Summary's Daily digest.
        if let Some(id) = target
            .action
            .as_deref()
            .and_then(crate::manage::summarize::digest::DigestId::from_action)
        {
            w.activate_window();
            self.menu = None;
            if self.modal == Some(Modal::Settings) {
                self.modal = None;
            }
            let scope = id.scope.clone();
            self.open_digest(&scope, Some(id), w, cx);
            return;
        }
        // A button whose press opened Picacho (Reply, from Android's
        // notification or the background process's).
        if let Some(action) = target.action.clone() {
            let target = crate::display::notify::Target {
                action: None,
                ..target
            };
            w.activate_window();
            self.quick_action(target, &action, w, cx);
            return;
        }
        self.menu = None;
        self.presets_for = None;
        if self.modal == Some(Modal::Settings) {
            self.modal = None;
        }
        let open = self.account.as_deref() == Some(target.account.as_str())
            && self.mailbox() == target.mailbox
            && !self.subs_open
            && !self.summary_open
            && !self.waiting_open;
        if !open {
            self.open_mailbox(Some(target.account.clone()), target.mailbox, w, cx);
        }
        self.open_listed = None;
        if let Some(message) = target.message {
            let listed = (open || !self.cache_loading) && self.open_listed_message(&message, cx);
            if !listed {
                // Not listed yet: it may have only just arrived (a push
                // announces it before it is synced). Whatever was open
                // before gives way, and it opens once the list has it.
                if self.selected.is_some() {
                    self.html_view.update(cx, |view, cx| view.clear(cx));
                    self.selected = None;
                    self.read_generation += 1;
                }
                let until = std::time::Instant::now() + NOTIFIED_WAIT;
                self.open_listed = Some((self.load_generation, message.clone(), until));
                if open {
                    self.refresh(cx);
                }
                self.fetch_notified(&target.account, message, w, cx);
            }
        }
        if self.mobile.on {
            self.mobile.mailboxes = false;
            self.mobile_pushed(cx);
        }
        cx.notify();
    }
    /// Mail a push announced is in the cache (`notify::arrived`): the list
    /// shows it, if it shows the account's mail, and a tapped notification
    /// waiting for it opens it.
    fn on_arrival(&mut self, account: &str, cx: &mut Context<Self>) {
        if self.retired || !self.accounts.iter().any(|a| a.id == account) {
            return;
        }
        if self.shows(account) {
            self.reload_if_changed(cx);
        }
        self.refresh_counts(cx);
    }
    /// A tapped notification's message isn't listed yet: it's looked for
    /// in the cache, or fetched (`Backend::fetch_notified`), and opened as
    /// soon as it's there, rather than only when a check lists it (which
    /// left the person in the inbox).
    fn fetch_notified(
        &mut self,
        account: &str,
        message: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        let backend = self.backend.clone();
        let wanted = message.clone();
        cx.spawn_in(w, async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move { backend.fetch_notified(&a, &wanted) })
                .await;
            let Ok(Some(found)) = found else {
                return;
            };
            let _ = this.update_in(cx, |this, w, cx| this.show_notified(&message, found, w, cx));
        })
        .detach();
    }
    /// Opens `found`, the message a tapped notification told of (`asked`,
    /// as the notification named it), if it's still waited for: in the
    /// list when it belongs there, else in its own mailbox.
    fn show_notified(&mut self, asked: &str, found: Mail, w: &mut Window, cx: &mut Context<Self>) {
        let waited = self
            .open_listed
            .as_ref()
            .is_some_and(|(generation, message, until)| {
                *generation == self.load_generation
                    && message == asked
                    && std::time::Instant::now() <= *until
            });
        if !waited || self.selected.is_some() {
            return;
        }
        let listed = self
            .messages
            .entry_of(&found.id)
            .is_some_and(|m| !m.pending());
        let belongs = self.shows(&found.account)
            && (self.folder == Folder::All || found.mailbox() == self.mailbox());
        if !listed && !belongs {
            // Filed elsewhere (a filter, a rule): its own mailbox opens,
            // and it opens once listed there.
            let until = std::time::Instant::now() + NOTIFIED_WAIT;
            self.open_mailbox(Some(found.account.to_string()), found.mailbox(), w, cx);
            self.open_listed = Some((self.load_generation, found.id, until));
            return;
        }
        if !listed {
            self.messages.retain(|m| *m.id != *found.id);
            self.messages.push(found.clone().into());
            self.messages.sort_newest();
            self.filter(cx);
        }
        if self.open_listed_message(&found.id, cx) {
            self.open_listed = None;
            if self.mobile.on {
                self.mobile_pushed(cx);
            }
        }
        cx.notify();
    }
    /// Opens `message` (an id or a Message-ID) when the list has it (not
    /// as a placeholder). True when it did.
    fn open_listed_message(&mut self, message: &str, cx: &mut Context<Self>) -> bool {
        let key = crate::manage::conversation::message_key(message);
        let found = self
            .messages
            .entries()
            .iter()
            .find(|m| !m.pending() && (*m.id == *message || (key != 0 && m.facts.message == key)))
            .map(|m| m.id.to_string());
        let Some(id) = found else {
            return false;
        };
        self.selection.clear();
        self.selecting = false;
        self.select_mode = false;
        self.select(id, cx);
        true
    }
    /// Opens a tapped notification's message once the open mailbox's list
    /// has it (see `open_notified`). Another mailbox opened since, or a
    /// message opened meanwhile, ends the wait.
    fn apply_pending_listed(&mut self, cx: &mut Context<Self>) {
        let Some((generation, message, until)) = self.open_listed.take() else {
            return;
        };
        if generation != self.load_generation
            || self.selected.is_some()
            || self.subs_open
            || std::time::Instant::now() > until
        {
            return;
        }
        if self.cache_loading || !self.open_listed_message(&message, cx) {
            self.open_listed = Some((generation, message, until));
        } else if self.mobile.on {
            self.mobile_pushed(cx);
        }
    }
    fn select(&mut self, id: String, cx: &mut Context<Self>) {
        // A placeholder has nothing to open until it is listed.
        if self.messages.entry_of(&id).is_some_and(|m| m.pending()) {
            return;
        }
        // Clicking the open message again leaves the reader as it is.
        if self.selected.as_ref() == Some(&id) {
            return;
        }
        self.html_view.update(cx, |view, cx| view.clear(cx));
        self.forget_bodies(&id);
        // Attachments previewed in the message left: their pictures go
        // (from memory, and the window's atlas, `textures`).
        let left: Vec<(String, usize)> = self
            .image_previews
            .keys()
            .filter(|(m, _)| *m != id)
            .cloned()
            .collect();
        for key in left {
            if let Some(image) = self.image_previews.remove(&key) {
                crate::display::textures::retire_image(image);
            }
        }
        // A voice note playing stops.
        if self.voice_note.as_ref().is_some_and(|v| v.message() != id) {
            self.voice_note = None;
        }
        // The previous message's source, as Show Raw read it (the source
        // whole, its headers and HTML, laid out in lines): only shown for
        // the open message, so not kept past it.
        if self.details.as_ref().is_some_and(|d| d.id != id) {
            self.details = None;
        }
        // A subscription's mail list gives way to the message; keep its place.
        if self.subs_open && self.selected.is_none() {
            self.subs_return
                .set(Some(self.list_scroll.0.borrow().base_handle.offset()));
        }
        self.selected = Some(id.clone());
        self.details_open = false;
        self.quotes_open = false;
        self.thread_open = false;
        self.patch_open = false;
        self.open_anim += 1;
        self.open_at = Some(std::time::Instant::now());
        self.reveal = None;
        self.anim += 1;
        self.read_generation += 1;
        self.reader_scroll.set_offset(point(px(0.), px(0.)));
        // Its conversation's rows, which the reader shows, are held while
        // it's open (`let_go_around` keeps them).
        if let Some(m) = self.messages.find(&id) {
            let rows = self.listed_conversation(m);
            self.messages.rows_at(&rows);
        }
        // The list holds messages without bodies; show the cached body as
        // soon as it's read (also offline), while the message is read
        // below. Read off the UI thread: a large message's row (its HTML)
        // and its decryption could hold up the click.
        if self.messages.find(&id).is_some_and(|m| m.body.is_none()) {
            let wanted = id.clone();
            self.task(
                cx,
                {
                    let wanted = wanted.clone();
                    move |b| {
                        Ok(b.store
                            .message(&wanted)
                            .ok()
                            .flatten()
                            .filter(|m| m.body.is_some())
                            .map(|full| b.with_readable(vec![full]).remove(0)))
                    }
                },
                move |this, result: anyhow::Result<Option<Mail>>, cx| {
                    let Ok(Some(full)) = result else { return };
                    if this.selected.as_ref() != Some(&wanted) {
                        return;
                    }
                    // Unless the read below came first.
                    if let Some(at) = this.messages.position(&wanted)
                        && this.messages.row(at).is_some_and(|m| m.body.is_none())
                    {
                        let e = &this.messages.entries()[at];
                        let mail = Mail {
                            unread: e.unread(),
                            starred: e.starred(),
                            folder: e.folder,
                            ..full
                        };
                        this.messages.set(at, mail.into());
                        cx.notify();
                    }
                },
            );
        }
        let Some(m) = self.selected_mail() else {
            return;
        };
        // Its reverse aliases show as their contacts once those are known.
        self.learn_contacts(&m, cx);
        // Opening marks the message read immediately; the server catches up.
        self.messages.update(&id, |m| m.unread = false);
        for m in self.demo.iter_mut().filter(|m| m.id == id) {
            m.unread = false;
        }
        if let Some(a) = self.account_of(&m) {
            let account_id = a.id.clone();
            let id2 = id.clone();
            self.reading = Some(id.clone());
            let mark = a.clone();
            // Showing the message doesn't wait for the server to mark it
            // read: that needs the account's connection, which a sync or a
            // download may be using.
            self.task(
                cx,
                move |b| b.read(&a, &m),
                move |this, result, cx| {
                    if this.reading.as_ref() == Some(&id2) {
                        this.reading = None;
                    }
                    this.account_result(&account_id, IssueSource::Read, &result, cx);
                    match result {
                        Ok(mut mail) => {
                            let unread = mail.unread;
                            // Shown read already; the server catches up below.
                            mail.unread = false;
                            if let Some(at) = this.messages.position(&id2) {
                                this.messages.set(at, mail.clone().into());
                            }
                            // Another message opened meanwhile: this one's
                            // body isn't kept in the list (see `forget_bodies`).
                            if this.selected.as_ref() != Some(&id2) {
                                this.forget_bodies(this.selected.clone().as_deref().unwrap_or(""));
                            }
                            this.filter(cx);
                            this.check_brand_on_open(mark.clone(), mail.clone(), cx);
                            this.check_security_key_needed(&mail, cx);
                            if unread {
                                this.mark_read(mark, mail, cx);
                            } else {
                                this.refresh_counts(cx);
                            }
                        }
                        Err(e) => {
                            if e.downcast_ref::<crate::manage::crypto::Locked>().is_some() {
                                // The reader asks for the password instead.
                                if let Some(m) = this.messages.find(&id2) {
                                    this.locked.insert(m.account.to_string());
                                    this.encrypted.insert(m.account.to_string());
                                }
                            } else {
                                this.reload_cached(cx);
                            }
                        }
                    }
                },
            );
        }
        cx.notify();
    }
    /// What was kept for the message no longer open (the reader's prepared
    /// text and HTML, its attachments' pictures, its source as Show Raw
    /// read it), let go when another mailbox opens: each is made again for
    /// the next message opened.
    fn forget_open_message(&mut self) {
        for (_, image) in self.image_previews.drain() {
            crate::display::textures::retire_image(image);
        }
        self.voice_note = None;
        self.details = None;
        self.quote_cache.take();
        self.prepared_html.take();
        self.thumbnail_html.take();
        self.plain_cache.take();
        self.patch_cache.take();
    }
    /// Lets go of the bodies the list holds of messages other than `keep`
    /// (the one being opened). The list holds messages without bodies; each
    /// opened one got its text, HTML and inline images, and kept them until
    /// the list was next loaded whole, so reading through a mailbox grew the
    /// app by every message read. Opened again, a message's body is read
    /// from the cache (as the first time), not downloaded. Drafts, and
    /// messages of no account (the demo), have nowhere to read it back from.
    fn forget_bodies(&mut self, keep: &str) {
        let accounts: HashSet<&str> = self.accounts.iter().map(|a| a.id.as_str()).collect();
        // Bodies are only in rows held: one read here.
        self.messages.update_held_where(
            |m| {
                (m.body.is_some() || m.html.is_some())
                    && m.id != keep
                    && m.folder != Folder::Drafts
                    && accounts.contains(m.account.as_str())
            },
            |m| {
                m.body = crate::manage::model::OptText::NONE;
                m.html = crate::manage::model::OptText::NONE;
                m.inline = crate::manage::model::InlineParts::none();
            },
        );
    }
    /// Marks an opened message read at the server and in the cache. It is
    /// shown read already; a refusal shows the cache as it is.
    fn mark_read(&mut self, a: Account, mail: Mail, cx: &mut Context<Self>) {
        let account_id = a.id.clone();
        let id = mail.id.clone();
        self.task(
            cx,
            move |b| {
                b.change(
                    &a,
                    &Mail {
                        unread: true,
                        ..mail
                    },
                    Change::Read(true),
                )
            },
            move |this, result, cx| {
                this.account_result(&account_id, IssueSource::Read, &result, cx);
                match result {
                    Ok(changed) => {
                        this.messages.update(&id, |m| {
                            m.unread = changed.unread;
                            m.starred = changed.starred;
                        });
                        this.filter(cx);
                        this.refresh_counts(cx);
                    }
                    Err(_) => this.reload_cached(cx),
                }
            },
        );
    }
    /// Applies a change to messages immediately and reverts it if the server
    /// rejects it.
    fn apply(&mut self, ids: Vec<String>, change: Change, cx: &mut Context<Self>) {
        if self.wait_for_rows(&ids, cx, {
            let (ids, change) = (ids.clone(), change.clone());
            move |this, cx| this.apply(ids, change, cx)
        }) {
            return;
        }
        let ids: HashSet<String> = ids.into_iter().collect();
        let before: Vec<Mail> = self
            .messages
            .picked_rows(|m| ids.contains(&*m.id))
            .map(|m| m.to_mail())
            .collect();
        if before.is_empty() {
            return;
        }
        self.ask_tuta_report(&before, &change, cx);
        self.messages
            .update_where(|m| ids.contains(&*m.id), |m| change.apply(m));
        for m in self.demo.iter_mut().filter(|m| ids.contains(&m.id)) {
            change.apply(m);
        }
        // A pin kept here belongs to the folder the message leaves (and
        // comes back with Undo).
        let pinned_here: HashSet<String> = if change.moves() {
            ids.iter()
                .filter(|id| self.org.overlay.pins.has(id))
                .cloned()
                .collect()
        } else {
            HashSet::new()
        };
        if !pinned_here.is_empty() {
            let pins = Arc::make_mut(&mut self.org.overlay.pins);
            for id in &pinned_here {
                pins.forget(id);
            }
        }
        // A subscription lists its mail in every folder but Spam and Trash;
        // the Reading stream only the Inbox's.
        let leaves = match change {
            Change::Move(folder) if self.subs_open && !self.subs_stream => {
                matches!(folder, Folder::Junk | Folder::Trash)
            }
            Change::MoveTo(_) if self.subs_open && !self.subs_stream => false,
            // All Mail lists every mailbox: moved mail stays where it is.
            Change::Move(_) | Change::MoveTo(_) if self.folder == Folder::All => false,
            Change::Move(_) | Change::MoveTo(_) => true,
            _ => self.folder == Folder::Starred && change == Change::Star(false),
        };
        if leaves {
            self.messages.retain(|m| !ids.contains(&*m.id));
            if self.selected.as_ref().is_some_and(|s| ids.contains(s)) {
                self.selected = None;
            }
        }
        self.filter(cx);
        if self.selection.is_empty() {
            self.selecting = false;
            self.select_mode = false;
        }
        cx.notify();
        // A view can list several mailboxes; each one's server gets its own.
        let mut groups: Vec<(Account, Vec<Mail>)> = vec![];
        for m in before {
            let Some(a) = self.account_of(&m) else {
                continue;
            };
            match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                Some((_, ms)) => ms.push(m),
                None => groups.push((a, vec![m])),
            }
        }
        // A move says so at once, with Undo, rather than once the server
        // has done it: on a phone, a swipe's toast came seconds later (or
        // not at all, another notice having taken its place). Undo pressed
        // before the server is done waits for it (`undo`).
        let destination = groups
            .first()
            .and_then(|(a, _)| self.destination_label(&a.id, &change));
        if let Some(to) = destination {
            let count: usize = groups.iter().map(|(_, ms)| ms.len()).sum();
            let moved = groups
                .iter()
                .map(|(a, ms)| {
                    let moved = ms
                        .iter()
                        .map(|before| Moved {
                            before: before.clone(),
                            change: change.clone(),
                            pinned_here: pinned_here.contains(&before.id),
                        })
                        .collect();
                    (a.id.clone(), moved)
                })
                .collect();
            self.notice_undo(
                t!("ui-moved-messages-to", count = count, to = to),
                Undo::Moves(moved),
                cx,
            );
        }
        for (a, before) in groups {
            let generation = self.load_generation;
            let sent = before.clone();
            let account_id = a.id.clone();
            let change = change.clone();
            let sending = change.clone();
            let moving = change.moves();
            if moving {
                *self.moves_in_flight.entry(account_id.clone()).or_default() += 1;
            }
            let moved_ids: HashSet<String> = before.iter().map(|m| m.id.clone()).collect();
            self.task(
                cx,
                move |b| {
                    let teaches = sent
                        .iter()
                        .any(|m| crate::manage::junk::lesson_of(m.folder, &sending).is_some());
                    let lesson = teaches.then(|| sending.clone());
                    b.change_many(&a, &sent, sending)?;
                    // Moved into or out of Spam by hand: the junk filter
                    // learns which it is.
                    if let Some(change) = lesson {
                        crate::manage::junk::learn_from_change(&b.store, &sent, &change);
                    }
                    Ok(())
                },
                move |this, result, cx| {
                    if moving {
                        let failed = if result.is_ok() {
                            None
                        } else {
                            Some(&moved_ids)
                        };
                        this.move_landed(&account_id, failed, cx);
                    }
                    this.refresh_counts(cx);
                    this.account_result(&account_id, IssueSource::Change, &result, cx);
                    match result {
                        Ok(()) => {
                            // Moved mail has new identities in its new mailbox.
                            if change.moves() && this.folder == Folder::All {
                                this.reload_cached(cx);
                            }
                        }
                        Err(_) => {
                            if generation == this.load_generation {
                                for old in before {
                                    this.messages.put(old.into());
                                }
                                this.messages.sort_newest();
                                this.filter(cx);
                            }
                            this.reload_cached(cx);
                        }
                    }
                },
            );
        }
    }
    /// The notice's Undo: puts back what it says was just done.
    fn undo(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.undo.take() else {
            return;
        };
        self.status.clear();
        match undo {
            Undo::Snooze(account, message_ids) => {
                if let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() {
                    self.wake_account(a, message_ids, cx);
                }
            }
            Undo::TaskAdded(uid) => self.remove_added_task(uid, cx),
            Undo::TasksAdded(uids) => self.remove_added_tasks(uids, cx),
            Undo::TaskDone(uid) => self.reopen_task_now(uid, cx),
            Undo::TaskMoved(uid, column) => self.move_task_to(uid, column, false, cx),
            Undo::TaskPriority(uid, priority) => self.restore_task_priority(uid, priority, cx),
            Undo::NoteAdded(notebook, uid) => self.remove_added_note(notebook, uid, cx),
            Undo::Redirect(token) => self.cancel_redirect(token, cx),
            Undo::PatchSeries(token) => self.cancel_patch_series(token, cx),
            Undo::FocusAdded(uids) => self.remove_focus_blocks(uids, cx),
            Undo::Draft(id) => {
                if self.discarding.remove(&id) && self.folder == Folder::Drafts {
                    self.load_drafts(cx);
                }
            }
            Undo::Moves(groups) => {
                // Back in the list at once; the server catches up.
                let mailbox = self.mailbox();
                for m in groups.iter().flat_map(|(_, moved)| moved) {
                    if (self.folder == Folder::All || m.before.mailbox() == mailbox)
                        && !self.messages.contains(&m.before.id)
                    {
                        self.messages.push(m.before.clone().into());
                    }
                }
                self.messages.sort_newest();
                self.filter(cx);
                for (account, moved) in groups {
                    // The move itself is still on its way to the server:
                    // undone once it's there (`move_landed`).
                    if self.moves_in_flight.get(&account).is_some_and(|n| *n > 0) {
                        self.undo_after_moves.push((account, moved));
                    } else {
                        self.undo_moves(&account, moved, cx);
                    }
                }
            }
        }
        cx.notify();
    }
    /// Discards draft `id` (here, and at its server at the next draft sync).
    fn discard_draft_now(&mut self, id: &str, cx: &mut Context<Self>) {
        let account = self
            .backend
            .store
            .draft(id)
            .ok()
            .flatten()
            .map(|d| d.account);
        // After its saves, in order (`composer::queue_draft_write`).
        let backend = self.backend.clone();
        let gone = id.to_owned();
        drop(composer::queue_draft_write(move || {
            backend.discard_draft(&gone)
        }));
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
        }
        if let Some(account) = account {
            self.sync_drafts_soon(&account, cx);
        }
    }
    /// Drafts deleted whose Undo is still offered are discarded now: Picacho
    /// is quitting.
    fn discard_pending_drafts(&mut self) {
        for id in std::mem::take(&mut self.discarding) {
            let backend = self.backend.clone();
            drop(composer::queue_draft_write(move || {
                backend.discard_draft(&id)
            }));
        }
    }
    /// Moves `moved` (of `account`) back where they were, at the server.
    fn undo_moves(&mut self, account: &str, moved: Vec<Moved>, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        let count = moved.len();
        let account_id = a.id.clone();
        self.task(
            cx,
            move |b| {
                let undone = b.undo_move(&a, &moved)?;
                // What the moves taught the junk filter is forgotten.
                let taught: Vec<Mail> = moved
                    .iter()
                    .filter(|m| {
                        crate::manage::junk::lesson_of(m.before.folder, &m.change).is_some()
                    })
                    .map(|m| m.before.clone())
                    .collect();
                if let Err(e) = crate::manage::junk::forget(&b.store, &taught) {
                    eprintln!("Picacho: the junk filter couldn't forget mail moved back: {e:#}");
                }
                Ok(undone)
            },
            move |this, result, cx| {
                this.account_result(&account_id, IssueSource::Change, &result, cx);
                match result {
                    Ok(_) => this.notice(t!("ui-moved-messages-back", count = count), false, cx),
                    Err(e) => this.notice(t!("ui-couldnt-undo", e = format!("{:#}", e)), true, cx),
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
    }
    /// One of `account`'s moves reached the server, or failed (`failed`:
    /// the messages it was to move). Once none is on its way, Undo pressed
    /// meanwhile moves the mail back; mail that never moved has nothing to
    /// undo, and the notice offering it no longer does.
    fn move_landed(
        &mut self,
        account: &str,
        failed: Option<&HashSet<String>>,
        cx: &mut Context<Self>,
    ) {
        let left = match self.moves_in_flight.get_mut(account) {
            Some(n) => {
                *n = n.saturating_sub(1);
                *n
            }
            None => 0,
        };
        if left == 0 {
            self.moves_in_flight.remove(account);
        }
        if let Some(failed) = failed {
            let unmoved = |groups: &mut Vec<(String, Vec<Moved>)>| {
                for (a, moved) in groups.iter_mut() {
                    if a == account {
                        moved.retain(|m| !failed.contains(&m.before.id));
                    }
                }
                groups.retain(|(_, moved)| !moved.is_empty());
            };
            unmoved(&mut self.undo_after_moves);
            if let Some(Undo::Moves(groups)) = &mut self.undo {
                unmoved(groups);
                if groups.is_empty() {
                    self.undo = None;
                    self.status.clear();
                }
            }
        }
        if left > 0 {
            return;
        }
        let (waiting, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.undo_after_moves)
            .into_iter()
            .partition(|(a, _)| a == account);
        self.undo_after_moves = rest;
        for (account, moved) in waiting {
            self.undo_moves(&account, moved, cx);
        }
    }
    /// Where a move puts an account's mail, as the sidebar names it.
    pub(super) fn destination_label(&self, account: &str, change: &Change) -> Option<String> {
        match change {
            Change::Move(folder) => Some(folder.label().into()),
            Change::MoveTo(name) => Some(self.folder_label(account, name)),
            _ => None,
        }
    }
    /// The account whose server folders `target` can move into: the one
    /// all of its mail is in, when that account keeps folders on its
    /// server and has some of its own. Also the server folder all of it is
    /// in already, if any, which isn't offered.
    fn move_account(&self, target: &MoveTarget) -> Option<(String, Option<String>)> {
        // By their entries: menus are drawn every frame they're up.
        let entries = self.messages.entries().iter();
        let (account, mails): (String, Vec<&ListEntry>) = match target {
            MoveTarget::Subscription(sub) => (sub.account.clone(), vec![]),
            MoveTarget::Mail(ids) => {
                let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
                let mails: Vec<&ListEntry> = entries.filter(|m| ids.contains(&*m.id)).collect();
                (mails.first()?.account().to_owned(), mails)
            }
            MoveTarget::Selection => {
                let mails: Vec<&ListEntry> = entries
                    .filter(|m| self.selection.contains(&*m.id))
                    .collect();
                (mails.first()?.account().to_owned(), mails)
            }
        };
        if mails.iter().any(|m| m.account() != account)
            || !self.manages_folders(&account)
            || self.folders.get(&account).is_none_or(|fs| fs.is_empty())
        {
            return None;
        }
        let first = mails.first();
        let within = first
            .filter(|f| {
                f.folder == Folder::Other
                    && mails.iter().all(|m| {
                        m.folder == Folder::Other && m.remote_folder() == f.remote_folder()
                    })
            })
            .map(|f| f.remote_folder().to_owned());
        Some((account, within))
    }
    /// The "Move to Folder…" entry for a menu, when there are folders to offer.
    fn move_folder_entry(
        &self,
        label: impl Into<SharedString>,
        target: MoveTarget,
    ) -> Option<Entry> {
        let (account, within) = self.move_account(&target)?;
        let others = self
            .folders
            .get(&account)?
            .iter()
            .any(|f| Some(&f.name) != within.as_ref());
        others.then(|| entry(label, "folder", Action::MoveMenu(target)))
    }
    /// The "Copy to Folder…" entry for a menu, when there are folders to
    /// copy messages into (a subscription's mail is only moved).
    fn copy_folder_entry(
        &self,
        label: impl Into<SharedString>,
        target: MoveTarget,
    ) -> Option<Entry> {
        if matches!(target, MoveTarget::Subscription(_)) {
            return None;
        }
        self.move_folder_entry("", target.clone())?;
        Some(entry(label, "copy", Action::CopyMenu(target)))
    }
    /// The messages a menu's target names (none for a subscription).
    fn target_ids(&self, target: &MoveTarget) -> Vec<String> {
        match target {
            MoveTarget::Mail(ids) => ids.clone(),
            MoveTarget::Selection => self.selection.iter().cloned().collect(),
            MoveTarget::Subscription(_) => vec![],
        }
    }
    /// The IMAP account whose labels `target`'s messages can have: the one
    /// they are all from.
    fn label_account(&self, target: &MoveTarget) -> Option<&Account> {
        // A set: looked up for every listed message, as menus draw.
        let ids: HashSet<String> = self.target_ids(target).into_iter().collect();
        let mut mails = self
            .messages
            .entries()
            .iter()
            .filter(|m| ids.contains(&*m.id));
        let first = mails.next()?;
        if mails.any(|m| m.account() != first.account()) {
            return None;
        }
        self.accounts
            .iter()
            .find(|a| a.id == first.account() && a.provider != Provider::Pop3)
    }
    /// The "Labels…" entry for a message menu.
    fn label_entry(&self, label: impl Into<SharedString>, target: MoveTarget) -> Option<Entry> {
        self.label_account(&target)?;
        Some(entry(label, "tag", Action::LabelMenu(target)))
    }
    /// The label picker: labels in use on the account (and Gmail's own
    /// labels, its folders), checked where every message has one; choosing
    /// one adds or removes it.
    fn label_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        let Some(a) = self.label_account(target) else {
            return vec![];
        };
        let ids = self.target_ids(target);
        let chosen: HashSet<&str> = ids.iter().map(String::as_str).collect();
        // By their entries: the menu draws every frame it's up.
        let mails: Vec<&ListEntry> = self
            .messages
            .entries()
            .iter()
            .filter(|m| chosen.contains(&*m.id))
            .collect();
        let gmail = a.provider == Provider::Gmail;
        // As found in the background (`Action::LabelMenu`).
        let mut known = self.backend.store.cached_labels(&a.id).unwrap_or_default();
        if gmail {
            known.extend(
                self.folders
                    .get(&a.id)
                    .into_iter()
                    .flatten()
                    .filter(|f| !f.name.starts_with("[Gmail]"))
                    .map(|f| f.name.clone()),
            );
        }
        known.extend(
            mails
                .iter()
                .flat_map(|m| m.labels().iter())
                .filter(|l| !crate::manage::backend::team::is_team_label(l))
                .map(|l| l.to_string()),
        );
        known.sort_by_key(|l| l.to_lowercase());
        known.dedup();
        let mut entries: Vec<Entry> = known
            .into_iter()
            .map(|label| {
                let all = mails
                    .iter()
                    .all(|m| m.labels().iter().any(|l| *l == *label));
                let shown = if gmail {
                    crate::sync::transport::decode_name(&label)
                } else {
                    label.clone()
                };
                let change = Change::Label(label, !all);
                let action = match target {
                    MoveTarget::Selection => Action::ApplySelection(change),
                    _ => Action::Apply(ids.clone(), change),
                };
                // Each with a dot of its color, where it has one.
                let color = self.labels.color_of(&shown);
                swatched(
                    checked(label_colors::label_name(&shown).into_owned(), all, action),
                    color,
                )
            })
            .collect();
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.push(entry(
            t!("ui-new-label"),
            "plus",
            Action::NewLabel(target.clone()),
        ));
        entries.push(entry(
            t!("label-colors-label-colors"),
            "palette",
            Action::Labels(label_colors::LabelAction::OpenSettings),
        ));
        entries
    }
    /// Applies a change to a menu's target.
    fn apply_target(
        &mut self,
        target: MoveTarget,
        ids: Vec<String>,
        change: Change,
        cx: &mut Context<Self>,
    ) {
        match target {
            MoveTarget::Subscription(sub) => self.change_subscription(*sub, change, cx),
            _ => self.apply(ids, change, cx),
        }
    }
    /// Deletes mail for good, as confirmed: it leaves the list at once and
    /// comes back if the server refuses.
    fn erase(&mut self, erase: Erase, cx: &mut Context<Self>) {
        self.modal = None;
        match erase {
            Erase::Mail(ids)
                if self.wait_for_rows(&ids, cx, {
                    let ids = ids.clone();
                    move |this, cx| this.erase(Erase::Mail(ids), cx)
                }) => {}
            Erase::Mail(ids) => {
                // Looked up for every listed message: a set, not the list
                // (thousands chosen in a long mailbox took seconds).
                let ids: HashSet<String> = ids.into_iter().collect();
                let gone: Vec<Mail> = self
                    .messages
                    .picked_rows(|m| ids.contains(&*m.id))
                    .map(|m| m.to_mail())
                    .collect();
                self.messages.retain(|m| !ids.contains(&*m.id));
                self.selection.retain(|id| !ids.contains(id));
                if self.selected.as_ref().is_some_and(|s| ids.contains(s)) {
                    self.selected = None;
                }
                self.filter(cx);
                let mut groups: Vec<(Account, Vec<Mail>)> = vec![];
                for m in gone {
                    let Some(a) = self.account_of(&m) else {
                        continue;
                    };
                    match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                        Some((_, ms)) => ms.push(m),
                        None => groups.push((a, vec![m])),
                    }
                }
                for (a, mails) in groups {
                    let count = mails.len();
                    let id = a.id.clone();
                    self.task(
                        cx,
                        move |b| b.delete_forever(&a, &mails),
                        move |this, result, cx| {
                            this.account_result(&id, IssueSource::Change, &result, cx);
                            this.refresh_counts(cx);
                            match result {
                                Ok(()) => this.notice(
                                    t!("ui-deleted-messages-permanently", count = count),
                                    false,
                                    cx,
                                ),
                                Err(e) => {
                                    this.notice(
                                        t!("ui-couldnt-delete-2", e = format!("{:#}", e)),
                                        true,
                                        cx,
                                    );
                                    this.reload_cached(cx);
                                }
                            }
                        },
                    );
                }
            }
            Erase::Mailbox(id, folder) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                if self.shows(&id) && self.folder == folder {
                    self.messages.retain(|m| m.account() != id);
                    self.selected = None;
                    self.selection.clear();
                    self.filter(cx);
                }
                self.task(
                    cx,
                    move |b| b.empty_mailbox(&a, folder),
                    move |this, result, cx| {
                        this.account_result(&id, IssueSource::Change, &result, cx);
                        this.refresh_counts(cx);
                        match result {
                            Ok(n) => this.notice(
                                t!(
                                    "ui-emptied-message",
                                    label = folder.label(),
                                    count = n,
                                    shown = fmt_count(n)
                                ),
                                false,
                                cx,
                            ),
                            Err(e) => {
                                this.notice(
                                    t!(
                                        "ui-couldnt-empty",
                                        label = folder.label(),
                                        e = format!("{:#}", e)
                                    ),
                                    true,
                                    cx,
                                );
                                this.reload_cached(cx);
                            }
                        }
                    },
                );
            }
        }
        cx.notify();
    }
    /// The dialog asking before mail is deleted for good.
    fn erase_modal(&self, erase: &Erase) -> AnyElement {
        let c = self.colors();
        let (question, pop) = match erase {
            Erase::Mail(ids) => {
                // Drawn every frame the dialog is up: a set, not the list.
                let chosen: HashSet<&str> = ids.iter().map(String::as_str).collect();
                let pop = self
                    .messages
                    .entries()
                    .iter()
                    .filter(|m| chosen.contains(&*m.id))
                    .any(|m| {
                        self.accounts
                            .iter()
                            .any(|a| a.id == m.account() && a.provider == Provider::Pop3)
                    });
                (
                    t!(
                        "ui-delete-messages-permanently",
                        count = ids.len(),
                        shown = fmt_count(ids.len())
                    ),
                    pop,
                )
            }
            Erase::Mailbox(id, folder) => {
                let a = self.accounts.iter().find(|a| &a.id == id);
                (
                    t!(
                        "ui-empty-in",
                        label = folder.label(),
                        account = a.map(|a| a.email.as_str()).unwrap_or_default()
                    ),
                    a.is_some_and(|a| a.provider == Provider::Pop3),
                )
            }
        };
        div()
            .id("erase")
            .debug_selector(|| "erase".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(question),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if pop {
                        t!("ui-theyre-deleted-from-this-computer-the")
                    } else {
                        t!("ui-theyre-deleted-from-the-server-and")
                    }),
            )
            .into_any_element()
    }
    /// The dialog naming a new label.
    fn new_label_modal(&self, target: &MoveTarget) -> AnyElement {
        let c = self.colors();
        let n = self.target_ids(target).len();
        div()
            .id("new-label")
            .debug_selector(|| "new-label".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!(
                        "ui-a-label-for-these-messages-kept",
                        count = n,
                        shown = fmt_count(n)
                    )),
            )
            .child(
                div()
                    .id("new-label-name")
                    .debug_selector(|| "new-label-name".into())
                    .child(
                        field(Input::new(&self.label_input), c, false)
                            .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                            .text_size(c.ts(13.)),
                    ),
            )
            .into_any_element()
    }
    /// The folder picker: the account's own server folders, nested as in
    /// the sidebar, each moving `target` there.
    fn move_folder_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        self.folder_picker(target, |f| {
            let change = Change::MoveTo(f.name.clone());
            match target {
                MoveTarget::Mail(ids) => Action::Apply(ids.clone(), change),
                MoveTarget::Selection => Action::ApplySelection(change),
                MoveTarget::Subscription(sub) => Action::ChangeSubscription(sub.clone(), change),
            }
        })
    }
    /// The folder picker for copies: as for moves, each folder copying
    /// `target`'s messages there. A subscription's mail isn't copied.
    fn copy_folder_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        if matches!(target, MoveTarget::Subscription(_)) {
            return vec![];
        }
        self.folder_picker(target, |f| {
            Action::CopyToFolder(target.clone(), f.name.clone())
        })
    }
    /// The account's own server folders `target` can go into, nested and
    /// ordered as in the sidebar, but not the one it's all in already.
    fn folder_picker(
        &self,
        target: &MoveTarget,
        action: impl Fn(&RemoteFolder) -> Action,
    ) -> Vec<Entry> {
        let Some((account, within)) = self.move_account(target) else {
            return vec![];
        };
        // In the sidebar's order, and like it, without the folders not
        // subscribed to where it leaves them out.
        let hide = self.hides_unsubscribed(&account);
        self.ordered_folders(&account)
            .iter()
            .filter(|f| Some(&f.name) != within.as_ref())
            .filter(|f| !(hide && f.subscribed == Some(false)))
            .map(|f| {
                // Em spaces indent subfolders beneath their parents.
                let label = format!("{}{}", "\u{2003}".repeat(f.depth), f.label);
                entry(label, "folder", action(f))
            })
            .collect()
    }
    /// Puts a copy of messages in one of their account's server folders;
    /// they stay where they are, so the list is unchanged (but for Gmail,
    /// whose folders are labels: the label shows once the cache is read
    /// again). The messages must all be from one account that keeps the
    /// folder on its server, and aren't copied into the folder they're in.
    fn copy_to_folder(&mut self, ids: Vec<String>, name: String, cx: &mut Context<Self>) {
        if self.wait_for_rows(&ids, cx, {
            let (ids, name) = (ids.clone(), name.clone());
            move |this, cx| this.copy_to_folder(ids, name, cx)
        }) {
            return;
        }
        let chosen: HashSet<String> = ids.into_iter().collect();
        let mails: Vec<Mail> = self
            .messages
            .picked_rows(|m| chosen.contains(&*m.id))
            .map(|m| m.to_mail())
            .collect();
        let Some(account) = mails.first().map(|m| m.account.clone()) else {
            return;
        };
        if mails.iter().any(|m| m.account != account) || !self.manages_folders(&account) {
            return;
        }
        // Only a folder the account is known to have: the name comes from
        // a menu or the palette, but the list may have changed since.
        if !self
            .folders
            .get(&*account)
            .is_some_and(|fs| fs.iter().any(|f| f.name == name))
        {
            return;
        }
        let mails: Vec<Mail> = mails
            .into_iter()
            .filter(|m| !(m.folder == Folder::Other && m.remote_folder == name))
            .collect();
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        if mails.is_empty() {
            return;
        }
        let count = mails.len();
        let to = self.folder_label(&account, &name);
        self.notice(
            t!("ui-copying-messages-to", count = count, to = to.clone()),
            false,
            cx,
        );
        self.task(
            cx,
            move |b| b.copy_to_folder(&a, &mails, &name),
            move |this, result, cx| match result {
                Ok(()) => {
                    this.notice(
                        t!("ui-copied-messages-to", count = count, to = to),
                        false,
                        cx,
                    );
                    this.reload_cached(cx);
                    this.refresh_counts(cx);
                }
                Err(e) => this.notice(
                    t!("ui-couldnt-copy-messages", e = format!("{e:#}")),
                    true,
                    cx,
                ),
            },
        );
    }
    fn mark_all_read(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        if fwd::is_view(&id) {
            self.mark_view_read(id, mailbox, cx);
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        // While delivery holds inbox mail (`manage::delivery`), what waits
        // hasn't been seen and stays unread: the delivered unread mail of
        // the inbox (or All Mail, or Starred, which list it too) is marked
        // by id, rather than the whole mailbox at the server.
        let holding = (matches!(
            mailbox,
            Mailbox::Standard(Folder::Inbox | Folder::All | Folder::Starred)
        ) && self.control.delivery.active())
        .then(|| self.control.clone());
        if self.account.as_ref() == Some(&id) && self.mailbox() == mailbox {
            let now = chrono::Local::now();
            let hold = holding
                .as_ref()
                .and_then(|c| c.holding(&now).map(|h| (c, h)));
            let searched = self.searched();
            self.messages.mark_read_where(
                |m, _| {
                    !hold.is_some_and(|(c, h)| {
                        crate::manage::inbox_control::InboxControl::holds_parts(
                            &h,
                            m.folder,
                            m.pending(),
                            m.date,
                            || c.is_vip(&m.from),
                        )
                    })
                },
                searched,
            );
            self.filter(cx);
        }
        self.unread.remove(&(id.clone(), mailbox.key()));
        self.task(
            cx,
            move |b| match holding {
                Some(control) => {
                    let now = chrono::Local::now();
                    let hold = control.holding(&now);
                    let delivered: Vec<Mail> = b
                        .store
                        .unread_summaries(&a.id, mailbox.clone())?
                        .into_iter()
                        .filter(|m| !hold.is_some_and(|h| control.holds_with(&h, m)))
                        .collect();
                    if delivered.is_empty() {
                        return Ok(());
                    }
                    b.change_many(&a, &delivered, Change::Read(true))
                }
                None => b.mark_all_read(&a, &mailbox),
            },
            move |this, result, cx| {
                this.refresh_counts(cx);
                this.account_result(&id, IssueSource::Change, &result, cx);
                if result.is_err() {
                    this.reload_cached(cx);
                }
            },
        );
    }
    /// Saves a mailbox to an mbox file the person chooses.
    fn export_mailbox(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let title = match &mailbox {
            Mailbox::Standard(folder) => folder.label().to_owned(),
            Mailbox::Remote(name) => name.rsplit(['/', '.']).next().unwrap_or(name).to_owned(),
        };
        let stem: String = format!("{} {title}", a.email)
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_.@".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .take(80)
            .collect();
        let name = format!("{}.mbox", stem.trim());
        let start = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .filter(|home| home.is_dir())
            .unwrap_or_else(|| self.save_start());
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.notice(t!("ui-exporting"), false, cx);
            let stop = Arc::new(AtomicBool::new(false));
            this.task(
                cx,
                move |b| {
                    let moved = b.export_mailbox(&a, &mailbox, target.path(), &stop)?;
                    target.commit()?;
                    Ok(moved)
                },
                |this, result, cx| match result {
                    Ok(moved) => this.notice(
                        moved.notice(crate::manage::backend::archive::Done::Exported),
                        false,
                        cx,
                    ),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }
    /// Adds mbox and .eml files the person chooses to a mailbox.
    fn import_mail(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("ui-import").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.notice(t!("ui-importing"), false, cx);
                let stop = Arc::new(AtomicBool::new(false));
                let shown = mailbox.clone();
                this.task(
                    cx,
                    move |b| b.import_messages(&a, &mailbox, &paths, &stop),
                    move |this, result, cx| match result {
                        Ok(moved) => {
                            this.notice(
                                moved.notice(crate::manage::backend::archive::Done::Imported),
                                false,
                                cx,
                            );
                            if this.account.as_ref() == Some(&id) && this.mailbox() == shown {
                                this.refresh(cx);
                            }
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            });
        })
        .detach();
    }
    fn close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // The command palette is above everything else.
        if self.palette_escape(w, cx) {
            return;
        }
        // A phone goes back one screen at a time (Android's Back, Escape).
        if self.mobile.on && self.mobile_back(w, cx) {
            return;
        }
        if self.menu.take().is_some()
            || self.presets_for.take().is_some()
            || self.model_confirm.take().is_some()
        {
            cx.notify();
            return;
        }
        // The theme editor closes without saving, as its Cancel does.
        if self.theme_editor.is_some() {
            self.theme_action(theme_editor::ThemeAction::Cancel, w, cx);
            return;
        }
        if self.cancel_rename(w, cx) || self.cancel_parcel_edit(w, cx) {
            return;
        }
        // A sharing change waiting to be confirmed is dropped first.
        if self.modal == Some(Modal::MailboxSharing)
            && let Some(o) = &mut self.mailbox_acl.open
            && o.pending.take().is_some()
        {
            cx.notify();
            return;
        }
        if self.modal.is_none() && self.find.open {
            self.tool_action(tools::ToolAction::FindClose, w, cx);
            return;
        }
        if self.modal.is_none() {
            if self.selecting {
                self.selection.clear();
                self.select_mode = false;
                self.sync_selecting();
            } else if self.quick_escape(w, cx) {
                return;
            } else if self.search_open {
                self.close_search(w, cx);
            } else if self.subs_open && self.selected.is_some() {
                self.handle(Action::BackToList, w, cx);
            } else if self.subs_open && self.subs_mail_open() {
                self.close_subscription(w, cx);
            } else if self.summary_open && self.summary_packages && self.summary_search {
                self.search_parcels(false, w, cx);
            } else if self.summary_open && self.summary_receipts && self.receipts_search {
                self.search_receipts(false, w, cx);
            } else if self.summary_open
                && (self.summary_packages
                    || self.summary_receipts
                    || self.summary_digest
                    || self.summary_trips)
            {
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
            } else if self.mobile.on || window::content_size(w).width < px(900.) {
                self.selected = None;
                self.read_generation += 1;
            }
            cx.notify();
            return;
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.connecting = false;
        self.sign_in_retry = false;
        self.backend.forget_sign_in();
        self.discovering = false;
        self.setup_generation += 1;
        self.modal = None;
        // A folder's sharing is let go of; a late answer finds it gone.
        self.mailbox_acl.open = None;
        // Its pages are let go of.
        self.print_preview = None;
        self.print_preview_subscription = None;
        // And the attachment preview's, with its renderer.
        self.attachment_preview = None;
        self.attachment_preview_subscription = None;
        self.attachment_preview_item = None;
        self.status.clear();
        self.error = false;
        self.drop_proton_login(cx);
        for i in [PASSWORD, TOTP, MAILBOX_PASSWORD, KEY_PIN] {
            Self::set(&self.form[i], "", w, cx);
        }
        self.focus.focus(w, cx);
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
        }
        cx.notify();
    }
    fn begin_setup(&mut self, step: Step, w: &mut Window, cx: &mut Context<Self>) {
        self.drop_proton_login(cx);
        for i in [
            EMAIL,
            PASSWORD,
            LOGIN,
            TOTP,
            MAILBOX_PASSWORD,
            KEY_PIN,
            SSO_ISSUER,
            SSO_CLIENT,
        ] {
            Self::set(&self.form[i], "", w, cx);
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.sign_in_retry = false;
        self.backend.forget_sign_in();
        self.setup_generation += 1;
        self.step = step;
        self.discovering = false;
        self.manual = false;
        self.connecting = false;
        self.service = Service::Other;
        self.provider = Provider::Imap;
        self.oauth = false;
        self.setup_kerberos = false;
        self.setup_basic = false;
        self.setup_basic_offered = false;
        self.setup_api = false;
        self.setup_sso = false;
        self.sso_scope.clear();
        self.status.clear();
        self.anim += 1;
        if step == Step::Email {
            self.form[EMAIL].update(cx, |s, cx| s.focus(w, cx));
        }
    }
    /// Picks a service from the provider list. Browser sign-in starts at
    /// once; password services ask for the address and password.
    fn choose_service(&mut self, service: Service, w: &mut Window, cx: &mut Context<Self>) {
        if self.connecting {
            return;
        }
        // Without Direct in this build, Proton Mail is its Bridge sign-in.
        let service = if service == Service::Proton && !self.proton_direct {
            Service::ProtonBridge
        } else {
            service
        };
        self.drop_proton_login(cx);
        self.status.clear();
        self.manual = false;
        self.anim += 1;
        if service == Service::Other {
            self.service = Service::Other;
            self.step = Step::Email;
            self.form[EMAIL].update(cx, |s, cx| s.focus(w, cx));
            return;
        }
        self.service = service;
        self.provider = service.provider();
        self.setup_token = false;
        self.oauth = service.sign_in() == SignIn::Browser;
        self.step = Step::Credentials;
        if let Some(a) = service.account("") {
            self.apply_settings(
                &discover::Settings {
                    provider: a.provider,
                    incoming_host: a.incoming_host,
                    incoming_port: a.incoming_port,
                    smtp_host: a.smtp_host,
                    smtp_port: a.smtp_port,
                    smtp_tls: a.smtp_tls,
                    incoming_starttls: a.incoming_starttls,
                    ..Default::default()
                },
                w,
                cx,
            );
        }
        if self.sign_in().typed() {
            let field = if Self::value(&self.form[EMAIL], cx).is_empty() {
                EMAIL
            } else {
                PASSWORD
            };
            self.form[field].update(cx, |s, cx| s.focus(w, cx));
        } else {
            self.connect(cx);
        }
    }
    fn apply_settings(&mut self, settings: &discover::Settings, w: &mut Window, cx: &mut App) {
        self.provider = settings.provider;
        Self::set(&self.form[IMAP_HOST], settings.incoming_host.clone(), w, cx);
        Self::set(
            &self.form[IMAP_PORT],
            settings.incoming_port.to_string(),
            w,
            cx,
        );
        Self::set(&self.form[SMTP_HOST], settings.smtp_host.clone(), w, cx);
        Self::set(&self.form[SMTP_PORT], settings.smtp_port.to_string(), w, cx);
        self.smtp_tls = settings.smtp_tls;
        self.incoming_starttls = settings.incoming_starttls;
        // The domain says its servers take its single sign-on.
        self.setup_sso = settings.sso.is_some();
        let (issuer, scope) = settings
            .sso
            .as_ref()
            .map(|s| (s.issuer.clone(), s.scope.clone()))
            .unwrap_or_default();
        Self::set(&self.form[SSO_ISSUER], issuer, w, cx);
        self.sso_scope = scope;
        // The organization's policy names the sign-in for its domains, over
        // what the domain's configuration says.
        let email = Self::value(&self.form[EMAIL], cx);
        if let Some(sso) = crate::manage::policy::current().sso_for(&email) {
            self.setup_sso = true;
            Self::set(&self.form[SSO_ISSUER], sso.issuer.clone(), w, cx);
            Self::set(&self.form[SSO_CLIENT], sso.client_id.clone(), w, cx);
            self.sso_scope = sso.scope.clone();
        }
        // The configuration's user name, unless one was typed already.
        if let Some(username) = &settings.username
            && Self::value(&self.form[LOGIN], cx).trim().is_empty()
        {
            Self::set(&self.form[LOGIN], username.clone(), w, cx);
        }
    }
    fn discover(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.discovering {
            return;
        }
        let email = Self::value(&self.form[EMAIL], cx).trim().to_owned();
        if email.parse::<lettre::Address>().is_err() {
            self.notice(t!("ui-enter-a-valid-email-address"), true, cx);
            return;
        }
        if self
            .accounts
            .iter()
            .any(|old| old.email.eq_ignore_ascii_case(&email))
        {
            self.notice(t!("ui-this-account-is-already-added"), true, cx);
            return;
        }
        self.status.clear();
        self.discovering = true;
        self.setup_generation += 1;
        let generation = self.setup_generation;
        cx.spawn_in(w, async move |this, cx| {
            let lookup = email.clone();
            let found = cx
                .background_executor()
                .spawn(async move { discover::discover(&lookup) })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                if generation != this.setup_generation {
                    return;
                }
                this.discovering = false;
                // A known service, such as a Google Workspace domain, gets
                // that service's sign-in.
                let service = match found.as_ref() {
                    Some(f) if f.provider == Provider::Gmail => Service::Gmail,
                    Some(f) if f.provider == Provider::Outlook => Service::Outlook,
                    // Fastmail, and custom domains at Fastmail.
                    Some(f)
                        if f.provider == Provider::Jmap
                            && f.incoming_host == crate::sync::oauth::FASTMAIL_JMAP =>
                    {
                        Service::Fastmail
                    }
                    _ => Service::Other,
                };
                if service != Service::Other {
                    this.choose_service(service, w, cx);
                    return;
                }
                let settings = found.clone().unwrap_or_else(|| {
                    let domain = discover::domain(&email).unwrap_or_default();
                    discover::Settings {
                        provider: Provider::Imap,
                        incoming_host: format!("imap.{domain}"),
                        incoming_port: 993,
                        smtp_host: format!("smtp.{domain}"),
                        smtp_port: 587,
                        ..Default::default()
                    }
                });
                this.apply_settings(&settings, w, cx);
                this.manual = found.is_none();
                this.step = Step::Credentials;
                this.anim += 1;
                this.form[PASSWORD].update(cx, |s, cx| s.focus(w, cx));
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    fn set_protocol(&mut self, p: Provider, w: &mut Window, cx: &mut Context<Self>) {
        let port = |p: Provider| match p {
            Provider::Pop3 => "995",
            Provider::Jmap | Provider::Ews => "443",
            _ => "993",
        };
        // The usual port follows the protocol, unless one was typed.
        let current = Self::value(&self.form[IMAP_PORT], cx);
        if current.trim().is_empty()
            || ["993", "995", "443", "143", "110"].contains(&current.trim())
        {
            Self::set(&self.form[IMAP_PORT], port(p), w, cx);
            self.incoming_starttls = false;
        }
        self.provider = p;
        self.oauth = false;
    }
    /// How the account being added signs in: the service's own way, or a
    /// typed API token or app password where the person chose one instead
    /// of the browser.
    fn sign_in(&self) -> SignIn {
        match self.service.sign_in() {
            SignIn::Browser if self.setup_token => SignIn::Password,
            other => other,
        }
    }
    /// Switches the setup form between the browser and a typed API token
    /// or app password (`Service::token_instead`).
    fn use_token(&mut self, on: bool, w: &mut Window, cx: &mut Context<Self>) {
        if self.connecting || self.service.token_instead().is_none() {
            return;
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.backend.forget_sign_in();
        self.sign_in_retry = false;
        self.status.clear();
        self.setup_token = on;
        self.oauth = !on;
        Self::set(&self.form[PASSWORD], "", w, cx);
        let field = if Self::value(&self.form[EMAIL], cx).is_empty() {
            EMAIL
        } else {
            PASSWORD
        };
        if on {
            self.form[field].update(cx, |s, cx| s.focus(w, cx));
        }
        cx.notify();
    }
    /// The account the setup form describes. Browser and Pinal sign-in learn
    /// the address from the provider.
    fn setup_account(&self, cx: &App) -> Account {
        let value = |i: usize| Self::value(&self.form[i], cx).trim().to_owned();
        let email = value(EMAIL);
        let mut a = match self.sign_in() {
            SignIn::Pinal => Service::Pinal.account("").unwrap(),
            SignIn::Browser => {
                let mut a = self
                    .service
                    .account(&email)
                    .unwrap_or_else(|| Account::new(self.service.provider()));
                let client = if a.provider == Provider::Jmap {
                    crate::sync::oauth::jmap_client(&a)
                } else {
                    crate::sync::oauth::client(a.provider)
                };
                a.oauth = true;
                a.client_id = client.id;
                a.client_secret = client.secret;
                a.email = email.clone();
                a.api = self.setup_api && matches!(a.provider, Provider::Gmail | Provider::Outlook);
                a
            }
            SignIn::Password | SignIn::Proton | SignIn::Tuta => {
                let mut a = self
                    .service
                    .account(&email)
                    .unwrap_or_else(|| Account::new(self.provider));
                a.oauth = false;
                if self.manual || self.service == Service::Other {
                    a.provider = self.provider;
                    a.incoming_host = value(IMAP_HOST);
                    a.incoming_port = value(IMAP_PORT).parse().unwrap_or(0);
                    a.smtp_host = value(SMTP_HOST);
                    a.smtp_port = value(SMTP_PORT).parse().unwrap_or(0);
                    a.smtp_tls = self.smtp_tls;
                    a.incoming_starttls = self.incoming_starttls
                        && matches!(a.provider, Provider::Imap | Provider::Pop3);
                    a.username = value(LOGIN);
                    a.kerberos = self.setup_kerberos
                        && matches!(a.provider, Provider::Imap | Provider::Pop3 | Provider::Ews);
                    // Exchange: a whole EWS address, or a server.
                    if a.provider == Provider::Ews {
                        a.set_ews_server(&value(IMAP_HOST));
                    }
                }
                if self.service == Service::Exchange {
                    a.username = value(LOGIN);
                    a.kerberos = self.setup_kerberos;
                    let typed = value(IMAP_HOST);
                    if !typed.is_empty() {
                        a.set_ews_server(&typed);
                    }
                }
                // Exchange with hybrid modern authentication: a token from
                // the organization's Microsoft Entra, for its own server.
                if self.setup_sso && a.provider == Provider::Ews {
                    a.kerberos = false;
                    a.oauth = true;
                    a.client_id = value(SSO_CLIENT);
                    let issuer = value(SSO_ISSUER).trim_end_matches('/').to_owned();
                    let entra = url::Url::parse(&issuer)
                        .ok()
                        .and_then(|u| {
                            u.host_str()
                                .map(|h| h.eq_ignore_ascii_case("login.microsoftonline.com"))
                        })
                        .unwrap_or(false);
                    // Picacho's own registration with Microsoft, unless the
                    // administrator gave one.
                    if a.client_id.is_empty() && entra {
                        a.client_id = crate::sync::oauth::client(Provider::Outlook).id;
                    }
                    a.sso = Some(crate::manage::model::Sso {
                        issuer,
                        scope: self.sso_scope.clone(),
                    });
                }
                // The organization's single sign-on, found or chosen.
                else if self.setup_sso && matches!(a.provider, Provider::Imap | Provider::Pop3) {
                    a.provider = self.provider;
                    a.incoming_host = value(IMAP_HOST);
                    a.incoming_port = value(IMAP_PORT).parse().unwrap_or(0);
                    a.smtp_host = value(SMTP_HOST);
                    a.smtp_port = value(SMTP_PORT).parse().unwrap_or(0);
                    a.smtp_tls = self.smtp_tls;
                    a.incoming_starttls = self.incoming_starttls;
                    a.username = value(LOGIN);
                    a.kerberos = false;
                    a.oauth = true;
                    a.client_id = value(SSO_CLIENT);
                    a.sso = Some(crate::manage::model::Sso {
                        issuer: value(SSO_ISSUER).trim_end_matches('/').to_owned(),
                        scope: self.sso_scope.clone(),
                    });
                    // JMAP sends through the server it reads from.
                    if a.provider == Provider::Jmap {
                        a.smtp_host = a.incoming_host.clone();
                        a.smtp_port = a.incoming_port;
                    }
                }
                // A JMAP server's own browser sign-in, chosen in the form.
                if a.provider == Provider::Jmap && self.oauth {
                    a.oauth = true;
                    a.client_id = crate::sync::oauth::jmap_client(&a).id;
                }
                a
            }
        };
        a.service = self.service;
        a.ews_basic = self.setup_basic && a.ews() && !a.oauth && !a.kerberos && a.sso.is_none();
        a.email = if a.service == Service::Pinal {
            String::new()
        } else {
            email
        };
        a.name = a.email.clone();
        self.apply_signing_key(&mut a);
        a
    }
    fn connect(&mut self, cx: &mut Context<Self>) {
        self.connect_with(cx, false)
    }
    /// `connect`; `on_device`: signed in on another device (RFC 8628).
    fn connect_with(&mut self, cx: &mut Context<Self>, on_device: bool) {
        if self.connecting {
            return;
        }
        if self.service.sign_in().stepped() {
            return self.proton_continue(None, cx);
        }
        let a = self.setup_account(cx);
        let password = Self::value(&self.form[PASSWORD], cx);
        let password = if a.service == Service::Gmail {
            password.replace(' ', "")
        } else {
            password
        };
        if self.sign_in().typed() {
            if let Err(e) = a.validate() {
                self.notice(e.to_string(), true, cx);
                return;
            }
            if password.is_empty() && !a.oauth && !a.kerberos && a.sso.is_none() {
                self.notice(
                    t!(
                        "ui-enter-your",
                        to_lowercase = self.service.password_label().to_lowercase()
                    ),
                    true,
                    cx,
                );
                return;
            }
        }
        let taken: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        if taken
            .iter()
            .any(|e| !a.email.is_empty() && e.eq_ignore_ascii_case(&a.email))
        {
            self.notice(t!("ui-this-account-is-already-added"), true, cx);
            return;
        }
        self.sign_in_step = SignInStep::Browser;
        if on_device {
            self.start_connect(cx, move |b, cancel| b.connect_on_device(&a, &taken, cancel));
            return;
        }
        self.start_connect(cx, move |b, cancel| b.connect(&a, password, &taken, cancel));
    }
    /// Follows the backend's progress on this sign-in until it ends or is
    /// replaced, so the waiting text moves on once the browser answers.
    pub(super) fn follow_sign_in(&mut self, cx: &mut Context<Self>) {
        let cancel = self.cancel.clone();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let running = this.update(cx, |this, cx| {
                    if !this.connecting || !Arc::ptr_eq(&this.cancel, &cancel) {
                        return false;
                    }
                    let step = this.backend.sign_in_step();
                    if step != this.sign_in_step {
                        this.sign_in_step = step;
                        cx.notify();
                    }
                    let code = this.backend.sign_in_code();
                    if code != this.sign_in_code {
                        this.sign_in_code = code;
                        cx.notify();
                    }
                    let device = this.backend.sign_in_device();
                    if device != this.sign_in_device {
                        this.sign_in_device = device;
                        cx.notify();
                    }
                    if this.key_method.is_some() {
                        let prompt = this.backend.proton_prompt();
                        if prompt != this.key_prompt {
                            this.key_prompt = prompt;
                            cx.notify();
                        }
                    }
                    true
                });
                if !matches!(running, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }
    /// Runs a new-account sign-in (or its retry) and applies the result.
    fn start_connect(
        &mut self,
        cx: &mut Context<Self>,
        sign_in: impl FnOnce(&Backend, Arc<AtomicBool>) -> anyhow::Result<Account> + Send + 'static,
    ) {
        self.connecting = true;
        self.sign_in_retry = false;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let cancelled = cancel.clone();
        self.status.clear();
        self.error = false;
        self.follow_sign_in(cx);
        self.task(
            cx,
            move |b| {
                let saved = sign_in(&b, cancel)?;
                let encrypted = saved.service == Service::Pinal && b.encrypted(&saved);
                Ok((saved, encrypted))
            },
            move |this, result, cx| {
                if cancelled.load(Ordering::Relaxed) {
                    return;
                }
                this.connecting = false;
                match result {
                    Ok((saved, encrypted)) => this.connected(saved, encrypted, cx),
                    // The whole chain: a bare "Sign-in needs attention" hides
                    // whether the token step or the mail server refused.
                    Err(e) => {
                        this.sign_in_retry = this.backend.can_retry_sign_in();
                        // An Exchange server that takes only Basic: the
                        // choice to allow it is shown, for trying again.
                        if e.downcast_ref::<crate::sync::ews::BasicOnly>().is_some() {
                            this.setup_basic_offered = true;
                        }
                        this.notice(format!("{e:#}"), true, cx)
                    }
                }
            },
        );
    }
    /// Shows a newly added account and starts syncing it.
    pub(super) fn connected(&mut self, saved: Account, encrypted: bool, cx: &mut Context<Self>) {
        if encrypted {
            self.encrypted.insert(saved.id.clone());
        }
        self.accounts.push(saved.clone());
        self.sync_tree();
        self.load_avatar(saved.clone(), cx);
        self.account = Some(saved.id.clone());
        self.update_scope();
        if self.onboarding {
            self.step = Step::Done;
            self.anim += 1;
        } else {
            self.notice(t!("ui-added", email = saved.email), false, cx);
        }
        self.modal = None;
        self.folder = Folder::Inbox;
        self.messages.clear();
        self.visible.clear();
        self.selected = None;
        self.load_generation += 1;
        self.filter(cx);
        if self.onboarding {
            self.status.clear();
        }
        self.refresh(cx);
    }
    /// Repeats the step after the browser that failed, in the open setup or
    /// sign-in-again form.
    fn retry_sign_in(&mut self, cx: &mut Context<Self>) {
        if self.connecting || !self.sign_in_retry {
            return;
        }
        match self.modal.clone() {
            Some(Modal::Reconnect(id)) => self.retry_reconnect(id, cx),
            _ if self.step == Step::Credentials => {
                self.sign_in_step = SignInStep::Finishing;
                self.start_connect(cx, |b, cancel| b.retry_sign_in(cancel))
            }
            _ => {}
        }
    }
    /// Reads the open message's original source and its details once.
    fn load_details(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        if self.details.as_ref().is_some_and(|d| d.id == m.id) {
            return;
        }
        self.details = Some(MessageInfo {
            id: m.id.clone(),
            result: None,
        });
        let Some(account) = self.account_of(&m) else {
            self.details = Some(MessageInfo {
                id: m.id.clone(),
                result: Some(Err(t!("ui-this-messages-account-is-not-available").into())),
            });
            return;
        };
        let id = m.id.clone();
        self.task(
            cx,
            move |b| {
                // A message too large to keep: its headers alone, where the
                // JMAP server reads parts of blobs.
                let raw = match b.original(&account, &m) {
                    Ok(raw) => raw,
                    Err(e) => b.jmap_header_block(&account, &m).ok().flatten().ok_or(e)?,
                };
                // The sender is checked only when asked (Check sender): the
                // lookups reach the sender's DNS and can tell it when the
                // message was opened.
                let mut details = crate::sync::mime::details(&raw, b.decrypts(&account, &raw));
                if b.verdict(&m.id).is_none() && b.smime_verdict(&m.id).is_none() {
                    // Read before this launch: check it again now.
                    let _ = b.read(&account, &m);
                }
                if let Some(verdict) = b.verdict(&m.id) {
                    // With RFC 9788 §4.4.2's From warning when there is one.
                    if let Some((line, good)) = verdict.signature_line() {
                        details.signature_good = good;
                        details.signature = Some(line);
                    }
                }
                if let Some(verdict) = b.smime_verdict(&m.id) {
                    if verdict.decrypted {
                        details.security = crate::sync::mime::Security::EndToEnd;
                    }
                    // With RFC 9788 §4.4.2's From warning when there is one.
                    if let Some((line, good)) = verdict.signature_line() {
                        details.signature_good = good;
                        details.signature = Some(line);
                    }
                    details.signers = encryption::listed_signers(&verdict);
                }
                Ok(Original::new(details, &raw))
            },
            move |this, result, cx| {
                if this.details.as_ref().is_some_and(|d| d.id == id) {
                    this.details = Some(MessageInfo {
                        id,
                        result: Some(result.map(Rc::new).map_err(|e| format!("{e:#}"))),
                    });
                }
                cx.notify();
            },
        );
    }
    /// Checks the open message's sender, once, when asked.
    fn check_sender(&mut self, cx: &mut Context<Self>) {
        let Some(original) = self.original_source() else {
            return;
        };
        let Some(id) = self.selected.clone() else {
            return;
        };
        if original.details.checked || self.sender_checking.as_ref() == Some(&id) {
            return;
        }
        self.sender_checking = Some(id.clone());
        let (raw, mut details) = (original.raw.clone(), original.details.clone());
        let message = id.clone();
        // Message ids begin with their account's: its checks go its way
        // (Settings → Network), and with Tor not at all.
        let account = id.split(':').next().unwrap_or_default().to_owned();
        self.task(
            cx,
            move |b| {
                let _route = crate::sync::proxy::scope(&account);
                crate::sync::auth::check(&raw, &mut details);
                // RFC 5280 §6.3, RFC 6960: an S/MIME signer's revocation is
                // asked here, with the sender's other checks, not on reading:
                // asking tells a third party the message was opened. Tests
                // stay off the network.
                if !cfg!(test)
                    && let Ok(fetcher) = crate::manage::smime::revocation::HttpFetcher::new()
                {
                    details.revocation = b.check_revocation(&message, &fetcher);
                }
                // BIMI: the sender's brand logo, now that DMARC is known.
                let brand = if cfg!(test) {
                    None
                } else {
                    b.check_brand(&message, &details)
                };
                details.brand = brand.as_ref().map(|v| v.line());
                let logo = match brand {
                    Some(crate::manage::bimi::Verdict::Shown { path, .. }) => Some(path),
                    _ => None,
                };
                Ok((Original::new(details, &raw), logo))
            },
            move |this, result: anyhow::Result<(Original, Option<std::path::PathBuf>)>, cx| {
                if this.sender_checking.as_ref() == Some(&id) {
                    this.sender_checking = None;
                }
                let result = result.map(|(original, logo)| {
                    this.set_brand(&id, logo);
                    original
                });
                if let (Ok(original), Some(info)) = (result, this.details.as_mut())
                    && info.id == id
                {
                    info.result = Some(Ok(Rc::new(original)));
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// Shows (or stops showing) a message's verified brand logo.
    fn set_brand(&mut self, id: &str, logo: Option<std::path::PathBuf>) {
        match logo {
            Some(path) => self.brand_marks.insert(id.to_owned(), path),
            None => self.brand_marks.remove(id),
        };
    }
    /// With Settings → Privacy's "Check senders when opening messages",
    /// checks the opened message's sender (and its brand logo), once.
    fn check_brand_on_open(&mut self, a: Account, m: Mail, cx: &mut Context<Self>) {
        // Bounded over a long session: past it, a message opened again
        // is checked again.
        if self.brand_checked.len() >= 20_000 {
            // A new set, not `clear`: that keeps the full one's buckets.
            self.brand_checked = HashSet::new();
        }
        if cfg!(test) || !self.brand_auto || !self.brand_checked.insert(m.id.clone()) {
            return;
        }
        let id = m.id.clone();
        self.task(
            cx,
            move |b| {
                let _route = crate::sync::proxy::scope(&a.id);
                let raw = b.original(&a, &m)?;
                let mut details = crate::sync::mime::details(&raw, b.decrypts(&a, &raw));
                crate::sync::auth::check(&raw, &mut details);
                Ok(match b.check_brand(&m.id, &details) {
                    Some(crate::manage::bimi::Verdict::Shown { path, .. }) => Some(path),
                    _ => None,
                })
            },
            move |this, result, cx| {
                if let Ok(logo) = result {
                    this.set_brand(&id, logo);
                    cx.notify();
                }
            },
        );
    }
    fn original_source(&self) -> Option<Rc<Original>> {
        let info = self.details.as_ref()?;
        if Some(&info.id) != self.selected.as_ref() {
            return None;
        }
        info.result.as_ref()?.as_ref().ok().cloned()
    }
    fn save_original(&mut self, cx: &mut Context<Self>) {
        let (Some(original), Some(m)) = (self.original_source(), self.selected_mail()) else {
            return;
        };
        let stem: String = m
            .subject
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == ' ' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect();
        let name = format!("{}.eml", stem.trim().trim_matches('_').if_empty("message"));
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            let raw = original.raw.clone();
            this.task(
                cx,
                move |_| {
                    std::fs::write(target.path(), &raw)?;
                    target.commit()
                },
                |this, result, cx| match result {
                    Ok(()) => this.notice(t!("ui-raw-message-saved"), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }
    /// The email's own context menu: copy, links and images, and the source.
    fn html_menu(&mut self, menu: &HtmlContextMenu, cx: &mut Context<Self>) {
        let mut entries = Vec::new();
        if let Some(text) = &menu.selection {
            entries.push(entry(t!("ui-copy"), "copy", Action::CopyText(text.clone())));
            if let Some(id) = self.selected.clone() {
                entries.push(entry(
                    t!("tasks-add-selection-to-tasks"),
                    "tasks",
                    Action::Tasks(tasks::TaskAction::FromMail(id.clone(), Some(text.clone()))),
                ));
                entries.push(entry(
                    t!("notes-add-selection-to-notes"),
                    "sticky-note",
                    Action::Notes(notes::NoteAction::FromMail(id, Some(text.clone()))),
                ));
            }
        }
        if let Some(link) = &menu.link {
            if !entries.is_empty() {
                entries.push(Entry::Separator);
            }
            let mailto = link.starts_with("mailto:");
            entries.push(entry(
                if mailto {
                    t!("ui-open-email-link")
                } else {
                    t!("ui-open-link-in-browser")
                },
                "external-link",
                Action::OpenEmailLink(link.clone()),
            ));
            entries.push(entry(
                if mailto {
                    t!("ui-copy-email-address")
                } else {
                    t!("ui-copy-link-address")
                },
                "copy",
                Action::CopyText(
                    link.strip_prefix("mailto:")
                        .map(|a| a.split('?').next().unwrap_or(a).to_string())
                        .unwrap_or_else(|| link.clone()),
                ),
            ));
        }
        if let Some(image) = &menu.image {
            if !entries.is_empty() {
                entries.push(Entry::Separator);
            }
            entries.push(entry(
                t!("ui-open-image-in-browser"),
                "external-link",
                Action::OpenEmailLink(image.clone()),
            ));
            entries.push(entry(
                t!("ui-copy-image-address"),
                "copy",
                Action::CopyText(image.clone()),
            ));
            // Never load anything from where it comes from, as a tracker.
            if let Some(site) = crate::manage::spy_pixels::entry_for(image)
                .filter(|site| !self.tracker_list.contains(site))
            {
                entries.push(entry(
                    t!("reading-choices-block-content-from", site = site.clone()),
                    "shield",
                    Action::BlockTrackers(site),
                ));
            }
        }
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        if let Some(body) = self.selected_mail().and_then(|m| m.body.into_option()) {
            entries.push(entry(
                t!("ui-copy-message-text"),
                "copy",
                Action::CopyText(body),
            ));
        }
        entries.push(entry(t!("ui-show-raw"), "code", Action::ShowOriginal));
        entries.push(entry(
            t!("ui-text-encoding"),
            "languages",
            Action::CharsetMenu,
        ));
        entries.push(entry(
            t!("ui-find-in-message"),
            "search",
            Action::Tools(tools::ToolAction::FindOpen),
        ));
        if let Some(id) = self.selected.clone() {
            // The whole conversation, as one document, where there is one.
            let conversation = self
                .selected_mail()
                .is_some_and(|m| self.has_conversation(&m));
            // A phone or tablet without the system's printing offers none.
            if crate::display::html::print::printing_available() {
                entries.push(entry(
                    t!("ui-print"),
                    "print",
                    Action::Tools(tools::ToolAction::Print(id.clone())),
                ));
                if conversation {
                    entries.push(entry(
                        t!("print-print-conversation"),
                        "print",
                        Action::Tools(tools::ToolAction::PrintConversation(id.clone())),
                    ));
                }
            }
            entries.push(entry(
                t!("ui-save-as-pdf"),
                "download",
                Action::Tools(tools::ToolAction::SavePdf(vec![id.clone()])),
            ));
            if conversation {
                entries.push(entry(
                    t!("print-save-conversation-as-pdf"),
                    "download",
                    Action::Tools(tools::ToolAction::SaveConversationPdf(id.clone())),
                ));
            }
            entries.push(entry(
                t!("print-save-as-html"),
                "code",
                Action::Tools(tools::ToolAction::SaveHtml(vec![id.clone()])),
            ));
            entries.push(entry(
                t!("print-save-as-text"),
                "text",
                Action::Tools(tools::ToolAction::SaveText(vec![id])),
            ));
        }
        // The text zoom, for touch screens that have no ⌘+ and ⌘−.
        entries.push(Entry::Separator);
        let zoom = self.text_zoom();
        if zoom < ZOOM_STEPS[ZOOM_STEPS.len() - 1] {
            entries.push(entry(t!("ui-larger-text"), "zoom-in", Action::TextZoom(1)));
        }
        if zoom > ZOOM_STEPS[0] {
            entries.push(entry(
                t!("ui-smaller-text"),
                "zoom-out",
                Action::TextZoom(-1),
            ));
        }
        if (zoom - 1.).abs() > 0.01 {
            entries.push(entry(
                t!("ui-actual-size"),
                "a-large-small",
                Action::TextZoom(0),
            ));
        }
        // Accounts shared through the same JMAP sign-in copy on the server.
        for (id, label) in self.jmap_copy_targets() {
            entries.push(entry(
                t!("ui-copy-to", label = label),
                "copy",
                Action::CopyToJmapAccount(id),
            ));
        }
        self.open_menu(menu.position, entries, cx);
    }
    /// Where a save dialog starts: Downloads, else home, else the data
    /// directory. Not the data directory first, where the cache (and the
    /// instance's socket) live: a file saved there sat among them.
    pub(super) fn save_start(&self) -> std::path::PathBuf {
        directories::UserDirs::new()
            .and_then(|d| {
                d.download_dir()
                    .map(std::path::Path::to_path_buf)
                    .or_else(|| Some(d.home_dir().to_path_buf()))
            })
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| self.backend.store.path.clone())
    }
    fn save_attachment(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(a) = m.attachments().get(index).cloned() else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        let name = safe_file_name(&a.name);
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.task(
                cx,
                move |b| {
                    let written = b.attachment_to(&account, &m, a.part, target.path())?;
                    crate::manage::backend::opened::mark_from_internet(target.path());
                    target.commit()?;
                    // Remembered only where the file stays.
                    if let Some(path) = target.lasting() {
                        b.note_saved_attachment(&m, a.part, path, &written);
                    }
                    Ok(())
                },
                |this, result, cx| match result {
                    Ok(()) => this.notice(t!("ui-attachment-saved"), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            )
        });
    }
    /// A message as removing its attachments needs it: the listed one,
    /// else its row (a list row may not hold its attachments).
    fn mail_for_attachments(&self, id: &str) -> Option<Mail> {
        let listed = self.messages.find(id);
        match listed {
            Some(m) if !m.attachments().is_empty() => Some(m.to_mail()),
            _ => self
                .backend
                .store
                .message(id)
                .ok()
                .flatten()
                .or_else(|| listed.map(|m| m.to_mail())),
        }
    }
    /// Asks before deleting (or detaching, saving each first) attachments
    /// of message `id`: the one at `index`, or all of them.
    fn ask_remove_attachments(
        &mut self,
        id: String,
        index: Option<usize>,
        detach: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(m) = self.mail_for_attachments(&id) else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        if let Some(why) = self.backend.attachments_removable(&account, &m) {
            self.notice(why, true, cx);
            return;
        }
        // One attachment, or all of them (none listed: all, once read).
        let chosen: Vec<Attachment> = match index {
            Some(i) => match m.attachments().get(i) {
                Some(a) => vec![a.clone()],
                None => return,
            },
            None => m.attachments().to_vec(),
        };
        let count = chosen.len();
        let names = attachment_names(&chosen);
        let freed: u64 = chosen.iter().map(|a| a.size as u64).sum();
        let size = human_size(freed);
        let action = Action::RemoveAttachments(m.id.clone(), chosen, detach);
        let ask = if detach {
            Self::ask(
                &t!(
                    "ui-detach-attachments-title",
                    count = count,
                    shown = fmt_count(count)
                ),
                t!("ui-detach-attachments-body", names = names),
                t!("ui-detach-attachments-button"),
                action,
            )
        } else {
            Self::ask(
                &t!(
                    "ui-delete-attachments-title",
                    count = count,
                    shown = fmt_count(count)
                ),
                if freed > 0 {
                    t!(
                        "ui-delete-attachments-body-sized",
                        names = names,
                        size = size
                    )
                } else {
                    t!("ui-delete-attachments-body", names = names)
                },
                t!("ui-delete-attachments-button"),
                action,
            )
        };
        self.handle(ask, w, cx);
    }
    /// Removes `attachments` (none: all) from message `id`, once asked;
    /// detaching asks where they are saved first, a file for one, a folder
    /// for several. The message is shown again as it is now.
    fn remove_attachments(
        &mut self,
        id: String,
        attachments: Vec<Attachment>,
        detach: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(m) = self.mail_for_attachments(&id) else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        if !detach {
            self.run_remove_attachments(account, m, attachments, None, cx);
            return;
        }
        // One attachment known: saved as a file named for it. Several (or
        // not yet known): into a folder, each under its own name.
        let single = (attachments.len() == 1)
            .then(|| attachments[0].clone())
            .or_else(|| match m.attachments() {
                [only] if attachments.is_empty() => Some(only.clone()),
                _ => None,
            });
        match single {
            Some(a) => {
                let name = safe_file_name(&a.name);
                let start = self.save_start();
                self.ask_save_file(start, &name, cx, move |this, target, cx| {
                    let to = DetachDest::File(target);
                    this.run_remove_attachments(account, m, vec![a], Some(to), cx);
                });
            }
            None => {
                self.ask_save_folder(t!("ui-detach-here").into(), cx, move |this, folder, cx| {
                    let to = DetachDest::Folder(folder);
                    this.run_remove_attachments(account, m, attachments, Some(to), cx);
                });
            }
        }
    }
    /// `remove_attachments`' work, off the window's thread.
    fn run_remove_attachments(
        &mut self,
        account: Account,
        m: Mail,
        attachments: Vec<Attachment>,
        to: Option<DetachDest>,
        cx: &mut Context<Self>,
    ) {
        let old = m.id.clone();
        let account_id = account.id.clone();
        self.notice(t!("ui-removing-attachments"), false, cx);
        self.task(
            cx,
            move |b| {
                let (done, place) = match to {
                    Some(mut dest) => {
                        let to = dest.to();
                        let done = b.detach_attachments_then(
                            &account,
                            &m,
                            &attachments,
                            &to,
                            &mut |saved| dest.publish(saved),
                        )?;
                        (done, dest.place())
                    }
                    None => (
                        b.delete_attachments(&account, &m, &attachments)?,
                        String::new(),
                    ),
                };
                // The copy's row read here, not on the window's thread.
                let row = done
                    .id
                    .as_deref()
                    .and_then(|id| b.store.message(id).ok().flatten());
                Ok((done, row, place))
            },
            move |this, result, cx| {
                this.account_result(&account_id, IssueSource::Change, &result, cx);
                match result {
                    Ok((done, row, place)) => {
                        this.after_removing_attachments(&old, done.id.clone(), row, cx);
                        let count = done.names.len();
                        let text = if done.saved.is_empty() {
                            deleted_text(count, done.freed)
                        } else {
                            t!(
                                "ui-attachments-detached",
                                count = count,
                                shown = fmt_count(count),
                                place = place
                            )
                        };
                        let text = if done.unsigned {
                            format!("{text} {}", t!("ui-attachments-signature-removed"))
                        } else {
                            text
                        };
                        this.notice(text, false, cx);
                    }
                    Err(e) => {
                        this.notice(
                            t!("ui-couldnt-remove-attachments", e = format!("{e:#}")),
                            true,
                            cx,
                        );
                        this.reload_cached(cx);
                    }
                }
                this.refresh_counts(cx);
                // Settings → Storage, where it's shown, measured again.
                this.storage_changed(cx);
            },
        );
    }
    /// The list and reader once message `old` was rewritten as `new`
    /// (`None`: listed with the mailbox's next check) whose row is `row`:
    /// the list read again, and the message shown as it is now where it
    /// was open.
    pub(super) fn after_removing_attachments(
        &mut self,
        old: &str,
        new: Option<String>,
        row: Option<Mail>,
        cx: &mut Context<Self>,
    ) {
        let was_open = self.selected.as_deref() == Some(old);
        // Its attachments' previews were of the old copy.
        let stale: Vec<(String, usize)> = self
            .image_previews
            .keys()
            .filter(|(m, _)| m == old)
            .cloned()
            .collect();
        for key in stale {
            if let Some(image) = self.image_previews.remove(&key) {
                crate::display::textures::retire_image(image);
            }
        }
        if self.attached_previews.keys().any(|(m, _)| m == old) {
            Rc::make_mut(&mut self.attached_previews).retain(|(m, _), _| m != old);
        }
        // The rewritten copy's row in the old one's place, until the list
        // is read again; gone where it isn't listed here yet.
        match (self.messages.position(old), row) {
            (Some(at), Some(row)) => self.messages.set(at, row.into()),
            (Some(at), None) => {
                self.messages.remove(at);
            }
            _ => {}
        }
        if new.as_deref() != Some(old) {
            self.selection.retain(|id| id != old);
        }
        if was_open {
            self.selected = None;
        }
        self.filter(cx);
        self.reload_cached(cx);
        if was_open && let Some(new) = new {
            self.select(new, cx);
        }
        cx.notify();
    }
    fn next(&mut self, offset: isize, cx: &mut Context<Self>) {
        let pos = self
            .visible
            .iter()
            .position(|&i| Some(self.messages.id(i)) == self.selected.as_deref())
            .map(|i| i as isize)
            .unwrap_or(-1);
        let next = (pos + offset).max(0) as usize;
        if let Some(index) = self.visible.get(next) {
            self.list_scroll
                .scroll_to_item(next, ScrollStrategy::Center);
            self.select(self.messages.id(*index).to_owned(), cx);
        }
    }
    fn handle(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        if self.onboarding
            && matches!(
                action,
                Action::Compose
                    | Action::ComposeTo(_)
                    | Action::Reply(_)
                    | Action::SmartReply(_)
                    | Action::Forward
                    | Action::Settings
            )
        {
            return;
        }
        match action {
            Action::Compose => self.new_compose(0, w, cx),
            Action::ComposeTo(to) => self.compose_to(to, w, cx),
            Action::Reply(all) => {
                let all = all || self.compose_options.default_reply_all;
                self.new_compose(if all { 2 } else { 1 }, w, cx)
            }
            Action::Forward => self.new_compose(3, w, cx),
            Action::Redirect(id) => self.open_redirect(id, w, cx),
            Action::SendRedirect => self.send_redirect(w, cx),
            Action::RedirectSuggestion(i) => self.accept_redirect_suggestion(i, w, cx),
            Action::Refresh => self.refresh_now(cx),
            Action::Select(id) => {
                if self.folder == Folder::Drafts {
                    self.handle(Action::OpenDraft(id), w, cx);
                } else {
                    self.select(id, cx);
                }
            }
            Action::OpenWindow(id) => self.open_message_window(id, w, cx),
            Action::Star(id) => {
                if let Some(m) = self.messages.find(&id) {
                    let star = !m.starred;
                    self.apply(vec![id], Change::Star(star), cx);
                }
            }
            Action::Read(id) => {
                if let Some(m) = self.messages.find(&id) {
                    let read = m.unread;
                    self.apply(vec![id], Change::Read(read), cx);
                }
            }
            Action::Move(f) => {
                if self.selecting && !self.selection.is_empty() {
                    self.handle(Action::ApplySelection(Change::Move(f)), w, cx);
                } else if let Some(id) = self.selected.clone() {
                    self.apply(vec![id], Change::Move(f), cx);
                }
            }
            Action::Apply(ids, change) => self.apply(ids, change, cx),
            Action::ApplySelection(change) => {
                let ids: Vec<String> = self.selection.iter().cloned().collect();
                if change.moves() {
                    self.selection.clear();
                }
                self.apply(ids, change, cx);
            }
            Action::OpenMailbox(id, mailbox) => {
                let account = (!id.is_empty()).then_some(id);
                // Shown already, it is checked again; under the Summary or
                // Subscriptions, which open over the Inbox, it is shown.
                if self.account == account && self.mailbox() == mailbox && self.showing_list() {
                    self.refresh(cx);
                } else {
                    self.open_mailbox(account, mailbox, w, cx);
                }
            }
            Action::ReplyTo(id, mode) => {
                if self.selected.as_ref() != Some(&id) {
                    self.select(id, cx);
                }
                self.new_compose(mode, w, cx);
            }
            Action::DeleteDraft(id) => {
                // Gone from the list at once, with Undo; discarded once
                // Undo is no longer offered (a swipe in Drafts deleted it
                // for good at once).
                self.drop_composer_for_draft(&id, cx);
                self.discarding.insert(id.clone());
                self.drafts.retain(|d| d.id != id);
                if self.folder == Folder::Drafts {
                    self.messages.retain(|m| *m.id != *id);
                    if self.selected.as_ref() == Some(&id) {
                        self.selected = None;
                    }
                    self.filter(cx);
                }
                self.notice_undo(t!("ui-draft-deleted"), Undo::Draft(id.clone()), cx);
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(UNDO_SHOWN + Duration::from_millis(500))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if this.discarding.remove(&id) {
                            this.discard_draft_now(&id, cx);
                        }
                    });
                })
                .detach();
            }
            Action::MarkAllRead(id, mailbox) => self.mark_all_read(id, mailbox, cx),
            Action::ExportMailbox(id, mailbox) => self.export_mailbox(id, mailbox, cx),
            Action::ImportMail(id, mailbox) => self.import_mail(id, mailbox, cx),
            action @ (Action::ConnectContacts
            | Action::ConnectContactsInBrowser
            | Action::SyncContacts
            | Action::DisconnectContacts
            | Action::ImportContacts
            | Action::ExportContacts
            | Action::ExportContactsCsv
            | Action::ExportContactsLdif
            | Action::ExportContactsVcard21
            | Action::FindDuplicateContacts
            | Action::MergeContacts(_)
            | Action::MergeAllDuplicates
            | Action::CloseDuplicates
            | Action::ClearImportedContacts
            | Action::NewContact
            | Action::EditContact(_)
            | Action::SaveContact
            | Action::CancelContactEdit
            | Action::RemoveContact(_)
            | Action::ConnectJmapContacts(_)
            | Action::SyncContactsSource(_)
            | Action::RemoveContactsSource(_)
            | Action::LdapOffline(..)
            | Action::LdapLive(..)
            | Action::ToggleContactsKerberos
            | Action::CreateAddressBook
            | Action::ListAddressBooks
            | Action::TutaListInvitation(..)
            | Action::SearchServerContacts
            | Action::RenameAddressBook(_)
            | Action::DeleteAddressBook(_)) => self.contacts_action(action, w, cx),
            Action::ServerExtras(action) => self.server_extra_action(action, w, cx),
            Action::Proton(action) => self.proton_action(action, w, cx),
            Action::ProtonSecurity(action) => self.security_action(action, w, cx),
            Action::ProtonDrive(action) => self.drive_action(action, w, cx),
            Action::ProtonPass(action) => self.pass_action(action, w, cx),
            Action::TutaCalendar(action) => self.tuta_calendar_action(action, w, cx),
            Action::DavCalendar(action) => self.dav_calendar_action(action, w, cx),
            Action::Tuta(action) => self.tuta_action(action, w, cx),
            Action::TutaSecurity(action) => self.tuta_security_action(action, w, cx),
            Action::TutaTemplates(action) => self.tuta_templates_action(action, w, cx),
            Action::Team(action) => self.team_action(action, w, cx),
            action @ (Action::OpenSharing(..)
            | Action::CloseSharing
            | Action::FindSharePeople
            | Action::ShareAccess(_)
            | Action::ShareWith(..)
            | Action::WorkingDay(_)
            | Action::SaveWorkingHours
            | Action::ClearWorkingHours
            | Action::RefreshWorkingHours) => self.sharing_action(action, w, cx),
            action @ (Action::LoadServerIdentities(_)
            | Action::RenameServerIdentity(..)
            | Action::RemoveServerIdentity(..)
            | Action::AddServerIdentity(_)
            | Action::EditServerIdentity(..)
            | Action::SaveServerIdentity
            | Action::CloseServerIdentity
            | Action::AddParticipantIdentity(_)
            | Action::RenameParticipantIdentity(..)
            | Action::RemoveParticipantIdentity(..)
            | Action::DefaultParticipantIdentity(..)) => self.server_identity_action(action, w, cx),
            action @ (Action::ImportKeys
            | Action::CreateKey
            | Action::SetKeyExpiry(_)
            | Action::SetKeyVersion(_)
            | Action::RenewKey(_)
            | Action::ImportSetupMessage(_)
            | Action::RemoveKey(_)
            | Action::VerifyKey(_)
            | Action::ToggleAutocryptMutual(_)
            | Action::ResetAutocrypt(_)
            | Action::CheckKey(_)
            | Action::MatchFingerprint(_)
            | Action::ExportPublicKeys
            | Action::SaveRevocationCertificate(_)
            | Action::FindKey
            | Action::ImportCertificates
            | Action::ImportCarriedCertificates(_)
            | Action::AddCrls
            | Action::RemoveCrl(_)
            | Action::RemoveCertificate(_)) => self.encryption_action(action, w, cx),
            action @ (Action::AnswerTask(..)
            | Action::AddTaskFromMail(_)
            | Action::RemoveCancelledTask(_)
            | Action::AddNoteFromMail(_)
            | Action::RemoveCancelledNote(_)
            | Action::SendFreeBusy(_)) => self.imip_action(action, cx),
            action @ (Action::AnswerInvitation(..)
            | Action::PollChoice(..)
            | Action::SendPollVotes(_)
            | Action::PollShareBusy(..)
            | Action::RemoveCancelled(_)
            | Action::AddEventFromMail(_)
            | Action::ProposeTime(_)
            | Action::CancelProposal
            | Action::SendProposal(_)
            | Action::ApplyReply(_)
            | Action::AcceptCounter(_)
            | Action::DeclineCounter(_)
            | Action::TakeInvitationUpdate(_)
            | Action::AnswerRefresh(_)
            | Action::TakeAddedOccurrences(_)
            | Action::ConnectCalendar
            | Action::ConnectCalendarInBrowser
            | Action::SyncCalendar
            | Action::DismissCalendarNotices
            | Action::DisconnectCalendar
            | Action::DefaultCalendar(_)
            | Action::NewEvent
            | Action::EditEvent(..)
            | Action::EventScope(_)
            | Action::EventRepeat(_)
            | Action::SaveEvent
            | Action::CancelEventEdit
            | Action::DeleteEvent(_)
            | Action::EventAlarm(_)
            | Action::EventBusy(_)
            | Action::EventProtonMeet(_)
            | Action::EventTravel(_)
            | Action::EventMore
            | Action::LoadFormattedNotes
            | Action::ConnectJmapCalendar(_)
            | Action::SubscribeCalendarFeed
            | Action::NewFeedInterval(_)
            | Action::FeedInterval(..)
            | Action::AccountNotes(..)
            | Action::ProtonTasks(..)
            | Action::SyncCalendarSource(_)
            | Action::RemoveCalendarSource(_)
            | Action::CreateCalendar
            | Action::RenameCalendar(_)
            | Action::MoveCalendar(..)
            | Action::DeleteCalendar(_)
            | Action::ImportCalendarFile(_)
            | Action::ExportCalendarFile(_)
            | Action::AttachToEvent(_)
            | Action::RemoveEventAttachment(..)
            | Action::ReplaceEventAttachment(..)
            | Action::AddTask
            | Action::CompleteTask(_)
            | Action::EditTask(_)
            | Action::SaveTask
            | Action::CancelTaskEdit
            | Action::DeleteTask(_)
            | Action::ServerScheduling(_)
            | Action::CheckFreeBusy
            | Action::ResendInvitations(_)
            | Action::ListHeld(_)
            | Action::CancelHeld(..)) => self.calendar_action(action, w, cx),
            Action::RefreshAccount(id) if fwd::is_view(&id) => {
                if self.account.as_ref() == Some(&id) && self.showing_list() {
                    self.refresh(cx);
                } else {
                    self.open_mailbox(Some(id), Folder::Inbox.into(), w, cx);
                }
            }
            Action::RefreshAccount(id) => {
                if self.account.as_ref() == Some(&id) && self.showing_list() {
                    self.retry_account(id, cx);
                } else {
                    self.open_mailbox(Some(id.clone()), Folder::Inbox.into(), w, cx);
                    if self.account_blocked(&id) {
                        self.retry_account(id, cx);
                    }
                }
            }
            Action::ToggleAccount(id) | Action::ToggleGroup(id) => self.toggle_node(id),
            Action::AddMenu => {
                let entries = self.create_entries(None);
                self.open_menu(w.mouse_position(), entries, cx);
            }
            Action::NewFolder(parent) => self.new_folder(parent, w, cx),
            Action::NewSeparator(parent) => self.new_separator(parent, w, cx),
            Action::RenameFolder(id) => self.start_rename(id, w, cx),
            Action::DeleteFolder(id) => self.delete_folder(&id),
            Action::DeleteRemoteFolder(id, name) => {
                if self.folder_deletable(&id, &name) {
                    self.modal = Some(Modal::DeleteFolder(id, name));
                    self.anim += 1;
                }
            }
            Action::ConfirmDeleteFolder(id, name) => self.delete_remote_folder(id, name, cx),
            Action::NewRemoteFolder(id, parent) => {
                self.edit_remote_folder(id, FolderEdit::New(parent), w, cx)
            }
            Action::RenameRemoteFolder(id, name) => {
                self.edit_remote_folder(id, FolderEdit::Rename(name), w, cx)
            }
            Action::RemoveSeparator(id) => self.remove_separator(&id),
            Action::ToggleSubfolders(id) => {
                let key = format!("folders:{id}");
                if !self.collapsed.remove(&key) {
                    self.collapsed.insert(key);
                }
                self.save_collapsed();
            }
            Action::ConfirmRemove(id) => {
                self.modal = Some(Modal::RemoveAccount(id));
                self.anim += 1;
            }
            Action::ToggleSidebar => self.set_sidebar_collapsed(!self.sidebar_collapsed, cx),
            Action::ToggleReader => self.set_reader_collapsed(!self.reader_collapsed, cx),
            Action::ChooseAvatar(id) => self.choose_avatar(id, cx),
            Action::AvatarMenu(id) => {
                let entries = self.avatar_entries(&id);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::ProviderAvatar(id) => self.provider_avatar(id, cx),
            Action::AvatarPresets(id) => {
                if self.modal == Some(Modal::Settings) || self.settings_window.is_some() {
                    // Over Settings, which stays open where it was.
                    self.menu_anim += 1;
                    self.presets_for = Some(id);
                } else {
                    self.modal = Some(Modal::AvatarPresets(id));
                    self.anim += 1;
                }
            }
            Action::SetPresetAvatar(id, name) => self.preset_avatar(id, name, cx),
            Action::RemoveAvatar(id) => match self.backend.remove_avatar(&id) {
                Ok(()) => {
                    self.avatars.remove(&id);
                }
                Err(e) => self.notice(format!("{e:#}"), true, cx),
            },
            Action::StartSelecting(id) => {
                // A phone picks messages in the list: from a message open
                // over it, go back to the list to show what is picked.
                if self.mobile.on && self.selected.is_some() && !self.mobile.split {
                    self.handle(Action::BackToList, w, cx);
                }
                self.selection.insert(id.clone());
                self.select_anchor = Some(id);
            }
            Action::ToggleSelected(id) => {
                if !self.selection.remove(&id) {
                    self.selection.insert(id.clone());
                }
                self.select_anchor = Some(id);
            }
            Action::SelectAll => {
                if self.folder != Folder::Drafts {
                    let all: HashSet<String> = self
                        .visible
                        .iter()
                        .filter(|&&i| !self.messages.entries()[i].pending())
                        .map(|&i| self.messages.id(i).to_owned())
                        .collect();
                    self.selection = if self.selection == all {
                        HashSet::new()
                    } else {
                        all
                    };
                }
            }
            Action::StopSelecting => {
                self.selection.clear();
                self.select_mode = false;
            }
            Action::ToggleSelectMode => {
                if self.selecting {
                    self.selection.clear();
                    self.select_mode = false;
                } else if self.folder != Folder::Drafts {
                    // Nothing is picked until a message is clicked; the open
                    // one isn't taken for a pick.
                    self.select_mode = true;
                }
            }
            Action::SelectFromSender(id) => {
                if let Some(from) = self
                    .messages
                    .entry_of(&id)
                    .map(|m| m.from.to_lowercase())
                    .filter(|f| !f.is_empty())
                {
                    let entries = self.messages.entries();
                    let ids: Vec<String> = self
                        .visible
                        .iter()
                        .map(|&i| &entries[i])
                        .filter(|m| !m.pending() && m.from.to_lowercase() == from)
                        .map(|m| m.id.to_string())
                        .collect();
                    self.selection.extend(ids);
                    self.select_anchor = Some(id);
                }
            }
            Action::SearchFor(query) => {
                if !self.search_open {
                    self.search_open = true;
                    self.search_anim += 1;
                }
                Self::set(&self.search, &query, w, cx);
                self.search.update(cx, |s, cx| s.focus(w, cx));
                self.apply_filter(cx);
                self.scroll_list_to_top();
            }
            Action::SearchConversation(id) => self.search_conversation(&id, w, cx),
            Action::OpenSearch => {
                if !self.search_open {
                    self.search_open = true;
                    self.search_anim += 1;
                }
                self.search.update(cx, |s, cx| s.focus(w, cx));
            }
            Action::CloseSearch => self.close_search(w, cx),
            Action::SetFilter(f) => self.set_quick_only(f, w, cx),
            Action::QuickFilter(action) => self.quick_filter_action(action, w, cx),
            Action::SortList(sort) => {
                let changed = self.list_sort != sort;
                self.list_sort = sort;
                if changed {
                    self.backend
                        .store
                        .set_preference_soon("sort", &sort.preference());
                }
                self.filter(cx);
                self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            Action::SortMenu => {
                let b = self.filter_anchor.get();
                let entries = self.sort_entries();
                self.open_menu(point(b.left(), b.bottom() + px(4.)), entries, cx);
                return;
            }
            Action::FilterMenu => {
                // The searches kept on the open account's server, read the
                // first time: offered here from then on.
                if let Some(a) = self.server_searchable() {
                    self.load_kept_searches(&a.id, false, cx);
                }
                let b = self.filter_anchor.get();
                let entries = self.filter_entries();
                self.open_menu(point(b.left(), b.bottom() + px(4.)), entries, cx);
                return;
            }
            Action::Download => {
                self.download.paused = false;
                self.download(cx);
            }
            Action::Connect => {
                // Adding an account happens in the main window, also when
                // asked from popped-out Settings.
                if let Some(main) = self.main_window
                    && main.window_id() != w.window_handle().window_id()
                {
                    let _ = main.update(cx, |_, w, _| w.activate_window());
                }
                if self.onboarding {
                    self.begin_setup(Step::Provider, w, cx);
                } else {
                    self.modal = Some(Modal::Connect);
                    self.begin_setup(Step::Provider, w, cx);
                }
            }
            Action::Start => self.begin_setup(Step::Provider, w, cx),
            Action::ChooseService(service) => self.choose_service(service, w, cx),
            Action::OpenLink(url) => self.open_external(url, cx),
            Action::JoinMeeting(url) => self.join_meeting(&url, cx),
            Action::Discover => {
                if self.step == Step::Email
                    && (self.onboarding || self.modal == Some(Modal::Connect))
                {
                    self.discover(w, cx);
                }
            }
            Action::RetrySignIn => self.retry_sign_in(cx),
            Action::OpenSubscription(sub) => self.open_subscription(sub, cx),
            Action::CloseSubscription => self.close_subscription(w, cx),
            Action::OpenReadingStream => self.open_reading_stream(cx),
            Action::ToggleReadingHidesInbox => self.toggle_reading_hides_inbox(cx),
            Action::SubscriptionsTab(unsubscribed) => {
                self.subs_tab = if unsubscribed {
                    subscriptions::SubsTab::Unsubscribed
                } else {
                    subscriptions::SubsTab::Subscribed
                };
                self.subs_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            Action::ChangeSubscription(sub, change) => self.change_subscription(*sub, change, cx),
            Action::ToggleReadReceipts(id) => {
                self.edit_account(&id, |a| a.read_receipts = !a.read_receipts, cx)
            }
            Action::ToggleDeliveryReceipts(id) => {
                self.edit_account(&id, |a| a.delivery_receipts = !a.delivery_receipts, cx)
            }
            Action::ToggleServerSendLater(id) => {
                self.edit_account(&id, |a| a.server_send_later = !a.server_send_later, cx)
            }
            Action::ToggleTutaContactPasswords(id) => self.edit_account(
                &id,
                |a| a.tuta_contact_passwords = !a.tuta_contact_passwords,
                cx,
            ),
            Action::ToggleRequireTls(id) => {
                self.edit_account(&id, |a| a.require_tls = !a.require_tls, cx)
            }
            Action::SetDeliverWithin(id, hours) => {
                self.edit_account(&id, |a| a.deliver_within_hours = hours, cx)
            }
            Action::SetDeliverLateNotify(id, on) => {
                self.edit_account(&id, |a| a.deliver_late_notify = on, cx)
            }
            Action::ToggleDeliverByTrace(id) => {
                self.edit_account(&id, |a| a.deliver_by_trace = !a.deliver_by_trace, cx)
            }
            Action::SetDsn(id, change) => self.edit_account(
                &id,
                |a| match change {
                    DsnChange::Success => a.dsn.success = !a.dsn.success,
                    DsnChange::Failure => a.dsn.failure = !a.dsn.failure,
                    DsnChange::Delay => a.dsn.delay = !a.dsn.delay,
                    DsnChange::ReturnFull => a.dsn.return_full = !a.dsn.return_full,
                },
                cx,
            ),
            Action::ToggleSetupApi => self.setup_api = !self.setup_api,
            Action::ToggleSetupKerberos => {
                self.setup_kerberos = !self.setup_kerberos;
                self.setup_sso &= !self.setup_kerberos;
            }
            Action::ToggleSetupSso => {
                self.setup_sso = !self.setup_sso;
                self.setup_kerberos &= !self.setup_sso;
            }
            Action::ToggleSetupBasic => self.setup_basic = !self.setup_basic,
            Action::ToggleEwsBasic(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let on = !a.ews_basic;
                self.task(
                    cx,
                    move |b| b.set_ews_basic(&a, on),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.notice(
                                if on {
                                    t!("ui-signed-in-with-basic-sign-in")
                                } else {
                                    t!("ui-basic-sign-in-is-off")
                                },
                                false,
                                cx,
                            );
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::SwitchToJmap(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let cancel = Arc::new(AtomicBool::new(false));
                self.notice(t!("ui-switching-to-jmap"), false, cx);
                self.task(
                    cx,
                    move |b| b.switch_to_jmap(&a, cancel),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            let id = next.id.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.jmap_access.remove(&id);
                            // Its mail is listed again, the new way.
                            this.messages.retain(|m| m.account() != id);
                            this.notice(t!("ui-switched-reading-its-mail-again"), false, cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ToggleApi(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let on = !a.api;
                let cancel = Arc::new(AtomicBool::new(false));
                self.notice(t!("ui-sign-in-in-the-browser-to-switch"), false, cx);
                self.task(
                    cx,
                    move |b| b.switch_api(&a, on, cancel),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            let id = next.id.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            // Its mail is listed again, the new way.
                            this.messages.retain(|m| m.account() != id);
                            this.notice(t!("ui-switched-reading-its-mail-again"), false, cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::UsePinalAppPassword(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let password = Self::value(&self.za_password_input, cx);
                if password.trim().is_empty() {
                    self.notice(t!("zero-access-not-an-app-password"), true, cx);
                    return;
                }
                Self::set(&self.za_password_input, "", w, cx);
                self.task(
                    cx,
                    move |b| b.use_pinal_app_password(&a, &password),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            let id = next.id.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            // Its mail is listed again, the new way.
                            this.messages.retain(|m| m.account() != id);
                            this.notice(t!("ui-switched-reading-its-mail-again"), false, cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ToggleKerberos(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let on = !a.kerberos;
                self.task(
                    cx,
                    move |b| b.set_kerberos(&a, on),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.notice(
                                if on {
                                    t!("ui-signed-in-with-kerberos")
                                } else {
                                    t!("ui-signing-in-with-your-password-again")
                                },
                                false,
                                cx,
                            );
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::AddIdentity(account) => self.start_identity(account, None, w, cx),
            Action::EditIdentity(account, id) => self.start_identity(account, Some(id), w, cx),
            Action::RemoveIdentity(account, id) => self.remove_identity(account, id, cx),
            Action::ToggleIdentityServer => {
                if let Some(edit) = &mut self.identity_edit {
                    edit.own_server = !edit.own_server;
                }
            }
            Action::SetIdentityDelegation(delegation) => {
                if let Some(edit) = &mut self.identity_edit {
                    edit.delegation = delegation;
                }
            }
            Action::ToggleIdentityCopy => {
                if let Some(edit) = &mut self.identity_edit {
                    edit.copy_to_mailbox = !edit.copy_to_mailbox;
                }
            }
            Action::FindSharedMailboxes(account) => self.find_shared_mailboxes(account, cx),
            Action::AddSharedMailbox(account, email, name) => {
                self.start_identity(account, None, w, cx);
                Self::set(&self.identity_inputs[0], email, w, cx);
                Self::set(&self.identity_inputs[1], name, w, cx);
                if let Some(edit) = &mut self.identity_edit {
                    edit.delegation = crate::manage::model::Delegation::SendAs;
                }
            }
            Action::FindShared(id) => self.find_shared(id, cx),
            Action::AddShared(owner, jmap_id, name) => self.add_shared(owner, jmap_id, name, cx),
            Action::ToggleIdentityTls => {
                let on = self.identity_tls(cx);
                if let Some(edit) = &mut self.identity_edit {
                    edit.tls = Some(!on);
                }
            }
            Action::ToggleSmtpTls => self.smtp_tls = Some(!self.setup_smtp_tls(cx)),
            Action::ToggleIncomingStarttls => {
                self.incoming_starttls = !self.incoming_starttls;
                // The usual port goes with it, unless another was typed.
                let current = Self::value(&self.form[IMAP_PORT], cx);
                let (tls, plain) = if self.provider == Provider::Pop3 {
                    ("995", "110")
                } else {
                    ("993", "143")
                };
                let next = if self.incoming_starttls { plain } else { tls };
                if [tls, plain, ""].contains(&current.trim()) {
                    Self::set(&self.form[IMAP_PORT], next, w, cx);
                }
            }
            Action::SaveIdentity => self.save_identity(cx),
            Action::CancelIdentity => self.identity_edit = None,
            Action::Ask(confirm) => {
                self.modal = Some(Modal::Confirm(confirm));
                self.anim += 1;
            }
            Action::Confirmed => {
                if let Some(Modal::Confirm(confirm)) = self.modal.take() {
                    self.handle((*confirm.action).clone(), w, cx);
                }
            }
            Action::DeleteForever(ids) => {
                if !ids.is_empty() {
                    self.modal = Some(Modal::Erase(Erase::Mail(ids)));
                    self.anim += 1;
                }
            }
            Action::EmptyMailbox(id, folder) => {
                if self.accounts.iter().any(|a| a.id == id) {
                    self.modal = Some(Modal::Erase(Erase::Mailbox(id, folder)));
                    self.anim += 1;
                }
            }
            Action::ConfirmErase(erase) => self.erase(erase, cx),
            Action::LabelMenu(target) => {
                // The account's labels found in the background first, where
                // they aren't known: that reads every message.
                if let Some(a) = self.label_account(&target)
                    && self.backend.store.cached_labels(&a.id).is_none()
                {
                    let store = self.backend.store.clone();
                    let id = a.id.clone();
                    cx.spawn_in(w, async move |this, cx| {
                        cx.background_executor()
                            .spawn(async move { store.labels(&id) })
                            .await
                            .ok();
                        let _ = this.update_in(cx, |this, w, cx| {
                            let entries = this.label_entries(&target);
                            if !entries.is_empty() {
                                this.open_menu_here(entries, w, cx);
                            }
                        });
                    })
                    .detach();
                    return;
                }
                let entries = self.label_entries(&target);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            Action::NewLabel(target) => {
                self.status.clear();
                self.error = false;
                self.modal = Some(Modal::NewLabel(target));
                self.anim += 1;
                self.label_input.update(cx, |s, cx| {
                    s.set_text("", w, cx);
                    s.focus(w, cx);
                });
            }
            Action::SaveLabel => {
                if let Some(Modal::NewLabel(target)) = self.modal.clone() {
                    let label = Self::value(&self.label_input, cx).trim().to_owned();
                    let ids = self.target_ids(&target);
                    let gmail = self
                        .move_account(&target)
                        .and_then(|(id, _)| self.accounts.iter().find(|a| a.id == id))
                        .is_some_and(|a| a.provider == Provider::Gmail);
                    let checked = if gmail {
                        // Gmail names labels like folders (modified UTF-7).
                        let label = crate::sync::transport::encode_name(&label);
                        crate::sync::transport::gmail_label(&label).map(|_| label)
                    } else {
                        crate::sync::transport::keyword(&label)
                    };
                    match checked {
                        Err(e) => self.notice(e.to_string(), true, cx),
                        Ok(label) => {
                            self.modal = None;
                            self.focus.focus(w, cx);
                            self.apply_target(target, ids, Change::Label(label, true), cx);
                        }
                    }
                }
            }
            Action::MoveMenu(target) => {
                let entries = self.move_folder_entries(&target);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            Action::CopyMenu(target) => {
                let entries = self.copy_folder_entries(&target);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            Action::CopyToFolder(target, name) => {
                let ids = self.target_ids(&target);
                self.copy_to_folder(ids, name, cx);
            }
            Action::SubscriptionMenu(sub) => {
                let entries = self.subscription_entries(&sub);
                self.open_menu(w.mouse_position(), entries, cx);
            }
            Action::SetupBack if self.proton_stage.is_some() => self.proton_back(w, cx),
            Action::SetupBack => {
                self.sign_in_retry = false;
                self.backend.forget_sign_in();
                if self.connecting {
                    self.cancel.store(true, Ordering::Relaxed);
                    self.connecting = false;
                }
                self.setup_generation += 1;
                self.discovering = false;
                self.status.clear();
                self.manual = false;
                self.step = match self.step {
                    Step::Credentials if self.service == Service::Other => Step::Email,
                    Step::Credentials | Step::Email => Step::Provider,
                    _ => Step::Welcome,
                };
                self.anim += 1;
                if self.step == Step::Email {
                    self.form[EMAIL].update(cx, |s, cx| s.focus(w, cx));
                }
            }
            Action::Manual => {
                if !self.connecting {
                    self.manual = true;
                    if matches!(self.provider, Provider::Gmail | Provider::Outlook) {
                        self.provider = Provider::Imap;
                    }
                }
            }
            Action::Finish => {
                self.onboarding = false;
                self.step = Step::Welcome;
                self.focus.focus(w, cx);
            }
            #[cfg(feature = "sample-data")]
            Action::Sample => {
                self.onboarding = false;
                self.open_mailbox(self.account.clone(), Folder::Inbox.into(), w, cx);
            }

            Action::BackToList => {
                self.html_view.update(cx, |view, cx| view.clear(cx));
                self.selected = None;
                self.read_generation += 1;
                Self::set(&self.unlock_input, "", w, cx);
                self.focus.focus(w, cx);
            }
            Action::UnlockMail => {
                let Some(m) = self.selected_mail() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                if self.unlocking.contains(&a.id) {
                    return;
                }
                let secret = Self::value(&self.unlock_input, cx);
                if secret.is_empty() {
                    self.unlock_errors
                        .insert(a.id, t!("ui-enter-your-password-or-recovery-key").into());
                    self.unlock_input.update(cx, |s, cx| s.focus(w, cx));
                } else {
                    Self::set(&self.unlock_input, "", w, cx);
                    self.unlocking.insert(a.id.clone());
                    self.unlock_errors.remove(&a.id);
                    let id = m.id.clone();
                    self.task(
                        cx,
                        move |b| {
                            let secret = zeroize::Zeroizing::new(secret);
                            b.unlock(&a, &secret)
                        },
                        move |this, result, cx| {
                            this.unlocking.remove(&*m.account);
                            match result {
                                Ok(()) => {
                                    this.locked.remove(&*m.account);
                                    this.unlock_errors.remove(&*m.account);
                                    this.notice(
                                        t!("ui-encrypted-mail-unlocked-on-this-computer"),
                                        false,
                                        cx,
                                    );
                                    if this.selected.as_deref() == Some(id.as_str()) {
                                        this.select(id, cx);
                                    }
                                }
                                Err(e) => {
                                    this.unlock_errors
                                        .insert(m.account.to_string(), e.to_string());
                                }
                            }
                        },
                    );
                }
            }
            Action::LockMail(account) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
                    return;
                };
                self.html_view.update(cx, |view, cx| view.clear(cx));
                self.locked.insert(account);
                if self.encrypted.contains(&*a.id) {
                    // Only rows held have text: those read again have none.
                    self.messages.update_held_where(
                        |m| *m.account == a.id && (m.body.is_some() || m.html.is_some()),
                        |m| {
                            m.body = crate::manage::model::OptText::NONE;
                            m.html = crate::manage::model::OptText::NONE;
                        },
                    );
                }
                self.task(
                    cx,
                    move |b| b.lock_mail(&a),
                    |this, result, cx| match result {
                        Ok(()) => {
                            this.notice(t!("ui-this-computer-forgot-your-mail-key"), false, cx)
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::Settings => {
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.settings_scroll.set_offset(point(px(0.), px(0.)));
                    self.settings_find.mark = None;
                    if self.settings_find.searching(cx) {
                        self.settings_search_action(settings_search::FindAction::Clear, w, cx);
                    }
                    self.fwd_reverse = None;
                    self.page = Page::General;
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                    self.refresh_default_app(cx);
                }
                self.load_junk_stats(cx);
            }
            Action::RetryAccount(id) => self.retry_account(id, cx),
            Action::DismissIssue(id, source) => self.dismiss_issue(&id, source),
            Action::Reconnect(id) => {
                if self.retrying.contains(&id) {
                    return;
                }
                self.cancel.store(true, Ordering::Relaxed);
                self.connecting = false;
                self.sign_in_retry = false;
                self.backend.forget_sign_in();
                self.status.clear();
                self.drop_proton_login(cx);
                for i in [PASSWORD, TOTP, MAILBOX_PASSWORD, KEY_PIN] {
                    Self::set(&self.form[i], "", w, cx);
                }
                // Signed in as it was: with the browser, or with a token.
                self.reconnect_token = self
                    .accounts
                    .iter()
                    .find(|a| a.id == id)
                    .is_some_and(|a| a.service.token_instead().is_some() && !a.oauth);
                self.modal = Some(Modal::Reconnect(id));
                self.anim += 1;
            }
            Action::SubmitReconnect(id) => self.reconnect(id, w, cx),
            Action::UseToken(on) => self.use_token(on, w, cx),
            Action::ReconnectWithToken(on) => {
                self.reconnect_token = on;
                self.status.clear();
                Self::set(&self.form[PASSWORD], "", w, cx);
            }
            Action::ProtonKey(method) => {
                let reconnect = self.proton_reconnecting();
                self.proton_use_key(method, reconnect, cx)
            }
            Action::TutaApprove => {
                let reconnect = self.proton_reconnecting();
                self.tuta_wait_for_approval(reconnect, cx)
            }
            Action::ProtonMode(service) => {
                if !self.connecting
                    && self.service != service
                    && (service != Service::Proton || self.proton_direct)
                {
                    // A tab of the same step: the form changes in place,
                    // without replaying the step's (and a phone sheet's)
                    // entrance, which are keyed on `anim`.
                    let anim = self.anim;
                    self.choose_service(service, w, cx);
                    self.anim = anim;
                }
            }
            Action::ProtonBack => self.proton_back(w, cx),
            Action::AccountSettings(id) => {
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                self.fwd_reverse = None;
                self.page = Page::Account(id);
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
            }
            Action::EditNickname(id, true) => self.start_rename(id, w, cx),
            Action::EditNickname(id, false) => {
                self.handle(Action::AccountSettings(id), w, cx);
                self.sync_nickname_input(w, cx);
                let input = self.nickname_input.clone();
                match self.settings_window {
                    Some(handle) if handle.window_id() != w.window_handle().window_id() => {
                        let _ =
                            handle.update(cx, |_, w, cx| input.update(cx, |s, cx| s.focus(w, cx)));
                    }
                    _ => input.update(cx, |s, cx| s.focus(w, cx)),
                }
            }
            Action::SettingsPage(page) => {
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                self.settings_find.mark = None;
                self.fwd_reverse = None;
                if page == Page::Forwarding {
                    self.refresh_aliases_due(views::ALIAS_REFRESH_SOON, cx);
                }
                if page == Page::LocalAi {
                    // Who summarizes may have changed (the system's model
                    // downloaded, Apple Intelligence turned on).
                    self.summarizing.planned = None;
                    self.plan_summaries(cx);
                    self.replan_writing(cx);
                }
                if page == Page::Calendar {
                    self.load_meetings(cx);
                    self.load_shared_calendars(cx);
                }
                if page == Page::Privacy {
                    // What programs asked since it was last shown.
                    self.load_agent_activity(cx);
                }
                if page == Page::Developer {
                    // Changes made to the keychain outside Picacho since.
                    self.config_action(developer::ConfigAction::Recheck, w, cx);
                    // Config to review, on its subtab.
                    if crate::sync::app_config::outside_change().is_some() {
                        self.dev_action(
                            diagnostics::DevAction::Tab(diagnostics::DevTab::Config),
                            w,
                            cx,
                        );
                    }
                    if self.developer_tab() == diagnostics::DevTab::Logs {
                        self.dev_action(diagnostics::DevAction::RefreshLogs, w, cx);
                    }
                    // Sync Diagnostics: what was recorded since it was
                    // last shown (nothing while it's off).
                    if self.developer_tab() == diagnostics::DevTab::Sync {
                        self.load_diagnostics(cx);
                    }
                }
                if page == Page::ConnectedApps {
                    self.load_dav(cx);
                }
                if page == Page::Backup {
                    self.load_pim_move(cx);
                    self.load_mail_moves(cx);
                }
                if page == Page::Storage {
                    self.load_storage(cx);
                } else {
                    self.leave_storage();
                }
                if page == Page::Organizing {
                    self.load_extensions(cx);
                    self.load_junk_stats(cx);
                    self.load_retention_runs(cx);
                    self.load_known_labels(cx);
                }
                self.page = page;
            }
            Action::About => {
                self.modal = Some(Modal::About);
                self.anim += 1;
            }
            Action::SetAppearance(appearance) => {
                self.appearance = appearance;
                self.dark = match appearance {
                    Appearance::System => system_dark(w),
                    a => a == Appearance::Dark,
                };
                self.apply_theme(w, cx);
                self.backend
                    .store
                    .set_preference_soon("theme", appearance.key());
            }
            Action::SetAccent(accent) => {
                self.accent = accent;
                self.apply_theme(w, cx);
                self.backend
                    .store
                    .set_preference_soon("accent", accent.key());
                crate::manage::widgets::publish_soon(self.backend.store.clone());
            }
            Action::CustomTheme(action) => self.theme_action(action, w, cx),
            Action::SetSync(id, sync) => self.set_sync(id, sync, w, cx),
            Action::SetTranslation(on) => self.set_translation_on(on, cx),
            Action::SetTranslationOwnModels(on) => self.set_translation_own_models(on, cx),
            Action::Translate(id) => self.translate_message(id, cx),
            Action::ShowTranslationOriginal(id, show) => self.show_original(&id, show, cx),
            Action::TranslateAlways(language, on) => self.set_translate_always(&language, on, cx),
            Action::TranslateNever(language, on) => self.set_translate_never(&language, on, cx),
            Action::AllowTranslationService(id, service) => {
                if let Some(service) = translation_service(&service) {
                    self.allow_translation_service(id, service, cx)
                }
            }
            Action::RevokeTranslationService(service) => {
                if let Some(service) = translation_service(&service) {
                    self.revoke_translation_service(service, cx)
                }
            }
            Action::DownloadTranslationModels(id) => self.download_translation_models(id, cx),
            Action::TranslationMenu(menu) => self.translation_menu(menu, w, cx),
            Action::SetTranslationTarget(language) => self.set_translation_target(&language, cx),
            Action::DownloadTranslationLanguage(language) => {
                self.download_translation_language(language, cx)
            }
            Action::DeleteTranslationLanguage(language) => {
                self.delete_translation_language(&language, cx)
            }
            Action::SetLocalAi(on) => self.set_local_ai(on, cx),
            Action::SetHideCodes(on) => self.set_hide_codes(on, cx),
            Action::SetUnderstandDates(on) => self.set_understand_dates(on, cx),
            Action::SetFindParcels(on) => self.set_find_parcels(on, cx),
            Action::SetSuggestReplies(on) => self.set_suggest_replies(on, cx),
            Action::SetSortAi(on) => self.set_sort_ai(on, cx),
            Action::SetSemanticSearch(on) => self.set_semantic_search(on, cx),
            Action::SetAttachmentOcr(on) => self.set_attachment_ocr(on, cx),
            Action::ForgetSortLearning => self.forget_sort_learning(cx),
            Action::SmartReply(intent) => self.smart_reply(intent, w, cx),
            Action::SmartReplyMenu(intent) => {
                let entries = vec![entry(
                    t!("ui-dont-suggest-this"),
                    "ban",
                    Action::DismissSmartReply(intent),
                )];
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::DismissSmartReply(intent) => self.dismiss_smart_reply(intent, cx),
            Action::ForgetReplyHistory => self.forget_reply_history(cx),
            Action::ShowCodes(id, show) => self.show_codes(id, show, cx),
            Action::CopyCode(id) => self.copy_code(id, cx),
            Action::AskDeleteModel(id) => self.ask_delete_model(id, cx),
            Action::DeleteModel(id) => self.delete_model(id, cx),
            Action::CloseModelSheet => {
                self.model_confirm = None;
            }
            Action::SetBackground(on) => self.set_background(on, cx),
            #[cfg(target_os = "ios")]
            Action::SetInstantNotifications(on) => {
                self.instant_notifications = on;
                crate::manage::apns_push::set_enabled(&self.backend, on);
                cx.notify();
            }
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            Action::SetInstantNotifications(on) => {
                self.instant_notifications = on;
                let store = self.backend.store.clone();
                // A quick write; the registrations follow on their own thread.
                cx.background_executor()
                    .spawn(async move { crate::manage::unified_push::set_enabled(&store, on) })
                    .detach();
                cx.notify();
            }
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            Action::SetInstantNotifications(on) => {
                self.instant_notifications = on;
                let store = self.backend.store.clone();
                // A quick write; the registrations follow on their own thread.
                cx.background_executor()
                    .spawn(
                        async move { crate::manage::backend::relay_push::set_enabled(&store, on) },
                    )
                    .detach();
                cx.notify();
            }
            Action::SetLanguage(code) => self.set_language(code, w, cx),
            Action::SetOutgoingLanguage(code) => self.set_outgoing_language(code, cx),
            Action::SetLayoutDirection(code) => self.set_layout_direction(code, cx),
            Action::SetTrayIcon(on) => self.set_tray_icon(on, cx),
            Action::SetAppBadge(on) => self.set_app_badge(on, cx),
            Action::SetStartInBackground(on) => self.set_start_in_background(on, cx),
            Action::SetMotion(m) => {
                self.motion = m;
                self.backend
                    .store
                    .set_preference_soon(motion::Motion::PREFERENCE, m.key());
                self.apply_motion(cx);
            }
            Action::SetContrast(c) => {
                self.contrast = c;
                self.backend
                    .store
                    .set_preference_soon(motion::Contrast::PREFERENCE, c.key());
                self.apply_motion(cx);
            }
            Action::SetProxyBlocksLocalNetwork(on) => {
                self.proxy_blocks_local = on;
                crate::sync::public_net::set_proxy_filters_egress(on);
                self.backend.store.set_preference_soon(
                    crate::sync::public_net::PROXY_PREFERENCE,
                    if on { "true" } else { "false" },
                );
                // Fetches asked for from now on go by it.
                cx.notify();
            }
            Action::SetCleanLinks(on) => {
                self.clean_links = on;
                if on {
                    crate::manage::tracking::warm_up();
                }
                self.backend
                    .store
                    .set_preference_soon("clean_links", if on { "true" } else { "false" });
            }
            Action::SetReadingDefaults(options) => {
                let before = self.reading_defaults;
                self.save_preference(
                    "reading_defaults",
                    &serde_json::to_string(&options).unwrap(),
                    cx,
                    move |this, cx| {
                        this.reading_defaults = before;
                        this.options_cache.borrow_mut().take();
                        this.html_view.update(cx, |view, cx| view.clear(cx));
                    },
                );
                self.reading_defaults = options;
                self.options_cache.borrow_mut().take();
            }
            Action::AllowRemoteFrom(entry) => {
                self.menu = None;
                let mut next = self.remote_senders.clone();
                if next.add(&entry) {
                    self.set_remote_senders(next, cx);
                    self.notice(t!("ui-remote-content-loads-for", sender = entry), false, cx);
                }
            }
            Action::DisallowRemoteFrom(entry) => {
                self.menu = None;
                let mut next = self.remote_senders.clone();
                if next.remove(&entry) {
                    self.set_remote_senders(next, cx);
                }
            }
            Action::BlockTrackers(entry) => {
                self.menu = None;
                let mut next = self.tracker_list.clone();
                if next.add(&entry) {
                    self.set_tracker_list(next, cx);
                    self.notice(
                        t!("reading-choices-content-from-wont-load", site = entry),
                        false,
                        cx,
                    );
                }
            }
            Action::UnblockTrackers(entry) => {
                self.menu = None;
                let mut next = self.tracker_list.clone();
                if next.remove(&entry) {
                    self.set_tracker_list(next, cx);
                }
            }
            Action::AddBlockedTrackers => {
                let typed = self.tracker_input.read(cx).value().to_string();
                let mut next = self.tracker_list.clone();
                if next.add(&typed) {
                    self.set_tracker_list(next, cx);
                    self.tracker_input
                        .update(w, cx, |input, w, cx| input.set_value("", w, cx));
                } else if !typed.trim().is_empty() {
                    self.notice(t!("reading-choices-thats-not-a-site"), true, cx);
                }
            }
            Action::AddRemoteSender => {
                let typed = self.remote_sender_input.read(cx).value().to_string();
                let mut next = self.remote_senders.clone();
                if next.add(&typed) {
                    self.set_remote_senders(next, cx);
                    self.remote_sender_input
                        .update(w, cx, |input, w, cx| input.set_value("", w, cx));
                } else if !typed.trim().is_empty() {
                    self.notice(t!("ui-thats-not-an-address-or-domain"), true, cx);
                }
            }
            Action::RemoteSendersMenu => {
                if let Some(m) = self.selected_mail() {
                    let entries = self.remote_sender_entries(&m);
                    if !entries.is_empty() {
                        self.open_menu_here(entries, w, cx);
                    }
                }
            }
            Action::CharsetMenu => {
                if let Some(m) = self.selected_mail() {
                    let entries = self.charset_entries(&m);
                    self.open_menu_here(entries, w, cx);
                }
            }
            Action::SetCharset(label) => {
                self.menu = None;
                self.set_charset(label, cx);
            }
            Action::ChooseClientCertificate(id) => self.choose_client_certificate(id, w, cx),
            Action::RemoveClientCertificate(id) => self.remove_client_certificate(id, cx),
            Action::ChooseSourceCertificate(kind, id) => {
                self.choose_source_certificate(kind, id, w, cx)
            }
            Action::RemoveSourceCertificate(kind, id) => {
                self.remove_source_certificate(kind, id, cx)
            }
            Action::ShowHtml(on) => {
                if let Some(m) = self.selected_mail()
                    && self.reading_options(&m).html != on
                {
                    self.handle(Action::ToggleHtml, w, cx);
                }
            }
            Action::ToggleQuotes => {
                self.quotes_open = !self.quotes_open;
                self.html_view.update(cx, |view, cx| view.clear(cx));
            }
            Action::ExpandThread => self.thread_open = true,
            Action::SetThreadTree(on) => {
                self.thread_tree = on;
                self.thread_open = false;
                self.backend
                    .store
                    .set_preference_soon(THREAD_TREE_PREFERENCE, if on { "true" } else { "false" });
                // A grouped list shows its conversations as trees too.
                self.filter(cx);
            }
            Action::ExpandPatch => self.patch_open = true,
            Action::ToggleListThread(index) => self.toggle_list_thread(index, cx),
            Action::QuoteHunk(hunk) => self.quote_hunk(hunk, w, cx),
            Action::CopyHunk(hunk) => {
                if let Some(m) = self.selected_mail()
                    && let Some(body) = self.plain_patch(&m)
                {
                    let text = body.hunk_text(hunk);
                    if text.is_empty() {
                        return;
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                    // Android's clipboard, now: GPUI's is only the app's own.
                    #[cfg(target_os = "android")]
                    if !crate::android::copy_to_system(&text) {
                        self.notice(t!("reader-hunk-too-large-to-copy"), true, cx);
                        return;
                    }
                    self.notice(t!("reader-hunk-copied"), false, cx);
                }
            }
            Action::ToggleDetails => {
                self.details_open = !self.details_open;
                if self.details_open {
                    self.details_anim += 1;
                    self.details_at = Some(std::time::Instant::now());
                    self.load_details(cx);
                }
            }
            Action::CheckSender => self.check_sender(cx),
            Action::OpenSubscriptions(id) => self.open_subscriptions(id, w, cx),
            Action::OpenSummary(id) => self.open_summary(id, w, cx),
            Action::StopSummaryDownloads => self.stop_summary_downloads(cx),
            Action::ToggleParcel(key) => {
                if !self.summary_expanded.remove(&key) {
                    self.summary_expanded.insert(key);
                }
                cx.notify();
            }
            Action::SummaryPackages(show) => {
                self.summary_packages = show;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
                cx.notify();
            }
            Action::SummaryReceipts(show) => {
                self.summary_receipts = show;
                self.summary_packages = false;
                self.summary_digest = false;
                self.summary_trips = false;
                cx.notify();
            }
            Action::SummaryTrips(show) => {
                self.summary_trips = show;
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_digest = false;
                cx.notify();
            }
            Action::TripMenu(key) => self.trip_menu(&key, w, cx),
            Action::SegmentMenu(trip, segment) => self.segment_menu(&trip, &segment, w, cx),
            Action::HideTrip(key, hide) => self.hide_trip(&key, hide, cx),
            Action::ShowHiddenTrips(show) => {
                self.trips_show_hidden = show;
                cx.notify();
            }
            Action::ShowPastTrips(more) => {
                self.trips_past_shown = if more {
                    self.trips_past_shown + trips::PAST_PAGE
                } else {
                    0
                };
                cx.notify();
            }
            Action::AddTripToCalendar(key, segment) => {
                self.add_trip_to_calendar(&key, segment.as_deref(), cx)
            }
            Action::SummaryDigest(show) => {
                self.summary_digest = show;
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_trips = false;
                if show {
                    self.load_digests(cx);
                }
                cx.notify();
            }
            Action::ReceiptMenu(key) => self.receipt_menu(&key, w, cx),
            Action::HideReceipt(key, hide) => self.hide_receipt(&key, hide, cx),
            Action::ToggleReceipt(key) => {
                let key = format!("receipt:{key}");
                if !self.summary_expanded.remove(&key) {
                    self.summary_expanded.insert(key);
                }
                cx.notify();
            }
            Action::ShowHiddenReceipts(show) => {
                self.receipts_show_hidden = show;
                cx.notify();
            }
            Action::SearchReceipts(open) => self.search_receipts(open, w, cx),
            Action::OpenParcel(key) => {
                self.summary_packages = true;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
                self.summary_expanded.insert(key);
                cx.notify();
            }
            Action::ParcelMenu(key) => self.parcel_menu(&key, w, cx),
            Action::SetParcelStatus(key, status) => {
                self.override_parcel(&key, |o| o.status = status, cx)
            }
            Action::HideParcel(key, hide) => self.override_parcel(&key, |o| o.hidden = hide, cx),
            Action::EditParcel(key, field) => self.edit_parcel(key, field, w, cx),
            Action::ShowHiddenParcels(show) => {
                self.summary_show_hidden = show;
                cx.notify();
            }
            Action::SearchParcels(open) => self.search_parcels(open, w, cx),
            Action::OpenSummaryMail(account, mailbox, id) => self.open_notified(
                crate::display::notify::Target {
                    account,
                    mailbox,
                    message: Some(id),
                    messages: Vec::new(),
                    action: None,
                    join: None,
                    link: None,
                    reminder: None,
                },
                w,
                cx,
            ),
            Action::Unsubscribe(sub) => self.unsubscribe(sub, w, cx),
            Action::ShowOriginal => self.handle(Action::ShowSource(SourceView::Original), w, cx),
            Action::TextZoom(direction) => {
                self.menu = None;
                self.step_text_zoom(direction, cx);
            }
            Action::ShowSource(view) => {
                self.source_view = view;
                self.load_details(cx);
                self.original_scroll.scroll_to_item(0, ScrollStrategy::Top);
                self.menu = None;
                // Switching between headers, HTML and source keeps the
                // dialog where it is; only opening it animates.
                if self.modal != Some(Modal::Original) {
                    self.modal = Some(Modal::Original);
                    self.anim += 1;
                }
            }
            Action::CopyOriginal => {
                if let Some(raw) = self.original_source() {
                    let view = self.source_view;
                    let Some((text, _)) = raw.view(view) else {
                        return;
                    };
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                    let what = match view {
                        SourceView::Headers => t!("ui-headers"),
                        SourceView::Html => "HTML",
                        SourceView::Original => t!("ui-raw-message"),
                    };
                    // Android's clipboard, now: GPUI's is only the app's own.
                    #[cfg(target_os = "android")]
                    if !crate::android::copy_to_system(text) {
                        self.notice(
                            t!("ui-is-too-large-for-androids-clipboard", what = what),
                            true,
                            cx,
                        );
                        return;
                    }
                    self.notice(t!("ui-copied", what = what), false, cx);
                }
            }
            Action::SaveOriginal => self.save_original(cx),
            Action::CopyText(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.menu = None;
                if matches!(self.modal, Some(Modal::LinkWarning(_))) {
                    self.modal = None;
                    self.notice(t!("ui-link-copied"), false, cx);
                }
            }
            Action::OpenEmailLink(url) => self.open_email_link(url, cx),
            Action::LinkChoice(choice) => self.choose_link(choice, cx),
            Action::SetLinkWarnings(on) => self.set_link_warnings(on, cx),
            Action::UntrustSite(site) => self.untrust_site(&site, cx),
            Action::SetSenderWarnings(on) => self.set_sender_warnings(on, cx),
            Action::TrustSender(address) => self.trust_sender(&address, cx),
            Action::UntrustSender(address) => self.untrust_sender(&address, cx),
            Action::OpenUrl(url) => {
                self.menu = None;
                if matches!(self.modal, Some(Modal::LinkWarning(_))) {
                    self.modal = None;
                }
                // Addresses can come from an email; only web and email links
                // are handed to the system.
                let url = if self.clean_links {
                    crate::manage::tracking::clean_url(&url).unwrap_or(url)
                } else {
                    url
                };
                match super::html::openable_url(&url) {
                    Some(url) => self.open_external(url.as_str(), cx),
                    None => self.notice(t!("ui-picacho-only-opens-web-and-email"), true, cx),
                }
            }
            Action::Reveal(fraction) => {
                self.reveal = Some(fraction.clamp(0., 1.));
                self.reveal_waited = 0;
                self.set_reader_collapsed(false, cx);
            }
            Action::ToggleHtml | Action::ToggleRemote | Action::ToggleEmailTheme => {
                if let Some(m) = self.selected_mail() {
                    if matches!(action, Action::ToggleRemote) {
                        self.flip_switch("toggle-email-remote".into());
                    }
                    let mut options = self.reading_options(&m);
                    match action {
                        Action::ToggleHtml => options.html = !options.html,
                        Action::ToggleEmailTheme => {
                            options.theme = if options.theme.is_dark(self.dark) {
                                EmailTheme::Light
                            } else {
                                EmailTheme::Dark
                            }
                        }
                        _ => options.block_remote = !options.block_remote,
                    }
                    // The remote images switch chose for this message alone,
                    // whoever sent it; the other switches leave that as it was.
                    let chosen = matches!(action, Action::ToggleRemote) || self.remote_chosen(&m);
                    let mut saved = serde_json::to_value(options).unwrap();
                    if chosen {
                        saved[crate::manage::reading::REMOTE_CHOSEN] = true.into();
                    }
                    self.options_cache.borrow_mut().take();
                    // Unsaved, the message reads its options as saved before.
                    self.save_preference(
                        &message_key(&m.account, &m.id),
                        &saved.to_string(),
                        cx,
                        |this, cx| {
                            this.options_cache.borrow_mut().take();
                            this.html_view.update(cx, |view, cx| view.clear(cx));
                        },
                    );
                    self.html_view.update(cx, |view, cx| view.clear(cx));
                }
            }

            // Keyboard Shortcuts is a page of Settings.
            Action::Help => {
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                self.fwd_reverse = None;
                self.page = Page::Shortcuts;
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
            }
            Action::Close => self.close(w, cx),
            Action::Theme => {
                let next = if self.dark {
                    Appearance::Light
                } else {
                    Appearance::Dark
                };
                self.handle(Action::SetAppearance(next), w, cx);
            }
            Action::Protocol(p) => {
                if !self.connecting {
                    self.set_protocol(p, w, cx)
                }
            }
            Action::ConnectOnDevice => {
                if self.step == Step::Credentials
                    && (!self.connecting || self.waiting_for_browser())
                {
                    // The browser's sign-in, if one waits, gives way.
                    self.cancel.store(true, Ordering::Relaxed);
                    self.connecting = false;
                    self.connect_with(cx, true);
                }
            }
            Action::ReconnectOnDevice(id) => self.reconnect_on_device(id, cx),
            Action::ChooseSigningKey => {
                if self.waiting_for_browser() {
                    // A key instead: the browser's sign-in gives way.
                    self.cancel.store(true, Ordering::Relaxed);
                    self.connecting = false;
                }
                if !self.connecting {
                    self.choose_signing_key(cx);
                }
            }
            Action::ClearSigningKey => self.setup_signing_key = None,
            Action::JmapBrowser => {
                if !self.connecting && self.provider == Provider::Jmap {
                    // For this sign-in only: the form keeps its password.
                    self.oauth = true;
                    self.connect(cx);
                    self.oauth = false;
                }
            }
            Action::SubmitAccount => {
                if self.step == Step::Credentials
                    && (self.onboarding || self.modal == Some(Modal::Connect))
                {
                    if self.sign_in().typed() {
                        self.connect(cx)
                    } else {
                        // Try the browser again after an error or a closed tab.
                        self.cancel.store(true, Ordering::Relaxed);
                        self.connecting = false;
                        self.connect(cx)
                    }
                }
            }
            Action::Remove(id) => {
                if self.busy > 0 || self.downloading.contains(&id) {
                    self.notice(t!("ui-wait-for-the-current-mail-operation"), true, cx);
                    return;
                }
                self.retrying.insert(id.clone());
                let removed = id.clone();
                self.task(
                    cx,
                    move |b| b.remove_account(&removed),
                    move |this, result, cx| {
                        this.retrying.remove(&id);
                        match result {
                            Ok(()) => {
                                this.accounts.retain(|a| a.id != id);
                                this.forget_mailbox(&id);
                                this.sync_tree();
                                this.account_issues.remove(&id);
                                this.dismissed_issues.remove(&id);
                                this.folders.remove(&id);
                                this.known.remove(&id);
                                this.last_check.remove(&id);
                                this.modal = None;
                                if this.account.as_ref() == Some(&id) {
                                    this.account = this.first_account();
                                    this.update_scope();
                                    this.messages.clear();
                                    this.visible.clear();
                                    this.selected = None;
                                    this.load_generation += 1;
                                    this.filter(cx);
                                    this.reload_cached(cx);
                                    this.refresh(cx);
                                }
                                if this.accounts.is_empty() {
                                    this.onboarding = true;
                                    this.step = Step::Welcome;
                                }
                                this.refresh_counts(cx);
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                    },
                );
            }
            Action::SaveAttachment(i) => self.save_attachment(i, cx),
            Action::DeleteAttachments(id, index) => {
                self.ask_remove_attachments(id, index, false, w, cx)
            }
            Action::DetachAttachments(id, index) => {
                self.ask_remove_attachments(id, index, true, w, cx)
            }
            Action::RemoveAttachments(id, attachments, detach) => {
                self.remove_attachments(id, attachments, detach, cx)
            }
            Action::PreviewAttachment(i) => self.preview_attachment(i, cx),
            Action::SaveAttachmentToServer(i) => self.save_attachment_to_server(i, cx),
            Action::CheckDelivery => self.check_delivery(cx),
            Action::TrackDelivery(envid) => self.track_delivery(envid, cx),
            Action::CopyToJmapAccount(id) => self.copy_to_jmap_account(id, cx),

            Action::OpenDraft(id) => {
                if let Some(d) = self.drafts.iter().find(|d| d.id == id).cloned() {
                    self.open_draft(d, w, cx);
                }
            }
            Action::UndoSend(id) => self.undo_send(id, w, cx),
            Action::SetComposeOptions(options) => self.save_compose_options(*options, cx),
            Action::SetAllMail(on) => self.set_all_mail(on, cx),
            Action::ForwardingService(service) => {
                if service != self.fwd_service && self.fwd_pass_login.is_some() {
                    self.drop_proton_login(cx);
                }
                self.fwd_service = service;
                self.fwd_error = None;
            }
            Action::ForwardingProtonAccount(id) => {
                if self.fwd_pass_login.as_ref().is_some_and(|p| *p != id) {
                    self.drop_proton_login(cx);
                }
                self.fwd_proton = Some(id);
                self.fwd_error = None;
            }
            Action::ConnectForwarding => self.connect_forwarding(w, cx),
            Action::ConnectFastmailAccount(id) => self.connect_fastmail_account(id, cx),
            Action::SecurityKey(action) => self.security_key_action(action, w, cx),
            Action::SetBrandAuto(on) => match self.backend.set_brand_auto(on) {
                Ok(()) => self.brand_auto = on,
                Err(e) => self.notice(format!("{e:#}"), true, cx),
            },
            Action::SetSenderPictures(source, on) => self.set_sender_source(source, on, cx),
            Action::AllowDirectoryPictures(id) => self.allow_directory_pictures(id, cx),
            Action::SetIconRoute(choice) => self.choose_icon_route(choice, w, cx),
            Action::SaveIconService => self.save_icon_service(cx),
            Action::RefreshSenderPicture(address) => self.refresh_sender_picture(address, cx),
            Action::HideSenderPicture(address, hide) => self.hide_sender_picture(address, hide, cx),
            Action::ClearSenderPictures => self.clear_sender_pictures(cx),
            Action::PassSignIn(id) => self.open_pass_sign_in(id, w, cx),
            Action::SubmitPassSignIn(id) => self.submit_pass_sign_in(id, w, cx),
            Action::RefreshAliases(id) => self.refresh_aliases(id, false, cx),
            Action::RemoveForwarding(id) => self.remove_forwarding(id, cx),
            Action::SetDeliverTo(id, to) => {
                self.edit_forwarding(&id, |f| f.deliver_to = to, cx);
            }
            Action::NewAlias(id) => {
                if self.fwd_creating.take() != Some(id.clone()) {
                    let mailbox = self
                        .forwarding
                        .iter()
                        .find(|f| f.id == id)
                        .and_then(|f| f.deliver_to.clone());
                    self.open_alias_form(id, mailbox, w, cx);
                }
            }
            Action::NewAliasFor(id, mailbox) => self.new_alias_for(id, mailbox, w, cx),
            Action::CreateAlias(id) => self.create_alias(id, cx),
            Action::DomainMenu(id) => {
                if !matches!(self.fwd_options.get(&id), Some(Ok(_))) {
                    self.load_alias_options(id, cx);
                } else {
                    let entries = self.domain_entries(&id);
                    self.open_menu_here(entries, w, cx);
                    return;
                }
            }
            Action::SetAliasDomain(suffix) => self.fwd_domain = Some(suffix),
            Action::PrefixMenu(id) => {
                let entries = self.prefix_entries(&id);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::RandomPrefix(format) => self.random_prefix(format, w, cx),
            Action::SetAliasPrefix(prefix) => {
                self.fwd_format = None;
                Self::set(&self.fwd_prefix, prefix, w, cx);
            }
            Action::EditAlias(id, alias, which) => self.edit_alias(id, alias, which, w, cx),
            Action::SaveAliasEdit => self.save_alias_edit(cx),
            Action::CancelAliasEdit => self.fwd_editing = None,
            Action::SetAliasPinned(id, alias, pinned) => {
                self.set_alias_pinned(id, alias, pinned, cx)
            }
            Action::AliasMailboxMenu(id, alias) => {
                let entries = self.alias_mailbox_entries(&id, &alias);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::ToggleAliasMailbox(id, alias, mailbox) => {
                self.toggle_alias_mailbox(id, alias, mailbox, cx)
            }
            Action::SetAliasPgp(id, alias, on) => self.set_alias_pgp(id, alias, on, cx),
            Action::ToggleReverseAliases(id, alias) => {
                self.toggle_reverse_aliases(id, alias, w, cx)
            }
            Action::LoadReverseAliases(id, alias) => self.load_reverse_aliases(id, alias, cx),
            Action::ContactMenu(id, alias, contact) => {
                let entries = self.contact_entries(&id, &alias, &contact);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::ToggleContactBlock(id, alias, contact) => {
                self.toggle_contact_block(id, alias, contact, cx)
            }
            Action::DeleteContact(id, alias, contact) => {
                self.delete_contact(id, alias, contact, cx)
            }
            Action::AddContact(id, alias) => self.add_contact(id, alias, w, cx),
            Action::AliasPage(id, page) => {
                self.fwd_pages.insert(id, page);
            }
            Action::ContactPage(page) => {
                self.fwd_contact_page = page;
                self.fwd_reverse_scroll.set_offset(point(px(0.), px(0.)));
            }
            Action::SetAliasEnabled(id, alias, on) => self.set_alias_enabled(id, alias, on, cx),
            Action::SetAliasDisplay(id, alias, display) => {
                self.edit_forwarding(
                    &id,
                    |f| {
                        if let Some(a) = f.aliases.iter_mut().find(|a| a.id == alias) {
                            a.display = display;
                        }
                    },
                    cx,
                );
            }
            Action::DeleteAlias(id, alias) => self.delete_alias(id, alias, cx),
            Action::ToggleForwarding(id) => {
                if !self.fwd_open.remove(&id) {
                    self.fwd_open.insert(id);
                }
            }
            Action::ServiceMenu(id) => {
                let entries = self.service_entries(&id);
                self.open_menu_here(entries, w, cx);
            }
            Action::SetAliasesOnly(id, on) => {
                self.edit_forwarding(&id, |f| f.aliases_only = on, cx);
            }
            Action::DeliverMenu(id) => {
                let entries = self.deliver_entries(&id);
                self.open_menu_here(entries, w, cx);
            }
            Action::AliasMenu(id, alias) => {
                let entries = self.alias_entries(&id, &alias);
                self.open_menu_here(entries, w, cx);
            }
            Action::CancelForwardingConfirm => self.fwd_confirm = None,
            Action::AddForwarding => {
                self.fwd_adding = !self.fwd_adding;
                self.fwd_error = None;
                if !self.fwd_adding && self.fwd_pass_login.is_some() {
                    self.drop_proton_login(cx);
                }
                if self.fwd_adding && !self.fwd_service.uses_proton_account() {
                    self.fwd_key.update(cx, |s, cx| s.focus(w, cx));
                }
            }
            Action::PlaceSettings(place) => self.place_settings(place, w, cx),
            Action::ClosePresets => self.presets_for = None,
            Action::Dismiss => {
                self.status.clear();
                self.undo = None;
            }
            Action::Undo => self.undo(cx),
            Action::SnoozeMenu(ids) => self.snooze_menu(ids, w, cx),
            Action::Unsnooze(account, message_id) => self.unsnooze(account, message_id, cx),
            Action::FollowUpMenu(id) => self.follow_up_menu(id, w, cx),
            Action::StopWaiting(account, message_id) => self.stop_waiting(account, message_id, cx),
            Action::OpenWaiting(id) => self.open_waiting(id, w, cx),
            Action::SearchServer => {
                // A search naming another folder (`in:sent`) looks there.
                self.search_in_named_folder(w, cx);
                self.search_server(cx);
            }
            Action::ClearServerSearch => {
                self.server_search = None;
                self.apply_filter(cx);
            }
            Action::Receipt(id, send) => self.answer_receipt(id, send, cx),
            Action::Filters(action) => self.filter_action(action, w, cx),
            Action::DismissOfflineProblems(queues) => {
                for queue in &queues {
                    let _ = self.backend.dismiss_offline_problems(queue);
                }
                cx.notify();
            }
            Action::Organize(action) => self.org_action(action, w, cx),
            Action::Control(action) => self.control_action(action, w, cx),
            Action::Toolbar(action) => self.toolbar_action(action, w, cx),
            Action::Tasks(action) => self.tasks_action(action, w, cx),
            Action::Notes(action) => self.notes_action(action, w, cx),
            Action::Everywhere(action) => self.everywhere_action(action, w, cx),
            Action::Workspaces(action) => self.workspace_action(action, w, cx),
            Action::Attachments(action) => self.library_action(action, w, cx),
            Action::Local(action) => self.local_action(action, w, cx),
            Action::Extension(action) => self.extension_action(action, w, cx),
            Action::ContactPanel(action) => self.panel_action(action, w, cx),
            Action::Crm(action) => self.crm_action(action, w, cx),
            Action::Items(action) => self.item_action(action, w, cx),
            Action::Categories(action) => self.cat_action(action, w, cx),
            Action::Summary(action) => self.summary_action(action, w, cx),
            Action::Writing(action) => self.writing_action(action, cx),
            Action::Digest(action) => self.digest_action(action, w, cx),
            Action::ReadAloud(action) => self.read_aloud_action(action, w, cx),
            Action::VoiceNote(action) => self.voice_note_action(action, cx),
            Action::Junk(action) => self.junk_action(action, cx),
            Action::Labels(action) => self.label_action(action, w, cx),
            Action::SettingsSearch(action) => self.settings_search_action(action, w, cx),
            Action::Retention(action) => self.retention_action(action, w, cx),
            Action::Storage(action) => self.storage_action(action, w, cx),
            Action::Outbox(action) => self.outbox_action(action, w, cx),
            Action::AskInbox(action) => self.ask_inbox_action(action, w, cx),
            Action::PatchSeries(action) => self.patch_series_action(action, w, cx),
            Action::OfflinePolicy(action) => self.offline_policy_action(action, w, cx),
            Action::RemoteFolders(action) => self.remote_folder_action(action, w, cx),
            Action::MailboxSharing(action) => self.mailbox_sharing_action(action, w, cx),
            Action::Tools(action) => self.tool_action(action, w, cx),
            Action::Keys(action) => self.key_action(action, cx),
            Action::Templates(action) => self.template_action(action, w, cx),
            Action::ComposeRules(action) => self.rule_action(action, w, cx),
            Action::Cloud(action) => self.cloud_action(action, w, cx),
            Action::Network(action) => self.network_action(action, w, cx),
            Action::Configuration(action) => self.config_action(action, w, cx),
            Action::Developer(action) => self.dev_action(action, w, cx),
            Action::Diagnostics(action) => self.diag_action(action, w, cx),
            Action::Dav(action) => self.dav_action(action, w, cx),
            Action::PimMove(action) => self.pim_move_action(action, cx),
            Action::MailMove(action) => self.mail_move_action(action, cx),
            Action::Certificates(action) => self.certificates_action(action, w, cx),
            Action::Migration(action) => self.migration_action(action, w, cx),
            Action::Calendar(action) => self.cal_action(action, w, cx),
            Action::FindTime(action) => self.find_time_action(action, w, cx),
            Action::Meetings(action) => self.meetings_action(action, w, cx),
            Action::PublicLinks(action) => self.public_links_action(action, w, cx),
            Action::Lock(action) => self.lock_action(action, w, cx),
            Action::Tabs(action) => self.tabs_action(action, w, cx),
            Action::Palette(action) => self.palette_action(action, w, cx),
        }
        // A dialog opened (from the palette, or by a shortcut while it
        // was open) takes the palette's place.
        if self.palette.open && self.modal.is_some() {
            self.close_palette(w, cx);
        }
        self.sync_selecting();
        self.save_tabs(cx);
        cx.notify();
    }
    /// Selection mode is "something is selected", or turned on from the
    /// list's Select button; the bulk toolbar animates in as it starts.
    fn sync_selecting(&mut self) {
        let now = !self.selection.is_empty() || self.select_mode;
        if now && !self.selecting {
            self.select_anim += 1;
        }
        self.selecting = now;
    }
    /// Opens a standard mailbox of the current account from the menu bar.
    fn go(&mut self, folder: Folder, w: &mut Window, cx: &mut Context<Self>) {
        if self.onboarding || self.modal.is_some() {
            return;
        }
        let id = self.account.clone().unwrap_or_default();
        self.handle(Action::OpenMailbox(id, folder.into()), w, cx);
    }
    fn set_sync(&mut self, id: String, sync: SyncSettings, w: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        let window = a.sync.days != sync.days;
        let events =
            (a.sync.proton_events_seconds != sync.proton_events_seconds).then(|| a.id.clone());
        let push = a.sync.proton_push != sync.proton_push;
        let subscribed = a.sync.subscribed_only != sync.subscribed_only;
        a.sync = sync;
        let account = a.clone();
        let saved = account.clone();
        // What changes with the settings follows once they're saved.
        self.write_in_order_in(
            w,
            cx,
            move |b| b.store.save_account(&saved),
            move |this, result, w, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                    return;
                }
                this.sync_settings_saved(id, account, window, events, push, subscribed, w, cx);
            },
        );
    }
    #[allow(clippy::too_many_arguments)]
    fn sync_settings_saved(
        &mut self,
        id: String,
        account: Account,
        window: bool,
        events: Option<String>,
        push: bool,
        subscribed: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let offline = account.sync.offline_days;
        // A new sync window applies at the next sync; run it now for the open account.
        if window && self.account.as_ref() == Some(&id) {
            self.open_mailbox(Some(id), self.mailbox(), w, cx);
        }
        // A wider offline range starts downloading now (or a narrower one
        // lets go of what fell out of it); any change recounts.
        if offline != OFFLINE_WHEN_OPENED || account.sync.offline_trim {
            self.download_account(account.clone(), cx);
        }
        // Proton's event watcher restarts at the new pace (or stops).
        if let Some(id) = events {
            self.backend.stop_watching(&id);
            self.watch_inboxes();
        }
        // Proton's pushes start, stop, or take this account in or out.
        if push {
            self.backend.reconcile_proton_push();
        }
        // The folder list changes with the subscriptions shown.
        if subscribed {
            self.check_inbox(account, cx);
        }
        self.refresh_counts(cx);
    }
    /// Looks up the JMAP accounts shared with `id`'s sign-in.
    fn find_shared(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if !self.shared_looking.insert(id.clone()) {
            return;
        }
        self.task(
            cx,
            move |b| b.jmap_shared(&a),
            move |this, result, cx| {
                this.shared_looking.remove(&id);
                this.jmap_shared
                    .insert(id, result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }
    /// Adds the JMAP account `jmap_id` shared with `owner`'s sign-in.
    fn add_shared(&mut self, owner: String, jmap_id: String, name: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == owner).cloned() else {
            return;
        };
        let key = format!("{owner}:{jmap_id}");
        if !self.shared_looking.insert(key.clone()) {
            return;
        }
        self.task(
            cx,
            move |b| b.add_jmap_shared(&a, &jmap_id, &name),
            move |this, result, cx| {
                this.shared_looking.remove(&key);
                match result {
                    Ok(added) => {
                        if let Some(Ok(list)) = this.jmap_shared.get_mut(&owner) {
                            list.retain(|(id, _)| *id != added.jmap_account);
                        }
                        this.accounts.push(added.clone());
                        this.sync_tree();
                        this.load_avatar(added.clone(), cx);
                        this.watch_inboxes();
                        this.notice(t!("ui-added-2", label = added.label()), false, cx);
                        this.refresh_counts(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }
    /// Whether the outgoing server being set up takes TLS from the start:
    /// as chosen, else by its port.
    fn setup_smtp_tls(&self, cx: &App) -> bool {
        let port = Self::value(&self.form[SMTP_PORT], cx)
            .trim()
            .parse()
            .unwrap_or(0);
        crate::manage::model::smtp_implicit_tls(self.smtp_tls, port)
    }
    /// Whether the address being edited's own outgoing server takes TLS
    /// from the start: as chosen, else by its port.
    fn identity_tls(&self, cx: &App) -> bool {
        let port = Self::value(&self.identity_inputs[4], cx)
            .trim()
            .parse()
            .unwrap_or(0);
        crate::manage::model::smtp_implicit_tls(
            self.identity_edit.as_ref().and_then(|e| e.tls),
            port,
        )
    }
    /// Opens the form for a new sending address of `account`, or for
    /// changing one (`id`).
    fn start_identity(
        &mut self,
        account: String,
        id: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let existing = id.as_ref().and_then(|id| {
            self.accounts
                .iter()
                .find(|a| a.id == account)?
                .identity(id)
                .cloned()
        });
        let i = existing.clone().unwrap_or_default();
        let server = i.smtp.clone().unwrap_or_default();
        let values = [
            i.email.clone(),
            i.name.clone(),
            i.reply_to.clone(),
            server.host.clone(),
            if server.port == 0 {
                "587".into()
            } else {
                server.port.to_string()
            },
            server.username.clone(),
            String::new(),
            i.auto_cc.clone(),
            i.auto_bcc.clone(),
        ];
        for (input, value) in self.identity_inputs.clone().iter().zip(values) {
            Self::set(input, value, w, cx);
        }
        self.identity_edit = Some(settings::IdentityEdit {
            account,
            id: existing.map(|i| i.id),
            tls: server.tls,
            own_server: i.smtp.is_some(),
            delegation: i.delegation,
            copy_to_mailbox: i.copy_to_mailbox,
            had_password: i.smtp.is_some(),
            saving: false,
            error: None,
        });
        let first = self.identity_inputs[0].clone();
        first.update(cx, |s, cx| s.focus(w, cx));
    }
    /// Checks and saves the sending address being edited, signing in to
    /// its own server first if it has one.
    fn save_identity(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.identity_edit.clone() else {
            return;
        };
        if edit.saving {
            return;
        }
        let value = |i: usize| Self::value(&self.identity_inputs[i], cx).trim().to_owned();
        let smtp = if edit.own_server {
            let port = match value(4).parse::<u16>() {
                Ok(p) if p > 0 => p,
                _ => {
                    self.identity_failed(t!("ui-enter-a-port-between-1-and").into(), cx);
                    return;
                }
            };
            Some(crate::manage::model::OutgoingServer {
                host: value(3),
                port,
                username: value(5),
                tls: edit.tls,
            })
        } else {
            None
        };
        let identity = crate::manage::model::Identity {
            id: edit
                .id
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            email: value(0),
            name: value(1),
            reply_to: value(2),
            auto_cc: value(7),
            auto_bcc: value(8),
            smtp,
            delegation: edit.delegation,
            copy_to_mailbox: edit.copy_to_mailbox
                && edit.delegation != crate::manage::model::Delegation::Own,
        };
        if let Err(e) = identity.validate() {
            self.identity_failed(e.to_string(), cx);
            return;
        }
        let password = Self::value(&self.identity_inputs[6], cx).to_string();
        if edit.own_server && password.is_empty() && !edit.had_password {
            self.identity_failed(t!("ui-enter-the-password-for-its-outgoing").into(), cx);
            return;
        }
        if let Some(e) = &mut self.identity_edit {
            e.saving = true;
            e.error = None;
        }
        let account = edit.account.clone();
        let password = (!password.is_empty()).then_some(password);
        // Keeping a shared mailbox's copies in its own Sent Items through
        // Microsoft Graph needs Microsoft's leave first, asked for in the
        // browser (once); Exchange Web Services needs nothing more.
        let grant = self
            .accounts
            .iter()
            .find(|a| a.id == account)
            .filter(|a| {
                identity.copy_to_mailbox
                    && crate::manage::delegation::can_copy_to_mailbox(a, &identity)
            })
            .cloned();
        self.task(
            cx,
            move |b| {
                if let Some(a) = &grant {
                    b.allow_shared_sent_copies(
                        a,
                        Arc::new(std::sync::atomic::AtomicBool::new(false)),
                    )?;
                }
                b.save_identity(&account, identity, password)
            },
            move |this, result, cx| match result {
                Ok(a) => {
                    this.identity_edit = None;
                    this.account_saved(a, cx);
                    this.notice(t!("ui-address-saved"), false, cx);
                }
                Err(e) => this.identity_failed(format!("{e:#}"), cx),
            },
        );
    }
    /// Asks Exchange for the shared mailboxes `account` may open, for
    /// Settings to offer adding.
    fn find_shared_mailboxes(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        if self
            .shared_mailboxes
            .as_ref()
            .is_some_and(|s| s.account == account && s.loading)
        {
            return;
        }
        self.shared_mailboxes = Some(settings::SharedMailboxes {
            account: account.clone(),
            loading: true,
            found: None,
        });
        self.task(
            cx,
            move |b| b.ews_shared_mailboxes(&a),
            move |this, result, cx| {
                if let Some(s) = this
                    .shared_mailboxes
                    .as_mut()
                    .filter(|s| s.account == account)
                {
                    s.loading = false;
                    s.found = Some(result.map_err(|e| format!("{e:#}")));
                }
                cx.notify();
            },
        );
    }
    fn identity_failed(&mut self, error: String, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.identity_edit {
            e.saving = false;
            e.error = Some(error);
        }
        cx.notify();
    }
    fn remove_identity(&mut self, account: String, id: String, cx: &mut Context<Self>) {
        if self
            .identity_edit
            .as_ref()
            .is_some_and(|e| e.id.as_deref() == Some(id.as_str()))
        {
            self.identity_edit = None;
        }
        self.task(
            cx,
            move |b| b.remove_identity(&account, &id),
            |this, result, cx| match result {
                Ok(a) => this.account_saved(a, cx),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }
    /// Takes an account as the backend saved it, here and in open composers.
    /// Takes the sending addresses, name, default sender and plain-text
    /// setting a check saved, keeping what else the window has changed.
    fn take_sending_addresses(&mut self, saved: Account, cx: &mut Context<Self>) {
        let Some(mut a) = self.accounts.iter().find(|x| x.id == saved.id).cloned() else {
            return;
        };
        a.name = saved.name;
        a.identities = saved.identities;
        a.default_sender = saved.default_sender;
        a.plain_text_only = saved.plain_text_only;
        self.account_saved(a, cx);
    }
    fn account_saved(&mut self, a: Account, cx: &mut Context<Self>) {
        if let Some(existing) = self.accounts.iter_mut().find(|x| x.id == a.id) {
            *existing = a;
        }
        let accounts = self.accounts.clone();
        for composer in self.composers.clone() {
            composer.update(cx, |c, cx| {
                c.set_accounts(accounts.clone());
                cx.notify();
            });
        }
        cx.notify();
    }
    /// Saves an account's nickname; an empty one goes back to its name.
    /// Changes an account's settings and saves them.
    pub(super) fn edit_account(
        &mut self,
        id: &str,
        edit: impl FnOnce(&mut Account),
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        edit(a);
        let saved = a.clone();
        self.write_in_order(
            cx,
            move |b| b.store.save_account(&saved),
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
        cx.notify();
    }
    /// Asks the account's server how much of its storage is used.
    fn load_quota(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if a.provider == Provider::Pop3 || a.incoming_host.is_empty() || self.account_blocked(id) {
            return;
        }
        let id = id.to_owned();
        self.task(
            cx,
            move |b| {
                let quota = b.quota(&a);
                // Not worth failing Storage over.
                let jmap = b.jmap_access(&a).ok().flatten();
                quota.map(|q| (q, jmap))
            },
            move |this, result, cx| {
                if let Ok((quota, jmap)) = result {
                    this.quotas.insert(id.clone(), quota);
                    if let Some(url) = jmap {
                        this.jmap_access.insert(id, url);
                    }
                    cx.notify();
                }
            },
        );
    }
    pub(super) fn set_nickname(&mut self, id: &str, nickname: &str, cx: &mut Context<Self>) {
        let nickname = nickname.trim();
        let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        if a.nickname == nickname {
            return;
        }
        a.nickname = nickname.to_owned();
        self.save_account_soon(id, cx);
        cx.notify();
    }
    /// Saves account `id` (changed here already) once typing pauses; see
    /// `account_unsaved`.
    /// Keeps what is typed in `input` in a text setting of the account the
    /// page shows (`field`), saved once typing pauses or leaves the field.
    fn account_text_field(
        input: &Entity<InputState>,
        field: fn(&mut Account) -> &mut String,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe(input, move |this, input, e, cx| match e {
            InputEvent::Change => {
                if let Some(id) = this.nickname_for.clone() {
                    let value = input.read(cx).value().trim().to_owned();
                    if let Some(a) = this.accounts.iter_mut().find(|a| a.id == id)
                        && *field(a) != value
                    {
                        *field(a) = value;
                        this.save_account_soon(&id, cx);
                    }
                }
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.save_unsaved_account(cx),
            _ => {}
        })
    }
    pub(super) fn save_account_soon(&mut self, id: &str, cx: &mut Context<Self>) {
        // Another account's change is saved before this one's starts waiting.
        if self.account_unsaved.as_deref().is_some_and(|u| u != id) {
            self.save_unsaved_account(cx);
        }
        self.account_unsaved = Some(id.to_owned());
        self.account_save_revision += 1;
        let revision = self.account_save_revision;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LOGIN_PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.account_save_revision == revision {
                    this.save_unsaved_account(cx);
                }
            });
        })
        .detach();
    }
    /// Saves the account changed as it was typed, if one waits.
    pub(super) fn save_unsaved_account(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.account_unsaved.take() else {
            return;
        };
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return;
        };
        let saved = a.clone();
        // Open composers choose senders with the account as it is now (their
        // automatic Cc and Bcc).
        if !self.composers.is_empty() {
            let accounts = self.accounts.clone();
            for composer in self.composers.clone() {
                composer.update(cx, |c, _| c.set_accounts(accounts.clone()));
            }
        }
        self.write_in_order(
            cx,
            move |b| b.store.save_account(&saved),
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
    }
    /// A sign-in field (`field`) on the account page: applied once typed
    /// (a pause, Enter or leaving the field), not on every key: each
    /// change signs the account out, and its connections would sign in
    /// again with half a name, failing until the server throttles or
    /// locks the account.
    fn sign_in_text_field(
        input: &Entity<InputState>,
        field: SignInField,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe(input, move |this, input, e, cx| match e {
            InputEvent::Change => {
                let Some(id) = this.nickname_for.clone() else {
                    return;
                };
                let value = input.read(cx).value().trim().to_owned();
                let saved = this.accounts.iter().find(|a| a.id == id);
                if saved.is_none_or(|a| field.value(a) == value) {
                    if this
                        .login_pending
                        .as_ref()
                        .is_some_and(|(_, pending, _)| *pending == field)
                    {
                        this.login_pending = None;
                    }
                    return;
                }
                // Another field's typing applies first.
                if this
                    .login_pending
                    .as_ref()
                    .is_some_and(|(_, pending, _)| *pending != field)
                {
                    this.apply_login(cx);
                }
                this.login_pending = Some((id, field, value));
                this.login_revision += 1;
                let revision = this.login_revision;
                cx.spawn(async move |this, cx| {
                    // The executor's timer, which tests can move on.
                    cx.background_executor().timer(LOGIN_PAUSE).await;
                    let _ = this.update(cx, |this, cx| {
                        if this.login_revision == revision {
                            this.apply_login(cx);
                        }
                    });
                })
                .detach();
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.apply_login(cx),
            _ => {}
        })
    }
    /// Applies a sign-in field being typed (see `login_pending`): saves it
    /// and signs the account's connections out, so the next sign in with it.
    fn apply_login(&mut self, cx: &mut Context<Self>) {
        let Some((id, field, value)) = self.login_pending.take() else {
            return;
        };
        if self
            .accounts
            .iter()
            .any(|a| a.id == id && field.value(a) != value)
        {
            self.edit_account(&id, |a| *field.value_mut(a) = value, cx);
            self.backend.reconnect_later(&id);
        }
    }
    /// Shows the open account page's nickname in its field, also after it
    /// was changed elsewhere, unless the field is being typed in.
    pub(super) fn sync_nickname_input(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let shown = match &self.page {
            Page::Account(id) => self.accounts.iter().find(|a| &a.id == id),
            _ => None,
        };
        let shown = shown.map(|a| {
            (
                a.id.clone(),
                [
                    a.nickname.clone(),
                    a.username.clone(),
                    a.reply_to.clone(),
                    a.auto_cc.clone(),
                    a.auto_bcc.clone(),
                    a.act_as.clone(),
                ],
            )
        });
        // Leaving the page, or another account's: a name being typed for
        // the one shown before applies now.
        if self.login_pending.as_ref().map(|(id, _, _)| id) != shown.as_ref().map(|(id, _)| id) {
            self.apply_login(cx);
        }
        // As a nickname or Reply-To being typed for it.
        if self.account_unsaved.as_ref() != shown.as_ref().map(|(id, _)| id) {
            self.save_unsaved_account(cx);
        }
        let Some((id, mut values)) = shown else {
            self.nickname_for = None;
            return;
        };
        let same = self.nickname_for.as_ref() == Some(&id);
        // What is being typed stays in its field until it applies.
        if same && let Some((_, field, typed)) = &self.login_pending {
            values[field.shown_at()] = typed.clone();
        }
        if !same {
            self.nickname_for = Some(id.clone());
            self.load_quota(&id, cx);
            self.load_account_extras(&id, cx);
        }
        self.populate_filter_inputs(&id, w, cx);
        let inputs = [
            self.nickname_input.clone(),
            self.login_input.clone(),
            self.reply_to_input.clone(),
            self.auto_cc_input.clone(),
            self.auto_bcc_input.clone(),
            self.act_as_input.clone(),
        ];
        for (input, value) in inputs.iter().zip(values) {
            let current = Self::value(input, cx);
            let typing = input.read(cx).focus_handle(cx).is_focused(w);
            if !same || (current.trim() != value && !typing) {
                Self::set(input, value, w, cx);
            }
        }
    }
    fn close_search(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Search All Mail on This Computer's results go with their search.
        if self.local_results.is_some() {
            self.org_action(organize::OrgAction::CloseLocalResults, w, cx);
            self.focus.focus(w, cx);
            return;
        }
        self.search_open = false;
        // A search kept on the server, shown in the search bar, goes with it.
        if self
            .server_search
            .as_ref()
            .is_some_and(|s| s.filter.is_some())
        {
            self.server_search = None;
            self.filter(cx);
        }
        if !Self::value(&self.search, cx).is_empty() {
            Self::set(&self.search, "", w, cx);
            self.filter(cx);
        }
        self.focus.focus(w, cx);
    }

    fn button(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &str,
        action: Action,
        primary: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let kind = if primary {
            ButtonKind::Primary
        } else {
            ButtonKind::Plain
        };
        self.button_of(id, label, icon, action, kind, cx)
    }
    /// The knob's slide for switch `id`, while it is the one just flipped.
    fn switch_slide(&self, id: &str) -> Option<u64> {
        (self.switch_id.as_deref() == Some(id)
            && self
                .switch_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(300)))
        .then_some(self.switch_anim)
    }
    /// Marks switch `id` as just flipped, so its knob slides.
    fn flip_switch(&mut self, id: SharedString) {
        self.switch_id = Some(id);
        self.switch_anim += 1;
        self.switch_at = Some(std::time::Instant::now());
    }
    /// `action`, once a `Modal::Confirm` with `title`, `body` and a
    /// `label`led button is confirmed.
    fn ask(title: &str, body: String, label: &str, action: Action) -> Action {
        Action::Ask(Confirm {
            title: title.to_owned(),
            body,
            label: label.to_owned(),
            action: Rc::new(action),
        })
    }
    /// A name for a question, or the "(No title)" shown for none.
    fn named(name: &str) -> String {
        let name = name.trim();
        if name.is_empty() {
            t!("calendar-no-title").to_owned()
        } else {
            name.to_owned()
        }
    }
    /// A button that confirms something which can't be undone: filled with
    /// the danger color, hovering in it too (a primary button recolored
    /// red took the accent color under the pointer).
    fn danger_button(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &str,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        self.button_of(id, label, icon, action, ButtonKind::Danger, cx)
    }
    fn button_of(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &str,
        action: Action,
        kind: ButtonKind,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let primary = kind != ButtonKind::Plain;
        let (fill, fill_hover, on_fill) = match kind {
            ButtonKind::Plain => (c.surface, c.raised, c.muted),
            ButtonKind::Primary => (c.accent, c.accent_hover, c.on_accent),
            ButtonKind::Danger => (c.danger, c.danger, c.on_status),
        };
        let icon_color = if primary {
            on_fill
        } else if matches!(&action, Action::Star(id) if self.messages.entry_of(id).is_some_and(|m| m.starred()))
        {
            c.accent
        } else {
            c.muted
        };
        settings_search::heard(label);
        // The text a Settings search result found.
        let marked = self.marks_text(label);
        let tooltip = keys(label.trim_start_matches('@'));
        let shortcut = spoken_keys(label);
        let name = spoken(label);
        let label = label.to_string();
        let id = id.into();
        let selector = id.to_string();
        let label_selector = format!("{selector}-label");
        let el = div()
            .id(id)
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(name)
            .when_some(shortcut, |d, k| d.aria_keyshortcuts(k))
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(px(if self.mobile.on { mobile::TOUCH } else { 36. }))
            .px_3()
            .rounded(px(if self.mobile.on {
                radius_lg()
            } else {
                radius_md()
            }))
            .cursor_pointer()
            .text_size(px(if self.mobile.on { 15. } else { 13. }))
            .font_weight(FontWeight::MEDIUM)
            .when_some(marked, |d, reveal| {
                d.relative()
                    .border_2()
                    .border_color(rgb(c.accent))
                    .when(reveal, |d| d.child(self.settings_mark_anchor()))
            })
            .bg(rgb(fill))
            .text_color(rgb(on_fill))
            .hover(move |s| {
                let s = s.bg(rgb(fill_hover));
                if kind == ButtonKind::Danger {
                    s.opacity(0.9)
                } else {
                    s
                }
            })
            .active(|s| s.opacity(0.75))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)));
        let el = if icon.is_empty() {
            el
        } else {
            el.child(icon_el(icon, 16., icon_color))
        };
        if label.starts_with('@') {
            el.w(px(if self.mobile.on { mobile::TOUCH } else { 34. }))
                .px_0()
                .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
        } else {
            // An address (an account's, say) is cut to fit rather than
            // pushing past what holds the button; its whole text is a
            // tooltip away.
            let address = has_address(&label);
            el.max_w_full()
                .child(one_line(label.clone()).debug_selector(move || label_selector))
                .when(address, |d| {
                    d.tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                })
        }
    }
    fn topbar(&self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let small =
            |el: Stateful<Div>| window::no_drag(el.h(px(28.)).w(px(28.)).rounded(px(radius_sm())));
        let bar = div()
            .id("topbar")
            .flex()
            .items_center()
            .h(px(TITLEBAR_HEIGHT))
            .flex_shrink_0()
            // Room for the macOS window buttons; on Linux the window controls
            // are appended by `client_titlebar`.
            .map(|bar| window::with_button_room(bar, 12., 12.))
            .border_b_1()
            .border_color(rgb(c.border))
            .gap_1()
            .on_click(window::on_titlebar_double_click)
            .child(img("brand/picacho.svg").w(px(20.)).h(px(17.)))
            .child(
                div()
                    .ml_1()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Picacho"),
            )
            .child(self.tab_strip(cx))
            .child(small(self.button(
                "theme",
                t!("ui-switch-appearance"),
                if self.dark { "sun" } else { "moon" },
                Action::Theme,
                false,
                cx,
            )))
            .child(small(self.button(
                "about",
                t!("ui-about-picacho"),
                "info",
                Action::About,
                false,
                cx,
            )))
            .child(small(self.button(
                "accounts",
                &shortcuts::tip("@Settings", "settings", cx),
                "settings",
                Action::Settings,
                false,
                cx,
            )))
            .when(window::is_client_decorated(w), |bar| {
                bar.child(div().w(px(1.)).h(px(18.)).mx_1().bg(rgb(c.border)))
            });
        let close = self.close_listener(cx);
        window::client_titlebar(bar, c, true, close, w, cx)
    }
    /// The close control of a client-decorated title bar: the same rules as
    /// the compositor's close request, so a message that is sending is never
    /// interrupted and the draft is kept.
    fn close_listener(
        &self,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(|this, _: &ClickEvent, w, cx| {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            if this.ask_to_close(w, cx) {
                w.remove_window();
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            if this.sending {
                this.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
            } else {
                this.persist_draft(cx);
                w.remove_window();
            }
        })
    }
    fn unread_for(&self, account: &str, mailbox: &Mailbox) -> usize {
        // Starred and All Mail show no count: their mail is counted where it is.
        if mailbox.folder().is_virtual() {
            return 0;
        }
        self.unread
            .get(&(account.to_owned(), mailbox.key()))
            .copied()
            .unwrap_or_default()
    }
    fn nav_row(
        &self,
        account: &str,
        mailbox: Mailbox,
        label: String,
        icon: &'static str,
        indent: f32,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let active = self.account.as_deref() == Some(account)
            && self.mailbox() == mailbox
            && !self.subs_open
            && !self.summary_open
            && !self.waiting_open;
        let count = self.unread_for(account, &mailbox);
        let entries = self.mailbox_entries(account, mailbox.clone());
        let action = Action::OpenMailbox(account.to_owned(), mailbox.clone());
        let tab_target = (account.to_owned(), mailbox.clone());
        let middle_target = tab_target.clone();
        let selector = format!("nav-{account}-{}", mailbox.key());
        // A server folder is renamed in place, as top folders are.
        let rename = match &mailbox {
            Mailbox::Remote(name) => Some(FolderEdit::Rename(name.clone())),
            Mailbox::Standard(_) => None,
        };
        let editing = rename
            .as_ref()
            .is_some_and(|edit| self.editing_folder(account, edit));
        let saving = rename.as_ref().and_then(|edit| {
            self.folder_saving
                .as_ref()
                .filter(|(a, e, _)| a == account && e == edit)
                .map(|(_, _, name)| name.clone())
        });
        let label_text = label.clone();
        let label_el = if editing {
            self.rename_field()
        } else {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(c.ts(13.))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .when(saving.is_some(), |d| d.opacity(0.6))
                .child(saving.unwrap_or(label))
                .into_any_element()
        };
        let renamable =
            matches!(&mailbox, Mailbox::Remote(name) if self.folder_deletable(account, name));
        let double = match &mailbox {
            Mailbox::Remote(name) if renamable => {
                Some(Action::RenameRemoteFolder(account.to_owned(), name.clone()))
            }
            _ => None,
        };
        let spoken_nav = match count {
            0 => label_text.clone(),
            1 => t!("ui-1-unread", label_text = label_text),
            n => t!("ui-unread-2", label_text = label_text, n = n),
        };
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(|| selector)
            .role(Role::TreeItem)
            .aria_label(spoken_nav)
            .aria_selected(active)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .h(px(30.))
            .pl(px(if self.sidebar_collapsed { 10. } else { 30. } + indent))
            .pr_2()
            .rounded(px(radius_sm()))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(c.soft)))
            .hover(move |s| s.bg(rgb(if active { c.soft } else { c.surface })))
            .text_color(rgb(if active { c.text } else { c.muted }))
            .child(icon_el(icon, 16., if active { c.accent } else { c.muted }))
            .child(label_el)
            .when(count > 0, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(if active { c.accent } else { c.muted }))
                        .child(fmt_count(count)),
                )
            })
            // Messages dragged from the list move here.
            .drag_over::<organize::MailDrag>(move |s, _, _, _| {
                s.bg(rgb(c.soft)).text_color(rgb(c.accent))
            })
            .on_drop({
                let account = account.to_owned();
                let mailbox = mailbox.clone();
                cx.listener(move |this, d: &organize::MailDrag, _, cx| {
                    this.drop_mail(&account, &mailbox, d, cx)
                })
            })
            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                if editing {
                    return;
                }
                // Double-clicking a server folder renames it, as with top folders.
                match &double {
                    Some(rename) if e.click_count() >= 2 => this.handle(rename.clone(), w, cx),
                    // ⌘/Ctrl-click opens it in a new tab, as in a browser.
                    _ if e.modifiers().secondary(cx) && !this.mobile.on => {
                        let target = Some(tab_target.clone());
                        this.handle(Action::Tabs(tabs::TabAction::New(target)), w, cx)
                    }
                    _ => this.handle(action.clone(), w, cx),
                }
            }))
            // So does the middle button.
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(move |this, _, w, cx| {
                    if !editing && !this.mobile.on {
                        let target = Some(middle_target.clone());
                        this.handle(Action::Tabs(tabs::TabAction::New(target)), w, cx)
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    this.open_menu(e.position, entries.clone(), cx)
                }),
            )
    }
    fn sidebar_tree(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let list = div()
            .id("sidebar-accounts")
            .track_scroll(&self.sidebar_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px_2()
            .pb_2();
        let mut list = self.tree_list(list, &self.sidebar_scroll, cx);
        list = list.children(self.workspace_switcher(cx));
        // Favorite folders first, above the accounts.
        list = list.children(self.favorites_sidebar(cx));
        let row = Cell::new(0);
        if self.shows_all_mail()
            && let Some(el) = self.view_block(ALL_MAIL, 0, &row, false, cx)
        {
            list = list.child(el);
        }
        let tree = self.shown_tree();
        for el in self.sidebar_nodes(&tree, 0, &row, cx) {
            list = list.child(el);
        }
        #[cfg(feature = "sample-data")]
        if self.accounts.is_empty() {
            for folder in Folder::ALL {
                list = list.child(self.nav_row(
                    "",
                    folder.into(),
                    folder.label().into(),
                    folder_icon(folder),
                    0.,
                    cx,
                ));
            }
        }
        list = list.child(
            div()
                .id("sidebar-add-account")
                .mt_2()
                .h(px(30.))
                .px_2()
                .rounded(px(radius_sm()))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .hover(move |s| s.bg(rgb(c.surface)).text_color(rgb(c.text)))
                .child(div().size(px(12.)))
                .child(
                    div()
                        .size(px(22.))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(c.border))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el("plus", 12., c.muted)),
                )
                .child(t!("ui-add"))
                .tooltip(|w, cx| {
                    Tooltip::new(t!("ui-add-an-account-folder-or-separator")).build(w, cx)
                })
                .on_click(cx.listener(|this, _, w, cx| this.handle(Action::AddMenu, w, cx))),
        );
        list = list.child(self.app_view_links(false, cx));
        list = list.children(self.control_sidebar(cx));
        list = list.children(self.saved_searches_sidebar(cx));
        list = list.child(self.tree_end("sidebar-end", cx));
        div()
            .flex_1()
            .min_h_0()
            .w(px(self.sidebar_width))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        self.button(
                            "compose",
                            t!("ui-compose"),
                            "compose",
                            Action::Compose,
                            true,
                            cx,
                        )
                        .flex_1()
                        .min_w_0()
                        .h(px(38.))
                        .rounded(px(radius_md())),
                    )
                    .child(
                        self.sidebar_toggle(false, cx)
                            .size(px(38.))
                            .rounded(px(radius_md())),
                    ),
            )
            .child(panes::scroll_frame(list, &self.sidebar_scroll))
    }
    fn rail_button(
        &self,
        id: String,
        tooltip: String,
        child: AnyElement,
        active: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(SharedString::from(id))
            .size(px(36.))
            .flex_shrink_0()
            .rounded(px(radius_md()))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(c.soft)))
            .hover(move |s| s.bg(rgb(if active { c.soft } else { c.surface })))
            .child(child)
            .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }
    fn sidebar_rail(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let rail = div()
            .id("sidebar-rail")
            .track_scroll(&self.rail_scroll)
            .flex_1()
            .min_h_0()
            .w(px(SIDEBAR_RAIL))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .pt_3()
            .when(!self.compact.get(), |d| {
                d.child(
                    self.sidebar_toggle(true, cx)
                        .size(px(36.))
                        .rounded(px(radius_md())),
                )
            })
            .child(
                self.button(
                    "compose",
                    &shortcuts::tip(t!("ui-new-message-2"), "new-message", cx),
                    "compose",
                    Action::Compose,
                    true,
                    cx,
                )
                .size(px(36.))
                .rounded(px(radius_md())),
            )
            .child(div().h(px(1.)).w(px(28.)).my_1().bg(rgb(c.border)));
        let mut rail = self.tree_list(rail, &self.rail_scroll, cx);
        rail = rail.children(self.workspace_rail(cx));
        // Favorite folders first, as in the open sidebar.
        rail = rail.children(self.favorites_rail(cx));
        let row = Cell::new(0);
        if self.shows_all_mail()
            && let Some(el) = self.rail_view(ALL_MAIL, &row, false, cx)
        {
            rail = rail.child(el);
        }
        let tree = self.shown_tree();
        for el in self.rail_nodes(&tree, &row, cx) {
            rail = rail.child(el);
        }
        rail = rail.child(self.app_view_links(true, cx));
        panes::scroll_frame(
            rail.child(
                self.rail_button(
                    "rail-add-account".into(),
                    t!("ui-add-an-account-folder-or-separator").into(),
                    icon_el("plus", 16., c.muted).into_any_element(),
                    false,
                    Action::AddMenu,
                    cx,
                )
                .mt(px(4.)),
            )
            .child(self.tree_end("rail-end", cx)),
            &self.rail_scroll,
        )
        .w(px(SIDEBAR_RAIL))
    }
    fn download_status(&self, collapsed: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let d = &self.download;
        if d.total == 0 {
            return div().into_any_element();
        }
        let done = d.total - d.missing;
        let progress = done as f32 / d.total as f32;
        if collapsed {
            let tooltip = if d.missing == 0 {
                t!(
                    "ui-all-messages-downloaded",
                    shown = fmt_count(d.total),
                    count = d.total
                )
            } else {
                t!(
                    "ui-of-downloaded-left",
                    done = fmt_count(done),
                    total = fmt_count(d.total),
                    left = fmt_count(d.missing)
                )
            };
            let inner = if d.missing == 0 {
                icon_el("check", 12., c.accent).into_any_element()
            } else {
                div()
                    .text_size(c.ts(9.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(format!("{}", (progress * 100.).floor() as u32))
                    .into_any_element()
            };
            return div()
                .id("download-ring")
                .debug_selector(|| "download-ring".into())
                .flex_shrink_0()
                .w(px(SIDEBAR_RAIL))
                .h(px(56.))
                .flex()
                .items_center()
                .justify_center()
                .border_t_1()
                .border_color(rgb(c.border))
                .child(
                    div()
                        .relative()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ring(progress, c.border, c.accent).absolute().inset_0())
                        .child(inner),
                )
                .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
                .when(d.paused, |el| {
                    el.cursor_pointer().on_click(
                        cx.listener(|this, _, w, cx| this.handle(Action::Download, w, cx)),
                    )
                })
                .into_any_element();
        }
        let mut panel = div()
            .id("download-status")
            .flex_shrink_0()
            .w(px(self.sidebar_width))
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap(px(6.))
            .border_t_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted));
        if d.missing == 0 {
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("check", 12., c.accent))
                    .child(t!(
                        "ui-messages-downloaded",
                        shown = fmt_count(d.total),
                        count = d.total
                    )),
            );
            return panel.into_any_element();
        }
        panel = panel
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(c.text))
                            .child(if d.active {
                                t!("ui-downloading")
                            } else if d.paused {
                                t!("ui-download-paused")
                            } else {
                                t!("ui-waiting-to-download")
                            }),
                    )
                    .child(format!("{} / {}", fmt_count(done), fmt_count(d.total))),
            )
            .child(
                div()
                    .h(px(4.))
                    .w_full()
                    .rounded_full()
                    .bg(rgb(c.border))
                    .child(
                        div()
                            .h_full()
                            .w(relative(progress.max(0.02)))
                            .rounded_full()
                            .bg(rgb(c.accent)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .child(div().flex_1().min_w_0().child(t!(
                        "ui-not-downloaded",
                        shown = fmt_count(d.missing),
                        count = d.missing
                    )))
                    .when(d.paused, |row| {
                        row.child(self.link(
                            "download-resume",
                            t!("ui-resume"),
                            Action::Download,
                            cx,
                        ))
                    }),
            );
        panel.into_any_element()
    }
    fn message_list(
        &self,
        single: bool,
        corners: Corners<Pixels>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let c = self.colors();
        let entity = cx.entity();
        let count = self.visible.len();
        div()
            .flex()
            .flex_col()
            .id("message-list")
            .role(Role::List)
            .aria_label(t!("ui-messages"))
            .debug_selector(|| "message-list".into())
            .flex_1()
            .min_w(px(if single { 0. } else { LIST_MIN }))
            .when(single, |d| d.w_full())
            .min_h_0()
            .h_full()
            .bg(rgb(c.surface))
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .border_r_1()
            .border_color(rgb(c.border))
            .child(self.list_header(count, cx))
            .child(if self.shows_table() {
                self.message_table(count, cx)
            } else if count == 0 {
                self.empty_list(cx)
            } else {
                uniform_list("message-list", count, move |range, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.want_rows(range.clone(), cx);
                        range
                            .map(|i| this.message_row(this.visible[i], cx))
                            .collect::<Vec<_>>()
                    })
                })
                .track_scroll(&self.list_scroll)
                .flex_1()
                .min_h_0()
                .map(|list| panes::scroll_frame(list, &self.list_scroll))
                .into_any_element()
            })
            .when_some(self.catalog_progress(), |d, progress| {
                d.child(
                    div()
                        .id("catalog-progress")
                        .debug_selector(|| "catalog-progress".into())
                        .h(px(34.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .border_t_1()
                        .border_color(rgb(c.border))
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(spinner(12., c.muted))
                        .child(if progress.total == 0 {
                            t!("ui-listing-mail").to_owned()
                        } else {
                            t!(
                                "ui-listing-mail-of",
                                listed = fmt_count(progress.cataloged),
                                total = fmt_count(progress.total)
                            )
                        }),
                )
            })
    }
    /// Accounts the open mailbox is still being fetched from: a sync, a
    /// sign-in retry or a listing in flight. A view (All Accounts, an alias)
    /// lists several accounts, each fetched on its own.
    fn fetching_accounts(&self) -> Vec<&Account> {
        if self.account.is_none() || self.folder == Folder::Drafts {
            return vec![];
        }
        let key = self.mailbox().key();
        self.accounts
            .iter()
            .filter(|a| self.shows(&a.id))
            .filter(|a| {
                self.retrying.contains(&a.id)
                    || self.sync_requests.contains(&(a.id.clone(), key.clone()))
                    || self.cataloging.contains(&(a.id.clone(), key.clone()))
            })
            .collect()
    }
    /// Whether the open mailbox may still get mail: its cache is being read
    /// or one of its accounts is being fetched.
    fn mailbox_loading(&self) -> bool {
        self.syncing || self.cache_loading || !self.fetching_accounts().is_empty()
    }
    /// Whether the open mailbox is being synced with a server right now.
    /// Listing a large mailbox in the background has its own progress bar
    /// and leaves Refresh available.
    fn checking_server(&self) -> bool {
        if self.syncing || self.manual_refresh.iter().any(|(id, _)| self.shows(id)) {
            return true;
        }
        if self.account.is_none() || self.folder == Folder::Drafts {
            return false;
        }
        let key = self.mailbox().key();
        self.sync_requests
            .iter()
            .any(|(id, k)| k == &key && self.shows(id))
    }
    /// Shown accounts whose last fetch of the open mailbox failed, or that
    /// can't sign in.
    fn unreachable_accounts(&self) -> Vec<&Account> {
        if self.account.is_none() || self.folder == Folder::Drafts {
            return vec![];
        }
        let source = IssueSource::Sync(self.mailbox().key());
        self.accounts
            .iter()
            .filter(|a| self.shows(&a.id))
            .filter(|a| {
                self.account_blocked(&a.id)
                    || self
                        .account_issues
                        .get(&a.id)
                        .is_some_and(|issues| issues.contains_key(&source))
            })
            .collect()
    }
    /// What an empty list says: an icon (or a spinner), a title, and a
    /// line explaining it.
    fn empty_list(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let searching = !Self::value(&self.search, cx).trim().is_empty();
        let loading = self.mailbox_loading();
        let fetching = self.fetching_accounts();
        let shown = self.accounts.iter().filter(|a| self.shows(&a.id)).count();
        let names = |list: &[&Account]| match list {
            [] => String::new(),
            [one] => one.label().to_owned(),
            [first, second] => t!("ui-and", label = first.label(), label2 = second.label()),
            [first, rest @ ..] => t!("ui-and-more", label = first.label(), count = rest.len()),
        };
        let unreachable = if loading {
            vec![]
        } else {
            self.unreachable_accounts()
        };
        let (icon, title, detail): (Option<&str>, String, Option<String>) = if searching {
            if loading {
                (
                    Some("search"),
                    t!("ui-no-results-yet").into(),
                    Some(t!("ui-still-fetching-mail-more-may-match").into()),
                )
            } else {
                (Some("search"), t!("ui-no-results").into(), None)
            }
        } else if self.waiting_open
            && !self.cache_loading
            && self
                .account
                .as_deref()
                .is_some_and(|id| self.waiting_counts(id).0 == 0)
        {
            (
                Some("waiting"),
                t!("ui-nothing-waiting-for-a-reply").into(),
                Some(t!("ui-nothing-waiting-for-a-reply-detail").into()),
            )
        } else if loading {
            let detail = if self.cache_loading && fetching.is_empty() {
                t!("ui-reading-mail-saved-on-this-computer").to_owned()
            } else if let Some(p) = self.catalog_progress().filter(|p| p.total > 0) {
                t!(
                    "ui-listed-of-messages",
                    listed = fmt_count(p.cataloged),
                    total = fmt_count(p.total),
                    count = p.total
                )
            } else if shown > 1 && !fetching.is_empty() {
                t!(
                    "ui-checking-of-accounts",
                    count = fetching.len(),
                    shown = shown,
                    accounts = names(&fetching)
                )
            } else if !fetching.is_empty() {
                t!("ui-checking-for-mail", accounts = names(&fetching))
            } else {
                t!("ui-checking-the-server-for-mail").to_owned()
            };
            (None, t!("ui-fetching-mail").into(), Some(detail))
        } else if !unreachable.is_empty() && !self.quick.criteria.active() {
            (
                Some("warning"),
                t!("ui-couldnt-fetch-mail").into(),
                Some(t!(
                    "ui-couldnt-be-reached-refresh-to-try",
                    accounts = names(&unreachable)
                )),
            )
        } else if self.quick.criteria.active() {
            (Some("filter"), t!("ui-no-matching-mail").into(), None)
        } else if self.shows_categories() && !self.messages.is_empty() {
            // The inbox has mail, in other tabs.
            let (icon, title, detail) = self.empty_tab();
            (Some(icon), title, detail)
        } else if self.folder == Folder::Drafts {
            (Some("compose"), t!("ui-no-drafts").into(), None)
        } else {
            (
                Some(folder_icon(self.folder)),
                t!("ui-no-mail-here").into(),
                None,
            )
        };
        let failed = icon == Some("warning");
        // Nothing passes the Quick Filter: a way to see the mail again.
        let unfilter = icon == Some("filter") && self.quick.criteria.active();
        div()
            .id("empty-list")
            .debug_selector(|| "empty-list".into())
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_8()
            .text_size(c.ts(13.))
            .text_color(rgb(c.muted))
            .child(match icon {
                None => spinner(20., c.accent).into_any_element(),
                Some(icon) => icon_el(icon, 28., c.border).into_any_element(),
            })
            .child(
                div()
                    .id("empty-list-title")
                    .debug_selector(|| "empty-list-title".into())
                    .text_color(rgb(if loading { c.text } else { c.muted }))
                    .font_weight(if loading {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(title),
            )
            .when_some(detail, |d, detail| {
                d.child(
                    div()
                        .id("empty-list-detail")
                        .debug_selector(|| "empty-list-detail".into())
                        .max_w(px(280.))
                        .text_center()
                        .text_size(c.ts(12.))
                        .child(detail),
                )
            })
            .when(failed, |d| {
                d.child(
                    self.button(
                        "empty-list-retry",
                        t!("ui-refresh"),
                        "refresh",
                        Action::Refresh,
                        false,
                        cx,
                    )
                    .h(px(30.))
                    .mt_1(),
                )
            })
            .when(unfilter, |d| {
                d.child(
                    self.button(
                        "empty-list-clear-filters",
                        t!("quick-filter-clear-filters"),
                        "close",
                        Action::QuickFilter(quick_filter::QuickAction::Clear),
                        false,
                        cx,
                    )
                    .h(px(30.))
                    .mt_1(),
                )
            })
            .into_any_element()
    }
    /// Unread messages in the open mailbox: exact from the loaded list when it
    /// holds the whole mailbox, otherwise from the cache's counts.
    fn mailbox_unread(&self) -> usize {
        if self.folder == Folder::Drafts {
            return 0;
        }
        let loaded = self.loaded_unread;
        match &self.account {
            Some(id) if !self.folder.is_virtual() => {
                self.unread_for(id, &self.mailbox()).max(loaded)
            }
            _ => loaded,
        }
    }
    fn list_header(&self, _count: usize, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let small = |el: Stateful<Div>| el.h(px(28.)).w(px(28.)).rounded(px(radius_sm()));
        let anchor = self.filter_anchor.clone();
        let filtered = self.quick.criteria.active() || !self.list_sort.is_default();
        let unread = self.mailbox_unread();
        let mut header = div()
            .px_3()
            .py(px(8.))
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(32.))
                    .gap_1()
                    .pl_1()
                    // The title and its chips take what the buttons leave, shrinking
                    // (and clipped) rather than pushing them out of the list.
                    .child(
                        div()
                            .id("list-title")
                            .debug_selector(|| "list-title".into())
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(match self.local_results_title(cx) {
                                Some(title) => title,
                                None => div()
                                    .min_w(px(36.))
                                    .truncate()
                                    .text_size(c.ts(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.mailbox_label())
                                    .into_any_element(),
                            })
                            .when(unread > 0 && self.local_results.is_none(), |d| {
                                d.child(
                                    div()
                                        .id("unread-count")
                                        .flex_shrink_0()
                                        .ml_1()
                                        .px(px(7.))
                                        .h(px(18.))
                                        .flex()
                                        .items_center()
                                        .rounded_full()
                                        .bg(rgb(c.soft))
                                        .text_color(rgb(c.accent))
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(fmt_count(unread))
                                        .tooltip(move |w, cx| {
                                            Tooltip::new(t!(
                                                "ui-unread-3",
                                                shown = fmt_count(unread),
                                                count = unread
                                            ))
                                            .build(w, cx)
                                        }),
                                )
                            })
                            .when_some(self.quick_chip_label(), |d, label| {
                                d.child(
                                    div()
                                        .id("filter-chip")
                                        .debug_selector(|| "filter-chip".into())
                                        // Narrowed down to its ×, never over the buttons.
                                        .min_w(px(30.))
                                        .ml_1()
                                        .px_2()
                                        .h(px(20.))
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .rounded_full()
                                        .border_1()
                                        .border_color(rgb(c.border))
                                        .text_color(rgb(c.muted))
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .cursor_pointer()
                                        .max_w(px(160.))
                                        .child(div().min_w_0().truncate().child(label))
                                        .child(icon_el("close", 10., c.muted))
                                        .tooltip(|w, cx| {
                                            Tooltip::new(t!("ui-clear-filter")).build(w, cx)
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(Action::SetFilter(Filter::All), w, cx)
                                        })),
                                )
                            })
                            // Sorted other than newest first: says how, and a
                            // click puts it back.
                            .when(!self.list_sort.is_default(), |d| {
                                let sort = self.list_sort;
                                let label = if sort.field == list_sort::SortField::Date {
                                    sort.direction_label()
                                } else {
                                    sort.field.label()
                                };
                                // Said where the server's order is shown.
                                let tip: SharedString = if self.server_ordered() {
                                    t!(
                                        "list-sort-sorted-by-the-server",
                                        field = sort.field.label(),
                                        direction = sort.direction_label()
                                    )
                                } else {
                                    t!(
                                        "list-sort-sorted-by",
                                        field = sort.field.label(),
                                        direction = sort.direction_label()
                                    )
                                }
                                .into();
                                d.child(
                                    div()
                                        .id("sort-chip")
                                        .debug_selector(|| "sort-chip".into())
                                        .min_w(px(30.))
                                        .max_w(px(160.))
                                        .ml_1()
                                        .px_2()
                                        .h(px(20.))
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .rounded_full()
                                        .border_1()
                                        .border_color(rgb(c.border))
                                        .text_color(rgb(c.muted))
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .cursor_pointer()
                                        .child(div().min_w_0().truncate().child(label))
                                        .child(icon_el("close", 10., c.muted))
                                        .tooltip(move |w, cx| {
                                            Tooltip::new(tip.clone()).build(w, cx)
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(
                                                Action::SortList(list_sort::ListSort::default()),
                                                w,
                                                cx,
                                            )
                                        })),
                                )
                            }),
                    )
                    .child(
                        small(self.button(
                            "search-toggle",
                            &shortcuts::tip("@Search", "find-in-message", cx),
                            "search",
                            if self.search_open {
                                Action::CloseSearch
                            } else {
                                Action::OpenSearch
                            },
                            false,
                            cx,
                        ))
                        .when(self.search_open, |d| d.bg(rgb(c.soft))),
                    )
                    .when(self.folder != Folder::Drafts, |d| {
                        d.child(
                            small(self.button(
                                "select-toggle",
                                &if self.selecting {
                                    shortcuts::tip(t!("ui-done-selecting"), "close", cx)
                                } else {
                                    shortcuts::tip_then(
                                        t!("ui-select-messages"),
                                        "select-all",
                                        |keys| t!("ui-key-selects-all", keys = keys),
                                        cx,
                                    )
                                },
                                "select",
                                Action::ToggleSelectMode,
                                false,
                                cx,
                            ))
                            .when(self.selecting, |d| d.bg(rgb(c.soft))),
                        )
                    })
                    .child(
                        small(self.button(
                            "quick-filter-toggle",
                            // `@`: icon only, the name in its tooltip.
                            &shortcuts::tip(
                                &format!("@{}", t!("quick-filter-quick-filter")),
                                "quick-filter",
                                cx,
                            ),
                            "list-filter",
                            Action::QuickFilter(quick_filter::QuickAction::ToggleBar),
                            false,
                            cx,
                        ))
                        .when(self.quick.shown, |d| d.bg(rgb(c.soft))),
                    )
                    .child(
                        small(self.button(
                            "filter",
                            t!("ui-filter-and-sort"),
                            "filter",
                            Action::FilterMenu,
                            false,
                            cx,
                        ))
                        .relative()
                        .when(filtered, |d| d.bg(rgb(c.soft)))
                        .child(
                            canvas(move |bounds, _, _| anchor.set(bounds), |_, _, _, _| {})
                                .absolute()
                                .size_full(),
                        ),
                    )
                    .child(if self.checking_server() {
                        div()
                            .size(px(28.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(spinner(15., c.accent))
                            .into_any_element()
                    } else {
                        small(self.button(
                            "refresh",
                            &shortcuts::tip("@Refresh", "refresh", cx),
                            "refresh",
                            Action::Refresh,
                            false,
                            cx,
                        ))
                        .into_any_element()
                    }),
            );
        header = header.children(self.category_tabs(cx));
        header = header.children(self.lens_bar(cx));
        header = header.children(self.quick_filter_bar(cx));
        if self.search_open {
            header = header.child(
                div()
                    .overflow_hidden()
                    .child(
                        div().pt_2().child(
                            field(Input::new(&self.search), c, false)
                                .prefix(icon_el("search", 14., c.muted))
                                .suffix(
                                    div()
                                        .id("search-close")
                                        .size(px(20.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(radius_xs()))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(c.border)))
                                        .child(icon_el("close", 12., c.muted))
                                        .tooltip(|w, cx| {
                                            Tooltip::new(t!("ui-close-search-esc")).build(w, cx)
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(Action::CloseSearch, w, cx)
                                        })),
                                )
                                .h(px(32.))
                                .text_size(c.ts(13.))
                                .bg(rgb(c.bg)),
                        ),
                    )
                    .with_animation(
                        ("search-bar", self.search_anim),
                        Animation::new(Duration::from_millis(200))
                            .with_easing(|t| 1. - (1. - t).powi(3)),
                        |d, t| d.h(px(40. * t)).opacity(t),
                    ),
            );
            // Until something is typed, the fields it can search by.
            if Self::value(&self.search, cx).trim().is_empty()
                && self.current_kept_search().is_none()
            {
                header = header.child(self.search_hints(cx));
            }
            header = header.children(self.server_search_bar(cx));
            header = header.children(self.search_extras(cx));
        }
        if self.selecting {
            header = header.child(
                div()
                    .overflow_hidden()
                    .child(div().pt_2().child(self.selection_bar(cx)))
                    .with_animation(
                        ("selection-bar", self.select_anim),
                        Animation::new(Duration::from_millis(220))
                            .with_easing(|t| 1. - (1. - t).powi(3)),
                        |d, t| d.h(px(46. * t)).opacity(t),
                    ),
            );
        }
        header
    }
    /// Chips that start a search by sender, Reply-To, state and so on.
    fn search_hints(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        div()
            .id("search-hints")
            .debug_selector(|| "search-hints".into())
            .pt_2()
            .flex()
            .flex_wrap()
            .gap_1()
            .children(crate::manage::search::OPERATORS.iter().map(|(op, what)| {
                let op = *op;
                let what = *what;
                div()
                    .id(SharedString::from(format!("search-hint-{op}")))
                    .debug_selector(move || format!("search-hint-{op}"))
                    .px_2()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(c.border))
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.bg)).text_color(rgb(c.accent)))
                    .child(op)
                    .tooltip(move |w, cx| Tooltip::new(what).build(w, cx))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        // Operators that take a value wait for it; flags
                        // search straight away and leave room for more.
                        let query = if op.ends_with(':') {
                            op.to_owned()
                        } else {
                            format!("{op} ")
                        };
                        this.handle(Action::SearchFor(query), w, cx)
                    }))
            }))
    }
    fn selection_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let n = self.selection.len();
        let all = n > 0 && n >= self.selectable_count();
        let tool = |id: &str, label: &str, icon: &str, change: Change| {
            self.button(
                id.to_owned(),
                label,
                icon,
                Action::ApplySelection(change),
                false,
                cx,
            )
            .h(px(28.))
            .w(px(28.))
            .rounded(px(radius_sm()))
            .bg(rgb(c.soft))
        };
        let any_unread = self
            .messages
            .entries()
            .iter()
            .any(|m| m.unread() && self.selection.contains(&*m.id));
        let all_starred = self
            .messages
            .entries()
            .iter()
            .filter(|m| self.selection.contains(&*m.id))
            .all(|m| m.starred());
        div()
            .min_h(px(38.))
            .py_1()
            .rounded(px(radius_md()))
            .bg(rgb(c.soft))
            .pl_3()
            .pr_1()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(2.))
            .child(
                div()
                    .id("selection-count")
                    .debug_selector(|| "selection-count".into())
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.accent))
                    .child(if n == 0 {
                        t!("ui-pick-messages").to_owned()
                    } else {
                        t!("ui-selected", shown = fmt_count(n), count = n)
                    })
                    .when(n == 0, |d| {
                        d.tooltip(|w, cx| {
                            Tooltip::new(t!("ui-click-messages-to-select-them-shift")).build(w, cx)
                        })
                    }),
            )
            .child(
                div()
                    .id("select-all")
                    .debug_selector(|| "select-all".into())
                    .ml_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.accent))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.7))
                    .child(if all {
                        t!("ui-deselect-all")
                    } else {
                        t!("ui-select-all")
                    })
                    .on_click(cx.listener(|this, _, w, cx| this.handle(Action::SelectAll, w, cx))),
            )
            .child(div().flex_1())
            .when(n > 0, |d| {
                d.child(if any_unread {
                    tool(
                        "bulk-read",
                        t!("ui-mark-as-read-3"),
                        "mail-open",
                        Change::Read(true),
                    )
                } else {
                    tool(
                        "bulk-unread",
                        t!("ui-mark-as-unread-3"),
                        "mail",
                        Change::Read(false),
                    )
                })
                .child(tool(
                    "bulk-star",
                    if all_starred { "@Unstar" } else { "@Star" },
                    if all_starred { "star-filled" } else { "star" },
                    Change::Star(!all_starred),
                ))
                .child(
                    tool(
                        "bulk-archive",
                        "@Archive",
                        "archive",
                        Change::Move(Folder::Archive),
                    )
                    .debug_selector(|| "bulk-archive".into()),
                )
                .child(tool(
                    "bulk-spam",
                    t!("ui-move-to-spam-3"),
                    "spam",
                    Change::Move(Folder::Junk),
                ))
                .child(tool(
                    "bulk-trash",
                    t!("ui-move-to-trash-3"),
                    "trash",
                    Change::Move(Folder::Trash),
                ))
                .child(
                    self.button(
                        "bulk-snooze",
                        t!("ui-snooze-until"),
                        "snooze",
                        Action::SnoozeMenu(vec![]),
                        false,
                        cx,
                    )
                    .h(px(28.))
                    .w(px(28.))
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.soft)),
                )
                // A phone prints one message at a time, from the reader.
                .when(!self.mobile.on, |d| {
                    d.child(
                        self.button(
                            "bulk-print",
                            t!("print-print-selected"),
                            "print",
                            Action::Tools(tools::ToolAction::PrintSelection),
                            false,
                            cx,
                        )
                        .h(px(28.))
                        .w(px(28.))
                        .rounded(px(radius_sm()))
                        .bg(rgb(c.soft)),
                    )
                })
            })
            .child(
                self.button(
                    "select-done",
                    t!("ui-clear-selection-esc"),
                    "close",
                    Action::StopSelecting,
                    false,
                    cx,
                )
                .h(px(28.))
                .w(px(28.))
                .rounded(px(radius_sm()))
                .bg(rgb(c.soft)),
            )
    }
    fn message_row(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(m) = self.messages.row(index).filter(|m| !m.pending) else {
            return placeholder_row(self.messages.id(index), c)
                .h(px(self.row_height()))
                .into_any_element();
        };
        let compact = self.org.density == crate::manage::organize::Density::Compact;
        let id = m.id.clone();
        let selected = self.selected.as_ref() == Some(&m.id);
        let checked = self.selection.contains(&m.id);
        let highlighted = selected || checked;
        let star = m.starred;
        let drafts = self.folder == Folder::Drafts;
        let row_group = SharedString::from(format!("row-group-{id}"));
        let lead_group = SharedString::from(format!("lead-group-{id}"));
        let check_fg = c.on_accent;
        let checkbox = div()
            .size(px(20.))
            .rounded_full()
            .border_2()
            .border_color(rgb(if checked { c.accent } else { c.muted }))
            .bg(rgb(if checked { c.accent } else { c.surface }))
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |d| d.child(icon_el("check", 12., check_fg)));
        let check_id = m.id.clone();
        let lead = div()
            .id(SharedString::from(format!("lead-{id}")))
            .debug_selector(|| format!("lead-{id}"))
            .when(!drafts, |d| {
                d.role(Role::CheckBox)
                    .aria_label(t!("ui-select"))
                    .aria_toggled(if checked {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
            })
            .group(lead_group.clone())
            .relative()
            .size(px(36.))
            .flex_shrink_0()
            .child(
                div()
                    .child(sender_picture(
                        &m.initials(),
                        self.sender_mark(m, cx),
                        36.,
                        person_index(&m.from),
                        c,
                    ))
                    .when(self.selecting, |d| d.opacity(0.)),
            )
            .when(!drafts, |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(rgb(if highlighted { c.soft } else { c.surface }))
                        .when(!self.selecting, |d| {
                            d.opacity(0.)
                                .group_hover(lead_group.clone(), |s| s.opacity(1.))
                        })
                        .child(checkbox),
                )
                .cursor_pointer()
                .tooltip(move |w, cx| {
                    Tooltip::new(if checked {
                        t!("ui-deselect")
                    } else {
                        t!("ui-select")
                    })
                    .build(w, cx)
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    if e.modifiers().shift
                        && let Some(anchor) = this.select_anchor.clone()
                    {
                        this.select_range(&anchor, &check_id, cx);
                    } else {
                        this.handle(Action::ToggleSelected(check_id.clone()), w, cx)
                    }
                }))
            });
        let star_id = m.id.clone();
        // Sent mail names the alias it went out as, in place of the address.
        let sent_alias = self.sent_alias(m);
        // A mailbox kept to its aliases sent it as the alias.
        let sender = match self.mask_for(m) {
            Some(k) if k.sent => k.sender(),
            _ => m.sender.to_string(),
        };
        let address =
            (sent_alias.is_none() && !m.from.is_empty() && !m.from.eq_ignore_ascii_case(&m.sender))
                .then(|| m.from.clone());
        let spoken_row = self.spoken_row(m, &sender);
        // Tinted with its first colored label's color.
        let (fill, fill_hover) = self.row_fill(m, highlighted);
        div()
            .id(SharedString::from(format!("row-{id}")))
            .debug_selector(|| format!("row-{id}"))
            .role(Role::ListItem)
            .aria_label(spoken_row)
            .aria_selected(selected)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.messages.len())
            .group(row_group.clone())
            .relative()
            .h(px(self.row_height()))
            .w_full()
            .pl(px(14.))
            // Room for the list's scrollbar.
            .pr(px(18.))
            .py(px(if compact { 10. } else { 11. }))
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .items_start()
            .gap(px(12.))
            .bg(rgb(fill))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(fill_hover)))
            // A colored label's stripe; a watched conversation's over it.
            .children(self.label_stripe(m))
            .children(self.watch_stripe(m))
            .when(m.unread, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(4.))
                        .top(px(26.))
                        .size(px(6.))
                        .rounded_full()
                        .bg(rgb(c.accent)),
                )
            })
            .children(self.list_tree_lead(index, cx))
            .child(lead)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .max_w(relative(0.62))
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .font_weight(if m.unread {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .child(sender),
                            )
                            .children(self.vip_mark(m, 12.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(c.muted))
                                    .children(address)
                                    .when_some(sent_alias, |d, alias| {
                                        d.child(alias_tag(&format!("sent-alias-{id}"), alias, c))
                                    }),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(if m.unread { c.accent } else { c.muted }))
                                    .font_weight(if m.unread {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .child(date_short(m.date)),
                            ),
                    )
                    .child(
                        div()
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .font_weight(if m.unread {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .child(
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
                            .children(self.row_labels(m, 10., label_colors::ROW_CHIPS))
                            .children(self.row_category(m, 10.))
                            .child(self.row_marks(index, m))
                            // Replied to, forwarded (here or in other apps)
                            // and snoozed.
                            .when(m.answered, |d| d.child(icon_el("answered", 13., c.muted)))
                            .when(m.forwarded, |d| d.child(icon_el("forwarded", 13., c.muted)))
                            .when(self.snoozed_until(m).is_some(), |d| {
                                d.child(icon_el("snooze", 13., Hue::Violet.ink(c)))
                            })
                            // Waited on for a reply: overdue ones warn.
                            .when_some(self.follow_up_of(m), |d, f| {
                                let overdue = f.overdue(chrono::Utc::now().timestamp());
                                d.child(icon_el(
                                    "waiting",
                                    13.,
                                    if overdue { c.danger } else { Hue::Blue.ink(c) },
                                ))
                            })
                            .when(self.has_message_note(m), |d| {
                                d.child(icon_el("sticky-note", 13., c.muted))
                            })
                            .when(m.has_attachments(), |d| {
                                d.child(icon_el("paperclip", 13., c.muted))
                            })
                            .when(!drafts, |d| {
                                d.child(
                                    div()
                                        .id(SharedString::from(format!("star-{}", m.id)))
                                        .role(Role::CheckBox)
                                        .aria_label(t!("ui-star-2"))
                                        .aria_toggled(if star {
                                            Toggled::True
                                        } else {
                                            Toggled::False
                                        })
                                        .size(px(20.))
                                        .flex_shrink_0()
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
                                            icon_el("star-filled", 14., STAR)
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
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            cx.stop_propagation();
                                            this.handle(Action::Star(star_id.clone()), w, cx)
                                        })),
                                )
                            }),
                    )
                    .when(!compact, |d| {
                        d.child(
                            div()
                                .h(px(16.))
                                .truncate()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(
                                    match self
                                        .server_snippet(m)
                                        .and_then(|f| f.preview.as_ref())
                                        .and_then(|f| self.marked_text(m, f))
                                    {
                                        Some(marked) => marked.into_any_element(),
                                        None => preview(&self.hide_codes(m, &m.snippet))
                                            .into_any_element(),
                                    },
                                ),
                        )
                    }),
            )
            .map(|row| self.row_interactions(row, m, cx))
            .into_any_element()
    }
    /// What a message's row does, in cards or in the table: dragged onto a
    /// sidebar folder it moves there, right-clicked it offers its menu,
    /// clicked it opens (or, with Shift or ⌘, selects).
    pub(super) fn row_interactions(
        &self,
        row: Stateful<Div>,
        m: &Mail,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let id = m.id.clone();
        let checked = self.selection.contains(&m.id);
        let drafts = self.folder == Folder::Drafts;
        row.when(!drafts, |d| {
            // Dragged onto a sidebar folder, the row (or the selection
            // it's part of) moves there.
            let ids: Vec<String> = if checked && self.selection.len() > 1 {
                self.selection.iter().cloned().collect()
            } else {
                vec![id.clone()]
            };
            let label = if ids.len() > 1 {
                t!("ui-messages-2", count = ids.len())
            } else {
                self.hide_codes(m, &m.subject).into_owned()
            };
            d.on_drag(
                organize::MailDrag { ids, label },
                move |drag: &organize::MailDrag, offset, _, cx| {
                    cx.new(|_| organize::MailDragPreview {
                        label: drag.label.clone().into(),
                        c,
                        offset,
                    })
                },
            )
        })
        .on_mouse_down(MouseButton::Right, {
            // Built on demand: rows render often, menus open rarely.
            let id = id.clone();
            cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                let entries = this.mail_entries(&id);
                this.open_menu(e.position, entries, cx)
            })
        })
        // The middle button opens it in a new tab, as in a browser.
        .on_mouse_up(MouseButton::Middle, {
            let id = id.clone();
            cx.listener(move |this, _, w, cx| {
                if this.folder != Folder::Drafts {
                    let action = tabs::TabAction::Message(id.clone());
                    this.handle(Action::Tabs(action), w, cx)
                }
            })
        })
        .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
            let modifiers = e.modifiers();
            if this.folder == Folder::Drafts {
                this.handle(Action::Select(id.clone()), w, cx)
            } else if modifiers.shift
                && let Some(anchor) = this.select_anchor.clone().or(this.selected.clone())
            {
                this.select_range(&anchor, &id, cx);
            } else if modifiers.platform || this.selecting {
                if !this.selecting
                    && let Some(open) = this.selected.clone()
                {
                    this.selection.insert(open);
                }
                this.handle(Action::ToggleSelected(id.clone()), w, cx)
            } else {
                this.handle(Action::Select(id.clone()), w, cx);
                // Double-clicking opens a collapsed reader, or else the
                // message in a window of its own.
                if e.click_count() == 2 {
                    if this.reader_collapsed {
                        this.set_reader_collapsed(false, cx);
                    } else if !this.mobile.on {
                        this.handle(Action::OpenWindow(id.clone()), w, cx);
                    }
                }
            }
        }))
    }
    /// What a screen reader says for a message's row, as a person scans
    /// it (the desktop's rows and the phone's).
    fn spoken_row(&self, m: &Mail, sender: &str) -> String {
        let mut parts = Vec::new();
        if m.unread {
            parts.push(t!("ui-unread").to_owned());
        }
        if m.starred {
            parts.push(t!("ui-starred").to_owned());
        }
        if self.org.is_watched(m) {
            parts.push(t!("organize-watched-conversation").to_owned());
        }
        parts.push(sender.to_owned());
        // Codes hidden as the row shows them: spoken, they reached any
        // app reading the screen (accessibility) in full.
        parts.push(self.hide_codes(m, &m.subject).into_owned());
        parts.extend(self.spoken_labels(m));
        parts.push(date_short(m.date).to_string());
        if m.has_attachments {
            parts.push(t!("ui-has-attachments-2").to_owned());
        }
        if self.has_message_note(m) {
            parts.push(t!("notes-has-a-note").to_owned());
        }
        if !m.snippet.is_empty() {
            parts.push(self.hide_codes(m, &m.snippet).chars().take(140).collect());
        }
        parts.join(", ")
    }
    /// Whether every selected message is `test`; false when none is selected.
    fn selection_all(&self, test: impl Fn(&ListEntry) -> bool) -> bool {
        let mut any = false;
        for m in self
            .messages
            .entries()
            .iter()
            .filter(|m| self.selection.contains(&*m.id))
        {
            if !test(m) {
                return false;
            }
            any = true;
        }
        any
    }
    /// Listed messages that can be selected (not placeholders).
    fn selectable_count(&self) -> usize {
        self.visible
            .iter()
            .filter(|&&i| !self.messages.entries()[i].pending())
            .count()
    }
    fn select_range(&mut self, from: &str, to: &str, cx: &mut Context<Self>) {
        let position = |id: &str| self.visible.iter().position(|&i| self.messages.id(i) == id);
        let (Some(a), Some(b)) = (position(from), position(to)) else {
            return;
        };
        let (a, b) = (a.min(b), a.max(b));
        let ids: Vec<String> = self.visible[a..=b]
            .iter()
            .filter(|&&i| !self.messages.entries()[i].pending())
            .map(|&i| self.messages.id(i).to_owned())
            .collect();
        self.selection.extend(ids);
        self.sync_selecting();
        cx.notify();
    }
    fn field(&self, label: &str, index: usize) -> impl IntoElement {
        let c = self.colors();
        div()
            .debug_selector(move || format!("form-{index}"))
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(c.muted))
                    .child(label.to_string()),
            )
            .child(
                field(Input::new(&self.form[index]), c, self.connecting)
                    .disabled(self.connecting)
                    .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                    .text_size(c.ts(13.)),
            )
    }
    fn link(&self, id: &str, label: &str, action: Action, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        settings_search::heard(label);
        let selector = id.to_owned();
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector(move || selector)
            .role(Role::Link)
            .aria_label(label.to_owned())
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .text_size(c.ts(12.))
            .text_color(rgb(c.accent))
            .when_some(self.marks_text(label), |d, reveal| {
                d.relative()
                    .rounded(px(radius_sm()))
                    .bg(rgba((c.accent << 8) | 0x26))
                    .when(reveal, |d| d.child(self.settings_mark_anchor()))
            })
            // A touch target tall on a phone, its words centered in it.
            .when(c.touch, |d| {
                d.min_h(px(mobile::TOUCH)).flex().items_center()
            })
            .cursor_pointer()
            .hover(|s| s.opacity(0.75))
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }
    /// A service's mark: the Pinal logo for Pinal, otherwise a color tile.
    fn service_tile(&self, service: Service, size: f32) -> Div {
        let c = self.colors();
        if service == Service::Pinal {
            return div()
                .size(px(size))
                .flex_shrink_0()
                .rounded(px(size * 0.25))
                .bg(rgb(if self.dark { 0xf4f5f7 } else { 0xffffff }))
                .border_1()
                .border_color(rgb(c.border))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img("brand/pinal.svg")
                        .w(px(size * 0.7))
                        .h(px(size * 0.7 * 468. / 568.)),
                );
        }
        let key = match service {
            Service::Gmail => "gmail",
            Service::Outlook => "outlook",
            Service::ICloud => "icloud",
            Service::Fastmail => "fastmail",
            Service::Zoho => "zoho",
            Service::ProtonBridge | Service::Proton => "proton",
            Service::Tuta => "tuta",
            Service::Exchange => "exchange",
            _ => "other",
        };
        div()
            .size(px(size))
            .flex_shrink_0()
            .child(img(SharedString::from(format!("brand/{key}.svg"))).size_full())
    }
    /// The first setup step: Pinal Mail (with the `pinal` feature), then the
    /// other supported services.
    fn provider_picker(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let pinal = div()
            .id("service-Pinal")
            .debug_selector(|| "service-Pinal".into())
            .w_full()
            .p_4()
            .flex()
            .items_center()
            .gap_4()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.accent))
            .bg(rgb(c.soft))
            .cursor_pointer()
            .hover(|s| s.opacity(0.88))
            .active(|s| s.opacity(0.75))
            .child(self.service_tile(Service::Pinal, 60.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(c.ts(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Pinal Mail"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .h(px(18.))
                                    .flex()
                                    .items_center()
                                    .rounded_full()
                                    .bg(rgb(c.accent))
                                    .text_color(rgb(c.on_accent))
                                    .text_size(c.ts(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(t!("ui-recommended")),
                            ),
                    )
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("ui-private-email-designed-for-picacho-sign")),
                    ),
            )
            .child(icon_el("chevron-right", 16., c.accent))
            .on_click(cx.listener(|this, _, w, cx| {
                this.handle(Action::ChooseService(Service::Pinal), w, cx)
            }));
        let card = |service: Service| {
            let id = format!("service-{service:?}");
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .w_full()
                .h(px(96.))
                .px_2()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .cursor_pointer()
                .hover(move |s| s.border_color(rgb(c.accent)))
                .active(|s| s.opacity(0.75))
                .child(self.service_tile(service, 36.))
                .child(
                    div()
                        .max_w_full()
                        .truncate()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(service.label()),
                )
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::ChooseService(service), w, cx)
                }))
        };
        let others: Vec<Service> = Service::PICKER
            .iter()
            .copied()
            .filter(|s| *s != Service::Pinal)
            .collect();
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .children(cfg!(feature = "pinal").then_some(pinal))
            // Rows of three equal cards; a shorter last row (Exchange on
            // its own) keeps the same card width, centered. Each card sits
            // in a third of the row with half the gap on either side, and
            // the row reaches half a gap past the edges so the outer cards
            // line up with the cards above and below.
            .children(others.chunks(3).map(|row| {
                div()
                    .mx(px(-6.))
                    .flex()
                    .justify_center()
                    .children(row.iter().map(|s| {
                        div()
                            .w(relative(1. / 3.))
                            .flex_shrink_0()
                            .px(px(6.))
                            .child(card(*s))
                    }))
            }))
            .child(div().pt_1().flex().justify_center().child(self.link(
                "service-Other",
                t!("ui-use-another-provider"),
                Action::ChooseService(Service::Other),
                cx,
            )))
            .into_any_element()
    }
    /// The address and password form for services without browser sign-in.
    fn setup_form(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        if self.step == Step::Email {
            return div()
                .flex()
                .flex_col()
                .gap_4()
                .child(self.field(t!("ui-email-address"), EMAIL))
                .into_any_element();
        }
        // Proton's steps after the password replace the form.
        if self.service.sign_in().stepped()
            && let Some(step) = self.proton_step_view(false, cx)
        {
            return step;
        }
        // A build without a Tuta client version: why, and nothing to fill in.
        if self.service == Service::Tuta && !crate::sync::tuta::available() {
            return notice_box(crate::sync::tuta::unavailable(), c).into_any_element();
        }
        let mut content = div().flex().flex_col().gap_4();
        if matches!(self.service, Service::Proton | Service::ProtonBridge) {
            content = content.child(if self.proton_direct {
                self.proton_tabs(cx)
            } else {
                notice_box(crate::sync::proton::unavailable(), c)
            });
        }
        if self.service == Service::Other {
            let email = Self::value(&self.form[EMAIL], cx);
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(13.))
                    .child(avatar(&initials(&email), 24., person_index(&email), c))
                    .child(div().flex_1().min_w_0().truncate().child(email))
                    .child(self.link("setup-change", t!("ui-change"), Action::SetupBack, cx)),
            );
        } else {
            content = content.child(self.field(t!("ui-email-address"), EMAIL));
        }
        if self.manual {
            content = content
                .child(
                    div().flex().gap_2().children(
                        [
                            Provider::Imap,
                            Provider::Pop3,
                            Provider::Jmap,
                            Provider::Ews,
                        ]
                        .map(|p| {
                            self.button(
                                format!("protocol-{}", p.label()),
                                p.label(),
                                "",
                                Action::Protocol(p),
                                false,
                                cx,
                            )
                            .h(px(30.))
                            .flex_1()
                            .border_1()
                            .border_color(rgb(if p == self.provider {
                                c.accent
                            } else {
                                c.border
                            }))
                            .when(p == self.provider, |d| {
                                d.bg(rgb(c.soft)).text_color(rgb(c.accent))
                            })
                        }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(self.field(
                            if self.provider == Provider::Jmap {
                                t!("ui-jmap-server")
                            } else if self.provider == Provider::Ews {
                                t!("ui-exchange-server-or-its-ews-address")
                            } else {
                                t!("ui-incoming-server")
                            },
                            IMAP_HOST,
                        ))
                        .child(div().w(px(80.)).child(self.field(t!("ui-port"), IMAP_PORT))),
                )
                .when(
                    matches!(self.provider, Provider::Imap | Provider::Pop3),
                    |d| {
                        d.child(self.switch_setting(
                            t!("ui-incoming-starttls"),
                            t!("ui-on-for-servers-that-start-plain"),
                            "setup-incoming-starttls".into(),
                            self.incoming_starttls,
                            Action::ToggleIncomingStarttls,
                            cx,
                        ))
                    },
                )
                // JMAP and Exchange send through the same server.
                .when(
                    !matches!(self.provider, Provider::Jmap | Provider::Ews),
                    |d| {
                        d.child(
                            div()
                                .flex()
                                .gap_3()
                                .child(self.field(t!("ui-smtp-server"), SMTP_HOST))
                                .child(
                                    div().w(px(80.)).child(self.field(t!("ui-port"), SMTP_PORT)),
                                ),
                        )
                        .child(self.switch_setting(
                            t!("ui-tls-from-the-start"),
                            t!("ui-on-for-servers-that-encrypt-from"),
                            "setup-smtp-tls".into(),
                            self.setup_smtp_tls(cx),
                            Action::ToggleSmtpTls,
                            cx,
                        ))
                    },
                )
                .child(self.field(t!("ui-sign-in-name-if-not-the"), LOGIN))
                .when(
                    matches!(
                        self.provider,
                        Provider::Imap | Provider::Pop3 | Provider::Ews
                    ),
                    |d| {
                        d.child(self.switch_setting(
                            t!("ui-sign-in-with-your-organization"),
                            t!("ui-single-sign-on-in-the-browser"),
                            "setup-sso".into(),
                            self.setup_sso,
                            Action::ToggleSetupSso,
                            cx,
                        ))
                        .when(self.setup_sso, |d| {
                            d.child(self.field(t!("ui-sign-in-service-issuer-url"), SSO_ISSUER))
                                .child(self.field(
                                    t!("ui-client-id-if-your-administrator-gave"),
                                    SSO_CLIENT,
                                ))
                                .child(self.signing_key_row(false, cx))
                        })
                    },
                )
                .when(
                    matches!(
                        self.provider,
                        Provider::Imap | Provider::Pop3 | Provider::Ews
                    ) && !cfg!(any(target_os = "android", target_os = "ios")),
                    |d| {
                        d.child(self.switch_setting(
                            t!("ui-sign-in-with-kerberos"),
                            t!("ui-for-organizations-whose-mail-servers-use"),
                            "setup-kerberos".into(),
                            self.setup_kerberos,
                            Action::ToggleSetupKerberos,
                            cx,
                        ))
                    },
                )
                .when(self.provider == Provider::Jmap, |d| {
                    d.child(notice_box(t!("ui-some-jmap-services-such-as-fastmail"), c))
                        .child(div().flex().child(self.link(
                            "jmap-browser",
                            t!("ui-sign-in-with-the-browser-instead"),
                            Action::JmapBrowser,
                            cx,
                        )))
                });
        }
        if let Some(why) = self.service.browser_unavailable() {
            content = content.child(notice_box(why, c));
        }
        let imap_or_pop = matches!(self.provider, Provider::Imap | Provider::Pop3);
        // Exchange Server: the sign-in name and the server, found from
        // the address where they are left empty; or Kerberos.
        // (The server settings have their own fields.)
        let exchange = self.service == Service::Exchange && !self.manual;
        if exchange {
            content = content
                .child(self.field(t!("ui-sign-in-name-domain-name-if-not"), LOGIN))
                .child(self.field(t!("ui-exchange-server-found-from-the-address"), IMAP_HOST))
                .child(self.switch_setting(
                    t!("ui-sign-in-with-your-organization"),
                    t!("ui-exchange-hybrid-sign-in"),
                    "setup-sso".into(),
                    self.setup_sso,
                    Action::ToggleSetupSso,
                    cx,
                ))
                .when(self.setup_sso, |d| {
                    d.child(self.field(t!("ui-sign-in-service-issuer-url"), SSO_ISSUER))
                        .child(
                            self.field(t!("ui-client-id-if-your-administrator-gave"), SSO_CLIENT),
                        )
                        .child(self.signing_key_row(false, cx))
                });
            if !cfg!(any(target_os = "android", target_os = "ios")) {
                content = content.child(self.switch_setting(
                    t!("ui-sign-in-with-kerberos"),
                    t!("ui-for-organizations-whose-mail-servers-use"),
                    "setup-kerberos".into(),
                    self.setup_kerberos,
                    Action::ToggleSetupKerberos,
                    cx,
                ));
            }
        }
        let kerberos = self.setup_kerberos
            && ((self.manual && (imap_or_pop || self.provider == Provider::Ews)) || exchange);
        let ews_sso = self.setup_sso && self.provider == Provider::Ews && (exchange || self.manual);
        // Basic sign-in, once the server turned out to offer nothing else
        // (or already chosen): the person decides to send the password.
        if (exchange || (self.manual && self.provider == Provider::Ews))
            && !kerberos
            && !ews_sso
            && (self.setup_basic_offered || self.setup_basic)
        {
            content = content.child(self.switch_setting(
                t!("ui-allow-basic-sign-in"),
                t!("ui-basic-sign-in-sends-your-password"),
                "setup-basic".into(),
                self.setup_basic,
                Action::ToggleSetupBasic,
                cx,
            ));
        }
        let sso = (self.setup_sso && imap_or_pop && self.service == Service::Other) || ews_sso;
        if sso && !self.manual && !ews_sso {
            // Found from the domain: say so, with the service it uses.
            let issuer = Self::value(&self.form[SSO_ISSUER], cx);
            content = content.child(notice_box(
                t!("ui-your-organization-signs-you-in-to", issuer = issuer),
                c,
            ));
        }
        if !kerberos && !sso {
            content = content.child(self.field(self.service.password_label(), PASSWORD));
        }
        if let Some((help, url)) = self.service.password_help() {
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(help)
                    .child(
                        div().flex().child(
                            self.link(
                                "password-help",
                                if self.service == Service::Proton {
                                    t!("ui-open-your-proton-account")
                                } else if self.service == Service::Tuta {
                                    t!("ui-open-your-tuta-account")
                                } else {
                                    t!("ui-make-one-now")
                                },
                                Action::OpenLink(url),
                                cx,
                            )
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(icon_el(
                                "external-link",
                                12.,
                                c.accent,
                            )),
                        ),
                    ),
            );
        }
        // Proton's API has no server settings to change.
        if !self.manual && !self.service.sign_in().stepped() {
            content = content.child(div().flex().justify_end().child(self.link(
                "setup-manual",
                t!("ui-server-settings"),
                Action::Manual,
                cx,
            )));
        }
        content.into_any_element()
    }
    /// Picacho's mark, name and tagline, as About shows them.
    pub(crate) fn about_heading(&self) -> Div {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(img("brand/picacho.svg").w(px(112.)).h(px(94.)))
            .child(
                div()
                    .mt_4()
                    .text_size(c.ts(24.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Picacho"),
            )
            .child(
                div()
                    .mt_1()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(t!("ui-fast-native-email-for-every-inbox")),
            )
    }
    /// The copyright, licence and version line at the foot of About.
    pub(crate) fn about_footer(&self) -> Div {
        let c = self.colors();
        div()
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted))
            .text_center()
            .child(t!(
                "ui-pinal-technologies-2026-mit-licensed",
                version_label = version_label()
            ))
    }
    /// A hyperlink with an icon, opening `url` in the browser.
    fn about_link(
        &self,
        id: &str,
        label: &str,
        icon: &str,
        url: &'static str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.to_owned();
        div()
            .id(SharedString::from(id.to_owned()))
            .debug_selector(move || selector)
            .flex()
            .items_center()
            .gap_1p5()
            .text_size(c.ts(13.))
            .text_color(rgb(c.accent))
            .cursor_pointer()
            .hover(|s| s.opacity(0.75))
            .child(icon_el(icon, 14., c.accent))
            .child(label.to_owned())
            .child(icon_el("external-link", 11., c.accent))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(Action::OpenLink(url), w, cx)))
    }
    fn about_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        div()
            .flex()
            .flex_col()
            .items_center()
            .pt_2()
            .child(self.about_heading())
            .child(
                div()
                    .mt_6()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_5()
                    .child(self.about_link(
                        "about-source",
                        t!("ui-source-code"),
                        "github",
                        REPO_URL,
                        cx,
                    ))
                    .child(self.about_link(
                        "about-website",
                        t!("ui-website"),
                        "globe",
                        WEBSITE_URL,
                        cx,
                    )),
            )
            .child(div().mt_5().mb_4().w_full().h(px(1.)).bg(rgb(c.border)))
            .child(self.about_footer())
            .into_any_element()
    }
    /// The steps for adding an account, shared by onboarding and the Add
    /// Account dialog.
    fn setup_view(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let in_modal = self.modal == Some(Modal::Connect);
        let browser = !self.sign_in().typed();
        let label = self.service.label();
        let (title, subtitle): (String, String) = match self.step {
            Step::Welcome => (
                t!("ui-welcome-to-picacho").into(),
                t!("ui-fast-native-email-for-every-inbox").into(),
            ),
            Step::Provider => (
                t!("ui-add-your-email").into(),
                t!("ui-choose-where-your-mail-lives").into(),
            ),
            Step::Email => (
                t!("ui-another-provider").into(),
                t!("ui-enter-your-address-and-well-find").into(),
            ),
            Step::Credentials if browser => (
                t!("ui-sign-in-to", label = label),
                if self.connecting && self.sign_in_step != SignInStep::Browser {
                    t!("ui-picacho-has-your-sign-in-and").into()
                } else if self.connecting && self.sign_in_device.is_some() {
                    t!("sign-in-device-continue").into()
                } else if self.connecting {
                    t!("ui-continue-in-the-browser-window-that").into()
                } else {
                    t!("ui-sign-in-with-your-browser-picacho").into()
                },
            ),
            // Proton's steps after the password name themselves.
            Step::Credentials
                if self.service.sign_in().stepped() && self.proton_heading().is_some() =>
            {
                let (title, about) = self.proton_heading().unwrap_or_default();
                (title.into(), about.into())
            }
            Step::Credentials => (
                if self.service == Service::Other {
                    t!("ui-sign-in").into()
                } else {
                    t!("ui-sign-in-to", label = label)
                },
                if self.manual {
                    t!("ui-we-couldnt-find-your-settings-enter").into()
                } else if self.service.browser_unavailable().is_some() {
                    t!("ui-connect-with-an-app-password-from").into()
                } else if let Some(what) = self.service.token_instead().filter(|_| self.setup_token)
                {
                    t!("ui-connect-with-an-instead-of-the", what = what)
                } else {
                    String::new()
                },
            ),
            Step::Done => (
                t!("ui-youre-all-set").into(),
                t!("ui-your-mail-is-syncing").into(),
            ),
        };
        let hero = match self.step {
            Step::Welcome => img("brand/picacho.svg")
                .w(px(112.))
                .h(px(94.))
                .with_animation(
                    "welcome-logo",
                    Animation::new(Duration::from_millis(700)),
                    |d, t| d.opacity(t).mt(px((1. - back_out(t)) * 24.)),
                )
                .into_any_element(),
            Step::Done => div()
                .size(px(72.))
                .rounded_full()
                .bg(rgb(c.accent))
                .flex()
                .items_center()
                .justify_center()
                .child(icon_el("check", 34., c.on_accent))
                .with_animation(
                    ("done-check", self.anim),
                    Animation::new(Duration::from_millis(520)),
                    |d, t| d.size(px(72. * back_out(t).max(0.01))).opacity(t),
                )
                .into_any_element(),
            Step::Credentials => self.service_tile(self.service, 56.).into_any_element(),
            Step::Provider => img("brand/picacho.svg")
                .w(px(64.))
                .h(px(54.))
                .into_any_element(),
            Step::Email => self.service_tile(Service::Other, 56.).into_any_element(),
        };
        let width = if in_modal {
            560.
        } else if self.step == Step::Provider {
            540.
        } else {
            400.
        };
        // A fixed width (narrower windows shrink it), not a share of the
        // parent: measured as a share, the wrapped text in the form came
        // out taller than it is, leaving empty space to scroll into.
        let mut card = div()
            .w(px(width))
            .max_w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .gap_5()
            // A phone's Add Account sheet is titled already, and its
            // services fit without scrolling where the logo isn't above.
            .when(
                !(self.mobile.on && in_modal && self.step == Step::Provider),
                |d| d.child(div().min_h(px(56.)).flex().items_center().child(hero)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(if in_modal { 22. } else { 26. }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_center()
                            .max_w_full()
                            .child(title),
                    )
                    .when(!subtitle.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(c.ts(14.))
                                .text_color(rgb(c.muted))
                                .text_center()
                                .child(subtitle),
                        )
                    }),
            );
        match self.step {
            Step::Provider => {
                card = card.child(div().w_full().mt_1().child(self.provider_picker(cx)))
            }
            Step::Email => card = card.child(div().w_full().mt_2().child(self.setup_form(cx))),
            Step::Credentials if !browser => {
                card = card.child(div().w_full().mt_2().child(self.setup_form(cx)))
            }
            // Gmail and Outlook: their own API instead of IMAP, chosen
            // before the browser.
            Step::Credentials
                if browser
                    && !self.setup_token
                    && matches!(self.service, Service::Gmail | Service::Outlook)
                    && !self.connecting =>
            {
                let (title, about) = if self.service == Service::Gmail {
                    (
                        t!("ui-use-the-gmail-api"),
                        t!("ui-gmail-api-instead-of-imap"),
                    )
                } else {
                    (t!("ui-use-microsoft-graph"), t!("ui-graph-instead-of-imap"))
                };
                card = card.child(div().w_full().mt_2().child(self.switch_setting(
                    title,
                    about,
                    "setup-api".into(),
                    self.setup_api,
                    Action::ToggleSetupApi,
                    cx,
                )));
                // A Google Workspace service account acting for the address.
                if self.service == Service::Gmail {
                    let service_account = self.signs_in_with_service_account();
                    card = card.child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(self.signing_key_row(true, cx))
                            .when(service_account, |d| {
                                d.child(self.field(t!("sign-in-key-acts-as"), EMAIL))
                            }),
                    );
                }
            }
            Step::Credentials if self.connecting => {
                card = card
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(13.))
                            .text_color(rgb(c.muted))
                            .child(spinner(16., c.accent))
                            .child(
                                if self.sign_in_device.is_some()
                                    && self.sign_in_step == SignInStep::Browser
                                {
                                    t!("sign-in-device-waiting")
                                } else {
                                    self.sign_in_step.label()
                                },
                            ),
                    )
                    .children(self.sign_in_code_note())
                    .children(self.device_note(cx));
            }
            _ => {}
        }
        if matches!(self.step, Step::Email | Step::Credentials) && !self.status.is_empty() {
            card = card.child(
                div()
                    .w_full()
                    .text_size(c.ts(12.))
                    .text_center()
                    .text_color(rgb(if self.error { c.danger } else { c.muted }))
                    .child(self.status.clone()),
            );
        }
        let primary = match self.step {
            Step::Welcome => Some(
                self.button(
                    "onboard-start",
                    t!("ui-get-started"),
                    "",
                    Action::Start,
                    true,
                    cx,
                )
                .into_any_element(),
            ),
            Step::Done => Some(
                self.button(
                    "onboard-finish",
                    t!("ui-open-inbox"),
                    "",
                    Action::Finish,
                    true,
                    cx,
                )
                .into_any_element(),
            ),
            Step::Provider => None,
            Step::Credentials if browser && self.connecting => None,
            // Nothing to submit: the form is only the notice why.
            Step::Credentials
                if self.service == Service::Tuta && !crate::sync::tuta::available() =>
            {
                None
            }
            // A security key alone: its own buttons.
            Step::Credentials
                if self.service.sign_in().stepped() && self.proton_submit_label().is_none() =>
            {
                None
            }
            Step::Credentials if self.sign_in_retry => Some(
                self.button(
                    "setup-retry",
                    t!("ui-try-again"),
                    "",
                    Action::RetrySignIn,
                    true,
                    cx,
                )
                .min_w(px(120.))
                .into_any_element(),
            ),
            _ => Some(self.setup_submit(cx)),
        };
        let primary_none = primary.is_none();
        let retry_or_token = self.sign_in_retry || self.service.token_instead().is_some();
        let mut actions = div()
            .w_full()
            .mt_2()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .children(primary.map(|p| div().w_full().max_w(px(400.)).flex().flex_col().child(p)));
        let back = match self.step {
            Step::Provider if !in_modal => Some(t!("ui-back")),
            Step::Email | Step::Credentials => Some(if self.connecting {
                t!("ui-cancel")
            } else if self.proton_stage.is_some() {
                // Back to the password (SetupBack leaves Proton's step).
                t!("ui-back")
            } else {
                t!("ui-choose-another-provider")
            }),
            _ => None,
        };
        let back_none = back.is_none();
        if self.step == Step::Credentials && self.sign_in_retry && !self.connecting {
            // Retry reuses what the browser returned; this starts over.
            actions = actions.child(self.link(
                "setup-start-over",
                if browser {
                    t!("ui-open-browser-again")
                } else {
                    t!("ui-connect-again")
                },
                Action::SubmitAccount,
                cx,
            ));
        }
        // Where the service takes one: an API token or app password instead
        // of the browser, and back.
        if self.step == Step::Credentials
            && !self.connecting
            && let Some(what) = self.service.token_instead()
        {
            actions = actions.child(if self.setup_token {
                self.link(
                    "setup-use-browser",
                    t!("ui-sign-in-with-the-browser-instead"),
                    Action::UseToken(false),
                    cx,
                )
            } else {
                self.link(
                    "setup-use-token",
                    &t!("ui-use-an-instead", what = what),
                    Action::UseToken(true),
                    cx,
                )
            });
        }
        // No browser here, or the phone's: a code entered on another device.
        if self.step == Step::Credentials
            && (!self.connecting || self.waiting_for_browser())
            && !self.setup_token
            && self.device_sign_in_offered(cx)
        {
            actions = actions.child(self.link(
                "setup-on-device",
                t!("sign-in-device-instead"),
                Action::ConnectOnDevice,
                cx,
            ));
        }
        // Google Workspace: a service account's key instead of the browser.
        if self.step == Step::Credentials
            && self.service == Service::Gmail
            && self.waiting_for_browser()
        {
            actions = actions.child(self.link(
                "setup-service-account",
                t!("sign-in-key-service-account-instead"),
                Action::ChooseSigningKey,
                cx,
            ));
        }
        if let Some(back) = back {
            actions = actions.child(self.link("onboard-back", back, Action::SetupBack, cx));
        }
        if self.step == Step::Welcome {
            actions = actions.child(self.link(
                "onboard-restore",
                t!("migration-restore-or-import"),
                Action::Migration(migration::MigrationAction::OpenPage),
                cx,
            ));
        }
        #[cfg(feature = "sample-data")]
        if self.step == Step::Welcome {
            actions = actions.child(self.link(
                "onboard-sample",
                t!("ui-explore-a-sample-inbox"),
                Action::Sample,
                cx,
            ));
        }
        if self.step == Step::Done {
            actions = actions.child(self.link(
                "onboard-another",
                t!("ui-add-another-account"),
                Action::Connect,
                cx,
            ));
        }
        // No actions (the service picker in a dialog) leave no empty row,
        // with its gap, to scroll into below the last choice.
        let empty = primary_none
            && back_none
            && !(self.step == Step::Credentials && !self.connecting && retry_or_token)
            && !matches!(self.step, Step::Done | Step::Welcome);
        card.when(!empty, |d| {
            d.child(actions.debug_selector(|| "setup-actions".into()))
        })
        .with_animation(
            ("onboard-step", self.anim),
            Animation::new(Duration::from_millis(320)).with_easing(|t| 1. - (1. - t).powi(3)),
            |d, t| d.opacity(t).ml(px((1. - t) * 28.)),
        )
        .into_any_element()
    }
    fn onboarding(&self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = self.colors();
        let close = self.close_listener(cx);
        let current = match self.step {
            Step::Welcome => 0,
            Step::Provider => 1,
            Step::Email | Step::Credentials => 2,
            Step::Done => 3,
        };
        let dots = div().flex().gap_2().children((0..4).map(|i| {
            div()
                .h(px(6.))
                .w(px(if i == current { 20. } else { 6. }))
                .rounded_full()
                .bg(rgb(if i <= current { c.accent } else { c.border }))
        }));
        div()
            .id("onboarding")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(rgb(c.bg))
            .map(|d| {
                let r = window::window_corners(w);
                d.rounded_tl(r.top_left)
                    .rounded_tr(r.top_right)
                    .rounded_bl(r.bottom_left)
                    .rounded_br(r.bottom_right)
            })
            .child(window::client_titlebar(
                div()
                    .id("onboarding-titlebar")
                    .h(px(TITLEBAR_HEIGHT))
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_end()
                    .pr_3()
                    .gap_1()
                    .on_click(window::on_titlebar_double_click),
                c,
                true,
                close,
                w,
                cx,
            ))
            .child(
                div()
                    .id("onboarding-body")
                    .track_scroll(&self.onboarding_scroll)
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_4()
                    .py_8()
                    .child(
                        div()
                            .my_auto()
                            .w_full()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(self.setup_view(cx)),
                    ),
            )
            .map(|d| {
                // The scrollbar sits over the body only, above the page dots.
                d.child(
                    div()
                        .absolute()
                        .top(px(TITLEBAR_HEIGHT))
                        .left_0()
                        .right_0()
                        .bottom(px(56.))
                        .child(
                            Scrollbar::vertical(&self.onboarding_scroll)
                                .placement(panes::scrollbar_placement()),
                        ),
                )
            })
            .child(div().h(px(56.)).flex().items_center().child(dots))
            .into_any_element()
    }
    fn popup_menu(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(menu) = &self.menu else {
            return div().into_any_element();
        };
        // The whole menu fits in the window where it can: rows get shorter
        // when there are many, and only a menu that still doesn't fit (a
        // long folder list) scrolls.
        // The menu is placed here rather than by `anchored`'s snapping,
        // which only moves what crosses the window's edge: on a window with
        // its own decorations, a menu ending in the transparent shadow band
        // around the frame stayed put and was cut off by the frame. Its size
        // is known up front, so it is kept inside the visible frame.
        let viewport = window.viewport_size();
        let insets = window::frame_insets(window);
        let frame = viewport.height - insets.top - insets.bottom;
        let (height, row) = menu_size(&menu.entries, f32::from(frame));
        let width = menu_width(&menu.entries, window);
        let origin = menu_origin(
            menu.position,
            size(px(width), px(height)),
            viewport,
            insets,
            window.layout_direction().is_rtl(),
        );
        let items = menu
            .entries
            .iter()
            .filter(|e| matches!(e, Entry::Item { .. }))
            .count();
        let mut position = 0;
        let mut panel = div()
            .id("menu-panel")
            .debug_selector(|| "menu-panel".into())
            .role(Role::Menu)
            .track_focus(&self.menu_focus)
            // Long addresses end in an ellipsis rather than widen the menu.
            .w(px(width))
            .max_h(px(height))
            .overflow_y_scroll()
            // Scrolling the menu scrolls it, rather than closing it as a
            // scroll elsewhere does.
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .p_1()
            .flex()
            .flex_col()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .shadow_lg()
            .text_size(c.ts(13.))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        let any_checks = menu
            .entries
            .iter()
            .any(|e| matches!(e, Entry::Item { icon: "", .. }));
        for (i, e) in menu.entries.iter().enumerate() {
            match e {
                Entry::Separator => {
                    panel = panel.child(
                        div()
                            .flex_shrink_0()
                            .h(px(1.))
                            .mx_2()
                            .my_1()
                            .bg(rgb(c.border)),
                    );
                }
                Entry::Item {
                    label,
                    icon,
                    action,
                    checked,
                    danger,
                    swatch,
                } => {
                    let action = action.clone();
                    let color = if *danger { c.danger } else { c.text };
                    position += 1;
                    let checkable = icon.is_empty() && any_checks;
                    panel = panel.child(
                        div()
                            .id(("menu-item", i))
                            .debug_selector(|| format!("menu-item-{i}"))
                            .role(if checkable {
                                Role::MenuItemCheckBox
                            } else {
                                Role::MenuItem
                            })
                            .aria_label(label.clone())
                            .when(checkable, |d| {
                                d.aria_toggled(if *checked {
                                    Toggled::True
                                } else {
                                    Toggled::False
                                })
                            })
                            .aria_position_in_set(position)
                            .aria_size_of_set(items)
                            .focusable()
                            .tab_stop(true)
                            .focus_visible(move |s| s.bg(rgb(c.soft)))
                            .flex_shrink_0()
                            .h(px(row))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(radius_sm()))
                            .cursor_pointer()
                            .text_color(rgb(color))
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .child(
                                div()
                                    .size(px(16.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(if icon.is_empty() {
                                        if *checked && any_checks {
                                            icon_el("check", 14., c.accent).into_any_element()
                                        } else {
                                            div().into_any_element()
                                        }
                                    } else {
                                        icon_el(icon, 15., if *danger { c.danger } else { c.muted })
                                            .into_any_element()
                                    }),
                            )
                            .when_some(*swatch, |d, color| d.child(swatch_dot(color, 12., c)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .pr_4()
                                    .child(label.clone()),
                            )
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.menu = None;
                                this.handle(action.clone(), w, cx)
                            })),
                    );
                }
            }
        }
        // A press outside the panel closes it. A left press is consumed, like
        // a native menu; a right press goes on, so right-clicking another row
        // or folder opens its menu at once.
        let panel = panel.on_mouse_down_out(cx.listener(|this, e: &MouseDownEvent, _, cx| {
            this.menu = None;
            if e.button == MouseButton::Left {
                cx.stop_propagation();
            }
            cx.notify();
        }));
        div()
            .id("menu-backdrop")
            .absolute()
            .inset_0()
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                let moved = match e.delta {
                    ScrollDelta::Pixels(d) => d.x.abs().max(d.y.abs()) > px(3.),
                    ScrollDelta::Lines(d) => d.x.abs().max(d.y.abs()) > 0.2,
                };
                let settled = this
                    .menu
                    .as_ref()
                    .is_some_and(|m| m.opened.elapsed() > Duration::from_millis(250));
                if moved && settled && !matches!(e.touch_phase, TouchPhase::Ended) {
                    this.menu = None;
                    cx.notify();
                }
            }))
            .child(anchored().position(origin).child(panel.with_animation(
                ("popup-menu", menu.key),
                Animation::new(Duration::from_millis(120)).with_easing(|t| 1. - (1. - t).powi(3)),
                |d, t| d.opacity(t).mt(px((1. - t) * -4.)),
            )))
            .into_any_element()
    }
    fn remove_modal(&self, id: &str) -> AnyElement {
        let c = self.colors();
        let email = self
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.email.clone())
            .unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("ui-remove", email = email)),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("ui-its-local-mail-and-drafts-are")),
            )
            .into_any_element()
    }
    fn link_warning_modal(&self, link: &str) -> AnyElement {
        let c = self.colors();
        let parsed = url::Url::parse(link).ok();
        let mut dangers: Vec<String> = parsed
            .as_ref()
            .map(links::link_dangers)
            .unwrap_or_default()
            .into_iter()
            .map(str::to_owned)
            .collect();
        // The host as the browser will show it, its registered name bold.
        let host = parsed
            .as_ref()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default();
        // Its text names another site than the one it goes to.
        if let Some(shown) = self.links.says_for(link) {
            dangers.push(t!(
                "links-its-text-shows-but-it-goes-to",
                shown = shown,
                site = parsed
                    .as_ref()
                    .and_then(links::site)
                    .unwrap_or_else(|| host.clone())
            ));
        }
        // As the phone's warning: what comes before the registered name
        // is anyone's to choose, so only the name itself is stressed.
        let (lead, named) = links::split_registered(&host);
        div()
            .id("link-warning")
            .debug_selector(|| "link-warning".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("link-warning-host")
                    .debug_selector(|| "link-warning-host".into())
                    .flex()
                    .flex_wrap()
                    .text_size(c.ts(15.))
                    .child(
                        div()
                            .min_w_0()
                            .text_color(rgb(c.muted))
                            .child(lead.to_owned()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .font_weight(FontWeight::BOLD)
                            .child(named.to_owned()),
                    ),
            )
            .child(
                div()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(link.chars().take(300).collect::<String>()),
            )
            .children(dangers.into_iter().map(|d| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.5))
                    .child(icon_el("warning", 14., c.danger))
                    .child(d)
            }))
            .into_any_element()
    }
    fn alias_gone_modal(&self, why: &str, from: &str) -> AnyElement {
        let c = self.colors();
        div()
            .id("alias-gone")
            .debug_selector(|| "alias-gone".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(icon_el("warning", 16., c.danger))
                    .child(why.to_owned()),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("ui-your-message-wasnt-sent-and-is", from = from)),
            )
            .into_any_element()
    }
    fn setup_submit(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let busy = self.discovering || self.connecting;
        let (label, action) = if self.step == Step::Credentials {
            (
                if let Some(label) = self
                    .proton_submit_label()
                    .filter(|_| self.service.sign_in().stepped())
                {
                    label
                } else if self.connecting && self.sign_in_step == SignInStep::Verifying {
                    t!("ui-waiting-for-protons-check")
                } else if self.connecting {
                    t!("ui-connecting")
                } else if !self.sign_in().typed() && !self.signs_in_with_service_account() {
                    t!("ui-open-browser-again")
                } else {
                    t!("ui-connect")
                },
                Action::SubmitAccount,
            )
        } else {
            (
                if self.discovering {
                    t!("ui-looking-up")
                } else {
                    t!("ui-continue")
                },
                Action::Discover,
            )
        };
        let fg = c.on_accent;
        self.button("setup-submit", label, "", action, true, cx)
            .min_w(px(120.))
            .when(busy, |d| d.opacity(0.7).child(spinner(14., fg)))
            .when(!busy, |d| d.child(icon_el("arrow-right", 14., fg)))
            .when(busy, |d| d.bg(rgb(c.accent)))
            .into_any_element()
    }
    fn modal(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let modal = self.modal.as_ref().unwrap();
        let title = match modal {
            Modal::Connect => t!("ui-add-account"),
            Modal::Reconnect(_) => t!("ui-sign-in-again"),
            Modal::Settings => t!("ui-settings"),
            Modal::About => t!("ui-about-picacho-2"),
            Modal::RemoveAccount(_) => t!("ui-remove-account-2"),
            Modal::DeleteFolder(..) => t!("ui-delete-folder-2"),
            Modal::Erase(Erase::Mail(_)) => t!("ui-delete-permanently-3"),
            Modal::Erase(Erase::Mailbox(_, Folder::Junk)) => t!("ui-empty-spam-2"),
            Modal::Erase(Erase::Mailbox(..)) => t!("ui-empty-trash-2"),
            Modal::NewLabel(_) => t!("ui-new-label-2"),
            Modal::Redirect => t!("redirect-title"),
            Modal::MailboxSharing => t!("mailbox-sharing-title"),
            Modal::Outbox => t!("outbox-title"),
            Modal::AskInbox => t!("ask-inbox-ask-your-inbox"),
            Modal::PatchSeries => t!("patch-series-title"),
            Modal::Original => match self.source_view {
                SourceView::Headers => t!("ui-message-headers"),
                SourceView::Html => t!("ui-message-html"),
                SourceView::Original => t!("ui-raw-message-2"),
            },
            Modal::AvatarPresets(_) => t!("ui-choose-a-picture"),
            Modal::AliasGone(..) => t!("ui-alias-no-longer-exists"),
            Modal::Snooze(ids) if ids.len() > 1 => t!("ui-snooze-messages"),
            Modal::Snooze(_) => t!("ui-snooze-3"),
            Modal::FollowUp(_) => t!("ui-remind-me-if-no-reply"),
            Modal::LinkWarning(_) => t!("ui-check-this-link"),
            Modal::PassSignIn(_) => t!("ui-sign-in-to-proton-pass"),
            Modal::Confirm(_) => "",
            Modal::PrintPreview => t!("print-preview-title"),
            Modal::AttachmentPreview => "",
            Modal::Local(m) => self.local_modal_title(m),
        };
        let title: SharedString = match modal {
            Modal::Confirm(confirm) => confirm.title.clone().into(),
            // The attachment's name.
            Modal::AttachmentPreview => self
                .attachment_preview
                .as_ref()
                .map(|p| SharedString::from(p.read(cx).shown_name().to_owned()))
                .unwrap_or_default(),
            _ => title.into(),
        };
        let content = match modal {
            Modal::Connect => self.setup_view(cx),
            Modal::Reconnect(id) => self.reconnect_form(id, cx),
            Modal::Settings => self.settings_modal(window, cx),
            Modal::About => self.about_modal(cx),
            Modal::RemoveAccount(id) => self.remove_modal(id),
            Modal::DeleteFolder(id, name) => self.delete_folder_modal(id, name),
            Modal::Erase(erase) => self.erase_modal(erase),
            Modal::NewLabel(target) => self.new_label_modal(target),
            Modal::Redirect => self.redirect_modal(cx),
            Modal::MailboxSharing => self.mailbox_sharing_modal(cx),
            Modal::Outbox => self.outbox_modal(cx),
            Modal::AskInbox => self.ask_inbox_modal(cx),
            Modal::PatchSeries => self.patch_series_modal(cx),
            Modal::Local(m) => self.local_modal(m, cx),
            Modal::Original => self.original_modal(cx),
            Modal::AvatarPresets(id) => self.presets_modal(id, cx),
            Modal::AliasGone(why, from) => self.alias_gone_modal(why, from),
            Modal::Snooze(_) => self.snooze_modal(),
            Modal::FollowUp(_) => self.follow_up_modal(),
            Modal::LinkWarning(url) => self.link_warning_modal(url),
            Modal::PassSignIn(id) => self.pass_sign_in_form(id, cx),
            Modal::PrintPreview => match &self.print_preview {
                Some(preview) => preview.clone().into_any_element(),
                None => div().into_any_element(),
            },
            Modal::AttachmentPreview => match &self.attachment_preview {
                Some(preview) => preview.clone().into_any_element(),
                None => div().into_any_element(),
            },
            Modal::Confirm(confirm) => div()
                .id("confirm-body")
                .debug_selector(|| "confirm-body".into())
                .text_size(px(if self.mobile.on { 15. } else { 13. }))
                .line_height(relative(1.45))
                .child(confirm.body.clone())
                .into_any_element(),
        };
        // Dialogs are laid out inside the window's frame, which is smaller
        // than the window while Picacho draws its own decorations.
        let frame = window::content_size(window);
        let available_height = (frame.height - px(32.)).max(px(0.));
        let available_width = (frame.width - px(32.)).max(px(0.));
        let mut panel = div()
            .id("modal-panel")
            .debug_selector(|| "modal-panel".into())
            .flex()
            .flex_col()
            .w(px(match modal {
                Modal::Connect => 680.,
                Modal::AvatarPresets(_) => 560.,
                Modal::Snooze(_) | Modal::FollowUp(_) => 600.,
                Modal::Redirect | Modal::Local(local_folders::LocalModal::Archive) => 460.,
                Modal::MailboxSharing | Modal::Outbox => 560.,
                Modal::AskInbox | Modal::PatchSeries => 640.,
                Modal::Local(_) => 400.,
                Modal::RemoveAccount(_)
                | Modal::DeleteFolder(..)
                | Modal::Erase(_)
                | Modal::NewLabel(_)
                | Modal::Reconnect(_)
                | Modal::About
                | Modal::AliasGone(..)
                | Modal::LinkWarning(_)
                | Modal::PassSignIn(_)
                | Modal::Confirm(_) => 400.,
                Modal::Settings | Modal::Original => 820.,
                Modal::PrintPreview => 1000.,
                Modal::AttachmentPreview => attachment_preview::MODAL_WIDTH,
            }))
            .max_w(available_width)
            .when(*modal == Modal::Settings, |d| {
                if self.settings_place == SettingsPlace::Maximized {
                    // Like a full-size composer: below the title bar, which
                    // stays visible and usable, with an even margin all round.
                    let edge = px(2. * MAXIMIZED_MARGIN);
                    d.w((frame.width - edge).max(px(0.)))
                        .h((frame.height - px(TITLEBAR_HEIGHT) - edge).max(px(0.)))
                } else {
                    d.h(px(600.).min(available_height))
                }
            })
            .when(*modal == Modal::Original, |d| {
                d.h(px(760.).min(available_height))
            })
            .when(*modal == Modal::PrintPreview, |d| {
                d.h(px(720.).min(available_height))
            })
            .when(*modal == Modal::AttachmentPreview, |d| {
                d.h(px(attachment_preview::MODAL_HEIGHT).min(available_height))
            })
            .max_h(available_height)
            .rounded(px(radius_xl()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .shadow_2xl()
            .overflow_hidden()
            // A phone shows dialogs as sheets from the bottom edge.
            .when(self.mobile.on, |d| {
                self.mobile_sheet_panel(d, modal, window)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .px_5()
                    .py_3()
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .when(*modal == Modal::Settings, |d| {
                        d.child(self.settings_place_controls(cx))
                    })
                    // A phone's sheets say Close in words, as its bars'
                    // Done and Cancel do.
                    .child(if self.mobile.on {
                        self.button(
                            "modal-close",
                            t!("ui-close-sheet"),
                            "",
                            Action::Close,
                            false,
                            cx,
                        )
                        .text_color(rgb(c.accent))
                        .bg(rgb(c.surface))
                    } else {
                        self.button(
                            "modal-close",
                            t!("ui-close-dialog"),
                            "close",
                            Action::Close,
                            false,
                            cx,
                        )
                    }),
            )
            .child(match modal {
                // Settings scrolls its own sections beside a fixed sidebar;
                // the original source scrolls its own lines.
                // A phone's picker keeps its own buttons in view and
                // scrolls only what is between them.
                Modal::Snooze(_) | Modal::FollowUp(_) if self.mobile.on => div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(mobile::GUTTER))
                    .pt_3()
                    .pb_3()
                    .flex()
                    .flex_col()
                    .child(content)
                    .into_any_element(),
                Modal::Settings
                | Modal::Original
                | Modal::PrintPreview
                | Modal::AttachmentPreview => div()
                    .id("modal-body")
                    .debug_selector(|| "modal-body".into())
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .flex()
                    // A phone's Original stacks its parts; as a row, the
                    // source's longest line set the width.
                    .when(self.mobile.on && *modal == Modal::Original, |d| {
                        d.flex_col()
                    })
                    .child(content)
                    .into_any_element(),
                Modal::Connect => panes::scroll_frame(
                    div()
                        .id("modal-content")
                        .track_scroll(&self.modal_scroll)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p_4()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(content),
                    &self.modal_scroll,
                )
                .into_any_element(),
                _ => panes::scroll_frame(
                    div()
                        .id("modal-content")
                        .track_scroll(&self.modal_scroll)
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p_5()
                        .child(content),
                    &self.modal_scroll,
                )
                .into_any_element(),
            });
        if !self.status.is_empty() && *modal != Modal::Connect {
            panel = panel.child(
                div()
                    .id("modal-status")
                    .max_h(px(48.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .px_5()
                    .pb_3()
                    .text_size(c.ts(12.))
                    .text_color(rgb(if self.error { c.danger } else { c.accent }))
                    .child(self.status.clone()),
            );
        }
        let mut footer = div()
            .flex_shrink_0()
            .flex_wrap()
            .border_t_1()
            .border_color(rgb(c.border))
            .px_5()
            .py_3()
            .flex()
            .items_center()
            .gap_2();
        if matches!(
            modal,
            Modal::Connect
                | Modal::Settings
                | Modal::Snooze(_)
                | Modal::FollowUp(_)
                | Modal::PrintPreview
                | Modal::AttachmentPreview
        ) {
            // These carry their own buttons.
            return self.modal_frame(panel, window, cx);
        } else if let Modal::LinkWarning(url) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "link-warning-copy",
                    t!("ui-copy-link"),
                    "",
                    Action::CopyText(url.clone()),
                    false,
                    cx,
                ))
                .child(self.button(
                    "link-warning-cancel",
                    t!("ui-go-back"),
                    "",
                    Action::Close,
                    true,
                    cx,
                ))
                .child(
                    self.button(
                        "link-warning-open",
                        t!("ui-open-anyway"),
                        "",
                        Action::OpenUrl(url.clone()),
                        false,
                        cx,
                    )
                    .text_color(rgb(c.danger)),
                );
        } else if let Modal::Confirm(confirm) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "confirm-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.danger_button("confirm-ok", &confirm.label, "", Action::Confirmed, cx));
        } else if let Modal::RemoveAccount(id) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "remove-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.danger_button(
                    "remove-confirm",
                    t!("ui-remove-2"),
                    "",
                    Action::Remove(id.clone()),
                    cx,
                ));
        } else if let Modal::DeleteFolder(id, name) = modal {
            let deleting = self.deleting_folders.contains(&(id.clone(), name.clone()));
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "delete-folder-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(
                    self.danger_button(
                        "delete-folder-confirm",
                        if deleting {
                            t!("ui-deleting")
                        } else {
                            t!("ui-delete-2")
                        },
                        "",
                        Action::ConfirmDeleteFolder(id.clone(), name.clone()),
                        cx,
                    )
                    .when(deleting, |d| d.opacity(0.7)),
                );
        } else if let Modal::Erase(erase) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "erase-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.danger_button(
                    "erase-confirm",
                    match erase {
                        Erase::Mail(_) => t!("ui-delete-2"),
                        Erase::Mailbox(_, Folder::Junk) => t!("ui-empty-spam-2"),
                        Erase::Mailbox(..) => t!("ui-empty-trash-2"),
                    },
                    "",
                    Action::ConfirmErase(erase.clone()),
                    cx,
                ));
        } else if *modal == Modal::Redirect {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "redirect-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.button(
                    "redirect-send",
                    t!("redirect-send"),
                    "corner-up-right",
                    Action::SendRedirect,
                    true,
                    cx,
                ));
        } else if let Modal::Local(m) = modal {
            footer = self.local_modal_footer(footer, m, cx);
        } else if *modal == Modal::MailboxSharing {
            footer = self.mailbox_sharing_footer(footer, cx);
        } else if *modal == Modal::PatchSeries {
            footer = self.patch_series_footer(footer, cx);
        } else if matches!(modal, Modal::NewLabel(_)) {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "new-label-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.button(
                    "new-label-save",
                    t!("ui-add-label"),
                    "",
                    Action::SaveLabel,
                    true,
                    cx,
                ));
        } else if let Modal::PassSignIn(id) = modal {
            // As signing in to a Proton Mail account again: Back past the
            // password, and the step's own button.
            footer = footer.child(div().flex_1());
            if self.proton_stage.is_some() {
                footer = footer.child(self.button(
                    "pass-sign-in-back",
                    if self.connecting {
                        t!("ui-cancel")
                    } else {
                        t!("ui-back")
                    },
                    "",
                    Action::ProtonBack,
                    false,
                    cx,
                ));
            }
            let label = if self.fwd_busy.contains(&format!("pass:{id}")) {
                Some(t!("proton-login-signing-in"))
            } else {
                self.proton_submit_label()
            };
            if let Some(label) = label {
                footer = footer.child(self.button(
                    "pass-sign-in-submit",
                    label,
                    "",
                    Action::SubmitPassSignIn(id.clone()),
                    true,
                    cx,
                ));
            }
        } else if let Modal::Reconnect(id) = modal {
            footer = footer.child(div().flex_1());
            if self.sign_in_retry && !self.connecting {
                footer = footer.child(self.button(
                    "reconnect-retry",
                    t!("ui-try-again"),
                    "",
                    Action::RetrySignIn,
                    false,
                    cx,
                ));
            }
            if self.proton_reconnecting().is_some() && self.proton_stage.is_some() {
                footer = footer.child(self.button(
                    "proton-back",
                    if self.connecting {
                        t!("ui-cancel")
                    } else {
                        t!("ui-back")
                    },
                    "",
                    Action::ProtonBack,
                    false,
                    cx,
                ));
            }
            let proton = self
                .proton_reconnecting()
                .and_then(|_| self.proton_submit_label().map(|l| (l, true)))
                .or_else(|| self.proton_reconnecting().map(|_| ("", false)));
            if proton == Some(("", false)) {
                // A security key alone: its own buttons.
            } else if let Some((label, _)) = proton {
                footer = footer.child(self.button(
                    "reconnect-submit",
                    label,
                    "",
                    Action::SubmitReconnect(id.clone()),
                    true,
                    cx,
                ));
            } else {
                footer = footer.child(self.button(
                    "reconnect-submit",
                    if !self.connecting {
                        t!("ui-sign-in-2")
                    } else if self.sign_in_step == SignInStep::Browser {
                        t!("ui-signing-in")
                    } else {
                        self.sign_in_step.label()
                    },
                    "",
                    Action::SubmitReconnect(id.clone()),
                    true,
                    cx,
                ));
            }
        } else {
            footer = footer.child(div().flex_1()).child(self.button(
                "done",
                t!("ui-done"),
                "",
                Action::Close,
                true,
                cx,
            ));
        }
        panel = panel.child(footer);
        self.modal_frame(panel, window, cx)
    }
    fn modal_frame(&self, panel: Stateful<Div>, window: &Window, cx: &Context<Self>) -> AnyElement {
        if self.mobile.on {
            return self.mobile_sheet_frame(panel, window, cx);
        }
        let corners = window::window_corners(window);
        let below_titlebar =
            self.modal == Some(Modal::Settings) && self.settings_place == SettingsPlace::Maximized;
        div()
            .occlude()
            .on_mouse_down(MouseButton::Left, swallow_press)
            .absolute()
            .inset_0()
            .when(below_titlebar, |d| d.top(px(TITLEBAR_HEIGHT)))
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(rgba(SCRIM))
            .flex()
            .items_center()
            .justify_center()
            .p(px(if below_titlebar {
                MAXIMIZED_MARGIN
            } else {
                16.
            }))
            .child(panel.with_animation(
                ("modal-enter", self.anim),
                Animation::new(Duration::from_millis(180)).with_easing(|t| 1. - (1. - t).powi(3)),
                |d, t| d.opacity(t).mt(px((1. - t) * 16.)),
            ))
            .into_any_element()
    }
}
impl MailApp {
    /// The emails' text zoom, as last set (1: their own size).
    fn text_zoom(&self) -> f32 {
        self.backend
            .store
            .preference(TEXT_ZOOM)
            .and_then(|z| z.parse::<f32>().ok())
            .unwrap_or(1.)
    }
    /// Emails one zoom step larger (1), smaller (-1), or at their own size
    /// (0); the step is kept for every email.
    fn step_text_zoom(&mut self, direction: i32, cx: &mut Context<Self>) {
        let next = next_text_zoom(self.text_zoom(), direction);
        let _ = self
            .backend
            .store
            .set_preference(TEXT_ZOOM, &next.to_string());
        self.html_view.update(cx, |v, cx| v.set_text_zoom(next, cx));
        self.notice(t!("ui-emails-at", round = (next * 100.).round()), false, cx);
    }
}

impl Render for MailApp {
    /// A frame; drawn again where it asked for a text field not made yet
    /// (`LazyInput`), once that field is made, so the frame shown has it.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn_with_fields(window, cx, |this, w, cx| {
            this.render_frame(w, cx).into_any_element()
        })
    }
}

impl MailApp {
    fn render_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // Developer config fields, after its values changed under them.
        self.reshow_config(window, cx);
        // The print or attachment preview replaced by another modal (or
        // closed other than through `close_modal`): its pages, document
        // and renderer go.
        if self.print_preview.is_some() && self.modal != Some(Modal::PrintPreview) {
            self.print_preview = None;
            self.print_preview_subscription = None;
        }
        if self.attachment_preview.is_some() && self.modal != Some(Modal::AttachmentPreview) {
            self.attachment_preview = None;
            self.attachment_preview_subscription = None;
            self.attachment_preview_item = None;
        }
        // Settings closed (however it was) with the theme editor open: its
        // unsaved theme stops being previewed.
        if self.theme_editor.is_some()
            && self.modal != Some(Modal::Settings)
            && self.settings_window.is_none()
        {
            self.theme_editor = None;
            self.apply_theme(window, cx);
        }
        self.apply_reveal(window, cx);
        self.apply_pending_place(window, cx);
        self.sync_item_editors(window, cx);
        self.apply_pending_new_alias(window, cx);
        if std::mem::take(&mut self.pending_assist_settings) {
            self.handle(Action::Settings, window, cx);
            self.handle(Action::SettingsPage(Page::LocalAi), window, cx);
        }
        self.apply_pending_listed(cx);
        self.sort_in_background(cx);
        self.judge_in_background(cx);
        self.fetch_server_order(cx);
        self.keep_list_live(cx);
        if !self.lock.locked
            && let Some(link) = self.pending_link.take()
        {
            match link.strip_prefix("open:") {
                Some(id) => self.open_message_window(id.to_owned(), window, cx),
                None => self.compose_mailto(&link, window, cx),
            }
        }
        // What Picacho was opened with: `mailto:` addresses, email files,
        // files shared to it. Tests take them where they ask: the queue is
        // the process's, and views drawn by tests running at once took one
        // another's.
        if !self.onboarding && !self.retired && !cfg!(test) {
            self.take_launch_requests(window, cx);
        }
        self.sync_nickname_input(window, cx);
        if std::mem::take(&mut self.menu_focus_pending) && self.menu.is_some() {
            window.focus(&self.menu_focus, cx);
        }
        SPINNING.with(|s| s.set(false));
        if self.lock.locked {
            let screen = if self.lock.setup_required() {
                self.lock_setup_screen(window, cx)
            } else {
                self.lock_screen(window, cx)
            };
            return self.with_closing_cover(screen, window, cx);
        }
        if self.lock.obscured {
            let cover = self.privacy_cover(window);
            return self.with_closing_cover(cover, window, cx);
        }
        let root = if self.mobile.on {
            self.mobile_root(window, cx)
        } else {
            self.root(window, cx)
        };
        let root = self.with_closing_cover(root, window, cx);
        // The email's images, once the reader no longer paints it.
        self.html_view.update(cx, |view, _| view.release(window));
        // And a Local Folders message's, once it's closed.
        self.release_local_html(window, cx);
        // Pictures previewed, or pasted into drafts, no longer shown.
        crate::display::textures::release(window, cx);
        self.keep_spinning(cx);
        root
    }
}
impl MailApp {
    /// Draws again in a moment while a spinner is shown, to turn it.
    fn keep_spinning(&mut self, cx: &mut Context<Self>) {
        if SPINNING.with(|s| s.get()) && !self.spin_scheduled {
            self.spin_scheduled = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SPIN_STEP).await;
                let _ = this.update(cx, |this, cx| {
                    this.spin_scheduled = false;
                    cx.notify();
                });
            })
            .detach();
        }
    }
}
impl MailApp {
    /// The notice toast at the lower right. Drawn above the composers
    /// (which sit in the same corner and used to cover it), beside the
    /// ones in their usual places where there is room, else above them.
    fn notice_toast(&self, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        if self.modal.is_some() || self.status.is_empty() || self.onboarding {
            return None;
        }
        let c = self.colors();
        let width = window::content_size(window).width;
        let (beside, above) = self.composer_corner(window, cx);
        let height = f32::from(window::content_size(window).height);
        let (right, bottom) = if f32::from(width) - beside - 20. >= 320. {
            (beside, 20.)
        } else {
            // Above them, though never past the top: a composer as tall as
            // the window keeps it over the composer's top, drawn on top.
            (
                20.,
                (above + 20.).min(height - TITLEBAR_HEIGHT - 96.).max(20.),
            )
        };
        Some(
            div()
                .id("notice-toast")
                .debug_selector(|| "notice-toast".into())
                .absolute()
                .bottom(px(bottom))
                .right(px(right))
                .max_w(px(500.).min((width - px(right + 20.)).max(px(0.))))
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .py_3()
                .rounded(px(radius_sm()))
                .bg(rgb(c.raised))
                .border_1()
                .border_color(rgb(c.border))
                .shadow_lg()
                .text_size(c.ts(12.))
                .text_color(rgb(if self.error { c.danger } else { c.text }))
                // Found by screen readers' review, and read by its text; it
                // was announced when it appeared (`notice_with`), so it is
                // no live region itself.
                .role(Role::Status)
                .aria_label(self.status.clone())
                .child(div().flex_1().min_w_0().child(self.status.clone()))
                // Undo, then a gap and a rule before the close button.
                .when(self.undo.is_some() && !self.error, |d| {
                    d.child(
                        self.button("toast-undo", t!("ui-undo"), "", Action::Undo, false, cx)
                            .h(px(28.))
                            .text_color(rgb(c.accent))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tooltip(|w, cx| {
                                Tooltip::new(shortcuts::tip(t!("ui-undo"), "undo", cx)).build(w, cx)
                            }),
                    )
                    .child(div().w(px(1.)).h(px(20.)).flex_shrink_0().bg(rgb(c.border)))
                })
                .child(self.button(
                    "dismiss",
                    t!("ui-dismiss-notification"),
                    "close",
                    Action::Dismiss,
                    false,
                    cx,
                ))
                .into_any_element(),
        )
    }
    fn root(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        // A drag only lasts while the button is held: a move without it
        // means the release was missed, and the drag would otherwise stay,
        // swallowing clicks, until the next one.
        let this = cx.weak_entity();
        let stray_drags = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && cx.has_active_drag() && !e.dragging() {
                        let _ = this.update(cx, |this, cx| this.cancel_stray_drag(window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0();
        div()
            .id("mail-app")
            .child(stray_drags)
            // Shortcuts of keys typed as they are (Gmail's `e`) work only
            // while no dialog is open: `shortcuts::GUARD`.
            .key_context(if self.browsing() {
                "Mail Browse"
            } else {
                "Mail"
            })
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .map(|d| window::window_frame(d, c, window))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(c.ts(14.))
            // None while closing: the window is going.
            .map(|d| {
                if self.closing.is_none() {
                    self.app_actions(d, cx)
                } else {
                    d
                }
            })
            .when(self.onboarding, |d| d.child(self.onboarding(window, cx)))
            .when(!self.onboarding, |d| self.main(d, window, cx))
            .map(|d| self.track_resize(d, cx))
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<ComposerDrag>, w, cx| {
                this.drag_composer(e, w, cx)
            }))
            .on_drag_move(
                cx.listener(|this, e: &DragMoveEvent<item_editors::ItemDrag>, w, cx| {
                    this.drag_item(e, w, cx)
                }),
            )
            .when(!self.onboarding, |d| {
                d.children(self.composer_layer(window, cx))
                    .children(self.item_editor_layer(window, cx))
            })
            .children(self.read_aloud_layer(window, cx))
            .children(self.notice_toast(window, cx))
            .when(self.modal.is_some(), |d| d.child(self.modal(window, cx)))
            .when(
                self.menu.as_ref().is_some_and(|m| m.window.is_none()),
                |d| d.child(self.popup_menu(window, cx)),
            )
            .children(self.palette_layer(window, cx))
            .children(announce::live_regions(window, cx))
    }
}
impl MailApp {
    /// The app's commands (menus and keyboard shortcuts), for the desktop
    /// window and the phone's alike: a tablet's hardware keyboard uses them.
    fn app_actions(&self, d: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        d.on_action(cx.listener(|this, _: &Compose, w, cx| this.new_compose(0, w, cx)))
            .on_action(cx.listener(|this, _: &ShowCommandPalette, w, cx| {
                this.handle(Action::Palette(palette::PaletteAction::Toggle), w, cx)
            }))
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.quit_app(cx)))
            .map(android_clipboard)
            .on_action(cx.listener(|this, _: &CloseWindow, w, cx| {
                if this.modal.is_some() {
                    this.close(w, cx);
                    return;
                }
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                if this.ask_to_close(w, cx) {
                    w.remove_window();
                }
                #[cfg(any(target_os = "android", target_os = "ios"))]
                if !this.sending {
                    this.persist_draft(cx);
                    w.remove_window();
                }
            }))
            .on_action(cx.listener(|this, _: &ShowHelp, w, cx| this.handle(Action::Help, w, cx)))
            .on_action(
                cx.listener(|this, _: &ShowAccounts, w, cx| this.handle(Action::Settings, w, cx)),
            )
            .on_action(cx.listener(|this, _: &Refresh, w, cx| this.handle(Action::Refresh, w, cx)))
            .on_action(cx.listener(|this, _: &Search, w, cx| {
                this.handle(Action::OpenSearch, w, cx);
            }))
            .on_action(cx.listener(|this, _: &FindInMessage, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Tools(tools::ToolAction::FindOpen), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ReadAloud, w, cx| {
                if this.modal.is_none() && !this.onboarding {
                    this.handle(
                        Action::ReadAloud(read_aloud::ReadAloudAction::Toggle),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &StopReadingAloud, w, cx| {
                this.handle(Action::ReadAloud(read_aloud::ReadAloudAction::Stop), w, cx);
            }))
            .on_action(cx.listener(|this, _: &ReadAloudFaster, w, cx| {
                this.handle(
                    Action::ReadAloud(read_aloud::ReadAloudAction::Faster),
                    w,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &ReadAloudSlower, w, cx| {
                this.handle(
                    Action::ReadAloud(read_aloud::ReadAloudAction::Slower),
                    w,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &PrintMessage, w, cx| {
                if this.modal.is_some() {
                    return;
                }
                // Messages picked in the list are printed together.
                if this.selecting && !this.selection.is_empty() && !this.mobile.on {
                    this.handle(Action::Tools(tools::ToolAction::PrintSelection), w, cx);
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Tools(tools::ToolAction::Print(id)), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SaveAsPdf, w, cx| {
                if this.modal.is_some() {
                    return;
                }
                // Messages picked in the list are saved together.
                if this.selecting && !this.selection.is_empty() {
                    let ids = this.selected_in_order();
                    this.handle(Action::Tools(tools::ToolAction::SavePdf(ids)), w, cx);
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Tools(tools::ToolAction::SavePdf(vec![id])), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PrintConversation, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(
                        Action::Tools(tools::ToolAction::PrintConversation(id)),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &SaveConversationAsPdf, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(
                        Action::Tools(tools::ToolAction::SaveConversationPdf(id)),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &ShowAttachmentBrowser, w, cx| {
                if this.modal.is_none() && !this.onboarding {
                    use calendar_views::{AppView, CalAction};
                    let action = if this.app_view == Some(AppView::Attachments) {
                        CalAction::Close
                    } else {
                        CalAction::Open(AppView::Attachments)
                    };
                    this.handle(Action::Calendar(action), w, cx);
                    if this.mobile.on && this.app_view.is_some() {
                        this.mobile.mailboxes = false;
                        this.mobile_pushed(cx);
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleContactPanel, w, cx| {
                if this.modal.is_none() && !this.mobile.on {
                    this.handle(
                        Action::ContactPanel(contact_panel::PanelAction::Toggle),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleThreads, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Organize(organize::OrgAction::ToggleThreaded), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Close, w, cx| this.close(w, cx)))
            .on_action(cx.listener(|this, _: &Next, _, cx| {
                if this.modal.is_none() {
                    this.next(1, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Previous, _, cx| {
                if this.modal.is_none() {
                    this.next(-1, cx)
                }
            }))
            // Undo (the Edit menu, Cmd/Ctrl+Z) outside a text field: puts
            // back the last move or snooze while its notice offers that.
            // A focused field handles it first, undoing its own typing.
            .on_action(cx.listener(|this, _: &gpui_component::input::Undo, _, cx| {
                if this.modal.is_none() && this.undo.is_some() {
                    this.undo(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Archive, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Move(Folder::Archive), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteMail, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Move(Folder::Trash), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Reply, w, cx| this.new_compose(1, w, cx)))
            .on_action(cx.listener(|this, _: &ToggleStar, w, cx| {
                if this.modal.is_some() {
                } else if !this.selection.is_empty() {
                    let star = !this.selection_all(|m| m.starred());
                    this.handle(Action::ApplySelection(Change::Star(star)), w, cx)
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Star(id), w, cx)
                }
            }))
            .on_action(
                cx.listener(|this, _: &ToggleTheme, w, cx| this.handle(Action::Theme, w, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleSidebar, w, cx| {
                if !this.onboarding {
                    this.handle(Action::ToggleSidebar, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &SelectAllMail, w, cx| {
                if this.modal.is_none() && !this.onboarding {
                    this.handle(Action::SelectAll, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ShowAbout, w, cx| this.handle(Action::About, w, cx)))
            .on_action(
                cx.listener(|this, _: &AddAccount, w, cx| this.handle(Action::Connect, w, cx)),
            )
            .on_action(cx.listener(|this, _: &ReplyAll, w, cx| this.new_compose(2, w, cx)))
            .on_action(cx.listener(|this, _: &ReplyList, w, cx| {
                if this.modal.is_none() {
                    this.new_compose(compose::REPLY_LIST, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ForwardMail, w, cx| this.new_compose(3, w, cx)))
            .on_action(cx.listener(|this, _: &RedirectMail, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(Action::Redirect(id), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &EditAsNew, w, cx| {
                if this.modal.is_none() {
                    this.new_compose(compose::EDIT_AS_NEW, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleRead, w, cx| {
                if this.modal.is_some() {
                } else if !this.selection.is_empty() {
                    let read = !this.selection_all(|m| !m.unread());
                    this.handle(Action::ApplySelection(Change::Read(read)), w, cx)
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Read(id), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &MoveToSpam, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Move(Folder::Junk), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &MarkAllRead, w, cx| {
                if let Some(id) = this.account.clone() {
                    let mailbox = this.mailbox();
                    this.handle(Action::MarkAllRead(id, mailbox), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &GoInbox, w, cx| this.go(Folder::Inbox, w, cx)))
            .on_action(cx.listener(|this, _: &GoStarred, w, cx| this.go(Folder::Starred, w, cx)))
            .on_action(cx.listener(|this, _: &GoSent, w, cx| this.go(Folder::Sent, w, cx)))
            .on_action(cx.listener(|this, _: &GoDrafts, w, cx| this.go(Folder::Drafts, w, cx)))
            .on_action(cx.listener(|this, _: &GoArchive, w, cx| this.go(Folder::Archive, w, cx)))
            .on_action(cx.listener(|this, _: &GoSpam, w, cx| this.go(Folder::Junk, w, cx)))
            .on_action(cx.listener(|this, _: &GoTrash, w, cx| this.go(Folder::Trash, w, cx)))
            .on_action(cx.listener(|this, _: &GoAllMail, w, cx| this.go(Folder::All, w, cx)))
            .on_action(cx.listener(|this, _: &NewTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::New(None)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &CloseTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::CloseActive), w, cx)
            }))
            .on_action(cx.listener(|this, _: &NextTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::Cycle(true)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &PreviousTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::Cycle(false)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &NextWorkspace, w, cx| {
                this.handle(Action::Workspaces(workspaces::WsAction::Cycle(true)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &PreviousWorkspace, w, cx| {
                this.handle(
                    Action::Workspaces(workspaces::WsAction::Cycle(false)),
                    w,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &ShowAllMail, w, cx| {
                this.handle(Action::SetFilter(Filter::All), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowUnread, w, cx| {
                this.handle(Action::SetFilter(Filter::Unread), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowStarred, w, cx| {
                this.handle(Action::SetFilter(Filter::Starred), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowAttachments, w, cx| {
                this.handle(Action::SetFilter(Filter::Attachments), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleQuickFilter, w, cx| {
                if this.modal.is_none() {
                    this.handle(
                        Action::QuickFilter(quick_filter::QuickAction::ToggleBar),
                        w,
                        cx,
                    )
                }
            }))
            .on_action(cx.listener(|this, _: &OpenInWindow, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(Action::OpenWindow(id), w, cx)
                }
            }))
            .on_action(cx.listener(|_, _: &Minimize, w, _| w.minimize_window()))
            .on_action(cx.listener(|_, _: &Zoom, w, _| w.zoom_window()))
            .on_action(cx.listener(|this, _: &LockApp, w, cx| {
                this.handle(Action::Lock(applock::LockAction::LockNow), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowWidget, w, cx| {
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                this.open_widget_window(w, cx);
                #[cfg(any(target_os = "android", target_os = "ios"))]
                let _ = (this, w, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.step_text_zoom(1, cx)))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.step_text_zoom(-1, cx)))
            .on_action(cx.listener(|this, _: &ActualSize, _, cx| this.step_text_zoom(0, cx)))
    }
}
/// GPUI's Android clipboard is the app's own: text fields' Paste first takes
/// what other apps copied, and their Copy and Cut hand it on (see
/// `android::clipboard_from_system`). Elsewhere GPUI uses the system's.
fn android_clipboard(d: Stateful<Div>) -> Stateful<Div> {
    #[cfg(target_os = "android")]
    {
        use gpui_component::input::{Copy, Cut, Paste};
        d.capture_action(|_: &Paste, _, cx| crate::android::clipboard_from_system(cx))
            .capture_action(|_: &Copy, _, cx| cx.defer(crate::android::clipboard_to_system))
            .capture_action(|_: &Cut, _, cx| cx.defer(crate::android::clipboard_to_system))
    }
    #[cfg(not(target_os = "android"))]
    d
}
impl MailApp {
    fn main(&self, d: Stateful<Div>, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        // The frame's width: in a window drawing its own decorations, the
        // window's is wider by its shadow band and borders, and panes sized
        // to it ran past the frame, cutting off the reader's right edge.
        let width = window::content_size(window).width;
        let single = width < px(900.);
        let compact = width < px(1180.);
        self.compact.set(compact);
        // Panes that paint their own background round the window's lower
        // corners they touch; GPUI clips children only to rectangles.
        let corners = window::window_corners(window);
        let show_sidebar = !(single && self.selected.is_some() && width < px(480.));
        // Subscriptions list senders in the middle and one sender's mail
        // (or a message of it) on the right.
        let open = if self.subs_open {
            self.subs_mail_open()
        } else {
            self.selected.is_some()
        };
        // The Summary, Calendar and Contacts take the list's and the
        // reader's place.
        let app_view = self.app_view.filter(|_| !self.summary_open);
        let show_list = (!single || !open) && !self.summary_open && app_view.is_none();
        let show_reader = (!single || open) && !self.summary_open && app_view.is_none();
        let list_corners = Corners {
            bottom_left: if show_sidebar {
                px(0.)
            } else {
                corners.bottom_left
            },
            bottom_right: if show_reader {
                px(0.)
            } else {
                corners.bottom_right
            },
            ..Corners::default()
        };
        let reader_corners = Corners {
            bottom_left: if show_sidebar || show_list {
                px(0.)
            } else {
                corners.bottom_left
            },
            bottom_right: corners.bottom_right,
            ..Corners::default()
        };
        let layout = self.layout(f32::from(width), compact);
        self.window_width.set(f32::from(width));
        let resizable = !single;
        // Settings → Rules & Layout: the reader below the list.
        let below = !single
            && !self.subs_open
            && !self.summary_open
            && app_view.is_none()
            && self.org.layout == crate::manage::organize::ReaderLayout::Below;
        let content_height = window::content_size(window).height - px(TITLEBAR_HEIGHT);
        d.child(self.topbar(window, cx)).child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(show_sidebar, |d| {
                    d.child(self.sidebar(layout.sidebar, layout.sidebar_collapsed, cx))
                })
                .when(show_sidebar && resizable && !compact, |d| {
                    d.child(self.resize_handle(Pane::Sidebar, cx))
                })
                .when(self.summary_open, |d| {
                    let corners = Corners {
                        bottom_left: if show_sidebar {
                            px(0.)
                        } else {
                            corners.bottom_left
                        },
                        bottom_right: corners.bottom_right,
                        ..Corners::default()
                    };
                    d.child(self.summary_page(single, corners, cx))
                })
                .when_some(app_view, |d, view| {
                    let corners = Corners {
                        bottom_left: if show_sidebar {
                            px(0.)
                        } else {
                            corners.bottom_left
                        },
                        bottom_right: corners.bottom_right,
                        ..Corners::default()
                    };
                    d.child(self.app_view_page(view, corners, cx))
                })
                .when(below, |d| {
                    let list_height = (content_height * 0.42).max(px(180.));
                    d.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(list_height)
                                    .flex_shrink_0()
                                    .flex()
                                    .border_b_1()
                                    .border_color(rgb(c.border))
                                    .child(self.message_list(true, Corners::default(), cx)),
                            )
                            .child(div().flex_1().min_h_0().flex().child(self.reader_pane(
                                None,
                                reader_corners,
                                window,
                                cx,
                            ))),
                    )
                })
                .when(show_list && !below, |d| {
                    d.child(if self.subs_open {
                        self.subscription_list(single, list_corners, cx)
                            .into_any_element()
                    } else {
                        self.message_list(single, list_corners, cx)
                            .into_any_element()
                    })
                })
                .when(show_reader && resizable && !below, |d| {
                    d.child(self.resize_handle(Pane::Reader, cx))
                })
                .when(show_reader && !below, |d| {
                    d.child(if self.subs_open {
                        // A collapsed reader still gives a sender's mail room.
                        let room = if self.reader_collapsed {
                            (f32::from(width) - layout.sidebar - LIST_MIN).max(panes::READER_MIN)
                        } else {
                            layout.reader
                        };
                        self.subscription_mail_pane(
                            resizable.then_some(room),
                            reader_corners,
                            single,
                            window,
                            cx,
                        )
                    } else {
                        self.reader_pane(
                            resizable.then_some(layout.reader),
                            reader_corners,
                            window,
                            cx,
                        )
                    })
                }),
        )
    }
}
/// Ends a left press on a layer drawn over the app (dialogs, floating
/// composers) once its own controls have had it. Selectable text views
/// check only their bounds, not what covers them, so without this a press
/// on the layer started a text selection in the email underneath.
fn swallow_press(_: &MouseDownEvent, _: &mut Window, cx: &mut App) {
    cx.stop_propagation()
}
/// The attachments a question about removing them names: the first few,
/// quoted and shortened, and how many more; "all of its attachments"
/// where none are listed yet (the message isn't downloaded).
pub(super) fn attachment_names(chosen: &[Attachment]) -> String {
    if chosen.is_empty() {
        return t!("ui-all-its-attachments").to_owned();
    }
    const SHOWN: usize = 5;
    let mut names: Vec<String> = chosen
        .iter()
        .take(SHOWN)
        .map(|a| {
            // A name as long as a message can make it, shortened.
            let name: String = a.name.chars().take(80).collect();
            let more = if a.name.chars().count() > 80 {
                "…"
            } else {
                ""
            };
            format!("“{name}{more}”")
        })
        .collect();
    if chosen.len() > SHOWN {
        names.push(t!(
            "ui-and-more-attachments",
            shown = fmt_count(chosen.len() - SHOWN)
        ));
    }
    names.join(", ")
}
/// What deleting `count` attachments did, with the room it freed where
/// that is worth saying (a kilobyte or more).
pub(super) fn deleted_text(count: usize, freed: u64) -> String {
    if freed >= 1024 {
        t!(
            "ui-attachments-deleted",
            count = count,
            shown = fmt_count(count),
            size = human_size(freed)
        )
    } else {
        t!(
            "ui-attachments-deleted-small",
            count = count,
            shown = fmt_count(count)
        )
    }
}
/// Whether `text` holds an email address (a name and address, or one
/// alone): text with a long unbreakable run, told apart by both its ends.
fn has_address(text: &str) -> bool {
    text.char_indices()
        .any(|(i, c)| c == '@' && i > 0 && text[i + 1..].contains('.'))
}

/// `text` on one line that never overflows its box: cut with "…" where
/// it doesn't fit, in the middle when it holds an email address (whose
/// start and domain tell one from another), else at its end.
pub(super) fn one_line(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    let address = has_address(&text);
    div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .map(|d| {
            if address {
                d.text_ellipsis_middle()
            } else {
                d.text_ellipsis()
            }
        })
        .child(text)
}

/// A file's size as attachments show it: B, KB, or MB with a decimal.
pub(super) fn human_size(bytes: u64) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => t!("ui-kb", kb = bytes / 1024),
        _ => t!(
            "ui-mb",
            mb = crate::i18n::decimal(bytes as f64 / 1_048_576., 1)
        ),
    }
}
/// A count with thousands separators: 12,345.
fn fmt_count(n: usize) -> String {
    let digits = n.to_string();
    // "1,234" in English; the language's own mark between thousands.
    let separator = t!("ui-thousands-separator");
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(separator);
        }
        out.push(ch);
    }
    out
}
/// What the reader's tracker indicator says: how many open-tracking pixels
/// weren't loaded, and the services they're from where known.
fn trackers_blocked_text(trackers: &super::html::BlockedTrackers) -> String {
    let (count, shown) = (trackers.count, fmt_count(trackers.count));
    // The services by name, then what else told them apart.
    let mut named: Vec<&str> = trackers.providers.clone();
    if trackers.listed {
        named.push(t!("reader-trackers-sites-you-blocked"));
    }
    if trackers.identifying {
        named.push(t!("reader-trackers-your-address"));
    }
    if named.is_empty() {
        t!("reader-trackers-blocked", count = count, shown = shown)
    } else {
        let providers = named.join(t!("reader-trackers-separator"));
        t!(
            "reader-trackers-blocked-from",
            count = count,
            shown = shown,
            providers = providers
        )
    }
}
/// A circular progress track starting at twelve o'clock.
fn ring(progress: f32, track: u32, fill: u32) -> Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds, _, w, _| {
            let center = bounds.center();
            let radius = bounds.size.width / px(1.) / 2. - 1.5;
            let arc = |from: f32, to: f32| {
                let mut path = PathBuilder::stroke(px(3.));
                let steps = ((to - from) * 64.).ceil().max(2.) as usize;
                for i in 0..=steps {
                    let a = std::f32::consts::TAU * (from + (to - from) * i as f32 / steps as f32)
                        - std::f32::consts::FRAC_PI_2;
                    let p = point(
                        center.x + px(radius * a.cos()),
                        center.y + px(radius * a.sin()),
                    );
                    if i == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                path.build()
            };
            if let Ok(path) = arc(0., 1.) {
                w.paint_path(path, rgb(track));
            }
            if progress > 0.
                && let Ok(path) = arc(0., progress.min(1.))
            {
                w.paint_path(path, rgb(fill));
            }
        },
    )
}
/// Overshooting ease-out. GPUI requires easing output within 0..=1, so apply
/// this inside an animator rather than with `with_easing`.
fn back_out(t: f32) -> f32 {
    let (c1, t) = (1.70158, t - 1.);
    1. + (c1 + 1.) * t.powi(3) + c1 * t.powi(2)
}
thread_local! {
    /// Set while a render draws a spinner, so the app keeps ticking it.
    static SPINNING: Cell<bool> = const { Cell::new(false) };
    /// Motion is reduced (Settings → General, or the system): spinners
    /// stand still.
    static STILL: Cell<bool> = const { Cell::new(false) };
    static SPIN_EPOCH: std::time::Instant = std::time::Instant::now();
}
/// What the search's code mail and package updates were worked out for
/// (`MailApp::load_mail_kinds`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct MailKindsRead {
    accounts: Vec<String>,
    /// Each account's list revision then.
    revisions: Vec<u64>,
    /// Tracking numbers confirmed by the model, and codes.
    parcel_model: bool,
    code_model: bool,
}

impl MailKindsRead {
    /// Whether `other` is for the same mail, read the same way, though
    /// the mail may have changed.
    fn same_way(&self, other: &Self) -> bool {
        self.accounts == other.accounts
            && self.parcel_model == other.parcel_model
            && self.code_model == other.code_model
    }
}

/// Spinners turn in steps on a slow clock instead of on every display frame:
/// each frame redraws the whole window, so a vsync spinner kept the CPU busy
/// for as long as a sync or download ran.
const SPIN_STEP: Duration = Duration::from_millis(70);
/// How long the closing cover takes to fade in.
const CLOSING_FADE: Duration = Duration::from_millis(160);
/// How much the closing cover blurs the window: the Gaussian's standard
/// deviation, in logical pixels.
const CLOSING_BLUR: f32 = 14.;
/// How long a notice offering Undo shows.
const UNDO_SHOWN: Duration = Duration::from_secs(8);
/// One breath of the closing cover's logo.
const CLOSING_BREATH: Duration = Duration::from_millis(1400);
/// The least time the closing cover shows, so it's seen rather than a
/// flicker when there's nothing to wait for.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const CLOSING_SHOWN: Duration = Duration::from_millis(450);
/// What the closing cover says (see `MailApp::begin_closing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
enum Closing {
    /// Picacho quits.
    Quit,
    /// The window closes and Picacho keeps running in the background.
    Background,
}
const SPIN_STEPS: u128 = 14;
/// The indexes of `messages` that `keep` keeps, in order. With `parallel`
/// and many messages, they are checked on several threads at once, each a
/// part of the list in turn. Searching text in every listed message is
/// bound by reading their strings from memory (about 10 ms for 68,000 on
/// one core, on each keystroke); eight cores do it in about 2.
/// How many rows of a long list are held (`MailApp::row_capacity`): the
/// rest are read from the store as they're scrolled to or asked for.
const HELD_ROWS: usize = 2_000;
/// How many rows not held an action reads as it's taken, on the window's
/// thread (`MailApp::wait_for_rows`); more are read off it first.
const READ_AT_ONCE: usize = 200;

/// Whether a listed message waits for its delivery (`InboxControl::
/// holds_with`), by its entry and verdict.
fn held(h: &crate::manage::delivery::Holding, e: &ListEntry, v: verdicts::Verdict) -> bool {
    crate::manage::inbox_control::InboxControl::holds_parts(
        h,
        e.folder,
        e.pending(),
        e.date,
        || v.vip(),
    )
}
fn spinner(size: f32, color: u32) -> impl IntoElement {
    let still = STILL.with(|s| s.get());
    if !still {
        SPINNING.with(|s| s.set(true));
    }
    let step = if still {
        0
    } else {
        SPIN_EPOCH.with(|e| e.elapsed().as_millis() / SPIN_STEP.as_millis()) % SPIN_STEPS
    };
    svg()
        .path("icons/loader-circle.svg")
        .size(px(size))
        .flex_shrink_0()
        .text_color(rgb(color))
        .with_transformation(Transformation::rotate(percentage(
            step as f32 / SPIN_STEPS as f32,
        )))
}
/// The closing cover's logo: it breathes (fades gently in and out) while
/// Picacho closes, still where motion is reduced.
fn closing_logo(color: u32, still: bool) -> AnyElement {
    let logo = icon_el("logo", 44., color);
    if still {
        return logo.into_any_element();
    }
    logo.with_animation(
        "closing-logo",
        Animation::new(CLOSING_BREATH).repeat(),
        |d, t| {
            // 1 at the start and end of each breath, dimmest halfway.
            let dip = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
            d.opacity(1. - 0.45 * dip)
        },
    )
    .into_any_element()
}
fn folder_icon(f: Folder) -> &'static str {
    match f {
        Folder::Inbox => "inbox",
        Folder::Starred => "star",
        Folder::Sent => "send",
        Folder::Drafts => "compose",
        Folder::Archive => "archive",
        Folder::Junk => "spam",
        Folder::Trash => "trash",
        Folder::Other => "folder",
        Folder::All => "all-mail",
    }
}
/// A text field on the app's background. Inputs otherwise take the theme's
/// background, which is transparent on Linux so `Root` does not paint square
/// corners under the rounded window frame. Disabled fields keep the theme's
/// muted fill.
fn field(input: Input, c: Colors, disabled: bool) -> Input {
    input
        .when(!disabled, |i| i.bg(rgb(c.bg)))
        // A phone's fields are a touch target tall, at its text size.
        .when(c.touch, |i| i.h(px(mobile::TOUCH)).text_size(c.ts(16.)))
}
/// A multi-line [`field`].
fn textarea_field(input: Textarea, c: Colors, disabled: bool) -> Textarea {
    input
        .when(!disabled, |i| i.bg(rgb(c.bg)))
        .when(c.touch, |i| i.text_size(c.ts(16.)))
}
/// A message's preview as the list shows it. Previews are cleaned when
/// made; any that still carry a character reference or invisible padding
/// (cached by an older version, say) are cleaned here.
fn preview(snippet: &str) -> String {
    let clean = snippet.is_ascii() && !snippet.contains('&');
    if clean {
        snippet.to_owned()
    } else {
        crate::sync::mime::snippet(snippet)
    }
}
fn icon_el(name: &str, size: f32, color: u32) -> Div {
    let path = if crate::display::assets::DRAWN.contains(&name) {
        format!("mail/{name}.svg")
    } else {
        format!("icons/{name}.svg")
    };
    div().size(px(size)).flex_shrink_0().child(
        svg()
            .path(SharedString::from(path))
            .size_full()
            .text_color(rgb(color))
            .mirror_in_rtl(mirrors_in_rtl(name)),
    )
}
/// Whether icon `name` points the way text reads (back and forward,
/// replying, sending, lists' bullets), and so is drawn mirrored in a
/// right-to-left layout. Icons of real-world things (a clock, a lock) or
/// that point up and down stay as they are.
pub(super) fn mirrors_in_rtl(name: &str) -> bool {
    matches!(
        name,
        "chevron-left"
            | "chevron-right"
            | "arrow-left"
            | "arrow-right"
            | "corner-up-right"
            | "reply"
            | "reply-all"
            | "reply-list"
            | "forward"
            | "answered"
            | "forwarded"
            | "send"
            | "undo"
            | "undo-2"
            | "redo"
            | "redo-2"
            | "list"
            | "list-ordered"
            | "indent"
            | "outdent"
            | "panel-left"
            | "panel-right"
            | "text"
    )
}
/// The space a popup menu keeps from the window frame, each side.
const MENU_MARGIN: f32 = 8.;
/// A menu's narrowest and widest.
const MENU_WIDTH: (f32, f32) = (200., 380.);
/// A menu's width: its longest label's, between `MENU_WIDTH`'s bounds.
/// How wide `text` is drawn on one line in the interface's font.
pub(super) fn text_width(window: &Window, text: &str, size: Pixels, weight: FontWeight) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: Font {
            weight,
            ..font(theme::ui_font())
        },
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    f32::from(
        window
            .text_system()
            .shape_line(SharedString::from(text.to_owned()), size, &[run], None)
            .width,
    )
}
/// A date field's text, and the moment (and whether it's a date) it was
/// read as.
type WhenHint = (String, Option<(i64, bool)>);
fn menu_width(entries: &[Entry], window: &Window) -> f32 {
    // Around the label: the border and padding (1 + 4 each side), a row's
    // padding (8 each side), its icon and gap (16 + 8), and the space after
    // the label (16); a pixel more so rounding never cuts a label short.
    const CHROME: f32 = 2. * (1. + 4. + 8.) + 16. + 8. + 16. + 1.;
    let font = font(theme::ui_font());
    let widest = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Item { label, .. } => Some(label),
            Entry::Separator => None,
        })
        .map(|label| {
            let run = TextRun {
                len: label.len(),
                font: font.clone(),
                color: black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            f32::from(
                window
                    .text_system()
                    .shape_line(label.clone(), px(13.), &[run], None)
                    .width,
            )
        })
        .fold(0., f32::max);
    (widest + CHROME).clamp(MENU_WIDTH.0, MENU_WIDTH.1)
}
/// Where a menu of `size` opened at `at` goes: there, moved only as far as
/// it takes to keep `MENU_MARGIN` inside the window's visible frame
/// (`insets` inside the `viewport`). A menu too big for it keeps its top
/// left corner in view. Right to left (`rtl`), the menu opens to the left
/// of `at`, and this is where its top right corner goes (`anchored` places
/// a right-to-left element from there), kept in view in turn.
fn menu_origin(
    at: Point<Pixels>,
    size: Size<Pixels>,
    viewport: Size<Pixels>,
    insets: Edges<Pixels>,
    rtl: bool,
) -> Point<Pixels> {
    let margin = px(MENU_MARGIN);
    let (left, top) = (insets.left + margin, insets.top + margin);
    let right = viewport.width - insets.right - margin;
    let bottom = viewport.height - insets.bottom - margin;
    let y = at.y.min(bottom - size.height).max(top);
    if rtl {
        point(at.x.max(left + size.width).min(right), y)
    } else {
        point(at.x.min(right - size.width).max(left), y)
    }
}
/// A popup menu's largest height and its rows' height, for a window frame
/// `viewport` tall: the menu fits when it can, with rows from 28 down to 22
/// points high; beyond that it scrolls.
fn menu_size(entries: &[Entry], viewport: f32) -> (f32, f32) {
    // The frame margin it keeps (each side), and its padding and border.
    const CHROME: f32 = 2. * MENU_MARGIN + 10.;
    const SEPARATOR: f32 = 9.;
    let items = entries
        .iter()
        .filter(|e| matches!(e, Entry::Item { .. }))
        .count() as f32;
    let separators = entries.len() as f32 - items;
    let available = (viewport - CHROME).max(120.);
    let row = if items == 0. {
        28.
    } else {
        ((available - separators * SEPARATOR) / items).clamp(22., 28.)
    };
    let needed = items * row + separators * SEPARATOR + 10.;
    (needed.min(available + 10.), row)
}
/// The look every switch shares, at any size: a track in the accent color
/// (on) or the border color, its white knob inset evenly, sliding across
/// when `slide` (the animation's key) is given. Settings' switches and the
/// reader's remote images switch were two designs.
fn switch_track(on: bool, (w, h): (f32, f32), slide: Option<u64>, c: Colors) -> AnyElement {
    let inset = if h <= 16. { 2. } else { 3. };
    let knob_size = h - 2. * inset;
    let (off, at) = (inset, w - inset - knob_size);
    let (from, to) = if on { (off, at) } else { (at, off) };
    let knob = div()
        .absolute()
        .top(px(inset))
        .size(px(knob_size))
        .rounded_full()
        .bg(rgb(0xffffff))
        .shadow_sm();
    let knob = match slide {
        Some(key) => knob
            .with_animation(
                ("switch-knob", key),
                Animation::new(Duration::from_millis(140)).with_easing(|t| 1. - (1. - t).powi(3)),
                move |d, t| d.left(px(from + (to - from) * t)),
            )
            .into_any_element(),
        None => knob.left(px(to)).into_any_element(),
    };
    div()
        .relative()
        .w(px(w))
        .h(px(h))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(if on { c.accent } else { c.border }))
        .child(knob)
        .into_any_element()
}
/// The alias a sent message went out as: its icon and address.
fn alias_tag(id: &str, alias: String, c: Colors) -> Stateful<Div> {
    let tip = t!("ui-sent-as", alias = alias);
    let selector = id.to_owned();
    div()
        .id(SharedString::from(id.to_owned()))
        .debug_selector(move || selector)
        .flex()
        .items_center()
        .gap_1()
        .min_w_0()
        .text_color(rgb(c.accent))
        .child(icon_el("alias", 11., c.accent))
        .child(div().min_w_0().truncate().child(alias))
        .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
}
/// A message the server has that is not listed yet: the row's shape, so the
/// list keeps its length and scrollbar while headers load.
fn placeholder_row(id: &str, c: Colors) -> Stateful<Div> {
    let bar = |width: f32, height: f32| {
        div()
            .w(relative(width))
            .h(px(height))
            .rounded(px(height / 2.))
            .bg(rgb(c.soft))
    };
    div()
        .id(SharedString::from(format!("row-{id}")))
        .debug_selector(|| "placeholder-row".into())
        .h(px(ROW_HEIGHT))
        .w_full()
        .pl(px(14.))
        .pr(px(18.))
        .py(px(11.))
        .border_b_1()
        .border_color(rgb(c.border))
        .flex()
        .items_start()
        .gap(px(12.))
        .bg(rgb(c.surface))
        .child(
            div()
                .size(px(36.))
                .flex_shrink_0()
                .rounded_full()
                .bg(rgb(c.soft)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(9.))
                .pt(px(4.))
                .child(bar(0.38, 10.))
                .child(bar(0.72, 9.))
                .child(bar(0.55, 9.)),
        )
}
/// A quiet, tinted note that explains a limitation before the form asks
/// for something, e.g. why only an app password is offered.
impl MailApp {
    /// While a Pinal sign-in waits for the browser: the confirmation code
    /// its consent screen shows, to match before allowing.
    pub(super) fn sign_in_code_note(&self) -> Option<AnyElement> {
        let code = self
            .sign_in_code
            .as_ref()
            .filter(|_| self.connecting && self.sign_in_step == SignInStep::Browser)?;
        Some(
            notice_box(
                t!("zero-access-confirmation-code", code = code.as_str()),
                self.colors(),
            )
            .id("sign-in-code")
            .debug_selector(|| "sign-in-code".into())
            .into_any_element(),
        )
    }
}
fn notice_box(text: impl Into<SharedString>, c: Colors) -> Div {
    let text: SharedString = text.into();
    div()
        .flex()
        .items_start()
        .gap_2()
        .p_3()
        .rounded(px(radius_sm()))
        .bg(rgb(c.soft))
        .text_size(c.ts(12.))
        .child(div().pt(px(1.)).child(icon_el("info", 14., c.accent)))
        .child(div().flex_1().min_w_0().child(text))
}
fn avatar(initials: &str, size: f32, index: usize, c: Colors) -> Div {
    let hue = Hue::person(index);
    let (bg, fg) = (hue.tint(c), hue.ink(c));
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_size(px(size * 0.31))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initials.to_owned())
}
fn date_short(ts: i64) -> String {
    use chrono::Datelike;
    let Some(date) = chrono::DateTime::from_timestamp(ts, 0) else {
        return String::new();
    };
    let now = chrono::Local::now();
    let local = date.with_timezone(&chrono::Local);
    if local.date_naive() == now.date_naive() {
        local.local(t!("dates-time"))
    } else if local.year() == now.year() {
        local.local(t!("dates-month-day"))
    } else {
        local.local(t!("dates-month-day-year"))
    }
}
#[cfg(test)]
#[::core::prelude::v1::test]
fn tooltips_are_spoken_without_their_shortcuts() {
    assert_eq!(spoken("@Hide sidebar · ⌃⌘S"), "Hide sidebar");
    assert_eq!(spoken("Archive"), "Archive");
    assert_eq!(spoken_keys("Archive"), None);
    assert!(spoken_keys("Save draft · ⌘S").is_some_and(|k| k.contains('S')));
}
#[cfg(test)]
#[::core::prelude::v1::test]
fn short_dates_name_the_year_only_when_it_differs() {
    use chrono::{Datelike, TimeZone};
    let now = chrono::Local::now();
    let at = |y: i32, m: u32| {
        chrono::Local
            .with_ymd_and_hms(y, m, 15, 12, 0, 0)
            .unwrap()
            .timestamp()
    };
    let earlier_month = if now.month() == 1 { 1 } else { now.month() - 1 };
    let this_year = date_short(at(now.year(), earlier_month));
    assert!(!this_year.contains(&now.year().to_string()), "{this_year}");
    let last_year = date_short(at(now.year() - 1, 6));
    assert!(
        last_year.ends_with(&format!(", {}", now.year() - 1)),
        "{last_year}"
    );
}
fn date_full(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|d| crate::i18n::dates::format(&d.with_timezone(&chrono::Local), t!("dates-full")))
        .unwrap_or_default()
}

/// A key binding whose `secondary-` modifier is Command on macOS and
/// Control elsewhere, as the running platform reports. (`KeyBinding::new`
/// no longer resolves `secondary-`, and panics on it.)
pub(super) fn key<A: gpui::Action>(
    cx: &App,
    keystrokes: &str,
    action: A,
    context: Option<&str>,
) -> KeyBinding {
    let context = context.map(|c| {
        std::rc::Rc::new(KeyBindingContextPredicate::parse(c).expect("a valid key context"))
    });
    KeyBinding::load(
        &shortcuts::for_gpui(keystrokes),
        Box::new(action),
        context,
        false,
        None,
        cx,
    )
    .expect("a valid keystroke")
}

/// The main and detached windows' key bindings from `path`, plus any
/// unparseable override warnings.
pub(super) fn app_bindings_from(
    path: &std::path::Path,
    cx: &App,
) -> (Vec<KeyBinding>, Vec<String>) {
    // The main window's, as the shortcuts file changes them.
    let (mut bindings, warnings) = shortcuts::bindings_from(path, cx);
    bindings.extend([
        key(cx, "secondary-w", CloseWindow, Some("Detached")),
        key(cx, "escape", Close, Some("Detached")),
        key(cx, "cmd-h", Hide, None),
        key(cx, "alt-cmd-h", HideOthers, None),
    ]);
    (bindings, warnings)
}

/// Lays every window out in the interface's direction
/// (`i18n::direction`): mirrored, right to left, for Arabic, Hebrew,
/// Persian or Urdu, or where Settings chose it.
pub(crate) fn apply_layout_direction(cx: &mut App) {
    cx.set_layout_direction(gpui_direction(crate::i18n::direction()));
}

/// GPUI's name for `direction`.
pub(crate) fn gpui_direction(direction: crate::i18n::Direction) -> gpui::LayoutDirection {
    match direction {
        crate::i18n::Direction::LeftToRight => gpui::LayoutDirection::LeftToRight,
        crate::i18n::Direction::RightToLeft => gpui::LayoutDirection::RightToLeft,
    }
}

/// The main and detached windows' key bindings.
#[cfg(test)]
fn app_bindings(cx: &App) -> Vec<KeyBinding> {
    app_bindings_from(&shortcuts::file_path(), cx).0
}

/// The app's backend for `store`, announcing the provider's own notices
/// (Proton's) as the window and the background monitor run it, and
/// Proton's pushes for the accounts that receive them. Every process that
/// opens the app's store (the window's, the background one, Android's
/// service) comes here, so pushes resume with the saved registration
/// whenever one starts.
pub fn new_backend(store: Arc<Store>) -> Arc<Backend> {
    let settings = store.clone();
    let backend = plain_backend(store);
    let fetching = Arc::downgrade(&backend);
    backend.on_proton_notice(|a, title, body| {
        if a.sync.notify {
            crate::display::notify::account_notice(&a.email, &a.id, title, body);
        }
    });
    backend.on_proton_push(move |a, pushed| match pushed {
        crate::manage::backend::ProtonPushed::NewMail {
            message,
            sender,
            subject,
        } => {
            // The push comes before the mail is synced: fetched now (off
            // the push's thread), it's in the inbox by the time the
            // notification is tapped, which then opens it rather than
            // waiting for the next check.
            //
            // The push names only the sender and subject, which can't tell
            // a watched conversation's reply: kept quiet by what they say,
            // it's looked at again once fetched (`late`, sent below with
            // the organizing settings and the subject to show when it is
            // to be checked again; dropped unsent when not).
            let (late, recheck) =
                std::sync::mpsc::sync_channel::<(crate::manage::organize::Organizing, String)>(1);
            let (backend, account, id) = (fetching.clone(), a.clone(), message.to_owned());
            let _ = std::thread::Builder::new()
                .name("proton-pushed-mail".into())
                .spawn(move || {
                    let Some(backend) = backend.upgrade() else {
                        return;
                    };
                    let Ok(Some(fetched)) = backend.fetch_notified(&account, &id) else {
                        return;
                    };
                    crate::display::notify::arrived(&account.id);
                    let Ok((org, subject)) = recheck.recv() else {
                        return;
                    };
                    if !fetched.unread || !org.forces(&fetched) {
                        return;
                    }
                    let gate = crate::manage::inbox_control::Gate::load(
                        &backend,
                        std::slice::from_ref(&account),
                    );
                    if gate.announces_with(&fetched, true, || {
                        crate::manage::categories::Content::quick(&fetched)
                    }) {
                        crate::display::notify::new_mail(
                            &account.email,
                            &account.id,
                            &id,
                            &[id.as_str()],
                            (&fetched.sender, &subject),
                            1,
                        );
                    }
                });
            // With codes hidden, a pushed subject never shows one (on the
            // lock screen): those the model finds in it, or, where it can't
            // load, every string shaped like a code, are hidden.
            let masked;
            let subject = if crate::manage::local_ai::otp_enabled(&settings) {
                let detector = crate::manage::local_ai::otp_detector(&settings).ok();
                let codes =
                    crate::manage::local_ai::otp::codes_to_hide(detector.as_ref(), subject, "");
                masked = crate::manage::local_ai::otp::mask(subject, &codes).into_owned();
                masked.as_str()
            } else {
                subject
            };
            // Blocked, muted, or filed away by a rule: not announced. (The
            // rules themselves apply once the inbox is checked.)
            let org = crate::manage::organize::Organizing::load(&settings);
            // Pushed as it arrives in the inbox: dated now, for scheduled
            // delivery (`manage::delivery`), which holds it till its time.
            let pushed = crate::manage::model::Mail {
                id: message.to_owned(),
                account: a.id.as_str().into(),
                sender: sender.to_owned().into(),
                from: sender.to_owned().into(),
                subject: subject.to_owned(),
                folder: crate::manage::model::Folder::Inbox,
                date: chrono::Utc::now().timestamp(),
                unread: true,
                ..Default::default()
            };
            // Kept quiet, but perhaps a watched conversation's reply: asked
            // again once fetched (blocked senders' and junk never are).
            let quiet_for_now = |org: crate::manage::organize::Organizing| {
                if !org.watched.is_empty() {
                    let _ = late.try_send((org, subject.to_owned()));
                }
            };
            if org.is_blocked(sender) {
                return;
            }
            if org.silenced(&pushed) {
                quiet_for_now(org);
                return;
            }
            // First-time senders wait in the Screener; VIPs, categories
            // kept silent and quiet hours decide the rest, the category
            // from what the sender and subject say.
            if let Some(backend) = fetching.upgrade() {
                // Junk, as the junk filter judges it from the sender and
                // subject: not announced (moved once the inbox is checked).
                let judge = crate::manage::junk::Judge::new(&backend);
                if judge
                    .judge_all(std::slice::from_ref(&pushed))
                    .contains(&pushed.id)
                {
                    return;
                }
                let gate =
                    crate::manage::inbox_control::Gate::load(&backend, std::slice::from_ref(a));
                // Held for its delivery: announced then, with what else
                // waited.
                if gate.holds(&pushed) {
                    crate::manage::delivery::note_held(&backend.store, [&pushed], pushed.date);
                    crate::manage::delivery::reschedule(&backend);
                    return;
                }
                if !gate.announces(&pushed, || {
                    crate::manage::categories::Content::quick(&pushed)
                }) {
                    quiet_for_now(org);
                    return;
                }
            }
            crate::display::notify::new_mail(
                &a.email,
                &a.id,
                message,
                &[message],
                (sender, subject),
                1,
            )
        }
        crate::manage::backend::ProtonPushed::Notice { from, body, url } => {
            crate::display::notify::account_notice_at(&a.email, &a.id, from, body, url)
        }
    });
    backend.reconcile_proton_push();
    backend
}

/// The backend for `store` with the settings every process that shows
/// something reads (what notifications may say, the interface's language),
/// but none of Proton's pushes: for a process that runs only a moment (the
/// command line's check while Picacho isn't running).
pub fn plain_backend(store: Arc<Store>) -> Arc<Backend> {
    // What notifications may say (Settings → Privacy), for every process
    // that shows them.
    crate::manage::applock::load_hiding(&store);
    // The interface's language, as Settings chose it (or the system's).
    crate::i18n::set_preference(store.preference(crate::i18n::PREFERENCE).as_deref());
    crate::i18n::set_outgoing(
        store
            .preference(crate::i18n::OUTGOING_PREFERENCE)
            .as_deref(),
    );
    crate::i18n::set_direction(
        store
            .preference(crate::i18n::DIRECTION_PREFERENCE)
            .as_deref(),
    );
    Arc::new(Backend::new(store))
}

/// Runs the app on this system's own GPUI platform. `instance` answers
/// later launches of Picacho (see `instance`).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn run(store: Arc<Store>, instance: Option<super::instance::Listener>) {
    // Closing the last window may leave Picacho running in the background;
    // the shell decides, and quits when it doesn't.
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    app.on_reopen(shell::open);
    start(app, move |cx| shell::launch(store, instance, cx));
}

/// Runs the recovery window (`recovery`) when the store in `path` couldn't
/// be opened, with `error`; once it opens, Picacho starts as `run` does.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn run_recovery(
    path: std::path::PathBuf,
    error: anyhow::Error,
    instance: Option<super::instance::Listener>,
) {
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    let dir = path.clone();
    let mut instance = Some(instance);
    let opener: recovery::Opener = Box::new(move || {
        let store = Arc::new(Store::open(&dir)?);
        let instance = instance.take().flatten();
        Ok(Box::new(move |cx: &mut App| shell::launch(store, instance, cx)) as recovery::Start)
    });
    // Once Picacho has started (its shell is up), as `run` does.
    app.on_reopen(|cx| {
        if cx.has_global::<shell::Shell>() {
            shell::open(cx);
        }
    });
    start(app, move |cx| {
        let opened = recovery::open(path, error, opener, cx);
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("Picacho: {e:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// Runs the Profile Manager (`profiles`) before Picacho starts: once a
/// profile is chosen, Picacho starts on it as `run` does (or hands it to a
/// Picacho already running it). `requests` go to the profile started.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn run_profile_manager(registry: crate::manage::profiles::Registry, requests: Vec<String>) {
    let app = gpui_platform::application().with_quit_mode(QuitMode::Explicit);
    app.on_reopen(|cx| {
        if cx.has_global::<shell::Shell>() {
            shell::open(cx);
        }
    });
    start(app, move |cx| {
        let opened = profiles::open(registry, requests, cx);
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("Picacho: {e:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// Runs the app on `app`'s platform (a phone's comes from its activity or
/// app delegate) with `backend`. On iOS this returns once the window is set
/// up to open; the host app's delegate then opens it
/// (`gpui_ios_did_finish_launching`).
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn run_on(app: Application, backend: Arc<Backend>) {
    start(app, move |cx| open_app_window(backend, cx));
}

/// Runs the recovery window (`recovery`) on a phone's platform when its
/// store couldn't be opened, with `error`. `open` tries again, and on
/// success gives the backend Picacho then opens with.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn run_recovery_on(
    app: Application,
    path: std::path::PathBuf,
    error: anyhow::Error,
    mut open: impl FnMut() -> anyhow::Result<Arc<Backend>> + 'static,
) {
    let opener: recovery::Opener = Box::new(move || {
        let backend = open()?;
        Ok(Box::new(move |cx: &mut App| open_app_window(backend, cx)) as recovery::Start)
    });
    start(app, move |cx| {
        let opened = recovery::open(path, error, opener, cx);
        cx.spawn(async move |_| {
            if let Err(e) = opened.await {
                log::error!("could not show the recovery window: {e:#}");
            }
        })
        .detach();
    });
}

/// Opens a phone's mail window; the app ends with it.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn open_app_window(backend: Arc<Backend>, cx: &mut App) {
    let opened = open_main_window(backend, cx);
    cx.spawn(async move |_| {
        opened.await.expect("Could not open the mail window");
    })
    .detach();
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    cx.activate(true);
}

/// Sets up the app, then runs `open` to open its window.
fn start(app: Application, open: impl FnOnce(&mut App) + 'static) {
    let app = app.with_assets(crate::display::assets::Assets);
    app.on_open_urls(crate::display::launch::opened);
    // A message chosen in Spotlight opens here, as a link to it would.
    #[cfg(target_os = "macos")]
    crate::manage::system_search::spotlight::handle_activities(
        c"GPUIApplicationDelegate",
        |link| {
            if let Some(request) = crate::display::launch::request(&link) {
                crate::display::launch::push(request);
            }
        },
    );
    super::desktop::register();
    #[cfg(windows)]
    super::windows::register_default_app_if_unclaimed();
    let launch = move |cx: &mut gpui::App| {
        gpui_component::init(cx);
        prompt::install(cx);
        shortcuts::save_base(cx);
        #[cfg(all(feature = "stalls", target_os = "linux"))]
        stalls::start(cx);
        // What was kept of a window goes with it: its title, and what an
        // iPad's scene needed of it.
        cx.on_window_closed(|_, id| {
            window::forget_title(id);
            crate::display::scenes::forget(id);
        })
        .detach();
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.set_menus(menus());
        // `secondary` is Command on macOS and Control elsewhere. Bound the
        // way a changed shortcuts file is bound again, so the two never differ.
        shortcuts::reload(cx);
        // Phones have no shortcuts file to edit.
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        shortcuts::watch(cx);
        open(cx);
    };
    // UIKit owns iOS's run loop, so `run` returns at once there; keep the
    // app alive for as long as the process runs.
    #[cfg(target_os = "ios")]
    std::mem::forget(app.run_embedded(launch));
    #[cfg(not(target_os = "ios"))]
    app.run(launch);
}

/// The version About shows: "Beta Build" for the rolling beta (built with
/// `PICACHO_CHANNEL=beta`), otherwise "Version X.Y.Z".
pub(crate) fn version_label() -> String {
    match option_env!("PICACHO_CHANNEL") {
        Some("beta") => t!("ui-beta-build").into(),
        _ => t!("ui-version", version = env!("CARGO_PKG_VERSION")),
    }
}

/// Picacho's open source repository.
pub(crate) const REPO_URL: &str = "https://github.com/pinaltech/Picacho";
/// Picacho's website.
pub(crate) const WEBSITE_URL: &str = "https://pinal.tech/apps/picacho";

/// Opens the main window with a new mail view on `backend`.
fn open_main_window(
    backend: Arc<Backend>,
    cx: &mut App,
) -> Task<anyhow::Result<(AnyWindowHandle, WeakEntity<MailApp>)>> {
    // A desktop previewing the phone presentation opens phone-sized.
    let (width, height) = if mobile::desktop_preview() {
        (390., 844.)
    } else {
        (1280., 820.)
    };
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let created: Rc<std::cell::RefCell<Option<WeakEntity<MailApp>>>> = Rc::default();
    let view_slot = created.clone();
    let window = cx.open_window(
        WindowOptions {
            // A phone's window is the whole screen.
            window_bounds: (!cfg!(any(target_os = "android", target_os = "ios")))
                .then_some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(360.), px(320.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Picacho".into()),
                // macOS draws the window buttons over the app's own bar.
                appears_transparent: cfg!(target_os = "macos"),
                traffic_light_position: Some(point(px(13.), px(12.))),
            }),
            // Draw the title bar ourselves on Linux so the topbar is the
            // window's title bar (GNOME never offers server decorations).
            window_decorations: cfg!(any(target_os = "linux", target_os = "freebsd"))
                .then_some(WindowDecorations::Client),
            app_id: Some(super::desktop::APP_ID.into()),
            ..Default::default()
        },
        move |window, cx| {
            let view = cx.new(|cx| MailApp::with_backend(backend, window, cx));
            *view_slot.borrow_mut() = Some(view.downgrade());
            {
                let focus = view.read(cx).focus.clone();
                focus.focus(window, cx);
            }
            let close_view = view.downgrade();
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            window.on_window_should_close(cx, move |window, cx| {
                close_view
                    .update(cx, |this, cx| this.ask_to_close(window, cx))
                    .unwrap_or(true)
            });
            #[cfg(any(target_os = "android", target_os = "ios"))]
            window.on_window_should_close(cx, move |_, cx| {
                close_view
                    .update(cx, |this, cx| {
                        if this.sending {
                            this.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
                            false
                        } else {
                            this.persist_draft(cx);
                            true
                        }
                    })
                    .unwrap_or(true)
            });
            cx.new(|cx| Root::new(view, window, cx))
        },
    );
    cx.spawn(async move |_| {
        let window = window.await?;
        let view = created
            .borrow_mut()
            .take()
            .ok_or_else(|| anyhow::anyhow!("the mail window opened without its view"))?;
        Ok((window.into(), view))
    })
}

/// The menu bar. On macOS the first menu is the application menu.
fn menus() -> Vec<Menu> {
    use gpui_component::input;
    let menu = |name: &str, items: Vec<MenuItem>| Menu {
        name: name.to_owned().into(),
        items,
        disabled: false,
    };
    vec![
        menu(
            "Picacho",
            vec![
                MenuItem::action(t!("ui-about-picacho-2"), ShowAbout),
                MenuItem::separator(),
                MenuItem::action(t!("ui-settings-2"), ShowAccounts),
                MenuItem::action(t!("ui-add-account-2"), AddAccount),
                MenuItem::separator(),
                MenuItem::action(t!("ui-lock-picacho"), LockApp),
                MenuItem::separator(),
                MenuItem::os_submenu(t!("ui-services"), SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action(t!("ui-hide-picacho"), Hide),
                MenuItem::action(t!("ui-hide-others"), HideOthers),
                MenuItem::action(t!("ui-show-all"), ShowAll),
                MenuItem::separator(),
                MenuItem::action(t!("ui-quit-picacho"), Quit),
            ],
        ),
        menu(
            t!("ui-file"),
            vec![
                MenuItem::action(t!("ui-new-message-3"), Compose),
                MenuItem::action(t!("ui-add-account-2"), AddAccount),
                MenuItem::separator(),
                MenuItem::action(t!("ui-check-for-new-mail"), Refresh),
                MenuItem::separator(),
                MenuItem::action(t!("ui-print"), PrintMessage),
                MenuItem::action(t!("print-print-conversation"), PrintConversation),
                MenuItem::action(t!("ui-save-as-pdf"), SaveAsPdf),
                MenuItem::action(t!("print-save-conversation-as-pdf"), SaveConversationAsPdf),
                MenuItem::separator(),
                MenuItem::action(t!("ui-close-window"), CloseWindow),
            ],
        ),
        menu(
            t!("ui-edit"),
            vec![
                MenuItem::os_action(t!("ui-undo"), input::Undo, OsAction::Undo),
                MenuItem::os_action(t!("ui-redo"), input::Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action(t!("ui-cut"), input::Cut, OsAction::Cut),
                MenuItem::os_action(t!("ui-copy"), input::Copy, OsAction::Copy),
                MenuItem::os_action(t!("ui-paste"), input::Paste, OsAction::Paste),
                MenuItem::os_action(t!("ui-select-all"), input::SelectAll, OsAction::SelectAll),
                MenuItem::separator(),
                MenuItem::action(t!("ui-find-in-message-2"), FindInMessage),
                MenuItem::action(t!("ui-search-mailbox"), Search),
            ],
        ),
        menu(
            t!("ui-view"),
            vec![
                MenuItem::action(t!("ui-all-messages"), ShowAllMail),
                MenuItem::action(t!("ui-unread"), ShowUnread),
                MenuItem::action(t!("ui-starred"), ShowStarred),
                MenuItem::action(t!("ui-has-attachments"), ShowAttachments),
                MenuItem::action(t!("quick-filter-quick-filter-bar"), ToggleQuickFilter),
                MenuItem::separator(),
                MenuItem::action(t!("ui-group-by-conversation"), ToggleThreads),
                MenuItem::separator(),
                MenuItem::action(t!("ui-toggle-sidebar"), ToggleSidebar),
                MenuItem::action(t!("ui-toggle-contact-panel"), ToggleContactPanel),
                MenuItem::action(t!("ui-browse-attachments"), ShowAttachmentBrowser),
                MenuItem::action(t!("ui-toggle-dark-mode"), ToggleTheme),
                MenuItem::separator(),
                MenuItem::action(t!("palette-command-palette-menu"), ShowCommandPalette),
                MenuItem::separator(),
                MenuItem::action(t!("ui-zoom-in"), ZoomIn),
                MenuItem::action(t!("ui-zoom-out"), ZoomOut),
                MenuItem::action(t!("ui-actual-size"), ActualSize),
            ],
        ),
        menu(
            t!("ui-mailbox"),
            vec![
                MenuItem::action(t!("ui-inbox"), GoInbox),
                MenuItem::action(t!("ui-starred"), GoStarred),
                MenuItem::action(t!("ui-sent"), GoSent),
                MenuItem::action(t!("ui-drafts"), GoDrafts),
                MenuItem::action(t!("ui-archive-2"), GoArchive),
                MenuItem::action(t!("ui-spam"), GoSpam),
                MenuItem::action(t!("ui-trash"), GoTrash),
                MenuItem::action(t!("ui-all-mail"), GoAllMail),
                MenuItem::separator(),
                MenuItem::action(t!("ui-mark-all-as-read"), MarkAllRead),
                MenuItem::action(t!("ui-refresh"), Refresh),
                MenuItem::separator(),
                MenuItem::action(t!("tabs-new-tab"), NewTab),
                MenuItem::action(t!("tabs-close-tab"), CloseTab),
                MenuItem::action(t!("tabs-next-tab"), NextTab),
                MenuItem::action(t!("tabs-previous-tab"), PreviousTab),
            ],
        ),
        menu(
            t!("ui-message"),
            vec![
                MenuItem::action(t!("ui-reply"), Reply),
                MenuItem::action(t!("ui-reply-all"), ReplyAll),
                MenuItem::action(t!("ui-reply-list"), ReplyList),
                MenuItem::action(t!("ui-forward"), ForwardMail),
                MenuItem::action(t!("redirect-menu"), RedirectMail),
                MenuItem::action(t!("ui-edit-as-new"), EditAsNew),
                MenuItem::separator(),
                MenuItem::action(t!("ui-mark-as-read-unread"), ToggleRead),
                MenuItem::action(t!("ui-star-unstar"), ToggleStar),
                MenuItem::separator(),
                MenuItem::action(t!("ui-archive-2"), Archive),
                MenuItem::action(t!("ui-move-to-spam-2"), MoveToSpam),
                MenuItem::action(t!("ui-move-to-trash-2"), DeleteMail),
                MenuItem::separator(),
                MenuItem::action(t!("ui-next-message"), Next),
                MenuItem::action(t!("ui-previous-message"), Previous),
                MenuItem::separator(),
                MenuItem::action(t!("ui-send"), SendMail),
            ],
        ),
        menu(
            t!("ui-window"),
            vec![
                MenuItem::action(t!("ui-minimize"), Minimize),
                MenuItem::action(t!("ui-zoom"), Zoom),
                MenuItem::separator(),
                MenuItem::action(t!("ui-desktop-widget"), ShowWidget),
            ],
        ),
        menu(
            t!("ui-help"),
            vec![MenuItem::action(t!("ui-keyboard-shortcuts"), ShowHelp)],
        ),
    ]
}

fn plain_markdown(text: &str) -> String {
    let mut result = String::with_capacity(text.len() + 100);
    // GPUI Component 0.5's native renderer drops markdown hard breaks and
    // paragraph margins in fit-content mode. Keep literal soft line breaks,
    // with a non-breaking space on empty lines to preserve plain email spacing.
    let text = text.replace("\r\n", "\n").replace("\n\n", "\n\u{00a0}\n");
    let escape = |out: &mut String, words: &str| {
        for ch in words.chars() {
            if "\\`*_{}[]<>()#+-.!|>".contains(ch) {
                out.push('\\');
            }
            out.push(ch);
        }
    };
    // Links go out as autolinks in angle brackets, which Markdown takes
    // literally: escaped, a bare link would keep the backslashes in its
    // address (GFM's literal autolinks don't read escapes).
    let mut rest = text.as_str();
    while let Some((start, end)) = plain_link(rest) {
        escape(&mut result, &rest[..start]);
        let link = &rest[start..end];
        if link.starts_with("www.") {
            result.push('[');
            escape(&mut result, link);
            result.push_str("](<http://");
            result.push_str(link);
            result.push_str(">)");
        } else {
            result.push('<');
            result.push_str(link);
            result.push('>');
        }
        rest = &rest[end..];
    }
    escape(&mut result, rest);
    result
}

/// The first link in plain text, as byte offsets: from a scheme
/// (`https://`, `mailto:`…) or `www.` at the start of a word, to the next
/// space, without the punctuation that ends a sentence or an unmatched
/// closing bracket.
fn plain_link(text: &str) -> Option<(usize, usize)> {
    const STARTS: [&str; 6] = [
        "https://", "http://", "ftp://", "mailto:", "www.", "ftps://",
    ];
    // ASCII lowercasing keeps byte offsets.
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while from < text.len() {
        let (offset, prefix) = STARTS
            .iter()
            .filter_map(|p| lower[from..].find(p).map(|i| (from + i, *p)))
            .min_by_key(|(i, _)| *i)?;
        let after_word = text[..offset].chars().next_back().is_none_or(|c| {
            !c.is_alphanumeric() && !matches!(c, '@' | '.' | '/' | ':' | '-' | '_')
        });
        let tail = &text[offset..];
        let mut end = tail
            .find(|c: char| {
                c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '`')
            })
            .unwrap_or(tail.len());
        // Trailing punctuation, and closing brackets the link didn't open.
        loop {
            let link = &tail[..end];
            let Some(last) = link.chars().next_back() else {
                break;
            };
            let unmatched = |open: char, close: char| {
                last == close && link.matches(close).count() > link.matches(open).count()
            };
            if matches!(
                last,
                '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' | '_' | '~'
            ) || unmatched('(', ')')
                || unmatched('[', ']')
                || unmatched('{', '}')
            {
                end -= last.len_utf8();
            } else {
                break;
            }
        }
        // A scheme or `www.` alone isn't a link.
        if after_word && end > prefix.len() && !tail[prefix.len()..end].starts_with(['.', '/']) {
            return Some((offset, offset + end));
        }
        from = offset + prefix.len();
    }
    None
}

#[cfg(test)]
mod plain_markdown_tests {
    use super::plain_markdown;

    #[test]
    fn links_keep_their_addresses() {
        assert_eq!(
            plain_markdown(
                "Read it at:\nhttps://addons.mozilla.org/addon/roseal/reviews/2797911/\n"
            ),
            "Read it at:\n<https://addons.mozilla.org/addon/roseal/reviews/2797911/>\n"
        );
        assert_eq!(
            plain_markdown("See (https://x.org/a_(b)), then www.y.com."),
            "See \\(<https://x.org/a_(b)>\\), then [www\\.y\\.com](<http://www.y.com>)\\."
        );
        assert_eq!(plain_markdown("a.b_c"), "a\\.b\\_c");
        assert_eq!(plain_markdown("not https:// alone"), "not https:// alone");
    }
}

/// The open message's details, read from its original source.
struct MessageInfo {
    id: String,
    /// None while loading.
    result: Option<Result<Rc<Original>, String>>,
}
/// A message's original source, prepared for display.
pub(super) struct Original {
    details: crate::sync::mime::Details,
    raw: Vec<u8>,
    /// The whole source, its header block, and its decoded HTML part (if
    /// it has one), each with its display lines, wrapped so every row has
    /// the same height: shared with the list drawing them, not copied for
    /// it each frame.
    source: (SharedString, Arc<Vec<SharedString>>),
    headers: (SharedString, Arc<Vec<SharedString>>),
    html: Option<(SharedString, Arc<Vec<SharedString>>)>,
}
impl Original {
    const WRAP: usize = 110;
    fn new(details: crate::sync::mime::Details, raw: &[u8]) -> Self {
        let text = String::from_utf8_lossy(raw).into_owned();
        // Headers end at the first blank line.
        let end = [text.find("\r\n\r\n"), text.find("\n\n")]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(text.len());
        let headers = text[..end].to_owned();
        let html = mailparse::parse_mail(raw).ok().and_then(|p| {
            let mut leaves = Vec::new();
            crate::sync::mime::collect_leaves(&p, &mut leaves);
            leaves
                .iter()
                .find(|l| l.ctype.mimetype.eq_ignore_ascii_case("text/html"))
                .and_then(|l| l.get_body().ok())
        });
        Self {
            details,
            raw: raw.to_vec(),
            headers: Self::prepare(headers),
            html: html.map(Self::prepare),
            source: Self::prepare(text),
        }
    }
    fn prepare(text: String) -> (SharedString, Arc<Vec<SharedString>>) {
        let mut lines = Vec::new();
        for line in text.lines() {
            let chars: Vec<char> = line.chars().collect();
            if chars.is_empty() {
                lines.push(SharedString::default());
            }
            for chunk in chars.chunks(Self::WRAP) {
                lines.push(chunk.iter().collect::<String>().into());
            }
        }
        (text.into(), Arc::new(lines))
    }
    /// A view's text and lines; `None` for HTML when there is none.
    pub(super) fn view(
        &self,
        view: SourceView,
    ) -> Option<(&SharedString, &Arc<Vec<SharedString>>)> {
        let (text, lines) = match view {
            SourceView::Headers => &self.headers,
            SourceView::Html => self.html.as_ref()?,
            SourceView::Original => &self.source,
        };
        Some((text, lines))
    }
}
trait IfEmpty {
    fn if_empty<'a>(&'a self, other: &'a str) -> &'a str;
}
impl IfEmpty for str {
    fn if_empty<'a>(&'a self, other: &'a str) -> &'a str {
        if self.is_empty() { other } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui::*` exports a `test` macro that would shadow the built-in one.
    use std::prelude::v1::test;

    #[test]
    fn original_splits_headers_and_html() {
        let raw = b"From: a@example.com\r\nSubject: Hi\r\nContent-Type: multipart/alternative; boundary=X\r\n\r\n--X\r\nContent-Type: text/plain\r\n\r\nHello\r\n--X\r\nContent-Type: text/html\r\n\r\n<p>Hello</p>\r\n--X--\r\n";
        let o = Original::new(Default::default(), raw);
        let (headers, _) = o.view(SourceView::Headers).unwrap();
        assert!(headers.starts_with("From: a@example.com"));
        assert!(headers.contains("boundary=X"));
        assert!(!headers.contains("Hello"));
        let (html, _) = o.view(SourceView::Html).unwrap();
        assert_eq!(html.trim(), "<p>Hello</p>");
        let (source, _) = o.view(SourceView::Original).unwrap();
        assert_eq!(source.as_bytes(), raw);
        let plain = Original::new(Default::default(), b"Subject: Hi\r\n\r\nJust text\r\n");
        assert!(plain.view(SourceView::Html).is_none());
    }

    #[gpui::test]
    fn every_key_binding_parses(cx: &mut TestAppContext) {
        // Launch binds these; a keystroke gpui can't parse panics there.
        cx.update(|cx| {
            assert!(!app_bindings(cx).is_empty());
            shortcuts::defaults_all_load(cx);
        });
    }

    pub(super) fn open(
        store: Arc<Store>,
        cx: &mut TestAppContext,
    ) -> (Entity<MailApp>, &mut VisualTestContext) {
        // Emails lay out on their own threads (html/worker.rs), whose
        // updates wake the window from outside the test scheduler.
        cx.executor().allow_parking();
        cx.update(gpui_component::init);
        let mut app = None;
        let window = cx.add_window(|w, cx| {
            let view = cx.new(|cx| MailApp::new(store, w, cx));
            app = Some(view.clone());
            Root::new(view, w, cx)
        });
        let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
        cx.run_until_parked();
        (app.unwrap(), cx)
    }
    /// Times what the window does on its own thread with a real cache
    /// (`PICACHO_BENCH_DIR`, a copy of a data folder; run offline). Not a
    /// check: `cargo test --release bench_window_thread -- --ignored --nocapture`.
    #[gpui::test]
    #[ignore]
    fn bench_window_thread(cx: &mut TestAppContext) {
        let Some(dir) = std::env::var_os("PICACHO_BENCH_DIR") else {
            return;
        };
        let store = Arc::new(Store::open(std::path::Path::new(&dir)).unwrap());
        let t = std::time::Instant::now();
        let (view, cx) = open(store, cx);
        eprintln!("BENCH open+parked {:?}", t.elapsed());
        let time = |label: &str,
                    view: &Entity<MailApp>,
                    cx: &mut VisualTestContext,
                    f: &dyn Fn(&mut MailApp, &mut Context<MailApp>)| {
            let mut best = Duration::MAX;
            for _ in 0..3 {
                let t = std::time::Instant::now();
                view.update(cx, |this, cx| f(this, cx));
                best = best.min(t.elapsed());
            }
            eprintln!("BENCH {label:<28} {best:?}");
        };
        let n = view.read_with(cx, |this, _| {
            (
                this.messages.len(),
                this.visible.len(),
                this.account.clone(),
            )
        });
        eprintln!("BENCH listed {n:?}");
        let t = std::time::Instant::now();
        frame(cx);
        eprintln!("BENCH frame {:?}", t.elapsed());
        time("apply_filter", &view, cx, &|this, cx| this.apply_filter(cx));
        time("sort_listed", &view, cx, &|this, _| {
            drop(this.sort_listed(false))
        });
        time("organize_rows", &view, cx, &|this, _| this.organize_rows());
        view.update(cx, |this, _| {
            this.sorting.tab = categories::Tab::Is(crate::manage::categories::Category::Primary)
        });
        time("apply_filter (Primary tab)", &view, cx, &|this, cx| {
            this.apply_filter(cx)
        });
        let shown = view.read_with(cx, |this, _| this.visible.len());
        eprintln!("BENCH primary rows {shown}");
        view.update(cx, |this, _| this.sorting.tab = categories::Tab::All);
        time("set_messages(clone)", &view, cx, &|this, cx| {
            let ms = this.messages.reusable();
            this.set_messages(ms, cx)
        });
        time("clone messages", &view, cx, &|this, _| {
            drop(this.messages.clone())
        });
        time("with_readable_previews", &view, cx, &|this, _| {
            drop(
                this.backend
                    .with_readable_previews(this.messages.reusable()),
            )
        });
        time("replace_account_lists", &view, cx, &|this, cx| {
            let Some(first) = this.scope.accounts.first().cloned() else {
                return;
            };
            let mine: Vec<MailRow> = this
                .messages
                .iter()
                .filter(|m| m.account == first)
                .cloned()
                .collect();
            let generation = this.load_generation;
            let built = views::Readying::holding_all().build(mine);
            let ok = this.replace_account_lists(generation, vec![(first, (0, 0), built)], cx);
            assert!(ok || this.listed.is_none());
        });
        time("refresh_counts", &view, cx, &|this, cx| {
            this.refresh_counts(cx)
        });
        time("note_inbox", &view, cx, &|this, _| {
            let Some(a) = this.accounts.first().cloned() else {
                return;
            };
            let ms: Vec<Mail> = this
                .messages
                .iter()
                .filter(|m| m.account == a.id)
                .take(100)
                .map(|m| m.to_mail())
                .collect();
            drop(this.note_inbox(&a.id, &ms));
        });
        for _ in 0..3 {
            let t = std::time::Instant::now();
            frame(cx);
            eprintln!("BENCH frame {:?}", t.elapsed());
        }
        // Sort the inbox into categories, off and on again.
        for round in 0..2 {
            let t = std::time::Instant::now();
            view.update_in(cx, |this, w, cx| {
                this.handle(
                    Action::Categories(categories::CatAction::ToggleEnabled),
                    w,
                    cx,
                )
            });
            let toggled = t.elapsed();
            let t = std::time::Instant::now();
            frame(cx);
            let drawn = t.elapsed();
            let t = std::time::Instant::now();
            cx.run_until_parked();
            let parked = t.elapsed();
            let t = std::time::Instant::now();
            frame(cx);
            eprintln!(
                "BENCH toggle {round}: handle {toggled:?}, frame {drawn:?}, parked {parked:?}, frame {:?}, on {}",
                t.elapsed(),
                view.read_with(cx, |this, _| this.sorting.prefs().enabled)
            );
        }
        // The same while the inbox category model looks closely at the
        // list in the background, as after launch.
        let (wanted, ai) = view.read_with(cx, |this, _| {
            let wanted: Vec<Mail> = this
                .messages
                .iter()
                .take(20_000)
                .map(|m| m.to_mail())
                .collect();
            (Arc::new(wanted), this.sorting.sorter.model())
        });
        eprintln!("BENCH model {}", ai.is_some());
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let looking = (0..2)
            .map(|_| {
                let (wanted, ai, stop) = (wanted.clone(), ai.clone(), stop.clone());
                std::thread::spawn(move || {
                    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                        for part in wanted.chunks(4000) {
                            drop(crate::manage::categories::look_closely(
                                &refs(part),
                                ai.as_deref(),
                            ));
                            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                                break;
                            }
                        }
                    }
                })
            })
            .collect::<Vec<_>>();
        std::thread::sleep(Duration::from_millis(500));
        time("LOOKING apply_filter", &view, cx, &|this, cx| {
            this.apply_filter(cx)
        });
        time("LOOKING set_messages(clone)", &view, cx, &|this, cx| {
            let ms = this.messages.reusable();
            this.set_messages(ms, cx)
        });
        time("LOOKING clone messages", &view, cx, &|this, _| {
            drop(this.messages.clone())
        });
        for _ in 0..3 {
            let t = std::time::Instant::now();
            frame(cx);
            eprintln!("BENCH LOOKING frame {:?}", t.elapsed());
        }
        let t = std::time::Instant::now();
        crate::manage::memory::release_unused();
        eprintln!("BENCH LOOKING malloc_trim {:?}", t.elapsed());
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        for t in looking {
            let _ = t.join();
        }
        let t = std::time::Instant::now();
        crate::manage::memory::release_unused();
        eprintln!("BENCH malloc_trim {:?}", t.elapsed());
    }
    /// A new, empty store. Its inbox isn't sorted into categories: tests
    /// of everything else count every inbox row, and the sample mail's
    /// newsletters would be in other tabs. Categories' own tests
    /// (`categories_tests.rs`) turn them on.
    pub(super) fn store() -> Arc<Store> {
        let dir = std::env::temp_dir().join(format!("mail-ui-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(Store::open(&dir).unwrap());
        let off = crate::manage::categories::Categorizing {
            enabled: false,
            ..Default::default()
        };
        store
            .set_preference(
                crate::manage::categories::PREFERENCE,
                &serde_json::to_string(&off).unwrap(),
            )
            .unwrap();
        store
    }
    pub(super) fn act(view: &Entity<MailApp>, action: Action, cx: &mut VisualTestContext) {
        view.update_in(cx, |this, w, cx| this.handle(action, w, cx));
        cx.run_until_parked();
    }
    fn type_email(view: &Entity<MailApp>, email: &str, cx: &mut VisualTestContext) {
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.form[EMAIL], email.to_owned(), w, cx)
        });
    }

    #[gpui::test]
    fn proton_is_bridge_alone_without_directs_registration(cx: &mut TestAppContext) {
        let (view, cx) = open(store(), cx);
        act(&view, Action::Start, cx);
        view.update(cx, |this, _| this.proton_direct = false);
        act(&view, Action::ChooseService(Service::Proton), cx);
        view.read_with(cx, |this, _| {
            assert!(this.step == Step::Credentials);
            assert_eq!(this.service, Service::ProtonBridge);
        });
        // The Direct tab can't be chosen either.
        act(&view, Action::ProtonMode(Service::Proton), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.service, Service::ProtonBridge)
        });
    }

    #[gpui::test]
    fn onboarding_offers_services_then_discovers_others(cx: &mut TestAppContext) {
        let (view, cx) = open(store(), cx);
        view.read_with(cx, |this, _| {
            assert!(this.onboarding);
            assert!(this.step == Step::Welcome);
        });
        act(&view, Action::Start, cx);
        view.read_with(cx, |this, _| assert!(this.step == Step::Provider));
        frame(cx);
        assert_eq!(
            cx.debug_bounds("service-Pinal").is_some(),
            cfg!(feature = "pinal"),
            "Pinal Mail is offered only with the pinal feature"
        );
        // Proton Mail is one item; Bridge is a tab inside it.
        assert!(cx.debug_bounds("service-Proton").is_some());
        assert!(cx.debug_bounds("service-ProtonBridge").is_none());
        // Password services use fixed servers and never ask for them.
        act(&view, Action::ChooseService(Service::ICloud), cx);
        view.read_with(cx, |this, cx| {
            assert!(this.step == Step::Credentials && !this.manual);
            assert_eq!(
                MailApp::value(&this.form[IMAP_HOST], cx),
                "imap.mail.me.com"
            );
            assert_eq!(this.setup_account(cx).smtp_port, 587);
        });
        // Validation stops before any network connection is attempted.
        act(&view, Action::SubmitAccount, cx);
        view.read_with(cx, |this, _| assert!(!this.connecting && this.error));
        // Proton Mail: Direct (Proton's API) first, with Bridge a tab away.
        act(&view, Action::SetupBack, cx);
        act(&view, Action::ChooseService(Service::Proton), cx);
        type_email(&view, "me@proton.me", cx);
        frame(cx);
        assert!(cx.debug_bounds("proton-mode-0").is_some());
        assert!(cx.debug_bounds("proton-mode-1").is_some());
        view.read_with(cx, |this, cx| {
            assert!(this.step == Step::Credentials && !this.manual);
            let a = this.setup_account(cx);
            assert_eq!(a.provider, Provider::Proton);
            assert_eq!(a.service, Service::Proton);
            assert!(!a.incoming_starttls && !a.oauth);
            assert!(a.validate().is_ok());
        });
        // No password: stopped here, before Proton is asked anything.
        act(&view, Action::SubmitAccount, cx);
        view.read_with(cx, |this, _| assert!(!this.connecting && this.error));
        act(&view, Action::ProtonMode(Service::ProtonBridge), cx);
        view.read_with(cx, |this, cx| {
            assert_eq!(this.service, Service::ProtonBridge);
            assert_eq!(MailApp::value(&this.form[EMAIL], cx), "me@proton.me");
            let a = this.setup_account(cx);
            assert!(a.incoming_starttls && a.incoming_port == 1143 && a.smtp_port == 1025);
            assert!(a.validate().is_ok());
        });
        act(&view, Action::ProtonMode(Service::Proton), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.service, Service::Proton);
            assert!(this.step == Step::Credentials);
        });
        // The steps after the password replace the form, and Back leaves them.
        view.update(cx, |this, _| {
            this.proton_stage = Some(ProtonStage::SecondFactor {
                code: true,
                key: true,
                pin: false,
            })
        });
        frame(cx);
        // The step names itself in the card's title, and the setup's own
        // link goes back to the password.
        view.read_with(cx, |this, _| {
            assert_eq!(
                this.proton_heading().map(|h| h.0),
                Some("Two-factor authentication")
            )
        });
        let first = KeyMethod::offered()[0];
        assert!(
            cx.debug_bounds(format!("proton-key-{first:?}").leak())
                .is_some()
        );
        view.read_with(cx, |this, _| {
            assert_eq!(this.proton_submit_label(), Some("Verify"))
        });
        // With a key alone, the key's buttons are the way on.
        view.update(cx, |this, _| {
            this.proton_stage = Some(ProtonStage::SecondFactor {
                code: false,
                key: true,
                pin: false,
            })
        });
        view.read_with(cx, |this, _| assert_eq!(this.proton_submit_label(), None));
        act(&view, Action::SetupBack, cx);
        view.read_with(cx, |this, _| {
            assert!(this.proton_stage.is_none());
            assert!(
                this.step == Step::Credentials,
                "Back from a step returns to the password"
            );
        });
        // Another provider: look the address up.
        act(&view, Action::SetupBack, cx);
        act(&view, Action::ChooseService(Service::Other), cx);
        view.read_with(cx, |this, _| assert!(this.step == Step::Email));
        type_email(&view, "not an address", cx);
        act(&view, Action::Discover, cx);
        view.read_with(cx, |this, _| {
            assert!(this.step == Step::Email, "invalid email must not advance");
            assert!(this.error);
        });
        // A Gmail address gets Gmail's sign-in; without a built-in Google
        // client that is an app password.
        type_email(&view, "someone@gmail.com", cx);
        act(&view, Action::Discover, cx);
        view.read_with(cx, |this, cx| {
            assert!(this.step == Step::Credentials);
            assert!(this.service == Service::Gmail && !this.manual);
            assert_eq!(MailApp::value(&this.form[IMAP_HOST], cx), "imap.gmail.com");
        });
        act(&view, Action::SetupBack, cx);
        // A Fastmail address gets Fastmail, over JMAP.
        act(&view, Action::ChooseService(Service::Other), cx);
        type_email(&view, "someone@fastmail.com", cx);
        act(&view, Action::Discover, cx);
        view.read_with(cx, |this, cx| {
            assert!(this.service == Service::Fastmail && this.provider == Provider::Jmap);
            let a = this.setup_account(cx);
            assert_eq!(a.provider, Provider::Jmap);
            assert_eq!(a.incoming_host, "api.fastmail.com");
            assert!(a.validate().is_ok());
        });
        act(&view, Action::SetupBack, cx);
        view.read_with(cx, |this, _| assert!(this.step == Step::Provider));
        act(&view, Action::ChooseService(Service::Other), cx);
        type_email(&view, "someone@no-such-domain.invalid", cx);
        act(&view, Action::Discover, cx);
        view.read_with(cx, |this, cx| {
            assert!(this.step == Step::Credentials);
            assert!(this.manual, "failed discovery shows server settings");
            assert!(this.provider == Provider::Imap);
            assert_eq!(
                MailApp::value(&this.form[IMAP_HOST], cx),
                "imap.no-such-domain.invalid"
            );
        });
        act(&view, Action::Protocol(Provider::Pop3), cx);
        view.read_with(cx, |this, cx| {
            assert_eq!(MailApp::value(&this.form[IMAP_PORT], cx), "995")
        });
        act(&view, Action::SubmitAccount, cx);
        view.read_with(cx, |this, _| {
            assert!(!this.connecting);
            assert!(this.error && this.onboarding);
        });
    }

    #[gpui::test]
    fn settings_change_theme_and_mailbox_sync(cx: &mut TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        act(&view, Action::Settings, cx);
        frame(cx);
        assert!(cx.debug_bounds("settings-general").is_some());
        act(&view, Action::SetAccent(Accent::Purple), cx);
        act(&view, Action::SetAppearance(Appearance::Dark), cx);
        view.read_with(cx, |this, _| {
            assert!(this.dark);
            assert_eq!(this.colors().accent, Accent::Purple.colors(true).0);
        });
        assert_eq!(store.preference("accent").as_deref(), Some("purple"));
        assert_eq!(store.preference("theme").as_deref(), Some("dark"));
        act(&view, Action::AccountSettings(first.clone()), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.page, Page::Account(first.clone()))
        });
        let sync = SyncSettings {
            days: 30,
            refresh_minutes: 15,
            notify: false,
            offline_days: 365,
            offline_attachments: true,
            offline_trim: true,
            proton_events_seconds: 60,
            proton_push: true,
            proton_alt_routing: false,
            subscribed_only: true,
            pop_delete_after_days: Some(14),
            pop_delete_with_local: true,
        };
        act(&view, Action::SetSync(first.clone(), sync), cx);
        let saved = store.accounts().unwrap();
        assert_eq!(saved.iter().find(|a| a.id == first).unwrap().sync, sync);
        // Adding an account opens the same provider list in a dialog.
        act(&view, Action::Connect, cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal == Some(Modal::Connect));
            assert!(this.step == Step::Provider);
        });
        frame(cx);
        assert_eq!(
            cx.debug_bounds("service-Pinal").is_some(),
            cfg!(feature = "pinal")
        );
        assert!(cx.debug_bounds("service-Gmail").is_some());
    }

    pub(super) fn two_accounts(
        cx: &mut TestAppContext,
    ) -> (Entity<MailApp>, &mut VisualTestContext, Arc<Store>) {
        let store = store();
        for (name, email) in [("Work", "work@example.com"), ("Home", "home@example.com")] {
            let mut a = Account::new(Provider::Imap);
            a.name = name.into();
            a.email = email.into();
            store.save_account(&a).unwrap();
            let mut mails = demo_mail();
            for m in &mut mails {
                m.account = a.id.as_str().into();
                m.id = format!("{}:{}", a.id, m.id);
            }
            store.save_messages(&mails).unwrap();
            store
                .save_folders(
                    &a.id,
                    &[RemoteFolder {
                        name: "INBOX/Receipts".into(),
                        label: "Receipts".into(),
                        depth: 0,
                        nestable: true,
                        subscribed: None,
                    }],
                )
                .unwrap();
        }
        let (view, cx) = open(store.clone(), cx);
        (view, cx, store)
    }
    /// Draws a fresh frame. The app no longer redraws on its own while idle,
    /// so ask for one, then dispatch a no-op mouse move: test windows draw
    /// before dispatching input.
    pub(super) fn frame(cx: &mut VisualTestContext) {
        cx.update(|w, _| w.refresh());
        cx.simulate_event(MouseMoveEvent {
            position: point(px(1.), px(1.)),
            pressed_button: None,
            modifiers: Modifiers::none(),
        });
    }
    pub(super) fn center(cx: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
        frame(cx);
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} was not rendered"))
            .center()
    }

    #[gpui::test]
    fn only_server_folders_offer_deleting(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let labels = |mailbox: Mailbox, cx: &mut VisualTestContext| {
            view.read_with(cx, |this, _| {
                this.mailbox_entries(&id, mailbox)
                    .into_iter()
                    .filter_map(|e| match e {
                        Entry::Item { label, .. } => Some(label.to_string()),
                        Entry::Separator => None,
                    })
                    .collect::<Vec<_>>()
            })
        };
        let receipts = labels(Mailbox::Remote("INBOX/Receipts".into()), cx);
        assert_eq!(receipts.last().map(String::as_str), Some("Delete Folder…"));
        for standard in [Folder::Inbox, Folder::Sent, Folder::Trash] {
            assert!(!labels(standard.into(), cx).contains(&"Delete Folder…".to_owned()));
        }
        // Choosing it asks in the app's own dialog; Cancel changes nothing.
        act(
            &view,
            Action::DeleteRemoteFolder(id.clone(), "INBOX/Receipts".into()),
            cx,
        );
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal == Some(Modal::DeleteFolder(id.clone(), "INBOX/Receipts".into())))
        });
        for part in [
            "modal-panel",
            "delete-folder",
            "delete-folder-confirm",
            "delete-folder-cancel",
        ] {
            assert!(cx.debug_bounds(part).is_some(), "{part}");
        }
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal.is_none());
            assert!(this.deleting_folders.is_empty());
        });
        // Standard folders don't open it.
        act(
            &view,
            Action::DeleteRemoteFolder(id.clone(), "INBOX".into()),
            cx,
        );
        view.read_with(cx, |this, _| assert!(this.modal.is_none()));
        // POP mailboxes have no folders on the server to delete.
        view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
        assert!(
            !labels(Mailbox::Remote("INBOX/Receipts".into()), cx)
                .contains(&"Delete Folder…".to_owned())
        );
    }

    /// JMAP folders: Move Folder To… offers the top level and the folders
    /// that take folders, but not the folder itself, those inside it, nor
    /// where it is; Subscribed shows the server's subscription; with Only
    /// Subscribed Folders, the sidebar and pickers leave out the others;
    /// and a moved folder is followed to its new path. IMAP folders are
    /// subscribed to from their menus too, but not moved.
    #[gpui::test]
    fn jmap_folders_move_and_subscribe_from_their_menus(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let items = |entries: Vec<Entry>| {
            entries
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, checked, .. } => Some((label.to_string(), checked)),
                    Entry::Separator => None,
                })
                .collect::<Vec<_>>()
        };
        let labels = |mailbox: Mailbox, cx: &mut VisualTestContext| {
            view.read_with(cx, |this, _| {
                items(this.mailbox_entries(&id, mailbox))
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect::<Vec<_>>()
            })
        };
        let receipts = labels(Mailbox::Remote("INBOX/Receipts".into()), cx);
        assert!(
            !receipts.iter().any(|l| l == "Move Folder To…"),
            "{receipts:?}"
        );
        assert!(receipts.iter().any(|l| l == "Subscribed"), "{receipts:?}");
        let folder = |name: &str, nestable: bool, subscribed: Option<bool>| RemoteFolder {
            name: name.into(),
            label: name.rsplit('/').next().unwrap().into(),
            depth: name.matches('/').count(),
            nestable,
            subscribed,
        };
        view.update(cx, |this, _| {
            this.accounts[0].provider = Provider::Jmap;
            this.folders.insert(
                id.clone(),
                vec![
                    folder("Personal", true, Some(true)),
                    folder("Reports", false, Some(true)),
                    folder("Work", true, Some(true)),
                    folder("Work/Clients", true, Some(false)),
                ],
            );
        });
        let clients = view.read_with(cx, |this, _| {
            items(this.mailbox_entries(&id, Mailbox::Remote("Work/Clients".into())))
        });
        assert!(clients.iter().any(|(l, _)| l == "Move Folder To…"));
        assert!(
            clients.contains(&("Subscribed".to_owned(), false)),
            "{clients:?}"
        );
        let work = view.read_with(cx, |this, _| {
            items(this.mailbox_entries(&id, Mailbox::Remote("Work".into())))
        });
        assert!(work.contains(&("Subscribed".to_owned(), true)), "{work:?}");
        view.read_with(cx, |this, _| {
            let destinations = |name: &str| {
                items(this.move_destinations(&id, name))
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect::<Vec<_>>()
            };
            // Not Work (where it is), nor Reports (which takes no folders).
            assert_eq!(destinations("Work/Clients"), ["Top Level", "Personal"]);
            // Already at the top, and not inside itself.
            assert_eq!(destinations("Work"), ["Personal"]);
        });
        // Refused here, nothing asked of the server: inside itself, a
        // folder that takes none, or where it already is.
        for parent in [Some("Work/Clients"), Some("Reports"), None] {
            act(
                &view,
                Action::RemoteFolders(remote_folders::FolderAction::Move(
                    id.clone(),
                    "Work".into(),
                    parent.map(str::to_owned),
                )),
                cx,
            );
            view.read_with(cx, |this, _| assert_eq!(this.busy, 0, "{parent:?}"));
        }
        // Only Subscribed Folders leaves Work/Clients out of the sidebar
        // and the folder picker, unless it's the one open.
        let names = |this: &MailApp| -> Vec<String> {
            this.folder_rows(&id)
                .into_iter()
                .filter_map(|r| match r {
                    tree::FolderRow::Folder(f) => Some(f.name),
                    tree::FolderRow::New { .. } => None,
                })
                .collect()
        };
        view.update(cx, |this, _| {
            assert!(names(this).contains(&"Work/Clients".to_owned()));
            this.accounts[0].sync.subscribed_only = true;
            assert!(this.hides_unsubscribed(&id));
            assert!(!names(this).contains(&"Work/Clients".to_owned()));
            // None subscribed to: all are shown.
            for f in this.folders.get_mut(&id).unwrap() {
                f.subscribed = Some(false);
            }
            assert!(!this.hides_unsubscribed(&id));
            assert_eq!(names(this).len(), 4);
        });
        // Moved under Personal: its place, favorites and the open folder
        // follow it.
        view.update_in(cx, |this, w, cx| {
            this.open_mailbox(
                Some(id.clone()),
                Mailbox::Remote("Work/Clients".into()),
                w,
                cx,
            );
            let change = crate::manage::backend::FolderChange {
                moved: vec![("Work/Clients".into(), "Personal/Clients".into())],
                folders: vec![
                    folder("Personal", true, Some(true)),
                    folder("Personal/Clients", true, Some(true)),
                    folder("Reports", false, Some(true)),
                    folder("Work", true, Some(true)),
                ],
            };
            this.folders_renamed(&id, &FolderEdit::Rename("Work/Clients".into()), &change, cx);
            this.unplace_folder(&id, "Personal/Clients");
            assert_eq!(this.mailbox(), Mailbox::Remote("Personal/Clients".into()));
            assert!(
                this.folders[&id]
                    .iter()
                    .any(|f| f.name == "Personal/Clients")
            );
            assert!(
                !this
                    .folder_order
                    .get(&id)
                    .is_some_and(|o| o.iter().any(|n| n == "Personal/Clients"))
            );
        });
    }

    #[gpui::test]
    fn server_folders_can_be_made_and_renamed(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let labels = |mailbox: Mailbox, cx: &mut VisualTestContext| {
            view.read_with(cx, |this, _| {
                this.mailbox_entries(&id, mailbox)
                    .into_iter()
                    .filter_map(|e| match e {
                        Entry::Item { label, .. } => Some(label.to_string()),
                        Entry::Separator => None,
                    })
                    .collect::<Vec<_>>()
            })
        };
        let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
        // The same entries as top folders: New Folder, Rename…, New Folder Inside.
        assert!(has(&labels(Folder::Inbox.into(), cx), "New Folder"));
        assert!(!has(&labels(Folder::Sent.into(), cx), "New Folder"));
        let receipts = labels(Mailbox::Remote("INBOX/Receipts".into()), cx);
        assert!(
            has(&receipts, "Rename…") && has(&receipts, "New Folder Inside"),
            "{receipts:?}"
        );
        // Renaming edits the name in place in the sidebar, with no dialog.
        act(
            &view,
            Action::RenameRemoteFolder(id.clone(), "INBOX/Receipts".into()),
            cx,
        );
        frame(cx);
        let rename = FolderEdit::Rename("INBOX/Receipts".into());
        view.read_with(cx, |this, cx| {
            assert!(this.modal.is_none());
            assert!(this.editing_folder(&id, &rename));
            assert_eq!(MailApp::value(&this.rename_input, cx), "Receipts");
        });
        assert!(
            cx.debug_bounds(Box::leak(
                format!("nav-{id}-remote:INBOX/Receipts").into_boxed_str()
            ))
            .is_some()
        );
        // Escape keeps the name; nothing goes to the server.
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, _| {
            assert!(this.folder_edit.is_none() && this.folder_saving.is_none());
            assert!(this.tree_ui.renaming.is_none());
        });
        // A new folder appears in place as "New Folder", its name selected.
        view.update(cx, |this, _| this.collapsed.insert(format!("folders:{id}")));
        act(&view, Action::NewRemoteFolder(id.clone(), None), cx);
        frame(cx);
        view.read_with(cx, |this, cx| {
            assert!(this.modal.is_none());
            assert!(this.editing_folder(&id, &FolderEdit::New(None)));
            assert_eq!(MailApp::value(&this.rename_input, cx), "New Folder");
            // Its folders opened to show it.
            assert!(!this.collapsed.contains(&format!("folders:{id}")));
        });
        assert!(
            cx.debug_bounds(Box::leak(format!("new-folder-{id}").into_boxed_str()))
                .is_some()
        );
        // Enter makes it on the server; the row shows the name meanwhile.
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.rename_input, "Travel", w, cx);
            this.commit_rename(w, cx);
            assert_eq!(
                this.folder_saving,
                Some((id.clone(), FolderEdit::New(None), "Travel".into()))
            );
            assert!(this.tree_ui.renaming.is_none());
        });
        // Draw without running tasks: the attempt would finish first.
        cx.update(|w, _| w.refresh());
        assert!(
            cx.debug_bounds(Box::leak(format!("new-folder-{id}").into_boxed_str()))
                .is_some()
        );
        // This account has no server here: the attempt ends, and says why.
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(this.folder_saving.is_none());
            assert!(this.error && this.status.contains("Couldn't create the folder"));
        });
        // Escape on a new folder still makes it, with its starting name, as
        // a top folder made with New Folder stays.
        view.update_in(cx, |this, w, cx| {
            this.handle(
                Action::NewRemoteFolder(id.clone(), Some("INBOX/Receipts".into())),
                w,
                cx,
            );
            assert!(this.editing_folder(&id, &FolderEdit::New(Some("INBOX/Receipts".into()))));
            this.handle(Action::Close, w, cx);
            assert_eq!(
                this.folder_saving,
                Some((
                    id.clone(),
                    FolderEdit::New(Some("INBOX/Receipts".into())),
                    "New Folder".into()
                ))
            );
        });
        cx.run_until_parked();
        // A new folder's row is where it stays: at the end of its level,
        // like a top folder's, not where its name sorts.
        let names = |this: &MailApp| -> Vec<String> {
            this.ordered_folders(&id)
                .into_iter()
                .map(|f| f.name)
                .collect()
        };
        let folder = |name: &str| RemoteFolder {
            name: name.into(),
            label: name.rsplit('/').next().unwrap().into(),
            depth: 0,
            nestable: true,
            subscribed: None,
        };
        view.update_in(cx, |this, w, cx| {
            this.folders
                .get_mut(&id)
                .unwrap()
                .push(folder("INBOX/Zebra"));
            this.handle(Action::NewRemoteFolder(id.clone(), None), w, cx);
            let rows = this.folder_rows(&id);
            assert!(matches!(
                rows.last(),
                Some(tree::FolderRow::New {
                    parent: None,
                    depth: 0
                })
            ));
            this.cancel_rename(w, cx);
            // The server made "Aardvark", which sorts first; it stays last.
            let change = crate::manage::backend::FolderChange {
                folders: vec![
                    folder("INBOX/Receipts"),
                    folder("INBOX/Zebra"),
                    folder("INBOX/Aardvark"),
                ],
                moved: vec![],
            };
            this.place_folders(&id, &FolderEdit::New(None), &change);
            this.folders.insert(id.clone(), change.folders);
            this.folder_saving = None;
            assert_eq!(
                names(this),
                ["INBOX/Receipts", "INBOX/Zebra", "INBOX/Aardvark"]
            );
            // Renamed, a folder keeps its place.
            let change = crate::manage::backend::FolderChange {
                folders: vec![
                    folder("INBOX/Zzz"),
                    folder("INBOX/Zebra"),
                    folder("INBOX/Aardvark"),
                ],
                moved: vec![("INBOX/Receipts".into(), "INBOX/Zzz".into())],
            };
            this.place_folders(&id, &FolderEdit::Rename("INBOX/Receipts".into()), &change);
            this.folders.insert(id.clone(), change.folders);
            assert_eq!(names(this), ["INBOX/Zzz", "INBOX/Zebra", "INBOX/Aardvark"]);
            // And it's remembered.
            let saved = this
                .backend
                .store
                .preference(&format!("folder_order:{id}"))
                .unwrap();
            assert_eq!(saved, r#"["INBOX/Zzz","INBOX/Zebra","INBOX/Aardvark"]"#);
        });
        // Standard folders can't be renamed.
        act(
            &view,
            Action::RenameRemoteFolder(id.clone(), "INBOX".into()),
            cx,
        );
        view.read_with(cx, |this, _| assert!(this.folder_edit.is_none()));
        // POP mailboxes have no folders on the server.
        view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
        assert!(!has(&labels(Folder::Inbox.into(), cx), "New Folder"));
        assert!(!has(
            &labels(Mailbox::Remote("INBOX/Receipts".into()), cx),
            "Rename…"
        ));
        act(&view, Action::NewRemoteFolder(id.clone(), None), cx);
        view.read_with(cx, |this, _| assert!(this.folder_edit.is_none()));
    }

    /// The list keeps the body of the open message only: one read before
    /// gives its text back, to be read from the cache when opened again.
    #[gpui::test]
    fn the_list_keeps_only_the_open_message_body(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let read = |id: &str, account: &str| Mail {
            id: id.into(),
            account: account.into(),
            body: "Read before".into(),
            html: "<p>Read before</p>".into(),
            ..Mail::default()
        };
        view.update(cx, |this, _| {
            this.messages =
                vec![read("w1", &work), read("w2", &work), read("demo", "nobody")].into();
            this.forget_bodies("w2");
            let bodies: Vec<bool> = this.messages.iter().map(|m| m.body.is_some()).collect();
            // w1 can be read again; w2 is open; "demo" has no account to read it from.
            assert_eq!(bodies, [false, true, true]);
            assert!(this.messages[0].html.is_none());
        });
    }

    #[gpui::test]
    fn mail_moves_into_server_folders_from_menus(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let (work, home) = view.read_with(cx, |this, _| {
            (this.accounts[0].id.clone(), this.accounts[1].id.clone())
        });
        let mail = |id: &str, account: &str, mailbox: Mailbox| {
            let mut m = Mail {
                id: id.into(),
                account: account.into(),
                from: "news@example.com".into(),
                ..Mail::default()
            };
            m.folder = mailbox.folder();
            if let Mailbox::Remote(name) = mailbox {
                m.remote_folder = name.into();
            }
            m
        };
        view.update(cx, |this, _| {
            this.folders.get_mut(&work).unwrap().push(RemoteFolder {
                name: "INBOX/Receipts/2026".into(),
                label: "2026".into(),
                depth: 1,
                nestable: true,
                subscribed: None,
            });
            this.messages = vec![
                mail("w1", &work, Folder::Inbox.into()),
                mail("w2", &work, Folder::Inbox.into()),
                mail("w3", &work, Mailbox::Remote("INBOX/Receipts".into())),
                mail("h1", &home, Folder::Inbox.into()),
            ]
            .into();
        });
        let labels = |entries: Vec<Entry>| -> Vec<String> {
            entries
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect()
        };
        let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
        view.read_with(cx, |this, _| {
            // One message: its menu offers the folders, nested as in the sidebar.
            assert!(has(&labels(this.mail_entries("w1")), "Move to Folder…"));
            let target = MoveTarget::Mail(vec!["w1".into()]);
            assert_eq!(
                labels(this.move_folder_entries(&target)),
                ["Receipts", "\u{2003}2026"]
            );
            match &this.move_folder_entries(&target)[0] {
                Entry::Item {
                    action: Action::Apply(ids, change),
                    ..
                } => {
                    assert_eq!(ids, &["w1".to_owned()]);
                    assert_eq!(change, &Change::MoveTo("INBOX/Receipts".into()));
                }
                _ => panic!("not a move"),
            }
            // Not the folder it is already in.
            let inside = MoveTarget::Mail(vec!["w3".into()]);
            assert_eq!(labels(this.move_folder_entries(&inside)), ["\u{2003}2026"]);
            // The other account has its own folders.
            assert!(has(&labels(this.mail_entries("h1")), "Move to Folder…"));
            // A subscription's mail moves all at once.
            let sub = MailSubscription {
                account: work.clone(),
                address: "news@example.com".into(),
                ..MailSubscription::default()
            };
            let entries = labels(this.subscription_entries(&sub));
            assert_eq!(
                entries.last().map(String::as_str),
                Some("Move All to Folder…")
            );
            match &this.move_folder_entries(&MoveTarget::Subscription(Box::new(sub.clone())))[0] {
                Entry::Item {
                    action: Action::ChangeSubscription(s, change),
                    ..
                } => {
                    assert_eq!(s.as_ref(), &sub);
                    assert_eq!(change, &Change::MoveTo("INBOX/Receipts".into()));
                }
                _ => panic!("not a move"),
            }
        });
        // Several selected messages from one account move together.
        view.update(cx, |this, _| {
            this.selection = ["w1".to_owned(), "w2".to_owned()].into_iter().collect();
        });
        view.read_with(cx, |this, _| {
            assert!(has(&labels(this.mail_entries("w1")), "Move 2 to Folder…"));
            assert!(matches!(
                &this.move_folder_entries(&MoveTarget::Selection)[0],
                Entry::Item {
                    action: Action::ApplySelection(Change::MoveTo(_)),
                    ..
                }
            ));
        });
        // Folders belong to one account: a selection across two has none.
        view.update(cx, |this, _| {
            this.selection = ["w1".to_owned(), "h1".to_owned()].into_iter().collect();
        });
        view.read_with(cx, |this, _| {
            assert!(!has(&labels(this.mail_entries("w1")), "Move 2 to Folder…"));
            assert!(this.move_folder_entries(&MoveTarget::Selection).is_empty());
        });
        // Choosing a folder moves the message out of the list at once.
        view.update(cx, |this, _| this.selection.clear());
        act(
            &view,
            Action::Apply(vec!["w1".into()], Change::MoveTo("INBOX/Receipts".into())),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert!(!this.messages.iter().any(|m| m.id == "w1"))
        });
        // POP mailboxes have no server folders.
        view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
        view.read_with(cx, |this, _| {
            assert!(!has(&labels(this.mail_entries("w2")), "Move to Folder…"));
        });
    }

    #[gpui::test]
    fn mail_copies_into_server_folders_from_menus(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let (work, home) = view.read_with(cx, |this, _| {
            (this.accounts[0].id.clone(), this.accounts[1].id.clone())
        });
        let mail = |id: &str, account: &str, mailbox: Mailbox| {
            let mut m = Mail {
                id: id.into(),
                account: account.into(),
                from: "news@example.com".into(),
                ..Mail::default()
            };
            m.folder = mailbox.folder();
            if let Mailbox::Remote(name) = mailbox {
                m.remote_folder = name.into();
            }
            m
        };
        view.update(cx, |this, cx| {
            this.load_generation += 1;
            this.folders.get_mut(&work).unwrap().push(RemoteFolder {
                name: "INBOX/Receipts/2026".into(),
                label: "2026".into(),
                depth: 1,
                nestable: true,
                subscribed: None,
            });
            this.messages = vec![
                mail("w1", &work, Folder::Inbox.into()),
                mail("w2", &work, Folder::Inbox.into()),
                mail("w3", &work, Mailbox::Remote("INBOX/Receipts".into())),
                mail("h1", &home, Folder::Inbox.into()),
            ]
            .into();
            this.filter(cx);
        });
        let labels = |entries: Vec<Entry>| -> Vec<String> {
            entries
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect()
        };
        let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
        view.read_with(cx, |this, _| {
            // One message: its menu offers copying, into the folders nested
            // as in the sidebar.
            assert!(has(&labels(this.mail_entries("w1")), "Copy to Folder…"));
            let target = MoveTarget::Mail(vec!["w1".into()]);
            assert_eq!(
                labels(this.copy_folder_entries(&target)),
                ["Receipts", "\u{2003}2026"]
            );
            match &this.copy_folder_entries(&target)[0] {
                Entry::Item {
                    action: Action::CopyToFolder(t, name),
                    ..
                } => {
                    assert_eq!(t, &target);
                    assert_eq!(name, "INBOX/Receipts");
                }
                _ => panic!("not a copy"),
            }
            // Not into the folder it is already in.
            let inside = MoveTarget::Mail(vec!["w3".into()]);
            assert_eq!(labels(this.copy_folder_entries(&inside)), ["\u{2003}2026"]);
            // A subscription's mail is only moved.
            let sub = MailSubscription {
                account: work.clone(),
                address: "news@example.com".into(),
                ..MailSubscription::default()
            };
            let sub = MoveTarget::Subscription(Box::new(sub));
            assert!(this.copy_folder_entries(&sub).is_empty());
            assert!(this.copy_folder_entry("Copy", sub).is_none());
        });
        // Several selected messages from one account are copied together.
        view.update(cx, |this, _| {
            this.selection = ["w1".to_owned(), "w2".to_owned()].into_iter().collect();
        });
        view.read_with(cx, |this, _| {
            assert!(has(&labels(this.mail_entries("w1")), "Copy 2 to Folder…"));
            assert!(matches!(
                &this.copy_folder_entries(&MoveTarget::Selection)[0],
                Entry::Item {
                    action: Action::CopyToFolder(MoveTarget::Selection, _),
                    ..
                }
            ));
        });
        // A selection across two accounts has no folders to copy into.
        view.update(cx, |this, _| {
            this.selection = ["w1".to_owned(), "h1".to_owned()].into_iter().collect();
        });
        view.read_with(cx, |this, _| {
            assert!(!has(&labels(this.mail_entries("w1")), "Copy 2 to Folder…"));
            assert!(this.copy_folder_entries(&MoveTarget::Selection).is_empty());
        });
        view.update(cx, |this, _| {
            this.selection.clear();
            this.status.clear();
        });
        // A folder the account doesn't have is ignored.
        act(
            &view,
            Action::CopyToFolder(MoveTarget::Mail(vec!["w1".into()]), "INBOX/Gone".into()),
            cx,
        );
        view.read_with(cx, |this, _| assert!(this.status.is_empty()));
        // So is copying mail into the folder it's in.
        act(
            &view,
            Action::CopyToFolder(MoveTarget::Mail(vec!["w3".into()]), "INBOX/Receipts".into()),
            cx,
        );
        view.read_with(cx, |this, _| assert!(this.status.is_empty()));
        // Choosing a folder copies: the message stays in the list.
        act(
            &view,
            Action::CopyToFolder(MoveTarget::Mail(vec!["w1".into()]), "INBOX/Receipts".into()),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert!(this.messages.iter().any(|m| m.id == "w1"));
            assert!(
                this.status.contains("Receipts") || this.status.starts_with("Couldn't copy"),
                "{}",
                this.status
            );
        });
        // POP mailboxes have no server folders.
        view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
        view.read_with(cx, |this, _| {
            assert!(!has(&labels(this.mail_entries("w2")), "Copy to Folder…"));
        });
    }

    #[gpui::test]
    fn trash_labels_and_account_sending_settings(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let (work, home) = view.read_with(cx, |this, _| {
            (this.accounts[0].id.clone(), this.accounts[1].id.clone())
        });
        let mail = |id: &str, account: &str, folder: Folder, labels: &[&str]| {
            let mut m = Mail {
                id: id.into(),
                account: account.into(),
                folder,
                ..Mail::default()
            };
            m.set_labels(labels.iter().map(|l| (*l).into()).collect());
            m
        };
        view.update(cx, |this, cx| {
            // Not this view's mail: nothing reloads it from the cache.
            this.load_generation += 1;
            this.messages = vec![
                mail("t1", &work, Folder::Trash, &["Work"]),
                mail("t2", &work, Folder::Trash, &[]),
                mail("i1", &work, Folder::Inbox, &["Work", "Later"]),
                mail("h1", &home, Folder::Trash, &[]),
            ]
            .into();
            this.filter(cx);
        });
        let labels = |entries: Vec<Entry>| -> Vec<(String, bool)> {
            entries
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, checked, .. } => Some((label.to_string(), checked)),
                    Entry::Separator => None,
                })
                .collect()
        };
        let names = |entries: Vec<Entry>| -> Vec<String> {
            labels(entries).into_iter().map(|(l, _)| l).collect()
        };
        view.read_with(cx, |this, _| {
            // Mail in Trash can be deleted for good; mail elsewhere can't.
            assert!(names(this.mail_entries("t1")).contains(&"Delete Permanently…".to_owned()));
            assert!(!names(this.mail_entries("i1")).contains(&"Delete Permanently…".to_owned()));
            // Trash and Spam can be emptied.
            assert!(
                names(this.mailbox_entries(&work, Folder::Trash.into()))
                    .contains(&"Empty Trash…".to_owned())
            );
            assert!(
                names(this.mailbox_entries(&work, Folder::Junk.into()))
                    .contains(&"Empty Spam…".to_owned())
            );
            assert!(
                !names(this.mailbox_entries(&work, Folder::Inbox.into()))
                    .iter()
                    .any(|l| l.starts_with("Empty"))
            );
            // Labels in use are offered, checked where the message has them.
            assert!(names(this.mail_entries("i1")).contains(&"Labels…".to_owned()));
            let picker = labels(this.label_entries(&MoveTarget::Mail(vec!["t1".into()])));
            assert!(picker.contains(&("Work".to_owned(), true)), "{picker:?}");
            assert!(picker.contains(&("New Label…".to_owned(), false)));
        });
        // Several selected messages in Trash.
        view.update(cx, |this, _| {
            this.selection = ["t1".to_owned(), "t2".to_owned()].into_iter().collect();
        });
        view.read_with(cx, |this, _| {
            let menu = names(this.mail_entries("t1"));
            assert!(
                menu.contains(&"Delete 2 Permanently…".to_owned()),
                "{menu:?}"
            );
            assert!(menu.contains(&"Label 2…".to_owned()));
        });
        // Deleting asks first, in the app's own dialog.
        act(&view, Action::DeleteForever(vec!["t1".into()]), cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal == Some(Modal::Erase(Erase::Mail(vec!["t1".into()]))));
        });
        for part in ["erase", "erase-confirm", "erase-cancel"] {
            assert!(cx.debug_bounds(part).is_some(), "{part}");
        }
        act(&view, Action::Close, cx);
        act(&view, Action::EmptyMailbox(work.clone(), Folder::Trash), cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal == Some(Modal::Erase(Erase::Mailbox(work.clone(), Folder::Trash))));
        });
        act(&view, Action::Close, cx);
        // A new label is named in a dialog; names keywords can't hold are refused there.
        view.update(cx, |this, _| this.selection.clear());
        act(
            &view,
            Action::NewLabel(MoveTarget::Mail(vec!["i1".into()])),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("new-label-name").is_some());
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.label_input, "two words", w, cx);
            this.handle(Action::SaveLabel, w, cx);
            assert!(this.error);
            assert!(matches!(this.modal, Some(Modal::NewLabel(_))));
            MailApp::set(&this.label_input, "Urgent", w, cx);
            this.handle(Action::SaveLabel, w, cx);
            assert!(this.modal.is_none());
            let m = this.messages.iter().find(|m| m.id == "i1").unwrap();
            assert!(m.has_label("Urgent"));
        });
        // The account page has the sign-in name, Reply-To and receipts.
        act(&view, Action::AccountSettings(work.clone()), cx);
        frame(cx);
        for part in ["account-login", "account-reply-to", "account-storage"] {
            assert!(cx.debug_bounds(part).is_some(), "{part}");
        }
        // The receipts switches sit inside the page, their captions wrapping.
        let page = cx.debug_bounds("settings-page").unwrap();
        for kind in ["read", "delivery"] {
            let selector: &'static str =
                Box::leak(format!("{kind}-receipts-{work}").into_boxed_str());
            let switch = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{selector}"));
            assert!(
                switch.left() >= page.left() && switch.right() <= page.right(),
                "{kind} receipts switch {switch:?} outside the page {page:?}"
            );
            assert!(switch.size.width >= px(38.), "{switch:?}");
        }
        view.update_in(cx, |this, w, cx| {
            // Typed, so the field has focus.
            {
                let focus = this.login_input.read(cx).focus_handle(cx);
                focus.focus(w, cx);
            }
            MailApp::set(&this.login_input, "work-user", w, cx);
        });
        frame(cx);
        // Typing alone changes nothing: each change would sign out.
        view.read_with(cx, |this, _| {
            let a = this.accounts.iter().find(|a| a.id == work).unwrap();
            assert_ne!(a.login(), "work-user");
        });
        // Enter applies it.
        view.update(cx, |this, cx| {
            this.login_input.update(cx, |_, cx| {
                cx.emit(InputEvent::PressEnter {
                    secondary: false,
                    shift: false,
                })
            });
        });
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.reply_to_input, "desk@example.com", w, cx);
            this.handle(Action::ToggleReadReceipts(work.clone()), w, cx);
        });
        view.read_with(cx, |this, _| {
            let a = this.accounts.iter().find(|a| a.id == work).unwrap();
            assert_eq!(a.login(), "work-user");
            assert_eq!(a.reply_to, "desk@example.com");
            assert!(a.read_receipts && !a.delivery_receipts);
            let saved = this.backend.store.accounts().unwrap();
            let saved = saved.iter().find(|s| s.id == work).unwrap();
            assert_eq!(saved.username, "work-user");
            assert!(saved.read_receipts);
        });
        // Left unfinished, what was typed stays in the field (the page
        // refreshes fields from the account it shows), and applies once
        // typing has paused.
        view.update_in(cx, |this, w, cx| {
            {
                let focus = this.login_input.read(cx).focus_handle(cx);
                focus.focus(w, cx);
            }
            MailApp::set(&this.login_input, "work-user2", w, cx);
        });
        frame(cx);
        view.update_in(cx, |this, w, cx| this.focus.focus(w, cx));
        frame(cx);
        view.read_with(cx, |this, cx| {
            assert_eq!(MailApp::value(&this.login_input, cx), "work-user2");
            let a = this.accounts.iter().find(|a| a.id == work).unwrap();
            assert_eq!(a.login(), "work-user");
        });
        cx.executor().advance_clock(LOGIN_PAUSE);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let a = this.accounts.iter().find(|a| a.id == work).unwrap();
            assert_eq!(a.login(), "work-user2");
        });
        // A nickname shows as it is typed, and is saved once typing pauses,
        // not on every keystroke.
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.nickname_input, "Desk", w, cx);
        });
        view.read_with(cx, |this, _| {
            assert_eq!(
                this.accounts
                    .iter()
                    .find(|a| a.id == work)
                    .unwrap()
                    .nickname,
                "Desk"
            );
            let saved = this.backend.store.accounts().unwrap();
            assert_ne!(
                saved.iter().find(|s| s.id == work).unwrap().nickname,
                "Desk",
                "not yet"
            );
        });
        cx.executor().advance_clock(LOGIN_PAUSE);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let saved = this.backend.store.accounts().unwrap();
            assert_eq!(
                saved.iter().find(|s| s.id == work).unwrap().nickname,
                "Desk"
            );
        });
        // POP mailboxes: deleting for good, but no labels.
        view.update(cx, |this, cx| {
            this.accounts[0].provider = Provider::Pop3;
            this.load_generation += 1;
            this.messages = vec![mail("t2", &work, Folder::Trash, &[])].into();
            this.filter(cx);
        });
        view.read_with(cx, |this, _| {
            let menu = names(this.mail_entries("t2"));
            assert!(menu.contains(&"Delete Permanently…".to_owned()));
            assert!(!menu.contains(&"Labels…".to_owned()));
        });
    }

    #[gpui::test]
    fn unlisted_mail_holds_its_rows_as_placeholders(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let a = view.read_with(cx, |this, _| this.accounts[0].clone());
        // The server has 500 more messages than are listed here.
        view.update_in(cx, |this, w, cx| {
            this.backend.set_test_layout(
                &a,
                &Folder::Inbox.into(),
                "INBOX",
                7,
                (1..=500).collect(),
            );
            this.open_mailbox(Some(a.id.clone()), Folder::Inbox.into(), w, cx);
        });
        cx.run_until_parked();
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.messages.len(), 510);
            assert_eq!(
                this.visible.len(),
                510,
                "the scrollbar covers the whole mailbox"
            );
            // Newest first, by arrival: placeholders keep their places.
            assert!(this.messages[this.visible[0]].pending);
            assert_eq!(this.messages[this.visible[0]].uid, 500);
        });
        assert!(cx.debug_bounds("placeholder-row").is_some());
        // Placeholders cannot be opened or selected, and filters skip them.
        let pending = view.read_with(cx, |this, _| this.messages[this.visible[0]].id.clone());
        act(&view, Action::Select(pending), cx);
        act(&view, Action::SelectAll, cx);
        view.update(cx, |this, cx| {
            assert!(this.selected.is_none());
            assert_eq!(this.selection.len(), 10);
            this.quick.criteria.set_only(Filter::Unread);
            this.apply_filter(cx);
            assert!(this.visible.iter().all(|i| !this.messages[*i].pending));
        });
        // Listing a placeholder puts the message in its row.
        view.update(cx, |this, cx| {
            this.quick.criteria.clear();
            this.apply_filter(cx);
            let id = this.messages[this.visible[0]].id.clone();
            let mut listed = demo_mail().remove(0);
            listed.id = id;
            listed.uid = 500;
            listed.subject = "Listed now".into();
            assert!(this.place(vec![listed], cx));
            let row = &this.messages[this.visible[0]];
            assert!(!row.pending);
            assert_eq!(row.subject, "Listed now");
        });
    }

    #[gpui::test]
    fn sidebar_lists_accounts_with_folders(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let (first, second) = view.read_with(cx, |this, _| {
            assert!(!this.onboarding);
            (this.accounts[0].id.clone(), this.accounts[1].id.clone())
        });
        view.read_with(cx, |this, _| {
            assert_eq!(this.account.as_ref(), Some(&first));
            assert_eq!(this.messages.len(), 10, "cached inbox shows before syncing");
            assert_eq!(this.unread_for(&first, &Folder::Inbox.into()), 3);
        });
        // Every account's folders are listed; clicking another account's
        // server folder opens it.
        let receipts = Mailbox::Remote("INBOX/Receipts".into());
        let target = view.read_with(cx, |_, _| format!("nav-{second}-{}", receipts.key()));
        let at = center(cx, Box::leak(target.into_boxed_str()));
        cx.simulate_click(at, Modifiers::none());
        view.read_with(cx, |this, _| {
            assert_eq!(this.account.as_ref(), Some(&second));
            assert_eq!(this.mailbox(), receipts);
            assert_eq!(this.mailbox_label(), "Receipts");
        });
        // Collapsing an account hides its folders.
        let other_inbox: &'static str = Box::leak(format!("nav-{second}-inbox").into_boxed_str());
        let before = center(cx, other_inbox);
        act(&view, Action::ToggleAccount(first.clone()), cx);
        let after = center(cx, other_inbox);
        assert!(after.y < before.y - px(150.), "{before:?} -> {after:?}");
        // The collapsed sidebar keeps icons and draws the download ring.
        act(&view, Action::ToggleSidebar, cx);
        cx.run_until_parked();
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.sidebar_collapsed);
            assert_eq!(this.download.total, 20);
            assert_eq!(this.download.missing, 20);
        });
        assert!(cx.debug_bounds("download-ring").is_some());
    }

    #[gpui::test]
    fn a_setting_that_cannot_be_saved_says_so_and_is_put_back(cx: &mut TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        store.fail_preference_writes_for_test();
        let before = view.read_with(cx, |this, _| this.reading_defaults);
        let changed = ReadingOptions {
            html: !before.html,
            ..before
        };
        act(&view, Action::SetReadingDefaults(changed), cx);
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(this.error, "an error is shown: {}", this.status);
            assert!(this.status.contains("Couldn't save"), "{}", this.status);
            assert_eq!(this.reading_defaults, before, "the old setting is back");
        });
    }

    #[gpui::test]
    fn a_drag_whose_release_was_missed_ends_on_the_next_move(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let from = center(cx, Box::leak(format!("account-{first}").into_boxed_str()));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        for i in 1..=4 {
            let at = point(from.x, from.y + px(10. * i as f32));
            cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        }
        cx.update(|_, cx| assert!(cx.has_active_drag(), "dragging while held"));
        // The release never arrives; the pointer moves on with no button.
        cx.simulate_event(MouseMoveEvent {
            position: point(from.x + px(40.), from.y + px(60.)),
            pressed_button: None,
            modifiers: Modifiers::none(),
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert!(!cx.has_active_drag(), "the drag ended"));
        view.read_with(cx, |this, _| {
            assert!(this.tree_ui.dragging.is_none() && this.tree_ui.drop_at.is_none());
        });
    }

    #[gpui::test]
    fn sidebar_folders_hold_dragged_accounts(cx: &mut TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        let (first, second) = view.read_with(cx, |this, _| {
            (this.accounts[0].id.clone(), this.accounts[1].id.clone())
        });
        // A new folder goes at the end and starts with its name selected.
        act(&view, Action::NewFolder(None), cx);
        let folder = view.read_with(cx, |this, _| {
            let key = this.tree.last().unwrap().key().to_owned();
            assert_eq!(this.tree_ui.renaming.as_ref(), Some(&key));
            key
        });
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.rename_input, "Personal", w, cx);
            this.commit_rename(w, cx);
        });
        // Collapse the second account so the folder sits right below it.
        act(&view, Action::ToggleAccount(second.clone()), cx);
        let from = center(cx, Box::leak(format!("account-{first}").into_boxed_str()));
        let to = center(cx, Box::leak(format!("folder-{folder}").into_boxed_str()));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        for i in 1..=8 {
            let t = i as f32 / 8.;
            let at = point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
            cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        }
        view.read_with(cx, |this, _| {
            assert_eq!(
                this.tree_ui.drop_at,
                Some(tree::DropAt::Into(folder.clone())),
                "the folder's middle takes the account"
            );
        });
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let Some(tree::Node::Folder { name, children, .. }) = tree::find(&this.tree, &folder)
            else {
                panic!("the folder is kept");
            };
            assert_eq!(name, "Personal");
            assert_eq!(children.len(), 1);
            assert_eq!(children[0].key(), first);
            assert_eq!(
                tree::account_order(&this.tree),
                [second.clone(), first.clone()]
            );
        });
        // The arrangement is saved.
        let saved = store.preference("sidebar_tree").unwrap();
        assert!(saved.contains("Personal") && saved.contains(&first));

        // The rail shows each account's folders by its own open state, not
        // by which account is current.
        act(&view, Action::ToggleSidebar, cx);
        cx.run_until_parked();
        frame(cx);
        assert!(
            cx.debug_bounds(Box::leak(format!("rail-{second}-inbox").into_boxed_str()))
                .is_none()
        );
        assert!(
            cx.debug_bounds(Box::leak(format!("rail-{first}-inbox").into_boxed_str()))
                .is_some()
        );
        act(&view, Action::ToggleAccount(second.clone()), cx);
        frame(cx);
        assert!(
            cx.debug_bounds(Box::leak(format!("rail-{second}-inbox").into_boxed_str()))
                .is_some()
        );
        // Deleting the folder keeps its account.
        act(&view, Action::DeleteFolder(folder.clone()), cx);
        view.read_with(cx, |this, _| {
            assert!(tree::find(&this.tree, &folder).is_none());
            assert_eq!(
                tree::account_order(&this.tree),
                [second.clone(), first.clone()]
            );
        });
        // Settings lists the mailboxes in the sidebar's order, though they
        // were added the other way round.
        act(&view, Action::Settings, cx);
        frame(cx);
        frame(cx);
        let top = |cx: &mut VisualTestContext, id: &str| {
            cx.debug_bounds(Box::leak(format!("settings-account-{id}").into_boxed_str()))
                .expect("listed in Settings")
                .top()
        };
        assert!(top(cx, &second) < top(cx, &first));
    }

    #[gpui::test]
    fn background_settings_are_saved_and_shown_in_general(cx: &mut TestAppContext) {
        use crate::manage::background;
        let (view, cx, store) = two_accounts(cx);
        view.read_with(cx, |this, _| {
            assert!(this.background, "runs in the background by default");
            assert!(!this.tray_icon, "no tray icon while open by default");
        });
        assert!(background::enabled(&store) && !background::tray_while_open(&store));
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::General), cx);
        frame(cx);
        frame(cx);
        assert!(cx.debug_bounds("background").is_some());
        assert!(cx.debug_bounds("tray-icon").is_some());
        act(&view, Action::SetBackground(false), cx);
        act(&view, Action::SetTrayIcon(true), cx);
        view.read_with(cx, |this, _| assert!(!this.background && this.tray_icon));
        store.flush();
        // Saved: the shell reads them when the window closes, and the next
        // window starts from them.
        assert!(!background::enabled(&store) && background::tray_while_open(&store));
        // Starting at sign-in: off by default, and it brings running in the
        // background back, which the background process needs.
        assert!(cx.debug_bounds("start-in-background").is_some());
        view.read_with(cx, |this, _| assert!(!this.start_in_background));
        act(&view, Action::SetStartInBackground(true), cx);
        view.read_with(cx, |this, _| {
            assert!(this.start_in_background && this.background)
        });
        store.flush();
        assert!(background::enabled(&store) && background::starts_at_login(&store));
        // Turning the background off turns it off too.
        act(&view, Action::SetBackground(false), cx);
        view.read_with(cx, |this, _| {
            assert!(!this.start_in_background && !this.background)
        });
        store.flush();
        assert!(!background::starts_at_login(&store));
        act(&view, Action::SetStartInBackground(true), cx);
        store.flush();
        // Without the background it doesn't count, whatever was saved.
        let _ = store.set_preference(background::PREFERENCE, "false");
        assert!(!background::starts_at_login(&store));
    }

    #[gpui::test]
    fn the_app_icons_unread_count_is_a_setting_on_by_default(cx: &mut TestAppContext) {
        use crate::display::badge;
        let (view, cx, store) = two_accounts(cx);
        view.read_with(cx, |this, _| assert!(this.app_badge));
        assert!(badge::enabled(&store));
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::General), cx);
        frame(cx);
        frame(cx);
        assert!(cx.debug_bounds("app-badge").is_some());
        act(&view, Action::SetAppBadge(false), cx);
        view.read_with(cx, |this, _| assert!(!this.app_badge));
        store.flush();
        assert!(!badge::enabled(&store));
        act(&view, Action::SetAppBadge(true), cx);
        store.flush();
        assert!(badge::enabled(&store));
    }

    #[gpui::test]
    fn closing_covers_the_window(cx: &mut TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        frame(cx);
        assert!(cx.debug_bounds("closing-cover").is_none());
        for kind in [Closing::Quit, Closing::Background] {
            view.update(cx, |this, cx| {
                this.closing = Some(kind);
                cx.notify();
            });
            frame(cx);
            assert!(cx.debug_bounds("closing-cover").is_some(), "{kind:?}");
        }
    }

    /// The cover's spinner keeps turning while Picacho closes: the window
    /// is drawn again on the spinner's clock.
    #[gpui::test]
    fn the_closing_cover_keeps_turning(cx: &mut TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        frame(cx);
        view.update(cx, |this, cx| {
            this.closing = Some(Closing::Quit);
            cx.notify();
        });
        frame(cx);
        let drawn = std::rc::Rc::new(std::cell::Cell::new(0));
        let counted = drawn.clone();
        let _counting =
            cx.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
        for _ in 0..4 {
            cx.executor().advance_clock(SPIN_STEP);
            cx.run_until_parked();
        }
        assert!(drawn.get() >= 3, "drawn again {} times", drawn.get());
    }

    /// Adding Proton's own aliases says it's loading the account's Proton
    /// addresses and aliases while it does, with a spinner, instead of
    /// showing the emptied form again.
    #[gpui::test]
    fn adding_protons_aliases_says_it_is_loading(cx: &mut TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Forwarding), cx);
        act(&view, Action::AddForwarding, cx);
        act(
            &view,
            Action::ForwardingService(ForwardingService::Proton),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("forwarding-proton-loading").is_none());
        view.update(cx, |this, cx| {
            this.fwd_busy.insert("connect".into());
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("forwarding-proton-loading").is_some());
        assert!(
            cx.debug_bounds("forwarding-pass-password").is_none(),
            "not the form again"
        );
    }

    /// Deleting a draft offers Undo, which keeps it; otherwise it's
    /// discarded once Undo is no longer offered.
    #[gpui::test]
    fn a_deleted_draft_can_be_kept(cx: &mut TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        for id in ["d-kept", "d-gone"] {
            store
                .save_draft(&Draft {
                    id: id.into(),
                    account: account.clone(),
                    subject: id.into(),
                    ..Default::default()
                })
                .unwrap();
        }
        act(
            &view,
            Action::OpenMailbox(account.clone(), Folder::Drafts.into()),
            cx,
        );
        cx.run_until_parked();
        let listed = |view: &Entity<MailApp>, cx: &mut VisualTestContext, id: &str| {
            view.read_with(cx, |this, _| this.messages.contains(id))
        };
        assert!(listed(&view, cx, "d-kept") && listed(&view, cx, "d-gone"));
        act(&view, Action::DeleteDraft("d-kept".into()), cx);
        assert!(!listed(&view, cx, "d-kept"), "gone from the list at once");
        assert!(view.read_with(cx, |this, _| this.undo.is_some()));
        act(&view, Action::Undo, cx);
        cx.run_until_parked();
        assert!(listed(&view, cx, "d-kept"), "back");
        act(&view, Action::DeleteDraft("d-gone".into()), cx);
        cx.executor()
            .advance_clock(UNDO_SHOWN + Duration::from_secs(1));
        cx.run_until_parked();
        composer::wait_for_draft_writes(None);
        assert!(store.draft("d-gone").unwrap().is_none(), "discarded");
        assert!(store.draft("d-kept").unwrap().is_some(), "kept");
        assert!(!listed(&view, cx, "d-gone"));
    }

    /// A tapped notification for mail that's cached but not in the list
    /// (listed before it arrived) opens it, rather than leaving the inbox.
    #[gpui::test]
    fn a_tapped_notification_opens_mail_the_list_lacks(cx: &mut TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        frame(cx);
        let m = view.read_with(cx, |this, _| {
            this.visible
                .first()
                .map(|&i| this.messages[i].clone())
                .expect("mail")
        });
        // Its own mailbox open, as when the notification is tapped.
        act(
            &view,
            Action::OpenMailbox(m.account.to_string(), m.mailbox()),
            cx,
        );
        cx.run_until_parked();
        frame(cx);
        let (m, mailbox) = view.update(cx, |this, cx| {
            assert_eq!(this.account.as_deref(), Some(m.account.as_str()));
            // As though listed before it came.
            this.messages.retain(|x| *x.id != *m.id);
            this.filter(cx);
            this.selected = None;
            (m.clone(), this.mailbox())
        });
        view.update_in(cx, |this, w, cx| {
            this.open_notified(
                crate::display::notify::Target {
                    account: m.account.to_string(),
                    mailbox: mailbox.clone(),
                    message: Some(m.id.clone()),
                    messages: Vec::new(),
                    action: None,
                    join: None,
                    link: None,
                    reminder: None,
                },
                w,
                cx,
            )
        });
        cx.run_until_parked();
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.selected.as_deref(), Some(m.id.as_str()), "opened");
            assert!(this.messages.contains(&m.id), "listed");
            assert!(this.open_listed.is_none(), "no longer waited for");
        });
    }

    /// Settings → Reading: saying the system's proxy blocks the local
    /// network is kept, and offered (once on) to be turned off again.
    #[gpui::test]
    fn the_proxy_setting_is_kept(cx: &mut TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        view.read_with(cx, |this, _| {
            assert!(!this.proxy_blocks_local, "off by default")
        });
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Reading), cx);
        act(&view, Action::SetProxyBlocksLocalNetwork(true), cx);
        frame(cx);
        frame(cx);
        assert!(cx.debug_bounds("proxy-blocks-local").is_some());
        cx.run_until_parked();
        store.flush();
        assert_eq!(
            store
                .preference(crate::sync::public_net::PROXY_PREFERENCE)
                .as_deref(),
            Some("true")
        );
        assert!(crate::sync::public_net::proxy_setting(&store));
        act(&view, Action::SetProxyBlocksLocalNetwork(false), cx);
        cx.run_until_parked();
        store.flush();
        assert!(!crate::sync::public_net::proxy_setting(&store));
    }

    #[gpui::test]
    fn links_lose_their_tracking_until_turned_off(cx: &mut TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        let id = view.update(cx, |this, _| {
            assert!(this.clean_links, "on by default");
            let mut m = this.messages.edit(0);
            m.html = crate::manage::model::OptText::NONE;
            m.body = "Order: https://shop.example/o?id=7&utm_source=mail&fbclid=x".into();
            m.id.clone()
        });
        act(&view, Action::Select(id.clone()), cx);
        let body = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
            view.read_with(cx, |this, _| {
                let m = this.messages.find(&id).unwrap();
                this.plain_body(m).0.to_string()
            })
        };
        let shown = body(&view, cx);
        assert!(shown.contains("/o?id=7"), "{shown}");
        assert!(
            !shown.contains("utm_source") && !shown.contains("fbclid"),
            "{shown}"
        );
        // Settings → Reading turns it off, and it stays off.
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Reading), cx);
        frame(cx);
        frame(cx);
        assert!(cx.debug_bounds("clean-links").is_some());
        act(&view, Action::SetCleanLinks(false), cx);
        assert!(body(&view, cx).contains("utm"));
        cx.run_until_parked();
        store.flush();
        assert_eq!(store.preference("clean_links").as_deref(), Some("false"));
    }

    #[gpui::test]
    fn an_empty_all_mail_says_it_is_still_fetching(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        // A test window alternates between two frames; draw both.
        let redraw = |cx: &mut VisualTestContext| {
            frame(cx);
            frame(cx);
        };
        // All Accounts' spam is empty in the cache; both accounts are asked.
        view.update_in(cx, |this, w, cx| {
            this.open_mailbox(Some(ALL_MAIL.into()), Folder::Junk.into(), w, cx)
        });
        // Let the real syncs it starts (on other threads) finish first, so
        // none lands in the middle of the states set below.
        for _ in 0..200 {
            cx.run_until_parked();
            let idle = view.read_with(cx, |this, _| {
                !this.cache_loading
                    && this.sync_requests.is_empty()
                    && this.retrying.is_empty()
                    && this.cataloging.is_empty()
                    && this.busy == 0
            });
            if idle {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let (ids, key) = view.read_with(cx, |this, _| {
            assert!(this.visible.is_empty());
            let ids: Vec<String> = this.accounts.iter().map(|a| a.id.clone()).collect();
            (ids, this.mailbox().key())
        });
        // One account still being fetched: the list says so, not "No mail".
        view.update(cx, |this, cx| {
            this.account_issues.clear();
            this.sync_requests.insert((ids[1].clone(), key.clone()));
            cx.notify();
        });
        redraw(cx);
        view.read_with(cx, |this, _| {
            assert!(this.mailbox_loading());
            assert_eq!(this.fetching_accounts().len(), 1);
            assert!(this.checking_server());
        });
        assert!(cx.debug_bounds("empty-list-detail").is_some());
        // (Test frames keep the bounds of elements drawn before, as the
        // Refresh button may have been while the real syncs failed.)
        // Done, but that account failed: it says which, with a way to retry.
        view.update(cx, |this, cx| {
            this.sync_requests.clear();
            this.account_result::<()>(
                &ids[1],
                IssueSource::Sync(key.clone()),
                &Err(anyhow::anyhow!("connection reset")),
                cx,
            );
            cx.notify();
        });
        redraw(cx);
        view.read_with(cx, |this, _| {
            assert!(!this.mailbox_loading());
            assert_eq!(this.unreachable_accounts().len(), 1);
        });
        assert!(cx.debug_bounds("empty-list-retry").is_some());
        // Every account answered with nothing: it is simply empty.
        view.update(cx, |this, cx| {
            this.account_issues.clear();
            cx.notify();
        });
        // (Test frames keep the bounds of elements drawn before, so this
        // checks the state the list is drawn from.)
        view.read_with(cx, |this, _| {
            assert!(!this.mailbox_loading());
            assert!(this.unreachable_accounts().is_empty());
        });
    }

    #[gpui::test]
    fn selecting_doesnt_pick_the_open_message(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let open = view.read_with(cx, |this, _| this.messages[0].id.clone());
        act(&view, Action::Select(open.clone()), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.selected.as_ref(), Some(&open))
        });
        act(&view, Action::ToggleSelectMode, cx);
        view.read_with(cx, |this, _| {
            assert!(this.selecting);
            assert!(this.selection.is_empty(), "nothing is picked until clicked");
        });
    }

    #[gpui::test]
    fn select_button_summary_and_sender_searches(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        // The list's Select button shows the checkboxes before anything is picked.
        frame(cx);
        assert!(cx.debug_bounds("select-toggle").is_some());
        act(&view, Action::ToggleSelectMode, cx);
        view.read_with(cx, |this, _| {
            assert!(this.selecting);
            assert!(this.selection.is_empty());
        });
        frame(cx);
        assert!(cx.debug_bounds("select-all").is_some());
        assert!(
            cx.debug_bounds("bulk-archive").is_none(),
            "no tools for nothing"
        );
        // A plain click picks rather than opens.
        let (a, b) = view.read_with(cx, |this, _| {
            (this.messages[1].id.clone(), this.messages[2].id.clone())
        });
        for id in [&a, &b] {
            let at = center(cx, Box::leak(format!("row-{id}").into_boxed_str()));
            cx.simulate_click(at, Modifiers::none());
        }
        view.read_with(cx, |this, _| {
            assert_eq!(this.selection.len(), 2);
            assert!(this.selected.is_none());
        });
        // The reader sums the selection up and acts on all of it.
        frame(cx);
        assert!(cx.debug_bounds("selection-summary").is_some());
        assert!(cx.debug_bounds("summary-star").is_some());
        act(&view, Action::ToggleSelectMode, cx);
        view.read_with(cx, |this, _| {
            assert!(!this.selecting);
            assert!(this.selection.is_empty());
        });
        // Every listed message from one sender, at once.
        let (row, from, total) = view.read_with(cx, |this, _| {
            let m = &this.messages[0];
            let total = this.messages.iter().filter(|o| o.from == m.from).count();
            (m.id.clone(), m.from.clone(), total)
        });
        act(&view, Action::SelectFromSender(row.clone()), cx);
        view.read_with(cx, |this, _| assert_eq!(this.selection.len(), total));
        act(&view, Action::StopSelecting, cx);
        // The menu searches by sender, and by Reply-To where it differs.
        view.update(cx, |this, cx| {
            this.messages.edit(0).reply_to = "List <replies@lists.example>".into();
            this.apply_filter(cx);
        });
        let labels = view.read_with(cx, |this, _| {
            this.mail_entries(&row)
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        assert!(labels.iter().any(|l| l == "Show Mail From Sender"));
        assert!(labels.iter().any(|l| l == "Show Mail With This Reply-To"));
        act(
            &view,
            Action::SearchFor("reply-to:replies@lists.example".into()),
            cx,
        );
        view.read_with(cx, |this, cx| {
            assert!(this.search_open);
            assert_eq!(
                MailApp::value(&this.search, cx),
                "reply-to:replies@lists.example"
            );
            assert_eq!(this.visible.len(), 1);
            assert_eq!(this.messages[this.visible[0]].id, row);
        });
        act(&view, Action::SearchFor(format!("from:{from}")), cx);
        view.read_with(cx, |this, _| assert_eq!(this.visible.len(), total));
        // Hints show while the search is empty.
        act(&view, Action::SearchFor(String::new()), cx);
        frame(cx);
        assert!(cx.debug_bounds("search-hint-reply-to:").is_some());
    }

    #[test]
    fn menus_keep_clear_of_a_client_decorated_windows_shadow() {
        // A window drawing its own decorations: a 20px transparent shadow
        // band on every side, as gpui-component draws it.
        let viewport = size(px(1000.), px(700.));
        let band = Edges::all(px(20.));
        let menu = size(px(220.), px(160.));
        // The Add button sits near the bottom left. Opened 10px above the
        // frame's bottom, the menu used to run 150px past it.
        let at = point(px(40.), px(670.));
        assert_eq!(
            menu_origin(at, menu, viewport, band, false),
            point(px(40.), px(512.))
        );
        // Near the right edge, it moves left to clear the band.
        let at = point(px(900.), px(100.));
        assert_eq!(
            menu_origin(at, menu, viewport, band, false),
            point(px(752.), px(100.))
        );
        // Room where it opens: it stays at the pointer.
        let at = point(px(300.), px(200.));
        assert_eq!(menu_origin(at, menu, viewport, band, false), at);
        // Maximized or tiled: no band, just the margin.
        let at = point(px(40.), px(695.));
        let none = Edges::all(px(0.));
        assert_eq!(
            menu_origin(at, menu, viewport, none, false),
            point(px(40.), px(532.))
        );
        // Too big for the frame: its top left stays in view.
        let huge = size(px(1200.), px(900.));
        assert_eq!(
            menu_origin(at, huge, viewport, band, false),
            point(px(28.), px(28.))
        );
        // Right to left, a menu opens to the left of the pointer: where its
        // top right corner goes, kept in view the same way.
        let at = point(px(300.), px(200.));
        assert_eq!(menu_origin(at, menu, viewport, band, true), at);
        let at = point(px(100.), px(200.));
        assert_eq!(
            menu_origin(at, menu, viewport, band, true),
            point(px(248.), px(200.))
        );
        let at = point(px(990.), px(200.));
        assert_eq!(
            menu_origin(at, menu, viewport, band, true),
            point(px(972.), px(200.))
        );
    }

    #[gpui::test]
    fn menus_opened_near_an_edge_stay_inside_the_window_frame(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let size = cx.update(|w, _| w.viewport_size());
        let insets = cx.update(|w, _| window::frame_insets(w));
        let margins = insets.map(|i| *i + px(MENU_MARGIN));
        // The Add menu opens at the pointer; the button sits low in the
        // sidebar, so try every corner of the window.
        for at in [
            point(px(4.), size.height - px(4.)),
            point(size.width - px(4.), size.height - px(4.)),
            point(size.width - px(4.), px(4.)),
            point(px(4.), px(4.)),
        ] {
            view.update(cx, |this, cx| {
                let entries = this.create_entries(None);
                this.open_menu(at, entries, cx)
            });
            // Past the opening animation, which nudges the panel.
            cx.executor().advance_clock(Duration::from_millis(200));
            frame(cx);
            let panel = cx.debug_bounds("menu-panel").expect("the menu is shown");
            assert!(panel.top() >= margins.top, "{at:?}: {panel:?}");
            assert!(panel.left() >= margins.left, "{at:?}: {panel:?}");
            assert!(
                panel.bottom() <= size.height - margins.bottom,
                "{at:?}: {panel:?}"
            );
            assert!(
                panel.right() <= size.width - margins.right,
                "{at:?}: {panel:?}"
            );
        }
    }

    #[gpui::test]
    fn context_menus_and_bulk_selection(cx: &mut TestAppContext) {
        let (view, cx, _) = two_accounts(cx);
        let row = view.read_with(cx, |this, _| this.messages[1].id.clone());
        let selector = Box::leak(format!("row-{row}").into_boxed_str());
        let at = center(cx, selector);
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Right,
            position: at,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        });
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let menu = this.menu.as_ref().expect("right-click opens a menu");
            assert!(
                menu.entries
                    .iter()
                    .any(|e| matches!(e, Entry::Item { label, .. } if label.as_ref() == "Archive"))
            );
        });
        // A trackpad's two-finger click sends a tiny scroll with it; the menu stays.
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(1.))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Started,
            source: Default::default(),
        });
        view.read_with(cx, |this, _| assert!(this.menu.is_some()));
        // Choosing "Select" from the menu starts selection mode.
        let select = view.read_with(cx, |this, _| {
            this.menu
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .position(|e| matches!(e, Entry::Item { label, .. } if label.as_ref() == "Select"))
                .unwrap()
        });
        let item = center(
            cx,
            Box::leak(format!("menu-item-{select}").into_boxed_str()),
        );
        cx.simulate_click(item, Modifiers::none());
        view.read_with(cx, |this, _| {
            assert!(this.menu.is_none());
            assert!(this.selecting);
            assert!(this.selection.contains(&row));
        });
        frame(cx);
        assert!(
            cx.debug_bounds("bulk-archive").is_some(),
            "selection bar is shown"
        );
        // Shift-click extends the selection.
        let last = view.read_with(cx, |this, _| this.messages[3].id.clone());
        let at = center(cx, Box::leak(format!("row-{last}").into_boxed_str()));
        cx.simulate_click(at, Modifiers::shift());
        view.read_with(cx, |this, _| assert_eq!(this.selection.len(), 3));
        // The avatar doubles as a checkbox and never opens the message.
        let fourth = view.read_with(cx, |this, _| this.messages[5].id.clone());
        let lead = center(cx, Box::leak(format!("lead-{fourth}").into_boxed_str()));
        cx.simulate_click(lead, Modifiers::none());
        view.read_with(cx, |this, _| {
            assert_eq!(this.selection.len(), 4);
            assert!(this.selected.is_none());
        });
        cx.simulate_click(lead, Modifiers::none());
        view.read_with(cx, |this, _| assert_eq!(this.selection.len(), 3));
        // Bulk star is applied optimistically before the server responds.
        view.update_in(cx, |this, w, cx| {
            this.handle(Action::ApplySelection(Change::Star(true)), w, cx)
        });
        view.read_with(cx, |this, _| {
            let starred = this
                .messages
                .iter()
                .filter(|m| this.selection.contains(&m.id) && m.starred)
                .count();
            assert_eq!(starred, 3);
        });
        // There are no credentials in tests, so the server rejects the change
        // and it is rolled back.
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(!this.error && this.status.is_empty());
            assert!(this.account_issues[&this.accounts[0].id].contains_key(&IssueSource::Change));
            assert!(!this.messages[1].starred);
        });
        // Clearing the selection leaves selection mode; then a checkbox click
        // alone starts it again.
        act(&view, Action::StopSelecting, cx);
        view.read_with(cx, |this, _| assert!(!this.selecting));
        let lead = center(cx, Box::leak(format!("lead-{fourth}").into_boxed_str()));
        cx.simulate_click(lead, Modifiers::none());
        view.read_with(cx, |this, _| {
            assert!(this.selecting);
            assert_eq!(this.selection.len(), 1);
        });
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, _| {
            assert!(!this.selecting, "Escape clears the selection")
        });
        // Search is hidden behind a button, focused on open, cleared on close.
        view.read_with(cx, |this, _| {
            assert!(!this.search_open);
            assert_eq!(this.mailbox_unread(), 3);
        });
        act(&view, Action::OpenSearch, cx);
        view.update_in(cx, |this, w, cx| {
            assert!(this.search_open);
            assert!(this.search.read(cx).focus_handle(cx).is_focused(w));
            MailApp::set(&this.search, "linear", w, cx);
        });
        cx.run_until_parked();
        view.read_with(cx, |this, _| assert_eq!(this.visible.len(), 1));
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, cx| {
            assert!(!this.search_open);
            assert!(MailApp::value(&this.search, cx).is_empty());
            assert_eq!(this.visible.len(), 10);
        });
        // Filter dropdown.
        act(&view, Action::FilterMenu, cx);
        view.read_with(cx, |this, _| assert!(this.menu.is_some()));
        act(&view, Action::SetFilter(Filter::Starred), cx);
        view.read_with(cx, |this, _| {
            assert!(this.menu.is_none());
            assert_eq!(this.visible.len(), 2);
        });
        act(&view, Action::SetFilter(Filter::Attachments), cx);
        view.read_with(cx, |this, _| assert_eq!(this.visible.len(), 1));
        act(&view, Action::SetFilter(Filter::All), cx);
        act(
            &view,
            Action::SortList(list_sort::ListSort {
                field: list_sort::SortField::Date,
                descending: false,
            }),
            cx,
        );
        view.read_with(cx, |this, _| {
            let first = &this.messages[this.visible[0]];
            assert!(this.messages.iter().all(|m| m.date >= first.date));
        });
        // Sorted by size, largest first; the setting kept.
        act(&view, Action::SortMenu, cx);
        view.read_with(cx, |this, _| assert!(this.menu.is_some()));
        act(
            &view,
            Action::SortList(list_sort::ListSort::by(list_sort::SortField::Size)),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert!(this.menu.is_none());
            let sizes: Vec<u32> = this
                .visible
                .iter()
                .map(|&i| this.messages[i].size)
                .collect();
            assert!(sizes.windows(2).all(|w| w[0] >= w[1]), "{sizes:?}");
            assert_eq!(
                this.backend.store.preference("sort").as_deref(),
                Some("size:desc")
            );
        });
        // Back to newest first.
        act(&view, Action::SortList(list_sort::ListSort::default()), cx);
        view.read_with(cx, |this, _| {
            let first = &this.messages[this.visible[0]];
            assert!(this.messages.iter().all(|m| m.date <= first.date));
        });
    }
}

/// An attachment's name (a sender's choice) made safe to suggest for a
/// file: no folders (`/` or `\\`, on every system), no control or
/// direction-changing characters (U+202E shows "doc\u{202E}fdp.exe" as
/// "docexe.pdf"), and not hidden by a leading dot.
fn safe_file_name(name: &str) -> String {
    crate::manage::backend::opened::safe_file_name(name)
}

#[cfg(test)]
mod save_name_tests {
    use super::safe_file_name;
    #[test]
    fn attachment_names_are_made_safe() {
        assert_eq!(safe_file_name("report.pdf"), "report.pdf");
        assert_eq!(safe_file_name("../../.bashrc"), "bashrc");
        assert_eq!(safe_file_name("C:\\Windows\\evil.dll"), "evil.dll");
        assert_eq!(safe_file_name("invoice\u{202E}fdp.exe"), "invoicefdp.exe");
        assert_eq!(safe_file_name("a\r\nb.txt"), "ab.txt");
        assert_eq!(safe_file_name("..."), "attachment");
        assert_eq!(safe_file_name("Ana's résumé.pdf"), "Ana's résumé.pdf");
    }
}

/// The thread `MailApp::write_in_order` runs writes on, in the order queued.
#[cfg_attr(test, allow(dead_code))]
fn queue_write<T: Send + 'static>(
    backend: Arc<Backend>,
    job: impl FnOnce(&Backend) -> anyhow::Result<T> + Send + 'static,
) -> futures::channel::oneshot::Receiver<anyhow::Result<T>> {
    type Write = Box<dyn FnOnce() + Send>;
    static WRITES: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Write>>> =
        std::sync::OnceLock::new();
    let (tx, rx) = futures::channel::oneshot::channel();
    let write: Write = Box::new(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&backend)))
            .unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!(
                    "ui-something-went-wrong-while-doing-this"
                )))
            });
        let _ = tx.send(result);
    });
    let writes = WRITES.get_or_init(|| {
        let (sender, receiver) = std::sync::mpsc::channel::<Write>();
        let started = std::thread::Builder::new()
            .name("picacho-ui-writes".into())
            .spawn(move || {
                for write in receiver {
                    write();
                }
            });
        if let Err(e) = started {
            eprintln!("Picacho: the interface's writes run where they're made: {e}");
        }
        std::sync::Mutex::new(sender)
    });
    if let Err(std::sync::mpsc::SendError(write)) =
        writes.lock().unwrap_or_else(|e| e.into_inner()).send(write)
    {
        // No thread to take it: written here.
        write();
    }
    rx
}

/// A translation service by its id (`translate::Service::id`).
fn translation_service(id: &str) -> Option<crate::manage::translate::Service> {
    use crate::manage::translate::Service;
    [
        Service::Apple,
        Service::MlKit,
        Service::DeepL,
        Service::LibreTranslate,
        Service::Envoy,
    ]
    .into_iter()
    .find(|s| s.id() == id)
}
