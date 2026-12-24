//! Manage: domain types, persistent cache, encryption, and account coordination.
//! Display calls Backend and Store; protocol details live in Sync.
/// Deadlines and action items read from a conversation, for tasks.
pub mod action_items;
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
/// Ask Your Inbox: questions answered from mail, attachments, events and
/// notes on this computer, with citations.
pub mod ask;
/// Files other programs name: those they attach to new messages, and
/// where attachments they save go, with the rules both keep to.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod attachment_files;
/// The text of attachments, for the local full-text index.
pub mod attachment_text;
/// Attachments across mail (the attachment browser) and what is shared
/// with one person (the reader's contact panel).
pub mod attachments;
pub mod author;
/// Writing aids: finding text, Markdown shortcuts, emoji and mail merge.
pub mod authoring;
/// Automatic Cc and Bcc of each sending address.
pub mod auto_copies;
/// What the command line (`picacho unread`, `search`, `sync`, `lock`,
/// `compose`) asks a running Picacho, and the answers that need only the
/// store. Phones have no command line; only its new messages' requests
/// are read there.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod automation;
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
/// Writing help in the composer on the device (suggested replies, drafts
/// written out, tones, proofreading): the system's model or Qwen3.
pub mod compose_assist;
/// Format, signature and encryption chosen by recipient, domain and sender.
pub mod compose_rules;
pub mod composing;
/// Which messages belong together in a conversation.
pub mod conversation;
pub mod crypto;
pub mod custom_headers;
/// Time limits on work, kept by a thread that goes when the work is done.
#[cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
pub mod deadline;
/// Sending as shared or others' mailboxes (Send As, Send on Behalf).
pub mod delegation;
/// Scheduled inbox delivery: new mail surfaces in batches at chosen times
/// (and by hand), held back from the inbox, its counts and announcements
/// meanwhile.
pub mod delivery;
/// Settings → Developer: the phone layout preview.
pub mod developer;
/// Mail that carries someone else's sign-in code.
pub mod device_codes;
/// Settings → Developer → Sync Diagnostics: each account's servers, their capabilities and
/// TLS, recent syncs, security checks and the redacted diagnostic bundle.
pub mod diagnostics;
/// The font emoji are drawn in: Sillymoji (downloaded), the system's or an
/// installed one.
pub mod emoji_fonts;
/// Signed PDFs and XML attached to mail (PAdES, XAdES, eIDAS).
pub mod esign;
/// Search Everything: mail, attachments, events, tasks, contacts and
/// notes found by one query, ranked together.
pub mod everywhere;
/// RFC 10080's Expires header: when a message loses its validity.
pub mod expiry;
pub mod forwarding;
/// The macOS App Group container Picacho shares with its widgets and Share
/// extension.
#[cfg(target_os = "macos")]
pub mod group_container;
/// Security keys: OpenPGP cards and PKCS#11 tokens, and their PINs.
pub mod hardware;
/// Mail HTML parsed into a tree held to node and depth limits.
pub mod html_tree;
/// Marking up pictures attached to drafts (crop, highlight, arrows,
/// redaction) and taking their metadata out.
pub mod image_edit;
/// Look-alike senders: display names borrowed from known people, and
/// domains that could pass for familiar ones.
pub mod impersonation;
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
/// RFC 9979's message keywords and mailbox attributes: flag colors, muted
/// and followed conversations, memos, unsubscribing and the rest.
pub mod keywords;
/// Colors for labels and keywords, which the message list tints rows with.
pub mod label_colors;
/// The message list's table view: its columns, their order and widths.
pub mod list_columns;
/// Mailing lists' List-Help, -Subscribe, -Post, -Owner, -Archive and
/// List-Id headers (RFC 2369, RFC 2919).
pub mod list_headers;
pub mod local_ai;
/// Watching Local Folders' tree for changes other apps (mbsync, isync,
/// offlineimap) make in it.
pub mod local_watch;
pub mod mail_kinds;
/// Downloaded messages kept as Maildir files rather than in the database.
pub mod maildir;
/// Picacho as a Model Context Protocol server (`picacho mcp`): the
/// registry's operations as tools, over standard input and output.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod mcp;
/// Keeping memory small in the background (desktop).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod memory;
pub mod message_context;
pub mod model;
/// Notes' Markdown, and the links between notes and emails, events,
/// tasks, contacts and other notes (backlinks).
pub mod note_links;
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
/// Pin to Top: a few messages kept above newer mail in each folder, apart
/// from stars, kept by the server where it can (IMAP and JMAP keywords,
/// Exchange's pin) and on this computer where it can't.
/// Patches (unified diffs) in mail's text, for coloring and quoting hunks.
pub mod patch;
/// Patch series sent as `git send-email` sends them, with a cover letter.
pub mod patch_series;
/// Picacho's folder on computers: its data, settings, models and logs.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod paths;
pub mod pins;
/// An organization's read-only policy (`/etc/picacho/policy.json`, MDM
/// managed preferences, Group Policy).
pub mod policy;
/// Credentials inside Flatpak, through the Secret portal.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub mod portal_keyring;
/// Attachments made ready for Picacho's own read-only preview: PDF pages
/// drawn apart from the window, text, code, tables and documents' text.
pub mod preview;
/// Print options, and messages saved as HTML and plain text.
pub mod printing;
/// Profiles: separate data directories on one computer, and which starts.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub mod profiles;
pub mod protected_reply;
/// The QR codes in a picture.
pub mod qr;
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
pub mod security_label;
/// Searching mail by meaning beside the full-text index (Local AI's
/// search model), and the time a search names ("last autumn").
pub mod semantic;
/// Senders' pictures: contacts' photos, directories, Gravatar, website icons.
pub use backend::sender_pictures;
/// Send-time guardrails: recipients outside the organization, and replies
/// to many people.
pub mod send_checks;
/// Settings and window state kept in files of their own.
pub mod settings_file;
pub mod shared_str;
/// What the macOS Share extension hands over: shares that start messages.
#[cfg(any(target_os = "macos", test))]
pub mod shares;
/// Contacts found in senders' signatures: a suggestion to add them, or
/// to update their card, in the reader's contact panel.
pub mod signature_contact;
#[cfg_attr(target_family = "wasm", path = "../web/stubs/smime.rs")]
pub mod smime;
/// Notification sounds: the default one, accounts' own, and playing them.
pub mod sounds;
/// Reading messages and daily digests aloud with the system's own voices.
pub mod speech;
/// Spelling for the formatted composer.
pub mod spelling;
/// Open-tracking pixels the reader doesn't load (see `tracking` for links).
pub mod spy_pixels;
pub mod status;
pub mod store;
/// Plus addressing (`you+tag@domain`): replying from the plus address mail
/// came to, and tags made in the composer.
pub mod subaddress;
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
/// Conversations muted or followed through their messages' keywords
/// (RFC 9979), by other mail apps or other computers.
pub mod thread_marks;
/// Conversations split or merged by hand, kept on this computer.
pub mod threading;
/// Which of a message's actions each toolbar shows, and in what order.
pub mod toolbar;
pub mod tracking;
/// Translating mail into the reader's language: the system's, a configured
/// service's or Picacho's own models.
pub mod translate;
/// Trips in mail: flights, trains, hotel stays and rental cars, gathered
/// into trips for the Summary's Trips section, and as calendar events.
pub mod trips;
/// Code blocks colored by language and LaTeX math drawn as pictures, in
/// formatted mail as it is sent.
pub mod typeset;
/// Instant notifications on Linux and the BSDs: JMAP push through the
/// desktop's UnifiedPush distributor, over D-Bus.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub mod unified_push;
pub(crate) mod unobtrusive;
/// The optional encrypted database: its key and the keychain entry it's in.
pub mod vault;
/// The database's key wrapped by security keys (their hmac-secret).
pub mod vault_keys;
/// Voice notes: recorded in the composer as Ogg Opus, played in the reader.
pub mod voice_note;
/// Home-screen widget snapshots and deep-link actions (Android and iOS).
pub mod widgets;
/// Workspaces: named sets of accounts and calendars shown together, which
/// notifications they let through, and when they turn on.
pub mod workspaces;

/// Emoji reactions to mail (RFC 9078, and Gmail's).
pub mod reactions;
pub mod reading;
