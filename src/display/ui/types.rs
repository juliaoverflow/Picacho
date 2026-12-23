use super::*;

pub(super) const TITLEBAR_HEIGHT: f32 = 38.;
/// The preference holding emails' text zoom.
pub(super) const TEXT_ZOOM: &str = "text_zoom";
/// A conversation as a tree of replies, by message and list revision.
pub(super) type ThreadTree = (String, u64, Rc<Vec<thread::TreeRow>>);
/// The preference that shows conversations as a tree of replies.
pub(super) const THREAD_TREE_PREFERENCE: &str = "thread_tree";
/// The text zoom steps, as browsers have them.
pub(super) const ZOOM_STEPS: [f32; 11] = [0.5, 0.67, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2., 3.];
/// The text zoom one step from `now` (`direction` 1 or -1, within
/// `ZOOM_STEPS`), or the email's own size (0). A zoom between steps (set by
/// hand) moves from 100%.
pub(super) fn next_text_zoom(now: f32, direction: i32) -> f32 {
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
pub(super) const MAXIMIZED_MARGIN: f32 = 40.;
pub(super) const SIDEBAR_WIDTH: f32 = 228.;
pub(super) const SIDEBAR_RAIL: f32 = 60.;
pub(super) const SIDEBAR_MIN: f32 = 190.;
pub(super) const SIDEBAR_MAX: f32 = 420.;
/// Sidebar and reader panes animate collapsing and expanding for this long.
pub(super) const PANE_ANIMATION: Duration = Duration::from_millis(240);
pub(super) const STAR: u32 = 0xe0a526;
pub(super) const ROW_HEIGHT: f32 = 86.;
/// The newest messages a sync keeps current; the catalog lists the rest.
pub(super) const SYNC_WINDOW: usize = 300;
/// How long a tapped notification's message, not yet listed, is waited
/// for (see `open_notified`).
pub(super) const NOTIFIED_WAIT: Duration = Duration::from_secs(120);
/// Setup form inputs.
pub(super) const EMAIL: usize = 0;
pub(super) const PASSWORD: usize = 1;
pub(super) const IMAP_HOST: usize = 2;
pub(super) const IMAP_PORT: usize = 3;
pub(super) const SMTP_HOST: usize = 4;
pub(super) const SMTP_PORT: usize = 5;
/// The servers' user name, when it isn't the email address.
pub(super) const LOGIN: usize = 6;
/// Proton: the authenticator app's code, when two-factor is on.
pub(super) const TOTP: usize = 7;
/// Proton: the mailbox password, in two-password mode.
pub(super) const MAILBOX_PASSWORD: usize = 8;
/// Proton: a security key's PIN, once the key asks for it.
pub(super) const KEY_PIN: usize = 9;
/// Single sign-on: the organization's sign-in service (its issuer URL).
pub(super) const SSO_ISSUER: usize = 10;
/// Single sign-on: the client id an administrator registered for Picacho,
/// where the sign-in service doesn't let apps register themselves.
pub(super) const SSO_CLIENT: usize = 11;

/// Corner radii: every corner the app rounds by a fixed amount is one of
/// these (shapes sized by what they hold, as pills and pictures, round by
/// their own size). There were fourteen sizes between 2 and 18 points.
/// A theme may change them (`theme::Radius`, whose `builtin` sizes are
/// Picacho's own: 4, 7, 10, 14 and 18).
/// Marks, chips and small swatches.
pub(super) fn radius_xs() -> f32 {
    theme::radius(theme::Radius::Xs)
}
/// What sits inside a control (a segment in its track), menu rows and
/// small buttons.
pub(super) fn radius_sm() -> f32 {
    theme::radius(theme::Radius::Sm)
}
/// Buttons, fields and segmented tracks: 3 points round a `radius_sm`
/// segment inside them.
pub(super) fn radius_md() -> f32 {
    theme::radius(theme::Radius::Md)
}
/// Cards, groups, toasts and a phone's buttons.
pub(super) fn radius_lg() -> f32 {
    theme::radius(theme::Radius::Lg)
}
/// Dialogs and sheets.
pub(super) fn radius_xl() -> f32 {
    theme::radius(theme::Radius::Xl)
}
/// What dims the app behind a dialog, a sheet or a prompt: the same on
/// every platform.
pub(super) const SCRIM: u32 = 0x101c2c66;
/// How a `button` is filled.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ButtonKind {
    Plain,
    Primary,
    /// Confirms something that can't be undone.
    Danger,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Colors {
    pub(super) bg: u32,
    pub(super) surface: u32,
    pub(super) raised: u32,
    pub(super) text: u32,
    pub(super) muted: u32,
    pub(super) border: u32,
    pub(super) accent: u32,
    pub(super) accent_hover: u32,
    /// Text and icons drawn on the accent color.
    pub(super) on_accent: u32,
    pub(super) soft: u32,
    pub(super) danger: u32,
    /// Problems that don't stop the account (yellow).
    pub(super) warning: u32,
    /// Done and kept, as archiving is (green): a swipe's background.
    pub(super) success: u32,
    /// Text and icons drawn on `danger` or `success`.
    pub(super) on_status: u32,
    /// Drawn for touch (the phone presentation): text at phone sizes and
    /// controls a fingertip can hit. Views shared with the desktop size
    /// themselves with `ts` and `field`.
    pub(super) touch: bool,
    /// The dark appearance's palette (a theme's colors laid over it).
    pub(super) dark: bool,
    /// The colors things are told apart by (`hues.rs`).
    pub(super) hues: hues::Palette,
}
impl Colors {
    /// A text size given at the desktop's scale, as drawn here. A phone's
    /// own screens use 13 to 17 points (and 22 for titles); views shared
    /// with the desktop were drawn at 10 to 13 there, too small to read at
    /// arm's length and smaller than the screens around them.
    pub(super) fn ts(self, size: f32) -> Pixels {
        px(if self.touch { phone_text(size) } else { size })
    }
}
/// The phone scale's size for a desktop text size: small print up to the
/// phone's 13, body text at its 15 to 16; headings already large stay.
pub(super) fn phone_text(size: f32) -> f32 {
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
    pub(super) fn new(dark: bool, accent: Accent) -> Self {
        theme::overlay(Self::builtin(dark, accent), dark)
    }
    /// Picacho's own palette, whatever the theme.
    pub(super) fn builtin(dark: bool, accent: Accent) -> Self {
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
pub(super) enum Accent {
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
    Orange,
    Graphite,
}
impl Accent {
    pub(super) const ALL: [Self; 7] = [
        Self::Green,
        Self::Teal,
        Self::Blue,
        Self::Purple,
        Self::Pink,
        Self::Orange,
        Self::Graphite,
    ];
    pub(super) fn key(self) -> &'static str {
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
    pub(super) fn label(self) -> &'static str {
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
    pub(super) fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|a| a.key() == key)
            .unwrap_or(Self::Green)
    }
    /// (accent, soft, hover, on accent). Light accents keep white text above
    /// 4.5:1 contrast; dark accents are light enough for dark text.
    pub(super) fn colors(self, dark: bool) -> (u32, u32, u32, u32) {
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
pub(super) enum Appearance {
    System,
    Light,
    Dark,
}
impl Appearance {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}
pub(super) fn system_dark(w: &Window) -> bool {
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
pub(super) fn search_term(field: &str, value: &str) -> String {
    let value = value.replace('"', "");
    if value.chars().any(char::is_whitespace) {
        format!("{field}:\"{value}\"")
    } else {
        format!("{field}:{value}")
    }
}
/// "Name <address>" as a header writes it, the name quoted when it holds
/// characters that would split it; the bare address when there is no name.
pub(super) fn name_and_address(name: Option<&str>, email: &str) -> String {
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
pub(super) fn address_entries(name: Option<&str>, email: &str, from: Option<&str>) -> Vec<Entry> {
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
pub(in crate::display) fn spoken(text: &str) -> String {
    let text = text.trim_start_matches('@');
    text.split(" · ").next().unwrap_or(text).trim().to_owned()
}
/// The keyboard shortcut in a tooltip's text, as a screen reader says it.
pub(in crate::display) fn spoken_keys(text: &str) -> Option<String> {
    text.split_once(" · ").map(|(_, k)| keys(k.trim()))
}
/// Shortcut text for this platform: macOS symbols, or Ctrl/Alt/Shift words.
pub(super) fn keys(text: &str) -> String {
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
pub(super) enum Modal {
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
    /// Whom a message is reported to as abuse, and what is sent
    /// (`abuse_report`).
    AbuseReport,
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
pub(super) struct Confirm {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) label: String,
    pub(super) action: Rc<Action>,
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
pub(super) enum Erase {
    /// These messages.
    Mail(Vec<String>),
    /// Everything in an account's Trash or Spam.
    Mailbox(String, Folder),
}
/// A server folder being named in the sidebar, as top folders are.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FolderEdit {
    /// Makes a folder inside this one, or at the top level.
    New(Option<String>),
    /// Renames this folder.
    Rename(String),
}
/// What the Original Message window shows of the open message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::display) enum SourceView {
    Headers,
    Html,
    Original,
}
impl SourceView {
    pub(in crate::display) const ALL: [Self; 3] = [Self::Headers, Self::Html, Self::Original];
    pub(in crate::display) fn label(self) -> &'static str {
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
pub(super) enum Entry {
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
/// A submenu of a message's menu, opened from it (`Action::MailGroup`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum MailGroup {
    Forward,
    Move,
    Conversation,
    Sender,
    AddTo,
    More,
    /// A starred message's flag color (RFC 9979 §3).
    StarColor,
}
impl MailGroup {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Forward => t!("ui-menu-forward"),
            Self::Move => t!("ui-menu-move"),
            Self::Conversation => t!("ui-menu-conversation"),
            Self::Sender => t!("ui-menu-sender"),
            Self::AddTo => t!("ui-menu-add-to"),
            Self::More => t!("ui-menu-more"),
            Self::StarColor => t!("keywords-star-color"),
        }
    }
    pub(super) fn icon(self) -> &'static str {
        match self {
            Self::Forward => "corner-up-right",
            Self::Move => "folder-input",
            Self::Conversation => "thread",
            Self::Sender => "user",
            Self::AddTo => "plus",
            Self::More => "ellipsis",
            Self::StarColor => "star",
        }
    }
}
/// Whether choosing `action` opens another menu (drawn with a chevron).
pub(super) fn opens_menu(action: &Action) -> bool {
    matches!(
        action,
        Action::MailGroup(..)
            | Action::MoveMenu(_)
            | Action::CopyMenu(_)
            | Action::LabelMenu(_)
            | Action::SnoozeMenu(_)
            | Action::FollowUpMenu(_)
    )
}
pub(super) fn entry(label: impl Into<SharedString>, icon: &'static str, action: Action) -> Entry {
    Entry::Item {
        label: label.into(),
        icon,
        action,
        checked: false,
        danger: false,
        swatch: None,
    }
}
pub(super) fn checked(label: impl Into<SharedString>, on: bool, action: Action) -> Entry {
    Entry::Item {
        label: label.into(),
        icon: "",
        action,
        checked: on,
        danger: false,
        swatch: None,
    }
}
pub(super) fn danger(label: impl Into<SharedString>, icon: &'static str, action: Action) -> Entry {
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
pub(super) fn swatched(mut e: Entry, color: Option<u32>) -> Entry {
    if let Entry::Item { swatch, .. } = &mut e {
        *swatch = color;
    }
    e
}
/// A menu's dot of a color, `size` across, ringed so a color close to the
/// menu's own still shows.
pub(super) fn swatch_dot(color: u32, size: f32, c: Colors) -> Div {
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(color))
        .border_1()
        .border_color(rgb(theme::mix(color, c.text, 0.25)))
}
pub(super) struct PopupMenu {
    pub(super) position: Point<Pixels>,
    pub(super) entries: Vec<Entry>,
    pub(super) key: u64,
    /// When the menu opened. A trackpad's two-finger click also sends small
    /// scroll events; those must not close the menu it just opened.
    pub(super) opened: std::time::Instant,
    /// The window it opened in, when not the main window (popped-out
    /// Settings draws its own menus).
    pub(super) window: Option<WindowId>,
    /// The dropdown it was opened from (its id), which shows itself open.
    pub(super) owner: Option<SharedString>,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Step {
    Welcome,
    Provider,
    Email,
    Credentials,
    Done,
}
/// Where Settings is shown: a dialog, filling the main window, or in a
/// window of its own (like a composer).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum SettingsPlace {
    #[default]
    Dialog,
    Maximized,
    Window,
}
/// A Settings section.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Page {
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
pub(super) enum MoveTarget {
    /// These messages.
    Mail(Vec<String>),
    /// The selected messages.
    Selection,
    /// Every message from a subscription.
    Subscription(Box<MailSubscription>),
}
/// What of a Summary parcel is edited by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::display) enum ParcelField {
    Name,
    Sender,
}
/// What a notice's Undo puts back.
#[derive(Clone)]
pub(in crate::display) enum Undo {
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
pub(super) enum DsnChange {
    Success,
    Failure,
    Delay,
    ReturnFull,
}
