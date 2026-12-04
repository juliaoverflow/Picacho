//! Manage: domain types, persistent cache, encryption, and account coordination.
//! Display calls Backend and Store; protocol details live in Sync.
/// Instant notifications on iOS: Picacho's push relay as JMAP push's
/// distributor, and pushes received by the Notification Service Extension.
#[cfg(any(target_os = "ios", test))]
pub mod apns_push;
/// Where the store lives on iOS: the App Group container the app shares
/// with its Notification Service Extension.
#[cfg(any(target_os = "ios", test))]
pub mod app_group;
/// The app lock's passcode, biometrics setting and wrong tries.
pub mod applock;
/// The text of attachments, for the local full-text index.
pub mod attachment_text;
/// Attachments across mail (the attachment browser) and what is shared
/// with one person (the reader's contact panel).
pub mod attachments;
/// Writing aids: finding text, Markdown shortcuts, emoji and mail merge.
pub mod authoring;
/// Automatic Cc and Bcc of each sending address.
pub mod auto_copies;
pub mod avatar;
pub mod backend;
/// Checking for new mail without a window (desktop background, Android's
/// service). iOS only reads its preferences.
#[cfg_attr(target_os = "ios", allow(dead_code))]
pub mod background;
/// Brand logos (BIMI) of checked senders.
pub mod bimi;
/// The inbox's categories (Primary, Promotions, Social…) and sorting mail
/// into them.
pub mod categories;
/// Cloud storage for large attachments beyond WebDAV and the mail
/// accounts' own: S3-compatible buckets, Dropbox and iCloud Drive.
pub mod cloud;
pub mod composing;
/// Which messages belong together in a conversation.
pub mod conversation;
pub mod crypto;
pub mod custom_headers;
/// Time limits on work, kept by a thread that goes when the work is done.
#[cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
pub mod deadline;
/// Settings → Developer: the phone layout preview.
pub mod developer;
pub mod forwarding;
/// The macOS App Group container Picacho shares with its widgets and Share
/// extension.
#[cfg(target_os = "macos")]
pub mod group_container;
/// Security keys: OpenPGP cards and PKCS#11 tokens, and their PINs.
pub mod hardware;
/// VIPs, the first-time sender Screener, and which new mail is announced
/// when (quiet hours, per-category notifications).
pub mod inbox_control;
/// The junk filter on this computer: learned from the mail moved into and
/// out of Spam, and which servers' spam headers to believe.
pub mod junk;
/// iOS's keychain items, shared with the Notification Service Extension
/// and readable after the first unlock.
#[cfg(any(target_os = "ios", all(test, target_os = "linux")))]
pub mod keychain_share;
/// Colors for labels and keywords, which the message list tints rows with.
pub mod label_colors;
/// The message list's table view: its columns, their order and widths.
pub mod list_columns;
/// Mailing lists' List-Help, -Subscribe, -Post, -Owner, -Archive and
/// List-Id headers (RFC 2369, RFC 2919).
pub mod list_headers;
pub mod local_ai;
pub mod mail_kinds;
/// Downloaded messages kept as Maildir files rather than in the database.
pub mod maildir;
/// Keeping memory small in the background (desktop).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod memory;
pub mod model;
/// Optional local OCR of pictures and scanned PDFs for the index (Tesseract).
pub mod ocr;
/// What each folder keeps for reading offline: how far back, with or
/// without attachments, and letting go of what falls out of range.
pub mod offline_policy;
pub mod openpgp;
/// Pinned and muted mail, saved searches, blocked senders and rules kept here.
pub mod organize;
/// What a message's attachments become as it is sent: pictures made
/// smaller, files too large shared as links.
pub mod outgoing;
/// Tracking numbers in mail, for the reader and each account's Summary.
pub mod parcels;
/// Picacho's folder on computers: its data, settings, models and logs.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod paths;
/// Credentials inside Flatpak, through the Secret portal.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub mod portal_keyring;
/// Print options, and messages saved as HTML and plain text.
pub mod printing;
/// Profiles: separate data directories on one computer, and which starts.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod profiles;
pub mod protected_reply;
pub mod receipts;
/// The formatted composer's document, read from and written as HTML.
pub mod richtext;
/// What rules do beyond marks and moves: forwarding, redirecting,
/// automatic replies, copies, deleting for good, sounds and commands; and
/// the rules applied after sending.
pub mod rule_effects;
/// Files beside the database kept encrypted while it is (drafts' attachments).
pub mod sealed_files;
pub mod search;
/// Send-time guardrails: recipients outside the organization, and replies
/// to many people.
pub mod send_checks;
/// Settings and window state kept in files of their own.
pub mod settings_file;
/// What the macOS Share extension hands over: shares that start messages.
#[cfg(any(target_os = "macos", test))]
pub mod shares;
pub mod smime;
/// Notification sounds: the default one, accounts' own, and playing them.
pub mod sounds;
/// Spelling for the formatted composer.
pub mod spelling;
pub mod status;
pub mod store;
pub mod subscriptions;
/// Summarizing mail on the device: the system's model (Apple's Foundation
/// Models, Gemini Nano) or Qwen3. Its preferences, who summarizes, what the
/// model reads, the runners and the cache come first; the reader, Settings
/// and the digest use them as they land.
#[allow(dead_code)]
pub mod summarize;
/// Mail in the system's search: Spotlight (macOS) and Windows Search.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod system_search;
/// Which of a message's actions each toolbar shows, and in what order.
pub mod toolbar;
pub mod tracking;
/// Translating mail into the reader's language: the system's, a configured
/// service's or Picacho's own models.
pub mod translate;
/// Instant notifications on Linux and the BSDs: JMAP push through the
/// desktop's UnifiedPush distributor, over D-Bus.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub mod unified_push;
/// The optional encrypted database: its key and the keychain entry it's in.
pub mod vault;
/// Home-screen widget snapshots and deep-link actions (Android and iOS).
pub mod widgets;
/// Workspaces: named sets of accounts and calendars shown together, which
/// notifications they let through, and when they turn on.
pub mod workspaces;

pub mod reading;
